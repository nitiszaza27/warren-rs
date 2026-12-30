//! Files that are sent to somebody: a song, a PDF, something packed. In what is written they lie as a key like a photo's, "file:<where>|<what>|<bytes>|<name>";
//! once said, the message has it as a `Paper`. It is a card with its name and how large it is; a press opens it, a song is heard where it is, and beside
//! it stands how to keep it.
use super::{clip::film, *};
use crate::data::Paper;

/// The server takes no more (shared/limits.ts, "attachment").
pub(super) const MOST: u64 = 25 << 20;
/// How long a clip may be: in a talk, and everywhere else (shared/limits.ts, "post").
const LONG: [f32; 2] = [60.0, 30.0];
/// What stands beside a name: the sign of what it is, or what makes it sound.
const TILE: f32 = 40.0;
fn name_look(max: f32) -> Look { Look { size: 14.0, bold: true, max, ..Look::default() } }

pub(super) fn laid(p: &Paper) -> String { format!("file:{}|{}|{}|{}", p.at, p.kind, p.size, p.name) }
pub(super) fn of(key: &str) -> Option<Paper> { let mut p = key.strip_prefix("file:")?.splitn(4, '|'); let (at, kind, size) = (p.next()?, p.next()?, p.next()?.parse().ok()?); Some(Paper { name: p.next()?.into(), kind: kind.into(), size, at: at.into(), long: 0.0 }) }
/// "2.4 MB"
pub(super) fn much(n: u64) -> String { match n { 0..1024 => format!("{n} B"), 1024..1_048_576 => format!("{} KB", (n as f32 / 1024.0).round() as u32), _ => format!("{:.1} MB", n as f32 / 1_048_576.0) } }
/// What it is, in the letters at the end of its name: "PDF".
fn ends(p: &Paper) -> String { p.name.rsplit_once('.').map(|e| e.1).filter(|e| (1..=5).contains(&e.len()) && e.bytes().all(|b| b.is_ascii_alphanumeric())).unwrap_or(p.kind.rsplit('/').next().unwrap_or("")).to_uppercase() }
fn sounds(p: &Paper) -> bool { p.kind.starts_with("audio/") }
fn clock(s: f32) -> String { let s = s.max(0.0) as u32; format!("{}:{:02}", s / 60, s % 60) }

impl App {
    /// Anything may be sent where one talks. Under a post it is a picture.
    pub(super) fn takes_papers(&self, to: To) -> bool { !matches!(to, To::Under(_)) }
    /// So many seconds of a film are taken for where the next one goes.
    pub fn film_long(&self) -> f32 { let talk = self.next_goal().map_or_else(|| self.taker().is_some(), |g| g.1); LONG[usize::from(!talk)] }
    /// A file is ready to be sent: `key` is where the shell keeps it.
    pub fn add_paper(&mut self, key: &str, name: &str, kind: &str, size: u64) {
        let to = self.goal_talk().or_else(|| self.taker()).filter(|to| self.takes_papers(*to)); let Some(to) = to else { self.arrives(None); return self.tell("ไฟล์ส่งได้ในแชท") };
        if size > MOST { self.arrives(None); return self.tell("ไฟล์ใหญ่ไป ส่งได้ไม่เกิน 25 MB"); } let name: String = name.chars().filter(|c| !c.is_control()).collect(); let all = laid(&Paper { name, kind: kind.replace('|', ""), size, at: key.replace('|', ""), long: 0.0 });
        if !self.arrives(Some(&all)) { let v = self.laid.entry(to).or_default(); if v.len() < write::MOST { v.push(all); } self.scribbled = Some(self.time); self.asks.push(Ask::Tick); let id = self.field_of(to); self.write_in(id); }
    }
    /// It was too large to be taken at all, and the shell has not even read it.
    pub fn paper_too_large(&mut self) { self.arrives(None); self.tell("ไฟล์ใหญ่ไป ส่งได้ไม่เกิน 25 MB"); }
    /// Whoever pressed wants to see it, or (`keep`) to have it.
    pub(super) fn paper_deed(&mut self, to: To, k: usize, keep: bool) {
        let Some(p) = self.house.talk(to).get(k).and_then(|m| m.paper.clone()) else { return }; if sounds(&p) && !keep { return self.hear_paper(&p); }
        self.asks.push(Ask::Paper { url: p.at, name: p.name, keep });
    }
    fn hear_paper(&mut self, p: &Paper) {
        let on = self.tune.playing && self.tune.url == p.at; if on { return self.hush(); } let at = if self.tune.url == p.at && self.tune.at + 0.5 < self.tune.length { self.tune.at } else { 0.0 }; self.hush(); self.clip_hushed(); if self.tune.url != p.at { self.tune = Tune { url: p.at.clone(), ..Tune::default() }; } self.tune.at = at; self.sound_of_paper(); self.asks.extend([Ask::Tick, Ask::Song { url: p.at.clone(), play: true, at }]);
    }
    /// The photo that is looked at, to have it: the whole of it, not the size it is shown in.
    pub(super) fn keep_photo(&mut self, n: u32) {
        let Some(key) = self.photos.get(n as usize).cloned() else { return }; let url = film(&key).map_or(clip::place(&key), |f| f.1); let url = if url.starts_with("/media/") { url.split('?').next().unwrap_or(url) } else { url }.to_string(); let end = url.split('?').next().and_then(|u| u.rsplit('/').next()?.rsplit_once('.')).map_or("jpg", |e| e.1).to_string(); self.asks.push(Ask::Paper { url, name: format!("warren.{end}"), keep: true });
    }
    /// Can it be had at all? (What the app brings along itself is no file.)
    pub(super) fn may_keep(&self, n: u32) -> bool { self.photos.get(n as usize).is_some_and(|k| k.starts_with("/media/") || k.starts_with("https://") || k.starts_with("my-")) }
    /// How it went. 0: it did not come; 1: it lies where this machine puts what was fetched; 2: it is open, or somebody chose where, and there is nothing to say.
    pub fn paper_is(&mut self, how: u32) { match how { 0 => self.tell("โหลดไฟล์นี้ไม่ได้ ลองอีกครั้ง"), 1 => self.tell("เก็บไว้ในโฟลเดอร์ดาวน์โหลดแล้ว"), _ => {} } }

    // ---- how it lies
    /// Does the second lie on one plate with the first? What somebody sends in one go is one thing, until something is said to a part of it.
    pub(super) fn on_one_plate(a: &Msg, b: &Msg) -> bool { a.paper.is_some() && b.paper.is_some() && a.text.is_empty() && a.marks.is_empty() && !a.edited && a.state != State::Failed && b.re.is_none() && b.card.is_none() }
    /// Its name on one line or two, so wide, and how high that is.
    fn on_two_lines(pen: &mut Pen, name: &str, max: f32) -> (String, f32) {
        let look = name_look(max); let one = pen.kit.ty.measure("ก", None, look).1; let mut fits = |t: &str| { let h = pen.kit.ty.measure(t, None, look).1; (h < one * 2.5).then_some(h) }; if let Some(h) = fits(name) { return (name.into(), h); }
        // (it keeps its end, which says what it is; what goes is in the middle)
        let (mut lo, mut hi) = (1, name.chars().count()); while hi - lo > 1 { let m = (lo + hi) / 2; if fits(&short(name, m)).is_some() { lo = m; } else { hi = m; } } let t = short(name, lo); let h = fits(&t).unwrap_or(one * 2.0); (t, h)
    }
    fn name_wide(w: f32) -> f32 { w - 10.0 - TILE - 10.0 - 44.0 }
    pub(super) fn paper_high(pen: &mut Pen, p: &Paper, w: f32) -> f32 { (Self::on_two_lines(pen, &p.name, Self::name_wide(w)).1 + 42.0).ceil().max(TILE + 20.0) }
    /// One file, or one of several on a plate: `more` says whether there is another over it and under it.
    pub(super) fn paper_card(&mut self, pen: &mut Pen, p: &Paper, r: [f32; 4], tint: [f32; 4], round: f32, more: [bool; 2], (to, k): (To, usize)) {
        let c = self.tone(); let own = sounds(p) && self.tune.url == p.at; let on = own && self.tune.playing;
        let clip = suit::held(pen, r); let [up, down] = more.map(|m| if m { round + 4.0 } else { 0.0 }); let plate = [r[0], r[1] - up, r[2], r[3] + up + down]; pen.flat(plate, c.lift, round, 0, 0.0, None); pen.flat(plate, c.line, round, 0, 1.0, None); pen.clip = clip;
        let l = r[0] + 20.0 + TILE; let mid = r[1] + r[3] / 2.0; if more[0] { pen.flat([l, r[1], r[0] + r[2] - l, 1.0], c.line, 0.0, 0, 0.0, None); } let w = Self::name_wide(r[2]); let (name, high) = Self::on_two_lines(pen, &p.name, w); let top = r[1] + (r[3] - high - 19.0) / 2.0; let tile = [r[0] + 10.0, mid - TILE / 2.0, TILE, TILE]; let at = [tile[0] + TILE / 2.0, mid];
        pen.text(l, top, &name, None, name_look(w), c.ink, 1.0); let foot = top + high + 2.0;
        if sounds(p) {
            // (a line that runs: what it really sounds like nobody knows before it was fetched, and a wave that was made up would be a lie)
            pen.flat(tile, tint, TILE / 2.0, 0, 0.0, None); pen.icon(at, if on { icons::PAUSE } else { icons::PLAY }, 18.0, super::bar::on(tint), 1.0);
            let long = if own && self.tune.length > 0.0 { self.tune.length } else { p.long }; let gone = if own && long > 0.0 { (self.tune.at / long).clamp(0.0, 1.0) } else { 0.0 }; let t = if gone > 0.0 { clock(self.tune.at) } else if long > 0.0 { clock(long.max(1.0).round()) } else { much(p.size) }; let look = Look { size: 12.5, side: Side::Right, ..Look::default() }; let tw = self.long(pen, &t, 12.5, false).max(28.0); pen.text(l + w, foot, &t, None, look, c.soft, 1.0);
            let (x, run, y) = (l, w - tw - 12.0, foot + 8.0); pen.flat([x, y - 1.5, run, 3.0], [c.soft[0], c.soft[1], c.soft[2], 0.35], 1.5, 0, 0.0, None); if gone > 0.0 { pen.flat([x, y - 1.5, (run * gone).max(3.0), 3.0], tint, 1.5, 0, 0.0, None); } pen.flat([x + run * gone - 4.5 * gone, y - 4.5, 9.0, 9.0], if gone > 0.0 { tint } else { super::bar::solid(c.soft) }, 4.5, 0, 0.0, None);
        } else { pen.icon(at, if p.kind.starts_with("video/") { icons::CAM } else { icons::PAPER }, 26.0, c.ink, 1.0); self.label(pen, [l, foot, w], &format!("{}, {}", ends(p), much(p.size)), 12.5, false, c.soft); }
        self.hot(pen, r, Act::Paper(to, k)); self.knob(pen, [r[0] + r[2] - 24.0, mid], icons::FETCH, 18.0, c.soft, Act::Fetch(to, k));
    }
    /// What it is besides its name, said in words: how long a sound is, how large anything else.
    pub(super) fn paper_said(p: &Paper) -> String { format!("{} {}", p.name, if sounds(p) && p.long > 0.0 { clock(p.long.max(1.0).round()) } else { much(p.size) }) }
    /// The same on the way out, over where one writes: small, and only what it is.
    pub(super) fn paper_tile(&mut self, pen: &mut Pen, p: &Paper, r: [f32; 4]) { let c = self.tone(); pen.flat(r, c.lift, 10.0, 0, 0.0, None); pen.flat(r, c.line, 10.0, 0, 1.0, None); pen.icon([r[0] + r[2] / 2.0, r[1] + 22.0], if sounds(p) { icons::MUSIC } else { icons::PAPER }, 22.0, c.ink, 1.0); let look = Look { size: 10.5, bold: true, side: Side::Centre, ..Look::default() }; let t = self.fit(pen, &ends(p), look, r[2] - 8.0); pen.text(r[0] + r[2] / 2.0, r[1] + 39.0, &t, None, look, c.soft, 1.0); }
}
/// A long name with so many letters of its beginning, and its end, which says what it is.
fn short(n: &str, first: usize) -> String { let c: Vec<char> = n.chars().collect(); let end = c.len().saturating_sub(9).max(first); if end <= first { return n.into(); } format!("{}…{}", c[..first].iter().collect::<String>(), c[end..].iter().collect::<String>()) }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn a_file_lies_among_what_is_written_as_a_key() { let p = Paper { name: "การบ้าน | จริงๆ.pdf".into(), kind: "application/pdf".into(), size: 2_500_000, at: "my-1.pdf".into(), long: 0.0 }; assert_eq!(of(&laid(&p)), Some(p.clone())); assert_eq!((of("my-1#1.0"), of("file:x")), (None, None)); assert_eq!((ends(&p).as_str(), much(p.size), much(900), much(2048)), ("PDF", "2.4 MB".into(), "900 B".into(), "2 KB".into())); assert_eq!(ends(&Paper { name: "เพลง".into(), kind: "audio/mpeg".into(), ..p }), "MPEG"); }
    #[test] fn a_long_name_keeps_its_end() { let n = short("รายงานกลุ่มวิชาสังคมฉบับสุดท้ายจริงๆแล้ว_final_v7.pdf", 12); assert_eq!((n.ends_with("l_v7.pdf"), n.chars().count()), (true, 22), "{n}"); assert_eq!(short("a.pdf", 12), "a.pdf"); }
}
