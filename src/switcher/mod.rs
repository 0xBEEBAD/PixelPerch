//! Our own Alt+Tab: the open windows glide past as live pictures, the chosen
//! one large in the middle and lit in its app's colour; when Alt is let go
//! its picture flies to where the window is. Off until chosen in Settings.
//!
//! `keys` takes the keys on a thread of its own and tells a hidden window of
//! ours. The windows are shown on a second one over the whole screen, made
//! anew each time: the cards are drawn on it, and Windows itself draws the
//! live pictures (DWM thumbnails) over them. It never takes the focus.

mod carousel;
mod keys;

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Once;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowRect, HWND_MESSAGE, HWND_TOPMOST, IDC_ARROW, KillTimer, LoadCursorW, MA_NOACTIVATE, PostMessageW, RegisterClassExW, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SetTimer, SetWindowPos, WINDOW_EX_STYLE, WM_LBUTTONUP, WM_MBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEWHEEL, WM_TIMER, WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, Result, w};

use self::carousel::{Row, Spot, card_size, distance, picture, spot};
use self::keys::{Keys, Says};
use crate::config::{Config, Opens, Rgba, Theme};
use crate::events::{WM_APP_FRAME, WM_APP_SWITCH};
use crate::i18n::tr;
use crate::layout::RectF;
use crate::log;
use crate::monitors::{self, MonitorInfo};
use crate::render::device::{NEXT_REST_MS, RESTS, RenderDevice};
use crate::render::image::upload_pbgra;
use crate::render::panes::Canvas;
use crate::taskbar::launcher::scenery::shade_of;
use crate::taskbar::peek::{Thumb, fitted};
use crate::taskbar::{icons, pins, winwatch};
use crate::ui::glide::Frames;
use crate::ui::painter::{Painter, TextCache, TextStyle, draw_on};

const CLASS: PCWSTR = w!("PixelPerchSwitcher");
/// A quick Alt+Tab only changes windows: nothing shows before this (ms).
const SHOW_AFTER_MS: u32 = 90;
const TIMER_SHOW: usize = 1;
/// Looks whether Alt is still down: its letting go can get lost.
const TIMER_WATCH: usize = 2;
const WATCH_MS: u32 = 120;
/// It has been closed for a while: its memory goes back to Windows.
const TIMER_REST: usize = 3;
const REST_AFTER_MS: u32 = 8_000;
/// How long the row takes to spread out, and the picture to fly home (s).
const OPEN_S: f32 = 0.22;
const HOME_S: f32 = 0.17;
const ICON_PX: i32 = 64;
const APP_GLYPH: char = '\u{ECAA}';
/// A picture smaller than this (px) is of a minimised window's title only.
const LEAST_PICTURE: f32 = 170.0;
/// The titles beside the chosen one stay readable.
const LEAST_TITLE: f32 = 11.5;
/// Room over and under the cards for their light (DIP).
const LIGHT: f32 = 60.0;

/// An app's icon, and its own colour.
type Look = (Option<ID2D1Bitmap1>, Option<Rgba>);
/// The same as read: whose, how large, and its pixels.
type Read = (String, Option<(u32, u32, Vec<u8>)>);
/// `WM_APP_SWITCH`'s wParam for icons that were read.
const ICONS_READ: usize = 100;

/// One window.
struct Item {
    hwnd: isize,
    title: String,
    icon: String,
    thumb: Option<Thumb>,
    /// Its picture's own size (px).
    size: (f32, f32),
}

/// The chosen picture on its way to its window.
struct Home {
    since: Instant,
    from: RectF,
    to: RectF,
}

/// The windows as they show.
struct Show {
    hwnd: HWND,
    /// Dropped before the window they are on.
    items: Vec<Item>,
    canvas: Canvas,
    band: RectF,
    monitor: MonitorInfo,
    frames: Option<Frames>,
    last_frame: Instant,
    since: Instant,
    home: Option<Home>,
}

impl Drop for Show {
    fn drop(&mut self) {
        self.frames = None;
        self.items.clear();
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

struct Switcher {
    /// Dropped first: no key comes after it.
    keys: Option<Keys>,
    inbox: HWND,
    dev: RenderDevice,
    theme: Theme,
    text: TextCache,
    /// By their source; `None` while one is being read in the background.
    icons: HashMap<String, Option<Look>>,
    news: (Sender<Read>, Receiver<Read>),
    /// The windows Alt+Tab goes through now, the front one first.
    list: Vec<(isize, String, String)>,
    row: Row,
    show: Option<Show>,
    /// How often its memory is still to be given back.
    rests_left: u32,
}

impl Drop for Switcher {
    fn drop(&mut self) {
        self.keys = None;
        self.show = None;
        unsafe {
            let _ = DestroyWindow(self.inbox);
        }
    }
}

thread_local! {
    static SWITCHER: RefCell<Option<Switcher>> = const { RefCell::new(None) };
}

/// Starts, changes or stops it to match the settings.
pub fn sync(cfg: &Config, dev: &RenderDevice) {
    let on = cfg.general.alt_tab == Opens::PixelPerch;
    let done = SWITCHER.with(|s| {
        let Ok(mut s) = s.try_borrow_mut() else { return false };
        match (s.as_mut(), on) {
            (Some(now), true) => {
                now.dev = dev.clone();
                now.theme = cfg.active_theme().clone();
                // Its pictures belong to the device they were made with.
                now.icons.clear();
            }
            (None, true) => {
                *s = Switcher::start(cfg, dev).inspect_err(|e| log::debug(&format!("alt+tab: {e}"))).ok();
            }
            (_, false) => *s = None,
        }
        true
    });
    if !done {
        log::debug("alt+tab: busy as the settings changed");
    }
}

/// Another window came to the front: over one that fills the screen (a game)
/// Alt+Tab stays Windows'.
pub fn on_foreground() {
    // Off, it costs nothing. Busy, the next change says the same.
    if SWITCHER.with(|s| s.try_borrow().map_or(true, |s| s.is_some())) {
        allow_here();
    }
}

fn allow_here() {
    let front = winwatch::foreground().map(|h| HWND(h as *mut _)).unwrap_or_default();
    keys::allow(!winwatch::is_fullscreen_window(front) && !monitors::game_holds_screen());
}

fn register_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        let Ok(instance) = GetModuleHandleW(None) else { return };
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
    });
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    let ours = matches!(msg, WM_APP_SWITCH | WM_APP_FRAME | WM_TIMER | WM_LBUTTONUP | WM_MBUTTONUP | WM_MOUSEWHEEL);
    if ours {
        let done = SWITCHER.with(|s| match s.try_borrow_mut() {
            Ok(mut s) => {
                if let Some(s) = s.as_mut() {
                    s.on_message(msg, wp, lp);
                }
                true
            }
            Err(_) => false,
        });
        if !done && matches!(msg, WM_APP_SWITCH | WM_APP_FRAME) {
            // Busy with the last one: again, after it.
            unsafe {
                let _ = PostMessageW(Some(hwnd), msg, wp, lp);
            }
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn faint(c: Rgba, a: f32) -> Rgba {
    Rgba(c.0, c.1, c.2, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Puts the window in front first: one that is always on top comes before it
/// in Windows' order. False when it isn't in the list (the desktop).
fn front_first(list: &mut [(isize, String, String)], front: Option<isize>) -> bool {
    let Some(i) = front.and_then(|f| list.iter().position(|(h, ..)| *h == f)) else { return false };
    list[..=i].rotate_right(1);
    true
}

fn between(a: RectF, b: RectF, t: f32) -> RectF {
    let m = |a: f32, b: f32| a + (b - a) * t;
    RectF { x: m(a.x, b.x), y: m(a.y, b.y), w: m(a.w, b.w), h: m(a.h, b.h) }
}

impl Switcher {
    fn start(cfg: &Config, dev: &RenderDevice) -> std::result::Result<Switcher, String> {
        register_class();
        let inbox = unsafe {
            GetModuleHandleW(None).and_then(|m| CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("PixelPerch Alt+Tab"), WS_POPUP, 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(m.into()), None))
        }
        .map_err(|e| e.to_string())?;
        let mut s = Switcher { keys: None, inbox, dev: dev.clone(), theme: cfg.active_theme().clone(), text: TextCache::default(), icons: HashMap::new(), news: channel(), list: Vec::new(), row: Row::default(), show: None, rests_left: 0 };
        s.keys = Some(Keys::start(inbox)?);
        allow_here();
        Ok(s)
    }

    fn on_message(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) {
        match msg {
            WM_APP_SWITCH if wp.0 == ICONS_READ => self.take_icons(),
            WM_APP_SWITCH => {
                if let Some(says) = Says::from_id(wp.0) {
                    self.on_key(says);
                }
            }
            WM_APP_FRAME => self.on_frame(),
            WM_TIMER if wp.0 == TIMER_SHOW => {
                self.stop_timer(TIMER_SHOW);
                if !self.list.is_empty() && self.show.is_none() {
                    self.open();
                }
            }
            WM_TIMER if wp.0 == TIMER_REST => {
                self.stop_timer(TIMER_REST);
                if self.show.is_none() && self.rests_left > 0 {
                    self.dev.rest();
                    self.rests_left -= 1;
                    self.rest_in(NEXT_REST_MS);
                }
            }
            WM_TIMER if wp.0 == TIMER_WATCH => {
                if !keys::is_down(VK_MENU) {
                    self.finish();
                }
            }
            WM_LBUTTONUP | WM_MBUTTONUP => {
                let at = (f32::from(lp.0 as u16 as i16), f32::from((lp.0 >> 16) as u16 as i16));
                self.on_click(at, msg == WM_MBUTTONUP);
            }
            WM_MOUSEWHEEL => {
                let away = ((wp.0 >> 16) & 0xFFFF) as i16 > 0;
                self.row.go(if away { -1 } else { 1 }, self.list.len());
                self.beat();
            }
            _ => {}
        }
    }

    fn rest_in(&self, ms: u32) {
        unsafe {
            SetTimer(Some(self.inbox), TIMER_REST, ms, None);
        }
    }

    fn stop_timer(&self, id: usize) {
        unsafe {
            let _ = KillTimer(Some(self.inbox), id);
        }
    }

    fn on_key(&mut self, says: Says) {
        match says {
            Says::Next | Says::Back => {
                let by = if says == Says::Next { 1 } else { -1 };
                // One that is on its way home is out of the way at once.
                if self.show.as_ref().is_some_and(|s| s.home.is_some()) {
                    self.show = None;
                }
                if self.list.is_empty() {
                    self.begin(by);
                } else {
                    self.row.go(by, self.list.len());
                    self.beat();
                }
            }
            Says::CloseIt => self.close_chosen(self.row.chosen(self.list.len())),
            Says::Cancel => self.leave(),
            Says::Done => self.finish(),
        }
    }

    /// Alt+Tab was pressed: which windows there are, and the one before this.
    fn begin(&mut self, by: i32) {
        self.list = winwatch::enum_tasks()
            .into_iter()
            .map(|t| {
                let icon = Some(pins::entry_for_window(&t)).filter(|e| !e.is_empty()).unwrap_or_else(|| icons::window_source(t.hwnd));
                (t.hwnd, t.title, icon)
            })
            .collect();
        if self.list.is_empty() {
            return;
        }
        self.read_icons();
        let in_list = front_first(&mut self.list, winwatch::foreground());
        self.row = Row::default();
        // From the desktop the first window is the one before.
        self.row.go(if in_list || by < 0 { by } else { 0 }, self.list.len());
        unsafe {
            SetTimer(Some(self.inbox), TIMER_SHOW, SHOW_AFTER_MS, None);
            SetTimer(Some(self.inbox), TIMER_WATCH, WATCH_MS, None);
        }
    }

    /// The windows come on screen.
    fn open(&mut self) {
        let front = winwatch::foreground().map(|h| unsafe { MonitorFromWindow(HWND(h as *mut _), MONITOR_DEFAULTTONEAREST) });
        let Some(monitor) = front.and_then(monitors::info_for).or_else(monitors::cursor_monitor) else { return };
        match Show::new(&self.dev, &self.theme, monitor, &self.list) {
            Ok(s) => {
                self.show = Some(s);
                self.rests_left = RESTS;
                self.rest_in(REST_AFTER_MS);
            }
            Err(e) => return log::debug(&format!("alt+tab: {e}")),
        }
        self.draw();
        if let Some(s) = &self.show {
            unsafe {
                let _ = SetWindowPos(s.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            if let Err(e) = s.canvas.show(true) {
                log::debug(&format!("alt+tab: {e}"));
            }
        }
        self.beat();
    }

    fn beat(&mut self) {
        if let Some(s) = self.show.as_mut().filter(|s| s.frames.is_none()) {
            s.last_frame = Instant::now();
            s.frames = Some(Frames::start(s.hwnd.0 as isize, WM_APP_FRAME));
        }
    }

    fn on_frame(&mut self) {
        let Some(s) = self.show.as_mut() else { return };
        let dt = s.last_frame.elapsed().as_secs_f32();
        s.last_frame = Instant::now();
        if s.home.as_ref().is_some_and(|h| h.since.elapsed().as_secs_f32() >= HOME_S) {
            self.show = None;
            return;
        }
        self.row.step(dt);
        let moving = self.row.is_moving() || s.home.is_some() || s.since.elapsed().as_secs_f32() < OPEN_S;
        self.draw();
        if let Some(s) = self.show.as_mut() {
            match &s.frames {
                Some(f) if moving => f.done(),
                _ => s.frames = None,
            }
        }
    }

    /// Reads the icons not seen yet, on a thread of its own: some take long,
    /// and the row would stand still meanwhile.
    fn read_icons(&mut self) {
        let mut missing: Vec<String> = Vec::new();
        for (.., source) in &self.list {
            if !self.icons.contains_key(source) {
                self.icons.insert(source.clone(), None);
                missing.push(source.clone());
            }
        }
        if missing.is_empty() {
            return;
        }
        let (tx, inbox) = (self.news.0.clone(), self.inbox.0 as isize);
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            for source in missing {
                let read = icons::icon_pixels(&source, ICON_PX).ok();
                if tx.send((source, read)).is_err() {
                    return;
                }
                unsafe {
                    let _ = PostMessageW(Some(HWND(inbox as *mut _)), WM_APP_SWITCH, WPARAM(ICONS_READ), LPARAM(0));
                }
            }
        });
    }

    fn take_icons(&mut self) {
        let read: Vec<Read> = self.news.1.try_iter().collect();
        for (source, icon) in read {
            let look = icon.map(|(w, h, px)| (upload_pbgra(&self.dev, w, h, &px).ok(), shade_of(&px))).unwrap_or_default();
            self.icons.insert(source, Some(look));
        }
        if self.show.is_some() {
            self.draw();
        }
    }

    /// Where the cards are now, those furthest away first.
    fn spots(&self) -> Vec<(usize, f32, Spot)> {
        let Some(s) = &self.show else { return Vec::new() };
        let open = ease(s.since.elapsed().as_secs_f32() / OPEN_S);
        let n = s.items.len();
        let flip = if crate::i18n::rtl() { -1.0 } else { 1.0 };
        let mut out: Vec<(usize, f32, Spot)> = (0..n)
            .map(|i| {
                let d = distance(i, self.row.pos, n) * flip;
                (i, d, spot(d, s.card(), s.middle(), open))
            })
            .filter(|(_, _, c)| c.shows > 0.01)
            .collect();
        out.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        out
    }

    fn draw(&mut self) {
        let spots = self.spots();
        let sources: Vec<String> = self.show.as_ref().map(|s| spots.iter().map(|(i, ..)| s.items[*i].icon.clone()).collect()).unwrap_or_default();
        let looks: Vec<Look> = sources.iter().map(|s| self.icons.get(s).cloned().flatten().unwrap_or_default()).collect();
        let Some(s) = self.show.as_mut() else { return };
        let home = s.home.as_ref().map(|h| ease(h.since.elapsed().as_secs_f32() / HOME_S));
        let chosen = self.row.chosen(s.items.len());
        s.place_pictures(&spots, chosen, home);
        let (scale, band, theme) = (s.monitor.scale, s.band, &self.theme);
        let items = &s.items;
        let res = draw_on(s.canvas.surface(), &self.dev.dwrite, &self.text, theme, scale, |p| {
            p.look_at(band.x, band.y);
            // Its picture is on its way: the cards are gone.
            if home.is_none() {
                for ((i, d, c), look) in spots.iter().zip(&looks) {
                    draw_card(p, &items[*i], *d, *c, look);
                }
            }
        });
        if let Err(e) = res {
            log::debug(&format!("alt+tab draw failed: {e}"));
        }
    }

    /// Alt was let go: the chosen window comes, and its picture flies there.
    fn finish(&mut self) {
        let n = self.list.len();
        let chosen = self.row.chosen(n);
        let Some((hwnd, ..)) = self.list.get(chosen).cloned() else { return self.leave() };
        let from = self.spots().into_iter().find(|(i, ..)| *i == chosen).map(|(.., c)| c);
        self.end();
        winwatch::activate(hwnd);
        let Some(s) = self.show.as_mut() else { return };
        let mut r = RECT::default();
        let there = unsafe { GetWindowRect(HWND(hwnd as *mut _), &mut r) }.is_ok();
        let (Some(card), Some(item), true) = (from, s.items.get(chosen), there) else {
            self.show = None;
            return;
        };
        let k = s.monitor.scale;
        let from = fitted((item.size.0 / k, item.size.1 / k), picture(card));
        let (x, y) = (s.monitor.rect.left as f32, s.monitor.rect.top as f32);
        let to = RectF { x: (r.left as f32 - x) / k, y: (r.top as f32 - y) / k, w: (r.right - r.left) as f32 / k, h: (r.bottom - r.top) as f32 / k };
        s.home = Some(Home { since: Instant::now(), from, to });
        if let Err(e) = s.canvas.show(false) {
            log::debug(&format!("alt+tab: {e}"));
        }
        self.draw();
        self.beat();
    }

    /// Nothing is chosen any more; what shows may still be on its way out.
    fn end(&mut self) {
        self.stop_timer(TIMER_SHOW);
        self.stop_timer(TIMER_WATCH);
        self.list.clear();
    }

    /// Everything stays as it was.
    fn leave(&mut self) {
        // A click has chosen already, and Alt is only now let go.
        if self.list.is_empty() && self.show.as_ref().is_some_and(|s| s.home.is_some()) {
            return;
        }
        self.end();
        self.show = None;
    }

    fn on_click(&mut self, at: (f32, f32), middle: bool) {
        let Some(s) = self.show.as_ref().filter(|s| s.home.is_none()) else { return };
        let k = s.monitor.scale;
        let hit = self.spots().into_iter().rev().find(|(.., c)| c.rect.contains(at.0 / k, at.1 / k)).map(|(i, ..)| i);
        match hit {
            Some(i) if middle => self.close_chosen(i),
            Some(i) => {
                self.row.go_to(i, self.list.len());
                self.finish();
            }
            // Beside the windows: nothing changes.
            None if !middle => self.leave(),
            None => {}
        }
    }

    /// Asks window `i` to close, and takes it out of the row.
    fn close_chosen(&mut self, i: usize) {
        if i >= self.list.len() {
            return;
        }
        winwatch::close(self.list.remove(i).0);
        if let Some(s) = &mut self.show {
            s.items.remove(i);
        }
        let n = self.list.len();
        if n == 0 {
            return self.leave();
        }
        let now = i.min(n - 1);
        self.row = Row::default();
        self.row.go_to(now, n);
        self.row.arrive();
        self.draw();
        self.beat();
    }
}

impl Show {
    fn new(dev: &RenderDevice, theme: &Theme, monitor: MonitorInfo, list: &[(isize, String, String)]) -> Result<Show> {
        let r = monitor.rect;
        let k = monitor.scale;
        let ex = WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP;
        let hwnd = unsafe { CreateWindowExW(ex, CLASS, w!("PixelPerch Alt+Tab"), WS_POPUP, r.left, r.top, r.width(), r.height(), None, None, Some(GetModuleHandleW(None)?.into()), None)? };
        let screen = (r.width() as f32 / k, r.height() as f32 / k);
        let h = (card_size(screen).1 + 2.0 * LIGHT).min(screen.1);
        // Whole pixels, or the words blur.
        let band = RectF { x: 0.0, y: ((screen.1 - h) / 2.0 * k).round() / k, w: screen.0, h };
        let canvas = Canvas::new(dev, hwnd, RectF { x: 0.0, y: band.y * k, w: r.width() as f32, h: (band.h * k).round() }, theme);
        let canvas = match canvas {
            Ok(c) => c,
            Err(e) => {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
                return Err(e);
            }
        };
        let items = list
            .iter()
            .map(|(h, title, icon)| {
                let thumb = Thumb::new(hwnd, HWND(*h as *mut _));
                let size = thumb.as_ref().and_then(Thumb::source_size).unwrap_or_default();
                let enough = size.0 >= LEAST_PICTURE && size.1 >= LEAST_PICTURE / 2.0;
                Item { hwnd: *h, title: title.clone(), icon: icon.clone(), thumb: thumb.filter(|_| enough), size }
            })
            .collect();
        let now = Instant::now();
        Ok(Show { hwnd, items, canvas, band, monitor, frames: None, last_frame: now, since: now, home: None })
    }

    fn screen(&self) -> (f32, f32) {
        let r = self.monitor.rect;
        (r.width() as f32 / self.monitor.scale, r.height() as f32 / self.monitor.scale)
    }

    fn card(&self) -> (f32, f32) {
        card_size(self.screen())
    }

    fn middle(&self) -> (f32, f32) {
        let s = self.screen();
        (s.0 / 2.0, s.1 / 2.0)
    }

    /// Puts the live pictures into their cards, or the chosen one on its way
    /// `home` (0 to 1).
    fn place_pictures(&self, spots: &[(usize, f32, Spot)], chosen: usize, home: Option<f32>) {
        let k = self.monitor.scale;
        let px = |r: RectF| RECT { left: (r.x * k).round() as i32, top: (r.y * k).round() as i32, right: ((r.x + r.w) * k).round() as i32, bottom: ((r.y + r.h) * k).round() as i32 };
        for (i, item) in self.items.iter().enumerate() {
            let Some(t) = &item.thumb else { continue };
            let at = match (home, &self.home) {
                (Some(part), Some(h)) if i == chosen => Some((between(h.from, h.to, part), 1.0 - ((part - 0.8) / 0.2).clamp(0.0, 1.0))),
                (Some(_), _) => None,
                _ => spots.iter().find(|(n, ..)| *n == i).map(|(.., c)| (fitted((item.size.0 / k, item.size.1 / k), picture(*c)), c.shows)),
            };
            let done = match at {
                Some((r, shows)) => t.place(px(r), (shows * 255.0) as u8),
                None => t.hide(),
            };
            if let Err(e) = done {
                // The window has just closed.
                log::debug(&format!("alt+tab picture {}: {e}", item.hwnd != 0));
            }
        }
    }
}

/// A window's card, `d` from the middle: lit in its app's colour as it is
/// chosen, with its icon and title over the picture.
fn draw_card(p: &mut Painter, item: &Item, d: f32, c: Spot, (icon, shade): &Look) {
    let theme = p.theme.clone();
    let (r, s) = (c.rect, c.scale);
    let near = (1.0 - d.abs()).clamp(0.0, 1.0);
    let own = shade.unwrap_or(theme.accent);
    let radius = 22.0 * s;
    p.moved(c.shows, (0.0, 0.0), 1.0, (0.0, 0.0), |p| {
        if near > 0.0 {
            // Many thin sheets, so no edge of one shows.
            const SHEETS: usize = 14;
            for k in 1..=SHEETS {
                let g = 40.0 * near * s * (k as f32 / SHEETS as f32).powf(1.4);
                p.round_rect(RectF { x: r.x - g, y: r.y - g, w: r.w + 2.0 * g, h: r.h + 2.0 * g }, radius + g, faint(own, 0.026 * near));
            }
        }
        p.round_rect(r, radius, Rgba(theme.tint.0, theme.tint.1, theme.tint.2, 0xF4));
        p.blend_rect(r, radius, faint(own, 0.10 + 0.22 * near), faint(own, 0.03 + 0.05 * near));
        p.round_rect_stroke(r, radius, (1.0 + 1.5 * near).max(1.0), faint(if near > 0.5 { own } else { theme.text }, 0.18 + 0.62 * near));
        let head = carousel::HEAD * s;
        let side = 24.0 * s;
        let at = RectF { x: r.x + carousel::PAD * s + 2.0, y: r.y + (head - side) / 2.0, w: side, h: side };
        match icon {
            Some(b) => p.quick_image(b, at),
            None => p.icon(APP_GLYPH, at, side * 0.8, theme.text),
        }
        let x = at.x + side + 10.0 * s;
        let st = TextStyle { size: (14.5 * s).max(LEAST_TITLE), weight: if near > 0.5 { 600 } else { 400 }, color: theme.text, ..TextStyle::default() };
        let title = if item.title.is_empty() { tr("Untitled window") } else { &item.title };
        p.text(title, RectF { x, y: r.y, w: r.x + r.w - x - 16.0 * s, h: head }, &st);
        if item.thumb.is_none() {
            // Minimised, and Windows has no picture of it.
            let room = picture(c);
            p.round_rect(room, 12.0 * s, faint(own, 0.10));
            let side = 84.0 * s;
            let at = RectF { x: room.x + (room.w - side) / 2.0, y: room.y + (room.h - side) / 2.0, w: side, h: side };
            match icon {
                Some(b) => p.quick_image(b, at),
                None => p.icon(APP_GLYPH, at, side * 0.7, theme.subtext),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run with NP_SHOTS set to look at it.
    #[test]
    fn the_cards_glide_past_with_the_chosen_one_lit() {
        let titles = ["Holiday plan - Notepad", "Pictures", "Song of the evening", "Budget 2026", "Settings", "Terminal", "Mail"];
        let shades = [Rgba(0x4A, 0xB7, 0xC9, 0xFF), Rgba(0xF2, 0xB9, 0x3B, 0xFF), Rgba(0x3D, 0xD6, 0x72, 0xFF), Rgba(0x2F, 0xA8, 0x5B, 0xFF), Rgba(0x5B, 0x8D, 0xEF, 0xFF), Rgba(0x9A, 0x6B, 0xE8, 0xFF), Rgba(0xE8, 0x5B, 0x6B, 0xFF)];
        let items: Vec<Item> = titles.iter().map(|t| Item { hwnd: 1, title: t.to_string(), icon: String::new(), thumb: None, size: (1600.0, 1000.0) }).collect();
        let screen = (1600.0, 1000.0);
        for (name, pos) in [("switch-rest", 1.0), ("switch-moving", 1.45)] {
            crate::ui::painter::shot::take(name, 1600, 1000, |p| {
                let desktop = crate::ui::painter::shot::landscape(p, 1600, 1000, 0);
                p.image(&desktop, RectF { x: 0.0, y: 0.0, w: 1600.0, h: 1000.0 }, 0.0);
                p.round_rect(RectF { x: 0.0, y: 0.0, w: 1600.0, h: 1000.0 }, 0.0, Rgba(0, 0, 0, 0x78));
                let mut all: Vec<(usize, f32, Spot)> = (0..items.len()).map(|i| (i, distance(i, pos, items.len()))).map(|(i, d)| (i, d, spot(d, card_size(screen), (800.0, 500.0), 1.0))).filter(|(.., c)| c.shows > 0.01).collect();
                all.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
                for (i, d, c) in all {
                    draw_card(p, &items[i], d, c, &(None, Some(shades[i])));
                    let view = crate::ui::painter::shot::landscape(p, 480, 300, i % 3);
                    p.image(&view, fitted((1600.0, 1000.0), picture(c)), 0.0);
                }
            });
        }
    }

    #[test]
    #[ignore = "a picture for the README"]
    fn picture_alt_tab() {
        use crate::ui::painter::shot;
        let looks = [
            ("Holiday photos", '\u{EB9F}', Rgba(0xE0, 0x5A, 0x8A, 0xFF)),
            ("Weekend trip - Maps", '\u{E707}', Rgba(0x3A, 0xA6, 0x55, 0xFF)),
            ("Evening Lights - Music", '\u{E8D6}', Rgba(0xE5, 0x4B, 0x4B, 0xFF)),
        ];
        let size = (1100.0, 460.0);
        let card = (430.0, carousel::HEAD + 430.0 * 0.6 + carousel::PAD);
        shot::clear("alt-tab", size.0 as u32, size.1 as u32, |p| {
            let mut all: Vec<(usize, f32, Spot)> = (0..3).map(|i| (i, i as f32 - 1.0)).map(|(i, d)| (i, d, spot(d, card, (size.0 / 2.0, size.1 / 2.0), 1.0))).collect();
            all.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
            let icons: Vec<_> = looks.iter().map(|(_, glyph, own)| shot::app_icon(p, 96, *glyph, *own)).collect();
            let views: Vec<_> = [1, 0, 2].map(|k| shot::landscape(p, 960, 600, k)).into();
            for (i, d, c) in all {
                let (title, _, own) = looks[i];
                let item = Item { hwnd: 1, title: title.into(), icon: String::new(), thumb: None, size: (1600.0, 1000.0) };
                draw_card(p, &item, d, c, &(Some(icons[i].clone()), Some(own)));
                p.image(&views[i], fitted((1600.0, 1000.0), picture(c)), 4.0);
            }
        });
    }

    /// Goes through the real windows and back to the one in front (Esc), so
    /// nothing changes. Keeps one very small picture of the screen (NP_SHOTS),
    /// too small to read. Run: cargo test live_the_windows -- --ignored --nocapture
    #[test]
    #[ignore = "shows Alt+Tab on screen for a while"]
    fn live_the_windows_glide_past() {
        use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage};
        let _queue = crate::ui_thread().unwrap();
        let dev = RenderDevice::new().unwrap();
        let cfg = Config::default();
        SWITCHER.with(|s| *s.borrow_mut() = Some(Switcher::start(&cfg, &dev).unwrap()));
        let pump = |ms: u64| {
            let until = Instant::now() + std::time::Duration::from_millis(ms);
            let mut m = MSG::default();
            let (mut frames, mut longest, mut sum) = (0, 0.0f32, 0.0f32);
            while Instant::now() < until {
                while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                    // Alt isn't really held: the watch would end it.
                    if m.message == WM_TIMER && m.wParam.0 == TIMER_WATCH {
                        continue;
                    }
                    let t = Instant::now();
                    unsafe {
                        let _ = TranslateMessage(&m);
                        DispatchMessageW(&m);
                    }
                    if m.message == WM_APP_FRAME {
                        frames += 1;
                        let ms = t.elapsed().as_secs_f32() * 1000.0;
                        (longest, sum) = (longest.max(ms), sum + ms);
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            println!("{ms} ms: {frames} frames, {:.1} ms each, the longest {longest:.1} ms", sum / frames.max(1) as f32);
        };
        let front = winwatch::foreground();
        let say = |s: Says| SWITCHER.with(|w| w.borrow_mut().as_mut().unwrap().on_key(s));
        let t = Instant::now();
        say(Says::Next);
        println!("the windows were read in {} ms", t.elapsed().as_millis());
        pump(700);
        let n = SWITCHER.with(|w| w.borrow().as_ref().unwrap().list.len());
        let pictures = SWITCHER.with(|w| w.borrow().as_ref().unwrap().show.as_ref().map(|s| s.items.iter().filter(|i| i.thumb.is_some()).count()));
        println!("{n} windows, {pictures:?} with a live picture");
        if let (Some(dir), Some(m)) = (std::env::var_os("NP_SHOTS"), monitors::cursor_monitor()) {
            const EACH: usize = 6;
            let shot = crate::tools::capture::grab(m.rect).unwrap();
            let (w, h) = (m.rect.width() as usize, m.rect.height() as usize);
            let small: Vec<u8> = (0..h / EACH).flat_map(|y| (0..w / EACH).flat_map(move |x| [(y * EACH * w + x * EACH) * 4; 4].into_iter().enumerate().map(|(k, i)| i + k))).map(|i| shot.px[i]).collect();
            std::fs::write(std::path::Path::new(&dir).join(format!("live-switch-{}x{}.raw", w / EACH, h / EACH)), small).unwrap();
        }
        for _ in 0..3 {
            say(Says::Next);
            pump(160);
        }
        pump(500);
        say(Says::Cancel);
        pump(200);
        assert!(SWITCHER.with(|w| w.borrow().as_ref().unwrap().show.is_none()));
        assert_eq!(winwatch::foreground(), front, "Esc leaves everything as it was");
        SWITCHER.with(|s| *s.borrow_mut() = None);
    }

    #[test]
    fn the_window_in_front_comes_first_also_under_one_always_on_top() {
        let w = |h: isize| (h, String::new(), String::new());
        let mut list = vec![w(9), w(1), w(2)];
        assert!(front_first(&mut list, Some(1)));
        assert_eq!(list.iter().map(|x| x.0).collect::<Vec<_>>(), [1, 9, 2]);
        assert!(!front_first(&mut list, Some(77)), "the desktop");
        assert!(!front_first(&mut list, None));
        assert_eq!(list[0].0, 1);
    }

    #[test]
    fn a_picture_flies_from_its_card_to_its_window() {
        let (a, b) = (RectF { x: 100.0, y: 100.0, w: 200.0, h: 100.0 }, RectF { x: 0.0, y: 0.0, w: 1000.0, h: 500.0 });
        assert_eq!(between(a, b, 0.0), a);
        assert_eq!(between(a, b, 1.0), b);
        assert_eq!(between(a, b, 0.5).w, 600.0);
    }
}
