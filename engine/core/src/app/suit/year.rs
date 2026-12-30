//! What a year is, to everything that is not its page: one of these for each, in a file of its own, and `YEARS` with all of them
//! in it. Nothing outside this folder asks which year something is: it asks the year.
//!
//! A year has to bring a `Least`: its page, three colours, a typeface and a piece of cloth. All else in `Cut` is worked out from
//! that, so whoever makes a year writes only what it does another way. y2007.rs is the one to read first.
use super::*;
use crate::board;
use chats::clear;
use std::{fmt, ops::Deref, sync::OnceLock};

/// What only the year itself can say.
pub(in crate::app) struct Least { /// how a page document names it: four figures, so that an app which does not know it can take the nearest it has
    pub id: &'static str, /// what it is called where one is chosen, in Thai (its English is in say.rs)
    pub called: &'static str, /// its page as compile.js wrote it down: for a desk, for a phone
    pub page: [&'static str; 2], /// what words lie on, the words, and the one colour that is meant to be seen
    pub paper: u32, pub ink: u32, pub accent: u32, /// the letters names are set in
    pub letters: &'static str, /// the picture its page repeats behind everything, and how large one of it lies; none: the accent, plain
    pub cloth: Option<(&'static str, [f32; 2])> }

/// All in points of the window, `r` = [x, y, w, h]. What is said here is what a year gets that says nothing.
pub(in crate::app) trait Cut: Sync {
    fn least(&self) -> &'static Least;
    fn id(&self) -> &'static str { self.least().id }

    // ---- what somebody wears where they are not at home
    /// Colours and letters, for whoever draws words on it. Has the year a night of its own for a dark app (docs/eras/README.md, "When the app is dark"), this and all that is painted here brings it, as 2014 does. Else: the three it brought, each moved as far as it takes to be read.
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let l = self.least(); let (paper, ink) = (s.dye(l.paper), s.dye(l.ink)); let ink = clear([ink[0], ink[1], ink[2]], paper); let mix = |k: f32| -> [f32; 3] { std::array::from_fn(|i| paper[i] + (ink[i] - paper[i]) * k) }; let a = s.dye(l.accent); let lift = solid(mix(0.09));
        Cloth { tone: Tone { paper, ink, soft: clear(mix(0.66), lift), line: [ink[0], ink[1], ink[2], 0.28], lift }, accent: a, mine: chats::reads(a), theirs: clear(ink, lift), face: None, size: 15.0, pad: [13.0, 8.0], round: 0.0 }
    }
    /// The material itself where it may be loud and lies still: beside a conversation, behind the choice of a look.
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { self.weave(a, pen, s, r, r, 1.0, 0.0); }
    /// The ground of what is read and pressed: the rooms of a crew, a list, a form. Quiet, and only its sides are loud, where there is room for that.
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let edge = self.edge(w); let l = self.least(); if edge > 0.0 { self.ground(a, pen, s, r); }
        pen.flat([x + edge, y, w - edge * 2.0, h], s.dye(l.paper), 0.0, 0, 0.0, None); if edge > 0.0 { for v in [x + edge, x + w - edge - 3.0] { pen.flat([v, y, 3.0, h], s.dye(l.accent), 0.0, 0, 0.0, None); } }
    }
    /// What a talk stands on. Nothing is written on it but what has a ground of its own, so it may be a whole place; without one it is their paper.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { self.paper(a, pen, s, r); }
    /// Does something move on it? What does asks the app how late it is (post.rs, `breath`).
    fn air(&self) -> bool { false }
    /// Can words stand on that wall as it is? Not on a picture: there whatever stands on it by itself (a note, a day, a name) gets a small plate under it.
    fn bare(&self) -> bool { true }
    /// How much of a wall `w` wide is taken by what is loud at each side of it; words keep out of there.
    fn edge(&self, w: f32) -> f32 { if w > 560.0 { (w * 0.055).clamp(26.0, 64.0).round() } else { 0.0 } }
    /// That material and nothing standing on it, for a frame, or a ring round a face: `r` is the part of `all` to paint, `k` how large its pattern lies. Two things painted over each other at most: this is what scrolls by all day.
    #[allow(clippy::too_many_arguments)]
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, round: f32) {
        let l = self.least(); let Some((art, z)) = l.cloth else { return pen.flat(r, s.dye(l.accent), round, 0, 0.0, None) }; let p = a.pic(art);
        pen.flat(r, s.dye(l.paper), round, 0, 0.0, None); pen.tile(r, p, [z[0] * k, z[1] * k, all[0] - r[0], all[1] - r[1]], round, false, s.hue, None);
    }
    /// The same at the end of a row about them, 20 to 180 wide and 50 to 80 high.
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4]) { self.weave(a, pen, s, r, all, 0.7, 0.0); }
    /// The line a frame of it ends in, how thick and which colour.
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (2.0, s.dye(self.least().accent)) }
    /// What stands at the right end of the top of their frame (`r`), and may reach out of it. Else: nothing.
    fn charm(&self, _: &mut App, _: &mut Pen, _: &Suit, _: [f32; 4]) {}
    /// The label their name is on, there.
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let l = self.least(); pen.flat(r, s.dye(l.paper), 0.0, 0, 0.0, None); lines(pen, r, 2.0, s.dye(l.accent)); }
    /// What is written small beside the name there: when it was.
    fn beside(&self, c: &Cloth) -> [f32; 3] { c.tone.soft }
    /// The things that stand on the top of a card about them (a gargoyle, a bow). Else: the line it ends in.
    fn trim(&self, _: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) { pen.flat([x, y + h - 4.0, w, 4.0], s.dye(self.least().accent), 0.0, 0, 0.0, None); }
    /// How round the corners of their box are, and of their label, and which of them are square (pen.rs, `flat`): what lights up under the pointer has the shape of what it lies on.
    fn corners(&self) -> [(f32, u32); 2] { [(0.0, 0); 2] }
    /// The box words lie on in the feed.
    fn panel(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let l = self.least(); pen.flat(r, s.dye(l.paper), 0.0, 0, 0.0, None); pen.flat(r, s.dye(l.accent), 0.0, 0, 3.0, None); }
    /// What goes round a photo that takes up `r`; gives back where the photo itself goes.
    fn frame(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { let l = self.least(); rims(pen, r, &[(3.0, s.dye(l.accent)), (2.0, s.dye(l.paper)), (2.0, WHITE)]) }
    /// What a photo that lies turned among others is printed on: how much of it there is beside and over the photo, how much under it, its colour.
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (5.0, 5.0, PRINT) }
    /// A name in their letters, `y` its top; how wide and high it came out. Any language may be in it. It stands on `tab`, and on the paper.
    #[allow(clippy::too_many_arguments)]
    fn name(&self, a: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] { let c = self.cloth(a, s).tone.ink; words(pen, t, self.least().letters, at, Look { size, ..Look::default() }, &[], solid(c), None) }
    /// The one letter that stands for a face nobody has seen: what it is set in, on which colour, in which.
    fn letter(&self, _: &Suit, c: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { (self.least().letters, c.tone.lift, c.tone.ink) }
    /// Under one message. `first`, `last`: of several said in a row.
    #[allow(clippy::too_many_arguments)]
    fn bubble(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _first: bool, _last: bool) { let c = self.cloth(a, s); if me { pen.flat(r, c.accent, 0.0, 0, 0.0, None); } else { pen.flat(r, c.tone.lift, 0.0, 0, 0.0, None); pen.flat(r, c.accent, 0.0, 0, 1.5, None); } }
    /// What lies inside the line round such a bubble, and how its corners go: for whatever is to cover the bubble and nothing else.
    fn inside(&self, r: [f32; 4], _me: bool, _first: bool, _last: bool) -> hands::Plate { covers(r, 1.5, 0.0, 0) }
    /// The bar over a conversation.
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let l = self.least(); let [x, y, w, h] = r; pen.flat(r, s.dye(l.paper), 0.0, 0, 0.0, None); pen.flat([x, y + h - 2.0, w, 2.0], s.dye(l.accent), 0.0, 0, 0.0, None); }
    /// The one you write in, with the box to write in (`field`).
    fn foot(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) { let c = self.cloth(a, s); pen.flat(r, c.tone.paper, 0.0, 0, 0.0, None); pen.flat([r[0], r[1], r[2], 2.0], c.accent, 0.0, 0, 0.0, None); pen.flat(field, c.tone.lift, 0.0, 0, 0.0, None); pen.flat(field, c.accent, 0.0, 0, 1.5, None); }
    /// Their sticker, `size` across, its middle at `c`: their face, made the way that year made them.
    #[allow(clippy::too_many_arguments)]
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) { framed(a, pen, s, c, size, rot, Fix::default()); }
    /// What moves on their frame while it is the one you look at, `t` seconds from some beginning; `seed` differs from frame to frame, `c` is their accent. Else: dust in the light of a projector.
    fn glints(&self, _: &mut App, pen: &mut Pen, _: [f32; 3], [x, y, w, h]: [f32; 4], seed: u32, t: f32) { for n in 0..7u32 { let k = (t * 0.045 + dice(seed, n)).fract(); let (u, v) = (dice(seed, n * 5 + 1), dice(seed, n * 5 + 2)); pen.dot([x + w * (u + 0.05 * (t * 0.5 + v * 6.0).sin()), y + h * (1.0 - k)], 1.0 + v * 1.4, super::super::WHITE, (k * std::f32::consts::PI).sin() * 0.6); } }
    /// What stands for them in one colour, before anybody turned it: what you say to them where a conversation is plain, the ring round a story.
    fn says(&self) -> u32 { self.least().accent }
    /// A place in this year is one photograph from edge to edge, and its name written on it: the picture for whoever has none. None: a place is made of cloth, as people are.
    fn photograph(&self) -> Option<&'static str> { None }

    /// What it called pictures that were to stay, over the ones at the end of a page, and how far those lie turned there, in degrees at most (kept.rs).
    fn albums(&self) -> (&'static str, f32) { ("อัลบั้ม", 0.0) }

    // ---- its page
    /// Whom in the sample house it was made with: what stands on the page is theirs. Else: nobody.
    fn first(&self) -> &'static str { "" }
    /// Places for a photo where the year has a picture of itself, without anybody in it: it stays until something else is hung there.
    fn stays(&self) -> &'static [&'static str] { &[] }
    /// What it asks somebody new to write, the most important first: two at most (dress/quick.rs).
    fn asks(&self) -> &'static [&'static str] { &["about"] }
    /// Is its wall what somebody posted?
    fn posts(&self) -> bool { false }
    /// What the title of the window you talk in reads there.
    fn window(&self, name: &str) -> String { name.into() }
    /// What that window says when you nudge somebody. Else: what the app says.
    fn nudge(&self, _name: &str) -> Option<String> { None }
    /// Letters there are made of whole pixels.
    fn hard(&self) -> bool { board::of(self.id()).is_some_and(|b| b.px != 0.0) }
    /// How much of that window stays free over what was said, and under it.
    fn lining(&self) -> [f32; 2] { [6.0; 2] }
    /// One thing said in it. Gives back how high that is. Else: bubbles in its own colours, as nobody here knows what the window is made of.
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let l = self.least(); let turned = |c: u32| hue(hex(c), t.hue); let (paper, ink, a) = (turned(l.paper), turned(l.ink), turned(l.accent)); let (fill, ink) = if t.me && !t.note { let o = bar::on(a); (a, solid(o)) } else { (paper, solid(clear([ink[0], ink[1], ink[2]], paper))) };
        let (w, side) = (t.w - 4.0, if t.note { Side::Centre } else if t.me { Side::Right } else { Side::Left }); let left = |wide: f32| t.x + 2.0 + match side { Side::Left => 0.0, Side::Centre => (w - wide) / 2.0, Side::Right => w - wide }; let lined = |pen: &mut Pen, r: [f32; 4]| { pen.flat(r, fill, 0.0, 0, 0.0, None); pen.flat(r, a, 0.0, 0, 1.0, None); };
        if let Some((p, ratio)) = t.photo { let (pw, ph) = (150.0, (150.0 / ratio).min(170.0).round()); let x = left(pw + 6.0).round(); if t.draw { lined(pen, [x, t.y, pw + 6.0, ph + 6.0]); pen.art([x + 3.0, t.y + 3.0, pw, ph], p, None, 0.0, Fix::default(), None, None); } return ph + 12.0; }
        let max = (w * if t.note { 1.0 } else { 0.86 }).round() - 16.0; let (tw, th) = pen.kit.ty.measure(t.text, Some("arimo-400"), Look { size: 13.0, lead: 18.0 / 13.0, max, hard: t.hard, ..Look::default() }); let bw = tw.ceil() + 16.0; let x = left(bw).round(); if t.draw { lined(pen, [x, t.y, bw, th + 8.0]); } t.say(pen, x + 8.0, t.y + 4.0, t.text, "arimo-400", 13.0, 18.0, max, Side::Left, ink);
        if let Some(s) = t.tail { t.say(pen, t.x + t.w - 4.0, t.y + th + 10.0, s, "arimo-400", 10.0, 13.0, f32::INFINITY, Side::Right, hex(0x8e8e93)); } th + if t.tail.is_some() { 27.0 } else { 14.0 }
    }
    /// How what people stick on a page is made. `turn`: how far they turned its colours.
    fn things(&self, turn: f32) -> Things { let l = self.least(); Things { cut: "", face: (l.letters, l.accent), rim: true, button: ("arimo-700", 13.0, self.hard()), pad: 26.0, tall: 28.0, song: 54.0, ink: solid(bar::on(hue(hex(l.accent), turn))), drawn: false, square: true, edge: 5.0, round: 0.0 } }
    /// How it is said on your page that somebody is there now, as people of that year said it: in Thai where the page is in Thai (with its English in say.rs).
    fn calls(&self) -> &'static str { "{} is here" }
    /// What a button and a player are made of. `own`: the colour they gave it.
    fn plate(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let l = self.least(); pen.flat(at, hue(hex(l.ink), turn), 0.0, 0, 0.0, None); pen.flat(inside(at, 1.0), own.unwrap_or(hue(hex(l.accent), turn)), 0.0, 0, 0.0, None); }
    /// What goes round a photo stuck there, as wide as `things` says (`edge`). The photo is laid on it.
    fn border(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or(hue(hex(self.least().accent), turn)), 0.0, 0, 0.0, None); pen.flat(inside(at, 1.0), WHITE, 0.0, 0, 0.0, None); }
}
/// One thing said in a window of round bubbles: yours and what is written on it, theirs and what is written on that; `quiet` is what is written small.
pub(super) fn soft(pen: &mut Pen, t: &Told, [mine, on_mine, theirs, on_theirs]: [[f32; 4]; 4], quiet: [f32; 4]) -> f32 {
    if t.note { return t.say(pen, t.x + t.w / 2.0, t.y + 6.0, t.text, "thai-400", 13.0, 18.0, t.w - 16.0, Side::Centre, quiet)[1] + 14.0; } let (fill, ink) = if t.me { (mine, on_mine) } else { (theirs, on_theirs) }; let left = |wide: f32| (if t.me { t.x + t.w - wide } else { t.x }).round();
    let h = if let Some((p, ratio)) = t.photo { let (pw, ph) = (200.0, (200.0 / ratio).min(230.0).round()); if t.draw { let u = pen.crop(p, pw / 2.0, ph / 2.0); pen.art([left(pw), t.y, pw, ph], p, Some(u), 16.0, Fix::default(), None, None); } ph }
    else { let max = (t.w * 0.82).round() - 26.0; let (tw, th) = pen.kit.ty.measure(t.text, Some("thai-400"), Look { size: 15.0, lead: 22.0 / 15.0, max, ..Look::default() }); let bw = tw.ceil() + 26.0; let x = left(bw); if t.draw { pen.flat([x, t.y, bw, th + 16.0], fill, 18.0, 0, 0.0, None); } t.say(pen, x + 13.0, t.y + 8.0, t.text, "thai-400", 15.0, 22.0, max, Side::Left, ink); th + 16.0 };
    if let Some(s) = t.tail { t.say(pen, t.x + t.w - 4.0, t.y + h + 3.0, s, "thai-400", 12.0, 16.0, f32::INFINITY, Side::Right, quiet); return h + 25.0; } h + 6.0
}
/// Paper, a line in their accent, and their face in it, turned.
#[allow(clippy::too_many_arguments)]
pub(super) fn framed(a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32, fix: Fix) {
    let l = s.year.least(); let k = size / 2.0; let turn = Some([c[0], c[1], rot]); let e = (size * 0.06).max(2.0);
    pen.flat([c[0] - k, c[1] - k, size, size], s.dye(l.paper), 0.0, 0, 0.0, turn); pen.flat([c[0] - k + 1.0, c[1] - k + 1.0, size - 2.0, size - 2.0], s.dye(l.accent), 0.0, 0, 0.0, turn); a.likeness(pen, s, [c[0] - k + 1.0 + e, c[1] - k + 1.0 + e, size - 2.0 - e * 2.0, size - 2.0 - e * 2.0], 0.0, fix, turn);
}
const WHITE: [f32; 4] = [1.0; 4];

/// Letters, buttons, players and photos that somebody added to a page.
pub(in crate::app) struct Things { /// what new letters are cut from, so that they stand out from what they lie on
    pub cut: &'static str, /// the letters somebody gets who has not chosen any, and their colour
    pub face: (&'static str, u32), /// nothing dark is written without a white rim
    pub rim: bool, /// the letters on a button, how large, and whether they are whole pixels
    pub button: (&'static str, f32, bool), /// how much longer a button is than what it says, how high it is, and how high a player
    pub pad: f32, pub tall: f32, pub song: f32, /// what is written on them, while nobody gave them a colour
    pub ink: [f32; 4], /// a colour somebody gave them is that of the words, not of what those are on: a line under them, a ring for a knob
    pub drawn: bool, /// the knob has corners
    pub square: bool, /// how wide what goes round a photo is, and how round the photo
    pub edge: f32, pub round: f32 }

/// One thing said in the window of a page, for the year to write. Without `draw` only its height is wanted.
pub(in crate::app) struct Told<'a> { /// its left edge, its top, how wide the window is
    pub x: f32, pub y: f32, pub w: f32, pub draw: bool, pub hard: bool, pub me: bool, /// the window says so itself
    pub note: bool, pub text: &'a str, pub photo: Option<(Pic, f32)>, /// "you", or their name; the name of whoever said it; when
    pub who: &'a str, pub name: &'a str, pub when: &'a str, /// they had not said the one before it
    pub first: bool, /// it is the last there is, and yours: what is said about where it got to
    pub tail: Option<&'a str>, pub hue: f32 }
impl Told<'_> {
    /// A paragraph, `lead` points a line, its top at `y`, `x` its left edge, its middle or its right edge; how wide and high it came out.
    #[allow(clippy::too_many_arguments)]
    pub fn say(&self, pen: &mut Pen, x: f32, y: f32, t: &str, face: &str, size: f32, lead: f32, max: f32, side: Side, col: [f32; 4]) -> [f32; 2] {
        let look = Look { size, lead: lead / size, max, side, hard: self.hard, ..Look::default() }; let left = |w: f32| match side { Side::Left => x, Side::Centre => x - w / 2.0, Side::Right => x - w };
        if self.draw { let x = if side == Side::Left { x } else if max.is_finite() { left(max) } else { left(pen.kit.ty.measure(t, Some(face), look).0) }; pen.line(x, y + (lead / 2.0 + size * 0.35).round(), t, face, look, col, [0.0; 2], None, None) } else { let (a, b) = pen.kit.ty.measure(t, Some(face), look); [a, b] }
    }
}

/// Every year there is, oldest first. A new one goes here, and is then in every place there is.
static YEARS: &[&dyn Cut] = &[
    &y1998::Y1998,
    &y2001::Y2001,
    &y2004::Y2004,
    &y2007::Y2007,
    &y2008::Y2008,
    &y2009::Y2009,
    &y2011::Y2011,
    &y2014::Y2014,
    &y2016::Y2016,
    &y2020::Y2020,
    &y2022::Y2022,
    &y2023::Y2023,
    &y2024::Y2024,
];
/// Looks of a conversation alone: there is no page of theirs, so they are not among the years one can have at home. What they are called and found by is in found.rs.
static CORES: &[&dyn Cut] = &[&weirdcore::Weirdcore, &dreamcore::Dreamcore, &coquette::Coquette, &sunmoon::SunMoon, &lovelock::LoveLock, &bff::Bff, &cabincore::Cabincore, &lofi::Lofi, &forestcore::Forestcore, &wintercore::Wintercore, &cybercore::Cybercore, &webcore::Webcore, &vaporwave::Vaporwave];
/// The same with two that nobody ships, while somebody tries them.
#[cfg(any(test, feature = "trial"))] static TRIAL: std::sync::LazyLock<Vec<&dyn Cut>> = std::sync::LazyLock::new(|| [&trial::EARLY as &dyn Cut].into_iter().chain(YEARS.iter().copied()).chain([&trial::LATE as &dyn Cut]).collect());
fn there() -> &'static [&'static dyn Cut] { #[cfg(any(test, feature = "trial"))] if trial::on() { return &TRIAL; } YEARS }
/// Whose look.
#[derive(Clone, Copy)]
pub(in crate::app) struct Year(&'static dyn Cut);
impl Year { /// nobody's year: the footage behind a page that has none
    pub const FILM: Year = Year(&film::Film); /// whose frames a sticker booth had: one can be hung on a page of any year
    pub const BOOTH: Year = Year(&y2009::Y2009);
    pub fn all() -> impl Iterator<Item = Year> { there().iter().map(|y| Year(*y)) }
    pub fn of(id: &str) -> Option<Year> { if id == Year::FILM.id() { return Some(Year::FILM); } Year::all().chain(Year::cores()).find(|y| y.id() == id) }
    pub fn cores() -> impl Iterator<Item = Year> { CORES.iter().map(|y| Year(*y)) }
    /// The one a page is shown in: a year from a newer app is the nearest one here, and a page that has none is nobody's.
    pub fn like(id: &str) -> Year { if id.is_empty() || id == Year::FILM.id() { return Year::FILM; } let at_home = |id: &str| Year::all().find(|y| y.id() == id); at_home(id).or_else(|| at_home(warren_page::like(id))).unwrap_or(Year::FILM) } }
impl Deref for Year { type Target = dyn Cut; fn deref(&self) -> &(dyn Cut + 'static) { self.0 } }
impl PartialEq for Year { fn eq(&self, o: &Year) -> bool { self.id() == o.id() } }
impl fmt::Debug for Year { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(self.id()) } }

/// Made once from the years there are (and once more while two others are tried).
pub(crate) struct Once<T>([OnceLock<Vec<T>>; 2]);
impl<T> Once<T> { pub const fn new() -> Once<T> { Once([const { OnceLock::new() }; 2]) } pub fn get(&self, make: impl FnOnce() -> Vec<T>) -> &[T] { self.0[usize::from(there().len() > YEARS.len())].get_or_init(make) } }
pub(in crate::app) struct Row<T>(Once<T>, fn() -> Vec<T>);
impl<T> Row<T> { pub const fn of(make: fn() -> Vec<T>) -> Row<T> { Row(Once::new(), make) } }
impl<T> Deref for Row<T> { type Target = [T]; fn deref(&self) -> &[T] { self.0.get(self.1) } }
/// Which there are to choose from: (name, what it is called).
pub(in crate::app) static ERAS: Row<(&'static str, &'static str)> = Row(Once::new(), || Year::all().map(|y| (y.id(), y.least().called)).collect());
/// What a conversation can wear, in the order they are offered: "" is the way their page is (in a group: the app's own).
pub(in crate::app) static LOOKS: Row<&'static str> = Row(Once::new(), || ["", "@me", "plain"].into_iter().chain(Year::cores().chain(Year::all()).map(|y| y.id())).collect());
/// The pages of all of them: (name, [for a desk, for a phone]).
pub(crate) fn pages() -> impl Iterator<Item = (&'static str, [&'static str; 2])> { Year::all().map(|y| (y.id(), y.least().page)) }
