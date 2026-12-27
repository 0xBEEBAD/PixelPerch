//! Times in Turkish ("yarın saat 3'te toplantı"), put into the English words
//! `words.rs` reads. Only while PixelPerch speaks Turkish: "on", "at" and
//! "15.30" mean other things in other languages.

use super::dates::Day;
use super::glued::{Clock, Found, GLUE, Part, on_the_day, say};
use super::words::{DAY_MIN, next_date};

const WEEKDAYS: [&str; 7] = ["pazartesi", "sali", "carsamba", "persembe", "cuma", "cumartesi", "pazar"];
const MONTHS: [&str; 12] = ["ocak", "subat", "mart", "nisan", "mayis", "haziran", "temmuz", "agustos", "eylul", "ekim", "kasim", "aralik"];
const ONES: [&str; 9] = ["bir", "iki", "uc", "dort", "bes", "alti", "yedi", "sekiz", "dokuz"];
const TENS: [&str; 5] = ["on", "yirmi", "otuz", "kirk", "elli"];
/// Endings: "at", "to" and "from" a time. The first four say it is one.
const ENDINGS: [&str; 20] = ["te", "ta", "de", "da", "e", "a", "ye", "ya", "i", "u", "yi", "ten", "tan", "den", "dan", "teki", "daki", "ki", "ku", "deki"];
const AT: [&str; 4] = ["te", "ta", "de", "da"];
/// Parts of the day, and the hour meant by the word alone.
const PARTS: [(&[&str], (Part, i64)); 12] = [
    (&["gece", "yarisi"], (Part::Evening, 24)),
    (&["gece", "yarisinda"], (Part::Evening, 24)),
    (&["ogleden", "sonra"], (Part::Afternoon, 15)),
    (&["ogleden", "once"], (Part::Morning, 9)),
    (&["sabah"], (Part::Morning, 9)),
    (&["sabahleyin"], (Part::Morning, 9)),
    (&["oglen"], (Part::Noon, 12)),
    (&["ogle"], (Part::Noon, 12)),
    (&["ogleyin"], (Part::Noon, 12)),
    (&["aksam"], (Part::Evening, 20)),
    (&["aksamleyin"], (Part::Evening, 20)),
    (&["gece"], (Part::Evening, 22)),
];
/// "akşam yemeği", "sabah namazı": the part of the day belongs to the thing.
const THINGS: [&str; 8] = ["yeme", "kahvalti", "namaz", "ezan", "haber", "sporu", "uyku", "vardiya"];
/// What a number can count: no time stands before these.
const COUNTED: [&str; 34] = [
    "kisi", "tane", "adet", "kilo", "kg", "gram", "gr", "litre", "lt", "l", "tl", "lira", "₺", "$", "€", "euro", "dolar", "usd", "eur", "gun", "hafta", "ay",
    "yil", "yas", "saat", "dakika", "dk", "sayfa", "bardak", "paket", "km", "metre", "m", "%",
];
/// Words after a time that belong to it; "3 gibi" is "around 3".
const AFTER: [&str; 5] = ["gibi", "civari", "civarinda", "kadar", "itibaren"];
const AROUND: [&str; 3] = ["gibi", "civari", "civarinda"];

/// A letter as Turkish keyboards and others without its signs write it.
fn plain(c: char) -> char {
    match c {
        'ı' | 'I' | 'İ' => 'i',
        'ş' | 'Ş' => 's',
        'ç' | 'Ç' => 'c',
        'ğ' | 'Ğ' => 'g',
        'ö' | 'Ö' => 'o',
        'ü' | 'Ü' => 'u',
        '’' | 'ʼ' | '‘' | '`' => '\'',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

struct Text(Vec<String>);

impl Text {
    fn at(&self, i: usize) -> &str {
        self.0.get(i).map_or("", String::as_str)
    }

    fn before(&self, i: usize) -> &str {
        i.checked_sub(1).map_or("", |b| self.at(b))
    }

    /// These words one after another from `i`; where it goes on.
    fn has(&self, i: usize, words: &[&str]) -> Option<usize> {
        words.iter().enumerate().all(|(n, w)| self.at(i + n) == *w).then_some(i + words.len())
    }

    fn counted(&self, i: usize) -> bool {
        COUNTED.contains(&self.at(i))
    }
}

/// The ending of `word` after `stem`: "" , "ya" of "cumaya" or "cuma'ya".
fn ending<'a>(word: &'a str, stem: &str) -> Option<&'a str> {
    let rest = word.strip_prefix(stem)?;
    let rest = rest.strip_prefix('\'').unwrap_or(rest);
    (rest.is_empty() || ENDINGS.contains(&rest)).then_some(rest)
}

/// A number in words, with its ending: "üçte", "on bir", "yirmi beş".
fn in_words(t: &Text, i: usize) -> Found<(i64, String)> {
    let of = |names: &[&str], word: &str| names.iter().enumerate().find_map(|(n, w)| Some((n as i64 + 1, ending(word, w)?.to_string())));
    let Some((ten, end)) = of(&TENS, t.at(i)) else { return of(&ONES, t.at(i)).map(|found| (found, i + 1)) };
    Some(match of(&ONES, t.at(i + 1)).filter(|_| end.is_empty()) {
        Some((n, end)) => ((ten * 10 + n, end), i + 2),
        None => ((ten * 10, end), i + 1),
    })
}

/// "15:30", "15.30'da", "3'te", "9 buçukta". `led`: after "saat" or a part of
/// the day, where less will do.
fn clock(t: &Text, i: usize, part: Option<Part>, led: bool) -> Found<Clock> {
    let word = t.at(i);
    let digits = word.bytes().take_while(u8::is_ascii_digit).count();
    let (h, m, end, next, sure) = if (1..=2).contains(&digits) {
        let (h, rest) = (word[..digits].parse().ok()?, &word[digits..]);
        let pair = |s: &str| s.get(..2).filter(|p| p.bytes().all(|b| b.is_ascii_digit())).and_then(|p| p.parse::<i64>().ok()).filter(|m| *m < 60);
        let (m, rest, sure) = match (rest.chars().next(), rest.get(1..).and_then(pair)) {
            (Some(':'), Some(m)) => (m, &rest[3..], true),
            // As Turkish writes it; "3.50 TL" and "sürüm 14.04" are none.
            (Some('.'), Some(m)) => (m, &rest[3..], digits == 2 && m % 5 == 0 && !t.counted(i + 1)),
            _ => (0, rest, false),
        };
        (h, m, ending(rest, "")?.to_string(), i + 1, sure)
    } else {
        // "beşte" by itself, but not "birde" (also), "onda" (on it) and "üçte biri".
        let sure = |h: i64, end: &str, next: usize| (2..10).contains(&h) && AT.contains(&end) && !t.at(next).starts_with("bir");
        let ((h, end), next) = in_words(t, i).filter(|((h, end), next)| led || sure(*h, end, *next))?;
        (h, 0, end, next, false)
    };
    if h > 24 {
        return None;
    }
    let at = |e: &str| AT.contains(&e);
    if m == 0 && !sure && end.is_empty() && let Some(tail) = ending(t.at(next), "bucuk") {
        return (led || at(tail) || !t.counted(next + 1)).then(|| on_the_day(h, 30, part)).flatten().map(|c| (c, next + 1));
    }
    let until = !end.is_empty() && t.at(next) == "kadar";
    let around = AROUND.contains(&t.at(next));
    // "saat 3 te": the ending may stand by itself.
    let next = if end.is_empty() && (led || sure) && at(t.at(next)) { next + 1 } else { next };
    (sure || at(&end) || until || around || (led && !t.counted(next))).then(|| on_the_day(h, m, part)).flatten().map(|c| (c.written(word.starts_with('0')), next))
}

/// A part of the day at `i`: the hour by itself, and the end of the word.
fn part(t: &Text, i: usize) -> Found<(Part, i64)> {
    PARTS.iter().find_map(|(words, v)| {
        let last = words.len() - 1;
        let end = t.has(i, &words[..last])?;
        // "cuma akşamı", "salı gecesi", "akşama".
        let tail = t.at(end).strip_prefix(words[last])?;
        ["", "i", "a", "si", "ye", "u"].contains(&tail).then_some((*v, end + 1))
    })
}

/// "10 dakika sonra", "yarım saat sonra", "bir buçuk saat sonra": minutes.
fn soon(t: &Text, i: usize) -> Found<i64> {
    let each = |unit: &str| match unit {
        "dakika" | "dk" => Some(1),
        "saat" => Some(60),
        "gun" => Some(DAY_MIN),
        "hafta" => Some(7 * DAY_MIN),
        _ => None,
    };
    if let Some(end) = t.has(i, &["yarim", "saat", "sonra"]) {
        return Some((30, end));
    }
    let word = t.at(i).replace(',', ".");
    let tenths = match word.split_once('.') {
        Some((a, b)) if b.len() == 1 => a.parse::<i64>().ok()? * 10 + b.parse::<i64>().ok()?,
        Some(_) => return None,
        None => word.parse::<i64>().unwrap_or(0).checked_mul(10)?,
    };
    let (tenths, at) = if tenths > 0 { (tenths, i + 1) } else { in_words(t, i).filter(|((_, end), _)| end.is_empty()).map(|((n, _), at)| (n * 10, at))? };
    let (tenths, at) = if t.at(at) == "bucuk" { (tenths + 5, at + 1) } else { (tenths, at) };
    let minutes = tenths.checked_mul(each(t.at(at))?)? / 10;
    (t.at(at + 1) == "sonra" && (1..=36_500 * DAY_MIN).contains(&minutes)).then_some((minutes, at + 2))
}

/// The weekday `word` names.
fn weekday(word: &str) -> Option<i64> {
    // "pazar" is in "pazartesi" too, but what is left of it is no ending.
    // "Cuma'yı ara" is about somebody of that name.
    WEEKDAYS.iter().position(|d| ending(word, d).is_some_and(|e| !["yi", "i"].contains(&e))).map(|n| n as i64)
}

fn day(t: &Text, i: usize, today: Day) -> Found<i64> {
    let word = t.at(i);
    for (name, ahead) in [("bugun", 0), ("yarin", 1)] {
        if ending(word, name).is_some() {
            return Some(if ahead == 1 && ending(word, name) == Some("dan") && t.at(i + 1) == "sonra" { (2, i + 2) } else { (ahead, i + 1) });
        }
    }
    if let Some(end) = t.has(i, &["obur", "gun"]) {
        return Some((2, end));
    }
    let now = i64::from(today.weekday());
    let (week, at) = match word {
        "haftaya" => (Some(7 - now), i + 1),
        "gelecek" | "onumuzdeki" if t.at(i + 1) == "hafta" => (Some(7 - now), i + 2),
        "gelecek" | "onumuzdeki" | "bu" => (None, i + 1),
        _ => (None, i),
    };
    if let Some(d) = weekday(t.at(at)) {
        let named = ["gunu", "gunune"].contains(&t.at(at + 1));
        let end = at + 1 + usize::from(named);
        // "pazar" is a market as well: something has to say that it's the day.
        let sure = d != 6 || named || at > i || part(t, end).is_some() || lead(t, end, None).is_some() || lead_before(t, i);
        let ahead = match (week, word) {
            (Some(monday), _) => monday + d,
            (None, "bu") => (d - now).rem_euclid(7),
            // As in English: named on the day itself, it is the next one.
            _ => (d - now - 1).rem_euclid(7) + 1,
        };
        return sure.then_some((ahead, end));
    }
    date(t, i, today)
}

/// "25 Aralık", "5 Ocak'ta", "25 Aralık 2026", "ayın 15'inde", as days from today.
fn date(t: &Text, i: usize, today: Day) -> Found<i64> {
    let number = |w: &str| w.parse::<u8>().ok().filter(|d| (1..=31).contains(d));
    if t.at(i) == "ayin" {
        let word = t.at(i + 1);
        let digits = word.bytes().take_while(u8::is_ascii_digit).count();
        let (d, tail) = (number(&word[..digits])?, &word[digits..]);
        let known = ["", "'i", "'si", "'u", "'inde", "'sinde", "'unda", "'ine", "'sine", "'una", "'ndan"].contains(&tail);
        let ahead = (0..=62).find(|n| Day::from_number(today.number() + n).day == d)?;
        return known.then_some((ahead, i + 2));
    }
    let d = number(t.at(i))?;
    let month = MONTHS.iter().position(|m| ending(t.at(i + 1), m).is_some())? as u8 + 1;
    let year = t.at(i + 2).parse::<i32>().ok().filter(|y| (2020..=2120).contains(y));
    let from = year.map_or(today, |year| Day { year, month, day: 1 });
    let found = next_date(month, d, from)?;
    let ahead = found.number() - today.number();
    let end = i + 2 + usize::from(year.is_some());
    // "22 Aralık Salı": the same day again.
    let end = end + usize::from(weekday(t.at(end)).is_some());
    (ahead >= 0 && year.is_none_or(|y| y == found.year)).then_some((ahead, end))
}

/// "saat" and the time after it, or the time alone.
fn lead(t: &Text, i: usize, part: Option<Part>) -> Found<Clock> {
    if t.at(i) == "saat" { clock(t, i + 1, part, true) } else { clock(t, i, part, part.is_some()) }
}

/// Whether a time ends right before `i`: "15:30 pazar".
fn lead_before(t: &Text, i: usize) -> bool {
    i > 0 && (clock(t, i - 1, None, false).is_some_and(|(_, end)| end == i) || (i > 1 && lead(t, i - 2, None).is_some_and(|(_, end)| end == i)))
}

/// A part of the day with the time in it, or the time alone. `alone`: the
/// part will do. The last value: how many of its words stay in the text.
fn time(t: &Text, i: usize, alone: bool) -> Found<(Clock, bool)> {
    let Some(((p, hour), end)) = part(t, i) else { return lead(t, i, None).map(|(c, end)| ((c, false), end)) };
    if let Some((c, end)) = lead(t, end, Some(p)) {
        return Some(((c, false), end));
    }
    let thing = THINGS.iter().any(|w| t.at(end).starts_with(w));
    alone.then_some(((Clock { minute: hour * 60, either: false }, thing), end))
}

/// What was found at a place: in English, whether it has a day and a time,
/// and whether its words stay.
type Said = (String, bool, bool, bool);

fn here(t: &Text, i: usize, today: Day, alone: bool, (has_day, has_time): (bool, bool)) -> Found<Said> {
    if !has_day && !has_time && let Some((m, end)) = soon(t, i) {
        if m % DAY_MIN != 0 {
            return Some(((format!("in {m} minutes"), true, true, false), end));
        }
        return Some(with_time(t, m / DAY_MIN, end, alone));
    }
    if !has_day && let Some((ahead, end)) = day(t, i, today) {
        return Some(if has_time { ((say(Some(ahead), None), true, false, false), end) } else { with_time(t, ahead, end, alone) });
    }
    if has_time {
        return None;
    }
    // "bu akşam"; "akşam" alone only at the start or the end.
    let (at, named) = if !has_day && t.at(i) == "bu" { (i + 1, true) } else { (i, false) };
    let edge = |end: usize| i == 0 || end >= t.0.len();
    let ((c, thing), end) = time(t, at, alone)?;
    let bare = part(t, at).is_some_and(|(_, on)| on == end);
    if (named && !bare && part(t, at).is_none()) || (bare && !named && !has_day && (thing || !edge(end))) {
        return None;
    }
    Some(((say(named.then_some(0), Some(c)), named, true, thing), end))
}

/// The day, and the time if it stands right after it.
fn with_time(t: &Text, ahead: i64, end: usize, alone: bool) -> (Said, usize) {
    match time(t, end, alone) {
        // "yarın akşam yemeği": in the evening, and still a dinner.
        Some(((c, true), _)) => ((say(Some(ahead), Some(c)), true, true, false), end),
        Some(((c, false), end)) => ((say(Some(ahead), Some(c)), true, true, false), end),
        None => ((say(Some(ahead), None), true, false, false), end),
    }
}

/// "dün", "geçen cuma": over, with the time after it.
fn over(t: &Text, i: usize) -> Option<usize> {
    let end = match t.at(i) {
        "dun" | "dunku" => i + 1,
        "gecen" if t.at(i + 1) == "hafta" || weekday(t.at(i + 1)).is_some() => i + 2,
        _ => return None,
    };
    Some(time(t, end, true).map_or(end, |(_, on)| on))
}

/// `text` with the first day and the first time in it said in English.
pub fn in_english(text: &str, today: Day) -> String {
    let typed: Vec<&str> = text.split_whitespace().collect();
    let t = Text(typed.iter().map(|w| w.trim_end_matches([',', ';', '!', '?', '.', ':']).chars().map(plain).collect()).collect());
    let alone = !(0..typed.len()).any(|i| lead(&t, i, None).is_some() || part(&t, i).is_some_and(|((p, _), end)| lead(&t, end, Some(p)).is_some()));
    let (mut out, mut has_day, mut has_time) = (Vec::new(), false, false);
    let mut i = 0;
    while i < typed.len() {
        let past = over(&t, i);
        // "her cuma": one reminder is set, and the words say what was meant.
        let every = usize::from(t.at(i) == "her");
        let found = past.is_none().then(|| here(&t, i + every, today, alone, (has_day, has_time))).flatten();
        let Some(((said, d, c, stays), end)) = found else {
            let end = past.unwrap_or(i + 1);
            // Marked, so that "at" (throw) and "on" (ten) aren't read in English.
            out.extend(typed[i..end].iter().map(|w| if w.bytes().any(|b| b.is_ascii_digit()) && past.is_none() { w.to_string() } else { format!("{w}{GLUE}") }));
            i = end;
            continue;
        };
        (has_day, has_time) = (has_day || d, has_time || c);
        if every == 1 || stays {
            out.extend(typed[i..end].iter().map(|w| format!("{w}{GLUE}")));
        }
        out.push(said);
        i = end + usize::from(AFTER.contains(&t.at(end)));
    }
    if has_day || has_time { out.join(" ") } else { text.into() }
}

/// The first letter as Turkish has it: "ilaç" is "İlaç", not "Ilaç".
pub fn capital(s: &str) -> Option<String> {
    s.strip_prefix('i').map(|rest| format!("İ{rest}"))
}
