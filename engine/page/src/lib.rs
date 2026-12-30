//! Somebody's page is one document. Hands in the app, an AI over MCP and the web all change it with the same operations
//! (ops.rs), and this crate is the only place that says what is allowed. The app has it as Rust, the Worker as wasm
//! (`build.sh`). It knows nothing of pixels: what a year has comes from `years.json`, which is made from the boards.
//!
//! # Where things are
//!
//! A year is laid out twice: wide (1440 points across) and for a phone. The parts have the same names in both, so a place is
//! kept as a distance from a part, in points of the **wide** page:
//!
//! - `moved["photo"] = { x: 12, y: -40 }` puts the photo 12 right of and 40 above where the year has it. `s` and `r` make it
//!   larger and turn it (radians, clockwise), about its own middle.
//! - a thing with `on: "photo"` stands `x`, `y` from the **middle** of the photo. It goes where the photo goes, grows and turns
//!   with it, and goes along to another year, which has a photo too.
//! - a thing without `on` is measured from the top left corner of the wide page.
//!
//! On a phone a part has another size. Whatever is measured from it is measured in that size: with `kx` = its width there
//! divided by its width on the wide page and `ky` the same for heights, `x` becomes `x * kx`, `y` becomes `y * ky`, and a
//! thing is `w * kx` wide (never under 0.45 or over 1.3 times what it was, never wider than the page). So a sticker on the
//! corner of a photo is on the corner of the photo everywhere. A thing without `on` goes with the part nearest to it on the
//! wide page. The other way round, for a hand on a phone, it is the same divided. `spot.rs` has the sums.
//!
//! # Older and newer apps
//!
//! An old iPhone and a new Mac share a page, so a page keeps what this version cannot show; it only does not show it. Fields
//! that are not known here stay where they are, on every level. A kind of thing, a sticker, a typeface or a year that is not
//! known stays too, and `check` says so (`Unknown`). An operation that is not known is refused. What is drawn is `shown()`:
//! the same page with only what this version has. `v` never goes down, and in a page whose `v` is higher than `V` nothing is
//! cut or put within the limits of today. One thing is never kept: an address that is not allowed. For whoever writes the
//! next version: raise `V` when a limit goes up, and never give a field that exists another type; a new meaning gets a new name.
//!
//! # Put away
//!
//! `off` stands with a part of one year, and what its owner means by it are the words and photos in it: nobody is to see them. The same
//! words stand in a part of another year too, so `wear` puts away there whatever was away until now, and says so. What they did last with
//! the words counts, in whichever year that was; and going to another year and back, with nothing put away or brought back in between, gives
//! the same page. For that a part can say `too` (it is away only because of another year), and the page `back`: words they brought back that
//! lie in a part of another year which is still away.
//!
//! # Two sizes
//!
//! A page is seen 1440 wide and on a phone, and one place cannot be right for both. A thing's own `on`, `x`, `y`, `w`, `r` are its place on the wide
//! page of the year that is worn; `at` has where it was put elsewhere, `{ "2007": …, "2007.phone": … }`, measured from the middle of the part in THAT
//! layout. `phone` beside `moved` is the same for the year's parts, and `before["2007.phone"]` keeps it for years worn before. Whatever is not said was
//! not put there by anybody, and goes by the rule; on the wide page such a thing is `loose`. What is put away, and what lies over what, is one thing for
//! both sizes. (`put.rs`)
//!
//! # Names
//!
//! A thing is called t1, t2, …, and a name never comes back, so that "remove t1" from a machine that was away cannot take
//! something newer. `named` is the last number given; where it is missing it is the highest one there is.
#![forbid(unsafe_code)]
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
mod away;
mod first;
mod halves;
mod ops;
mod put;
pub mod settle;
mod spot;
mod years;
/// Years that nobody ships in place of those in `years.json` and `sizes.json`, on this thread, until it is given None.
#[cfg(feature = "trial")] pub fn trial(v: Option<(&'static serde_json::Value, &serde_json::Value)>) { years::trial(v.map(|v| v.0)); settle::trial(v.map(|v| v.1)); }
#[cfg(test)] mod tests;
pub use halves::parse;
pub use put::Put;
pub use ops::{Did, Edited, Op, Refused, Which, edit, edit_at_home, edit_json, edit_text};
pub use spot::{Box4, Way, home, nearest, place, ratio, unplace};
pub use years::{Ground, ground, grounds, Face, Letters, Part, Photo, Slot, Sticker, Year, cloths, face, faces, frames, letters, sticker, stamp, stickers, tell, tell_text, year, years, years_json};

/// What the document is now. See "Older and newer apps".
pub const V: u32 = 2;

pub const THINGS: usize = 60;
pub const LINKS: usize = 20;
pub const FRIENDS: usize = 8;
/// how much larger than its place a photo may lie in it
pub const CLOSER: f32 = 4.0;
/// letters in one slot, or on one thing
pub const LETTERS: usize = 600;
/// letters in what a link is called
const TITLE: usize = 80;
pub const BYTES: usize = 64 * 1024;
/// slots with words in them, counting those of years that are not worn now
const SLOTS: usize = 200;
const ADDRESS: usize = 2000;

pub(crate) fn nil<T: Default + PartialEq>(v: &T) -> bool { *v == T::default() }
fn one(v: &f32) -> bool { *v == 1.0 }
fn full() -> f32 { 1.0 }

/// The page. Every field but `id` may be missing. What is not known here is kept in `rest` and given back.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Page {
    #[serde(skip_serializing_if = "nil")] pub v: u32, /// the year: "1998", "2001", "2007", "2009", "2014"
    pub id: String, /// what its owner wrote, by the name of the place it stands in
    pub words: BTreeMap<String, String>, pub photos: BTreeMap<String, String>, /// how far every colour is turned round the colour wheel, in radians
    pub hue: f32, /// whose page it was taken from: their address
    #[serde(skip_serializing_if = "nil")] pub from: String, /// the page everybody starts with, before its owner has done anything to it
    #[serde(skip_serializing_if = "nil")] pub starter: bool, /// the year's own parts, where their owner put them
    #[serde(skip_serializing_if = "nil")] pub moved: BTreeMap<String, Moved>, /// where their owner put them on the phone; see "Two sizes"
    #[serde(skip_serializing_if = "nil")] pub phone: BTreeMap<String, Moved>, /// how the parts of years worn before were moved, for when they are worn again
    #[serde(skip_serializing_if = "nil")] pub before: BTreeMap<String, BTreeMap<String, Moved>>, /// what their owner added
    #[serde(skip_serializing_if = "nil")] pub things: Vec<Thing>, #[serde(skip_serializing_if = "nil")] pub links: Vec<Link>, #[serde(skip_serializing_if = "Option::is_none")] pub song: Option<Song>, /// the last number given as a name to a thing
    #[serde(skip_serializing_if = "nil")] pub named: u32, /// see "Put away": "words.about", "photos.me"
    #[serde(skip_serializing_if = "nil")] pub back: Vec<String>, /// what lies behind all of it in place of what the year has there: a photo of theirs, or one of `grounds()`
    #[serde(skip_serializing_if = "nil")] pub ground: String, /// which sticker falls over the page when somebody comes by
    #[serde(skip_serializing_if = "nil")] pub fall: String, /// how a photo lies in its place, by the name of the place
    #[serde(skip_serializing_if = "nil")] pub fit: BTreeMap<String, Fit>, /// which letters words are set in, by the name of the place, where it is not those of the year
    #[serde(skip_serializing_if = "nil")] pub letters: BTreeMap<String, String>, /// whom they show as their friends, in that order. None: they chose nobody, and whoever draws the page knows whom they have
    #[serde(skip_serializing_if = "Option::is_none")] pub friends: Option<Vec<String>>,
    #[serde(flatten)] pub rest: Map<String, Value> }
/// How a part of the year was moved: away from its place, larger, turned, before or behind the others, put away.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Moved { #[serde(skip_serializing_if = "nil")] pub x: f32, #[serde(skip_serializing_if = "nil")] pub y: f32, #[serde(skip_serializing_if = "one")] pub s: f32, #[serde(skip_serializing_if = "nil")] pub r: f32, #[serde(skip_serializing_if = "nil")] pub z: i32, #[serde(skip_serializing_if = "nil")] pub off: bool, /// see "Put away"
    #[serde(skip_serializing_if = "nil")] pub too: bool, #[serde(flatten)] pub rest: Map<String, Value> }
impl Default for Moved { fn default() -> Moved { Moved { x: 0.0, y: 0.0, s: full(), r: 0.0, z: 0, off: false, too: false, rest: Map::new() } } }
impl Thing {
    /// The year and month (1 to 12) of a stamp of the card: the sticker of that month with the month written on it, `text`: "2026-12". An app from before stamps shows the sticker.
    pub fn stamped(&self) -> Option<(i64, usize)> { if self.kind != Kind::Sticker || !self.photo.is_empty() || self.text.len() != 7 { return None; } let (y, m) = self.text.split_once('-')?; let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit()); if y.len() != 4 || !digits(y) || !digits(m) { return None; } let (y, m) = (y.parse().ok()?, m.parse::<usize>().ok()?); stamp(m).is_some_and(|s| s.id == self.of).then_some((y, m)) }
}
/// Which piece of a photo is seen where the place for it has another shape: `s` times as large as it takes to fill it, and of what is left over so far
/// to the right (`x`) and down (`y`), 0 to 1. Nothing said: its middle, and what is up in it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Fit { pub x: f32, pub y: f32, #[serde(skip_serializing_if = "one")] pub s: f32, #[serde(flatten)] pub rest: Map<String, Value> }
impl Default for Fit { fn default() -> Fit { Fit { x: 0.5, y: 0.0, s: full(), rest: Map::new() } } }
impl Fit {
    /// The piece of a photo (x, y, w, h, each 0 to 1), `have` times as wide as high, in a place `want` times as wide as high.
    pub fn piece(&self, have: f32, want: f32) -> [f32; 4] { let (w, h) = if have > want { (want / have.max(0.001), 1.0) } else { (1.0, have / want.max(0.001)) }; let s = self.s.max(1.0); let (w, h) = (w / s, h / s); [(1.0 - w) * self.x.clamp(0.0, 1.0), (1.0 - h) * self.y.clamp(0.0, 1.0), w, h] }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)] #[serde(rename_all = "lowercase")]
pub enum Kind { Photo, #[default] Sticker, Words, Link, Song, Gif, /// one from a newer app: what it calls it is in `rest`
    Newer }
impl Kind {
    pub const ALL: [(&'static str, Kind); 6] = [("photo", Kind::Photo), ("sticker", Kind::Sticker), ("words", Kind::Words), ("link", Kind::Link), ("song", Kind::Song), ("gif", Kind::Gif)];
    pub fn of(t: &str) -> Option<Kind> { Kind::ALL.iter().find(|k| k.0 == t).map(|k| k.1) }
    pub fn name(self) -> &'static str { Kind::ALL.iter().find(|k| k.1 == self).map_or("", |k| k.0) }
    fn newer(&self) -> bool { *self == Kind::Newer }
}
/// Something its owner added. `x`, `y`: where its middle is (see the top of this file); how high it is follows from what it is.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Thing { pub id: String, #[serde(skip_serializing_if = "Kind::newer")] pub kind: Kind, /// the part it stands on
    #[serde(skip_serializing_if = "nil")] pub on: String, pub x: f32, pub y: f32, pub w: f32, #[serde(skip_serializing_if = "nil")] pub r: f32, #[serde(skip_serializing_if = "nil")] pub z: i32,
    #[serde(skip_serializing_if = "nil")] pub text: String, #[serde(skip_serializing_if = "nil")] pub url: String, #[serde(skip_serializing_if = "nil")] pub photo: String, /// for words: which letters
    #[serde(skip_serializing_if = "nil")] pub face: String, #[serde(skip_serializing_if = "nil")] pub ink: String, /// which sticker; what letters are cut from; how a photo is framed
    #[serde(skip_serializing_if = "nil")] pub of: String, /// where it was put in other years and on the phone; see "Two sizes"
    #[serde(skip_serializing_if = "nil")] pub at: BTreeMap<String, Put>, /// nobody put it where it is on this page
    #[serde(skip_serializing_if = "nil")] pub loose: bool, #[serde(flatten)] pub rest: Map<String, Value> }
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Link { pub title: String, pub url: String, #[serde(flatten)] pub rest: Map<String, Value> }
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Song { pub title: String, #[serde(skip_serializing_if = "nil")] pub by: String, #[serde(skip_serializing_if = "nil")] pub url: String, #[serde(skip_serializing_if = "nil")] pub cover: String, #[serde(flatten)] pub rest: Map<String, Value> }

/// What became of something that was not right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)] #[serde(rename_all = "lowercase")]
pub enum How { /// it is there as it was sent, but this version does not know it and shows nothing of it
    Unknown, /// it is there, put right
    Mended, /// this one thing was left out
    Dropped, /// too much: the end of a text, the last of a list, whatever did not fit. What is left is not the page that was sent, so a server should refuse it whole
    Cut, /// an operation that was not done
    Refused }
/// Something that was not right, and what became of it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Wrong { /// where: "things.3.url", or for an operation its number
    pub at: String, pub how: How, pub why: String }

impl<'a> Deserialize<'a> for Page { fn deserialize<D: Deserializer<'a>>(d: D) -> Result<Page, D::Error> { Ok(Page::read(&Value::deserialize(d)?, true).0) } }
impl Page {
    /// Whatever it is given, a page comes out; what could not be used is in the list. `home`: photos that are still only on this machine ("my-…") may be in it.
    pub fn read(v: &Value, home: bool) -> (Page, Vec<Wrong>) { let mut r = Reader { home, ..Reader::default() }; let mut p = r.page(v); p.without_first_words(); (p, r.wrong) }
    pub fn json(&self) -> String { serde_json::to_string(self).unwrap_or_default() }
    pub fn thing(&self, id: &str) -> Option<&Thing> { self.things.iter().find(|t| t.id == id) }
    /// The highest number that was ever a name here.
    pub fn count(&self) -> u32 { self.things.iter().filter_map(|t| number_of(&t.id)).fold(self.named, u32::max) }
    /// A page that takes the place of `was`: names that were given there do not come back.
    pub fn after(&mut self, was: &Page) { let n = was.count(); if n > self.count() { self.named = n; } }
    /// A name no thing here ever had.
    pub(crate) fn name_it(&mut self) -> String { let mut n = self.count(); loop { n = n.saturating_add(1); let id = format!("t{n}"); if self.thing(&id).is_none() { self.named = n; return id; } } }
    /// What of it this version can show, within its limits. Only for drawing: saving this would lose the rest.
    pub fn shown(&self) -> std::borrow::Cow<'_, Page> {
        let known = |t: &Thing| match t.kind { Kind::Newer => false, Kind::Sticker => !t.photo.is_empty() || sticker(&t.of).is_some(), Kind::Words => t.of.is_empty() || letters(&t.of).is_some(), Kind::Photo | Kind::Gif => t.of.is_empty() || frames().iter().any(|f| f.0 == t.of), _ => true } && (t.face.is_empty() || face(&t.face).is_some());
        if self.v <= V && (self.id.is_empty() || year(&self.id).is_some()) && self.things.iter().all(known) && self.letters.values().all(|f| face(f).is_some()) { return std::borrow::Cow::Borrowed(self); }
        let Ok(mut v) = serde_json::to_value(self) else { return std::borrow::Cow::Borrowed(self) }; v["v"] = json!(V); let mut r = Reader { home: true, strict: true, ..Reader::default() }; std::borrow::Cow::Owned(r.page(&v))
    }
    /// The highest and the lowest anything lies.
    pub(crate) fn layers(&self) -> (i32, i32) { self.moved.values().map(|m| m.z).chain(self.things.iter().map(|t| t.z)).fold((0, 0), |a, z| (a.0.min(z), a.1.max(z))) }
}

/// The number in a name like t12. The highest there can be leaves room for all that follow.
pub(crate) fn number_of(id: &str) -> Option<u32> { let n = id.strip_prefix('t')?; if n.starts_with('0') || !n.bytes().all(|b| b.is_ascii_digit()) { return None; } n.parse().ok().filter(|n| *n <= NUMBER) }
const NUMBER: u32 = 1_000_000_000;
/// The year that is shown for this one: itself, or the nearest one when it is not known here.
pub fn like(id: &str) -> &'static str { if let Some(y) = year(id) { return y.id; } let was: i32 = id.parse().unwrap_or(2007); years().iter().min_by_key(|y| (y.id.parse::<i32>().unwrap_or(0) - was).abs()).map_or("2007", |y| y.id) }

/// Is a page as it should be? What is right comes back letter for letter as it was sent; anything else mended, with a line for
/// each. A line whose `at` is empty means that there was no page to read, and what comes back has nothing in it: do not keep it.
/// `was` is the page it takes the place of, or nothing: names that were given there do not come back.
pub fn check(text: &str, was: &str) -> (String, Vec<Wrong>) {
    let Ok((v, halves)) = parse(text) else { return (Page::default().json(), vec![Wrong { at: String::new(), how: How::Cut, why: "this is not JSON".into() }]) };
    let (mut page, mut wrong) = Page::read(&v, false); let n = page.named; if let Ok((was, _)) = parse(was) { page.after(&Page::read(&was, true).0); } let same = halves.is_empty() && page.named == n;
    wrong.splice(0..0, halves.into_iter().map(|at| Wrong { at, how: How::Mended, why: HALF.into() }));
    if same && wrong.iter().all(|w| w.how == How::Unknown) && text.len() <= BYTES && v["words"].as_object().is_none_or(|w| w.len() == page.words.len()) { return (text.into(), told(wrong)); }
    fit(&mut page, &mut wrong); (page.json(), told(wrong))
}
/// What is lost comes first, and all of it: a list has an end, and nobody may lose something because the line about it came after that.
/// Of what is still there, put right or not known, the first `SAID` are told, and then how many more there are.
fn told(mut wrong: Vec<Wrong>) -> Vec<Wrong> {
    wrong.sort_by_key(|w| match w.how { How::Cut => 0, How::Dropped | How::Refused => 1, How::Mended | How::Unknown => 2 }); let lost = wrong.iter().take_while(|w| matches!(w.how, How::Cut | How::Dropped | How::Refused)).count();
    let more = wrong.len().saturating_sub(lost + SAID); if more > 0 { wrong.truncate(lost + SAID); wrong.push(Wrong { at: "wrong".into(), how: How::Mended, why: format!("and {more} more, of which nothing is lost") }); } wrong
}
const SAID: usize = 100;
/// Takes away from the end until it is small enough.
fn fit(p: &mut Page, wrong: &mut Vec<Wrong>) {
    if p.json().len() <= BYTES { return; }
    let why = format!("the page was over {} KB, so this was left out", BYTES / 1024);
    let cut = |at: String| Wrong { at, how: How::Cut, why: why.clone() }; for k in p.rest.keys() { wrong.push(cut(k.clone())); } p.rest.clear();
    if p.json().len() > BYTES && !p.before.is_empty() { p.before.clear(); wrong.push(cut("before".into())); }
    // first what nobody sees in the year that is worn, the longest before the others; then what was added last; then the longest words that are left
    let here = |p: &Page, k: &str| year(&p.id).is_some_and(|y| y.slot(k).is_some()); let mut size = p.json().len();
    let mut slots: Vec<(bool, usize, String)> = p.words.iter().map(|(k, t)| (here(p, k), t.len(), k.clone())).collect(); slots.sort_by_key(|s| (s.0, usize::MAX - s.1)); let away = slots.iter().filter(|s| !s.0).count();
    for (n, (_, _, k)) in slots.iter().enumerate() {
        if n == away { while size > BYTES && p.things.pop().is_some() { size = p.json().len(); wrong.push(cut(format!("things.{}", p.things.len()))); } }
        if size <= BYTES { break; } p.words.remove(k); size = p.json().len(); wrong.push(cut(format!("words.{k}")));
    }
    while p.json().len() > BYTES { let at = if p.things.pop().is_some() { format!("things.{}", p.things.len()) } else if let Some((k, _)) = p.photos.pop_last() { format!("photos.{k}") } else { break }; wrong.push(cut(at)); }
}

/// What may stand in words: no letters that cannot be seen and turn the ones after them round. Whoever sent them is told (`UNSEEN`).
pub(crate) fn clean(t: &str) -> String { t.replace("\r\n", "\n").replace('\r', "\n").replace('\t', " ").chars().filter(|c| !matches!(*c, '\u{0}'..='\u{9}' | '\u{b}'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')).collect() }
pub(crate) const UNSEEN: &str = "letters that cannot be seen were taken out; a tab is a space now";
pub(crate) fn cut(t: &str, n: usize) -> String { t.chars().take(n).collect() }
/// An address on the web, and nothing else.
pub fn web(u: &str) -> bool {
    let Some(rest) = ["https://", "http://"].iter().find_map(|p| u.get(..p.len()).filter(|h| h.eq_ignore_ascii_case(p)).map(|_| &u[p.len()..])) else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or(""); let name = host.split(':').next().unwrap_or("");
    u.len() <= ADDRESS && !u.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '"' | '\\')) && !host.contains('@') && !name.is_empty() && !name.starts_with('.') && (name.contains('.') || name == "localhost")
}
/// Something that was uploaded to Warren, by its plain path: nothing a browser would read as another one. Whether it is theirs
/// is the Worker's to know.
pub fn media(u: &str) -> bool { u.len() <= 300 && plain(u).strip_prefix("/media/").is_some_and(|k| k.split('/').all(|p| p.chars().any(|c| c != '.') && p.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c)))) }
/// The app writes behind a picture how wide it wants it and how it is shaped ("?w=960&still=1#1.3333"); nothing else may stand there.
fn plain(u: &str) -> &str {
    let number = |t: &str| !t.is_empty() && t.len() <= 9 && t.chars().all(|c| c.is_ascii_digit() || c == '.') && t.parse::<f32>().is_ok(); let u = u.rsplit_once('#').filter(|p| number(p.1)).map_or(u, |p| p.0);
    u.split_once('?').filter(|p| p.1.strip_prefix("w=").is_some_and(|w| { let w = w.strip_suffix("&still=1").unwrap_or(w); number(w) && !w.contains('.') })).map_or(u, |p| p.0)
}
/// A picture: uploaded, or one that comes with the app ("era/bow.png", "scene/rain", "fringe").
pub fn picture(k: &str, home: bool) -> bool {
    if media(k) { return true; } let name = |n: &str| !n.is_empty() && n.len() <= 60 && !n.contains("..") && n.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    if k.starts_with("my-") { return home && k.len() < 400; }
    match k.split_once('/') { Some(("era" | "scene" | "sticker", n)) => name(n), Some(_) => false, None => name(k) }
}
pub fn ink(c: &str) -> bool { c.strip_prefix('#').is_some_and(|h| matches!(h.len(), 3 | 6) && h.chars().all(|c| c.is_ascii_hexdigit())) }
pub(crate) fn round(v: f32, n: f32) -> f32 { (v * n).round() / n }

/// How far a place may be from where it is measured, how large a part may get, how wide a thing.
const FAR: (f32, f32) = (-6000.0, 6000.0);
const SCALE: (f32, f32) = (0.3, 4.0);
const WIDTH: (f32, f32) = (12.0, 1400.0);
const TURN: (f32, f32) = (-std::f32::consts::TAU, std::f32::consts::TAU);
const LAYER: i32 = 999;

const HALF: &str = "half a letter (a broken emoji) was taken out";
/// Goes through a page somebody sent, and never minds what is in it. `strict`: only what this version knows comes out, for
/// something new and for drawing. `later`: the page is from a newer app, so its limits are not ours.
#[derive(Default)]
pub(crate) struct Reader { pub wrong: Vec<Wrong>, pub home: bool, pub strict: bool, pub later: bool }
impl Reader {
    fn say(&mut self, at: &str, how: How, why: impl Into<String>) { self.wrong.push(Wrong { at: at.into(), how, why: why.into() }); }
    /// Not known here: it stays as it is, unless only what is known may come out. True when it stays.
    fn newer(&mut self, at: &str, why: String) -> bool { let how = if self.strict { How::Dropped } else { How::Unknown }; self.say(at, how, why); !self.strict }
    /// Nothing can be seen of a thing without this, so all of it goes; in a page from a newer app it stays, because there it may be right. Never true.
    fn empty(&mut self, whole: &str, k: &str, why: &str) -> bool { let (how, more) = if self.later { (How::Unknown, "it is kept, and nothing of it can be seen here") } else { (How::Dropped, "without it there is nothing to see, so all of this was left out") }; self.say(whole, how, format!("{k}: {why}; {more}")); false }
    fn number(&mut self, m: &Map<String, Value>, k: &str, at: &str, or: f32, (lo, hi): (f32, f32)) -> f32 {
        let Some(v) = m.get(k) else { return or }; let Some(n) = v.as_f64().map(|n| n as f32).filter(|n| n.is_finite()) else { self.say(&format!("{at}{k}"), How::Dropped, "this has to be a number"); return or }; if self.later { return n; }
        if n < lo || n > hi { self.say(&format!("{at}{k}"), How::Mended, format!("{n} is too far: from {lo} to {hi}")); } n.clamp(lo, hi)
    }
    fn text(&mut self, m: &Map<String, Value>, k: &str, at: &str, most: usize) -> String {
        let Some(v) = m.get(k) else { return String::new() }; let Some(t) = v.as_str() else { if !v.is_null() { self.say(&format!("{at}{k}"), How::Dropped, "this has to be words"); } return String::new() }; self.tidy(t, &format!("{at}{k}"), most)
    }
    fn tidy(&mut self, t: &str, at: &str, most: usize) -> String {
        let mut o = clean(t); if o != t { self.say(at, How::Mended, UNSEEN); } let n = o.chars().count(); if n > most && !self.later { self.say(at, How::Cut, format!("{n} letters; the most is {most}")); o = cut(&o, most); } o
    }
    fn page(&mut self, v: &Value) -> Page {
        let Some(m) = v.as_object() else { self.say("", How::Cut, "a page is an object: { \"id\": \"2007\", … }"); return Page::default() };
        let v = m.get("v").and_then(Value::as_u64).map_or(0, |v| v.min(u32::MAX as u64) as u32); self.later = v > V;
        let mut p = Page { hue: self.number(m, "hue", "", 0.0, (-7.0, 7.0)), id: self.text(m, "id", "", 20), from: self.text(m, "from", "", 64), starter: m.get("starter").and_then(Value::as_bool).unwrap_or(false), v, named: m.get("named").and_then(Value::as_u64).map_or(0, |n| n.min(NUMBER as u64) as u32), ..Page::default() };
        if !p.id.is_empty() && year(&p.id).is_none() { let near = like(&p.id); if !self.newer("id", format!("there is no year \"{}\" here, so {near} is shown. There are {}", p.id, ids(years().iter().map(|y| y.id)))) { p.id = near.into(); } }
        for (k, v) in self.map(m, "words", SLOTS) { if let Some(t) = v.as_str() { let t = self.tidy(t, &format!("words.{k}"), LETTERS); p.words.insert(k, t); } else { self.say(&format!("words.{k}"), How::Dropped, "this has to be words"); } }
        for (k, v) in self.map(m, "photos", SLOTS) { if v.as_str().is_some_and(|u| picture(u, self.home)) { p.photos.insert(k, v.as_str().unwrap_or("").into()); } else { self.say(&format!("photos.{k}"), How::Dropped, NOT_A_PHOTO); } }
        p.moved = self.moves(m.get("moved"), "moved"); p.phone = self.moves(m.get("phone"), "phone"); self.small(&mut p.phone, "phone");
        for (n, v) in self.list(m, "back", 2 * SLOTS) { match v.as_str().filter(|t| t.len() <= 60 && (t.starts_with("words.") || t.starts_with("photos.")) && !t.chars().any(char::is_control)) { Some(t) => p.back.push(t.into()), None => self.say(&format!("back.{n}"), How::Dropped, "this is \"words.about\" or \"photos.me\"") } }
        for (y, v) in self.map(m, "before", 12) { let mut b = self.moves(Some(&v), &format!("before.{y}")); if y.ends_with(".phone") { self.small(&mut b, &format!("before.{y}")); } if !b.is_empty() { p.before.insert(y, b); } }
        for (n, v) in self.list(m, "things", THINGS) { let at = format!("things.{n}"); if let Some(mut t) = self.thing(&v, &at) { if t.id.is_empty() || p.thing(&t.id).is_some() { let id = p.name_it(); self.say(&format!("{at}.id"), How::Mended, format!("a thing needs a name of its own: this one is now \"{id}\"")); t.id = id; } if t.at.remove(&p.id).is_some() { self.say(&format!("{at}.at.{}", p.id), How::Dropped, "this is the year that is worn: its place on the wide page is what the thing itself says"); } p.things.push(t); } }
        for (n, v) in self.list(m, "links", LINKS) { let at = format!("links.{n}"); let Some(l) = v.as_object() else { self.say(&at, How::Dropped, "a link is { title, url }"); continue }; let url = l.get("url").and_then(Value::as_str).unwrap_or(""); if web(url) { let title = self.text(l, "title", &format!("{at}."), TITLE); p.links.push(Link { title, url: url.into(), rest: others(l, &["title", "url"]) }); } else { self.say(&at, How::Dropped, NOT_AN_ADDRESS); } }
        if let Some(v) = m.get("song").filter(|v| !v.is_null()) { p.song = self.song(v); }
        p.ground = self.text(m, "ground", "", ADDRESS); if !p.ground.is_empty() && !picture(&p.ground, self.home) { self.say("ground", How::Dropped, NOT_A_PHOTO); p.ground.clear(); }
        p.fall = self.text(m, "fall", "", 40); if !p.fall.is_empty() && sticker(&p.fall).is_none() && !self.newer("fall", no_sticker(&p.fall)) { p.fall.clear(); }
        for (k, v) in self.map(m, "fit", SLOTS) { let at = format!("fit.{k}"); let Some(f) = v.as_object() else { self.say(&at, How::Dropped, "this has to be { x, y, s }"); continue }; let at = format!("{at}."); let f = Fit { x: self.number(f, "x", &at, 0.5, (0.0, 1.0)), y: self.number(f, "y", &at, 0.0, (0.0, 1.0)), s: self.number(f, "s", &at, 1.0, (1.0, CLOSER)), rest: others(f, &["x", "y", "s"]) }; if f != Fit::default() { p.fit.insert(k, f); } }
        for (k, v) in self.map(m, "letters", SLOTS) { let at = format!("letters.{k}"); let Some(f) = v.as_str() else { self.say(&at, How::Dropped, "this has to be words"); continue }; if face(f).is_some() || self.newer(&at, no_letters(f)) { p.letters.insert(k, cut(f, 40)); } }
        if m.get("friends").is_some_and(|v| !v.is_null()) { let mut v: Vec<String> = vec![]; for (n, f) in self.list(m, "friends", FRIENDS) { match f.as_str().filter(|f| somebody(f)) { Some(f) if v.iter().any(|o| o == f) => self.say(&format!("friends.{n}"), How::Dropped, "they are there already"), Some(f) => v.push(f.into()), None => self.say(&format!("friends.{n}"), How::Dropped, NOBODY) } } p.friends = Some(v); }
        p.rest = others(m, &["ground", "fall", "fit", "letters", "friends", "v", "id", "words", "photos", "hue", "from", "starter", "moved", "phone", "before", "things", "links", "song", "named", "back"]); p
    }
    fn map(&mut self, m: &Map<String, Value>, k: &str, most: usize) -> Vec<(String, Value)> {
        let Some(v) = m.get(k).filter(|v| !v.is_null()) else { return vec![] }; let Some(o) = v.as_object() else { self.say(k, How::Dropped, "this has to be an object"); return vec![] }; let most = if self.later { usize::MAX } else { most };
        if o.len() > most { self.say(k, How::Cut, format!("{} of them; the most is {most}", o.len())); } let mut out = vec![];
        // when there are too many, those a year has a place for stay
        let mut all: Vec<_> = o.iter().collect(); if o.len() > most { all.sort_by_key(|(k, _)| !years().iter().any(|y| y.slot(k).is_some() || y.photo(k).is_some())); }
        for (n, v) in all.into_iter().take(most) { if n.is_empty() || (n.len() > 40 && !self.later) || n.chars().any(char::is_control) { self.say(&format!("{k}.{}", cut(&clean(n), 40)), How::Dropped, "no such place"); } else { out.push((n.clone(), v.clone())); } } out
    }
    fn list(&mut self, m: &Map<String, Value>, k: &str, most: usize) -> Vec<(usize, Value)> {
        let Some(v) = m.get(k).filter(|v| !v.is_null()) else { return vec![] }; let Some(l) = v.as_array() else { self.say(k, How::Dropped, "this has to be a list"); return vec![] }; let most = if self.later { usize::MAX } else { most }; if l.len() > most { self.say(k, How::Cut, format!("{} of them; the most is {most}, the rest were left out", l.len())); } l.iter().take(most).cloned().enumerate().collect()
    }
    fn moves(&mut self, v: Option<&Value>, at: &str) -> BTreeMap<String, Moved> {
        let mut o = BTreeMap::new(); let Some(v) = v.filter(|v| !v.is_null()) else { return o }; let Some(m) = v.as_object() else { self.say(at, How::Dropped, "this has to be an object"); return o }; let most = if self.later { usize::MAX } else { 80 };
        for (k, v) in m.iter().take(most) { let at = format!("{at}.{}", cut(&clean(k), 40)); let Some(m) = v.as_object().filter(|_| k.len() <= 40 || self.later) else { self.say(&at, How::Dropped, "this has to be { x, y, s, r, off }"); continue }; o.insert(k.clone(), self.one(m, &format!("{at}."))); }
        if m.len() > most { self.say(at, How::Cut, "more parts than any year has"); } o
    }
    fn one(&mut self, m: &Map<String, Value>, at: &str) -> Moved { if m.get("off").is_some_and(|v| !v.is_boolean() && !v.is_null()) { self.say(&format!("{at}off"), How::Dropped, "this has to be true or false"); } Moved { x: self.number(m, "x", at, 0.0, FAR), y: self.number(m, "y", at, 0.0, FAR), s: self.number(m, "s", at, 1.0, SCALE), r: self.number(m, "r", at, 0.0, TURN), z: self.number(m, "z", at, 0.0, (-LAYER as f32, LAYER as f32)) as i32, off: m.get("off").and_then(Value::as_bool).unwrap_or(false), too: m.get("too").and_then(Value::as_bool).unwrap_or(false), rest: others(m, &["x", "y", "s", "r", "z", "off", "too"]) } }
    /// On the phone a part is somewhere else, and no more: put away, and over or under the others, is said once for both.
    fn small(&mut self, m: &mut BTreeMap<String, Moved>, at: &str) {
        for (k, m) in m { if m.off || m.too { self.say(&format!("{at}.{k}.off"), How::Dropped, "what is put away is put away on both sizes: { do: 'hide' }, or `off` in `moved`"); (m.off, m.too) = (false, false); } if m.z != 0 { self.say(&format!("{at}.{k}.z"), How::Dropped, "what lies over what is the same on both sizes: `z` in `moved`"); m.z = 0; } }
    }
    /// Where a thing was put in other years and on the phone. `worn`: the year whose wide page the thing itself speaks of.
    fn puts(&mut self, m: &Map<String, Value>, at: &str, w: f32) -> BTreeMap<String, Put> {
        let mut o = BTreeMap::new(); let Some(v) = m.get("at").filter(|v| !v.is_null()) else { return o }; let Some(all) = v.as_object() else { self.say(&format!("{at}at"), How::Dropped, "this is { \"2007\": { on, x, y, w, r }, \"2007.phone\": { … } }"); return o };
        for (k, v) in all {
            let at = format!("{at}at.{}", cut(&clean(k), 24)); let of = put::of(k); if of.is_none() && !self.later { self.say(&at, How::Dropped, format!("this is one of {}, as it is or with \".phone\" behind it", ids(years().iter().map(|y| y.id)))); continue; }
            let Some(v) = v.as_object() else { self.say(&at, How::Dropped, "this is { on, x, y, w, r }"); continue }; let at = format!("{at}."); let mut on = self.text(v, "on", &at, 40);
            if let Some((y, phone)) = of && !self.later && (y.part(&on).is_none() && (phone || !on.is_empty()) || phone && settle::small(y.id, &on).is_none()) { if phone && on.is_empty() { self.say(&at[..at.len() - 1], How::Dropped, "`on` is missing: on the phone everything is measured from a part"); continue; } self.say(&format!("{at}on"), How::Dropped, format!("{} has no part \"{on}\". There are {}", y.name, ids(y.parts.iter().map(|q| q.id)))); if phone { continue; } on.clear(); }
            o.insert(k.clone(), Put { on, x: self.number(v, "x", &at, 0.0, FAR), y: self.number(v, "y", &at, 0.0, FAR), w: self.number(v, "w", &at, w, WIDTH), r: self.number(v, "r", &at, 0.0, TURN), rest: others(v, &["on", "x", "y", "w", "r"]) });
        } o
    }
    pub fn song(&mut self, v: &Value) -> Option<Song> {
        let Some(m) = v.as_object() else { self.say("song", How::Dropped, "a song is { title, by, url, cover }"); return None };
        let mut s = Song { title: self.text(m, "title", "song.", 120), by: self.text(m, "by", "song.", 120), url: self.text(m, "url", "song.", ADDRESS), cover: self.text(m, "cover", "song.", ADDRESS), rest: others(m, &["title", "by", "url", "cover"]) };
        if !s.url.is_empty() && !media(&s.url) && !(self.home && s.url.starts_with("my-")) && !web(&s.url) { self.say("song.url", How::Dropped, "a song is a file on Warren (\"/media/…\") or an address that starts with https://"); s.url.clear(); }
        if !s.cover.is_empty() && !picture(&s.cover, self.home) { self.say("song.cover", How::Dropped, NOT_A_PHOTO); s.cover.clear(); }
        (s != Song::default()).then_some(s)
    }
    /// One thing. None when there would be nothing to see.
    pub fn thing(&mut self, v: &Value, at: &str) -> Option<Thing> {
        let Some(m) = v.as_object() else { self.say(at, How::Dropped, "a thing is { kind, … }"); return None }; let whole = at; let at = &format!("{at}.");
        let named = m.get("kind").and_then(Value::as_str).unwrap_or(""); let kind = Kind::of(named).unwrap_or(Kind::Newer);
        if kind == Kind::Newer { let why = format!("there is no kind \"{}\". There are {}", cut(named, 20), ids(Kind::ALL.iter().map(|k| k.0))); if named.is_empty() { self.say(whole, How::Dropped, format!("kind: {why}")); return None; } if !self.newer(&format!("{at}kind"), why) { return None; } }
        let mut t = Thing { id: self.text(m, "id", at, 24), kind, on: self.text(m, "on", at, 40), x: self.number(m, "x", at, 0.0, FAR), y: self.number(m, "y", at, 0.0, FAR), w: 0.0, r: self.number(m, "r", at, 0.0, TURN), z: self.number(m, "z", at, 0.0, (-LAYER as f32, LAYER as f32)) as i32,
            text: self.text(m, "text", at, LETTERS), url: self.text(m, "url", at, ADDRESS), photo: self.text(m, "photo", at, 400), face: self.text(m, "face", at, 40), ink: self.text(m, "ink", at, 9), of: self.text(m, "of", at, 40), at: BTreeMap::new(), loose: false, rest: Map::new() };
        if !t.url.is_empty() && !web(&t.url) { self.say(&format!("{at}url"), How::Dropped, NOT_AN_ADDRESS); t.url.clear(); }
        if !t.photo.is_empty() && !picture(&t.photo, self.home) { self.say(&format!("{at}photo"), How::Dropped, NOT_A_PHOTO); t.photo.clear(); }
        if !t.ink.is_empty() && !ink(&t.ink) { self.say(&format!("{at}ink"), How::Dropped, "a colour is \"#ff2d9b\""); t.ink.clear(); }
        if !t.face.is_empty() && face(&t.face).is_none() { if !self.newer(&format!("{at}face"), format!("there are no letters called \"{}\". There are {}", t.face, ids(faces().iter().map(|f| f.id)))) { t.face.clear(); } }
        let has = match kind {
            Kind::Sticker => match sticker(&t.of) { Some(_) => true, None if !t.photo.is_empty() => true, None if t.of.is_empty() => self.empty(whole, "of", &format!("which sticker? There are {}", ids(stickers().iter().map(|s| s.id)))), None => self.newer(&format!("{at}of"), format!("there is no sticker \"{}\". There are {}", t.of, ids(stickers().iter().map(|s| s.id)))) },
            Kind::Photo | Kind::Gif => !t.photo.is_empty() || self.empty(whole, "photo", NOT_A_PHOTO),
            Kind::Words => !t.text.trim().is_empty() || self.empty(whole, "text", "words need something written"),
            Kind::Link => !t.url.is_empty() || self.empty(whole, "url", NOT_AN_ADDRESS),
            Kind::Song | Kind::Newer => true,
        }; if !has && !self.later { return None; }
        if kind == Kind::Words && !t.of.is_empty() && letters(&t.of).is_none() { if !self.newer(&format!("{at}of"), format!("letters are not cut from \"{}\". They can be {}", t.of, ids(cloths().iter().map(|l| l.id)))) { t.of.clear(); } }
        if matches!(kind, Kind::Photo | Kind::Gif) && !t.of.is_empty() && !frames().iter().any(|f| f.0 == t.of) { if !self.newer(&format!("{at}of"), format!("there is no frame \"{}\". There are {}", t.of, ids(frames().iter().map(|f| f.0)))) { t.of.clear(); } }
        let wide = self.usual(&t); t.w = self.number(m, "w", at, wide, WIDTH); t.at = self.puts(m, at, t.w); t.loose = m.get("loose").and_then(Value::as_bool).unwrap_or(false);
        t.rest = others(m, &["id", "kind", "on", "x", "y", "w", "r", "z", "text", "url", "photo", "face", "ink", "of", "at", "loose"]); if kind == Kind::Newer { t.rest.insert("kind".into(), named.into()); }
        Some(t)
    }
    /// How wide something is when nobody said.
    fn usual(&self, t: &Thing) -> f32 { match t.kind { Kind::Sticker => sticker(&t.of).map_or(120.0, |s| s.w), Kind::Photo | Kind::Gif => 190.0, Kind::Words => (t.text.lines().map(|l| l.chars().count()).max().unwrap_or(1) as f32 * 17.0).clamp(80.0, 420.0), Kind::Link => 170.0, Kind::Song => 230.0, Kind::Newer => 190.0 } }
}
/// What stands there under other names: nothing is lost that is not known here.
fn others(m: &Map<String, Value>, known: &[&str]) -> Map<String, Value> { m.iter().filter(|(k, _)| !known.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect() }
const NOT_A_PHOTO: &str = "a photo is one that was uploaded to Warren (\"/media/…\") or one that comes with it (\"era/bffs.jpg\")";
pub(crate) const NOBODY: &str = "a friend is said by their username or their id";
/// Somebody's id or their username. Whether they are a friend is the Worker's to know.
pub(crate) fn somebody(f: &str) -> bool { !f.is_empty() && f.len() <= 40 && f.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c)) }
pub(crate) fn no_sticker(f: &str) -> String { format!("there is no sticker \"{}\". There are {}", cut(f, 24), ids(stickers().iter().map(|s| s.id))) }
pub(crate) fn no_letters(f: &str) -> String { format!("there are no letters called \"{}\". There are {}", cut(f, 24), ids(faces().iter().map(|f| f.id))) }
const NOT_AN_ADDRESS: &str = "an address starts with https:// (or http://) and names a site";
pub(crate) fn ids<'a>(l: impl Iterator<Item = &'a str>) -> String { l.filter(|i| !i.is_empty()).collect::<Vec<_>>().join(", ") }
/// The limits, for whoever wants to say them.
pub fn limits() -> Value { json!({ "things": THINGS, "links": LINKS, "friends": FRIENDS, "closer": CLOSER, "letters": LETTERS, "bytes": BYTES, "scale": [SCALE.0, SCALE.1], "width": [WIDTH.0, WIDTH.1] }) }
