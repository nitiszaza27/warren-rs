//! Dressing your page by hand. Whatever is on it can be taken: the parts of the year, and what you put there yourself. Press
//! it and it has four corners: away with it, change it, in front or behind, larger and turned. Drag it and it goes. At the
//! foot are the year and five things to add, and that is all there is. Every change is one of the operations of engine/page,
//! the same an AI would send, so what hands did is checked, undone and sent like anything else (keep.rs sends it).
use super::{bar::{Slot, solid}, era::hue, stuck::{Lay, Stood, shifts}, suit::Year, *};
use crate::{board::{self, Board, Flow, What as Put, holds}, settle};
use warren_page::{Kind, Op, Page, Which};
mod theirs;
pub(super) mod quick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner { Off, Write, Layer, Turn }
/// What lies open over the foot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tray { #[default] None, Years, Stickers, Link, Song, /// what lies behind the page, and whom it shows (dress/theirs.rs)
    Ground, Friends, /// parts that were put away
    Away }
/// A song that is a file of theirs, and none of those that came with the app: under another name it is still that one.
fn own_file(s: &warren_page::Song) -> bool { !s.url.is_empty() && !warren_page::web(&s.url) && !s.url.starts_with("song/") && !s.by.ends_with("Warren") }
/// Pressing it does this to your page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do { /// something on the page, by its number in `Lay::all`
    Take(usize), Corner(Corner), Open(Tray), Undo, Redo, /// away from it, and nobody sees what was tried
    Leave, Photo, Words, Sticker(usize), /// one of the stamps of the card
    Stamp(usize), /// from the page about the card: one's page, with the stamps at hand
    Stamps, /// in the tray of stickers: they are stuck on, or fall over the page; and the one that is to fall
    Rains(bool), Fall(usize), /// how words, links and photos look
    Face(usize), /// the photo on the page is to be theirs everywhere
    Mine, Ink(usize), Cut(usize), Frame(usize), Hue, Stick, Play, /// a part that was put away is there again; a part goes back to where the year has it
    Back(usize), Home, /// what lies behind the page: one of those there are, or a photo to be chosen
    Ground(usize), Behind, /// one of your friends is shown on the page, or not any more
    Friend(usize), /// a song that is a file of yours; and no song
    File, Silent, /// one of the songs that were found by their name
    Found(usize), /// the photo in a place: moved about in it, how close it is, done with that; and off the page
    Lay, Close, Laid, Bare, /// the letters words of the page are set in
    Set(usize), /// one of the few things a new page asks for, and everything there is to dress it with (dress/quick.rs)
    Row(usize), All, /// let your own AI do it: how it gets here, and which ones may
    Ai }
/// Something in a part that is somebody's to change: words, or a photo.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Inner { Words(String), Photo(String) }
/// A step while dressing: the page as it was before it (or, one that was taken back, as it is after it), and what it did. Nothing: the page became another one as a whole.
#[derive(Clone, Debug, Default)]
struct Step { page: Page, ops: Vec<Op> }
/// What a hand is doing now. Nothing of it is kept before the hand lets go: `before` is the page as it was, `op` what became of it since.
struct Live { before: Page, op: Option<Op>, /// the rest of the page, put down where it is seen
    rest: Vec<Op> }
#[derive(Clone, Copy, PartialEq)]
enum Hold { Move, Turn, /// the photo in its place, and the line that says how close it is
    Lay, Close, /// two fingers: it goes, grows and turns with them
    Both, Hue }
struct Take { hold: Hold, id: String, part: bool, /// its middle on the window, and where it was taken
    c: [f32; 2], grab: [f32; 2], half: [f32; 2], /// a part: how much larger it is; a thing: how wide
    k: f32, r: f32, /// from the one finger to the other, when there are two
    span: [f32; 2] }
impl Take { fn grows(&self) -> bool { matches!(self.hold, Hold::Turn | Hold::Both) } }
#[derive(Default)]
pub(super) struct Dress { /// it is new, and asks for a few things only (dress/quick.rs); and in which look their name was last brought into sight over the card
    pub quick: bool, pub brought: String, pub pick: Option<(String, bool)>, pub inner: Option<Inner>, pub tray: Tray, take: Option<Take>, live: Option<Live>, /// lines it lies along just now: across the window, down it
    along: [Option<f32>; 2], was: Vec<Step>, next: Vec<Step>, /// signed in, with hands on it: the page as everybody else sees it. What is done to it meanwhile is only tried, until "เสร็จ"
    out: Option<Page>, /// how many of the versions before that one were looked at, and whether the next is on its way
    older: i64, turning: bool, /// what is pressed among the stickers falls over the page, and is not stuck on it
    pub rains: bool, /// what fell when that was opened: it stands first there, and nothing jumps when another is pressed
    fell: String, /// something was dragged once, so nobody has to be told
    used: bool, since: f32, /// new words, not written yet
    blank: bool, /// a new thing nobody has let go of yet: it is put on when they do, all of it in one step
    young: Option<warren_page::Thing>, /// what the server would not have, and why: it goes back into the hand of whoever wrote it. What is being mended, and what was refused last
    back: Option<(Op, &'static str)>, no: Option<(String, &'static str)>, last: String, /// whose photo is being chosen
    photo: Option<String>, /// the one that is chosen now is to lie behind the page; the place whose photo is being moved about in it
    ground: bool, lay: Option<String>, /// the link to a song whose name was asked for last
    named: Option<String>, /// songs of that name: what was asked for, and what came (nothing yet: it is on its way)
    songs: Option<(String, Option<Vec<warren_page::Song>>)>, /// what is wrong with what was typed into a tray, under the field it is about; and the thing whose link is being changed
    miss: Option<(&'static str, &'static str)>, link_of: Option<String>, /// where on the window the next photo was let go, and when
    pub(super) drop: Option<([f32; 2], f32)>, /// the photo they were asked about: is it to be their picture everywhere? Since when; and once is enough
    pub face: Option<(String, f32)>, asked: bool, hue: [f32; 2], /// where the window was pressed last
    pub at: [f32; 2] }
impl Dress {
    /// How wide a thing was when its hand took it: its letters are not made anew at every width on the way.
    pub fn held(&self, id: &str) -> Option<f32> { self.take.as_ref().filter(|t| t.grows() && !t.part && t.id == id).map(|t| t.k) }
    pub fn grown(&self, l: &Lay) -> Option<(usize, f32)> { let t = self.take.as_ref().filter(|t| t.grows() && t.part)?; Some((l.find(&t.id, true)?.part? + 1, t.k)) }
    pub fn first_step(&self) -> bool { self.was.is_empty() }
    pub fn last_step(&self) -> bool { self.next.is_empty() }
    /// The page others see is another one by now, with all that was tried here done to that. What cannot be done again stays as it is.
    fn anew(&mut self, new: &Page, now: Page) -> Page {
        self.out = Some(new.clone()); if self.was.iter().chain(&self.next).any(|s| s.ops.is_empty()) { return now; } let mut p = new.clone(); for s in &mut self.was { s.page = p.clone(); p = warren_page::edit_at_home(&p, &s.ops).doc; }
        let mut on = p.clone(); for s in self.next.iter_mut().rev() { on = warren_page::edit_at_home(&on, &s.ops).doc; s.page = on.clone(); } p
    }
    /// Another page lies here from now on: no step leads from one to the other.
    pub fn forget(&mut self) { (self.was, self.next, self.older, self.turning, self.out, self.live, self.back) = (vec![], vec![], 0, false, None, None, None); }
    /// Does whoever has their hands on the page only try it?
    pub fn tries(&self) -> bool { self.out.is_some() }
    pub fn older(&self) -> i64 { self.older }
    /// A thing has another name now.
    pub fn now_called(&mut self, a: &str, b: &str) { if let Some((id, false)) = &mut self.pick && id == a { *id = b.into(); } if let Some(t) = self.take.as_mut().filter(|t| !t.part && t.id == a) { t.id = b.into(); } if let Some(p) = &mut self.photo && p == a { *p = b.into(); } for o in self.steps().flatten() { o.rename(a, b); } if let Some(Op::Move { .. } | Op::Phone { .. } | Op::Change { .. }) = self.live.as_ref().and_then(|l| l.op.as_ref()) && let Some(o) = self.live.as_mut().and_then(|l| l.op.as_mut()) { o.rename(a, b); } }
    pub fn busy(&self) -> bool { self.live.is_some() }
    /// What was refused is there to be mended, also where no keyboard opens by itself.
    pub fn mends(&self) -> bool { self.no.is_some() }
    /// New words are asked for and there are none yet.
    pub fn waits(&self) -> bool { self.blank }
    /// The page without words nobody has written yet.
    pub fn without(&self) -> Option<&Page> { if self.blank && self.young.is_some() { self.live.as_ref().map(|l| &l.before) } else { None } }
    pub fn pages(&mut self) -> impl Iterator<Item = &mut Page> { self.was.iter_mut().chain(&mut self.next).map(|s| &mut s.page).chain(self.live.iter_mut().map(|l| &mut l.before)).chain(&mut self.out) }
    /// What the steps did, as operations.
    pub fn steps(&mut self) -> impl Iterator<Item = &mut Vec<Op>> { self.was.iter_mut().chain(&mut self.next).map(|s| &mut s.ops) }
    #[cfg(test)] pub fn pick_part(&mut self, id: &str) { self.pick = Some((id.into(), true)); }
    pub fn begin(&mut self, time: f32, tray: Tray) { self.quick = false; self.brought.clear(); (self.pick, self.inner, self.tray, self.since, self.lay, self.ground) = (None, None, tray, time, None, false); }
}
/// How many steps back there are.
const STEPS: usize = 80;
/// How long a question stands there.
const ASKS: f32 = 10.0;
/// How high the foot is, and how near something has to be to fall into line.
const FOOT: f32 = 62.0;
const NEAR: f32 = 6.0;
const DARK_LINE: [f32; 4] = [0.0, 0.0, 0.0, 0.55];
const HOT: [f32; 4] = [1.0, 0.18, 0.56, 1.0];

/// What a sticker is called.
pub(super) fn named_sticker(id: &str) -> &'static str { match id { "bow" => "โบว์", "rose" | "red-rose" => "กุหลาบ", "roses" => "ช่อกุหลาบ", "butterfly" => "ผีเสื้อ", "globe" => "ทุ่งหญ้าในฟอง", "reef" => "ใต้น้ำในฟอง", "bubble" => "ฟองสบู่", "drops" => "หยดน้ำ", "tile-say" => "ไทล์ยิ้ม", "tile-note" => "ไทล์เพลง", "wave" => "คลื่นเพลง", "chain" => "โซ่", "candle" => "เทียน", "gargoyle" => "การ์กอยล์", "moon" => "พระจันทร์", "disc" => "แผ่นซีดี", "phone" => "โทรศัพท์ฝาพับ", "parfait" => "พาร์เฟ่ต์", "rhinestone" => "เพชร", "lace" => "ลูกไม้", "rose-dot" => "กุหลาบจิ๋ว", "fire" => "แถบไฟ", "boots" => "รองเท้าบูต", "tapes" => "เทปเพลง", _ => "" } }
/// What a part of a year is called.
pub(super) fn called(id: &str) -> &'static str {
    match id {
        "headline" => "ชื่อห้อง", "photo" => "รูปของคุณ", "about" => "เรื่องของคุณ", "song" => "เพลง", "friends" => "เพื่อนๆ", "guestbook" => "สมุดเยี่ยม", "menu" => "เมนู", "counter" => "ตัวนับคนเข้า", "sign" => "ป้ายวิ่ง", "poem" => "กลอน", "pet" => "สัตว์เลี้ยง", "moon" => "พระจันทร์", "gargoyles" => "การ์กอยล์", "fire" => "แถบไฟ", "buttons" => "ปุ่มเล็กๆ",
        "welcome" | "hello" => "คำต้อนรับ", "poll" => "โพล", "labels" => "ป้ายชี้", "barcode" => "บาร์โค้ด", "details" => "ข้อมูลย่อ", "mood" => "อารมณ์ตอนนี้", "contact" => "ติดต่อ", "interests" => "ความชอบ", "facts" | "profile" => "ข้อมูลส่วนตัว", "blog" => "บล็อกของคุณ", "credit" => "เครดิต", "picture" => "รูปใหญ่", "glitter" => "ตัววิ้งๆ", "badges" => "ป้ายกะพริบ",
        "twin" => "รูปคู่", "subtitle" | "spirit" | "forever" => "ลายมือ", "roses" | "rose" => "กุหลาบ", "bow" => "โบว์", "calendar" => "ปฏิทิน", "nails" => "รูปเล็ก", "now" => "วันนี้", "quote" => "ประโยคโปรด", "joke" | "awake" | "wondering" => "โพสต์",
        "status" => "สถานะ", "note" => "กระดาษโน้ต", "clock" => "นาฬิกา", "toast" => "ข้อความล่าสุด", "mail" => "กล่องข้อความ", "caption" => "คำใต้รูป", "book" => "สมุดเยี่ยม", "people" => "เพื่อนๆ", "played" | "queue" => "ฟังวนอยู่", "pass" => "ส่งต่อ", "city" => "อยู่ที่ไหน", "into" => "ชอบอะไร", "ask" => "ถามเรื่องอะไรได้", _ => "รูป",
    }
}
/// The page as it is looked at now: its board, how large a point is, how much of it is seen, how far down it is, where its windows were dragged.
struct Lens { b: &'static Board, z: f32, size: [f32; 2], scroll: f32, moved: Vec<[f32; 2]>, flow: Flow }
impl Lens {
    fn seen(&self, g: usize, c: [f32; 2]) -> [f32; 2] { let o = self.b.off(g, self.size, self.scroll, &self.moved); [(c[0] + o[0]) * self.z, (c[1] + o[1]) * self.z] }
    fn page(&self, g: usize, c: [f32; 2]) -> [f32; 2] { let o = self.b.off(g, self.size, self.scroll, &self.moved); [c[0] / self.z - o[0], c[1] / self.z - o[1]] }
    /// The same thing on the window.
    fn on(&self, s: &Stood) -> Stood { Stood { c: self.seen(s.g, s.c), half: s.half.map(|v| v * self.z), ..s.clone() } }
}
fn mid(r: [f32; 4]) -> [f32; 2] { [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0] }

/// How large and how far turned it is now. Straight, and as large as it was made, are easy to find.
fn grown(t: &Take, by: f32, turn: f32) -> (f32, f32) {
    let (mut k, mut r) = (t.k * by, t.r + turn); let q = std::f32::consts::FRAC_PI_4; let n = (r / q).round() * q; if (r - n).abs() < if n.abs() < 0.01 { 0.045 } else { 0.03 } { r = n; } if t.part { if (k - 1.0).abs() < 0.035 { k = 1.0; } k = k.clamp(0.25, 3.5); } else { k = k.clamp(24.0, 1200.0); } (k, r)
}

/// As much of the words as a sample needs, never cut inside a letter with its vowels and marks.
fn sample(t: &str) -> String {
    let over = |c: char| matches!(c, '\u{e31}' | '\u{e33}'..='\u{e3a}' | '\u{e47}'..='\u{e4e}' | '\u{300}'..='\u{36f}' | '\u{fe0f}' | '\u{200d}'); let all: Vec<char> = t.chars().collect(); if all.len() <= 14 { return t.into(); }
    let mut n = 9; while n < all.len() && over(all[n]) { n += 1; } format!("{}…", all[..n].iter().collect::<String>().trim_end())
}
impl App {
    /// Are there hands on your page?
    pub(super) fn dressing(&self) -> bool { self.dress.to > 0.0 && self.place == Place::Page(0) }
    fn lens(&self) -> Option<Lens> { let b = self.worn(0)?; Some(Lens { b, z: self.zoom_of(0), size: self.sight(0), scroll: self.down_to(0).round(), moved: self.windows(0, b), flow: self.web.flow.get(&0).cloned().unwrap_or_default() }) }
    pub(super) fn my_page(&self) -> Page { self.house.rooms[0].era.clone().unwrap_or_default() }
    fn all_stood(&self) -> &[Stood] { self.web.laid.get(&0).map_or(&[], |l| &l.all) }
    pub(super) fn picked(&self) -> Option<Stood> { let (id, part) = self.web.dress.pick.as_ref()?; self.all_stood().iter().find(|s| s.part.is_some() == *part && s.id == *id && !s.off).cloned() }
    #[cfg(test)] pub(super) fn lies_on(&mut self, id: &str) -> f32 { let l = self.lens().expect("a page"); let s = self.all_stood().iter().find(|s| s.id == id).map(|s| l.on(s)).expect("it is there"); let all = self.in_the_way(&l); all.iter().filter(|(c, _, much)| *much > 1.0 && *c != s.c).map(|(c, r, _)| ((r[0] + s.half[0] - (c[0] - s.c[0]).abs()).clamp(0.0, s.half[0].min(r[0]) * 2.0) * (r[1] + s.half[1] - (c[1] - s.c[1]).abs()).clamp(0.0, s.half[1].min(r[1]) * 2.0)) / (s.half[0] * s.half[1] * 4.0)).sum() }
    #[cfg(test)] pub(super) fn missing(&self) -> Option<(&'static str, &'static str)> { self.web.dress.miss }
    /// Its middle and half of its size, in points of the page.
    #[cfg(test)] pub(super) fn stands(&self, id: &str, part: bool) -> Option<[f32; 4]> { self.all_stood().iter().find(|s| s.id == id && s.part.is_some() == part).map(|s| [s.c[0], s.c[1], s.half[0], s.half[1]]) }
    #[cfg(test)] pub(super) fn on_page(&self) -> Vec<String> { self.all_stood().iter().filter(|s| s.part.is_none()).map(|s| s.id.clone()).collect() }
    #[cfg(test)] pub(super) fn take_it(&mut self, id: &str) { self.web.dress.pick = Some((id.into(), false)); }
    /// The page is turned until this is in the middle of what is seen.
    #[cfg(test)] pub(super) fn show_there(&mut self, id: &str) { for _ in 0..40 { let y = self.where_is_it(id).expect("it is there")[1]; let far = y - self.view()[1] * 0.4; if far.abs() < 30.0 { break; } self.turn_page(-far.clamp(-200.0, 200.0)); self.frame(); self.boards(); } }
    #[cfg(test)] pub(super) fn what_it_lies_on(&mut self, id: &str) -> String { let l = self.lens().expect("a page"); let s = self.all_stood().iter().find(|s| s.id == id).map(|s| l.on(s)).expect("it is there"); let all = self.in_the_way(&l); let v: Vec<String> = all.iter().filter(|(c, r, much)| *much > 1.0 && *c != s.c && (r[0] + s.half[0] - (c[0] - s.c[0]).abs()) > 1.0 && (r[1] + s.half[1] - (c[1] - s.c[1]).abs()) > 1.0).map(|(c, r, m)| format!("{c:?} {r:?} {m}")).collect(); format!("it is {:?} {:?} and lies on {v:?}", s.c, s.half) }
    #[cfg(test)] pub(super) fn shrink(&mut self, id: &str) { self.does_to_page(vec![Op::Move { what: warren_page::Which::Thing(id.into()), x: None, y: None, s: None, r: None, w: Some(24.0), on: None }, Op::Phone { what: warren_page::Which::Thing(id.into()), x: None, y: None, s: None, r: None, w: Some(24.0), on: None }]); self.web.dress.pick = None; self.web.rev += 1; for _ in 0..3 { self.frame(); self.boards(); } }
    #[cfg(test)] pub(super) fn can_lie(&self, id: &str, part: bool, c: [f32; 2]) -> bool { self.put_at(id, part, [c[0], c[1] - self.view()[0]], if part { 1.0 } else { 60.0 }, 0.0).is_some_and(|op| warren_page::edit_at_home(&self.my_page(), &[op]).wrong.is_empty()) }
    #[cfg(test)] pub(super) fn meant_at(&self, p: [f32; 2]) -> Option<String> { self.under([p[0], p[1] - self.view()[0]]).map(|n| self.all_stood()[n].id.clone()) }
    #[cfg(test)] pub(super) fn where_is_it(&self, id: &str) -> Option<[f32; 2]> { let l = self.lens()?; self.all_stood().iter().find(|s| s.id == id && !s.off).map(|s| l.on(s).c).map(|c| [c[0], c[1] + self.view()[0]]) }
    fn picked_thing(&self) -> Option<warren_page::Thing> { let (id, _) = self.web.dress.pick.as_ref().filter(|p| !p.1)?; self.thing_here(id) }
    /// Something on your page, also a link that is only in its list.
    fn thing_here(&self, id: &str) -> Option<warren_page::Thing> { settle::whole(self.house.rooms[0].era.as_ref()?).thing(id).cloned() }

    // ---- changing the page
    /// Does this to your page and remembers how it was. Gives back the name of what was added, or nothing when it could not be done.
    pub(super) fn does_to_page(&mut self, ops: Vec<Op>) -> Option<Option<String>> {
        self.settle_hand(); let before = self.my_page(); let mut all = self.stays(&before, &ops); let n = all.len(); all.extend(self.its_own(&before, ops)); let ops = all; let e = warren_page::edit_at_home(&before, &ops); if !e.done.iter().any(|d| d.op as usize >= n) { return None; }
        let new = e.done.iter().rev().find_map(|d| d.thing.clone()); let ops: Vec<Op> = e.done.iter().map(|d| match (&ops[d.op], d.thing.as_ref().and_then(|t| e.doc.thing(t))) { (Op::Add { .. }, Some(t)) => Op::add(t), (o, _) => o.clone() }).collect();
        self.house.rooms[0].era = Some(e.doc); self.kept(before, ops); Some(new)
    }
    /// What nobody has put anywhere makes room for what somebody does. But whoever dresses a page does one thing, and the rest stays as they see it: so it is written down where it is first.
    fn stays(&self, before: &Page, ops: &[Op]) -> Vec<Op> {
        let small = self.small(); if ops.iter().any(|o| matches!(o, Op::Wear { .. })) || !ops.iter().any(|o| matches!(o, Op::Move { .. } | Op::Phone { .. } | Op::Add { .. } | Op::Change { .. } | Op::Front { .. } | Op::Behind { .. } | Op::Remove { .. } | Op::Unlink { .. } | Op::Hide { .. } | Op::Show { .. })) { return vec![]; }
        let nobody = |t: &warren_page::Thing| if small { t.on_phone(&before.id).is_none() } else { t.loose }; let all = settle::whole(before); if all.things.len() == before.things.len() && !before.things.iter().any(nobody) { return vec![]; }
        let mut v: Vec<Op> = settle::on_page(before, small).into_iter().filter(|p| before.thing(&p.id).is_some_and(nobody)).map(|p| { let (what, x, y, r, w, on) = (Which::Thing(p.id), Some(p.x), Some(p.y), Some(p.r), Some(p.w), Some(p.on)); if small { Op::Phone { what, x, y, s: None, r, w, on } } else { Op::Move { what, x, y, s: None, r, w, on } } }).collect();
        // a link that is only in the list becomes a thing of its own
        let (wide, phone) = (settle::on_page(before, false), if small { settle::on_page(before, true) } else { vec![] }); for t in all.things.iter().skip(before.things.len()) { let mut t = t.clone(); if let Some(p) = wide.iter().find(|p| p.id == t.id) { (t.on, t.x, t.y, t.w, t.r) = (p.on.clone(), p.x, p.y, p.w, p.r); } if let Some(p) = phone.iter().find(|p| p.id == t.id) { t.at.insert(format!("{}.phone", before.id), warren_page::Put { on: p.on.clone(), x: p.x, y: p.y, w: p.w, r: p.r, ..Default::default() }); } v.push(Op::add(&t)); }
        v
    }
    /// The page is another one than `before` was, because of `ops`.
    pub(super) fn kept(&mut self, before: Page, ops: Vec<Op>) {
        let d = &mut self.web.dress; d.was.push(Step { page: before, ops: ops.clone() }); d.next.clear();
        // (the two oldest become one: of what is only tried nothing may be forgotten)
        if d.was.len() > STEPS { let Step { page, ops } = d.was.remove(0); let s = &mut d.was[0]; s.page = page; s.ops = if ops.is_empty() || s.ops.is_empty() { vec![] } else { ops.into_iter().chain(std::mem::take(&mut s.ops)).collect() }; }
        if !self.web.dress.tries() { if ops.is_empty() { self.keep_whole(); } else { self.keep_ops(ops); } } self.changed();
    }

    // ---- trying it, and showing it
    /// Hands on it. Signed in, what they do is only tried: others see the page as it was until "เสร็จ". What was tried the last time is there again.
    pub(super) fn try_it(&mut self) {
        if !self.net.on() || self.web.dress.tries() { return; } let out = self.my_page(); let d = &mut self.web.dress; (d.was, d.next, d.older, d.turning, d.out) = (vec![], vec![], 0, false, Some(out.clone()));
        let Some(t) = self.house.trying.take() else { return }; let mut p = out; let sure = self.sure_of_page(); // (before the server said how the page is, what cannot be done to this one is done to that)
        let d = &mut self.web.dress;
        if let Some(whole) = t.whole { d.was.push(Step { page: p, ops: vec![] }); p = whole; } else { for s in t.steps { let ops: Vec<Op> = s.iter().filter_map(|o| Op::read(o).ok()).collect(); let e = warren_page::edit_at_home(&p, &ops); if !e.done.is_empty() || !sure { d.was.push(Step { page: std::mem::replace(&mut p, e.doc), ops }); } } }
        if d.was.is_empty() { return; } self.softly(0, self.my_page()); self.house.rooms[0].era = Some(p); self.changed(); self.asks.push(Ask::Tick);
    }
    /// What is tried now, for keeping. None: the page is as everybody sees it.
    pub(super) fn tried(&self) -> Option<crate::data::Trying> {
        let d = &self.web.dress; let Some(out) = &d.out else { return self.house.trying.clone() }; let now = if let Some(p) = d.without() { p.clone() } else { self.my_page() }; if keep::alike(out, &now) && (d.was.is_empty() || self.sure_of_page()) { return None; }
        let doing = d.live.as_ref().filter(|_| !d.blank).and_then(|l| l.op.as_ref().map(|o| l.rest.iter().chain([o]).cloned().collect::<Vec<_>>())); let steps: Vec<Vec<Op>> = d.was.iter().map(|s| s.ops.clone()).chain(doing).collect(); let all: Vec<Op> = steps.iter().flatten().cloned().collect();
        Some(if keep::alike(&warren_page::edit_at_home(out, &all).doc, &now) { crate::data::Trying { steps: steps.iter().map(|s| s.iter().map(Op::json).collect()).collect(), whole: None } } else { crate::data::Trying { steps: vec![], whole: Some(now) } })
    }
    /// The page as everybody sees it, for keeping.
    pub(super) fn others_see(&self) -> Option<&Page> { self.web.dress.out.as_ref().or(self.web.dress.without()) }
    /// "เสร็จ": from now on everybody sees it, all of it as one step. True when it is another page than before.
    pub(super) fn page_done(&mut self) -> bool {
        let t = self.tried(); let d = &mut self.web.dress; let Some(out) = d.out.take() else { return false }; let ops: Vec<Op> = d.was.drain(..).flat_map(|s| s.ops).collect(); d.next.clear(); let Some(t) = t else { return false };
        if t.whole.is_some() { self.keep_whole(); } else { self.keep_ops(ops); } self.keep_now(); let t = self.tr("ห้องใหม่ขึ้นแล้ว").into(); self.undo(t, rest::Back::Page(Box::new(out))); self.asks.push(Ask::Tick); true
    }
    /// What the way in is called: there may be something to go on with.
    pub(super) fn to_dress(&self) -> &'static str { if self.house.trying.is_some() { "แต่งต่อ" } else { "แต่งห้อง" } }
    /// Left any other way: what was tried is kept for the next time, and the page is what everybody sees.
    pub(super) fn put_page_by(&mut self) {
        self.house.trying = self.tried(); let d = &mut self.web.dress; let Some(out) = d.out.take() else { return }; (d.was, d.next) = (vec![], vec![]); if self.house.trying.is_some() { self.house.rooms[0].era = Some(out); self.changed(); self.tell("เก็บที่แต่งไว้ให้แล้ว ยังไม่มีใครเห็น"); } self.asks.push(Ask::Save);
    }
    /// The page that was just shown goes back to what it was before, for everybody.
    pub(super) fn unshow(&mut self, mut was: Page) {
        if self.dressing() { return; } let shown = self.my_page(); self.keep_back(); was.after(&shown); self.softly(0, shown); self.house.rooms[0].era = Some(was); self.changed();
    }
    pub(super) fn older_stays(&mut self) { self.web.dress.turning = false; self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); }
    /// A version from before the one others see, to look at. It is a step like any other: only tried.
    pub(super) fn older_came(&mut self, page: Option<Page>) {
        let d = &mut self.web.dress; if !std::mem::take(&mut d.turning) || !d.tries() || !d.was.is_empty() || d.live.is_some() { return; } d.older += 1; let now = self.my_page(); let mut to = page.unwrap_or_default(); to.after(&now); self.web.dress.next.push(Step { page: now.clone(), ops: vec![] }); (self.web.dress.pick, self.web.dress.inner) = (None, None); self.softly(0, now); self.house.rooms[0].era = Some(to); self.changed(); self.asks.push(Ask::Tick);
    }
    /// What a hand is still doing: seen at once, kept when it lets go.
    fn try_out(&mut self, op: Op) { if self.web.dress.live.is_none() { let before = self.my_page(); let rest = self.stays(&before, std::slice::from_ref(&op)); self.web.dress.live = Some(Live { before, op: None, rest }); } let Some(l) = &self.web.dress.live else { return }; let two = self.its_own(&l.before, vec![op.clone()]); let n = l.rest.len(); let e = warren_page::edit_at_home(&l.before, &l.rest.iter().chain(&two).cloned().collect::<Vec<_>>());
        let op = two.into_iter().next().unwrap_or(op); if e.done.iter().any(|d| d.op as usize >= n) { let Some(l) = &mut self.web.dress.live else { return }; l.op = Some(op); self.house.rooms[0].era = Some(e.doc); self.web.rev += 1; self.asks.push(Ask::Save); } }
    pub(super) fn settle_hand(&mut self) { self.web.dress.young = None; if let Some(Live { before, op: Some(op), mut rest }) = self.web.dress.live.take() && self.house.rooms[0].era.as_ref() != Some(&before) { rest.push(op); self.kept(before, rest); } }
    /// The page changed somewhere else (another machine, your AI): it does here too, with what is tried here done to it, and goes on being held by whoever holds it.
    pub(super) fn page_came(&mut self, new: Page) {
        let now = self.my_page(); let d = &mut self.web.dress; let new = if d.tries() { let held = d.live.as_ref().map_or(now.clone(), |l| l.before.clone()); d.anew(&new, held) } else { new };
        let new_now = match &mut d.live { Some(l) => { l.before = new.clone(); l.op.as_ref().map_or(new.clone(), |o| warren_page::edit_at_home(&new, &l.rest.iter().chain([o]).cloned().collect::<Vec<_>>()).doc) } None => new };
        if new_now == now { return; } self.softly(0, now); self.house.rooms[0].era = Some(new_now); self.stale[0] = true; self.web.tried.clear(); self.web.rev += 1; self.asks.push(Ask::Save);
    }
    fn step_back(&mut self, back: bool) {
        self.finish(); self.settle_hand(); if !(if back { self.can_undo() } else { self.can_redo() }) { return; } let now = self.my_page(); let d = &mut self.web.dress;
        // nothing is tried any more: the ones before are the server's
        if back && d.was.is_empty() { if !std::mem::replace(&mut d.turning, true) { let n = d.older + 1; self.ask_older(n); } return; }
        let Some(Step { page: mut to, ops }) = (if back { d.was.pop() } else { d.next.pop() }) else { return }; to.after(&now); let s = Step { page: now.clone(), ops }; if back { d.next.push(s); } else { d.was.push(s); }
        d.inner = None; self.softly(0, now); self.house.rooms[0].era = Some(to); if self.picked().is_none() || self.picked_thing().is_none() && self.web.dress.pick.as_ref().is_some_and(|p| !p.1) { self.web.dress.pick = None; } self.changed(); self.asks.push(Ask::Tick);
    }

    /// Is it the phone's page that is seen? What is moved there is moved nowhere else.
    pub(super) fn small(&self) -> bool { self.worn(0).zip(self.house.rooms[0].era.as_ref()).is_some_and(|(b, e)| board::of(warren_page::like(&e.id)).is_none_or(|d| !std::ptr::eq(b, d))) }
    /// Taking away a link that was only in the list takes it off the list. (`stays` made a thing of it, for whatever else is done to it.)
    fn its_own(&self, before: &Page, ops: Vec<Op>) -> Vec<Op> { let all = settle::whole(before); ops.into_iter().map(|o| match &o { Op::Remove { thing } if before.thing(thing).is_none() => all.thing(thing).map_or(o.clone(), |t| Op::Unlink { url: t.url.clone() }), _ => o }).collect() }

    // ---- where something would have to be
    /// The operation that puts something with its middle here on the window.
    fn put_at(&self, id: &str, part: bool, c: [f32; 2], k: f32, r: f32) -> Option<Op> {
        let (l, e, small) = (self.lens()?, self.my_page(), self.small()); let ways = shifts(&e, l.b, &l.flow); let turned = |r: f32| { let r = (r + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; if r.abs() < 0.0005 { 0.0 } else { r } };
        if part {
            let (wide, here, g, n) = stuck::part_of(&e.id, l.b, &l.flow, id)?; let laid = l.b.parts[n].at; let up = l.b.parts[n].up.checked_sub(1).and_then(|u| ways.get(u)).map_or_else(Default::default, |s| s.way); let (p, m, q) = (up.back(l.page(g, c)), mid(here), warren_page::ratio(if small { laid } else { wide }, here));
            let (what, x, y, s, r) = (Which::Part(id.into()), Some((p[0] - m[0]) / q[0]), Some((p[1] - m[1]) / q[1]), Some((k / up.s).clamp(0.2, 4.0)), Some(turned(r - up.r))); return Some(if small { Op::Phone { what, x, y, s, r, w: None, on: None } } else { Op::Move { what, x, y, s, r, w: None, on: None } });
        }
        // it belongs to the smallest part under it; on the bare page of a wide window to nothing, and else to the part nearest to it
        let stood: Vec<Stood> = self.all_stood().iter().filter(|s| s.part.is_some() && !s.off && self.has_place(s) && !l.b.talks(s.g) && s.half[0] > 0.0).map(|s| l.on(s)).collect(); let size = |s: &Stood| s.half[0] * s.half[1];
        let far = |s: &Stood| { let r = s.reach(); ((c[0] - s.c[0]).abs() - r[0]).max(0.0).hypot(((c[1] - s.c[1]).abs() - r[1]).max(0.0)) }; let under = stood.iter().filter(|s| s.over(c)).min_by(|a, b| size(a).total_cmp(&size(b)));
        let free = under.is_none() && l.flow == Flow::default() && std::ptr::eq(l.b, board::of(&e.id)?); let held = |on: &str, x: f32, y: f32, w: f32, r: f32| { let p = settle::Place { id: id.into(), on: on.into(), x, y, w, r }; match self.thing_here(id) { Some(t) => settle::held_in(&e, small, &t, p), None => p } };
        if free { let p = l.page(0, c); let q = held("", p[0], p[1], k, r); let p = [q.x, q.y]; return Some(Op::Move { what: Which::Thing(id.into()), x: Some(p[0]), y: Some(p[1]), s: None, r: Some(turned(r)), w: Some(k), on: Some(String::new()) }); }
        let on = under.or_else(|| stood.iter().filter(|s| s.g == 0).min_by(|a, b| far(a).total_cmp(&far(b))))?; let (_, here, g, n) = stuck::part_of(&e.id, l.b, &l.flow, &on.id)?; let way = ways.get(n).map_or_else(Default::default, |s| s.way);
        let laid = l.b.parts[n].at; let high = l.flow.closed(g, laid, 0.0).1; let (mut at, w, r) = settle::unseat(l.page(g, c), k, r, [laid[0], laid[1], laid[2], high], here, &way); at[1] = l.flow.opened(g, laid, at[1]); let q = held(&on.id, at[0], at[1], w, r); at = [q.x, q.y]; let (what, x, y, r, w, on) = (Which::Thing(id.into()), Some(at[0]), Some(at[1]), Some(turned(r)), Some(w), Some(on.id.clone())); Some(if small { Op::Phone { what, x, y, s: None, r, w, on } } else { Op::Move { what, x, y, s: None, r, w, on } })
    }
    /// Falls into line with what is near: middles with middles, edges with edges, and a part with its own place. Stickers go where they like.
    fn in_line(&self, t: &Take, mut c: [f32; 2]) -> ([f32; 2], [Option<f32>; 2]) {
        let (Some(l), mut along) = (self.lens(), [None; 2]) else { return (c, [None; 2]) }; if !t.part && self.thing_here(&t.id).is_some_and(|t| t.kind == Kind::Sticker) { return (c, along); }
        let me = self.all_stood().iter().find(|s| s.id == t.id && s.part.is_some() == t.part).and_then(|s| s.part); let near: Vec<Stood> = self.all_stood().iter().filter(|s| !s.off && !(s.id == t.id && s.part.is_some() == t.part) && s.half[0] > 0.0 && s.r.abs() < 0.01 && s.part.is_none_or(|k| l.b.parts[k].up == 0 || Some(l.b.parts[k].up - 1) != me)).map(|s| l.on(s)).collect();
        for a in 0..2 {
            let o = 1 - a; let mine: &[f32] = if t.r.abs() < 0.01 { &[0.0, -1.0, 1.0] } else { &[0.0] }; let mut best: Option<(f32, f32)> = None; let mut see = |to: f32, side: f32| { let d = to - (c[a] + side * t.half[a]); if d.abs() < NEAR && best.is_none_or(|b| d.abs() < b.0.abs()) { best = Some((d, to)); } };
            for s in near.iter().filter(|s| (s.c[o] - c[o]).abs() < s.half[o] + t.half[o] + 90.0) { for m in mine { if *m == 0.0 { see(s.c[a], 0.0); } else { see(s.c[a] - s.half[a], *m); see(s.c[a] + s.half[a], *m); } } }
            if a == 0 { see(self.w / 2.0, 0.0); }
            if let Some(k) = me && let Some(h) = stuck::part_of(&self.my_page().id, l.b, &l.flow, &l.b.parts[k].id) { let h = l.seen(h.2, mid(h.1)); see(h[a], 0.0); }
            if let Some((d, to)) = best { c[a] += d; along[a] = Some(to); }
        }
        (c, along)
    }

    // ---- hands
    /// Something was pressed: is it one to be taken? On a phone the page scrolls under a finger, so a part has to be held or picked first.
    pub(super) fn grasp(&mut self, d: Do, at: [f32; 2], held: bool) -> bool {
        if self.quick() && matches!(d, Do::Take(_)) { return false; } // (nothing is moved before one asks for that)
        let at = [at[0], at[1] - self.view()[0]]; let hold = |hold: Hold| Take { hold, id: String::new(), part: false, c: at, grab: at, half: [0.0; 2], k: 0.0, r: 0.0, span: [0.0; 2] };
        match d {
            Do::Take(_) if self.lays_photo() => { self.web.dress.take = Some(hold(Hold::Lay)); true }
            Do::Take(n) => {
                let (Some(l), Some(s)) = (self.lens(), self.all_stood().get(n).cloned()) else { return false }; let key = (s.id.clone(), s.part.is_some()); if !held && (self.touch.on || !self.wide()) && key.1 && self.web.dress.pick.as_ref() != Some(&key) { return false; }
                let w = l.on(&s); let k = match s.part { Some(p) => self.web.laid.get(&0).and_then(|a| a.shifts.get(p)).map_or(1.0, |s| s.way.s), None => s.half[0] * 2.0 }; self.web.dress.take = Some(Take { hold: Hold::Move, id: key.0, part: key.1, c: w.c, grab: at, half: w.half, k, r: s.r, span: [0.0; 2] }); true
            }
            Do::Corner(Corner::Turn) => { let Some(s) = self.picked() else { return false }; let Some(n) = self.all_stood().iter().position(|o| *o == s) else { return false }; self.grasp(Do::Take(n), [at[0], at[1] + self.view()[0]], true); if let Some(t) = &mut self.web.dress.take { t.hold = Hold::Turn; } true }
            Do::Hue | Do::Close => { self.web.dress.take = Some(hold(if d == Do::Hue { Hold::Hue } else { Hold::Close })); self.pull_along([at[0], at[1] + self.view()[0]]); true }
            _ => false,
        }
    }
    /// Two fingers on the window: what is in the hand, or the thing under them, goes with both. False when there is nothing there for two.
    pub(super) fn two_hands(&mut self, a: [f32; 2], b: [f32; 2]) -> bool {
        if self.web_two(a, b) { return true; } if self.lays_photo() && self.dressing() && self.over.is_none() { return self.two_lay(a, b); } if !self.dressing() || self.over.is_some() { return false; } let (mid, span) = ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], [b[0] - a[0], b[1] - a[1]]);
        if self.web.dress.take.as_ref().is_none_or(|t| t.hold != Hold::Both) {
            if a[1].max(b[1]) > self.foot_top() { return false; } let find = |s: &App, p: [f32; 2]| s.under([p[0], p[1] - s.view()[0]]).filter(|n| s.all_stood()[*n].part.is_none()); let Some(n) = self.picked().and_then(|s| self.all_stood().iter().position(|o| *o == s)).or_else(|| find(self, mid)).or_else(|| find(self, a)).or_else(|| find(self, b)) else { return false };
            if !self.grasp(Do::Take(n), mid, true) { return false; } let Some(t) = &mut self.web.dress.take else { return false }; (t.hold, t.span) = (Hold::Both, span); if let Some(p) = &mut self.press { p.mode = Drag::Hand; p.moved = true; } self.asks.push(Ask::Tick);
        }
        if let Some(t) = &mut self.web.dress.take && t.span[0].hypot(t.span[1]) < 1.0 { t.span = span; } self.two_pull(mid, span); true
    }
    /// The same for a photo in its place.
    fn two_lay(&mut self, a: [f32; 2], b: [f32; 2]) -> bool {
        let (mid, span) = ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], [b[0] - a[0], b[1] - a[1]]); let long = |v: [f32; 2]| v[0].hypot(v[1]).max(1.0);
        match self.web.dress.take.take().filter(|t| t.hold == Hold::Lay && t.span != [0.0; 2]) { Some(t) => self.lay_photo([mid[0] - t.c[0], mid[1] - t.c[1]], long(span) / long(t.span)), None => { if let Some(p) = &mut self.press { p.mode = Drag::Hand; p.moved = true; } self.asks.push(Ask::Tick); } }
        self.web.dress.take = Some(Take { hold: Hold::Lay, id: String::new(), part: false, c: mid, grab: [mid[0], mid[1] - self.view()[0]], half: [0.0; 2], k: 0.0, r: 0.0, span }); true
    }
    fn two_pull(&mut self, mid: [f32; 2], span: [f32; 2]) {
        let Some(t) = self.web.dress.take.take() else { return }; let (k, r) = grown(&t, span[0].hypot(span[1]) / t.span[0].hypot(t.span[1]).max(1.0), span[1].atan2(span[0]) - t.span[1].atan2(t.span[0])); let c = [t.c[0] + mid[0] - t.grab[0], t.c[1] + mid[1] - self.view()[0] - t.grab[1]];
        if let Some(op) = self.put_at(&t.id, t.part, c, k, r) { self.try_out(op); } let pick = (t.id.clone(), t.part); self.web.dress.take = Some(t); if self.web.dress.pick.as_ref() != Some(&pick) { self.finish(); self.web.dress.inner = None; self.web.dress.pick = Some(pick); }
    }
    /// Held long enough: it is in the hand, and dressing has begun if it had not.
    pub(super) fn hold_page(&mut self, at: [f32; 2]) -> bool {
        if self.place != Place::Page(0) || self.over.is_some() || self.worn(0).is_none() { return false; } let p = [at[0], at[1] - self.view()[0]]; if p[1] < 0.0 || at[1] > self.foot_top() { return false; }
        let Some(n) = self.under(p) else { return false }; if self.dress.to == 0.0 { self.act(Act::Dress); self.web.dress.tray = Tray::None; }
        if !self.grasp(Do::Take(n), at, true) { return false; } let s = &self.all_stood()[n]; let pick = (s.id.clone(), s.part.is_some()); if self.web.dress.pick.as_ref() != Some(&pick) { self.finish(); self.web.dress.pick = Some(pick); self.web.dress.inner = None; } self.asks.push(Ask::Tick); true
    }
    /// The hand is here now.
    pub(super) fn pull_along(&mut self, at: [f32; 2]) {
        let at = [at[0], at[1] - self.view()[0]]; let Some(t) = self.web.dress.take.take() else { return }; let d = [at[0] - t.grab[0], at[1] - t.grab[1]]; let pick = (t.id.clone(), t.part);
        match t.hold {
            Hold::Both => {} // the two fingers say where
            Hold::Lay => { self.lay_photo(d, 1.0); self.web.dress.take = Some(Take { grab: at, ..t }); return; }
            Hold::Close => { self.lay_close(at[0]); self.web.dress.take = Some(t); return; }
            Hold::Hue => { let [x, w] = self.web.dress.hue; let a = ((at[0] - x) / w.max(1.0)).clamp(0.0, 1.0); let a = if (a - 0.5).abs() < 0.015 { 0.0 } else { (a - 0.5) * std::f32::consts::TAU }; self.web.dress.take = Some(t); return self.try_out(Op::Tint { hue: a }); }
            Hold::Move => { let (c, along) = self.in_line(&t, [t.c[0] + d[0], t.c[1] + d[1]]); if let Some(op) = self.put_at(&t.id, t.part, c, t.k, t.r) { self.try_out(op); } self.web.dress.along = along; }
            Hold::Turn => {
                let (a, b) = ([t.grab[0] - t.c[0], t.grab[1] - t.c[1]], [at[0] - t.c[0], at[1] - t.c[1]]); let (k, r) = grown(&t, b[0].hypot(b[1]) / a[0].hypot(a[1]).max(1.0), b[1].atan2(b[0]) - a[1].atan2(a[0]));
                if let Some(op) = self.put_at(&t.id, t.part, t.c, k, r) { self.try_out(op); }
            }
        }
        self.web.dress.take = Some(t); if self.web.dress.pick.as_ref() != Some(&pick) { self.finish(); self.web.dress.inner = None; self.web.dress.pick = Some(pick); }
    }
    /// The hand let go.
    pub(super) fn let_go(&mut self) { let t = self.web.dress.take.take(); self.web.dress.along = [None; 2]; if t.is_some() { self.web.dress.used = true; self.settle_hand(); self.web.rev += 1; } }
    /// While something is dragged to the edge of the window the page goes on under it. True when there is something to see.
    pub(super) fn hands_on(&mut self, dt: f32) -> bool {
        self.quick_when_known(); self.quick_named();
        let new = self.dressing() && self.time - self.web.dress.since < 1.7; if let Some(p) = self.press && p.mode == Drag::Hand && self.web.dress.take.as_ref().is_some_and(|t| t.hold == Hold::Move) {
            let (y, end) = (p.at[1], self.foot_top()); let by = if y > end - 40.0 { -1.0 } else if y < self.view()[0] + 34.0 { 1.0 } else { 0.0 }; if by != 0.0 && p.moved { let was = self.down_to(0); self.turn_page(by * 620.0 * dt); if self.down_to(0) != was { self.pull_along(p.at); } } return true;
        } new
    }

    // ---- pressing
    pub(super) fn dress_act(&mut self, d: Do) {
        match d {
            Do::Take(_) if self.lays_photo() => {}
            Do::Row(n) => self.quick_act(n), Do::All => { self.finish(); self.web.dress.quick = false; (self.web.dress.pick, self.web.dress.inner, self.web.dress.since) = (None, None, self.time); self.asks.push(Ask::Tick); }
            Do::Take(n) => {
                let Some(s) = self.all_stood().get(n).cloned() else { return }; let pick = (s.id.clone(), s.part.is_some()); let p = [self.web.dress.at[0], self.web.dress.at[1] - self.view()[0]]; let inner = s.part.and_then(|k| self.inners(k).into_iter().rev().find(|i| i.1.over(p))).map(|i| i.0); let again = self.web.dress.pick.as_ref() == Some(&pick);
                // pressed once more, it is for changing what is written or hangs there
                if again { if let Some(i) = inner { self.web.dress.inner = Some(i); return self.change_picked(); } if s.part.is_none_or(|k| self.part_opens(k).is_some()) { return self.change_picked(); } return; }
                // an empty frame that asks for a photo is asked back at once
                let bare = matches!(&inner, Some(Inner::Photo(id)) if self.bare_frame(id)) || (self.quick() && inner.is_some());
                self.finish(); self.asks.push(Ask::Blur); let d = &mut self.web.dress; (d.pick, d.inner, d.tray) = (Some(pick), inner, Tray::None); self.asks.push(Ask::Tick); if bare { return self.change_picked(); }
                if let Some(l) = self.lens() { let s = l.on(&s); let r = s.reach()[1]; let top = s.c[1] - r; if top > self.foot_top() - self.view()[0] - 90.0 { self.show_between(top - 34.0, top + (r * 2.0 + 34.0).clamp(150.0, 260.0)); } }
            }
            Do::Corner(Corner::Turn) | Do::Hue | Do::Close => {}
            Do::Ground(k) => self.lay_ground(k), Do::Friend(i) => self.show_friend(i), Do::Lay => self.begin_laying(), Do::Laid => { self.settle_hand(); self.web.dress.lay = None; self.asks.push(Ask::Tick); } Do::Bare => self.take_photo_off(), Do::Set(k) => self.set_in(k),
            Do::Behind => { self.finish(); self.web.swap = None; let d = &mut self.web.dress; (d.ground, d.photo, d.drop) = (true, None, None); self.asks.push(Ask::Pick { most: 1, from: "any", files: false }); }
            Do::File => { self.finish(); self.asks.extend([Ask::Blur, Ask::Pick { most: 1, from: "song", files: false }]); } Do::Silent => { self.does_to_page(vec![Op::Song { song: None }]); self.typed_in(["tune", "tunename"]); }
            Do::Corner(Corner::Write) => self.change_picked(),
            Do::Corner(Corner::Off) => { let Some((id, part)) = self.web.dress.pick.take() else { return }; self.web.edit = None; self.web.dress.blank = false; self.does_to_page(vec![if part { Op::Hide { part: id } } else { Op::Remove { thing: id } }]); self.web.dress.inner = None; self.asks.extend([Ask::Blur, Ask::Tick]); }
            Do::Corner(Corner::Layer) => { let Some((id, part)) = self.web.dress.pick.clone() else { return }; let what = if part { Which::Part(id) } else { Which::Thing(id) }; let top = self.on_top(); self.does_to_page(vec![if top { Op::Behind { what } } else { Op::Front { what } }]); self.asks.push(Ask::Tick); }
            Do::Open(t) => { self.finish(); let fell = self.my_page().fall; let d = &mut self.web.dress; d.fell = fell; d.tray = if d.tray == t { Tray::None } else { t }; d.pick = None; d.inner = None; d.lay = None; self.rolls.retain(|k, _| !matches!(k, Pane::Kit(_))); self.asks.push(Ask::Blur); if self.web.dress.tray == Tray::Link { self.ask_link(None); } if self.web.dress.tray == Tray::Song { self.ask_song(); } }
            Do::Mine => if let Some((key, _)) = self.web.dress.face.take() { self.face_of_page(&key); },
            Do::Ai => { self.finish(); self.act(Act::Desk(super::account::Do::Open(super::account::Desk::Set(super::settings::Set::Ais)))); }
            Do::Leave => self.hands_off(false), Do::Undo => self.step_back(true), Do::Redo => self.step_back(false),
            Do::Photo => { self.finish(); let d = &mut self.web.dress; (d.photo, d.tray, d.pick, d.ground, d.lay) = (None, Tray::None, None, false, None); self.web.swap = None; self.web.dress.drop = None; self.asks.push(Ask::Pick { most: 10, from: "any", files: false }); }
            Do::Words => { self.finish(); let t = self.tr("พิมพ์เลย").to_string(); self.web.dress.tray = Tray::None; if let Some(t) = self.place_for(warren_page::Thing { kind: Kind::Words, text: t, w: 240.0, of: if self.lang == crate::say::Lang::English { stuck::first_letters(&self.my_page().id) } else { stuck::plain_letters(&self.my_page().id) }.into(), ..Default::default() }) { self.write_new(t, true); self.asks.push(Ask::Tick); } }
            Do::Rains(on) => { self.web.dress.rains = on; self.web.dress.fell = self.my_page().fall; self.rolls.retain(|k, _| !matches!(k, Pane::Kit(_))); self.asks.push(Ask::Tick); }
            Do::Fall(k) => self.let_rain(k),
            Do::Stamps => { self.visit(0); self.act(Act::Dress); /* (a room that wears no year yet gets one first) */ if self.worn(0).is_some() { self.web.dress.tray = Tray::Stickers; self.web.dress.rains = false; } self.asks.push(Ask::Tick); }
            // (there is one of each: pressed again it is the one that is there already)
            Do::Stamp(k) => if let Some(t) = self.stamps().get(k).cloned() { if let Some(id) = self.my_page().things.iter().find(|o| o.stamped() == t.stamped()).map(|o| o.id.clone()) { self.finish(); let d = &mut self.web.dress; (d.pick, d.inner) = (Some((id, false)), None); self.asks.push(Ask::Tick); } else { self.put_new(t); } },
            Do::Sticker(k) => if let Some(s) = warren_page::stickers().get(k) { self.put_new(warren_page::Thing { kind: Kind::Sticker, of: s.id.into(), w: s.w, r: [-0.1, 0.08, 0.0, -0.04, 0.12][self.my_page().things.len() % 5], ..Default::default() }); },
            Do::Face(k) => { let f = warren_page::faces().get(k).map_or("", |f| f.id); self.alter("face", f); } Do::Ink(k) => { let c = self.inks().get(k).cloned().unwrap_or_default(); self.alter("ink", &c); }
            Do::Cut(k) => { let c = warren_page::cloths().get(k).map_or("", |c| c.id); let same = self.picked_thing().is_some_and(|t| t.of == c); self.alter("of", if same { "" } else { c }); } Do::Frame(k) => { let f = warren_page::frames().get(k).map_or("", |f| f.0); self.alter("of", f); }
            Do::Back(k) => if let Some(id) = self.lens().and_then(|l| l.b.parts.get(k)).map(|p| p.id.clone()) { self.does_to_page(vec![Op::Show { part: id.clone() }]); let left = self.my_page().moved.values().any(|m| m.off); let d = &mut self.web.dress; d.pick = Some((id, true)); if !left { d.tray = Tray::None; } self.asks.push(Ask::Tick); },
            Do::Home => if let Some((id, true)) = self.web.dress.pick.clone() { let was = self.my_page(); let (what, x, y, s, r) = (Which::Part(id), Some(0.0), Some(0.0), Some(1.0), Some(0.0)); if self.does_to_page(vec![if self.small() { Op::Phone { what, x, y, s, r, w: None, on: None } } else { Op::Move { what, x, y, s, r, w: None, on: None } }]).is_some() { self.softly(0, was); } },
            Do::Stick => self.stick_link(), Do::Play => self.stick_song(), Do::Found(k) => if let Some(s) = self.web.dress.songs.take().and_then(|s| s.1).and_then(|v| v.into_iter().nth(k)) { self.has_song(s); },
        }
    }
    /// One thing less in the hand: what is written, the tray, what is picked. False when there was nothing.
    pub(super) fn dress_less(&mut self) -> bool { self.asks.push(Ask::Blur); if self.web.edit.is_some() { self.finish(); return true; } let d = &mut self.web.dress; if d.lay.take().is_some() { self.settle_hand(); return true; } let had = d.tray != Tray::None || d.pick.is_some(); (d.tray, d.pick, d.inner) = (Tray::None, None, None); had }
    /// The arrow keys: a point at a time.
    pub(super) fn nudge_picked(&mut self, k: &str) {
        let (Some(l), Some(s)) = (self.lens(), self.picked()) else { return }; if self.web.edit.is_some() { return; } let w = l.on(&s); let d = match k { "left" => [-1.0, 0.0], "right" => [1.0, 0.0], "up" => [0.0, -1.0], _ => [0.0, 1.0] }.map(|v: f32| v * l.z); let m = match s.part { Some(p) => self.web.laid.get(&0).and_then(|a| a.shifts.get(p)).map_or(1.0, |s| s.way.s), None => s.half[0] * 2.0 };
        if let Some(op) = self.put_at(&s.id, s.part.is_some(), [w.c[0] + d[0], w.c[1] + d[1]], m, s.r) { self.does_to_page(vec![op]); }
    }
    /// Is this part somewhere else than its year has it, on the page that is seen?
    fn went(&self, id: &str) -> bool { let e = self.my_page(); let small = self.small(); e.phone.get(id).filter(|_| small).or_else(|| e.moved.get(id)).is_some_and(|m| m.x != 0.0 || m.y != 0.0 || m.s != 1.0 || m.r != 0.0) }
    fn on_top(&self) -> bool { let e = self.my_page(); let z = |id: &str, part: bool| if part { e.moved.get(id).map_or(0, |m| m.z) } else { self.thing_here(id).map_or(0, |t| t.z) }; let Some((id, part)) = &self.web.dress.pick else { return false }; let me = z(id, *part); me > 0 && e.moved.values().map(|m| m.z).chain(e.things.iter().filter(|t| t.id != *id).map(|t| t.z)).all(|o| o <= me) }
    /// Something about the picked thing is another way now.
    fn alter(&mut self, k: &str, v: &str) { let Some((id, false)) = self.web.dress.pick.clone() else { return };
        // (of something new: it is new with that)
        if let Some(y) = self.web.dress.young.clone() { let now = self.my_page(); let mut to = serde_json::Map::new(); to.insert(k.into(), v.into()); let e = warren_page::edit_at_home(&now, &[Op::Change { thing: id.clone(), to }]); if let Some(t) = e.doc.thing(&id) { self.web.dress.young = Some(warren_page::Thing { face: t.face.clone(), ink: t.ink.clone(), of: t.of.clone(), ..y }); self.try_out(Op::add(t)); } return self.asks.push(Ask::Tick); }
        let mut to = serde_json::Map::new(); to.insert(k.into(), if v.is_empty() { serde_json::Value::Null } else { v.into() }); if self.web.edit.is_some() { let (e, b) = (self.web.edit.clone(), self.web.dress.blank); self.does_to_page(vec![Op::Change { thing: id, to }]); (self.web.edit, self.web.dress.blank) = (e, b); } else { self.does_to_page(vec![Op::Change { thing: id, to }]); } self.asks.push(Ask::Tick); }
    /// A new thing, as near the middle of what can be seen as it can be without lying on the others.
    fn put_new(&mut self, t: warren_page::Thing) -> Option<String> { let t = self.place_for(t)?; let id = self.does_to_page(vec![Op::add(&t)])??; self.web.dress.pick = Some((id.clone(), false)); self.web.dress.inner = None; self.web.dress.used = true; self.asks.push(Ask::Tick); Some(id) }
    /// What something new had better not lie on, on the window, and how bad that would be: things most of all, then what can be read, then photos.
    fn in_the_way(&mut self, l: &Lens) -> Vec<([f32; 2], [f32; 2], f32)> {
        let (hide, none) = self.cast_of(0, l.b, true).map(|c| (c.hide, c.none)).unwrap_or_default(); let mut full: Vec<([f32; 2], [f32; 2], f32)> = self.all_stood().iter().filter(|s| s.part.is_none() && !s.off).map(|s| { let s = l.on(s); (s.c, s.reach(), 3.0) }).collect();
        // where no photo is yet, it says in the middle that one can be hung there
        let mut still = vec![];
        for (n, d) in l.b.draw.iter().enumerate().filter(|(n, d)| (!hide.contains(n) || none.contains_key(n)) && holds(&d.on, &|c| self.holds(0, c))) {
            let (r, much) = match (&d.what, d.at) { (Put::Word { id: None, x, y, w, style, .. }, _) => ([*x, y - style.s, *w, style.s * 1.25], 2.0), (Put::Art { id: Some(_), .. }, Some(r)) => { if none.contains_key(&n) { still.push((d.g, [r[0] + r[2] * 0.17, r[1] + r[3] * 0.2, r[2] * 0.66, r[3] * 0.6], d.p)); } (r, 0.7) }, _ => continue }; let s = d.p.checked_sub(1).and_then(|k| self.web.laid.get(&0)?.shifts.get(k)).copied().unwrap_or_default(); if s.off { continue; }
            let r = l.flow.at(d.g, r, true); full.push((l.seen(d.g, s.way.at(mid(r))), [r[2] / 2.0 * s.way.s * l.z, r[3] / 2.0 * s.way.s * l.z], much));
        }
        for (g, r, p) in still { let s = p.checked_sub(1).and_then(|k| self.web.laid.get(&0)?.shifts.get(k)).copied().unwrap_or_default(); if s.off { continue; } let r = l.flow.at(g, r, true); full.push((l.seen(g, s.way.at(mid(r))), [r[2] / 2.0 * s.way.s * l.z, r[3] / 2.0 * s.way.s * l.z], 2.0)); }
        // words somebody can change take the room they have now
        for w in l.b.words.iter().filter(|w| holds(&w.on, &|c| self.holds(0, c)) && !l.b.talks(w.g)) { let s = w.p.checked_sub(1).and_then(|k| self.web.laid.get(&0)?.shifts.get(k)).copied().unwrap_or_default(); let r = l.flow.at(w.g, w.at, true); if s.off || r[3] < 4.0 { continue; } full.push((l.seen(w.g, s.way.at(mid(r))), [r[2] / 2.0 * s.way.s * l.z, r[3] / 2.0 * s.way.s * l.z], 2.0)); }
        full
    }
    fn place_for(&mut self, t: warren_page::Thing) -> Option<warren_page::Thing> {
        let l = self.lens()?; let most = (t.w * if l.b.w < 1000.0 { 0.85 } else { 1.0 }).min(l.b.w * 0.7); let (ww, hh) = (self.w, self.foot_top() - self.view()[0]); let flat = match t.kind { Kind::Song => 0.24, Kind::Link | Kind::Words => 0.3, Kind::Sticker => warren_page::sticker(&t.of).map_or(1.0, |s| s.h / s.w.max(1.0)), _ => 1.0 };
        let full = self.in_the_way(&l); let roof = self.roof_of_page(); let mid = [ww * 0.5, roof + (hh - roof) * 0.44];
        let (mut left, mut right) = (ww, 0.0f32); for s in self.all_stood().iter().filter(|s| s.part.is_some() && s.g == 0 && !s.off) { let (s, far) = (l.on(s), s.reach()[0] * l.z); (left, right) = (left.min(s.c[0] - far), right.max(s.c[0] + far)); }
        // where it covers least, near the middle of what is seen; and rather a little smaller than on somebody's words
        let mut best = (f32::MAX, mid, most); for small in if matches!(t.kind, Kind::Sticker | Kind::Photo | Kind::Gif) { &[1.0, 0.8, 0.65][..] } else { &[1.0] } {
            let w = most * small; let half = [w * l.z * 0.5, w * l.z * 0.5 * flat]; let (lo, hi) = (left.max(0.0) + half[0] * 0.9 + 6.0, right.min(ww) - half[0] * 0.9 - 6.0); let (top, end) = (roof + half[1] + 10.0, hh - half[1] - 10.0);
            let bad = |c: [f32; 2]| full.iter().map(|(o, r, much)| { let (x, y) = (r[0] + half[0] - (o[0] - c[0]).abs(), r[1] + half[1] - (o[1] - c[1]).abs()); much * (x.clamp(0.0, half[0].min(r[0]) * 2.0) * y.clamp(0.0, half[1].min(r[1]) * 2.0)) / (4.0 * if *much > 2.5 { (half[0] * half[1]).min(r[0] * r[1]).max(1.0) } else { half[0] * half[1] }) }).sum::<f32>() + ((c[0] - mid[0]) / ww).hypot((c[1] - mid[1]) / hh) * 0.8 + (1.0 - small) * 0.5;
            for c in (0..=((end - top) / 18.0).max(0.0) as usize).flat_map(|j| (0..=((hi - lo) / 22.0).max(0.0) as usize).map(move |i| [lo + i as f32 * 22.0, top + j as f32 * 18.0])).chain([mid]) { let b = bad(c); if b < best.0 { best = (b, c, w); } }
        }
        let (_, c, w) = best;
        self.put_down(t, c, w)
    }
    /// It is put on first, and then where it belongs is known the way it is for one that was dragged there.
    fn put_down(&mut self, t: warren_page::Thing, c: [f32; 2], w: f32) -> Option<warren_page::Thing> {
        let mut t = t; t.id = String::new(); let r = t.r; let first = warren_page::edit_at_home(&self.my_page(), &[Op::add(&warren_page::Thing { x: 1.0, y: 1.0, ..t.clone() })]); let id = first.done.first()?.thing.clone()?; let made = first.doc.thing(&id)?.clone();
        let small = self.small(); let was = self.house.rooms[0].era.replace(first.doc); let op = self.put_at(&id, false, c, w, r); self.house.rooms[0].era = was; let Some(Op::Move { x, y, w, r, on, .. } | Op::Phone { x, y, w, r, on, .. }) = op else { return None };
        let t = warren_page::Thing { x: x.unwrap_or(0.0), y: y.unwrap_or(0.0), w: w.unwrap_or(made.w), r: r.unwrap_or(0.0), on: on.unwrap_or_default(), ..made }; if small { self.on_both(t) } else { Some(t) }
    }
    /// A place for a photo where none is seen, not even the year's own.
    fn bare_frame(&mut self, id: &str) -> bool { !self.hangs(0, id) && if id == "me" { self.face(0) == Pic::None && !suit::Year::like(&self.my_page().id).stays().contains(&"me") } else { warren_page::year(&self.my_page().id).and_then(|y| y.photo(id)).is_some_and(|p| p.now.is_empty()) && !suit::Year::like(&self.my_page().id).stays().contains(&id) } }
    /// Something new that was put here on the phone: here it stays, and on a desk it goes along at the same corner of the same part, until somebody puts it somewhere there.
fn on_both(&self, t: warren_page::Thing) -> Option<warren_page::Thing> {
        let e = self.my_page(); let put = warren_page::Put { on: t.on.clone(), x: t.x, y: t.y, w: t.w, r: t.r, ..Default::default() }; let mut t = warren_page::Thing { on: String::new(), x: 0.0, y: 0.0, ..t }; t.at.insert(format!("{}.phone", e.id), put); Some(t)
    }
    /// New words are written: they are on the page to look at, and really there when whoever writes them lets go.
    fn write_new(&mut self, t: warren_page::Thing, blank: bool) {
        self.settle_hand(); let id = t.id.clone(); self.try_out(Op::add(&t)); let d = &mut self.web.dress; (d.pick, d.inner, d.used, d.blank, d.young) = (Some((id.clone(), false)), None, true, blank, Some(t)); self.start_words(format!("t:{id}"));
    }
    /// The server would not have it. Once your page is as it is there, it is back in the hand, with what is wrong beside it.
    pub(super) fn sent_back(&mut self, op: Op, why: &'static str) { self.web.dress.back = Some((op, why)); }
    pub(super) fn hand_back(&mut self) {
        let d = &mut self.web.dress; if self.place != Place::Page(0) || d.busy() || self.web.edit.is_some() { return; } let Some((op, why)) = d.back.take() else { return }; let said = op.json().to_string(); if d.last == said { return; } d.last = said; if !self.dressing() { self.act(Act::Dress); }
        let text = |m: &serde_json::Map<String, serde_json::Value>, k: &str| m.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string(); let is = |m: &serde_json::Map<String, serde_json::Value>, k: &str| m.get("kind").and_then(|v| v.as_str()) == Some(k);
        let page = self.my_page(); let id = match op {
            Op::Say { ref slot, text: Some(_) } => { let part = self.lens().and_then(|l| l.b.words.iter().find(|w| w.id == *slot).filter(|w| w.p > 0).map(|w| l.b.parts[w.p - 1].id.clone())); self.web.dress.pick = part.map(|p| (p, true)); self.web.dress.inner = Some(Inner::Words(slot.clone())); let id = slot.clone(); self.start_words(id.clone()); self.try_out(op); id }
            Op::Change { ref thing, ref to } if to.contains_key("text") && page.thing(thing).is_some_and(|t| t.kind == Kind::Words) => { let id = format!("t:{thing}"); self.web.dress.pick = Some((thing.clone(), false)); self.start_words(id.clone()); self.try_out(op); id }
            Op::Add { ref thing } if is(thing, "words") => { let e = warren_page::edit_at_home(&page, std::slice::from_ref(&op)); let Some(t) = e.done.first().and_then(|d| d.thing.as_ref()).and_then(|t| e.doc.thing(t)).cloned() else { return }; let id = format!("t:{}", t.id); self.write_new(t, false); id }
            Op::Add { thing: ref m } | Op::Change { to: ref m, .. } if is(m, "link") || m.contains_key("url") => { if let Op::Change { thing, .. } = &op { self.web.dress.pick = Some((thing.clone(), false)); } self.web.dress.tray = Tray::Link; self.ask_link(None); self.texts.insert("link", text(m, "url")); self.texts.insert("linkname", text(m, "text")); return; }
            Op::Song { song: Some(s) } => { self.web.dress.tray = Tray::Song; self.ask_song(); self.texts.insert("tune", s.url); self.texts.insert("tunename", s.title); return; }
            _ => return,
        };
        self.web.dress.no = Some((id, why));
    }
    /// A photo was chosen, or dropped on your page: where it was asked for, or as a new one.
    pub(super) fn hang_up_here(&mut self, key: &str) {
        if self.worn(0).is_none() { return; } if self.dress.to == 0.0 { self.act(Act::Dress); self.web.dress.tray = Tray::None; }
        if let Some((at, _)) = self.web.dress.drop.take().filter(|d| self.time - d.1 < 30.0) && self.let_fall(key, at) { return; }
        if std::mem::take(&mut self.web.dress.ground) { return self.ground_photo(key); }
        // (somebody new can move nothing about yet: whatever way their first picture comes in, it is the one of the page)
        if self.quick() && self.web.swap.is_none() && self.web.dress.photo.is_none() { self.web.swap = Some("me".into()); }
        if let Some(slot) = self.web.swap.take() { if slot == "me" && !self.net.on() { self.house.rooms[0].face = key.into(); self.stale.fill(true); } self.hang_in(slot, key); return; }
        if let Some(id) = self.web.dress.photo.take() { let mut to = serde_json::Map::new(); to.insert("photo".into(), key.into()); self.does_to_page(vec![Op::Change { thing: id, to }]); return; }
        self.put_new(warren_page::Thing { kind: Kind::Photo, photo: key.into(), w: 190.0, r: [-0.05, 0.04, 0.0][self.my_page().things.len() % 3], ..Default::default() });
    }

    fn hang_in(&mut self, slot: String, key: &str) {
        let me = slot == "me"; self.does_to_page(vec![Op::Hang { slot, photo: Some(key.into()) }]); let d = &mut self.web.dress;
        // a photo of theirs hangs here and nowhere else has one: that is worth one question
        if me && d.quick && self.net.on() && self.house.rooms[0].face.is_empty() { d.asked = true; return self.face_of_page(key); } // (the first picture somebody gives is who they are here)
        let d = &mut self.web.dress; if me && self.net.on() && self.house.rooms[0].face.is_empty() && !d.asked { (d.asked, d.face) = (true, Some((key.into(), self.time))); }
    }
    /// The question about it, where a notice would stand, for as long as it takes to read it twice.
    pub(super) fn ask_mine(&mut self, pen: &mut Pen) {
        let Some(born) = self.web.dress.face.as_ref().map(|f| f.1) else { return }; let (c, age) = (self.tone(), self.time - born); let a = (age / 0.18).min(1.0) * ((ASKS - age) / 0.25).clamp(0.0, 1.0); let look = Look { size: 14.0, bold: true, ..Look::default() }; let (t, ok) = (self.tr("ใช้เป็นรูปโปรไฟล์ด้วยไหม"), self.tr("ใช้เลย")); let bw = self.long(pen, ok, 14.0, true) + 32.0;
        let t = self.fit(pen, t, look, self.w - bw - 60.0); let w = pen.kit.ty.measure(&t, None, look).0.ceil() + 20.0 + 12.0 + bw + 6.0; let x = ((self.w - w) / 2.0).round(); let y = if self.dressing() { self.floor().min(self.foot_top()) } else { self.floor() - self.moods_low() } - 70.0; let r = [x, y + (1.0 - a) * 12.0, w, 54.0];
        let op = std::mem::replace(&mut pen.op, a); self.shade(pen, r, 27.0); pen.flat(r, solid(c.ink), 27.0, 0, 0.0, None); let paper = [c.paper[0], c.paper[1], c.paper[2]]; pen.text(r[0] + 20.0, r[1] + 17.0, &t, None, look, paper, 1.0);
        let b = [r[0] + w - bw - 5.0, r[1] + 5.0, bw, 44.0]; pen.flat(b, solid(paper), 22.0, 0, 0.0, None); pen.text(b[0] + bw / 2.0, b[1] + 12.0, ok, None, Look { side: Side::Centre, ..look }, c.ink, 1.0); self.hot(pen, b, Act::Dressing(Do::Mine)); pen.op = op;
    }
    pub(super) fn asked_enough(&mut self) { if self.web.dress.face.as_ref().is_some_and(|f| self.time - f.1 > ASKS) { self.web.dress.face = None; } }
    /// The next photo that comes was let go here.
    pub fn dropped(&mut self, x: f32, y: f32) { let [x, y] = [x, y].map(|v| self.from_window(v)); self.web.dress.drop = (self.place == Place::Page(0)).then_some(([x, y], self.time)); } // (in a chat it is a photo in a chat, and says nothing of where the next one goes on the page)
    /// A photo that was let go over the page: into the place for a photo that is there, or the photo; else into the one that is picked; else it hangs where it fell.
    fn let_fall(&mut self, key: &str, at: [f32; 2]) -> bool {
        let Some(l) = self.lens() else { return false }; let p = [at[0], at[1] - self.view()[0]]; if p[1] < 0.0 || at[1] > self.foot_top() { return false; }
        let change = |a: &mut App, id: String| { let mut to = serde_json::Map::new(); to.insert("photo".into(), key.into()); a.does_to_page(vec![Op::Change { thing: id, to }]); true };
        let under = self.all_stood().iter().rev().find(|s| s.part.is_none() && l.on(s).over(p)).map(|s| s.id.clone()); if let Some(id) = under && self.thing_here(&id).is_some_and(|t| matches!(t.kind, Kind::Photo | Kind::Gif)) { return change(self, id); }
        let mut place: Option<(f32, String)> = None; for (k, _) in l.b.parts.iter().enumerate().filter(|(k, _)| self.all_stood().iter().any(|s| s.part == Some(*k) && !s.off)) { for (i, s) in self.inners(k) { if let Inner::Photo(id) = i && s.over(p) { let much = s.half[0] * s.half[1]; if place.as_ref().is_none_or(|b| much < b.0) { place = Some((much, id)); } } } }
        if let Some((_, slot)) = place { self.hang_in(slot, key); return true; } if let Some(Inner::Photo(slot)) = self.web.dress.inner.clone() { self.hang_in(slot, key); return true; } if let Some(t) = self.picked_thing().filter(|t| matches!(t.kind, Kind::Photo | Kind::Gif)) { return change(self, t.id); }
        let t = warren_page::Thing { kind: Kind::Photo, photo: key.into(), r: [-0.05, 0.04, 0.0][self.my_page().things.len() % 3], ..Default::default() }; let Some(t) = self.put_down(t, p, if l.b.w < 1000.0 { 160.0 } else { 190.0 }) else { return false };
        if let Some(Some(id)) = self.does_to_page(vec![Op::add(&t)]) { let d = &mut self.web.dress; (d.pick, d.inner, d.used) = (Some((id, false)), None, true); } true
    }

    // ---- writing
    /// While words are written: on to the next place to write in, down the page and round again.
    pub(super) fn next_words(&mut self, back: bool) {
        let (Some(l), Some(now)) = (self.lens(), self.web.edit.clone()) else { return }; let mut v: Vec<(String, String, [f32; 2], [f32; 2])> = vec![]; for (k, p) in l.b.parts.iter().enumerate().filter(|(k, _)| self.all_stood().iter().any(|s| s.part == Some(*k) && !s.off)) { for (i, s) in self.inners(k) { if let Inner::Words(id) = i { let at = l.b.words.iter().find(|w| w.id == id).map_or(s.c, |w| [w.at[0], w.at[1]]); v.push((id, p.id.clone(), at, s.c)); } } }
        v.sort_by(|a, b| ((a.2[1] / 8.0) as i32).cmp(&((b.2[1] / 8.0) as i32)).then(a.2[0].total_cmp(&b.2[0]))); if v.is_empty() { return; } let n = v.len(); let k = match v.iter().position(|w| w.0 == now) { Some(k) => (k + if back { n - 1 } else { 1 }) % n, None => 0 };
        let (id, part, _, c) = v.swap_remove(k); self.finish(); let d = &mut self.web.dress; (d.pick, d.inner) = (Some((part, true)), Some(Inner::Words(id.clone()))); self.start_words(id); self.show_between(c[1] - 60.0, c[1] + 120.0);
    }
    /// The page goes so far that what lies between these two heights of the window is seen, the upper one before all.
    fn show_between(&mut self, from: f32, to: f32) { let foot = self.foot_top() - self.view()[0]; let by = if from < 0.0 { -from } else if to > foot { -(to - foot).min(from) } else { return }; self.turn_page(by); }

    /// Changes what is picked: its words, its photo, where it leads.
    fn change_picked(&mut self) {
        let Some((id, part)) = self.web.dress.pick.clone() else { return };
        if part { let k = self.all_stood().iter().find(|s| s.part.is_some() && s.id == id).and_then(|s| s.part); let i = self.web.dress.inner.clone().or_else(|| k.and_then(|k| self.inners(k).into_iter().next()).map(|i| i.0)); self.web.dress.inner = i.clone(); return match i { Some(Inner::Words(w)) => self.start_words(w), Some(Inner::Photo(p)) => { self.finish(); self.web.swap = Some(p); self.web.dress.ground = false; self.asks.extend([Ask::Blur, Ask::Pick { most: 1, from: "any", files: false }]); } None => if let Some(t) = k.and_then(|k| self.part_opens(k)) { self.dress_act(Do::Open(t)); self.asks.push(Ask::Tick); } }; }
        let Some(t) = self.picked_thing() else { return };
        match t.kind { Kind::Words => self.start_words(format!("t:{id}")), Kind::Photo | Kind::Gif => { self.web.dress.photo = Some(id); self.asks.extend([Ask::Blur, Ask::Pick { most: 1, from: "any", files: false }]); } Kind::Link => { self.web.dress.tray = Tray::Link; self.ask_link(Some(&t)); } Kind::Song => { self.web.dress.tray = Tray::Song; self.ask_song(); } Kind::Sticker | Kind::Newer => {} }
    }
    pub(super) fn start_words(&mut self, id: String) { if self.web.edit.as_ref() == Some(&id) { self.asks.push(Ask::Focus); return; } let blank = std::mem::take(&mut self.web.dress.blank); self.finish(); self.web.dress.blank = blank; self.web.edit = Some(id); self.web.since = self.time; self.web.rev += 1; self.live = "word"; self.asks.push(Ask::Focus); }
    /// The words being changed, as they stand.
    pub(super) fn says(&self, id: &str) -> String {
        let e = self.house.rooms[0].era.as_ref(); if let Some(t) = id.strip_prefix("t:") { return if self.web.dress.blank { String::new() } else { e.and_then(|e| e.thing(t)).map(|t| t.text.clone()).unwrap_or_default() }; }
        // (a place that asks for something begins empty)
        e.and_then(|e| e.words.get(id).cloned()).unwrap_or_else(|| if self.asked_for(id).is_some() { String::new() } else { self.unwritten(0, id) })
    }
    pub(super) fn rewrite(&mut self, text: &str, done: bool) {
        let Some(id) = self.web.edit.clone() else { return }; let new = text.to_string();
        // left as it was, nothing is kept: a stroke that was already in the words is not a new line
        if text != self.says(&id) { self.web.dress.no = None; match id.strip_prefix("t:") {
            Some(_) if let Some(mut y) = self.web.dress.young.clone() => { let blank = new.trim().is_empty();
                // Thai has too many small strokes for a cloth full of spots. Whoever wants it chooses it
                let year = self.my_page().id; if self.web.dress.blank && y.of == stuck::first_letters(&year) && new.chars().any(|c| ('\u{e00}'..='\u{e7f}').contains(&c)) { y.of = stuck::plain_letters(&year).into(); self.web.dress.young = Some(y.clone()); }
                let a = self.my_page(); let w = self.wide_alone(&a, &y); let b = warren_page::Thing { text: new, ..y.clone() }; let k = self.wide_alone(&a, &b) / w.max(1.0); self.try_out(Op::add(&if blank { y } else { longer(&a.id, &b, k) })); self.web.dress.blank = blank; }
            Some(t) => if !new.trim().is_empty() { self.web.dress.blank = false; let mut to = serde_json::Map::new(); let now = self.as_large(t, &new); to.insert("text".into(), new.into()); if let Some((was, now)) = now { /* (nobody put it on a desk: there it goes along) */ let along = self.small() && was.loose; if !along { to.insert("w".into(), now.w.into()); } if !along && now.x != was.x { to.insert("x".into(), now.x.into()); } if !now.at.is_empty() { to.insert("at".into(), serde_json::to_value(now.at).unwrap_or_default()); } } self.try_out(Op::Change { thing: t.into(), to }); } else { self.web.dress.blank = true; self.web.rev += 1; },
            None => { let text = if new.trim().is_empty() && self.asked_for(&id).is_some() { None } else { Some(new) }; self.try_out(Op::Say { slot: id, text }) } } }
        if done { self.finish(); self.asks.push(Ask::Blur); }
    }
    /// These words, and as they are when others stand there in letters as large as before.
    fn as_large(&mut self, id: &str, new: &str) -> Option<(warren_page::Thing, warren_page::Thing)> {
        let was = self.web.dress.live.as_ref().map_or_else(|| self.my_page(), |l| l.before.clone()); let t = was.thing(id).filter(|t| t.kind == Kind::Words)?.clone(); let (a, b) = (self.wide_alone(&was, &t), self.wide_alone(&was, &warren_page::Thing { text: new.into(), ..t.clone() }));
        let now = longer(&was.id, &t, b / a.max(1.0)); Some((t, now))
    }
    /// Nothing is being written any more. Words nobody wrote are not kept.
    pub(super) fn finish(&mut self) {
        let Some(id) = self.web.edit.take() else { return }; self.web.rev += 1; self.web.dress.no = None;
        if self.web.dress.without().is_some() && let Some(l) = self.web.dress.live.take() { self.house.rooms[0].era = Some(l.before); let d = &mut self.web.dress; (d.young, d.blank, d.pick) = (None, false, None); return self.changed(); }
        self.settle_hand(); if std::mem::take(&mut self.web.dress.blank) && let Some(t) = id.strip_prefix("t:") { self.does_to_page(vec![Op::Remove { thing: t.into() }]); self.web.dress.pick = None; } self.asks.push(Ask::Save);
    }
    /// What was typed there and not put on yet is still there when the tray opens again.
    fn ask_link(&mut self, t: Option<&warren_page::Thing>) { let was = std::mem::replace(&mut self.web.dress.link_of, t.map(|t| t.id.clone())); if was.is_some() || t.is_some() { self.texts.insert("link", t.map_or(String::new(), |t| t.url.clone())); self.texts.insert("linkname", t.map_or(String::new(), |t| t.text.clone())); } self.web.dress.miss = None; self.live = "link"; self.asks.push(Ask::Focus); }
    fn ask_song(&mut self) { if let Some(s) = self.my_page().song.filter(|s| !s.url.is_empty() && /* (what came with the room is not in the way of what somebody looks for) */ (own_file(s) || warren_page::web(&s.url))) { /* (a file of theirs has no link anybody would know) */ self.texts.insert("tune", if warren_page::web(&s.url) { s.url } else { String::new() }); self.texts.insert("tunename", s.title); } self.web.dress.miss = None; self.live = if self.quick() { "tune" } else { "tunename" }; self.asks.push(Ask::Focus); }
    /// Not put on, and why: under the field it is about, with everything that was typed.
    fn lacks(&mut self, field: &'static str, why: &'static str) { self.web.dress.miss = Some((field, why)); self.live = field; self.web.rev += 1; self.asks.push(Ask::Focus); }
    pub(super) fn stick_link(&mut self) {
        let (url, text) = (web_address(&self.text("link")), self.text("linkname").trim().to_string()); if !warren_page::web(&url) { return self.lacks("link", if url.is_empty() { "วางลิงก์ก่อน" } else { "ลิงก์นี้ยังไม่ครบ ลองวางใหม่อีกที" }); }
        if let Some(t) = self.picked_thing().filter(|t| t.kind == Kind::Link) { let mut to = serde_json::Map::new(); to.insert("url".into(), url.into()); to.insert("text".into(), text.into()); self.does_to_page(vec![Op::Change { thing: t.id, to }]); }
        else { self.put_new(warren_page::Thing { kind: Kind::Link, w: settle::button(&text), url, text, ..Default::default() }); }
        self.typed_in(["link", "linkname"]);
    }
    fn typed_in(&mut self, f: [&'static str; 2]) { for k in f { self.texts.remove(k); } let d = &mut self.web.dress; (d.tray, d.miss, d.link_of, d.songs) = (Tray::None, None, None, None); self.asks.extend([Ask::Blur, Ask::Tick]); }
    pub(super) fn stick_song(&mut self) {
        let (url, title) = (self.text("tune").trim().to_string(), self.text("tunename").trim().to_string()); let url = if url.is_empty() || play::plays(&url) { url } else { web_address(&url) }; let was = self.my_page().song.unwrap_or_default(); let url = if url.is_empty() && !title.is_empty() && !warren_page::web(&was.url) && !was.url.is_empty() && (own_file(&was) || title == was.title) { was.url.clone() } else { url };
        if title.is_empty() && url.is_empty() { if was == Default::default() { return self.lacks("tune", "ใส่ลิงก์เพลงก่อน ถึงจะเล่นได้"); } self.does_to_page(vec![Op::Song { song: None }]); return self.typed_in(["tune", "tunename"]); }
        // (a name alone: whoever has it is looked for, and one of them is chosen)
        if url.is_empty() && self.net.on() && title.chars().count() > 1 { self.web.dress.miss = None; self.asks.push(Ask::Blur); return self.find_tune(title); }
        if url.is_empty() { return self.lacks("tune", "ใส่ลิงก์เพลงก่อน ถึงจะเล่นได้"); } if !play::a_song(&url) { return self.lacks("tune", "ลิงก์นี้ไม่ใช่เพลง ลองลิงก์จาก YouTube หรือ Spotify"); }
        if title.is_empty() { self.name_tune(&url); } let title = if title.is_empty() { self.tr("เพลงของฉัน").to_string() } else { title }; let s = warren_page::Song { by: if was.title == title { was.by.clone() } else { String::new() }, cover: if was.title == title { was.cover.clone() } else { String::new() }, title, url, ..Default::default() };
        if !self.has_song(s) { self.lacks("tune", "ลิงก์นี้ยังไม่ครบ ลองวางใหม่อีกที"); }
    }
    /// This is the song of the page now. A year without a player gets one, in the same step.
    pub(super) fn has_song(&mut self, s: warren_page::Song) -> bool {
        let mut ops = vec![Op::Song { song: Some(s) }]; if warren_page::edit_at_home(&self.my_page(), &ops).done.is_empty() { return false; }
        if self.lens().is_some_and(|l| !l.b.parts.iter().any(|p| p.id == "song")) && !self.my_page().things.iter().any(|t| t.kind == Kind::Song) && let Some(t) = self.place_for(warren_page::Thing { kind: Kind::Song, w: 230.0, ..Default::default() }) { self.web.dress.pick = Some((t.id.clone(), false)); self.web.dress.inner = None; ops.push(Op::add(&t)); }
        self.does_to_page(ops); self.typed_in(["tune", "tunename"]); true
    }
    fn inks(&self) -> Vec<String> { let mut v: Vec<String> = vec!["#ffffff".into(), "#111111".into()]; for c in warren_page::year(&self.my_page().id).map_or(&[][..], |y| &y.ink) { if !v.iter().any(|o| o == c) { v.push(c.to_string()); } } for c in ["#ff2d8a", "#ff5a00", "#ffd400", "#38d430", "#1f8bff", "#8a4dff"] { if !v.iter().any(|o| o == c) { v.push(c.into()); } } v }

    // ---- on the page
    /// A phone has a part or two of its own (the menu of 2007). The page does not know them, so they are not anybody's to move, and nothing belongs to them.
    fn has_place(&self, s: &Stood) -> bool { s.part.is_none() || self.house.rooms[0].era.as_ref().and_then(|e| warren_page::year(&e.id)).is_none_or(|y| y.part(&s.id).is_some()) }
    /// Everything that can be taken, as it lies on the window, what is on top last.
    fn takes(&self, l: &Lens) -> Vec<(usize, Stood)> {
        let mut v: Vec<(usize, Stood)> = self.all_stood().iter().enumerate().filter(|(_, s)| !s.off && self.has_place(s) && s.half[0] > 0.0 && !l.b.talks(s.g)).map(|(n, s)| (n, l.on(s))).collect(); let key = |s: &Stood| (if s.z < 0 { s.z } else if s.part.is_some() && s.z == 0 { 0 } else { s.z + 1 }, s.part.is_none());
        v.sort_by(|a, b| key(&a.1).cmp(&key(&b.1)).then(if a.1.part.is_some() && b.1.part.is_some() { (b.1.half[0] * b.1.half[1]).total_cmp(&(a.1.half[0] * a.1.half[1])) } else { a.0.cmp(&b.0) })); v
    }
    /// What is seen at this point of the page's window: whatever was drawn there last, letters before the moon behind them. Between the strokes of a part it is the smallest one round the point.
    fn under(&self, p: [f32; 2]) -> Option<usize> {
        let l = self.lens()?; let takes = self.takes(&l); let lay = self.web.laid.get(&0)?; let level = |part: bool, z: i32| (if z < 0 { z } else if part && z == 0 { 0 } else { z + 1 }, !part); let mut best: Option<((i32, bool), usize, usize)> = None;
        for (o, (n, s)) in takes.iter().enumerate().filter(|(_, t)| t.1.part.is_none()) { let k = (level(false, s.z), o, *n); if s.over(p) && best.is_none_or(|b| (k.0, k.1) >= (b.0, b.1)) { best = Some(k); } }
        // a finger is thicker than a small thing
        if best.is_none() && self.touch.on { let near = |s: &Stood| (s.half[0] < 22.0 || s.half[1] < 22.0) && Stood { half: s.half.map(|v| v.max(22.0)), ..s.clone() }.over(p); if let Some((n, s)) = takes.iter().filter(|t| t.1.part.is_none() && near(&t.1)).min_by(|a, b| { let d = |s: &Stood| (s.c[0] - p[0]).hypot(s.c[1] - p[1]); d(&a.1).total_cmp(&d(&b.1)) }) { best = Some((level(false, s.z), usize::MAX, *n)); } }
        // (a shade over a photo is looked through and not pressed: the photo is meant)
        for (o, d) in l.b.draw.iter().enumerate().filter(|(_, d)| d.p > 0 && !matches!(d.what, Put::Fade { .. } | Put::Glow { .. }) && holds(&d.on, &|c| self.holds(0, c))) {
            let Some((n, s)) = takes.iter().find(|t| t.1.part == Some(d.p - 1)) else { continue }; let k = (level(true, s.z), o, *n); if best.is_some_and(|b| (b.0, b.1) > (k.0, k.1)) { continue; }
            let r = match (&d.what, d.at) { (_, Some(r)) => r, (Put::Word { x, y, w, style, .. }, None) => [*x, y - style.s, *w, style.s * 1.25], _ => continue }; /* (of what is cut off there is no more than is seen) */ let r = d.clip.map_or(r, |c| { let (x, y) = (r[0].max(c[0]), r[1].max(c[1])); [x, y, (r[0] + r[2]).min(c[2]) - x, (r[1] + r[3]).min(c[3]) - y] }); if r[2] <= 0.0 || r[3] <= 0.0 { continue; } let r = l.flow.at(d.g, r, true); let way = lay.shifts.get(d.p - 1).map_or_else(Default::default, |s| s.way);
            if l.on(&Stood { id: String::new(), part: None, g: d.g, c: way.at(mid(r)), half: [r[2] / 2.0 * way.s, r[3] / 2.0 * way.s], r: way.r, z: 0, off: false, read: false }).over(p) { best = Some(k); }
        }
        best.map(|b| b.2).or_else(|| takes.iter().rev().find(|t| t.1.over(p)).map(|t| t.0))
    }
    /// The same for a press: which thing is meant.
    pub(super) fn meant(&self, a: Act, at: [f32; 2]) -> Act { if let Act::Dressing(Do::Take(_)) = a && let Some(n) = self.under([at[0], at[1] - self.view()[0]]) { Act::Dressing(Do::Take(n)) } else { a } }
    /// The words and photos in part number `k` that are yours to change, on the window.
    pub(super) fn inners(&self, k: usize) -> Vec<(Inner, Stood)> {
        let (Some(l), Some(lay)) = (self.lens(), self.web.laid.get(&0)) else { return vec![] }; let e = self.my_page(); let real = self.net.on(); let theirs = |id: &str| id.starts_with('@') || (real && (id.starts_with("n-") || id.starts_with("f-"))); let way = lay.shifts.get(k).map_or_else(Default::default, |s| s.way);
        let on = |g: usize, r: [f32; 4]| { let r = l.flow.at(g, r, true); l.on(&Stood { id: String::new(), part: None, g, c: way.at(mid(r)), half: [r[2] / 2.0 * way.s, r[3] / 2.0 * way.s], r: way.r, z: 0, off: false, read: false }) }; let mut v = vec![];
        for d in l.b.draw.iter().filter(|d| d.p == k + 1 && holds(&d.on, &|c| self.holds(0, c))) { if let (Put::Art { id: Some(id), under, .. }, Some(at)) = (&d.what, d.at) && !theirs(id) {
            let known = |k: &str| self.photos.iter().position(|p| p == k).map(|n| self.ratios.get(&Pic::Photo(n as u32)).copied().unwrap_or(1.0)); let at = match e.photos.get(id).and_then(|k| known(k)) { Some(r) => l.b.hung(d, under, r), None if real && id == "me" => l.b.hung(d, under, known(&self.house.rooms[0].face).unwrap_or(0.85)), None => at }; let at = d.clip.map_or(at, |c| { let (x, y) = (at[0].max(c[0]), at[1].max(c[1])); [x, y, (at[0] + at[2]).min(c[2]) - x, (at[1] + at[3]).min(c[3]) - y] });
            if !v.iter().any(|(i, _)| *i == Inner::Photo(id.clone())) { v.push((Inner::Photo(id.clone()), on(d.g, at))); } } }
        for w in l.b.words.iter().filter(|w| w.p == k + 1 && !theirs(&w.id) && holds(&w.on, &|c| self.holds(0, c))) { v.push((Inner::Words(w.id.clone()), on(w.g, [w.at[0] - 3.0, w.at[1] - 2.0, w.at[2] + 6.0, w.at[3] + 4.0]))); } v
    }
    /// The hands' side of your page: what can be taken, what is picked and its corners, the lines things fall into, and the place to type.
    pub(super) fn hands(&mut self, pen: &mut Pen, touch: bool) {
        let Some(l) = self.lens() else { return }; let all = self.takes(&l); let picked = self.picked().map(|s| l.on(&s)); let foot = self.foot_top() - self.view()[0]; let op = pen.op; let busy = self.web.dress.take.is_some();
        // (a new page: a picture or words can be pressed where they are, and nothing has a handle)
        if self.quick() { for (n, s) in &all { self.mark(touch, s.c, s.half.map(|v| v.max(9.0)), s.r, Act::Dressing(Do::Take(*n))); } if self.web.edit.is_some() { if let Some(s) = &picked { ring(pen, s, 6.0, 2.0); } self.writing_box(pen, touch, picked.as_ref(), foot); } return; }
        for (n, s) in &all { self.mark(touch, s.c, s.half.map(|v| v.max(9.0)), s.r, Act::Dressing(Do::Take(*n))); } if let Some(s) = &picked && s.part.is_none() && let Some((n, _)) = all.iter().find(|a| a.1.id == s.id && a.1.part.is_none()) { self.mark(touch, s.c, s.half.map(|v| v.max(16.0)), s.r, Act::Dressing(Do::Take(*n))); }
        // when it begins, everything shows once that it can be taken; then only what the pointer is on
        let t = self.time - self.web.dress.since; let all_at_once = if t < 1.7 { ((1.7 - t) / 0.7).min(1.0) } else { 0.0 }; let mouse = [self.mouse[0], self.mouse[1] - self.view()[0]]; let over = if self.press.is_none() && self.mouse[1] < self.foot_top() { self.under(mouse) } else { None };
        for (n, s) in &all { let a = if over == Some(*n) { 1.0 } else { all_at_once * if s.part.is_some() { 0.8 } else { 0.0 } }; if a > 0.02 && picked.as_ref().is_none_or(|p| p.id != s.id || p.part.is_some() != s.part.is_some()) { pen.op = op * a; ring(pen, s, 3.0, 1.0); } } pen.op = op;
        for (a, v) in self.web.dress.along.into_iter().enumerate() { if let Some(v) = v { pen.flat(if a == 0 { [v.round(), 0.0, 1.0, self.view()[1]] } else { [0.0, v.round(), self.w, 1.0] }, HOT, 0.0, 0, 0.0, None); } }
        if let Some(s) = &picked {
            if !busy && let Some(k) = s.part { for (i, r) in self.inners(k) { let on = self.web.dress.inner.as_ref() == Some(&i); pen.op = op * if on { 1.0 } else { 0.55 }; pen.flat([r.c[0] - r.half[0], r.c[1] - r.half[1], r.half[0] * 2.0, r.half[1] * 2.0], if on { HOT } else { [1.0, 1.0, 1.0, 0.9] }, 2.0, 0, 1.0, Some([r.c[0], r.c[1], r.r])); } pen.op = op; }
            ring(pen, s, 6.0, 2.0); if !busy || self.web.dress.take.as_ref().is_some_and(|t| t.hold == Hold::Turn) { self.corners(pen, s, touch, foot, busy); }
        }
        if self.web.edit.is_some() { self.writing_box(pen, touch, picked.as_ref(), foot); }
    }
    fn corners(&mut self, pen: &mut Pen, s: &Stood, touch: bool, foot: f32, turning: bool) {
        let writes = match s.part { Some(k) => !self.inners(k).is_empty() || self.part_opens(k).is_some(), None => self.picked_thing().is_some_and(|t| t.kind != Kind::Sticker) }; let (sin, cos) = s.r.sin_cos(); let far = s.half.map(|h| (h + 6.0).max(27.0)); let ink = [0.07; 3];
        // what is larger than the window has its corners at the window's edge, and what is not in it has none
        let r = s.reach(); let roof = self.roof_of_page(); if s.c[1] + r[1] < roof || s.c[1] - r[1] > foot { return; }
        let width = self.w; let at = |x: f32, y: f32| { let (dx, dy) = (x * far[0], y * far[1]); [(s.c[0] + dx * cos - dy * sin).clamp(22.0, width - 22.0), (s.c[1] + dx * sin + dy * cos).clamp(22.0 + roof, (foot - 24.0).max(22.0 + roof))] }; let top = self.on_top();
        for (x, y, c, icon) in [(-1.0, -1.0, Corner::Off, icons::CLOSE), (1.0, -1.0, Corner::Write, icons::PENCIL), (-1.0, 1.0, Corner::Layer, if top { icons::BEHIND } else { icons::FRONT }), (1.0, 1.0, Corner::Turn, icons::GROW)] {
            if (c == Corner::Write && !writes) || (turning && c != Corner::Turn) { continue; } let p = at(x, y); let z = 14.0; pen.flat([p[0] - z - 1.0, p[1] - z + 0.5, z * 2.0 + 2.0, z * 2.0 + 2.0], [0.0, 0.0, 0.0, 0.3], z + 1.0, 0, 0.0, None); pen.flat([p[0] - z, p[1] - z, z * 2.0, z * 2.0], [1.0; 4], z, 0, 0.0, None);
            pen.icon(p, icon, 16.0, ink, 1.0); self.mark(touch, p, [22.0; 2], 0.0, Act::Dressing(Do::Corner(c)));
        }
        // what it is, over its head
        if let Some(k) = s.part && !turning && let Some(l) = self.lens() { let t = self.tr(called(&l.b.parts[k].id)); let w = self.long(pen, t, 11.5, true) + 18.0; let r = s.reach(); let x = (s.c[0] - w / 2.0).clamp(46.0, (self.w - w - 46.0).max(46.0)); let y = (s.c[1] - r[1] - 6.0 - 11.0).clamp(11.0 + roof, (foot - 40.0).max(11.0 + roof)); if s.half[0] > 70.0 { pen.flat([x, y, w, 22.0], [1.0; 4], 11.0, 0, 0.0, None); pen.text(x + w / 2.0, y + 3.0, t, None, Look { size: 11.5, bold: true, side: Side::Centre, ..Look::default() }, ink, 1.0); } }
    }
    /// The box to type in, by what is being changed: as high as what is in it, up to five lines.
    fn writing_box(&mut self, pen: &mut Pen, touch: bool, picked: Option<&Stood>, foot: f32) {
        let Some(id) = self.web.edit.clone() else { return }; let text = self.says(&id); let s = picked.and_then(|s| s.part).and_then(|k| self.inners(k).into_iter().find(|i| i.0 == Inner::Words(id.clone())).map(|i| i.1)).or(picked.cloned()); let (c, half) = s.map_or(([self.w / 2.0, 60.0], [0.0; 2]), |s| (s.c, s.reach()));
        // a new line is taken where there is room for one (or where there is one already)
        let many = id.starts_with("t:") || text.contains('\n') || self.house.rooms[0].era.as_ref().and_then(|e| warren_page::year(&e.id)).and_then(|y| y.slot(&id)).is_some_and(|s| s.lines > 1); let hand = self.keys > self.foot; let w = (half[0] * 2.0).clamp(300.0, 520.0).min(self.w - 20.0);
        let look = Look { size: 15.0, ..Look::default() }; let lead = (look.size * look.lead).round(); let rows = if many { let t = if text.is_empty() || text.ends_with('\n') { format!("{text}a") } else { text.clone() }; (pen.kit.ty.measure(&t, None, Look { max: w - 30.0, ..look }).1 / lead).round().clamp(1.0, if hand { 3.0 } else { 5.0 }) } else { 1.0 };
        let h = rows * lead + 33.0; let x = (c[0] - w / 2.0).clamp(10.0, (self.w - w - 10.0).max(10.0)); let y = if hand { foot - h - 8.0 } else if c[1] + half[1] + h + 24.0 < foot { c[1] + half[1] + 18.0 } else { (c[1] - half[1] - h - 18.0).min(foot - h - 8.0).max(8.0) };
        let t = self.tone(); let no = self.web.dress.no.as_ref().filter(|n| n.0 == id).map(|n| n.1); let red = era::hex(bar::RED); self.shade(pen, [x, y, w, h], 12.0); pen.flat([x, y, w, h], t.paper, 12.0, 0, 0.0, None); pen.flat([x, y, w, h], if no.is_some() { red } else { t.line }, 12.0, 0, if no.is_some() { 1.5 } else { 1.0 }, None); let hint = self.tr(if let Some(no) = no { no } else if hand || touch && self.touch.on || !self.wide() { "แตะที่อื่นเมื่อเสร็จ" } else if many { "Enter = เสร็จ    Shift + Enter = ขึ้นบรรทัดใหม่" } else { "Enter = เสร็จ" }); pen.text(x + 13.0, y + h - 20.0, hint, None, Look { size: 11.0, bold: no.is_some(), ..Look::default() }, if no.is_some() { [1.0, 0.36, 0.45] } else { t.soft }, 1.0);
        if text.is_empty() { let hint = self.asked_for(&id).map(|t| t.lines().next().unwrap_or("")).unwrap_or(self.tr("พิมพ์เลย")); pen.text(x + 13.0, y + 8.0, hint, None, look, t.soft, 0.7); }
        self.mark(touch, [x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0], 0.0, Act::Type("word")); if touch { self.live = "word"; self.offer("word", Field { id: "word".into(), x: x + 13.0, y: y + 7.0, w: w - 26.0, h: rows * lead + 2.0, text, size: 15.0, ink: t.ink, lines: many, ..Field::default() }); }
    }

    // ---- in words (spoken.rs)
    pub(super) fn dress_name(&self, d: Do) -> Option<String> {
        let sticker = |of: &str| self.tr(named_sticker(of)).to_string(); let two = |a: &'static str, b: String| if b.is_empty() { self.tr(a).to_string() } else { format!("{} {b}", self.tr(a)) };
        Some(match d {
            Do::Take(n) => { let s = self.all_stood().get(n)?; if s.part.is_some() { return Some(self.tr(called(&s.id)).into()); } let t = &self.thing_here(&s.id)?; match t.kind { Kind::Sticker if t.stamped().is_some() => two("สแตมป์", t.stamped().map_or(String::new(), |m| self.month_said(m))), Kind::Sticker => two("สติกเกอร์", if t.photo.is_empty() { sticker(&t.of) } else { String::new() }), Kind::Photo | Kind::Gif => self.tr("รูป").into(), Kind::Words => two("ข้อความ", t.text.clone()), Kind::Link => two("ลิงก์", t.text.clone()), _ => self.tr("เพลง").into() } }
            Do::Corner(c) => self.tr(match c { Corner::Off => "เอาออก", Corner::Write => "แก้", Corner::Layer => if self.on_top() { "ไว้หลังสุด" } else { "ไว้หน้าสุด" }, Corner::Turn => "ลากเพื่อย่อ ขยาย หรือหมุน" }).into(),
            Do::Open(_) | Do::Photo | Do::Words | Do::Ai => self.tools().into_iter().find(|t| t.0 == d).map(|t| self.tr(t.2).to_string())?, Do::Leave => self.tr("เก็บไว้ก่อน").into(), Do::Found(k) => { let s = self.web.dress.songs.as_ref()?.1.as_ref()?.get(k)?; format!("{} {} {}", self.tr("ใส่เพลง"), s.title, s.by) } Do::Undo => self.tr("ย้อน").into(), Do::Redo => self.tr("ทำซ้ำ").into(), Do::Sticker(k) => two("สติกเกอร์", sticker(warren_page::stickers().get(k)?.id)), Do::Stamps => self.tr("ติดสแตมป์บนห้องคุณ").into(), Do::Rains(on) => self.tr(if on { "โปรยลงมา" } else { "ติดบนห้อง" }).into(), Do::Fall(k) => two("โปรย", sticker(warren_page::stickers().get(k)?.id)), Do::Stamp(k) => two("สแตมป์", self.month_said(self.stamps().get(k)?.stamped()?)),
            Do::Face(k) => format!("{} {}", self.tr("ตัวหนังสือแบบที่"), k + 1), Do::Ink(k) => format!("{} {}", self.tr("สีที่"), k + 1), Do::Cut(k) => format!("{} {}", self.tr("ลายที่"), k + 1), Do::Frame(k) => format!("{} {}", self.tr("กรอบแบบที่"), k + 1), Do::Hue => self.tr("สีทั้งห้อง").into(), Do::Ground(k) => two("พื้นหลัง", self.ground_name(k)), Do::Behind => self.tr("ใส่รูปเป็นพื้นหลัง").into(), Do::Friend(i) => self.name(i), Do::Close => self.tr("ใกล้แค่ไหน").into(), Do::Set(k) => if k == 0 { self.tr("ตัวหนังสือของปีนี้").into() } else { format!("{} {k}", self.tr("ตัวหนังสือแบบที่")) },
            Do::Row(n) => return self.quick_name(n), Do::All => self.tr("แต่งเองละเอียด").into(), Do::Mine => self.tr("ใช้เลย").into(), Do::Stick | Do::Play | Do::Back(_) | Do::Home | Do::File | Do::Silent | Do::Lay | Do::Laid | Do::Bare => return None,
        })
    }
    /// A part of the year: what is written on it is its own. What lies under a sticker is not the sticker's.
    pub(super) fn dress_part(&self, d: Do) -> bool { matches!(d, Do::Take(n) if self.all_stood().get(n).is_some_and(|s| s.part.is_some())) }
    pub(super) fn dress_on(&self, d: Do) -> bool { match d { Do::Take(n) => self.all_stood().get(n).is_some_and(|s| self.web.dress.pick.as_ref().is_some_and(|p| p.0 == s.id && p.1 == s.part.is_some())), Do::Open(t) => self.web.dress.tray == t, Do::Rains(on) => self.web.dress.rains == on, Do::Fall(k) => warren_page::stickers().get(k).is_some_and(|s| s.id == self.my_page().fall), Do::Friend(i) => self.my_page().friends.is_some_and(|f| f.contains(&self.house.rooms[i].id)), Do::Ground(k) => self.web.dress.tray == Tray::Ground && self.ground_on(k), _ => false } }

    // ---- at the foot
    fn dock(&self) -> [f32; 4] {
        let all = self.top + self.h + self.foot; if self.wide() { let w = if self.quick() { 480.0 } else { self.tools().len() as f32 * 66.0 + 132.0 + 118.0 + 26.0 }; return [((self.w - w) / 2.0).round(), all - FOOT - 16.0, w, FOOT]; } let h = FOOT + self.safe[1]; [0.0, all - h, self.w, h]
    }
    /// Where the foot begins: nothing of the page can be pressed below it.
    pub(super) fn foot_top(&self) -> f32 { if !self.dressing() { return self.top + self.h; } let t = self.tray_high(); let base = self.tray_base(); if t > 0.0 { base - t - if self.wide() { 10.0 } else { 0.0 } } else { base - if self.wide() { 10.0 } else { 0.0 } } }
    fn tray_base(&self) -> f32 { let d = self.dock()[1]; if self.keys > self.foot { d.min(self.top + self.h + self.foot - self.keys) } else { d } }
    fn tray_high(&self) -> f32 {
        let old = self.worn(0).is_none(); match self.web.dress.tray { _ if old => 160.0, Tray::Years => if self.wide() { 170.0 } else { 154.0 }, Tray::Stickers => if self.wide() { 258.0 } else { 240.0 }, Tray::Link => if self.web.dress.miss.is_some() { 138.0 } else { 116.0 }, Tray::Song => 168.0 + if self.web.dress.miss.is_some() { 22.0 } else { 0.0 } + self.tunes_tall(), Tray::Away => 64.0, Tray::Ground => 142.0, Tray::Friends => 144.0, Tray::None if self.quick() => self.quick_tall(), Tray::None if self.lays_photo() => 96.0, Tray::None => match self.picked_thing().map(|t| t.kind) { Some(Kind::Words) => 112.0, Some(Kind::Link) => 60.0, Some(Kind::Photo | Kind::Gif) => 100.0, _ => (if self.words_picked().is_some() { 62.0 } else { 0.0 }) + if self.part_tools().is_empty() { 0.0 } else { 52.0 } + if self.words_picked().is_none() && !self.part_tools().is_empty() { 8.0 } else { 0.0 } } }
    }
    fn tools(&self) -> Vec<(Do, &'static str, &'static str)> {
        let mut v = vec![(Do::Open(Tray::Years), icons::YEARS, "ปี"), (Do::Open(Tray::Ground), icons::BEHIND, "พื้นหลัง"), (Do::Photo, icons::IMAGE, "รูป"), (Do::Open(Tray::Stickers), icons::STICKER, "สติกเกอร์"), (Do::Words, icons::FONT, "ข้อความ"), (Do::Open(Tray::Link), icons::LINK, "ลิงก์"), (Do::Open(Tray::Song), icons::MUSIC, "เพลง")]; if self.worn(0).is_none() { v.truncate(1); } /* (where one would set that up: on a phone it is in the settings, and nobody takes it for something that draws) */ if self.net.on() && self.wide() { v.push((Do::Ai, icons::AI, "AI")); }
        if self.house.rooms[0].era.as_ref().is_some_and(|e| e.moved.values().any(|m| m.off)) { v.push((Do::Open(Tray::Away), icons::AWAY, "ที่เก็บไว้")); } v
    }
    pub(super) fn dress_foot(&mut self, pen: &mut Pen) {
        let a = self.dress.x.clamp(0.0, 1.0); if self.place != Place::Page(0) || a < 0.003 { return; } let on = self.dress.to > 0.0; let c = self.tone(); let [x, y, w, h] = self.dock(); let was = std::mem::replace(&mut pen.op, a); let wide = self.wide(); let y = y + (1.0 - a) * 30.0;
        if self.keys <= self.foot {
            if wide { self.shade(pen, [x, y, w, h], 20.0); pen.flat([x, y, w, h], c.paper, 20.0, 0, 0.0, None); pen.flat([x, y, w, h], c.line, 20.0, 0, 1.0, None); } else { pen.flat([x, y, w, h + 40.0], c.paper, 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], c.line, 0.0, 0, 0.0, None); }
            self.mark(on, [x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0], 0.0, Act::Panel); let tools = if self.quick() { self.quick_foot(pen, on, [x, y, w, h]); vec![] } else { self.tools() }; let step = if wide { 66.0 } else { w / tools.len() as f32 }; let from = if wide { x + 13.0 } else { x }; let size = if wide { 12.0 } else { /* (one size for all of them) */ let long = tools.iter().map(|(_, _, t)| self.long(pen, self.tr(t), 11.5, true)).fold(1.0, f32::max); (11.5 * (step - 4.0) / long).clamp(9.5, 11.5) };
            for (n, (d, icon, t)) in tools.into_iter().enumerate() {
                let r = [from + n as f32 * step, y + 2.0, step, FOOT - 4.0]; let now = matches!(d, Do::Open(t) if t == self.web.dress.tray); if now { pen.flat([r[0] + 3.0, r[1] + 3.0, r[2] - 6.0, r[3] - 6.0], c.lift, 14.0, 0, 0.0, None); } else if on { self.glow(pen, [r[0] + 3.0, r[1] + 3.0, r[2] - 6.0, r[3] - 6.0], 14.0); }
                let ink = if now { c.ink } else { c.soft }; pen.icon([r[0] + step / 2.0, y + 23.0], icon, 22.0, c.ink, if now { 1.0 } else { 0.86 }); let t = self.tr(t); let l = Look { size, bold: now, side: Side::Centre, ..Look::default() }; pen.text(r[0] + step / 2.0, y + 38.0, t, None, l, ink, 1.0); if on { self.hot(pen, r, Act::Dressing(d)); }
            }
        }
        // away, back, forward, done: with the rest on a wide window, over the app's bar on a phone
        let (undo, redo) = (self.can_undo(), self.can_redo()); let (ux, uy, dx) = if wide { (x + w - 118.0 - 132.0 - 6.0, y + FOOT / 2.0, x + w - 114.0) } else { pen.flat([0.0, 0.0, self.w, self.top - 1.0], c.paper, 0.0, 0, 0.0, None); self.mark(on, [self.w / 2.0, self.top / 2.0], [self.w / 2.0, self.top / 2.0], 0.0, Act::Panel); (10.0, self.top - bar::TOP / 2.0, self.w - 94.0) };
        let new = self.quick(); if wide && new {} else if wide { pen.flat([ux - 5.0, y + 14.0, 1.0, FOOT - 28.0], c.line, 0.0, 0, 0.0, None); } else { let t = self.tr(if self.quick() { "ห้องใหม่ของคุณ" } else { "แต่งห้อง" }); pen.text(self.w / 2.0, uy - 11.0, t, None, Look { size: 16.0, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); }
        if !new { for (n, (icon, can, d)) in [(icons::CLOSE, true, Do::Leave), (icons::UNDO, undo, Do::Undo), (icons::REDO, redo, Do::Redo)].into_iter().enumerate() { let step = if wide { 44.0 } else { 42.0 }; let p = [ux + step / 2.0 + n as f32 * step, uy]; if can && on { self.knob(pen, p, icon, 20.0, c.ink, Act::Dressing(d)); } else { pen.icon(p, icon, 20.0, c.ink, 0.22); } }
        let t = self.tr("เสร็จ"); let r = if wide { [dx, y + 11.0, 100.0, 40.0] } else { [dx, uy - 16.0, 84.0, 32.0] }; self.button(pen, r, t, true, on, Act::Done); }
        self.kit_tray(pen, on, y - self.dock()[1]); if on && !self.web.dress.used && self.notice.is_none() && self.web.dress.pick.is_none() && self.tray_high() == 0.0 { let t = self.tr(if wide { "คลิกอะไรก็ได้ แล้วลาก" } else { "แตะค้างอะไรก็ได้ แล้วลาก" }); let tw = self.long(pen, t, 13.5, true) + 34.0; let r = [(self.w - tw) / 2.0, self.foot_top() - 46.0, tw, 34.0]; self.shade(pen, r, 17.0); pen.flat(r, solid(c.ink), 17.0, 0, 0.0, None); pen.text(self.w / 2.0, r[1] + 7.0, t, None, Look { size: 13.5, bold: true, side: Side::Centre, ..Look::default() }, [c.paper[0], c.paper[1], c.paper[2]], 1.0); }
        pen.op = was;
    }
    /// A row of things to choose from: in the middle while it fits, under the finger when it does not. Gives back where it starts.
    fn kit_row(&mut self, pen: &mut Pen, on: bool, n: u8, [x, y, w, h]: [f32; 4], long: f32) -> f32 { pen.clip = [x, y, x + w, y + h]; let p = Pane::Kit(n); let slid = self.roll(p, long - w); self.mark(on, [x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0], 0.0, Act::Pane(p)); if long <= w { x + (w - long) / 2.0 } else { x - slid } }
    fn kit_tray(&mut self, pen: &mut Pen, on: bool, dy: f32) {
        let h = self.tray_high(); if h == 0.0 { return; } let c = self.tone(); let wide = self.wide(); let y = self.tray_base() - h - if wide { 10.0 } else { 0.0 } + dy; let (tray, thing) = (if self.worn(0).is_none() { Tray::Years } else { self.web.dress.tray }, self.picked_thing());
        let w = if !wide { self.w } else { (match (tray, thing.as_ref().map(|t| t.kind)) { (Tray::Years, _) => (era::ERAS.len() as f32 + 1.0) * 112.0 + 10.0, (Tray::Stickers, _) => 700.0, (Tray::Link | Tray::Song, _) => 460.0, (Tray::None, Some(Kind::Photo | Kind::Gif)) => 470.0, (Tray::Ground, _) => 820.0, (Tray::Friends, _) => 660.0, (Tray::None, _) if self.quick() => 480.0, (Tray::None, None) => if self.lays_photo() || self.words_picked().is_some() { 560.0 } else { 40.0 + self.part_tools().len() as f32 * 150.0 }, _ => 620.0 } as f32).min(self.w - 40.0) }; let x = ((self.w - w) / 2.0).round(); let r = [x, y, w, h];
        if wide { self.shade(pen, r, 18.0); pen.flat(r, c.paper, 18.0, 0, 0.0, None); pen.flat(r, c.line, 18.0, 0, 1.0, None); } else { pen.flat(r, c.paper, 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], c.line, 0.0, 0, 0.0, None); } self.mark(on, mid(r), [w / 2.0, h / 2.0], 0.0, Act::Panel);
        let clip = pen.clip; let side = if wide { 14.0 } else { 0.0 }; let inner = [x + side, y, w - side * 2.0, h];
        match tray {
            Tray::Years => self.years(pen, on, inner), Tray::Stickers => self.stickers(pen, on, inner),
            Tray::Link => self.two_fields(pen, on, inner, [("link", "วางลิงก์ตรงนี้"), ("linkname", "ชื่อที่จะโชว์ (ไม่ใส่ก็ได้)")], "แปะ", Do::Stick), Tray::Song => self.song_tray(pen, on, inner), Tray::Ground => self.grounds_tray(pen, on, inner), Tray::Friends => self.friends_tray(pen, on, inner), Tray::None if self.quick() => self.quick_card(pen, on, inner), Tray::None if self.lays_photo() => self.laying_tray(pen, on, inner),
            Tray::Away => { let all: Vec<(usize, &'static str)> = self.lens().map_or(vec![], |l| { let e = self.my_page(); l.b.parts.iter().enumerate().filter(|(_, p)| e.moved.get(&p.id).is_some_and(|m| m.off)).map(|(k, p)| (k, called(&p.id))).collect() }); let l: Vec<(usize, &str, f32)> = all.into_iter().map(|(k, t)| { let t = self.tr(t); (k, t, self.long(pen, t, 13.0, true) + 30.0) }).collect(); let mut at = self.kit_row(pen, on, 0, inner, l.iter().map(|a| a.2 + 8.0).sum::<f32>() + 16.0) + 12.0; for (k, t, tw) in l { self.button(pen, [at, y + 15.0, tw, 34.0], t, false, on, Act::Dressing(Do::Back(k))); at += tw + 8.0; } }
            Tray::None => match thing { Some(t) if t.kind == Kind::Words => self.lettering_of(pen, on, inner, &t), Some(t) if t.kind == Kind::Link => { let at = [inner[0], y + 8.0, inner[2], 44.0]; self.inks_of(pen, on, 1, at, &t, false); } Some(t) => self.frames_of(pen, on, inner, &t), None => {
                let mut at = y; if let Some(slot) = self.words_picked() { self.letters_tray(pen, on, inner, &slot); at += 54.0; pen.clip = clip; } let l: Vec<(Do, &str, f32)> = self.part_tools().into_iter().map(|(d, t)| { let t = self.tr(t); (d, t, self.long(pen, t, 14.5, true) + 32.0) }).collect(); if !l.is_empty() { let mut px = self.kit_row(pen, on, 3, [inner[0], at, inner[2], y + h - at], l.iter().map(|b| b.2 + 8.0).sum::<f32>() + 16.0) + 12.0; for (d, t, bw) in l { self.button(pen, [px, at + 11.0, bw, 38.0], t, false, on, Act::Dressing(d)); px += bw + 8.0; } } } },
        }
        pen.clip = clip;
    }
    /// Your own page in each of the years, and all its colours turned at once.
    fn years(&mut self, pen: &mut Pen, on: bool, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let old = if self.net.on() { self.house.rooms[0].older } else { !self.house.rooms[0].page.things.is_empty() }; let n = era::ERAS.len() + usize::from(old); let gap = if self.wide() { 14.0 } else { 9.0 }; let tw = ((w - 24.0 - gap * (n as f32 - 1.0)) / n as f32).clamp(98.0, 128.0); let th = (tw / 1.6).round(); let now = self.house.rooms[0].era.as_ref().map_or("", |e| e.id.as_str()).to_string(); let worn = self.worn(0).is_some();
        let long = n as f32 * (tw + gap) - gap + 24.0;
        // the one that is worn is in sight when the row comes
        if long > w && !self.rolls.contains_key(&Pane::Kit(0)) { let k = era::ERAS.iter().position(|e| e.0 == now).unwrap_or(if worn { 0 } else { n - 1 }); let end = long - w; self.rolls.insert(Pane::Kit(0), [(12.0 + k as f32 * (tw + gap) + tw / 2.0 - w / 2.0).clamp(0.0, end), end]); }
        let mut at = self.kit_row(pen, on, 0, [x, y, w, th + 44.0], long) + 12.0; let ty = y + 14.0;
        for k in 0..n {
            let (id, name) = era::ERAS.get(k).copied().unwrap_or(("", "ห้องเดิม")); let here = id == now; let r = [at, ty, tw, th]; let look = Look { size: 12.0, bold: here, side: Side::Centre, ..Look::default() }; let name = self.tr(name); let look = if pen.kit.ty.measure(name, None, look).0 > tw + gap - 5.0 { Look { size: 11.0, ..look } } else { look }; let name = self.fit(pen, name, look, tw + gap - 5.0); pen.flat(r, c.lift, 9.0, 0, 0.0, None);
            // your own page in each of them, not somebody else's: that is what you choose between
            if id.is_empty() { pen.art(r, Pic::Poster(self.world(0) as u32), None, 9.0, Fix::default(), None, None); } else { let p = if here { 0 } else { era::TRIED + k }; self.doors.insert(p); pen.art(r, Pic::Still(p as u32), None, 9.0, Fix::default(), None, None); }
            if here { pen.flat([r[0] - 4.0, r[1] - 4.0, tw + 8.0, th + 8.0], solid(c.ink), 12.0, 0, 2.5, None); } else { pen.flat(r, c.line, 9.0, 0, 1.0, None); } pen.text(at + tw / 2.0, ty + th + 8.0, &name, None, look, if here { c.ink } else { c.soft }, 1.0);
            if on { self.hot(pen, [at - gap / 2.0, ty - 6.0, tw + gap, th + 34.0], if here { Act::Panel } else { Act::Era(k) }); } at += tw + gap;
        }
        if !worn { return; } pen.clip = [x, y, x + w, y + h]; let b = [x + 40.0, y + h - 30.0, w - 80.0, 12.0]; self.web.dress.hue = [b[0], b[2]]; let n = 48; let e = self.house.rooms[0].era.as_ref().map_or(0.0, |e| e.hue); let tau = std::f32::consts::TAU;
        for k in 0..n { let a = (k as f32 + 0.5) / n as f32; let s = b[2] / n as f32; let sq = if k == 0 { 0b0110 } else if k == n - 1 { 0b1001 } else { 15 }; pen.flat([b[0] + k as f32 * s, b[1], s + 0.6, b[3]], hue([1.0, 0.25, 0.6, 1.0], (a - 0.5) * tau), 6.0, sq, 0.0, None); }
        let at = b[0] + ((e / tau + 0.5).rem_euclid(1.0)) * b[2]; let z = 12.0; pen.flat([at - z - 1.0, b[1] + 6.0 - z, z * 2.0 + 2.0, z * 2.0 + 2.0], [0.0, 0.0, 0.0, 0.3], z + 1.0, 0, 0.0, None); pen.flat([at - z, b[1] + 6.0 - z, z * 2.0, z * 2.0], [1.0; 4], z, 0, 0.0, None); pen.flat([at - z + 3.0, b[1] + 9.0 - z, z * 2.0 - 6.0, z * 2.0 - 6.0], hue([1.0, 0.25, 0.6, 1.0], e), z, 0, 0.0, None);
        if on { self.hot(pen, [b[0] - 14.0, b[1] - 18.0, b[2] + 28.0, 48.0], Act::Dressing(Do::Hue)); }
    }
    /// Real things, cut out: the stamps of the card first, then those of the year that is worn.
    fn stickers(&mut self, pen: &mut Pen, on: bool, [x, y, w, h]: [f32; 4]) {
        let e = self.my_page(); let year = &e.id; let rains = self.web.dress.rains; let c = self.tone(); let side = 12.0;
        // stuck on, or falling over all of it when somebody comes by
        { let mut at = x + side; for (t, to) in [("ติดบนห้อง", false), ("โปรยลงมา", true)] { let t = self.tr(t); let bw = self.long(pen, t, 14.5, true) + 28.0; self.button(pen, [at, y + 8.0, bw, 36.0], t, rains == to, on, Act::Dressing(Do::Rains(to))); at += bw + 6.0; }
          if rains { let t = self.tr("ตอนมีคนเข้ามา"); let l = Look { size: 13.0, ..Look::default() }; let t = self.fit(pen, t, l, (x + w - at - side).max(0.0)); pen.text(at + 6.0, y + 16.5, &t, None, l, c.soft, 1.0); } }
        let (y, h) = (y + 44.0, h - 44.0);
        let all = warren_page::stickers(); let mut v: Vec<usize> = (0..all.len()).filter(|k| !rains || all[*k].falls()).collect(); v.sort_by_key(|k| (rains && all[*k].id != self.web.dress.fell, !all[*k].of.contains(&year.as_str()))); let z = (h - 24.0) / 2.0; let stamps = if rains { vec![] } else { self.stamps() }; let has = stamps.len(); let cols = (has + v.len()).div_ceil(2); let from = self.kit_row(pen, on, 0, [x, y, w, h], cols as f32 * z + 24.0) + 12.0;
        for (n, t) in stamps.iter().enumerate() {
            let r = [from + (n / 2) as f32 * z, y + 12.0 + (n % 2) as f32 * z, z, z]; let Some(s) = warren_page::sticker(&t.of) else { continue }; if r[0] > x + w || r[0] + z < x { continue; } if on { self.glow(pen, r, 14.0); self.hot(pen, r, Act::Dressing(Do::Stamp(n))); }
            let f = ((z - 16.0) / s.w).min((z - 16.0) / s.h); let (tw, th) = (s.w * f, s.h * f); let at = [r[0] + (z - tw) / 2.0, r[1] + (z - th) / 2.0, tw, th]; let p = self.pic(s.art); let (many, _) = stuck::strip(s.art); pen.art(at, p, Some([0.0, 0.0, 1.0, 1.0 / many as f32]), 0.0, Fix::default(), None, None); if let Some(m) = t.stamped() { self.slip(pen, at, m); }
        }
        for (n, k) in v.into_iter().enumerate().map(|(n, k)| (n + has, k)) { let s = &all[k]; let r = [from + (n / 2) as f32 * z, y + 12.0 + (n % 2) as f32 * z, z, z]; if r[0] > x + w || r[0] + z < x { continue; } if rains && s.id == e.fall { pen.flat([r[0] + 2.0, r[1] + 2.0, z - 4.0, z - 4.0], solid(c.ink), 14.0, 0, 2.5, None); } if on { self.glow(pen, r, 14.0); self.hot(pen, r, Act::Dressing(if rains { Do::Fall(k) } else { Do::Sticker(k) })); } /* (a picture of few pixels is shown as small as it is; black lace has something light under it, or a dark tray has a hole there) */ let f = ((z - 20.0) / s.w).min((z - 20.0) / s.h).min(1.0); let (tw, th) = (s.w * f, s.h * f); if s.id == "black-lace" { pen.flat([r[0] + 8.0, r[1] + (z - th) / 2.0 - 8.0, z - 16.0, th + 16.0], [0.93, 0.93, 0.94, 1.0], 8.0, 0, 0.0, None); } let p = self.pic(s.art); let (n, _) = stuck::strip(s.art); pen.art([r[0] + (z - tw) / 2.0, r[1] + (z - th) / 2.0, tw, th], p, Some([0.0, 0.0, 1.0, 1.0 / n as f32]), 0.0, Fix::default(), None, None); }
    }
    /// The song of the page: a file of one's own, or where it is on the web.
    fn song_tray(&mut self, pen: &mut Pen, on: bool, [x, y, w, h]: [f32; 4]) {
        let side = if self.wide() { 0.0 } else { 12.0 }; let has = self.my_page().song.is_some_and(|s| !s.url.is_empty()); let t = self.tr("เลือกไฟล์เพลงในเครื่อง"); let off = self.tr("เอาเพลงออก"); let ow = if has { self.long(pen, off, 14.5, true) + 30.0 } else { 0.0 }; let gap = if has { 8.0 } else { 0.0 };
        // (somebody new begins with a link: that finds every song there is, a name only those on UG COLDTER, and few have a file)
        let quick = self.quick(); let top = if quick { y + 112.0 + if self.web.dress.miss.is_some() { 22.0 } else { 0.0 } } else { y + 12.0 };
        self.button(pen, [x + side, top, w - side * 2.0 - ow - gap, 42.0], t, false, on, Act::Dressing(Do::File)); if has { self.button(pen, [x + w - side - ow, top, ow, 42.0], off, false, on, Act::Dressing(Do::Silent)); }
        let found = self.tunes_tall(); let looks = self.net.on() && self.text("tune").trim().is_empty() && self.text("tunename").trim().chars().count() > 1 && !self.my_page().song.is_some_and(|s| own_file(&s) || s.title == self.text("tunename").trim());
        let (down, two) = if quick { (0.0, [("tune", "วางลิงก์จาก YouTube หรือ Spotify"), ("tunename", "หรือชื่อเพลง")]) } else { (52.0, [("tunename", "ชื่อเพลง"), ("tune", "หรือวางลิงก์จาก YouTube หรือ Spotify")]) };
        self.two_fields(pen, on, [x, y + down, w, h - down], two, if looks { "หาเพลง" } else { "ใส่เพลง" }, Do::Play);
        let c = self.tone(); let mut at = y + h - found; let Some((_, Some(v))) = self.web.dress.songs.clone() else { return }; for (k, s) in v.iter().enumerate() { let r = [x + side, at, w - side * 2.0, 44.0]; pen.flat([r[0], at, r[2], 1.0], c.line, 0.0, 0, 0.0, None); self.glow(pen, r, 10.0); pen.icon([r[0] + 18.0, at + 22.0], icons::MUSIC, 17.0, c.soft, 1.0); let t = self.tr("ใส่"); let bw = self.long(pen, t, 13.5, true) + 28.0; let half = if s.by.is_empty() { r[2] - 60.0 - bw } else { ((r[2] - 60.0 - bw) * 0.58).min(self.long(pen, &s.title, 14.5, true) + 10.0) }; self.label(pen, [r[0] + 38.0, at + 12.0, half], &s.title, 14.5, true, c.ink); self.label(pen, [r[0] + 38.0 + half, at + 13.0, r[2] - 52.0 - bw - half], &s.by, 13.5, false, c.soft); if on { self.button(pen, [r[0] + r[2] - bw, at + 7.0, bw, 30.0], t, false, true, Act::Dressing(Do::Found(k))); self.hot(pen, r, Act::Dressing(Do::Found(k))); } at += 44.0; }
    }
    fn two_fields(&mut self, pen: &mut Pen, on: bool, [x, y, w, _]: [f32; 4], f: [(&'static str, &'static str); 2], ok: &'static str, d: Do) {
        let c = self.tone(); let bw = 92.0; let miss = self.web.dress.miss; let mut at = y + 12.0; let side = if self.wide() { 0.0 } else { 12.0 }; let mut last = at;
        for (n, (id, hint)) in f.into_iter().enumerate() {
            let r = [x + side, at, w - side * 2.0 - if n == 1 { bw + 8.0 } else { 0.0 }, 42.0]; pen.flat(r, c.lift, 13.0, 0, 0.0, None); let hint = self.tr(hint); if on { self.slot(pen, Slot { id, at: [r[0] + 14.0, r[1] + 9.0, r[2] - 28.0, 24.0], hit: r, hint, size: 15.0, lines: false, secret: false }); } last = at; at += 48.0;
            if let Some((_, why)) = miss.filter(|m| m.0 == id) { let red = era::hex(bar::RED); pen.flat(r, red, 13.0, 0, 1.5, None); let look = Look { size: 13.0, ..Look::default() }; let t = self.tr(why); let t = self.fit(pen, t, look, w - side * 2.0 - 14.0); pen.text(r[0] + 14.0, r[1] + 45.0, &t, None, look, [red[0], red[1], red[2]], 1.0); at += 22.0; }
        }
        let t = self.tr(ok); self.button(pen, [x + w - bw - side, last, bw, 42.0], t, true, on, Act::Dressing(d));
    }
    /// The words themselves in every kind of letters, and what those can be made of.
    fn lettering_of(&mut self, pen: &mut Pen, on: bool, [x, y, w, _]: [f32; 4], t: &warren_page::Thing) {
        let c = self.tone(); let year = self.my_page().id; let all = warren_page::faces(); let mut v: Vec<usize> = (0..all.len()).collect(); v.sort_by_key(|k| if all[*k].year == year { 0 } else { 1 }); let now = if t.face.is_empty() { stuck::first_face(&year).0 } else { &t.face }; let text = sample(t.text.lines().next().unwrap_or("")); let text = if text.trim().is_empty() || self.web.dress.blank { "Aa กข".to_string() } else { text };
        let l = Look { size: 21.0, ..Look::default() }; let tiles: Vec<(usize, f32)> = v.into_iter().map(|k| (k, pen.kit.ty.measure(&text, Some(all[k].id), l).0.max(26.0) + 24.0)).collect(); let mut at = self.kit_row(pen, on, 0, [x, y + 2.0, w, 60.0], tiles.iter().map(|t| t.1 + 6.0).sum::<f32>() + 18.0) + 12.0;
        for (k, tw) in tiles { let r = [at, y + 11.0, tw, 42.0]; let here = all[k].id == now; if r[0] < x + w && r[0] + tw > x { pen.flat(r, if here { solid(c.ink) } else { c.lift }, 12.0, 0, 0.0, None); let ink = if here { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }; pen.line(at + 12.0, y + 39.0, &text, all[k].id, l, solid(ink), [0.0; 2], None, None); if on { self.hot(pen, r, Act::Dressing(Do::Face(k))); } } at += tw + 6.0; }
        self.inks_of(pen, on, 1, [x, y + 60.0, w, 44.0], t, true);
    }
    fn inks_of(&mut self, pen: &mut Pen, on: bool, n: u8, at: [f32; 4], t: &warren_page::Thing, cuts: bool) {
        let c = self.tone(); let inks = self.inks(); let cloths = if cuts { warren_page::cloths() } else { &[] }; let s = 42.0; let mut x = self.kit_row(pen, on, n, at, (inks.len() + cloths.len()) as f32 * s + 24.0) + 12.0; let y = at[1] + at[3] / 2.0; let z = 14.0;
        let mut dot = |a: &mut App, pen: &mut Pen, p: Option<Pic>, col: [f32; 4], here: bool, ringed: bool, d: Do| { let m = [x + s / 2.0, y]; if here { pen.flat([m[0] - z - 4.0, m[1] - z - 4.0, z * 2.0 + 8.0, z * 2.0 + 8.0], solid(c.ink), z + 4.0, 0, 2.0, None); } let r = [m[0] - z, m[1] - z, z * 2.0, z * 2.0]; match p { Some(p) => pen.art(r, p, None, z, Fix::default(), None, None), None => { pen.flat(r, col, z, 0, 0.0, None); if ringed { pen.flat([r[0] + 5.0, r[1] + 5.0, r[2] - 10.0, r[3] - 10.0], [1.0; 4], z, 0, 0.0, None); } } } pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.2], z, 0, 1.0, None); if on { a.hot(pen, [x, y - 21.0, s, 42.0], Act::Dressing(d)); } x += s; };
        for (k, o) in cloths.iter().enumerate() { let p = if o.art.is_empty() { None } else { Some(self.pic(&format!("era/{}", o.art))) }; dot(self, pen, p, HOT, t.of == o.id, true, Do::Cut(k)); } for (k, i) in inks.iter().enumerate() { dot(self, pen, None, stuck::colour(i).unwrap_or([0.0, 0.0, 0.0, 1.0]), t.ink == *i, false, Do::Ink(k)); }
    }
    /// The photo in every frame it can have.
    fn frames_of(&mut self, pen: &mut Pen, on: bool, [x, y, w, h]: [f32; 4], t: &warren_page::Thing) {
        if t.kind == Kind::Song { return; } let c = self.tone(); let z = h; let all = warren_page::frames(); let from = self.kit_row(pen, on, 0, [x, y, w, h], all.len() as f32 * z); let e = self.my_page();
        for (k, (id, _)) in all.iter().enumerate() { let r = [from + k as f32 * z, y, z, z]; let t2 = warren_page::Thing { of: (*id).into(), ..t.clone() }; if t.of == *id { pen.flat([r[0] + 5.0, r[1] + 5.0, z - 10.0, z - 10.0], c.lift, 14.0, 0, 0.0, None); pen.flat([r[0] + 5.0, r[1] + 5.0, z - 10.0, z - 10.0], solid(c.ink), 14.0, 0, 2.0, None); } self.show_thing(pen, &e, &t2, [r[0] + z / 2.0, r[1] + z / 2.0], z - 30.0); if on { self.hot(pen, r, Act::Dressing(Do::Frame(k))); } }
    }
}
/// What somebody pastes as an address, with what they left out.
/// The same words, longer by `k`, wherever they were put: in letters as large as before, and what grows over the edge comes in.
fn longer(year: &str, t: &warren_page::Thing, k: f32) -> warren_page::Thing {
    let grow = |x: f32, w: f32, r: f32, part: Option<board::Rect>, page: f32| { let w = (w * k).clamp(24.0, page * 0.9).round(); let Some(p) = part.filter(|_| k > 1.0) else { return (x, w) }; let (m, half) = (p[0] + p[2] / 2.0, w / 2.0 * r.cos().abs() + 5.0); let c = (m + x).clamp(half.min(page / 2.0), (page - half).max(page / 2.0)); (if (c - m - x).abs() < 0.1 { x } else { ((c - m) * 10.0).round() / 10.0 }, w) };
    let (x, w) = grow(t.x, t.w, t.r, warren_page::year(year).and_then(|y| y.part(&t.on)).map(|p| p.at), 1440.0);
    let at = t.at.iter().map(|(y, p)| { let (part, page) = y.strip_suffix(".phone").map_or((None, 1440.0), |y| (settle::small(y, &p.on), 390.0)); let (x, w) = grow(p.x, p.w, p.r, part, page); (y.clone(), warren_page::Put { x, w, ..p.clone() }) }).collect(); warren_page::Thing { x, w, at, ..t.clone() }
}
fn web_address(t: &str) -> String { let t = t.trim(); if t.is_empty() || t.contains("://") { t.into() } else { format!("https://{t}") } }
/// A frame that can be seen on anything: white, with something dark round it.
fn ring(pen: &mut Pen, s: &Stood, out: f32, thick: f32) { let turn = Some([s.c[0], s.c[1], s.r]); let r = |o: f32| [s.c[0] - s.half[0] - o, s.c[1] - s.half[1] - o, (s.half[0] + o) * 2.0, (s.half[1] + o) * 2.0]; pen.flat(r(out + 1.0), DARK_LINE, 5.0, 0, thick + 2.0, turn); pen.flat(r(out), [1.0; 4], 4.0, 0, thick, turn); }
