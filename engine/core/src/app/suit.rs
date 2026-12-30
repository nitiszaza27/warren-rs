//! What somebody wears when they are not at home. A page is loud because it is theirs; everywhere else in the app they bring
//! pieces of it, in the amount the place can take: a frame of their cloth round what they put up, their name in their letters,
//! a sticker on what they liked, the wall and the bubbles of a conversation. In a list it is a ring round their face.
//!
//! Three rules keep a screen with many people on it easy to look at. The app around the pieces never changes. One stretch of
//! the screen wears one person at a time. And a style lives at the edges: where there is something to read, it is quiet. It can
//! be seen whose anything is: what somebody brings is cut square, and what is the app's own is round.
//!
//! A year is one file (suit/y2007.rs is the one to read first); what each owes is written at `Cut` in suit/year.rs.
use super::{bar::{solid, Tone}, era::{hex, hue, ink}, post::{dice, GLINT}, *};
mod film;
pub(super) mod found;
mod weirdcore;
mod dreamcore;
mod coquette;
mod sunmoon;
mod lovelock;
mod bff;
mod cabincore;
mod forestcore;
mod lofi;
mod wintercore; mod cybercore; mod webcore; mod vaporwave;
mod year;
mod y1998;
mod y2001;
mod y2004;
mod y2007;
mod y2008;
mod y2009;
mod y2011;
mod y2014; pub(super) use y2014::thin;
mod y2016;
mod y2020;
mod y2022;
mod y2023;
mod y2024;
pub(crate) use year::{Once, pages};
#[cfg(any(test, feature = "trial"))] pub mod trial;
/// Frame `k` of a twinkle as they were pasted over everything: six small pictures of 13 pixels, each `z` times as large as it is, its middle at `c`. Past the sixth there is nothing.
fn twinkle(pen: &mut Pen, p: Pic, c: [f32; 2], k: u32, z: f32, hue: f32) { if k < 6 { let d = 13.0 * z; pen.reel([(c[0] - d / 2.0).round(), (c[1] - d / 2.0).round(), d, d], p, [d, d, 0.0, 0.0], 0.0, false, hue, None, [6.0, k as f32]); } }

pub(super) use year::{Row, Things, Told, Year, ERAS, LOOKS};
use year::{Cut, Least, soft};

/// Somebody's look: their year, how far they turned its colours, and which room they are (their face, their photos).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Suit { pub who: usize, pub year: Year, pub hue: f32 }
impl Suit { /// one of the year's own colours, the way they turned it
    pub(super) fn dye(&self, c: u32) -> [f32; 4] { hue(hex(c), self.hue) }
    /// What lies inside the line round one of its bubbles, and how its corners go: for whatever is to cover the bubble and nothing else.
    pub(super) fn inside(&self, r: [f32; 4], me: bool, first: bool, last: bool) -> hands::Plate { self.year.inside(r, me, first, last) } }

/// What words look like on it.
#[derive(Clone, Copy)]
pub(super) struct Cloth { /// stands in for the app's own colours (`App::tone`) for everything drawn on the wall and the panel
    pub tone: Tone, /// what can be pressed and is meant to be
    pub accent: [f32; 4], /// the letters on your bubbles, and on theirs
    pub mine: [f32; 3], pub theirs: [f32; 3], /// what is said is set in this; None: the app's own
    pub face: Option<&'static str>, pub size: f32, /// room between a bubble's edge and its words, at the sides and above
    pub pad: [f32; 2], /// how round a photo in a conversation is
    pub round: f32 }

/// The paper a photo is printed on.
const PRINT: [f32; 4] = [0.975, 0.97, 0.96, 1.0];
/// `k` of the way from a colour to black (0) or white (1).
fn toward(c: [f32; 4], to: f32, k: f32) -> [f32; 4] { [c[0] + (to - c[0]) * k, c[1] + (to - c[1]) * k, c[2] + (to - c[2]) * k, 1.0] }
/// Where a photograph `size` large lies that hangs down from `top`, for as much of it as is seen in `r`: under itself it goes on turned over (true), so nobody sees where it ends.
fn downward(r: [f32; 4], x: f32, top: f32, [w, h]: [f32; 2]) -> impl Iterator<Item = ([f32; 4], bool)> { let k = |y: f32| ((y - top) / h).floor() as i32; (k(r[1])..=k(r[1] + r[3])).map(move |n| ([x, top + n as f32 * h, w, h], n % 2 != 0)) }
/// One picture over all of `r`, as large as it must be, its middle in the middle; `until` is what lies there before it has come. For the square ones
/// (eras/cores.mjs): a phone sees what is in the middle of it, a window on a desk all of its width. Gives back where it lies: its left, its top, its side.
fn filled(a: &mut App, pen: &mut Pen, r: [f32; 4], name: &str, until: u32) -> [f32; 3] { let [x, y, w, h] = r; let z = w.max(h); let p = a.pic(name); pen.flat(r, hex(until), 0.0, 0, 0.0, None); pen.sheet(r, p, [z, z, (w - z) / 2.0, (h - z) / 2.0], 0.0, 0.0, None); [x + (w - z) / 2.0, y + (h - z) / 2.0, z] }
/// What covers the inside of a bubble whose line is `e` wide, its corners `round` and `sq` as `Pen::flat` counts them.
fn covers([x, y, w, h]: [f32; 4], e: f32, round: f32, sq: u32) -> hands::Plate { hands::Plate { r: [x + e, y + e, w - e * 2.0, h - e * 2.0], round: round.min(h / 2.0 - e), sq, tight: None } }

#[allow(clippy::too_many_arguments)]
impl App {
    pub(super) fn suit(&self, i: usize) -> Suit { let e = self.house.rooms[i].era.as_ref(); Suit { who: i, year: e.map_or(Year::FILM, |e| Year::like(&e.id)), hue: e.map_or(0.0, |e| e.hue) } }
    pub(super) fn cloth(&self, s: &Suit) -> Cloth { s.year.cloth(self, s) }
    /// Draws with the look's colours standing in for the app's own: whatever asks `tone()` in there gets the look's.
    pub(super) fn within<R>(&mut self, s: Option<&Suit>, f: impl FnOnce(&mut App) -> R) -> R { let new = s.map(|s| self.cloth(s).tone); let was = std::mem::replace(&mut self.skin, new); let r = f(self); self.skin = was; r }
    /// The look of a conversation, or None for the app's own.
    pub(super) fn talk_suit(&self, to: To) -> Option<Suit> { if self.house.quiet == 2 { return None; } if let To::Under(_) = to { return self.host(to).map(|i| self.suit(i)); } self.look_suit(to, self.look_of(to)) }
    /// What was chosen for a conversation, as in `LOOKS`. A group nobody dressed is plain.
    pub(super) fn look_of(&self, to: To) -> &str { match to { To::One(i) => self.house.rooms.get(i).map_or("plain", |r| r.look.as_str()), To::Many(g) => self.house.groups.get(g).map(|g| g.look.as_str()).filter(|l| !l.is_empty()).unwrap_or("plain"), To::Under(_) => "plain" } }
    /// The same conversation in any of them.
    pub(super) fn look_suit(&self, to: To, look: &str) -> Option<Suit> {
        let whose = if let To::One(i) = to { i } else { 0 };
        match look { "" => Some(self.suit(whose)), "plain" => None, "@me" => Some(self.suit(0)), l => match l.strip_prefix('@') { Some(id) => self.house.find(id).map(|i| self.suit(i)), None => Year::of(l).map(|year| Suit { who: whose, year, hue: 0.0 }) } }
    }
    pub(super) fn edge(&self, s: &Suit, w: f32) -> f32 { s.year.edge(w) }
    pub(super) fn ground(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let clip = held(pen, r); s.year.ground(self, pen, s, r); if self.house.quiet == 1 { /* calmer: under a sheet of their own paper */ let p = self.cloth(s).tone.paper; pen.flat(r, [p[0], p[1], p[2], 0.55], 0.0, 0, 0.0, None); } pen.clip = clip; }
    pub(super) fn weave(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, round: f32) { if r[2] > 0.0 && r[3] > 0.0 && r[1] < pen.clip[3] && r[1] + r[3] > pen.clip[1] { s.year.weave(self, pen, s, r, all, k, round) } }
    pub(super) fn swatch(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4]) { s.year.swatch(self, pen, s, r, all) }
    pub(super) fn charm(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) { s.year.charm(self, pen, s, r) }
    pub(super) fn tab(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) { s.year.tab(self, pen, s, r) }
    /// Their frame round whatever they show: a border of their cloth, `top` high, `side` wide, `foot` low, and the line it ends in. Only the border is painted, so what is in it costs nothing twice. Gives back the middle.
    pub(super) fn mount(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4], [top, side, foot]: [f32; 3], k: f32) -> [f32; 4] {
        let px = pen.kit.px; let at = |v: f32| (v * px).round() / px; let (x, y, u, v) = (at(r[0]), at(r[1]), at(r[0] + r[2]), at(r[1] + r[3])); let all = [x, y, u - x, v - y]; let (a, b, c, d) = (at(x + side), at(y + top), at(u - side), at(v - foot));
        for part in [[x, y, u - x, b - y], [x, d, u - x, v - d], [x, b, a - x, d - b], [c, b, u - c, d - b]] { self.weave(pen, s, part, all, k, 0.0); }
        let (thick, line) = s.year.brim(self, s); if thick > 0.0 { lines(pen, all, thick, line); } [a, b, c - a, d - b]
    }
    /// Whose it is, along the top of their frame (`r`): their face, beside it their name in their letters on a label, and when it was. A face stands beside its name, straight, and never over what somebody shows. Gives back what to press to get to them.
    pub(super) fn tag(&mut self, pen: &mut Pen, s: &Suit, name: &str, when: &str, r: [f32; 4]) -> [f32; 4] {
        let [x, y, w, h] = r; self.charm(pen, s, r); let size = (h * 0.42).round(); let small = Look { size: 12.5, ..Look::default() }; let ww = if when.is_empty() { 0.0 } else { pen.kit.ty.measure(when, None, small).0.ceil() + 12.0 };
        let z = (h * 0.8).round().min(h - 8.0); let (tx, th) = (x + (h - z) / 2.0 + z + (h * 0.2).round(), (h * 0.62).round()); let ty = y + ((h - th) / 2.0).round(); let room = x + w - tx - h * if name.chars().count() > 12 { 0.5 } else { 1.15 } - ww - 24.0; let at = [tx + 12.0, ty + ((th - size * 1.25) / 2.0).round(), room];
        let nw = self.rehearse(pen, |a, pen| a.lettered(pen, s, name, at, size)[0]).ceil(); let label = [tx, ty, nw + ww + 24.0, th]; self.tab(pen, s, label); self.lettered(pen, s, name, at, size);
        if ww > 0.0 { let c = s.year.beside(&self.cloth(s)); pen.text(tx + 12.0 + nw + 12.0, ty + th / 2.0 - 9.0, when, None, small, c, 1.0); }
        self.stamp(pen, s, [x + h * 0.5, y + h * 0.5], z, 0.0); [x, y - 4.0, label[0] + label[2] - x, h + 4.0]
    }
    /// A small piece of somebody: their cloth round whatever `what` draws (a story), and along its foot their face beside their name. The picture is left alone. `new`: false for what you have seen, which lies in the dusk. Whoever has no style gets the same on plain paper. Never round their page: that says all of it by itself (stand.rs).
    pub(super) fn piece(&mut self, pen: &mut Pen, i: usize, r: [f32; 4], name: &str, new: bool, what: impl FnOnce(&mut App, &mut Pen, [f32; 4], f32)) {
        let s = self.dressy(i); let t = self.tone(); let p = t.paper; let [x, y, w, h] = r; let m = if s.is_some() { 7.0 } else { 5.0 }; let size = (w * 0.115).clamp(13.0, 18.0).round(); let foot = (size * 2.6).round(); let lit = pen.op; let round = if s.is_some() { 0.0 } else { 16.0 };
        let q = match &s { Some(s) => { if !new || self.house.quiet == 1 { pen.flat(r, p, 0.0, 0, 0.0, None); pen.op *= 0.4; } let q = self.mount(pen, s, r, [m, m, foot], 0.62); pen.op = lit; q } None => { pen.flat(r, t.lift, round, 0, 0.0, None); [x + m, y + m, w - m * 2.0, h - m - foot] } };
        let inner = (round - m).max(0.0); what(self, pen, q, inner); if !new { pen.flat(q, [p[0], p[1], p[2], 0.5], inner, 0, 0.0, None); } self.glow(pen, r, round);
        let z = foot - 9.0; let cy = y + h - foot / 2.0; let lx = x + m + z + 4.0; let th = (size * 1.62).round(); if !new { pen.op *= 0.72; }
        if let Some(s) = &s { let ty = (cy - th / 2.0).round(); let at = [lx + 6.0, ty + ((th - size * 1.25) / 2.0).round(), x + w - m - lx - 11.0]; let nw = self.rehearse(pen, |a, pen| a.lettered(pen, s, name, at, size)[0]).ceil(); self.tab(pen, s, [lx, ty, nw + 11.0, th]); self.lettered(pen, s, name, at, size); self.stamp(pen, s, [x + m + z / 2.0, cy], z, 0.0); }
        else { self.portrait(pen, i, [x + m + 2.0, cy - z / 2.0 + 2.0], z - 4.0, None); self.label(pen, [lx, cy - size * 0.75, x + w - 8.0 - lx], name, size, true, t.ink); } pen.op = lit;
    }
    /// A face in a ring cut out of their cloth: how somebody's style is hinted at wherever they stand. Whoever made none is a face and nothing else. `s`: how large the face is, `on`: what it lies on.
    pub(super) fn worn_face(&mut self, pen: &mut Pen, i: usize, [x, y]: [f32; 2], s: f32, on: Option<[f32; 4]>) {
        if let Some(own) = self.style_of(i) { let k = (s * 0.075).round().max(2.5); let r = [x - k, y - k, s + k * 2.0, s + k * 2.0]; let was = pen.op; if self.house.quiet == 1 { pen.op *= 0.5; } let round = self.round_of(i, s); self.weave(pen, &own, r, [x - s, y - s, s * 4.0, s * 4.0], 0.34, round + k); pen.op = was; let c = on.unwrap_or(self.tone().paper); let e = 1.5; pen.flat([x - e, y - e, s + e * 2.0, s + e * 2.0], c, round + e, 0, 0.0, None); }
        self.portrait(pen, i, [x, y], s, on);
    }
    pub(super) fn trim(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let clip = held(pen, r); s.year.trim(self, pen, s, r); pen.clip = clip; }
    /// Their paper over `r`, for what is read and pressed on it.
    pub(super) fn paper(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let clip = held(pen, r); s.year.paper(self, pen, s, r); pen.clip = clip; }
    /// What their talks stand on.
    pub(super) fn wall(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let clip = held(pen, r); s.year.wall(self, pen, s, r); pen.clip = clip; }
    pub(super) fn panel(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) { s.year.panel(self, pen, s, r) }
    /// A box to press: in the cloth of whoever it is about, else in the app's own, as round as `round`. Under the pointer it is lit in the shape it has.
    pub(super) fn box_to_press(&mut self, pen: &mut Pen, s: Option<&Suit>, r: [f32; 4], round: f32) { match s { Some(s) => self.panel(pen, s, r), None => pen.flat(r, self.tone().lift, round, 0, 0.0, None) } self.glow_in(pen, r, s.map_or((round, 0), |s| s.year.corners()[0])); }
    /// The same on a label, else in this colour. `can`: there is something to press.
    pub(super) fn tab_to_press(&mut self, pen: &mut Pen, s: Option<&Suit>, r: [f32; 4], own: ([f32; 4], f32), can: bool) { match s { Some(s) => self.tab(pen, s, r), None => pen.flat(r, own.0, own.1, 0, 0.0, None) } if can { self.glow_in(pen, r, s.map_or((own.1, 0), |s| s.year.corners()[1])); } }
    pub(super) fn frame_of(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { s.year.frame(self, pen, s, r) }
    pub(super) fn lettered(&mut self, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] { s.year.name(self, pen, s, t, at, size) }
    /// A name with a line of small words under it, which begins at `under`. Where a vowel hangs under a letter the name is a little smaller and a little higher, so that it does not lie on them. Gives back how wide it is, where the line goes, and where the ink of the name ends.
    pub(super) fn titled(&mut self, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32, under: f32) -> [f32; 3] {
        let mut z = size; let mut over = f32::MAX; while over > 2.0 && z >= size * 0.82 { over = at[1] + self.rehearse(pen, |a, pen| a.lettered(pen, s, t, at, z)[2]) - under; if over > 2.0 { z -= 1.0; } }
        let z = z.max(size * 0.82); let up = over.clamp(0.0, 2.0).ceil(); let [w, _, low] = self.lettered(pen, s, t, [at[0], at[1] - up, at[2]], z); let foot = at[1] - up + low; [w, under.max(foot), foot]
    }
    pub(super) fn bubble(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, first: bool, last: bool) { s.year.bubble(self, pen, s, r, me, first, last) }
    pub(super) fn head_of(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let clip = held(pen, r); s.year.head(self, pen, s, r); pen.clip = clip; }
    pub(super) fn foot_of(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) { let clip = held(pen, r); s.year.foot(self, pen, s, r, field); pen.clip = clip; }
    pub(super) fn stamp(&mut self, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) { s.year.stamp(self, pen, s, c, size, rot) }

    /// Who somebody is, the way a card about them starts: the top of their page, their face over its edge, their name in their
    /// own letters and what they wrote about now. The caller has painted `cloth(s).tone.paper` under it and draws it inside
    /// `within(Some(&s), …)`. Gives back how high it is. Without anybody's style it is their face and their name.
    pub(super) fn crown(&mut self, pen: &mut Pen, i: usize, [x, y, w]: [f32; 3], line: &str) -> f32 {
        let s = self.suit(i); let c = self.tone();
        if self.house.quiet == 2 { self.portrait(pen, i, [x + 18.0, y + 20.0], 74.0, Some(c.paper)); self.hot(pen, [x + 18.0, y + 20.0, 74.0, 74.0], Act::Card(i)); let n = self.name(i); self.label(pen, [x + 18.0, y + 108.0, w - 36.0], &n, 18.0, true, c.ink); return 137.0 + if line.is_empty() { 0.0 } else { pen.text(x + 18.0, y + 137.0, line, None, Look { size: 13.5, max: w - 36.0, ..Look::default() }, c.soft, 1.0)[1] }; }
        let (b, f) = ((w * 0.42).round().min(150.0), 74.0); let r = [x, y, w, b]; self.ground(pen, &s, r); self.trim(pen, &s, r);
        let at = [x + 18.0, y + b - f * 0.56]; pen.flat([at[0] - 4.0, at[1] - 4.0, f + 8.0, f + 8.0], c.paper, f / 2.0 + 4.0, 0, 0.0, None); self.hot(pen, r, Act::Card(i)); self.ringed(pen, i, at, f);
        let mut h = b + f * 0.44 + 12.0; let n = self.name(i); h += self.lettered(pen, &s, &n, [x + 18.0, y + h, w - 36.0], 27.0)[1] + 3.0;
        if !line.is_empty() { h += pen.text(x + 18.0, y + h, line, None, Look { size: 13.5, max: w - 36.0, ..Look::default() }, c.soft, 1.0)[1]; } h
    }
    /// A picture of theirs that goes on their banner: the one they hung on their page, else what the year came with.
    /// Their face cut to `r`, or, of somebody who has shown none, the letter their name begins with, set the way their year sets names.
    pub(super) fn likeness(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4], round: f32, fix: Fix, turn: crate::pen::Spin) {
        if !self.house.rooms[s.who].face.is_empty() { let p = self.face(s.who); return pen.art(r, p, None, round, fix, None, turn); }
        let c = self.cloth(s); let (face, on, ink) = s.year.letter(s, &c);
        let t = self.initial(s.who); let look = Look { size: (r[3] * 0.6).round(), ..Look::default() }; let w = pen.kit.ty.measure(&t, Some(face), look).0; pen.flat(r, on, round, 0, 0.0, turn); pen.line(r[0] + (r[2] - w) / 2.0, r[1] + r[3] / 2.0 + look.size * 0.35, &t, face, look, [ink[0], ink[1], ink[2], 1.0], [0.0; 2], None, turn);
    }
    /// The photo they hung in one of these places of their page. Where they hung none it is what the year shows everybody there, if anything:
    /// `or` is a photo the year was made with, of somebody, and only the sample's people have it.
    pub(super) fn hung(&mut self, s: &Suit, slots: &[&str], or: &str) -> Pic {
        let theirs = self.house.rooms[s.who].era.as_ref().and_then(|e| slots.iter().find_map(|k| e.photos.get(*k))).cloned();
        let k = theirs.unwrap_or_else(|| if self.born(s.who) { or.into() } else { warren_page::year(s.year.id()).and_then(|y| y.photos.iter().find(|p| !p.now.is_empty() && slots.contains(&p.id))).map_or(String::new(), |p| p.now.into()) }); self.pic(&k)
    }
}

/// Keeps what is drawn inside `r`. Gives back what it was kept in before. It cuts between two pixels, never through one: there one piece would stop a pixel before another.
pub(super) fn held(pen: &mut Pen, [x, y, w, h]: [f32; 4]) -> [f32; 4] { let (c, px) = (pen.clip, pen.kit.px); let at = |v: f32| (v * px).round() / px; std::mem::replace(&mut pen.clip, [c[0].max(at(x)), c[1].max(at(y)), c[2].min(at(x + w)), c[3].min(at(y + h))]) }
/// Rounds the corners of whatever fills `r`, by laying the colour around it over them.
pub(super) fn corners(pen: &mut Pen, [x, y, w, h]: [f32; 4], round: f32, on: [f32; 4]) { let k = (round * 0.45).ceil() + 1.0; let clip = held(pen, [x, y, w, h]); pen.flat([x - k, y - k, w + k * 2.0, h + k * 2.0], on, round + k, 0, k, None); pen.clip = clip; }
/// The four sides of a border `k` wide inside `r`.
fn sides([x, y, w, h]: [f32; 4], k: f32) -> [[f32; 4]; 4] { [[x, y, w, k], [x, y + h - k, w, k], [x, y + k, k, h - k * 2.0], [x + w - k, y + k, k, h - k * 2.0]] }
/// A border, painted as four lines: a ring as large as a photo is a photo's worth of work for a few pixels.
fn lines(pen: &mut Pen, r: [f32; 4], k: f32, c: [f32; 4]) { for b in sides(r, k) { pen.flat(b, c, 0.0, 0, 0.0, None); } }
fn inside([x, y, w, h]: [f32; 4], k: f32) -> [f32; 4] { [x + k, y + k, w - k * 2.0, h - k * 2.0] }
/// Borders one inside the other, the outer one first. Gives back what is left in the middle.
fn rims(pen: &mut Pen, mut r: [f32; 4], v: &[(f32, [f32; 4])]) -> [f32; 4] { for (k, c) in v { lines(pen, r, *k, *c); r = inside(r, *k); } r }
/// A row of dashes `on` long every `every`, `thick` high.
fn dashes(pen: &mut Pen, [x, y, w]: [f32; 3], thick: f32, on: f32, every: f32, c: [f32; 4]) { for n in 0..(w / every).ceil() as usize { let at = n as f32 * every; pen.flat([x + at, y, on.min(w - at), thick], c, 0.0, 0, 0.0, None); } }
/// A point `d` from `c`, turned with it.
fn turned(c: [f32; 2], d: [f32; 2], rot: f32) -> [f32; 2] { let (s, k) = rot.sin_cos(); [c[0] + d[0] * k - d[1] * s, c[1] + d[0] * s + d[1] * k] }
/// Whether a name comes out so small that it is cut simpler: a line round every letter, and a picture in it, is what makes it theirs when it is large, and at this size it is what stands between somebody and the name. Every year says in its own `name` what is left: the letters and the colours of it always are. A Thai letter has a loop and a mark where a Latin one has a stem (and a Japanese one more than that), so it is small for longer.
fn small(pen: &mut Pen, t: &str, face: &str, look: Look, max: f32) -> bool { fitted(pen, t, face, look, max).size < if t.chars().any(|c| c >= '\u{e00}') { 32.0 } else { 26.0 } }
fn thai(t: &str) -> bool { t.chars().any(|c| ('\u{e00}'..='\u{e7f}').contains(&c)) }
/// The same letters as large as there is room for: down to six tenths of what was asked for and never under what can be read, and after that the name is cut (`words`).
fn fitted(pen: &mut Pen, t: &str, face: &str, look: Look, max: f32) -> Look {
    let mut look = Look { lead: 1.25, ..look }; let (wide, long) = (pen.kit.ty.measure(t, Some(face), look).0, max.max(20.0)); if wide > long { let k = (long / wide).max(0.62).max((12.0 / look.size).min(1.0)); (look.size, look.track) = ((look.size * k * 2.0).floor() / 2.0, look.track * k); } look
}
/// A name with something under its letters: `under` is drawn first, each (dx, dy, colour), then the letters, filled by `cloth` when there is one. As small as it must be to fit. A smaller one stands in the middle of where the large one would. Gives back how wide and how high its line is, and how far under `y` its ink goes: under a Thai letter hangs a vowel.
#[allow(clippy::too_many_arguments)]
fn words(pen: &mut Pen, t: &str, face: &str, [x, y, max]: [f32; 3], look: Look, under: &[(f32, f32, [f32; 4])], ink: [f32; 4], cloth: Option<(Pic, [f32; 4])>) -> [f32; 3] {
    let t = t.replace('\n', " "); let whole = look.size; let look = fitted(pen, &t, face, look, max); let long = max.max(20.0);
    let t = if pen.kit.ty.measure(&t, Some(face), look).0 > long { pen.kit.ty.cut(&t, Some(face), Look { max: long, ..look }, 1).unwrap_or(t) } else { t };
    // letters stand on a line three quarters of the way down their box, whichever language they are
    let base = y + ((whole - look.size) * look.lead / 2.0 + look.size * (look.lead / 2.0 + 0.35)).round();
    for (dx, dy, c) in under { pen.line(x + dx, base + dy, &t, face, look, *c, [0.0; 2], None, None); }
    // what the letters are cut from may still be on its way: until then they are plain, not a hole in their own outline
    if cloth.is_some_and(|c| !(pen.here)(c.0)) { pen.line(x, base, &t, face, look, ink, [0.0; 2], None, None); }
    let [w, h] = pen.line(x, base, &t, face, look, ink, [0.0; 2], cloth, None); let low = base - y + pen.kit.ty.ink(&t, Some(face), look)[1] + under.iter().map(|u| u.1).fold(look.fat, f32::max); [w, h.max(low), low]
}
/// The same colour, dark enough to be read on something pale whichever way it was turned: no more light in it than `most` (white on it reads from 0.17 down).
fn deep(c: [f32; 4], most: f32) -> [f32; 4] { let l = c[0].powf(2.2) * 0.2126 + c[1].powf(2.2) * 0.7152 + c[2].powf(2.2) * 0.0722; let k = (most / l.max(0.001)).powf(1.0 / 2.2).min(1.0); [c[0] * k, c[1] * k, c[2] * k, c[3]] }

#[cfg(feature = "sheet")]
impl App {
    /// Everything somebody wears, on one page: for whoever makes a year. `who` is a room's id.
    pub fn everything(&mut self, who: &str) -> Vec<Scene> {
        let i = self.house.find(who).unwrap_or(0); self.kit(); let (w, h) = (self.w, self.top + self.h + self.foot);
        let items = self.pen(|a, pen| {
            let s = a.suit(i); let c = a.tone(); let cl = a.cloth(&s); pen.flat([0.0, 0.0, w, h], c.paper, 0.0, 0, 0.0, None); let n = a.name(i);
            // a face in a list, a small piece, and the top of a frame
            for (k, z) in [40.0, 46.0, 60.0].into_iter().enumerate() { a.worn_face(pen, i, [24.0 + k as f32 * 66.0, 20.0], z, Some(c.paper)); } let p = a.pic("era/t_closet.jpg");
            a.piece(pen, i, [20.0, 92.0, 92.0, 134.0], &n, true, |_, pen, r, _| pen.art(r, p, None, 0.0, Fix::default(), None, None)); a.piece(pen, i, [128.0, 92.0, 198.0, 134.0], &n, false, |_, pen, r, _| pen.art(r, p, None, 0.0, Fix::default(), None, None));
            // the top of a card
            let r = [20.0, 240.0, 306.0, 128.0]; a.ground(pen, &s, r); a.trim(pen, &s, r); corners(pen, r, 14.0, c.paper);
            for (k, z) in [22.0, 34.0, 46.0].into_iter().enumerate() { let r = [20.0, 386.0 + k as f32 * 62.0, 306.0, 58.0]; pen.flat(r, cl.tone.paper, 0.0, 0, 0.0, None); a.lettered(pen, &s, &if k == 1 { format!("{n} หมวย") } else { n.clone() }, [28.0, r[1] + 4.0, 290.0], z); }
            for k in 0..6 { a.stamp(pen, &s, [44.0 + k as f32 * 52.0, 620.0], [40.0, 52.0, 34.0, 40.0, 40.0, 60.0][k], (k as f32 - 2.5) * 0.09); }
            // a post, and one of words
            let q = a.pic("era/bffs.jpg"); for (r, words) in [([346.0, 24.0, 600.0, 440.0], false), ([980.0, 24.0, 440.0, 230.0], true)] { let m = a.mount(pen, &s, r, [58.0, 16.0, 16.0], 1.0); if words { a.panel(pen, &s, m); pen.text(m[0] + 28.0, m[1] + 28.0, "ฝนตก เหงาจัง who is up", cl.face, Look { size: 26.0, max: m[2] - 56.0, ..Look::default() }, cl.tone.ink, 1.0); } else { let q0 = a.frame_of(pen, &s, m); pen.art(q0, q, None, 0.0, Fix::default(), None, None); } a.tag(pen, &s, &n, "26 นาที", [r[0], r[1], r[2], 58.0]); }
            // a conversation, wide and narrow
            for r in [[346.0, 480.0, 720.0, 420.0], [1086.0, 480.0, 340.0, 420.0]] {
                a.wall(pen, &s, r); a.head_of(pen, &s, [r[0], r[1], r[2], 56.0]); a.portrait(pen, i, [r[0] + 14.0, r[1] + 9.0], 38.0, None); a.lettered(pen, &s, &n, [r[0] + 64.0, r[1] + 8.0, 200.0], 22.0);
                let f = [r[0] + 54.0, r[1] + r[3] - 51.0, r[2] - 110.0, 40.0]; a.foot_of(pen, &s, [r[0], r[1] + r[3] - 62.0, r[2], 62.0], f); pen.text(f[0] + 16.0, f[1] + 9.0, "ส่งข้อความ", None, Look::default(), cl.tone.soft, 1.0); pen.icon([r[0] + 30.0, f[1] + 20.0], icons::IMAGE, 21.0, cl.tone.ink, 1.0); pen.icon([r[0] + r[2] - 28.0, f[1] + 20.0], icons::SEND, 19.0, [cl.accent[0], cl.accent[1], cl.accent[2]], 1.0);
                let mut y = r[1] + 74.0; pen.text(r[0] + r[2] / 2.0, y, "วันนี้", None, Look { size: 12.0, side: Side::Centre, ..Look::default() }, cl.tone.soft, 1.0); y += 26.0;
                for (t, me, first, last) in [("ทำไรอยู่ เพลงดังมะ 5555", false, true, false), ("เอาเราขึ้น top 8 ด้วย", false, false, true), ("ดังมาก แม่เดินมาดูเลย", true, true, true), ("ไม่ขึ้นงอนนะ T_T where r u", false, true, true), ("coming in 10", true, true, false), ("ใส่รองเท้าอยู่", true, false, true)] {
                    let look = Look { size: cl.size, max: r[2] * 0.6, ..Look::default() }; let (tw, th) = pen.kit.ty.measure(t, cl.face, look); let (bw, bh) = (tw.ceil() + cl.pad[0] * 2.0, th + cl.pad[1] * 2.0); let x = if me { r[0] + r[2] - 20.0 - bw } else { r[0] + 58.0 }; y += if first { 12.0 } else { 3.0 };
                    a.bubble(pen, &s, [x, y, bw, bh], me, first, last); pen.text(x + cl.pad[0], y + cl.pad[1], t, cl.face, look, if me { cl.mine } else { cl.theirs }, 1.0); y += bh;
                }
            }
        });
        self.wish(&items); vec![Scene { film: DARK, at: [0.0; 2], size: [w, h], grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items }]
    }
}
