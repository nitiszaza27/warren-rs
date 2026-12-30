//! A page of an older web, as data: boxes, tiles, pictures and lines of type at the places a browser of the time gave them.
//! Made by eras/make.sh. This file reads and paints one; what pressing it does is app/era.rs.
use crate::{pen::{Fix, Item, NOCLIP, Pen, Pic, Spin}, text::{Look, Side}};
use serde::Deserialize;
use warren_page::Way;
use std::collections::{BTreeMap, HashMap, HashSet};

pub type Rect = [f32; 4];
pub type Rgba = [f32; 4];
#[derive(Debug, Deserialize)] pub struct Board {
    /// how long the page is; the window may show less of it
    pub h: f32,
    /// pixels to a point: 1 for the years of one-pixel letters, 0 for as many as the screen has
    pub px: f32, pub ground: Ground, #[serde(default)] pub groups: Vec<Group>, pub art: Vec<(String, f32, f32, u32, f32)>, pub draw: Vec<Draw>, pub hits: Vec<Hit>, pub words: Vec<Words>, pub chat: Option<Chat>, pub field: Option<Typing>,
    /// the window it was laid out in: 1440 by 900 on a desk, 390 by 750 on a phone
    #[serde(default = "desk")] pub w: f32, #[serde(default = "high")] pub tall: f32, /// how far right the page itself goes: a window narrower than that has no room for it
    #[serde(default)] pub reach: f32, /// the narrowest window it is laid out in as it is
    #[serde(skip)] pub from: f32, /// what of it lies under everything else, and which words lie on that
    #[serde(skip)] pub base: Base,
    /// parts that are not always there, and how much higher the page is for having them
    #[serde(default)] pub folds: Vec<Fold>, /// the inner ones first
    #[serde(default)] pub bands: Vec<Band>, #[serde(default)] pub cal: Option<Cal>, /// where other people than its owner stand, by the number of what is drawn
    #[serde(default)] pub friends: Vec<Friend>, #[serde(default)] pub guests: Vec<Guest>, /// what its owner can pick up, by name
    #[serde(default)] pub parts: Vec<Part>,
    /// what looks like something to press: (group, x, y, w, h, only if). A test presses all of it
    #[serde(default)] pub looks: Vec<(usize, f32, f32, f32, f32, String)>,
}
fn desk() -> f32 { 1440.0 }
fn high() -> f32 { 900.0 }
/// "friend !song": every word of it holds (`!` when it does not). What the words mean is the app's to say (app/play.rs).
pub fn holds(on: &Option<String>, has: &dyn Fn(&str) -> bool) -> bool { on.as_deref().is_none_or(|c| c.split(' ').all(|w| w.split('|').any(|w| match w.strip_prefix('!') { Some(w) => !has(w), None => has(w) }))) }
#[derive(Debug, Deserialize)] pub struct Fold { #[serde(rename = "if")] pub on: Option<String>, #[serde(default)] pub g: usize, /// where it ends, how much it takes up, and between which sides what is below moves
    pub y: f32, pub h: f32, pub x: [f32; 2], #[serde(default, rename = "in")] pub of: Option<[usize; 2]>, /// what has to be so for that in which it lies: when that is gone, this went with it
    #[serde(default)] pub up: Option<String> }
impl Words {
    /// The name of a page gets closer together and then smaller before it takes a second line. Everything else keeps its size.
    fn snug(&self, ty: &mut crate::text::Type, t: &str, f: &str, l: Look) -> Look {
        if self.most.is_none_or(|n| n > 3) { return l; } let lead = self.lead;
        let at = |k: f32, near: f32| { let size = (l.size * k).max(13.0f32.min(l.size)); Look { size, track: l.track * near, lead: lead / size, ..l } }; let all = [at(1.0, 1.0), at(1.0, 0.6), at(0.9, 0.35), at(0.8, 0.2), at(0.7, 0.1)];
        all.into_iter().find(|l| ty.measure(t, Some(f), *l).1 / lead < 1.5).unwrap_or(all[3])
    }
    /// How they look, in the letters somebody set them in. Those of a year whose letters are whole pixels stay so only where the new ones are too.
    fn set(&self, letters: &BTreeMap<String, String>) -> Style { let mut s = self.style.clone(); if let Some(f) = letters.get(&self.id).filter(|f| **f != s.f && warren_page::face(f).is_some()) { s.f = f.clone(); (s.fat, s.lean) = (0.0, 0); if f != "silkscreen" { s.hard = 0; } } s }
}
/// Columns side by side. What is below them starts at `y`, and moves (between the sides `x`) as the longest of them does.
#[derive(Debug, Deserialize)] pub struct Band { pub y: f32, pub x: [f32; 2], /// where what stands in each of them ends
    pub ends: Vec<f32>, /// and between which sides it stands
    pub sides: Vec<[f32; 2]>, /// which band's which column it stands in itself
    #[serde(default, rename = "in")] pub of: Option<[usize; 2]> }
/// A month: where its first day would stand on a Sunday, and how far apart the days are.
#[derive(Debug, Deserialize)] pub struct Cal { #[serde(default)] pub g: usize, pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub hot: Rgba, #[serde(flatten)] pub style: Style }
/// One friend's places: their names (how wide they may get, in the middle or not), their pictures, and what was said about them.
#[derive(Debug, Deserialize)] pub struct Friend { pub id: String, #[serde(default)] pub names: Vec<(usize, f32, u8)>, #[serde(default)] pub faces: Vec<usize>, #[serde(default)] pub more: Vec<usize> }
/// One visitor's: everything that belongs to it, and the parts of it that change.
#[derive(Debug, Deserialize)] pub struct Guest { pub all: (usize, usize), pub name: (usize, f32, u8), /// how wide, how many lines
    pub text: (usize, f32, usize), #[serde(default)] pub date: Option<usize>, #[serde(default)] pub face: Option<usize>, #[serde(default)] pub more: Vec<usize> }
#[derive(Debug, Deserialize)] pub struct Ground { #[serde(default)] pub a: Option<usize>, #[serde(default)] pub c: Option<Rgba>, /// how big one tile lies
    #[serde(default)] pub z: [f32; 2] }
/// A part that keeps to a side of the window instead of scrolling. `Draw.g` 0 is the page itself, `n` is `groups[n - 1]`.
#[derive(Debug, Deserialize)] pub struct Group { pub id: String, pub ax: f32, pub ay: f32, #[serde(rename = "box")] pub chat: bool, /// the window hangs in the room, and takes the colour of its light (`data-lit`)
    #[serde(default)] pub lit: u8, pub at: Rect }
/// `Draw.p` 0 is the page itself, `n` is `parts[n - 1]`. `up`: the part it lies on, counted the same way.
#[derive(Debug, Deserialize)] pub struct Part { pub id: String, #[serde(default)] pub g: usize, #[serde(default)] pub up: usize, pub at: Rect }
#[derive(Debug, Deserialize)] pub struct Hit { #[serde(default)] pub g: usize, #[serde(default)] pub p: usize, #[serde(default, rename = "if")] pub on: Option<String>, pub at: Rect, #[serde(default)] pub go: Option<String>, #[serde(default)] pub act: Option<String> }
#[derive(Debug, Deserialize)] pub struct Chat { #[serde(default)] pub g: usize, pub skin: String, pub at: Rect }
#[derive(Debug, Deserialize)] pub struct Typing { #[serde(default)] pub g: usize, pub s: f32, pub c: Rgba, pub f: String, pub at: Rect }
/// How a line of type looks.
#[derive(Clone, Debug, Default, Deserialize)] pub struct Style {
    pub f: String, pub s: f32, pub c: Rgba, #[serde(default)] pub fat: f32, #[serde(default)] pub lean: u8, #[serde(default)] pub hard: u8, #[serde(default)] pub track: f32, #[serde(default)] pub line: u8,
    #[serde(default)] /// letters cut out of a picture: which one, its size, where on the page it starts
    pub cloth: Option<(usize, f32, f32, f32, f32)>, /// the cloth glitters
    #[serde(default)] pub shine: u8, /// the words walk: from, to
    #[serde(default)] pub walk: Option<(f32, f32)>, #[serde(default)] pub under: Vec<(f32, f32, Rgba)>, /// a plate behind them, as wide as they are and no wider: its colour, and how far it goes past them at the sides and above
    #[serde(default)] pub plate: Option<(Rgba, f32, f32)>, /// light round the letters, the widest first: how far out of focus, and its colour
    #[serde(default)] pub glow: Vec<(f32, Rgba)>,
}
/// Words somebody can change: where they start (`y` is the line they stand on), how wide they may get.
#[derive(Debug, Deserialize)] pub struct Words { pub id: String, #[serde(default)] pub g: usize, #[serde(default)] pub p: usize, pub x: f32, pub y: f32, pub w: f32, pub at: Rect, pub side: u8, pub lead: f32, /// how far down the words may go before they meet something
    #[serde(default)] pub tall: f32, #[serde(default, rename = "if")] pub on: Option<String>, /// the page grows with these words, between these sides
    #[serde(default)] pub col: Option<[f32; 2]>, /// but no longer than this many lines, where the window ends
    #[serde(default)] pub most: Option<usize>, /// nothing of them goes higher than this, whatever stands on their letters
    #[serde(default)] pub ceil: Option<f32>, /// longer than the window: by the time the page is so far down all of it has gone by
    #[serde(default)] pub pan: Option<f32>, #[serde(default)] pub live: Option<Live>, #[serde(default, rename = "in")] pub of: Option<[usize; 2]>, pub text: String, #[serde(default)] pub spin: Option<[f32; 3]>, #[serde(flatten)] pub style: Style }
#[derive(Debug, Deserialize)] pub struct Draw { #[serde(default)] pub g: usize, #[serde(default)] pub p: usize, #[serde(default)] pub at: Option<Rect>, #[serde(default)] pub clip: Option<Rect>, #[serde(default)] pub op: Option<f32>, #[serde(default)] pub spin: Option<[f32; 3]>, #[serde(default)] pub high: u8, #[serde(default)] pub wide: u8,
    /// seen only on every other beat: (seconds a beat lasts, 0 the even ones, 1 the odd)
    #[serde(default)] pub beat: Option<(f32, u8)>, /// said about its first owner's own photo: gone when another hangs there
    #[serde(default)] pub own: u8, #[serde(default, rename = "if")] pub on: Option<String>, /// how much of it is seen: from, to, and of what ("song", "vote:1")
    #[serde(default)] pub far: Option<(f32, f32, String)>, /// goes round while the song plays
    #[serde(default)] pub turn: u8, /// a hand of a clock: about which point, and which of them (0 the hours, 1 the minutes)
    #[serde(default)] pub hand: Option<(f32, f32, u8)>, /// lies in something with two sides, that shows one and then the other: how far apart they are
    #[serde(default)] pub live: Option<Live>, #[serde(flatten)] pub what: What }
/// Goes up by `far` in the middle of every `each` seconds, and down again at their end; `takes` seconds a way, `from` seconds into it at the start.
#[derive(Clone, Copy, Debug, Deserialize)] pub struct Live { pub each: f32, pub from: f32, pub far: f32, pub takes: f32 }
impl Live {
    fn part(&self, time: f32) -> f32 { ((time + self.from) / self.each).rem_euclid(1.0) * self.each }
    /// How far up it is now.
    pub fn up(&self, time: f32) -> f32 { let (t, half) = (self.part(time), self.each / 2.0); let (t, back) = if t < half { (t, false) } else { (t - half, true) }; let k = ((t - half + self.takes) / self.takes).clamp(0.0, 1.0); let k = if self.takes > 2.0 { k * k * (3.0 - 2.0 * k) } else { 1.0 - (1.0 - k).powi(3) }; self.far * if back { 1.0 - k } else { k } }
    pub fn moves(&self, time: f32) -> bool { self.part(time) % (self.each / 2.0) > self.each / 2.0 - self.takes }
}
#[derive(Debug, Deserialize)] #[serde(tag = "k", rename_all = "lowercase")] pub enum What {
    Box { c: Rgba, #[serde(default)] r: f32, #[serde(default)] sq: u32, #[serde(default)] ring: f32 },
    Ramp { cs: [[f32; 3]; 4], ps: [f32; 4], d: [f32; 2], #[serde(default)] r: f32, #[serde(default)] sq: u32 },
    Tile { a: usize, z: [f32; 4], #[serde(default)] r: f32, #[serde(default)] flip: u8, /// drawn out softly where it is larger than its picture
        #[serde(default)] soft: u8 },
    /// One colour that thins out: how much of it at two places along `d`
    Fade { c: [f32; 3], al: [f32; 2], ps: [f32; 2], d: [f32; 2], #[serde(default)] r: f32 },
    /// Light or shade under something, that ends `out` round it
    Glow { c: Rgba, #[serde(default)] r: f32, out: f32 },
    Art { a: usize, #[serde(default)] uv: Option<Rect>, #[serde(default)] r: f32, #[serde(default)] fx: Option<[f32; 3]>, #[serde(default)] tint: Option<Rgba>, #[serde(default)] flip: u8, #[serde(default)] fit: u8, #[serde(default)] id: Option<String>, #[serde(default)] under: Vec<(f32, f32, Rgba)> },
    Word { t: String, x: f32, y: f32, w: f32, #[serde(default)] id: Option<String>, #[serde(default)] clock: u8, /// hours ahead, on another clock
        #[serde(default)] plus: i32, #[serde(flatten)] style: Style },
}
/// Other people on a page, by the number of what is drawn. A board was made with its first owner's friends on it; when its
/// owner is somebody else, theirs take those places, and a place nobody takes stays empty.
#[derive(Default)] pub struct Cast { pub hide: HashSet<usize>, pub pic: HashMap<usize, Pic>, /// words, how wide they may get, how many lines, and whether they stand in the middle of the old ones
    pub say: HashMap<usize, (String, f32, usize, Side)>, /// a photo that is not there yet: a letter instead, or (true) what its owner is asked for
    pub none: HashMap<usize, (String, bool)> }
/// Where a part is now: the way it went (what it lies on took it along), whether it was put away, how high it lies, and how much of it is there while it comes or goes.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Shift { pub way: Way, pub off: bool, pub z: i32, pub op: f32 }
impl Default for Shift { fn default() -> Shift { Shift { way: Way::default(), off: false, z: 0, op: 1.0 } } }
/// How much there is of what only whoever dresses the page sees.
pub const FAINT: f32 = 0.5;
/// What a board has under everything else, for when its owner puts something of their own there (`Behind`).
#[derive(Debug, Default)] pub struct Base { /// the paper all of it lies on, where it has one; and the pictures the year itself has over that, or over the ground, at the top or at the foot: those go when there is another
    pub sheets: Vec<usize>, pub skies: HashSet<usize>, /// those at the foot of the page, and what closes into them: they are at its foot however long it is, or high the window
    pub feet: HashSet<usize>, /// cards one can see through: with a picture behind them they are thicker, and what is on them is read
    pub glass: HashSet<usize>, /// where the year lays its cloth on that paper once more, between its boxes: there the paper is cut out, so that what lies behind is seen in the same places
    pub holes: Vec<usize>, /// words that lie on nothing, together as they stand: what they belong to (group, part), and which they are
    pub slips: Vec<(usize, usize, Vec<usize>)>, /// words with nothing under them but the ground, and those on the paper: their colours, and how large they are
    pub bare: Vec<([f32; 3], f32)>, pub on: Vec<([f32; 3], f32)>, /// from where to where the bare ones go, across
    pub span: [f32; 2] }
/// What somebody put behind their whole page in place of what the year has there.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Behind { pub pic: Pic, pub lies: Lies, /// the colour the year's words were made to be read on, and how much of it lies over the picture: under words that lie on nothing else, and where the year has its paper
    pub paper: [f32; 3], pub veil: f32, pub sheet: f32 }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Lies { /// repeated, this large; it goes along with the page
    Tiled([f32; 2]), /// all over the window, and it stays there
    Whole, /// it moves and is not the page's to paint: nothing is there, and what lies under the page is seen
    Open }
/// How much of `paper` has to lie over a picture that goes from `ends[0]` to `ends[1]` for these words to be read on it, nearly as well as on the paper alone.
pub fn veil(paper: [f32; 3], words: impl Iterator<Item = ([f32; 3], f32)>, ends: [[f32; 3]; 2]) -> f32 {
    let shine = |c: [f32; 3]| { let v = c.map(|v| if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }); 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2] }; let apart = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    // (a picture has everything between its ends in it: one that is darker than a word here and lighter there is as light as the word somewhere)
    let own = shine(paper); let words: Vec<(f32, f32, bool)> = words.map(|(c, size)| { let c = shine(c); let k = apart(c, own); (c, (k * 0.9).min(if size >= 21.0 { 3.0 } else { 4.5 }), k > 1.2) }).collect();
    (0..=40).map(|n| n as f32 / 40.0).find(|a| ends.iter().all(|e| { let seen = shine(std::array::from_fn(|k| e[k] + (paper[k] - e[k]) * a)); words.iter().all(|w| apart(w.0, seen) >= w.1 && (!w.2 || (seen < w.0) == (own < w.0))) })).unwrap_or(1.0)
}
/// More paper than this over a picture and nobody sees any more which one it is.
const SLIP: f32 = 0.42;
/// Where something on part `p` (counted from 1; 0 is on none) is after that part went its way: the box round it. None: the part was put away.
pub fn went(shifts: &[Shift], p: usize, r: Rect) -> Option<Rect> { let Some(s) = p.checked_sub(1).and_then(|p| shifts.get(p)) else { return Some(r) }; if s.off { return None; } if s.way.stays() { return Some(r); } let (c, h) = (s.way.at([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]), crate::settle::reach(r[2] * s.way.s, r[3] * s.way.s, s.way.r)); Some([c[0] - h[0], c[1] - h[1], h[0] * 2.0, h[1] * 2.0]) }
/// What is left of a sheet when these pieces are cut out of it.
fn without(r: Rect, holes: impl Iterator<Item = Rect>) -> Vec<Rect> {
    holes.fold(vec![r], |v, [hx, hy, hw, hh]| v.into_iter().flat_map(|[x, y, w, h]| {
        let (l, t, rr, b) = (hx.clamp(x, x + w), hy.clamp(y, y + h), (hx + hw).clamp(x, x + w), (hy + hh).clamp(y, y + h)); if rr - l < 0.01 || b - t < 0.01 { return vec![[x, y, w, h]]; }
        vec![[x, y, w, t - y], [x, b, w, y + h - b], [x, t, l - x, b - t], [rr, t, x + w - rr, b - t]].into_iter().filter(|r| r[2] > 0.01 && r[3] > 0.01).collect()
    }).collect())
}
/// One look at a board: how large the window is in the page's own points, how far it is scrolled, what its owner changed.
pub struct View<'a> {
    pub w: f32, pub h: f32, pub scroll: f32, /// how far each group was dragged (`groups` order)
    pub moved: &'a [[f32; 2]], /// your own page has nobody to talk to: leave the chat's groups out
    pub alone: bool, pub words: &'a BTreeMap<String, String>, /// words nobody wrote: what the one who dresses the page is asked for
    pub asks: &'a HashSet<&'a str>, /// every colour of the page turned round the colour wheel, in radians; photos stay
    pub hue: f32,
    /// the picture for (its name on the board, the id an owner may have changed it by), and whether it is not the board's own
    pub pic: &'a dyn Fn(&str, Option<&str>) -> (Pic, bool), pub time: f32, pub clock: (u32, u32), pub cast: Option<&'a Cast>,
    /// what is so now (`holds`), how far something is (0 to 1), how far the record went round, and what moved for it
    pub has: &'a dyn Fn(&str) -> bool, /// and what is so for everybody else, while its owner dresses it: a place that is only there to be filled is faint, so that nobody takes it for part of the page
    pub others: Option<&'a dyn Fn(&str) -> bool>, pub far: &'a dyn Fn(&str) -> f32, pub turn: f32, pub flow: &'a Flow,
    /// what became of each part, in the order of `parts`; empty when none was touched. Words of a part being pulled larger are not drawn anew for it: `held` is how large they were when it was taken
    pub shifts: &'a [Shift], pub held: Option<(usize, f32)>, /// what its owner put on it, drawn already: how high it lies, and the strokes
    pub things: &'a [(i32, Vec<Item>)], /// how wide its wallpaper is: under what the app has beside the page, too
    pub wall: f32, /// how long the page is with everything the app puts under it. 0: as long as it is
    pub long: f32, /// where it ends for somebody who only goes past
    pub seam: Option<&'a Seam>, pub behind: Option<Behind>, /// how a photo lies in its place, by the name of the place, and which letters words are set in
    pub fit: &'a BTreeMap<String, warren_page::Fit>, pub letters: &'a BTreeMap<String, String>,
}
/// Where a page that cannot be turned ends for whoever looks at it: what would have to be read or pressed does not begin below `y`. While the page is being opened (`op`, 0 to 1) it comes.
#[derive(Clone, Debug, Default)] pub struct Seam { pub y: f32, pub op: f32, gone: HashSet<usize>, pub things: HashSet<String> }
#[derive(Clone, Copy, PartialEq)] enum Is { /// has to be whole
    Read, /// may be cut, and is nothing without what it belongs to
    Bit, /// may be cut
    Picture }
#[derive(Clone, Copy)] enum Step { Draw(usize), Thing(usize) }
/// What is written on a page and what is left out of it make it longer or shorter: everything below moves, and the boxes
/// round it stretch, the way a browser would have done it.
#[derive(Clone, Debug, Default, PartialEq)] pub struct Flow(Vec<Fall>, f32, /// what is not there: its group, from, to, and between which sides
    Vec<(usize, [f32; 2], [f32; 2])>);
/// Everything of group `g` from `y` down to `to`, in the middle of `x`, is `d` lower.
#[derive(Clone, Copy, Debug, PartialEq)] struct Fall { g: usize, y: f32, to: f32, x: [f32; 2], d: f32, of: Of }
/// What makes it so: words, words in a column that ends higher than the one beside it, columns that end at `y`; or it is only the foot
/// of a box in such a shorter column, which reaches down to where the longest one ends.
#[derive(Clone, Copy, Debug, PartialEq)] enum Of { Words, Short, Band, Foot }
impl Flow {
    /// How far down something of group `g` that starts (or ends) at `y`, `w` wide in the middle of `x`, has moved.
    pub fn by(&self, g: usize, x: f32, w: f32, y: f32) -> f32 { self.sum(g, x, w, y, false) }
    /// `foot`: it ends there.
    fn sum(&self, g: usize, x: f32, w: f32, y: f32, foot: bool) -> f32 { let near = if foot { 0.6 } else { -0.6 }; self.0.iter().filter(|f| f.g == g && match f.of { Of::Words => y >= f.y - 0.6 && y < f.to + near, Of::Short => y >= f.y - 0.6 && y < f.to - 0.6, Of::Band => y >= f.y + near && y < f.to + near, Of::Foot => foot && (y - f.y).abs() <= 0.6 } && x >= f.x[0] && x <= f.x[1] && w <= f.x[1] - f.x[0] + 24.0).map(|f| f.d).sum() }
    /// Where a rect of the page lies after that. Only a box stretches; a picture keeps its shape.
    pub fn at(&self, g: usize, [x, y, w, h]: Rect, stretch: bool) -> Rect { if self.0.is_empty() { return [x, y, w, h]; } let m = x + w / 2.0; let a = self.by(g, m, w, y); let b = if stretch { self.sum(g, m, w, y + h, true) } else { a }; /* a line under something goes with its end */ if stretch && h < 4.0 { return [x, y + b, w, h]; } [x, y + a, w, (h + b - a).max(0.0)] }
    /// How much longer the page is: it ends where its last part ends.
    pub fn end(&self) -> f32 { self.1 }
    /// What is not there of this box: from where to where, counted from its top.
    fn gone(&self, g: usize, [x, y, w, h]: Rect) -> Vec<[f32; 2]> {
        let mut v: Vec<[f32; 2]> = self.2.iter().filter(|(o, _, s)| *o == g && x + w / 2.0 >= s[0] && x + w / 2.0 <= s[1]).map(|(_, [a, b], _)| [(a - y).clamp(0.0, h), (b - y).clamp(0.0, h)]).filter(|r| r[1] - r[0] > 0.5).collect(); v.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut o: Vec<[f32; 2]> = vec![]; for r in v { match o.last_mut().filter(|l| l[1] >= r[0]) { Some(l) => l[1] = l[1].max(r[1]), None => o.push(r) } } o
    }
    /// Something `y` under the middle of this box, and how high the box is, without what is not there; so that it stays beside what it lay beside.
    pub fn closed(&self, g: usize, at: Rect, y: f32) -> (f32, f32) {
        let (h, v) = (at[3], self.gone(g, at)); let now = h - v.iter().map(|r| r[1] - r[0]).sum::<f32>(); if y.abs() * 2.0 > h { return (y.signum() * (y.abs() - (h - now) / 2.0), now); }
        let u = y + h / 2.0; (u - v.iter().map(|r| (u - r[0]).clamp(0.0, r[1] - r[0])).sum::<f32>() - now / 2.0, now)
    }
    /// The other way round, for what a hand puts there. It never comes to lie on what is not there.
    pub fn opened(&self, g: usize, at: Rect, y: f32) -> f32 {
        let (h, v) = (at[3], self.gone(g, at)); let now = h - v.iter().map(|r| r[1] - r[0]).sum::<f32>(); if y.abs() * 2.0 > now { return y.signum() * (y.abs() + (h - now) / 2.0); }
        let mut u = y + now / 2.0; for r in v { if u >= r[0] { u += r[1] - r[0]; } } u - h / 2.0
    }
}
/// From this width on a window is a desk, whatever year it shows.
pub const DESK: f32 = 1200.0;
impl Board {
    /// What `eras/compile.js` makes of a page, as it lies in `eras/*.json`.
    pub fn read(t: &str) -> serde_json::Result<Board> { let mut b: Board = serde_json::from_str(t)?; b.from = if b.finest().is_some_and(|(s, _)| s < 12.0) { b.reach.max(DESK) } else { b.reach }; b.run_on(); b.base = b.bottom(); Ok(b) }
    /// What a year has behind everything from the top of its page to the end of it (a curtain, a grid, the edge of its paper) goes on for as long as a page turns out to be: more is written on it than there was, or albums stand under it. (One large picture does not begin again: what is at the foot of such a page, `Base::feet`, goes down with its end)
    fn run_on(&mut self) { let end = if self.w > 1000.0 { self.h.min(self.tall) } else { self.h }; for d in &mut self.draw { if d.g == 0 && d.p == 0 && d.on.is_none() && d.at.is_some_and(|r| r[1] <= 0.0 && r[1] + r[3] >= end - 1.0 && match &d.what { What::Tile { z, .. } => z[1] < r[3] - 1.0, What::Box { .. } => true, _ => false }) { d.high = 1; } } }
    /// From where to where a page is free between what hangs down its two sides.
    pub fn between(&self) -> [f32; 2] { let sides = self.draw.iter().filter(|d| d.g == 0 && d.p == 0 && d.high == 1 && matches!(d.what, What::Tile { .. })).filter_map(|d| d.at).filter(|r| r[2] < self.w * 0.25); sides.fold([0.0, self.w], |b, r| if r[0] + r[2] / 2.0 < self.w / 2.0 { [b[0].max(r[0] + r[2]), b[1]] } else { [b[0], b[1].min(r[0])] }) }
    fn bottom(&self) -> Base {
        // (`high`: as long as the page, whatever that is)
        let glass = |d: &Draw| matches!(&d.what, What::Box { c, ring, .. } if *ring == 0.0 && c[3] > 0.6 && c[3] <= 0.85) && d.p + d.g > 0 && d.at.is_some_and(|r| r[2] > 180.0);
        let solid = |d: &Draw| glass(d) || match &d.what { What::Box { c, ring, .. } => *ring == 0.0 && c[3] > 0.85, What::Ramp { .. } => true, /* (what is cut out can be seen through) */ What::Tile { a, .. } | What::Art { a, .. } => self.art.get(*a).is_some_and(|a| a.0.ends_with(".jpg")), What::Word { .. } | What::Fade { .. } | What::Glow { .. } => false } && d.op.is_none_or(|o| o > 0.85) && d.beat.is_none();
        let sheet = |d: &Draw| d.g == 0 && d.p == 0 && d.on.is_none() && matches!(d.what, What::Box { .. }) && solid(d) && d.at.is_some_and(|r| r[2] > self.w * 0.5 && (d.high == 1 || r[3] > self.h * 0.6)); let sheets: Vec<usize> = (0..self.draw.len()).filter(|n| sheet(&self.draw[*n])).collect();
        let wide = sheets.iter().filter_map(|n| self.draw[*n].at).map(|r| r[2]).fold(self.w, f32::min); let skies: HashSet<usize> = (0..self.draw.len()).filter(|n| { let d = &self.draw[*n]; !self.talks(d.g) && d.p == 0 && d.on.is_none() && matches!(d.what, What::Tile { .. } | What::Art { id: None, .. }) && d.at.is_some_and(|r| r[2] > wide * 0.6 && r[3] > 200.0 && (r[1] < 120.0 || r[1] + r[3] >= self.h - 4.0)) }).collect();
        // (a picture as wide as the window is the year's wall wherever it stands, and what the light of a room does to its wall goes with that)
        let skies: HashSet<usize> = skies.into_iter().chain((0..self.draw.len()).filter(|n| { let d = &self.draw[*n]; d.g == 0 && d.p == 0 && d.at.is_some_and(|r| r[2] >= self.w - 1.0 && r[3] > 200.0) && match d.on.as_deref() { None => matches!(d.what, What::Tile { .. }), Some(o) => o.starts_with("lamp:") } })).collect();
        // (and where the ground's own colour closes over something: there is no such ground then)
        let skies: HashSet<usize> = skies.into_iter().chain((0..self.draw.len()).filter(|n| matches!((&self.draw[*n].what, self.ground.c), (What::Fade { c, al, .. }, Some(g)) if al[0].max(al[1]) > 0.99 && (0..3).all(|k| (c[k] - g[k]).abs() < 0.02)))).collect();
        let low: Vec<(usize, f32)> = skies.iter().filter_map(|n| self.draw[*n].at.map(|r| (*n, r))).filter(|(n, r)| !matches!(self.draw[*n].what, What::Fade { .. }) && self.draw[*n].on.is_none() && r[1] > 120.0 && r[1] + r[3] >= self.h - 4.0).map(|(n, r)| (n, r[1])).collect(); let feet: HashSet<usize> = low.iter().map(|l| l.0).chain(skies.iter().copied().filter(|n| matches!(self.draw[*n].what, What::Fade { .. }) && self.draw[*n].at.is_some_and(|r| low.iter().any(|l| (r[1] + r[3] - l.1).abs() < 4.0)))).collect();
        // (of what floats over that, every second one goes along: so there is something in between, too)
        let from = feet.iter().filter_map(|n| self.draw[*n].at).map(|r| r[1]).fold(f32::MAX, f32::min); let afloat = (0..self.draw.len()).filter(|n| { let d = &self.draw[*n]; d.g == 0 && d.p == 0 && d.on.is_none() && matches!(d.what, What::Tile { .. } | What::Art { id: None, .. }) && d.at.is_some_and(|r| r[1] >= from && r[2] < 100.0 && r[3] < 100.0) }); let feet: HashSet<usize> = feet.iter().copied().chain(afloat.step_by(2)).collect();
        let cloth = self.ground.a.and_then(|a| self.art.get(a)).map(|a| a.0.as_str()); let holes: Vec<usize> = (0..self.draw.len()).filter(|n| !skies.contains(n)).filter(|n| { let d = &self.draw[*n]; d.g == 0 && d.p == 0 && d.on.is_none() && matches!(&d.what, What::Tile { a, .. } if cloth.is_some() && self.art.get(*a).map(|a| a.0.as_str()) == cloth) }).collect();
        let cut = |p: [f32; 2]| holes.iter().filter_map(|n| self.draw[*n].at).any(|r| p[0] > r[0] && p[0] < r[0] + r[2] && p[1] > r[1] && p[1] < r[1] + r[3]);
        let mut b = Base { span: [f32::MAX, f32::MIN], ..Base::default() }; let mut see = |n: usize, p: [f32; 2], x: [f32; 2], s: &Style| { let (g, part) = (self.draw[n].g, self.draw[n].p);
            // (letters cut from something, those with an edge of their own, and those on a plate as wide as they are, are read on anything. A shadow on one side is no edge)
            if s.cloth.is_some() || s.plate.is_some_and(|p| p.0[3] > 0.5) || s.under.iter().filter(|u| { let g = |c: Rgba| c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11; (g(u.2) - g(s.c)).abs() > 0.4 }).count() > 1 { return; }
            let under = (0..n).rev().filter(|k| !skies.contains(k) && !holes.contains(k)).find(|k| { let d = &self.draw[*k]; d.g == g && solid(d) && d.at.is_some_and(|r| p[0] > r[0] && p[0] < r[0] + r[2] && p[1] > r[1] && (d.high == 1 || p[1] < r[1] + r[3])) && d.clip.is_none_or(|c| p[0] > c[0] && p[0] < c[2] && p[1] > c[1] && p[1] < c[3]) }); let ink = ([s.c[0], s.c[1], s.c[2]], s.s);
            match under.filter(|k| !(sheets.contains(k) && cut(p))) { None => { b.span = [b.span[0].min(x[0]), b.span[1].max(x[1])]; if !b.bare.contains(&ink) { b.bare.push(ink); }
                    // (what belongs to nothing stands with what is close to it)
                    let near = |w: &usize| matches!(&self.draw[*w].what, What::Word { x: a, y: b, w, style, .. } if (b - p[1]).abs() < style.s * 1.5 + 14.0 && *a < x[1] + 16.0 && a + w > x[0] - 16.0); if let Some(o) = b.slips.iter_mut().find(|o| o.0 == g && o.1 == part && (part > 0 || o.2.iter().any(near))) { o.2.push(n); } else { b.slips.push((g, part, vec![n])); } } Some(k) if sheets.contains(&k) => if !b.on.contains(&ink) { b.on.push(ink); }, _ => {} }
        };
        // (what moves by itself moves on a tile of its own, and most of the time it is not there)
        for (n, d) in self.draw.iter().enumerate().filter(|(_, d)| !self.talks(d.g) && d.live.is_none()) { if let What::Word { x, y, w, style, .. } = &d.what { see(n, [x + w / 2.0, y - style.s * 0.35], [*x, x + w], style); } }
        b.glass = (0..self.draw.len()).filter(|n| glass(&self.draw[*n])).collect(); (b.sheets, b.skies, b.holes, b.feet) = (sheets, skies, holes, feet); b
    }
    /// The smallest letters somebody has to read on the page itself, and which. Badges of eight-pixel capitals are pictures.
    pub fn finest(&self) -> Option<(f32, &str)> { self.draw.iter().filter(|d| d.g == 0).filter_map(|d| if let What::Word { t, style, .. } = &d.what { (t.chars().any(char::is_alphabetic) && !style.f.starts_with("silk")).then_some((style.s, t.as_str())) } else { None }).min_by(|a, b| a.0.total_cmp(&b.0)) }
    /// Where group `g` lies now, compared with where it was drawn.
    pub fn off(&self, g: usize, [w, h]: [f32; 2], scroll: f32, moved: &[[f32; 2]]) -> [f32; 2] {
        // a page made for a phone stands in the middle of a wider window
        match g.checked_sub(1).and_then(|i| Some((self.groups.get(i)?, moved.get(i).copied().unwrap_or_default()))) { None => [if self.w < 1000.0 { ((w - self.w) / 2.0).round() } else { 0.0 }, -scroll], Some((p, m)) => [(w - self.w) * p.ax + m[0], (h - self.tall) * p.ay + m[1]] }
    }
    /// What moves on this page, with these words on it and this much of it there.
    /// `lies`: what somebody put on it, its middle and how far it reaches up and down. A place where nothing is yet keeps as much room as what lies there needs, or a button that hangs into it by its edge (something large lies over what it likes), so that it does not come to lie on what is next.
    pub fn flow(&self, ty: &mut crate::text::Type, words: &BTreeMap<String, String>, letters: &BTreeMap<String, String>, has: &dyn Fn(&str) -> bool, lies: &[(usize, [f32; 2], f32)]) -> Flow {
        let (mut f, mut feet, mut gone) = (vec![], vec![], vec![]); let mut cols: Vec<Vec<f32>> = self.bands.iter().map(|b| vec![0.0; b.ends.len()]).collect();
        let mut fall = |g: usize, y: f32, x: [f32; 2], d: f32, of: Option<[usize; 2]>, band: bool, cols: &mut Vec<Vec<f32>>| {
            if let Some([b, c]) = of { cols[b][c] += d; } let short = of.is_some_and(|[b, c]| self.bands[b].ends[c] < self.bands[b].y - 1.0);
            f.push(Fall { g, y, to: of.map_or(f32::INFINITY, |o| self.bands[o[0]].y), x, d, of: if band { Of::Band } else if short { Of::Short } else { Of::Words } });
        };
        for k in &self.folds { if !holds(&k.on, has) && holds(&k.up, has) { let mut at = k.y - k.h;
            let mut room: Vec<[f32; 2]> = lies.iter().filter(|(g, c, _)| !self.row(&k.on) && *g == k.g && c[0] > k.x[0] && c[0] < k.x[1]).filter(|(_, c, h)| { let h = if *h < 24.0 { *h } else { 0.0 }; c[1] + h > at + 1.0 && c[1] - h < k.y - 1.0 }).map(|(_, c, h)| [(c[1] - h - 8.0).max(at), (c[1] + h + 8.0).min(k.y)]).collect(); room.sort_by(|a, b| a[0].total_cmp(&b[0])); room.push([k.y; 2]);
            for r in room { if r[0] - at > 12.0 { gone.push((k.g, [at, r[0]], k.x)); fall(k.g, r[0], k.x, at - r[0], k.of, false, &mut cols); } at = at.max(r[1]); }
        } }
        for k in &self.words {
            let (Some(x), Some(new)) = (k.col, words.get(&k.id)) else { continue }; if !holds(&k.on, has) { continue; }
            let lines = |ty: &mut crate::text::Type, t: &str, s: &Style| { let l = k.snug(ty, t, &s.f, Look { side: side(k.side), lead: k.lead / s.s, max: k.w, ..look(s) }); (ty.measure(t, Some(&s.f), l).1 / (l.size * l.lead)).round() };
            // (the cell of a table is higher than what is written in it, so the height alone counts a line too many)
            let was = lines(ty, &k.text, &k.style).min((k.at[3] / k.lead).round()).max(1.0); let is = if new.is_empty() { 0.0 } else { lines(ty, new, &k.set(letters)).min(k.most.unwrap_or(MOST) as f32) };
            if is != was { fall(k.g, k.at[1] + k.at[3], x, (is - was) * k.lead, k.of, false, &mut cols); }
        }
        for (n, b) in self.bands.iter().enumerate() {
            let most = |v: &mut dyn Iterator<Item = f32>| v.fold(f32::MIN, f32::max); let was = most(&mut b.ends.iter().copied()); let is = most(&mut b.ends.iter().zip(&cols[n]).map(|(e, d)| e + d));
            // room that was left under the longest is used up first, and a page is never shorter than the window it was made for
            let over = most(&mut b.ends.iter().zip(&cols[n]).map(|(e, d)| e + d - e.max(b.y))); let mut d = if over > 0.0 { over } else { (is - was).min(0.0) }; if b.of.is_none() { d = d.max((self.tall - self.h).min(0.0)); } if d == 0.0 { continue; }
            fall(0, b.y, b.x, d, b.of, true, &mut cols); feet.extend(b.sides.iter().zip(&b.ends).filter(|(_, e)| **e < b.y - 1.0).map(|(x, _)| Fall { g: 0, y: b.y, to: b.y, x: *x, d, of: Of::Foot }));
        }
        f.extend(feet); let mut flow = Flow(f, 0.0, gone); if flow.0.is_empty() { return flow; }
        // (what reaches from the top to the bottom of the page is as long as the page, whatever that is, and so are the lines of its paper)
        let low = |flow: &Flow, all: bool| { let on = |c: &Option<String>| all || holds(c, has); let ends = |x: f32, w: f32, y: f32| y + if all { 0.0 } else { flow.sum(0, x + w / 2.0, w, y, true) };
            self.draw.iter().filter(|d| d.g == 0 && d.high == 0 && on(&d.on)).filter_map(|d| match (&d.what, d.at) { (What::Word { x, y, w, .. }, _) => Some(ends(*x, *w, *y)), (_, Some(r)) if r[3] < self.h * 0.9 && !(r[3] < 2.0 && r[2] > self.w * 0.9) => Some(ends(r[0], r[2], r[1] + r[3])), _ => None }).chain(self.words.iter().filter(|k| k.g == 0 && k.col.is_some() && on(&k.on)).map(|k| ends(k.at[0], k.at[2], k.at[1] + k.at[3]))).fold(0.0, f32::max) };
        flow.1 = (low(&flow, false) - low(&flow, true)).max((self.tall - self.h).min(0.0)); flow
    }
    pub fn draw(&self, pen: &mut Pen, v: &View) {
        let (op, clip) = (pen.op, pen.clip);
        let turn = |c: Rgba, hue: f32| if hue == 0.0 { c } else { let [r, g, b] = turned([c[0], c[1], c[2]], hue); [r, g, b, c[3]] };
        let wall = v.wall.max(v.w); let see = [clip[0].max(-1.0), clip[1].max(-1.0), clip[2].min(wall + 1.0), clip[3].min(v.h + 1.0)];
        pen.clip = see;
        if let Some(b) = &v.behind { self.behind(pen, v, b, wall); } else { if let Some(c) = self.ground.c { pen.flat([0.0, 0.0, wall, v.h], turn(c, v.hue), 0.0, 0, 0.0, None); }
        if let Some(a) = self.ground.a.and_then(|i| self.art.get(i)) { pen.tile([0.0, 0.0, wall, v.h], (v.pic)(&a.0, None).0, if self.ground.z[0] > 0.0 { [self.ground.z[0], self.ground.z[1], 0.0, -v.scroll] } else { [a.1, a.2, 0.0, -v.scroll] }, 0.0, false, v.hue, None); } }
        let mut told: Vec<usize> = vec![];
        for step in self.order(v) {
            let n = match step { Step::Draw(n) => n, Step::Thing(k) => { pen.items.extend_from_slice(&v.things[k].1); continue } }; let d = &self.draw[n];
            let sheet = v.behind.filter(|_| self.base.sheets.contains(&n)).map_or(1.0, |b| b.sheet); if v.behind.is_some() && (self.base.skies.contains(&n) || self.base.holes.contains(&n)) { continue; }
            if v.cast.is_some_and(|c| c.hide.contains(&n) && !c.none.contains_key(&n)) || !holds(&d.on, v.has) { continue; }
            let chat = self.talks(d.g); let gone = v.seam.filter(|s| s.gone.contains(&n)).map_or(1.0, |s| s.op); if gone < 0.01 { continue; }
            if (v.alone && chat) || (d.g > 0 && (v.has)(&format!("shut:{}", d.g - 1))) { continue; }
            // the messenger came with the computer: a page's colours stop at its window
            let hue = if chat && d.g.checked_sub(1).is_none_or(|g| self.groups[g].lit == 0) { 0.0 } else { v.hue }; let dye = |c: Rgba| turn(c, hue);
            if d.own == 1 && (v.pic)("", Some("me")).1 { continue; }
            if d.beat.is_some_and(|(s, on)| (v.time / s) as u32 % 2 != u32::from(on)) { continue; }
            let [cx, cy] = self.off(d.g, [v.w, v.h], v.scroll, v.moved); let flow = v.flow; let (ox, oy) = (cx, cy - self.up(d.live, v));
            let mut at = flow.at(d.g, d.at.unwrap_or_default(), matches!(d.what, What::Box { .. } | What::Ramp { .. } | What::Tile { .. } | What::Fade { .. } | What::Glow { .. }));
            // what sticks out above the box that cuts it off goes with the box
            if let (Some(a), Some(c)) = (d.at, d.clip.filter(|c| d.at.is_some_and(|a| a[1] < c[1] && a[1] + a[3] > c[1]))) { at[1] = a[1] + flow.by(d.g, (c[0] + c[2]) / 2.0, c[2] - c[0], c[1]); }
            let down = at[1] - d.at.map_or(0.0, |a| a[1]); at[0] += ox; at[1] += oy;
            if d.wide == 1 { (at[0], at[2]) = (0.0, wall); }
            if self.base.feet.contains(&n) { at[1] += (v.long.max(v.h + v.scroll) - self.h - flow.end()).max(0.0); }
            // a page without a wallpaper has nothing to show over its first line: that line goes on up instead
            let mut taller = 0.0; if self.is_sky(d) && at[1] > 0.0 && v.scroll < 0.0 { taller = at[1]; (at[1], at[3]) = (0.0, at[3] + taller); }
            let mut rise = 0.0; if self.crowns(d) && at[1] > 0.0 && v.scroll < 0.0 { rise = at[1]; (at[1], at[3]) = (0.0, at[3] + rise); }
            if d.high == 1 { at[3] = if d.g == 0 { (self.h + flow.end()).max(v.h + v.scroll) - v.scroll - at[1] } else { v.h - at[1] }.max(at[3].min(1.0)); }
            // a part that was moved is drawn where the year has it, sharp enough for the size it will have, and then goes its way
            let shift = d.p.checked_sub(1).and_then(|i| v.shifts.get(i)); let went = shift.filter(|s| !s.way.stays()).map(|s| Way { t: { let a = s.way.at([-cx, -cy]); [a[0] + cx, a[1] + cy] }, ..s.way });
            if went.is_none() && d.at.is_some() && (at[1] > v.h + 60.0 || at[1] + at[3] < -60.0) && d.spin.is_none() { continue; }
            let asks = matches!(&d.what, What::Word { id: Some(id), .. } if v.asks.contains(id.as_str())); let faint = if !asks && v.others.is_some_and(|o| !holds(&d.on, o)) { FAINT } else { 1.0 };
            pen.op = op * gone * d.op.unwrap_or(1.0) * shift.map_or(1.0, |s| s.op) * faint * sheet; let (first, px, all) = (pen.items.len(), pen.kit.px, see); let see = if went.is_some() { NOCLIP } else { see };
            if let Some(w) = &went { pen.kit.px = px * match v.held { Some((p, s)) if p == d.p => s, _ => w.s }; }
            let end = Carried { first, told: pen.told(), px, went, see: all };
            pen.clip = d.clip.map_or(see, |c| { let r = Board::cut_to(d, c, flow); [see[0].max(c[0] + cx), see[1].max(r[1] + cy), see[2].min(c[2] + cx), see[3].min(r[1] + r[3] + cy)] });
            if let Some((a, b, what)) = &d.far { pen.clip[2] = pen.clip[2].min(a + (b - a) * (v.far)(what).clamp(0.0, 1.0) + ox); }
            if pen.clip[0] >= pen.clip[2] || pen.clip[1] >= pen.clip[3] { end.go(pen, self.px); continue; }
            let spin = if let Some((x, y, k)) = d.hand { let (h, m) = (v.clock.0 as f32, v.clock.1 as f32); Some([x + ox, y + oy + down, std::f32::consts::TAU * if k == 0 { (h % 12.0 + m / 60.0) / 12.0 } else { m / 60.0 }]) } else if d.turn == 1 { Some([at[0] + at[2] / 2.0, at[1] + at[3] / 2.0, v.turn]) } else { d.spin.map(|s| [s[0] + ox, s[1] + oy + down, s[2]]) };
            match &d.what {
                What::Box { c, .. } if v.behind.is_some() && !self.base.holes.is_empty() && self.base.sheets.contains(&n) => { let holes = self.base.holes.iter().filter_map(|k| self.draw[*k].at).map(|r| { let r = flow.at(0, r, true); [r[0] + ox, r[1] + oy, r[2], r[3]] }); for r in without(at, holes) { pen.flat(r, dye(*c), 0.0, 0, 0.0, None); } }
                What::Box { c, r, sq, ring } => pen.flat(at, dye(if v.behind.is_some() && self.base.glass.contains(&n) { [c[0], c[1], c[2], 0.9] } else { *c }), *r, *sq, *ring, spin),
                What::Ramp { cs, ps, d, r, sq } => pen.ramp_in(at, if hue == 0.0 { *cs } else { cs.map(|c| turned(c, hue)) }, *ps, *d, *r, *sq, spin),
                What::Fade { c, al, ps, d, r } => { let [r1, g, b, _] = dye([c[0], c[1], c[2], 1.0]); pen.fade(at, [r1, g, b], *al, *ps, *d, *r) }
                What::Glow { c, r, out } => pen.glow(at, dye(*c), *r, *out),
                What::Tile { a, z, r, soft: 1, .. } => pen.sheet(at, (v.pic)(&self.art[*a].0, None).0, [z[0], z[1] + taller, z[2], z[3] + rise], *r, hue, spin),
                What::Tile { a, z, r, flip, .. } => { let art = &self.art[*a]; let n = art.3.max(1); pen.reel(at, (v.pic)(&art.0, None).0, [z[0], z[1], z[2], z[3] + rise], *r, *flip == 2, hue, spin, [n as f32, if n > 1 { ((v.time * art.4) as u32 % n) as f32 } else { 0.0 }]) }
                What::Art { r, under, .. } if let Some((t, ask)) = v.cast.and_then(|c| c.none.get(&n)) => { if !under.is_empty() { let o = [at[0], at[1]]; at = self.hung(d, under, 0.85); (at[0], at[1]) = (at[0] + o[0] - d.at.map_or(0.0, |a| a[0]), at[1] + o[1] - d.at.map_or(0.0, |a| a[1])); self.as_print(pen, at, under, &dye); } else if let (Some(a), Some(c)) = (d.at, d.clip) {
                    // (of a photo that is cut to a strip only the strip is there to be seen: what stands for it stands in that, and is not cut itself)
                    let (dx, dy) = (at[0] - a[0], at[1] - a[1]); let (x, y) = (at[0].max(c[0] + dx), at[1].max(c[1] + dy)); at = [x, y, (at[0] + at[2]).min(c[2] + dx) - x, (at[1] + at[3]).min(c[3] + dy) - y];
                } if (at[2] > 60.0 || !ask) && at[2] > 0.0 && at[3] > 0.0 { self.none(pen, at, *r, t, *ask, &dye); } }
                What::Art { a, uv, r, fx, tint, flip, fit, id, under } => {
                    let art = &self.art[*a]; let (pic, new) = v.cast.and_then(|c| c.pic.get(&n)).map_or_else(|| (v.pic)(&art.0, id.as_deref()), |p| (*p, true));
                    let [sat, con, bri] = fx.unwrap_or([1.0; 3]); let fix = Fix { sat, con, bri, tint: tint.map_or([1.0; 4], dye) };
                    let print = new && !under.is_empty(); if print { let (o, a) = ([at[0], at[1]], d.at.unwrap_or_default()); at = self.hung(d, under, (pen.ratio)(pic)); (at[0], at[1]) = (at[0] + o[0] - a[0], at[1] + o[1] - a[1]); self.as_print(pen, at, under, &dye); }
                    let mut uv = if let Some(f) = id.as_deref().filter(|_| new).and_then(|i| v.fit.get(i)) { f.piece((pen.ratio)(pic), at[2] / at[3].max(1.0)) } else if new || *fit == 1 { pen.crop(pic, at[2] / 2.0, at[3] / 2.0) } else {
                        let u = uv.unwrap_or([0.0, 0.0, 1.0, 1.0]); let n = art.3.max(1);
                        let f = if n > 1 { (v.time * art.4) as u32 % n } else { 0 }; [u[0], (u[1] + f as f32) / n as f32, u[2], u[3] / n as f32]
                    };
                    if *flip == 1 { uv[0] += uv[2]; uv[2] = -uv[2]; }
                    for (x, y, c) in under.iter().filter(|_| !print) { pen.art([at[0] + x, at[1] + y, at[2], at[3]], pic, Some(uv), *r, fix, Some(dye(*c)), spin); }
                    pen.art(at, pic, Some(uv), *r, fix, None, spin);
                }
                What::Word { t, x, y, w, id, clock, plus, style } => {
                    let fell = flow.by(d.g, x + w / 2.0, *w, y - style.s); let (oy, spin) = (oy + fell, spin.map(|s| [s[0], s[1] + fell, s[2]]));
                    if let Some((new, max, rows, side)) = v.cast.and_then(|c| c.say.get(&n)) {
                        let l = Look { max: *max, side: *side, ..look(style) }; let from = match side { Side::Left => 0.0, Side::Centre => (w - max) / 2.0, Side::Right => w - max }; let cut = pen.kit.ty.cut(new, Some(&style.f), l, *rows); self.line(pen, v, cut.as_deref().unwrap_or(new), x + ox + from, y + oy, *w, 0.0, style, &dye, [ox, oy], spin, l);
                        end.go(pen, self.px); continue;
                    }
                    if let Some((id, new)) = id.as_deref().and_then(|i| Some((i, v.words.get(i)?))) {
                        // the same thing may be said in two places: this line belongs to the one it stands in
                        let here = |k: &Words| *x > k.at[0] - 3.0 && *x < k.at[0] + k.at[2] + 3.0 && *y > k.at[1] - 3.0 && *y < k.at[1] + k.at[3] + style.s; let mine = |k: &Words| k.id == id && k.g == d.g && holds(&k.on, v.has);
                        if let Some(n) = self.words.iter().position(|k| mine(k) && here(k)).or_else(|| self.words.iter().position(mine)) && !told.contains(&n) { told.push(n); let op = pen.op; if v.asks.contains(id) { pen.op *= FAINT; } self.told(pen, v, &self.words[n], new, &dye); pen.op = op; }
                        end.go(pen, self.px); continue;
                    }
                    let now = if *clock == 1 { hour(((v.clock.0 as i32 + plus).rem_euclid(24) as u32, v.clock.1), t) } else { String::new() }; let t = if *clock == 1 { &now } else { t };
                    self.line(pen, v, t, x + ox, y + oy, *w, 0.0, style, &dye, [ox, oy], spin, look(style));
                }
            }
            end.go(pen, self.px);
        }
        (pen.op, pen.clip) = (op, clip);
    }
    /// Where what something is cut to lies now. What one line is cut to begins a little above it, in the row before, and that may be gone: it goes where the line goes.
    pub fn cut_to(d: &Draw, c: Rect, flow: &Flow) -> Rect {
        let at = [c[0], c[1], c[2] - c[0], c[3] - c[1]];
        match &d.what { What::Word { x, y, w, style, .. } if at[3] < style.s * 2.6 => [at[0], at[1] + flow.by(d.g, x + w / 2.0, *w, y - style.s), at[2], at[3]], _ => flow.at(d.g, at, true) }
    }
    /// The ground, when it is not the year's.
    fn behind(&self, pen: &mut Pen, v: &View, b: &Behind, wall: f32) {
        let paper = [b.paper[0], b.paper[1], b.paper[2], 1.0];
        match b.lies {
            Lies::Tiled(z) => { pen.flat([0.0, 0.0, wall, v.h], paper, 0.0, 0, 0.0, None); pen.tile([0.0, 0.0, wall, v.h], b.pic, [z[0], z[1], 0.0, -v.scroll], 0.0, false, v.hue, None); }
            // (of a whole page printed at once each window of it has the picture, every other one upside down, so that none begins)
            Lies::Whole => { pen.flat([0.0, 0.0, wall, v.h], paper, 0.0, 0, 0.0, None); let one = if v.h > wall * 2.6 { wall * 2.1 } else { v.h }; for n in 0..(v.h / one).ceil() as usize { let y = n as f32 * one; let mut uv = pen.crop(b.pic, wall / 2.0, one / 2.0); if n % 2 == 1 { uv = [uv[0], uv[1] + uv[3], uv[2], -uv[3]]; } pen.art([0.0, y, wall, one], b.pic, Some(uv), 0.0, Fix::default(), None, None); } }
            Lies::Open => {}
        }
        // (whoever has a remote turns down what they put there themselves, too)
        for (what, k) in [("lamp:half", 0.5), ("lamp:off", 0.88)] { if (v.has)(what) { pen.flat([0.0, 0.0, wall, v.h], [paper[0], paper[1], paper[2], k], 0.0, 0, 0.0, None); } }
        if b.veil <= 0.0 { return; }
        // so much paper that the picture would be gone: only the words get it, each on a slip of their own, and the picture is whole between them
        if b.veil > SLIP { for (g, p, words) in &self.base.slips { self.slip(pen, v, [paper[0], paper[1], paper[2], b.veil.max(0.9)], *g, *p, words); } return; }
        // words stand in a column with something seen at both sides of it, or all over
        let [x, to] = [(self.base.span[0] - 28.0).max(0.0), (self.base.span[1] + 28.0).min(wall)]; let col = if x > 60.0 && wall - to > 60.0 { [x, 0.0, to - x, v.h] } else { [0.0, 0.0, wall, v.h] }; pen.flat(col, [paper[0], paper[1], paper[2], b.veil], 0.0, 0, 0.0, None);
    }
    /// The paper under words that lie on nothing. It goes where they go, as long as they are, and is only there when one of them is.
    fn slip(&self, pen: &mut Pen, v: &View, paper: Rgba, g: usize, p: usize, words: &[usize]) {
        if g > 0 && (v.has)(&format!("shut:{}", g - 1)) { return; } let shift = p.checked_sub(1).and_then(|i| v.shifts.get(i)); if shift.is_some_and(|s| s.off || s.op < 0.01) { return; } let [ox, oy] = self.off(g, [v.w, v.h], v.scroll, v.moved); let mut all: Option<Rect> = None; let mut op = 0.0f32;
        for n in words { let d = &self.draw[*n]; let What::Word { x, y, w, id, style, .. } = &d.what else { continue }; if v.cast.is_some_and(|c| c.hide.contains(n)) || !holds(&d.on, v.has) { continue; } op = op.max(v.seam.filter(|s| s.gone.contains(n)).map_or(1.0, |s| s.op));
            let own = id.as_deref().filter(|i| v.words.contains_key(*i)).and_then(|i| /* (one year says the same number in two places) */ self.words.iter().filter(|k| k.id == i && k.g == g && holds(&k.on, v.has)).min_by_key(|k| ((k.at[0] - x).abs() + (k.at[1] - y).abs()) as i32)); let r = if let Some(k) = own { v.flow.at(g, k.at, true) } else { let wide = v.cast.and_then(|c| c.say.get(n)).map_or(*w, |s| w.max(s.1)); [x + (w - wide) / 2.0, y - style.s + v.flow.by(g, x + w / 2.0, *w, y - style.s), wide, style.s * 1.3] };
            all = Some(all.map_or(r, |a| { let (l, t) = (a[0].min(r[0]), a[1].min(r[1])); [l, t, (a[0] + a[2]).max(r[0] + r[2]) - l, (a[1] + a[3]).max(r[1] + r[3]) - t] })); }
        let Some([x, y, w, h]) = all else { return }; let (was, clip) = (pen.op, pen.clip); pen.op *= op * shift.map_or(1.0, |s| s.op); let went = shift.filter(|s| !s.way.stays()).map(|s| Way { t: { let a = s.way.at([-ox, -oy]); [a[0] + ox, a[1] + oy] }, ..s.way }); let end = Carried { first: pen.items.len(), told: pen.told(), px: pen.kit.px, went, see: clip }; if went.is_some() { pen.clip = NOCLIP; }
        pen.flat([x + ox - 12.0, y + oy - 9.0, w + 24.0, h + 18.0], paper, 0.0, 0, 0.0, None); end.go(pen, self.px); (pen.op, pen.clip) = (was, clip);
    }
    /// Where the year has somebody cut out, a photo of one's own hangs as a print: as high as it is itself, clear of whatever lies across the foot of that place.
    pub fn hung(&self, d: &Draw, under: &[(f32, f32, Rgba)], ratio: f32) -> Rect {
        let at = d.at.unwrap_or_default(); if under.is_empty() { return at; } let [x, y, w, h] = at;
        let foot = self.draw.iter().filter(|o| o.g == d.g && matches!(o.what, What::Tile { .. })).filter_map(|o| o.at).filter(|o| o[0] <= x && o[0] + o[2] >= x + w && o[1] > y + h * 0.4 && o[1] < y + h).map(|o| o[1]).fold(y + h, f32::min);
        let (rw, rh) = (w - EDGE * 2.0, foot - y - EDGE * 2.0); let ratio = ratio.clamp(0.75, 1.25); let (iw, ih) = if rw / rh > ratio { (rh * ratio, rh) } else { (rw, rw / ratio) }; [(x + (w - iw) / 2.0).round(), (y + EDGE + (rh - ih) * 0.22).round(), iw.round(), ih.round()]
    }
    /// Where a photo of somebody hangs in the place the year cut somebody else out for: it is not as high as that was.
    pub fn prints(&self, flow: &Flow, cast: Option<&Cast>, pic: &dyn Fn(&str, Option<&str>) -> (Pic, bool), ratio: &dyn Fn(Pic) -> f32) -> HashMap<usize, Rect> {
        self.draw.iter().enumerate().filter_map(|(n, d)| { let (What::Art { a, id, under, .. }, Some(at)) = (&d.what, d.at) else { return None }; if under.is_empty() { return None; }
            let k = if cast.is_some_and(|c| c.none.contains_key(&n)) { 0.85 } else { let (p, new) = cast.and_then(|c| c.pic.get(&n)).map_or_else(|| pic(&self.art[*a].0, id.as_deref()), |p| (*p, true)); if !new { return None; } ratio(p) };
            let (h, f) = (self.hung(d, under, k), flow.at(d.g, at, false)); Some((n, [h[0] + f[0] - at[0], h[1] + f[1] - at[1], h[2], h[3]])) }).collect()
    }
    /// What a picture is about is its upper part, as high as it is wide: a face, or the head of somebody cut out. Where a page cannot be turned and that
    /// would end a little under `foot`, the picture is made smaller from its upper edge until it does not, with what lies on it. (`op`: in the page, 1, it is as
    /// large as ever.) What would have to be less than `LEAST` of itself for that is not begun: `seam`. Gives back the parts that were made to fit.
    #[allow(clippy::too_many_arguments)]
    pub fn faces(&self, foot: f32, op: f32, flow: &Flow, ways: &mut Vec<Shift>, has: &dyn Fn(&str) -> bool, hide: &HashSet<usize>, prints: &HashMap<usize, Rect>) -> HashSet<usize> {
        const LEAST: f32 = 0.64; let mut done: HashSet<usize> = HashSet::new();
        for (n, d) in self.draw.iter().enumerate() {
            let (What::Art { .. }, Some(at)) = (&d.what, d.at) else { continue }; if d.p == 0 || d.g != 0 || d.high == 1 || d.wide == 1 || at[2].min(at[3]) < 100.0 || at[2] >= self.w * 0.95 || done.contains(&d.p) || hide.contains(&n) || !holds(&d.on, has) { continue; }
            // (what has words of its own is no picture, it is something to read)
            if self.draw.iter().any(|o| o.p == d.p && matches!(o.what, What::Word { .. })) { continue; } let was = ways.get(d.p - 1).copied().unwrap_or_default(); if was.off { continue; }
            let r = prints.get(&n).copied().unwrap_or_else(|| flow.at(0, at, false)); let part = &self.parts[d.p - 1]; let all = flow.at(0, part.at, true); let rim = if prints.contains_key(&n) { 10.0 } else { Some(all[1] + all[3] - r[1] - r[3]).filter(|k| (0.0..16.0).contains(k)).unwrap_or(0.0) } * was.way.s;
            let (c, h) = (was.way.at([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]), crate::settle::reach(r[2] * was.way.s, r[3] * was.way.s, was.way.r)); let (x, y, w, h) = (c[0] - h[0], c[1] - h[1], h[0] * 2.0, h[1] * 2.0);
            let high = if h > w + 1.0 { w } else { h + rim }; if y >= foot || y + high <= foot { continue; } let s = (foot - y) / high; if s < LEAST { continue; } let s = s + (1.0 - s) * op.clamp(0.0, 1.0);
            // it keeps to the side of the page it is on
            let from = [x + w * (x / (self.w - w).max(1.0)).clamp(0.0, 1.0), y]; let fit = Way { s, r: 0.0, t: [from[0] * (1.0 - s), from[1] * (1.0 - s)] };
            if ways.is_empty() { *ways = vec![Shift::default(); self.parts.len()]; }
            for k in 0..self.parts.len() { let mut o = k; let mut on = k + 1 == d.p; for _ in 0..4 { let Some(u) = self.parts[o].up.checked_sub(1).filter(|u| *u != o) else { break }; on |= u + 1 == d.p; o = u; } if on { ways[k].way = ways[k].way.then(&fit); done.insert(k + 1); } }
        }
        done
    }
    /// Does it stand at the very top of a page on plain ground, from which it goes on up? (A picture only where there is more of it over what is shown.)
    fn crowns(&self, d: &Draw) -> bool { let most = match d.what { What::Box { ring: 0.0, .. } | What::Ramp { .. } => 0.5, What::Tile { z, .. } if z[3] < 0.0 => 0.7, _ => 0.0 }; self.ground.a.is_none() && d.g == 0 && d.at.is_some_and(|r| r[1] <= 0.5 && r[3] < self.tall * most) }
    /// Is it one picture behind the top of a page, from side to side, of which there is no more than is shown? Where the page begins lower than it reaches it is made that much higher: under a phone's clock there is sky, and no edge of it.
    fn is_sky(&self, d: &Draw) -> bool { matches!(d.what, What::Tile { z, soft: 1, .. } if z[3] >= 0.0 && d.at.is_some_and(|r| r[0] <= 0.5 && r[2] >= self.w - 1.0 && r[1] <= 0.5 && r[3] > 200.0 && z[1] >= r[3] - 1.0)) && self.ground.a.is_none() && d.g == 0 }
    /// The colour at the top of such a page, and how far down it goes: a phone's clock stands on it.
    pub fn crown(&self) -> Option<(Rgba, f32)> { self.draw.iter().filter(|d| self.crowns(d)).filter_map(|d| match (&d.what, d.at) { (What::Box { c, .. }, Some(r)) if r[2] > self.w * 0.4 => Some((*c, r[3])), _ => None }).next() }
    /// A window of the year that keeps to the right side, next to the page: a player, the friends. Not what is as large as a wall or lies in a bar.
    pub fn beside(&self, g: usize) -> bool { let p = &self.groups[g]; p.ax >= 0.99 && self.stands_alone(g) }
    /// The first column of a page that stays while the rest goes by.
    pub fn column(&self, g: usize) -> bool { let p = &self.groups[g]; p.ax <= 0.01 && self.stands_alone(g) }
    /// From where to where the page itself goes, between what stands beside it.
    pub fn middle(&self) -> [f32; 2] { let own = self.parts.iter().filter(|p| p.g == 0); let c = own.fold([f32::MAX, 0.0f32], |c, p| [c[0].min(p.at[0].max(0.0)), c[1].max((p.at[0] + p.at[2]).min(self.w))]); if c[1] - c[0] < 200.0 { [0.0, self.w] } else { c } }
    /// How far down the bars of the year itself reach that lie along the top of the window, and how high the one along its foot is.
    pub fn bars(&self) -> [f32; 2] { let bar = |foot: bool| self.groups.iter().filter(|p| !p.chat && p.at[3] < 80.0 && if foot { p.ay >= 0.99 && p.at[2] > self.w * 0.8 } else { p.ay <= 0.01 && p.at[1] < 40.0 }).map(|p| if foot { self.tall - p.at[1] } else { p.at[1] + p.at[3] }).fold(0.0, f32::max); [bar(false), bar(true)] }
    fn stands_alone(&self, g: usize) -> bool { let p = &self.groups[g]; !p.chat && p.at[1] >= 40.0 && p.at[3] >= 40.0 && p.at[2] < self.w * 0.6 && p.at[3] < self.tall * 0.8 }
    /// Between `top` and `foot` a page is seen by somebody who cannot turn it. Where does it end, so that nothing they would read or press is there by half?
    /// `things`: what its owner put on it, by name, and whether that has to be read. It follows from what is on the page: no year says it.
    #[allow(clippy::too_many_arguments)]
    pub fn seam(&self, [top, foot]: [f32; 2], op: f32, flow: &Flow, shifts: &[Shift], has: &dyn Fn(&str) -> bool, hide: &HashSet<usize>, prints: &HashMap<usize, Rect>, fit: &HashSet<usize>, things: &[(String, Rect, bool)]) -> Seam {
        let room = foot - top; let went = |p: usize, r: Rect| went(shifts, p, r);
        let faces: HashSet<usize> = self.friends.iter().flat_map(|f| f.faces.iter().copied()).collect(); let mut said: HashMap<usize, Rect> = HashMap::new(); let mut all: Vec<(usize, Rect, Is)> = vec![];
        for (n, d) in self.draw.iter().enumerate() {
            if d.g != 0 || d.high == 1 || hide.contains(&n) || !holds(&d.on, has) { continue; }
            let (r, is) = match (&d.what, d.at) {
                (What::Word { x, y, w, id, style, .. }, _) => { let own = id.as_ref().and_then(|id| { let mine = |k: &&Words| k.id == *id && k.g == 0 && holds(&k.on, has); self.words.iter().filter(mine).find(|k| *x > k.at[0] - 3.0 && *x < k.at[0] + k.at[2] + 3.0 && *y > k.at[1] - 3.0 && *y < k.at[1] + k.at[3] + style.s).or_else(|| self.words.iter().find(mine)) }).map(|k| k.at); (flow.at(0, own.unwrap_or([*x, *y - style.s, *w, style.s * 1.3]), own.is_some()), Is::Read) }
                (What::Art { .. }, Some(r)) => (prints.get(&n).copied().unwrap_or_else(|| flow.at(0, r, false)), if faces.contains(&n) { Is::Read } else if r[2].min(r[3]) < 100.0 { Is::Bit } else { Is::Picture }),
                (_, Some(r)) => { let r = flow.at(0, r, true); (r, if r[3] > room * 0.5 { Is::Picture } else { Is::Read }) } _ => continue };
            let Some(r) = went(d.p, r) else { continue }; if is == Is::Read && d.p > 0 && matches!(d.what, What::Word { .. }) { said.entry(d.p).and_modify(|o| { let (a, b) = (o[1].min(r[1]), (o[1] + o[3]).max(r[1] + r[3])); (o[1], o[3]) = (a, b - a); }).or_insert(r); } all.push((n, r, is));
        }
        // (what is only the frame of a picture, or a line of it, is there when the picture is)
        let plain = |n: usize| matches!(self.draw[n].what, What::Box { .. } | What::Ramp { .. } | What::Tile { .. } | What::Fade { .. } | What::Glow { .. }); let art: Vec<(usize, Rect)> = all.iter().filter(|a| a.2 == Is::Picture && matches!(self.draw[a.0].what, What::Art { .. })).map(|a| (a.0, a.1)).collect();
        let frames: HashMap<usize, usize> = all.iter().filter(|(n, r, is)| *is == Is::Read && plain(*n) && r[2].max(r[3]) > 60.0).filter_map(|(n, r, _)| art.iter().find(|(_, p)| { let (w, h) = ((p[0] + p[2]).min(r[0] + r[2]) - p[0].max(r[0]), (p[1] + p[3]).min(r[1] + r[3]) - p[1].max(r[1])); (w > r[2] * 0.75 && h > r[3] * 0.75) || (r[2].min(r[3]) < 8.0 && r[0] > p[0] - 12.0 && r[1] > p[1] - 12.0 && r[0] + r[2] < p[0] + p[2] + 12.0 && r[1] + r[3] < p[1] + p[3] + 12.0) }).map(|p| (*n, p.0))).collect();
        for (n, _, is) in &mut all { if frames.contains_key(n) { *is = Is::Picture; } }
        // what is said in one part is said in one breath, unless that is a long one
        for (n, r, is) in &mut all { if *is == Is::Read && matches!(self.draw[*n].what, What::Word { .. }) && let Some(o) = said.get(&self.draw[*n].p).filter(|o| o[3] <= room * 0.5) { (r[1], r[3]) = (o[1], o[3]); } }
        let press = self.hits.iter().filter(|h| h.g == 0 && h.at[3] < room * 0.5 && holds(&h.on, has)).filter_map(|h| went(h.p, flow.at(0, h.at, true))); let whole: Vec<Rect> = all.iter().filter(|a| a.2 == Is::Read).map(|a| a.1).chain(press).chain(things.iter().filter(|t| t.2).map(|t| t.1)).filter(|r| r[3] > 0.5).collect();
        let mut y = foot; while let Some(r) = whole.iter().filter(|r| r[1] < y - 1.0 && r[1] + r[3] > y + 1.0).min_by(|a, b| a[1].total_cmp(&b[1])) { y = r[1]; } if y < top + room * 0.4 { y = foot; }
        let mid = |r: &Rect| r[1] + r[3] / 2.0; /* (a picture as wide as the page is its ground) */ /* (one that was made to fit is there all the while it grows back) */ let face = |n: usize, r: &Rect| matches!(self.draw[n].what, What::Art { .. }) && !fit.contains(&self.draw[n].p) && r[2] < self.w * 0.95 && r[1] + r[3].min(r[2]) > foot + 1.0; let mut gone: HashSet<usize> = all.iter().filter(|(n, r, is)| match is { Is::Read => r[1] >= y - 1.0, Is::Bit => mid(r) >= y, Is::Picture => r[1] >= foot - 36.0 || face(*n, r) }).map(|a| a.0).collect();
        // and what lies in a box that is not there
        let boxes: Vec<Rect> = all.iter().filter(|a| gone.contains(&a.0) && plain(a.0) && !frames.contains_key(&a.0)).map(|a| a.1).collect(); for (n, r, _) in &all { if boxes.iter().any(|b| b[3] > 24.0 && r[0] >= b[0] - 4.0 && r[1] >= b[1] - 4.0 && r[0] + r[2] <= b[0] + b[2] + 4.0 && r[1] + r[3] <= b[1] + b[3] + 4.0) { gone.insert(*n); } }
        for (n, art) in &frames { if gone.contains(art) { gone.insert(*n); } else { gone.remove(n); } }
        // nor does a box stand there with everything that was in it left out (its own rim is not in it; the innermost one first)
        let mut bare: Vec<Rect> = vec![]; for (n, r, _) in all.iter().rev().filter(|a| plain(a.0) && a.1[1] + a.1[3] > y) { let mut inside = all.iter().filter(|(k, q, _)| k > n && q[2].min(q[3]) > 3.0 && q[0] >= r[0] - 1.0 && q[1] >= r[1] - 1.0 && q[0] + q[2] <= r[0] + r[2] + 1.0 && q[1] + q[3] <= r[1] + r[3] + 1.0).peekable(); if inside.peek().is_some() && inside.all(|(k, ..)| gone.contains(k)) { gone.insert(*n); if frames.contains_key(n) { bare.push(*r); } } }
        // and the line that led from the picture to such a box, with the dot it began at, leads nowhere
        let near = |a: &Rect, b: &Rect| a[0] <= b[0] + b[2] + 3.0 && b[0] <= a[0] + a[2] + 3.0 && a[1] <= b[1] + b[3] + 3.0 && b[1] <= a[1] + a[3] + 3.0; let mut n = 0; while n < bare.len() { let b = bare[n]; for (k, r, _) in all.iter().filter(|a| plain(a.0) && a.1[2].min(a.1[3]) <= 10.0 && a.1[2].max(a.1[3]) < 200.0) { if near(r, &b) && gone.insert(*k) { bare.push(*r); } } n += 1; }
        Seam { y, op, gone, things: things.iter().filter(|(_, r, read)| if *read { r[1] >= y - 1.0 } else { mid(r) >= y }).map(|t| t.0.clone()).collect() }
    }
    /// What is read, pressed or looked at there, where it is now, and how bad it is to lie on it: something that comes later should not. And the photo of whose page it is, if that is seen.
    pub fn taken(&self, g: usize, flow: &Flow, shifts: &[Shift], has: &dyn Fn(&str) -> bool, hide: &HashSet<usize>, prints: &HashMap<usize, Rect>) -> (Vec<(Rect, f32)>, Option<Rect>) {
        let (mut v, mut me): (Vec<(Rect, f32)>, Option<Rect>) = (vec![], None); let ground = |r: &Rect| r[2] * r[3] > self.w * self.tall * 0.4;
        for (n, d) in self.draw.iter().enumerate().filter(|(n, d)| d.g == g && d.high == 0 && !hide.contains(n) && holds(&d.on, has)) { match (&d.what, d.at) {
            // (somebody's own words may fill all of the room they have, however long the year's were)
            (What::Word { x, y, w, id, style, .. }, _) => { let own = id.as_ref().and_then(|id| self.words.iter().find(|k| k.id == *id && k.g == g && holds(&k.on, has))).map(|k| k.at); if let Some(r) = went(shifts, d.p, flow.at(g, own.unwrap_or([*x, *y - style.s, *w, style.s * 1.3]), own.is_some())) { v.push((r, 1.0)); } }
            (What::Art { id, .. }, Some(r)) => { let r = prints.get(&n).copied().unwrap_or_else(|| flow.at(g, r, false)); let Some(r) = went(shifts, d.p, r) else { continue }; if me.is_none() && id.as_deref() == Some("me") && r[2].min(r[3]) > 90.0 { me = Some(r); } else if id.is_none() && me.is_some_and(|m| r[2] >= m[2] * 0.95 && r[1] >= m[1] - 1.0 && r[1] + r[3] <= m[1] + m[3] + 1.0) { /* the shade over that photo */ } else if !ground(&r) && r[2].min(r[3]) > 14.0 { v.push((r, 0.4)); } }
            _ => {} } }
        let on = |r: &Rect| me.is_some_and(|m| r[0] < m[0] + m[2] && m[0] < r[0] + r[2] && r[1] < m[1] + m[3] && m[1] < r[1] + r[3]);
        for h in self.hits.iter().filter(|h| h.g == g && h.at[3] < 260.0 && holds(&h.on, has)) { if let Some(r) = went(shifts, h.p, flow.at(g, h.at, true)) && !ground(&r) { if r[3] < 60.0 { v.push((r, 1.0)); } else if !on(&r) { v.push((r, 0.6)); } } }
        (v, me)
    }
    /// The paper of such a print: plain where the year cut its people out with a dark line, scalloped where it cut them out in white.
    fn as_print(&self, pen: &mut Pen, [x, y, w, h]: Rect, under: &[(f32, f32, Rgba)], dye: &dyn Fn(Rgba) -> Rgba) {
        let paper = [1.0; 4]; if let Some(u) = under.iter().find(|u| u.2[0] + u.2[1] + u.2[2] < 1.5) { pen.flat([x - 7.0, y - 7.0, w + 14.0, h + 14.0], dye(u.2), 0.0, 0, 0.0, None); pen.flat([x - 6.0, y - 6.0, w + 12.0, h + 12.0], paper, 0.0, 0, 0.0, None); return; }
        let (nx, ny) = ((w / 11.0).round().max(1.0), (h / 11.0).round().max(1.0)); let rim: Vec<[f32; 2]> = (0..=nx as usize).flat_map(|i| { let a = x - 3.0 + (w + 6.0) * i as f32 / nx; [[a, y - 3.0], [a, y + h + 3.0]] }).chain((1..ny as usize).flat_map(|i| { let b = y - 3.0 + (h + 6.0) * i as f32 / ny; [[x - 3.0, b], [x + w + 3.0, b]] })).collect();
        for (c, r) in [(dye([1.0, 0.45, 0.72, 1.0]), 7.0), (paper, 6.0)] { for p in &rim { pen.flat([p[0] - r, p[1] - r, r * 2.0, r * 2.0], c, r, 0, 0.0, None); } } pen.flat([x - 4.0, y - 4.0, w + 8.0, h + 8.0], paper, 0.0, 0, 0.0, None);
    }
    /// Where a photo will hang: a letter in the hand the name is written in, or a sign to hang one.
    fn none(&self, pen: &mut Pen, at: [f32; 4], r: f32, t: &str, ask: bool, dye: &dyn Fn(Rgba) -> Rgba) {
        let Some(k) = self.words.iter().find(|k| k.id == "title") else { return }; let ink = { let c = k.style.c; if c[0] + c[1] + c[2] < 0.05 { dye([0.086, 0.196, 0.29, 1.0]) } else { dye(c) } }; let [x, y, w, h] = at; let mid = [x + w / 2.0, y + h / 2.0]; let op = pen.op;
        let light = ink[0] * 0.3 + ink[1] * 0.6 + ink[2] * 0.1 > 0.5; pen.flat(at, if light { [0.08, 0.08, 0.09, 0.86] } else { [1.0, 1.0, 1.0, 0.8] }, r, 0, 0.0, None); pen.flat(at, [ink[0], ink[1], ink[2], 0.12], r, 0, 0.0, None); let s = if ask { (w * 0.085).clamp(11.0, 15.0) } else { h.min(w) * 0.5 }; let l = Look { size: s, max: w * 0.94, side: Side::Centre, bold: ask, ..Look::default() };
        // (a place too low for two lines has them beside each other)
        if ask && h < 64.0 { let l = Look { side: Side::Left, max: w - 40.0, ..l }; let [tw, th] = { let m = pen.kit.ty.measure(t, None, l); [m.0, m.1] }; let x = mid[0] - (tw + 24.0) / 2.0; let i = [ink[0], ink[1], ink[2]]; pen.icon([x + 9.0, mid[1]], crate::icons::ADD, 20.0, i, 1.0); pen.text(x + 24.0, mid[1] - th / 2.0, t, None, l, i, 1.0); }
        else if ask { pen.icon([mid[0], mid[1] - 14.0], crate::icons::ADD, 30.0, [ink[0], ink[1], ink[2]], 1.0); pen.text(mid[0], mid[1] + 6.0, t, None, l, [ink[0], ink[1], ink[2]], 1.0); }
        // (some of these letters are very wide: none goes over the edge of what the photo would be cut to)
        else { let wide = pen.kit.ty.measure(t, Some(&k.style.f), l).0; let l = Look { size: l.size * (w * 0.34 / wide.max(1.0)).min(1.0), ..l }; let tall = pen.kit.ty.measure(t, Some(&k.style.f), l).1; pen.op *= 0.8; pen.text(mid[0], mid[1] - tall / 2.0, t, Some(&k.style.f), l, [ink[0], ink[1], ink[2]], 1.0); } pen.op = op;
    }
    /// This page for `settle`: its parts, and what is in the way on it.
    pub fn size(&self) -> crate::settle::Size { crate::settle::Size { parts: self.parts.iter().map(|p| crate::settle::Bit { id: p.id.clone(), at: p.at, up: p.up, fixed: p.g != 0 }).collect(), sheet: self.sheet() } }
    /// What is not to be covered on this page, whoever looks at it: words, buttons, faces, and photos a little. Near ones of a part count as one.
    pub fn sheet(&self) -> crate::settle::Sheet {
        let of = |p: usize| p.checked_sub(1).map_or(String::new(), |p| self.parts[p].id.clone()); let mut v: Vec<(String, Rect, f32)> = vec![];
        // the page, and what stands still over it, but not the window for talking
        let ours = |g: usize| g == 0 || !self.talks(g) && self.parts.iter().any(|p| p.g == g);
        for w in self.words.iter().filter(|w| ours(w.g)) { v.push((of(w.p), [w.at[0], w.at[1], w.w.min(w.at[2]), w.at[3]], 1.0)); }
        // (what is written there once somebody has touched the light is not on the page as it stands)
        let later = |on: &Option<String>| on.as_deref().is_some_and(|o| o.split(' ').any(|w| w == "lamp" || w.starts_with("lamp:")));
        for d in self.draw.iter().filter(|d| ours(d.g) && !later(&d.on)) { match (&d.what, d.at) {
            (What::Word { id: None, x, y, w, style, .. }, _) if *w > 0.0 => v.push((of(d.p), [*x, y - style.s, *w, style.s * 1.25], 1.0)),
            // nobody knows where the face is in a photo of one's own, but it is seldom far from the upper middle. The corners are where one sticks things
            // (where the year has somebody cut out, one's own photo hangs as a print, higher or lower by its shape)
            (What::Art { id: Some(id), under, .. }, Some([x, y, w, h])) if w > 60.0 => { if !under.is_empty() && h > w * 1.9 { let (a, b) = (self.hung(d, under, 1.25), self.hung(d, under, 0.75)); let (top, foot) = (a[1].min(b[1]), (a[1] + a[3] * 0.7).max(b[1] + b[3] * 0.7)); v.push((of(d.p), [a[0] + a[2] * 0.17, top, a[2] * 0.66, foot - top], 1.0)); } let r = if h > w * 1.9 { [x + w * 0.22, y, w * 0.56, h * 0.32] } else { [x + w * 0.17, y + h * 0.08, w * 0.66, h * 0.62] }; v.push((of(d.p), r, if id == "me" { 1.0 } else { 0.8 })); }
            _ => {} } }
        // a heading is all of its bar, not only the words in it
        let bars: Vec<Rect> = self.draw.iter().filter(|d| ours(d.g)).filter_map(|d| match (&d.what, d.at) { (What::Box { c, ring, .. }, Some(r)) if c[3] > 0.4 && *ring == 0.0 => Some(r), (What::Tile { .. } | What::Ramp { .. }, Some(r)) => Some(r), _ => None }).filter(|r| r[3] > 14.0 && r[3] < 46.0 && r[2] > 60.0 && r[2] < 480.0).collect();
        for n in 0..v.len() { let r = v[n].1; let m = [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]; if let Some(b) = bars.iter().find(|b| m[0] > b[0] && m[0] < b[0] + b[2] && m[1] > b[1] && m[1] < b[1] + b[3] && r[3] < b[3] + 6.0 && r[0] > b[0] - 4.0) { let of = v[n].0.clone(); v.push((of, *b, 1.0)); } }
        // the faces of friends, whoever they are
        for x in self.friends.iter().flat_map(|f| &f.faces) { if let Some((d, r)) = self.draw.get(*x).filter(|d| ours(d.g)).and_then(|d| Some((d, d.at?))).filter(|(_, r)| r[2] > 24.0) { v.push((of(d.p), r, 1.0)); } }
        // the days of a month are written by the app
        if let Some(c) = self.cal.as_ref().filter(|c| ours(c.g)) { let r = [c.x, c.y, c.w * 7.0, c.h * 5.0]; let p = self.parts.iter().rposition(|p| p.g == c.g && r[0] >= p.at[0] - 4.0 && r[1] >= p.at[1] - 4.0 && r[0] + r[2] <= p.at[0] + p.at[2] + 4.0 && r[1] <= p.at[1] + p.at[3]).map_or(0, |p| p + 1); v.push((of(p), r, 1.0)); }
        // what only a visitor is offered: nobody else sees that there is room
        for f in self.folds.iter().filter(|f| ours(f.g) && self.row(&f.on)) { v.push(("".into(), [f.x[0], f.y - f.h, f.x[1] - f.x[0], f.h], 1.0)); }
        for h in self.hits.iter().filter(|h| ours(h.g) && !later(&h.on) && h.at[3] < 70.0 && h.at[2] < 400.0) { /* (what a key of the remote does is written on it) */ v.push((of(h.p), h.at, if h.act.as_deref().is_some_and(|a| a.starts_with("light:")) { 1.0 } else { 0.6 })); }
        let size = |r: &Rect| r[2] * r[3]; let both = |a: &Rect, b: &Rect| { let (x, y) = (a[0].min(b[0]), a[1].min(b[1])); [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y] };
        let mut full: Vec<(String, Rect, f32)> = vec![]; for mut n in v { while let Some(k) = full.iter().position(|o| o.0 == n.0 && (o.2 - n.2).abs() < 0.01 && size(&both(&o.1, &n.1)) <= (size(&o.1) + size(&n.1)) * 1.12) { let o = full.swap_remove(k); n.1 = both(&o.1, &n.1); } full.push(n); }
        let all = [0.0, 0.0, self.w, self.h]; let mut edge = [self.w, 0.0, 0.0, self.h]; for p in self.parts.iter().filter(|p| p.g == 0) { edge[0] = edge[0].min(p.at[0]); edge[2] = edge[2].max(p.at[0] + p.at[2]); } if edge[0] >= edge[2] { edge = all; } let edge = [edge[0].max(0.0), 0.0, edge[2].min(self.w), self.h];
        crate::settle::Sheet { all, edge, full: full.into_iter().map(|(of, at, bad)| crate::settle::Full { of, at: at.map(f32::round), bad }).collect() }
    }
    /// Is this group the computer's window for talking?
    pub fn talks(&self, g: usize) -> bool { g.checked_sub(1).and_then(|i| self.groups.get(i)).is_some_and(|g| g.chat) }
    /// What is drawn after what. The page as it was made; what was put behind lies just before its first part, what was put in
    /// front after its last; and over all of that whatever is the computer's and not the page's.
    /// What only visitors see between two parts of a page, a row to press: its owner put their things there without knowing of it, so it lies over them.
    pub fn row(&self, on: &Option<String>) -> bool { on.as_deref().is_some_and(|o| o.split(' ').any(|w| matches!(w, "friend" | "stranger") && self.folds.iter().any(|f| f.on.as_deref() == Some(w)))) }
    fn order(&self, v: &View) -> Vec<Step> {
        if v.things.is_empty() && v.shifts.iter().all(|s| s.z == 0 && !s.off) { return (0..self.draw.len()).map(Step::Draw).collect(); }
        let first = self.draw.iter().position(|d| d.p > 0).unwrap_or(0); let desk = self.draw.iter().position(|d| self.talks(d.g)).unwrap_or(self.draw.len()); let mut at: Vec<((u8, i32, u8), Step)> = vec![];
        for (n, d) in self.draw.iter().enumerate() {
            let s = d.p.checked_sub(1).and_then(|i| v.shifts.get(i)).copied().unwrap_or_default(); if s.off { continue; }
            at.push((if d.p == 0 && n < first { (0, 0, 0) } else if d.p == 0 && n >= desk && d.g > 0 { (4, 0, 0) } else if self.row(&d.on) { (3, i32::MAX, 2) } else if s.z < 0 { (1, s.z, 0) } else if s.z > 0 { (3, s.z, 0) } else { (2, 0, 0) }, Step::Draw(n)));
        }
        for (k, (z, _)) in v.things.iter().enumerate() { at.push((if *z < 0 { (1, *z, 1) } else { (3, *z, 1) }, Step::Thing(k))); }
        at.sort_by_key(|a| a.0); at.into_iter().map(|a| a.1).collect()
    }
    /// What an owner wrote in place of the board's own words. They get as small as they must to fit where the old ones
    /// stood, to a point; after that they end in dots.
    fn told(&self, pen: &mut Pen, v: &View, k: &Words, new: &str, dye: &dyn Fn(Rgba) -> Rgba) {
        let [mut ox, mut oy] = self.off(k.g, [v.w, v.h], v.scroll, v.moved); oy += v.flow.by(k.g, k.at[0] + k.at[2] / 2.0, k.at[2].min(k.w), k.at[1]) - self.up(k.live, v); let mut s = k.set(v.letters); let lead = k.lead / k.style.s;
        let mut l = Look { side: side(k.side), lead, max: k.w, ..look(&s) }; let (mut cut, mut whole, mut up) = (None, None, 0.0);
        // a number is one thing, however many there are of whatever it counts: it stands out on both sides sooner than on two lines
        let long = if k.id.starts_with('@') && new.chars().all(|c| c.is_ascii_digit() || c == ',') { pen.kit.ty.measure(new, Some(&s.f), Look { max: f32::INFINITY, side: Side::Left, ..l }).0 } else { 0.0 }; let mut aside = 0.0;
        if long > k.w - 1.0 { aside = (long - k.w) * match side(k.side) { Side::Left => 0.0, Side::Centre => 0.5, Side::Right => 1.0 }; (l.max, l.side) = (f32::INFINITY, Side::Left); } else if s.walk.is_some() { l.max = f32::INFINITY; } else if k.col.is_some() { l = k.snug(&mut pen.kit.ty, new, &s.f, l); (s.s, s.track) = (l.size, l.track); cut = pen.kit.ty.cut(new, Some(&s.f), l, k.most.unwrap_or(MOST)); } else {
            // large letters stay between the top of the first line there was and the foot of the last, whatever stands close under them
            let had = (k.at[3] / k.lead).round().max(1.0) - 1.0; let thai = new.chars().any(|c| ('\u{e01}'..='\u{e5b}').contains(&c)); let (deep, high) = (had * k.lead + (k.y - k.at[1]).max(s.s * 0.8), if thai { 0.96 } else { 0.74 }); let large = s.s >= 20.0;
            let rows = |size: f32| if large { ((deep - high * size) / (size * lead)).floor().max(0.0) as usize + 1 } else { ((k.tall.max(k.lead) + 2.0) / (size * lead).round()).floor().max(1.0) as usize };
            let least = least(s.s);
            // a name in large letters is not broken in the middle: smaller first, each of its words whole
            if large && new.contains(' ') {
                let parts: Vec<(&str, f32)> = new.split('\n').flat_map(|t| t.split(' ')).filter(|t| !t.is_empty()).map(|t| (t, pen.kit.ty.measure(t, Some(&s.f), Look { max: f32::INFINITY, ..l }).0 * 1.01)).collect(); let wide = |ty: &mut crate::text::Type, t: &str| ty.measure(t, Some(&s.f), Look { max: f32::INFINITY, side: Side::Left, ..l }).0; /* (as wide as these letters have it: what is reckoned narrower breaks after all) */ let gap = (wide(&mut pen.kit.ty, "a a") - wide(&mut pen.kit.ty, "aa")).max(s.s * 0.2) * 1.01; let mut size = s.s;
                while size >= least {
                    let k2 = size / s.s; let mut lines: Vec<(String, f32)> = vec![]; for (t, w) in &parts { match lines.last_mut().filter(|a| (a.1 + gap + w) * k2 <= k.w) { Some(a) => { a.0.push(' '); a.0.push_str(t); a.1 += gap + w; } None => lines.push(((*t).into(), *w)) } }
                    if lines.len() <= rows(size) && lines.iter().all(|a| a.1 * k2 <= k.w) { l.size = size; l.track = s.track * k2; whole = Some(lines.into_iter().map(|a| a.0).collect::<Vec<_>>().join("\n")); break; } size -= 1.0;
                }
            }
            loop {
                if let Some(t) = &whole && pen.kit.ty.cut(t, Some(&s.f), l, rows(l.size)).is_none() { cut = None; break; }
                cut = pen.kit.ty.cut(new, Some(&s.f), l, rows(l.size));
                if cut.is_none() || l.size - 1.0 < least { break; }
                l.size -= 1.0; l.track = s.track * l.size / s.s;
            }
            // more lines than there were start higher, so that the last does not stand on what comes next
            if large { let n = (pen.kit.ty.measure(cut.as_deref().or(whole.as_deref()).unwrap_or(new), Some(&s.f), l).1 / (l.size * lead).round()).round().max(1.0) - 1.0; up = (n * (l.size * lead).round() - had * k.lead).max(0.0); }
            // what lies round the letters gets thinner with them, or they close up
            let thin = l.size / s.s; s.fat *= thin; l.fat *= thin; for u in &mut s.under { u.0 *= thin; u.1 *= thin; } for g in &mut s.glow { g.0 *= thin; }
            s.s = l.size; s.track = l.track;
        }
        let new = cut.as_deref().or(whole.as_deref()).unwrap_or(new);
        if let Some(c) = k.ceil { let edge = s.under.iter().map(|u| -u.1).fold(l.fat, f32::max); up -= (c - (k.y - up - pen.kit.ty.crown(new, Some(&s.f), l) - edge)).max(0.0); }
        let w = if s.walk.is_some() || s.line == 1 { pen.kit.ty.measure(new, Some(&s.f), l).0 } else { k.w };
        // (whoever writes in it has it where it begins)
        if let Some(by) = k.pan && v.others.is_none() { let over = k.x + ox + pen.kit.ty.measure(new, Some(&s.f), l).0 + k.x.max(12.0) - v.w; ox -= over.max(0.0) * (v.scroll / by).clamp(0.0, 1.0); }
        self.line(pen, v, new, k.x + ox - aside, k.y + oy - up, w, if side(k.side) == Side::Left { 0.0 } else { 1.0 }, &s, dye, [ox, oy], k.spin.map(|p| [p[0] + ox, p[1] + oy, p[2]]), l);
    }
    /// How far up something with two sides is. While its owner dresses the page it lies still.
    fn up(&self, live: Option<Live>, v: &View) -> f32 { live.filter(|_| v.others.is_none()).map_or(0.0, |l| l.up(v.time)) }
    /// Something on it is on its way from one side to the other: then it is painted as often as the screen shows it.
    pub fn slides(&self, time: f32) -> bool { self.draw.iter().filter_map(|d| d.live).any(|l| l.moves(time)) }
    #[allow(clippy::too_many_arguments)]
    fn line(&self, pen: &mut Pen, v: &View, t: &str, mut x: f32, y: f32, w: f32, _side: f32, s: &Style, dye: &dyn Fn(Rgba) -> Rgba, off: [f32; 2], spin: Spin, l: Look) {
        if let Some((a, b)) = s.walk { // five points a step, eight steps a second; out on the left, in again on the right
            let (a, b) = (a + off[0], b + off[0]); let gone = (v.time * 8.0).floor() * 5.0 % (b - a + w); x -= gone; if x + w < a { x += b - a + w; }
        }
        let c = as_light(s.c, dye(s.c));
        if let Some((p, by, up)) = s.plate && !t.trim().is_empty() { let (tw, th) = pen.kit.ty.measure(t, Some(&s.f), l); let left = if l.max.is_finite() { (l.max - tw).max(0.0) * match l.side { Side::Left => 0.0, Side::Centre => 0.5, Side::Right => 1.0 } } else { 0.0 }; let one = l.size * l.lead; pen.flat([(x + left - by).round(), (y - one * 0.5 - l.size * 0.34 - up).round(), (tw + by * 2.0).round(), (th + up * 2.0).round()], dye(p), 0.0, 0, 0.0, spin); }
        for (far, g) in &s.glow { pen.line(x, y, t, &s.f, Look { soft: *far, fat: l.fat + far * 0.22, ..l }, dye(*g), [0.0; 2], None, spin); }
        for (dx, dy, u) in &s.under { pen.line(x, y, t, &s.f, l, dye(*u), [*dx, *dy], None, spin); }
        let cloth = s.cloth.and_then(|(a, zw, zh, zx, zy)| {
            let b = if s.shine == 1 { [[0.0, 0.0], [23.0, 31.0], [47.0, 12.0]][(v.time * 5.0) as usize % 3] } else { [0.0; 2] };
            Some(((v.pic)(&self.art.get(a)?.0, None).0, [zw, zh, zx + off[0] + b[0], zy + off[1] + b[1]]))
        });
        if s.hard == 1 && s.fat > 0.0 && s.fat < 1.0 { pen.line(x, y, t, &s.f, l, c, [1.0, 0.0], None, spin); } // the bold a screen made up: once more, a pixel over
        pen.line(x, y, t, &s.f, l, c, [0.0; 2], cloth, spin);
        if s.line == 1 { let n = (s.s / 15.0).round().max(1.0); pen.flat([x, y + (s.s * 0.09).round().max(1.0), w, n], c, 0.0, 0, 0.0, spin); }
    }
}
/// What is owed to a part once a piece of it is drawn: it goes where the part went.
struct Carried { first: usize, told: usize, px: f32, went: Option<Way>, see: Rect }
impl Carried { fn go(&self, pen: &mut Pen, page: f32) { if let Some(w) = &self.went { pen.kit.px = self.px; pen.carry(self.first, self.told, w, page != 0.0, self.px, self.see); } } }
/// How much paper a print has round it, scallops and all.
const EDGE: f32 = 10.0;
/// How many lines a page grows for one thing written on it, before it ends in dots.
const MOST: usize = 60;
/// How small words may get before their end is cut off.
pub fn least(size: f32) -> f32 { (size * if size >= 40.0 { 0.4 } else if size >= 20.0 { 0.55 } else { 0.72 }).max(8.0).min(size) }
pub fn look(s: &Style) -> Look { Look { size: s.s, hard: s.hard == 1, track: s.track, lean: s.lean == 1, fat: if s.hard == 1 && s.fat < 1.0 { 0.0 } else { s.fat }, ..Look::default() } }
fn hour((h, m): (u32, u32), like: &str) -> String { if like.ends_with('M') { format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" }) } else { format!("{h}:{m:02}") } }
/// A colour turned round the grey axis: what `hue` in painter.wgsl does to pictures.
/// A turn that is none, and says that the light is white: everything keeps how bright it is, a little more than that where it was strong in one colour (painter.wgsl, `hue`).
pub const WHITE: f32 = 1000.0;
pub fn turned(c: [f32; 3], a: f32) -> [f32; 3] {
    if a > WHITE / 2.0 { let l = 0.45 * (0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]) + 0.55 * c[0].max(c[1]).max(c[2]); return [l; 3]; }
    let (n, s) = (a.cos(), a.sin()); let g = (c[0] + c[1] + c[2]) / 3.0 * (1.0 - n); let k = s * 0.577_35;
    [c[0] * n + (c[2] - c[1]) * k + g, c[1] * n + (c[0] - c[2]) * k + g, c[2] * n + (c[1] - c[0]) * k + g].map(|v| v.clamp(0.0, 1.0))
}
/// Words that were light on something dark stay light in the other colour, and dark ones dark: yellow turned as far as violet would lie on brown and be read by nobody.
pub fn as_light(was: Rgba, is: Rgba) -> Rgba {
    let luma = |c: &Rgba| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]; let (a, b) = (luma(&was), luma(&is)); let [r, g, u, o] = is;
    if a > 0.5 && b < a * 0.85 { let t = ((a * 0.85 - b) / (1.0 - b).max(0.01)).clamp(0.0, 1.0); return [r + (1.0 - r) * t, g + (1.0 - g) * t, u + (1.0 - u) * t, o]; }
    if a < 0.22 && b > a + 0.12 { let t = (a + 0.12) / b; return [r * t, g * t, u * t, o]; } is
}
pub fn side(n: u8) -> Side { match n { 1 => Side::Centre, 2 => Side::Right, _ => Side::Left } }
