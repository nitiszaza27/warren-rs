//! What time it is, the way people say it. No system calendar: a shell hands in the milliseconds and how far from Greenwich it is.
use crate::say::Lang;

/// A moment on the wall: year, month 1-12, day, hour, minute, weekday (0 Sunday), and which day it is counted from 1970.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall { pub y: i64, pub m: usize, pub d: u32, pub h: u32, pub min: u32, pub wd: usize, pub day: i64 }
pub fn wall(ms: i64, tz: i32) -> Wall {
    let s = ms.div_euclid(1000) + tz as i64 * 60; let day = s.div_euclid(86_400); let t = s.rem_euclid(86_400);
    // days to a date (Howard Hinnant, civil_from_days)
    let z = day + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    Wall { y: yoe + era * 400 + i64::from(m <= 2), m: m as usize, d: (doy - (153 * mp + 2) / 5 + 1) as u32, h: (t / 3600) as u32, min: (t / 60 % 60) as u32, wd: (day + 4).rem_euclid(7) as usize, day }
}
pub fn hm(ms: i64, tz: i32) -> String { let w = wall(ms, tz); format!("{:02}:{:02}", w.h, w.min) }

const MONTH: [[&str; 12]; 2] = [["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย.", "ก.ค.", "ส.ค.", "ก.ย.", "ต.ค.", "พ.ย.", "ธ.ค."], ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]];
const WEEK: [[&str; 7]; 2] = [["อาทิตย์", "จันทร์", "อังคาร", "พุธ", "พฤหัส", "ศุกร์", "เสาร์"], ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"]];
/// The leaf of a calendar for that day: the weekday, the day, the month and its year.
pub fn leaf(w: Wall, lang: Lang) -> [String; 3] { [WEEK[l(lang)][w.wd].into(), w.d.to_string(), format!("{} {}", MONTH[l(lang)][w.m - 1], if lang == Lang::Thai { w.y + 543 } else { w.y })] }
fn l(lang: Lang) -> usize { usize::from(lang == Lang::English) }
/// A month by its short name, the first one 0.
pub fn month(m: usize, lang: Lang) -> &'static str { MONTH[l(lang)][m % 12] }
fn date(w: Wall, now: Wall, lang: Lang) -> String { let m = MONTH[l(lang)][w.m - 1]; let y = if w.y == now.y { String::new() } else if lang == Lang::Thai { format!(" {}", w.y + 543) } else { format!(" {}", w.y) }; if lang == Lang::Thai { format!("{} {m}{y}", w.d) } else { format!("{m} {}{}", w.d, if y.is_empty() { y } else { format!(",{y}") }) } }

/// How long ago, as short as it can be said: for a list, a post, a story.
pub fn ago(ms: i64, now: i64, tz: i32, lang: Lang) -> String {
    if ms == 0 { return String::new(); }
    let (th, min) = (lang == Lang::Thai, (now - ms).max(0) / 60_000); let (a, b) = (wall(ms, tz), wall(now, tz));
    match min {
        0 => if th { "เมื่อกี้".into() } else { "now".into() }, 1..=59 => if th { format!("{min} นาที") } else { format!("{min}m") }, 60..=1439 => if th { format!("{} ชม.", min / 60) } else { format!("{}h", min / 60) },
        _ if b.day - a.day < 7 => { let d = (b.day - a.day).max(1); if d == 1 { if th { "เมื่อวาน".into() } else { "yesterday".into() } } else if th { format!("{d} วัน") } else { format!("{d}d") } }
        _ => date(a, b, lang),
    }
}
/// In a list of conversations: the time if it was today, else the day.
pub fn list(ms: i64, now: i64, tz: i32, lang: Lang) -> String {
    if ms == 0 { return String::new(); }
    let (a, b) = (wall(ms, tz), wall(now, tz)); let th = lang == Lang::Thai;
    match b.day - a.day { ..=0 => hm(ms, tz), 1 => if th { "เมื่อวาน".into() } else { "Yesterday".into() }, 2..=6 => WEEK[l(lang)][a.wd].into(), _ => date(a, b, lang) }
}
/// Something that is still to come: how long it lasts, up to when.
pub fn until(ms: i64, now: i64, tz: i32, lang: Lang) -> String {
    let (a, b) = (wall(ms, tz), wall(now, tz)); let th = lang == Lang::Thai; let t = hm(ms, tz);
    match a.day - b.day { ..=0 => if th { format!("ถึง {t}") } else { format!("until {t}") }, 1 => if th { format!("ถึงพรุ่งนี้ {t}") } else { format!("until tomorrow {t}") }, 2..=6 => if th { format!("ถึงวัน{} {t}", WEEK[0][a.wd]) } else { format!("until {} {t}", WEEK[1][a.wd]) }, _ => format!("{} {}", if th { "ถึง" } else { "until" }, date(a, if a.day - b.day < 180 { Wall { y: a.y, ..b } } else { b }, lang)) }
}
/// A day of the week, Monday first: short, and as one letter or two.
pub fn short(k: u8, lang: Lang) -> &'static str { [["จ.", "อ.", "พ.", "พฤ.", "ศ.", "ส.", "อา."], ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]][l(lang)][usize::from(k % 7)] }
pub fn called(k: u8, lang: Lang) -> &'static str { WEEK[l(lang)][usize::from(k + 1) % 7] }
pub fn letter(k: u8, lang: Lang) -> &'static str { [["จ", "อ", "พ", "พฤ", "ศ", "ส", "อา"], ["M", "T", "W", "T", "F", "S", "S"]][l(lang)][usize::from(k % 7)] }
/// The date itself, however near it is.
pub fn dated(ms: i64, now: i64, tz: i32, lang: Lang) -> String { date(wall(ms, tz), wall(now, tz), lang) }
/// Over the first thing said on a day.
pub fn day(ms: i64, now: i64, tz: i32, lang: Lang) -> String {
    let (a, b) = (wall(ms, tz), wall(now, tz)); let th = lang == Lang::Thai;
    match b.day - a.day { ..=0 => if th { "วันนี้".into() } else { "Today".into() }, 1 => if th { "เมื่อวาน".into() } else { "Yesterday".into() }, 2..=6 => if th { format!("วัน{}", WEEK[0][a.wd]) } else { WEEK[1][a.wd].into() }, _ => date(a, b, lang) }
}

#[cfg(test)] mod test {
    use super::*;
    #[test] fn days_are_counted_right() {
        // 2026-12-23 00:10 in Bangkok
        let t = 1_797_959_400_000; let w = wall(t, 420); assert_eq!((w.y, w.m, w.d, w.h, w.min, w.wd), (2026, 12, 23, 0, 10, 3));
        assert_eq!(wall(0, 0), Wall { y: 1970, m: 1, d: 1, h: 0, min: 0, wd: 4, day: 0 }); let l = wall(951_782_400_000, 0); assert_eq!((l.y, l.m, l.d), (2000, 2, 29));
        let th = Lang::Thai; let h = 3_600_000;
        assert_eq!([ago(t, t, 420, th), ago(t - 5 * 60_000, t, 420, th), ago(t - 3 * h, t, 420, th), ago(t - 30 * h, t, 420, th), ago(t - 72 * h, t, 420, th), ago(t - 400 * 24 * h, t, 420, th)], ["เมื่อกี้", "5 นาที", "3 ชม.", "2 วัน", "3 วัน", "18 พ.ย. 2568"].map(String::from));
        assert_eq!((list(t - 60_000, t, 420, th), list(t - 11 * 60_000, t, 420, th), day(t - 2 * 24 * h, t, 420, th), day(t - 9 * 24 * h, t, 420, Lang::English)), ("00:09".into(), "เมื่อวาน".into(), "วันจันทร์".into(), "Dec 14".into()));
    }
}
