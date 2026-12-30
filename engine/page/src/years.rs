//! What each year has, for people and for an AI: read from `years.json`, which `make.sh` writes from the boards and `names.json`.
use crate::{Box4, Kind, Page, Thing, home, limits, spot::middle};
use serde_json::{Map, Value, json};
use std::{fmt::Write, sync::OnceLock};

/// A part of a year that can be moved. `fixed`: it keeps to the window and does not scroll.
#[derive(Debug)] pub struct Part { pub id: &'static str, pub what: &'static str, pub at: Box4, pub fixed: bool, /// the part it lies in or on
    pub up: Option<&'static str> }
/// Words that can be written. `fits`: about how many letters at their own size, `most`: how many before the end is cut off.
#[derive(Debug)] pub struct Slot { pub id: &'static str, pub what: &'static str, pub part: &'static str, pub now: &'static str, /// what its owner is asked for there, in Thai and in English. Only they see it, and only while dressing
    pub ask: [&'static str; 2], pub fits: usize, pub most: usize, pub lines: usize }
#[derive(Debug)] pub struct Photo { pub id: &'static str, pub what: &'static str, pub part: &'static str, pub w: f32, pub h: f32, /// what hangs there on a page of somebody who hung nothing, where the year's own photo is of people; empty: the year's own
    pub now: &'static str }
#[derive(Debug)] pub struct Year { pub id: &'static str, pub name: &'static str, pub tall: f32, pub ink: Vec<&'static str>, pub parts: Vec<Part>, pub words: Vec<Slot>, pub photos: Vec<Photo> }
impl Slot { /// what a page shows here while its owner, called `name`, wrote nothing: nothing in it is about anybody
    pub fn unwritten(&self, name: &str) -> String { self.now.replace("{name}", name) } }
impl Year {
    pub fn part(&self, id: &str) -> Option<&Part> { self.parts.iter().find(|p| p.id == id) }
    pub fn slot(&self, id: &str) -> Option<&Slot> { self.words.iter().find(|p| p.id == id) }
    pub fn photo(&self, id: &str) -> Option<&Photo> { self.photos.iter().find(|p| p.id == id) }
}
/// Something to stick on a page: `art` is its picture, `w` how wide it is when nobody said, `h` how high for that.
#[derive(Debug)] pub struct Sticker { pub id: &'static str, pub what: &'static str, pub art: &'static str, pub w: f32, pub h: f32, /// the years it comes from
    pub of: Vec<&'static str>, /// the month (1 to 12) whose stamp of the card it is. 0: of none
    pub stamp: usize, /// it moves by itself
    pub moves: bool }
impl Sticker { /// Can it fall over a page? Not a strip of lace, and nothing that moves by itself.
    pub fn falls(&self) -> bool { !self.moves && (0.4..2.4).contains(&(self.w / self.h)) } }
#[derive(Debug)] pub struct Face { pub id: &'static str, pub what: &'static str, pub year: &'static str }
/// What letters can be cut from.
#[derive(Debug)] pub struct Letters { pub id: &'static str, pub what: &'static str, pub art: &'static str }
/// What can lie behind a whole page without uploading anything: a cloth that is repeated, or (`scene/…`) a film.
#[derive(Debug)] pub struct Ground { pub id: &'static str, pub what: &'static str }
struct All { grounds: Vec<Ground>, years: Vec<Year>, stickers: Vec<Sticker>, faces: Vec<Face>, letters: Vec<Letters>, frames: Vec<(&'static str, &'static str)> }

const JSON: &str = include_str!("../years.json");
fn value() -> &'static Value { static V: OnceLock<Value> = OnceLock::new(); V.get_or_init(|| serde_json::from_str(JSON).unwrap_or(Value::Null)) }
#[cfg(feature = "trial")] thread_local! { static TRIAL: std::cell::Cell<Option<&'static All>> = const { std::cell::Cell::new(None) }; }
/// In place of `years.json`, on this thread, until it is given None.
#[cfg(feature = "trial")] pub fn trial(v: Option<&'static Value>) { TRIAL.set(v.map(|v| &*Box::leak(Box::new(read(v))))); }
fn all() -> &'static All {
    #[cfg(feature = "trial")] if let Some(a) = TRIAL.get() { return a; }
    static A: OnceLock<All> = OnceLock::new(); A.get_or_init(|| read(value()))
}
fn read(v: &'static Value) -> All {
    let s = |v: &'static Value, k: &str| v[k].as_str().unwrap_or(""); let n = |v: &Value| v.as_f64().unwrap_or(0.0) as f32; let list = |v: &'static Value, k: &str| v[k].as_array().map_or(&[][..], |a| a.as_slice()).iter();
    let four = |v: &Value| [n(&v[0]), n(&v[1]), n(&v[2]), n(&v[3])];
    All {
        grounds: list(v, "grounds").map(|p| Ground { id: s(p, "id"), what: s(p, "what") }).collect(),
        years: list(v, "years").map(|y| Year { id: s(y, "id"), name: s(y, "name"), tall: n(&y["tall"]), ink: list(y, "ink").filter_map(Value::as_str).collect(),
            parts: list(y, "parts").map(|p| Part { id: s(p, "id"), what: s(p, "what"), at: four(&p["at"]), fixed: p["fixed"] == true, up: p["on"].as_str() }).collect(),
            words: list(y, "words").map(|p| Slot { id: s(p, "id"), what: s(p, "what"), part: s(p, "part"), now: s(p, "now"), ask: [s(&p["ask"], "th"), s(&p["ask"], "en")], fits: n(&p["fits"]) as usize, most: n(&p["most"]) as usize, lines: n(&p["lines"]) as usize }).collect(),
            photos: list(y, "photos").map(|p| Photo { id: s(p, "id"), what: s(p, "what"), part: s(p, "part"), w: n(&p["size"][0]), h: n(&p["size"][1]), now: s(p, "now") }).collect() }).collect(),
        stickers: list(v, "stickers").map(|p| Sticker { id: s(p, "id"), what: s(p, "what"), art: s(p, "art"), w: n(&p["size"][0]), h: n(&p["size"][1]), of: list(p, "years").filter_map(Value::as_str).collect(), stamp: n(&p["stamp"]) as usize, moves: p["moves"] == true }).collect(),
        faces: list(v, "faces").map(|p| Face { id: s(p, "id"), what: s(p, "what"), year: s(p, "year") }).collect(),
        letters: list(v, "letters").map(|p| Letters { id: s(p, "id"), what: s(p, "what"), art: s(p, "art") }).collect(),
        frames: list(v, "frames").map(|p| (s(p, "id"), s(p, "what"))).collect(),
    }
}
pub fn years() -> &'static [Year] { &all().years }
pub fn year(id: &str) -> Option<&'static Year> { years().iter().find(|y| y.id == id) }
pub fn stickers() -> &'static [Sticker] { &all().stickers }
pub fn sticker(id: &str) -> Option<&'static Sticker> { stickers().iter().find(|s| s.id == id) }
/// The sticker that is the stamp of a month, 1 to 12.
pub fn stamp(month: usize) -> Option<&'static Sticker> { stickers().iter().find(|s| s.stamp == month && month > 0) }
pub fn faces() -> &'static [Face] { &all().faces }
pub fn face(id: &str) -> Option<&'static Face> { faces().iter().find(|s| s.id == id) }
pub fn letters(id: &str) -> Option<&'static Letters> { cloths().iter().find(|s| s.id == id) }
pub fn cloths() -> &'static [Letters] { &all().letters }
pub fn grounds() -> &'static [Ground] { &all().grounds }
pub fn ground(id: &str) -> Option<&'static Ground> { grounds().iter().find(|g| g.id == id) }
pub fn frames() -> &'static [(&'static str, &'static str)] { &all().frames }

const HOW: &str = "A page wears one year. Its `words` and `photos` are places to fill, by name; its `parts` can be moved with \
{do:'move',part,x,y,s,r}: x and y are points away from where the year has it (right, down), s how many times as large, r radians clockwise. \
{do:'add',thing:{kind,on,x,y,w,…}} adds something of the owner's own: with `on` it stands x,y from the MIDDLE of that part and goes where the part goes, \
so on:'photo' with x = half the photo's width and y = minus half its height is its top right corner; without `on`, from the top left corner of a page 1440 wide. \
Leave x and y out and a free place is found, at that part or anywhere. Whatever `add`, `move` and `front` put on something is told in `covers`: move it, unless you meant it. `w` is how wide it is in points: for words, letters grow with it. On a phone the same page is laid out in one \
column and everything keeps to its part, so use `on`; {do:'move',size:'phone',…} moves it there and nowhere else, in points of a page 390 wide. Keep words readable: put things at corners and edges, not over paragraphs. \
Three to seven things look lived in; thirty look like spam. An empty `text` or no `photo` puts back what the year has: \
`now` says what visitors see there while its owner wrote nothing (empty: nothing), with their name where it says {name}; \
`ask` is what the owner is asked for there, and nobody else sees that. \
{do:'fall',of:'rose'} lets a sticker fall over the page for a moment whenever somebody comes by, {do:'fall'} ends that. \
What makes a page theirs most: {do:'ground',photo} puts a photo of theirs, a cloth or a film (`grounds`) behind all of it, dimmed as far as the words need; \
{do:'letters',slot,face} sets the words of a place in other letters (`faces`), best for a title or a line, not for a paragraph; {do:'fit',slot,x,y,s} says which piece of a photo is seen in its place, \
x and y from 0 (left, top) to 1 (right, bottom), s how close from 1; {do:'friends',list} says which friends the page shows, up to eight usernames, in that order.";

/// Everything that can be known before dressing a page: one year, or all of them.
pub fn years_json(id: &str) -> Value {
    let v = value(); let mut o = Map::new(); o.insert("how".into(), HOW.into()); o.insert("limits".into(), limits());
    for (k, x) in v.as_object().into_iter().flatten() { o.insert(k.clone(), if k == "years" && year(id).is_some() { x.as_array().map(|l| l.iter().filter(|y| y["id"] == id).cloned().collect()).unwrap_or_default() } else { x.clone() }); }
    // the other size: from how wide a window on it is the wide one, and where the phone has each part
    for y in o.get_mut("years").and_then(Value::as_array_mut).into_iter().flatten() {
        let id = y["id"].as_str().unwrap_or("").to_string(); if let Some(s) = crate::settle::sizes(&id) { y["from"] = json!(s.from); } for p in y["parts"].as_array_mut().into_iter().flatten() { if let Some(b) = crate::settle::small(&id, p["id"].as_str().unwrap_or("")) { p["phone"] = json!(b); } }
    }
    Value::Object(o)
}

/// Somebody's words between quotes, every letter as it is written. (Rust's own way turns ้ and other marks above and below into numbers.)
pub(crate) fn quoted(t: &str) -> String { let mut o = String::with_capacity(t.len() + 2); o.push('"'); for c in t.chars() { match c { '"' => o += "\\\"", '\\' => o += "\\\\", '\n' => o += "\\n", c => o.push(c) } } o.push('"'); o }
/// `tell` for a page as text.
pub fn tell_text(doc: &str) -> String { tell(&crate::parse(doc).map(|(v, _)| Page::read(&v, true).0).unwrap_or_default()) }
/// The page in words, for somebody who cannot see it.
pub fn tell(p: &Page) -> String {
    let mut o = String::new(); if !p.id.is_empty() && year(&p.id).is_none() { return format!("This page wears {}, which this version of Warren does not know yet. Everything on it is kept.\n", quoted(&p.id)); } let Some(y) = year(&p.id) else { let all: Vec<&str> = years().iter().map(|y| y.id).collect(); let (last, first) = all.split_last().expect("years"); return format!("This page wears no year yet. Wear one first: {} or {last}.\n", first.join(", ")) };
    let _ = write!(o, "The page wears {}. {}", y.name, value()["years"].as_array().and_then(|l| l.iter().find(|v| v["id"] == p.id.as_str())).and_then(|v| v["look"].as_str()).unwrap_or("")); if !p.from.is_empty() { let _ = write!(o, " The layout came from @{}.", p.from); }
    if p.hue.abs() > 0.01 { let _ = write!(o, " All its colours are turned {} degrees round the colour wheel.", p.hue.to_degrees().round()); }
    o += "\n\nWords:\n"; for w in &y.words { match p.words.get(w.id) { Some(t) if t.is_empty() => { let _ = writeln!(o, "- {} ({}): left empty", w.id, w.what); } Some(t) => { let _ = writeln!(o, "- {} ({}): {}", w.id, w.what, quoted(t)); } None if w.now.is_empty() => { let _ = writeln!(o, "- {} ({}): not written yet, and nobody sees anything there", w.id, w.what); } None => { let _ = writeln!(o, "- {} ({}): not written yet, it shows {}{}", w.id, w.what, quoted(w.now), if w.now.contains("{name}") { ", with the owner's name for {name}" } else { "" }); } } }
    o += "\nPhotos:\n"; for w in &y.photos { let _ = writeln!(o, "- {} ({}, {} by {}): {}", w.id, w.what, w.w, w.h, p.photos.get(w.id).map_or("not chosen yet: people may see a photo of the year's own there, as if it were theirs", |k| k)); }
    let moved: Vec<_> = y.parts.iter().filter_map(|q| Some((q, p.moved.get(q.id)?))).collect();
    if !moved.is_empty() { o += "\nMoved from where the year has them:\n"; for (q, m) in moved { let _ = write!(o, "- {} ({})", q.id, q.what); if m.off { o += ": put away"; } else { let _ = write!(o, ": {} right, {} down", m.x, m.y); if m.s != 1.0 { let _ = write!(o, ", {} times as large", m.s); } if m.r != 0.0 { let _ = write!(o, ", turned {} degrees", m.r.to_degrees().round()); } } o.push('\n'); } }
    if !p.things.is_empty() { o += "\nAdded by the owner:\n"; for t in &p.things { let _ = writeln!(o, "- {}: {}, {}", t.id, called(t), stands(&p.id, t)); } }
    if !p.links.is_empty() { o += "\nLinks, in order:\n"; for (n, l) in p.links.iter().enumerate() { let _ = writeln!(o, "{}. {} → {}", n + 1, l.title, l.url); } }
    if !p.ground.is_empty() { let _ = writeln!(o, "\nBehind everything: {}", ground(&p.ground).map_or_else(|| format!("their photo {}", p.ground), |g| format!("{} ({})", g.what, g.id))); }
    if let Some(s) = sticker(&p.fall) { let _ = writeln!(o, "\nFalling over it for a moment when somebody comes by: {} ({})", s.what, s.id); }
    let set: Vec<String> = p.letters.iter().filter(|(k, _)| y.slot(k).is_some()).filter_map(|(k, f)| Some(format!("{k} in {}", face(f)?.what))).collect(); if !set.is_empty() { let _ = writeln!(o, "\nIn letters of their own choice: {}", set.join(", ")); }
    let set: Vec<String> = p.fit.iter().filter(|(k, _)| y.photo(k).is_some()).map(|(k, f)| format!("{k} (x {}, y {}, {} times as close)", f.x, f.y, f.s)).collect(); if !set.is_empty() { let _ = writeln!(o, "\nPhotos they moved in their place: {}", set.join(", ")); }
    match p.friends.as_ref().map(Vec::len) { None => {} Some(0) => o += "\nThey chose to show no friends.\n", Some(n) => { let _ = writeln!(o, "\nThey chose which friends are shown ({n}): {}", p.friends.iter().flatten().map(String::as_str).collect::<Vec<_>>().join(", ")); } }
    if let Some(s) = &p.song { let _ = writeln!(o, "\nSong: {}{}{}", quoted(&s.title), if s.by.is_empty() { String::new() } else { format!(" by {}", s.by) }, if s.url.is_empty() { ", only its name: there is nothing to play" } else { "" }); }
    o
}
/// What a thing is, in a few words.
pub(crate) fn called(t: &Thing) -> String {
    match t.kind {
        Kind::Sticker => format!("a sticker, {}", sticker(&t.of).map_or("their own picture", |s| s.what)), Kind::Photo | Kind::Gif => format!("a {} ({}){}", t.kind.name(), t.photo, frames().iter().find(|f| f.0 == t.of && !t.of.is_empty()).map_or(String::new(), |f| format!(", {}", f.1))),
        Kind::Words => format!("the words {}{}{}", quoted(&t.text), face(&t.face).map_or(String::new(), |f| format!(" in {}", f.what)), letters(&t.of).map_or(String::new(), |l| format!(", {}", l.what))), Kind::Link => format!("a button {} to {}", quoted(&t.text), t.url), Kind::Song => "a player for the song".into(), Kind::Newer => format!("something a newer version of Warren made ({}), not shown here", t.rest.get("kind").and_then(Value::as_str).unwrap_or("?")),
    }
}
fn stands(era: &str, t: &Thing) -> String {
    let Some((part, [x, y], _)) = home(era, t) else { return String::new() }; let b = year(era).and_then(|y| y.part(part)).map_or([0.0; 4], |p| p.at);
    let side = |v: f32, half: f32, less: &'static str, more: &'static str| if v.abs() <= half * 0.4 { "" } else if v < 0.0 { less } else { more }; let (v, h) = (side(y, b[3] / 2.0, "top", "bottom"), side(x, b[2] / 2.0, "left", "right"));
    let out = x.abs() > b[2] / 2.0 + 30.0 || y.abs() > b[3] / 2.0 + 30.0; let spot = match (v, h) { ("", "") => "middle".into(), (a, "") | ("", a) => a.to_string(), (a, b) => format!("{a} {b}") };
    let mut o = format!("{} the {spot} of {part}, {} wide", if out { "off" } else { "at" }, t.w.round()); if t.r.abs() > 0.02 { let _ = write!(o, ", turned {} degrees", t.r.to_degrees().round()); } o
}
/// A corner of a part nobody has put anything on: where something goes when nobody said.
pub(crate) fn free(p: &Page, on: &str, w: f32) -> Option<(&'static str, [f32; 2])> {
    let y = year(&p.id)?; let want = ["photo", "headline", "picture", "about", "song", "friends", "guestbook"]; let parts: Vec<&Part> = if let Some(q) = y.part(on) { vec![q] } else { want.iter().filter_map(|i| y.part(i)).filter(|q| !p.moved.get(q.id).is_some_and(|m| m.off)).collect() };
    let mut best: Option<(f32, &'static str, [f32; 2])> = None;
    for (n, q) in parts.iter().enumerate() { let c = middle(q.at); for (k, (a, b)) in [(1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0)].into_iter().enumerate() {
        let d = [a * (q.at[2] / 2.0 - w * 0.12), b * (q.at[3] / 2.0 - w * 0.1)]; let at = [c[0] + d[0], c[1] + d[1]]; if at[0] - w * 0.3 < 0.0 || at[1] - w * 0.3 < 0.0 { continue; }
        // how near the closest thing is, and a little for coming earlier in the list
        let near = p.things.iter().filter_map(|t| { let (i, o, _) = home(&p.id, t)?; let m = middle(y.part(i)?.at); Some((m[0] + o[0] - at[0]).hypot(m[1] + o[1] - at[1]) - t.w * 0.4 - w * 0.4) }).fold(200.0, f32::min); let score = near.min(60.0) - n as f32 * 8.0 - k as f32;
        if best.is_none_or(|b| score > b.0) { best = Some((score, q.id, d.map(f32::round))); }
    } }
    best.map(|b| (b.1, b.2))
}
