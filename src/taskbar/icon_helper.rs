//! Icons read by a process of its own (`pixelperch.exe --icons`), which ends a
//! few seconds after the last one. Windows' shell keeps every icon it has read
//! in the process that asked, 256 px large, and never lets go of them: the
//! icons of all apps took 50 MB and more here. This way they go with it.
//!
//! It is asked through its input and answers through its output:
//!
//! ```text
//! asked:  size (px), length, the source as UTF-8
//! answer: width, height, the pixels (premultiplied BGRA); 0, 0 for no icon
//! ```
//!
//! All numbers are 32 bits, the low byte first.

use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};

use super::icons::icon_pixels;
use crate::log;

const ARG: &str = "--icons";
/// It ends this long after the last icon.
const IDLE: Duration = Duration::from_secs(3);
/// No path or app ID is as long, and no icon as large.
const MOST_TEXT: u32 = 64 * 1024;
const MOST_PX: u32 = 1024;

/// An icon: width, height, pixels.
type Pixels = (u32, u32, Vec<u8>);

struct Helper {
    child: Child,
    ask: Option<ChildStdin>,
    answer: ChildStdout,
    used: Instant,
}

static HELPER: Mutex<Option<Helper>> = Mutex::new(None);

impl Drop for Helper {
    fn drop(&mut self) {
        // Nothing more is asked: it ends by itself.
        self.ask = None;
        let _ = self.child.wait();
    }
}

impl Helper {
    fn start() -> std::io::Result<Helper> {
        let mut child = Command::new(program()?)
            .arg(ARG)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0)
            .spawn()?;
        let (ask, answer) = (child.stdin.take(), child.stdout.take().ok_or(std::io::ErrorKind::BrokenPipe)?);
        Ok(Helper { child, ask, answer, used: Instant::now() })
    }

    fn read(&mut self, source: &str, px: i32) -> std::io::Result<Option<Pixels>> {
        self.used = Instant::now();
        let ask = self.ask.as_mut().ok_or(std::io::ErrorKind::BrokenPipe)?;
        ask.write_all(&question(source, px))?;
        ask.flush()?;
        read_answer(&mut self.answer)
    }
}

/// This program. A test isn't it: NP_HELPER says where it is.
fn program() -> std::io::Result<std::path::PathBuf> {
    #[cfg(test)]
    return std::env::var_os("NP_HELPER").map(Into::into).ok_or(std::io::ErrorKind::NotFound.into());
    #[cfg(not(test))]
    std::env::current_exe()
}

fn question(source: &str, px: i32) -> Vec<u8> {
    let mut q = (px.max(1) as u32).to_le_bytes().to_vec();
    q.extend((source.len() as u32).to_le_bytes());
    q.extend(source.as_bytes());
    q
}

fn number(from: &mut impl Read) -> std::io::Result<u32> {
    let mut b = [0; 4];
    from.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

/// `None` at the end, when nothing more is asked.
fn read_question(from: &mut impl Read) -> Option<(String, i32)> {
    let (px, len) = (number(from).ok()?, number(from).ok()?);
    if px > MOST_PX || len > MOST_TEXT {
        return None;
    }
    let mut text = vec![0; len as usize];
    from.read_exact(&mut text).ok()?;
    Some((String::from_utf8(text).ok()?, px as i32))
}

fn answer(icon: Option<Pixels>) -> Vec<u8> {
    let (w, h, px) = icon.filter(|(w, h, px)| px.len() == (w * h * 4) as usize).unwrap_or_default();
    let mut a = w.to_le_bytes().to_vec();
    a.extend(h.to_le_bytes());
    a.extend(px);
    a
}

fn read_answer(from: &mut impl Read) -> std::io::Result<Option<Pixels>> {
    let (w, h) = (number(from)?, number(from)?);
    if w > MOST_PX || h > MOST_PX {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut px = vec![0; (w * h * 4) as usize];
    from.read_exact(&mut px)?;
    Ok((w * h > 0).then_some((w, h, px)))
}

/// Ends the helper once nobody has asked it for a while.
fn end_when_idle() {
    loop {
        std::thread::sleep(IDLE / 3);
        let mut now = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
        if now.as_ref().is_none_or(|h| h.used.elapsed() >= IDLE) {
            *now = None;
            return;
        }
    }
}

/// `icons::icon_pixels` by the helper; here when there is none. It takes a
/// moment: not for the thread of a window. COM must have been started on it.
pub fn icon_pixels_aside(source: &str, px: i32) -> Option<Pixels> {
    let mut now = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
    if now.is_none() {
        match Helper::start() {
            Ok(h) => {
                *now = Some(h);
                std::thread::spawn(end_when_idle);
            }
            Err(e) => log::debug(&format!("no helper for icons: {e}")),
        }
    }
    match now.as_mut().map(|h| h.read(source, px)) {
        Some(Ok(icon)) => return icon,
        Some(Err(e)) => {
            // One that ended over an icon isn't asked again: a new one is.
            log::debug(&format!("the helper for icons ended: {e}"));
            *now = None;
            return None;
        }
        None => {}
    }
    drop(now);
    icon_pixels(source, px).ok()
}

/// Whether this process is the helper.
pub fn is_helper(args: &[String]) -> bool {
    args.get(1).is_some_and(|a| a == ARG)
}

/// The helper's whole life.
pub fn run() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let (mut from, mut to) = (std::io::stdin().lock(), std::io::stdout().lock());
    while let Some((source, px)) = read_question(&mut from) {
        let done = to.write_all(&answer(icon_pixels(&source, px).ok())).and_then(|()| to.flush());
        if done.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_and_answers_arrive_as_they_were_sent() {
        let q = question("shell:AppsFolder\\Ünï", 64);
        let mut two = q.repeat(2);
        two.extend([1, 2]);
        let mut from = two.as_slice();
        for _ in 0..2 {
            assert_eq!(read_question(&mut from), Some(("shell:AppsFolder\\Ünï".to_string(), 64)));
        }
        assert_eq!(read_question(&mut from), None, "cut short: the end");
        let icon = Some((2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]));
        assert_eq!(read_answer(&mut answer(icon.clone()).as_slice()).unwrap(), icon);
        assert_eq!(read_answer(&mut answer(None).as_slice()).unwrap(), None);
        // An icon that isn't whole is none.
        assert_eq!(read_answer(&mut answer(Some((9, 9, vec![0; 4]))).as_slice()).unwrap(), None);
    }

    #[test]
    fn nonsense_is_not_believed() {
        let huge = [u32::MAX.to_le_bytes(), 9u32.to_le_bytes()].concat();
        assert!(read_answer(&mut huge.as_slice()).is_err());
        assert_eq!(read_question(&mut [64u32.to_le_bytes(), u32::MAX.to_le_bytes()].concat().as_slice()), None);
        assert!(read_answer(&mut [1u8, 0].as_slice()).is_err(), "it ended in the middle");
    }

    #[test]
    fn only_its_own_word_makes_a_helper() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(is_helper(&args(&["pixelperch.exe", "--icons"])));
        assert!(!is_helper(&args(&["pixelperch.exe"])) && !is_helper(&args(&["pixelperch.exe", "--settings"])));
    }
}
