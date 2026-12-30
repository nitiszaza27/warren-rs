//! Where the parts of a year went when their owner moved them, and what they stuck on top. The sums are in engine/page
//! (spot.rs); here they meet the board as it is laid out now, and each thing is drawn the way that year would have.
use super::{era::{hex, hue}, suit::Year, *};
use crate::board::{self, Board, Flow, Shift};
use warren_page::{Box4, Kind, Page, Way};

/// Something that can be taken in hand: a part of the year (`part` is its number on the board), or a thing. Where it is in
/// points of the page: its middle, half its size, how far it is turned.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stood { pub id: String, pub part: Option<usize>, pub g: usize, pub c: [f32; 2], pub half: [f32; 2], pub r: f32, pub z: i32, pub off: bool, /// somebody put it there to be read or pressed
    pub read: bool }
impl Stood {
    /// How far to each side it reaches, turned as it is.
    pub fn reach(&self) -> [f32; 2] { let (s, c) = (self.r.sin().abs(), self.r.cos().abs()); [self.half[0] * c + self.half[1] * s, self.half[0] * s + self.half[1] * c] }
    pub fn over(&self, p: [f32; 2]) -> bool { let (s, c) = self.r.sin_cos(); let d = [p[0] - self.c[0], p[1] - self.c[1]]; (d[0] * c + d[1] * s).abs() <= self.half[0] && (d[1] * c - d[0] * s).abs() <= self.half[1] }
}
/// How a page lies now: what became of each part (`Board::parts` order, empty when none was touched), and everything on it.
#[derive(Clone, Debug, Default)]
pub(super) struct Lay { pub shifts: Vec<Shift>, /// the parts whose picture was made smaller so that it is seen (`Board::faces`)
    pub fit: std::collections::HashSet<usize>, pub all: Vec<Stood>, /// whose strokes were drawn, in that order, and which of the words heard are theirs
    pub drawn: Vec<(String, [usize; 2])> }
impl Lay {
    pub fn find(&self, id: &str, part: bool) -> Option<&Stood> { self.all.iter().find(|s| s.part.is_some() == part && s.id == id) }
    /// How high the first thing begins that somebody put there, over the page's own edge as well.
    pub fn top(&self) -> f32 { self.all.iter().filter(|s| s.g == 0 && !s.off && (s.read || s.part.and_then(|k| self.shifts.get(k)).is_some_and(|s| !s.way.stays()))).map(|s| s.c[1] - s.reach()[1]).fold(0.0, f32::min) }
    /// How far down the page anything reaches.
    pub fn end(&self) -> f32 { self.all.iter().filter(|s| s.g == 0 && !s.off).map(|s| s.c[1] + s.reach()[1]).fold(0.0, f32::max) }
}

/// Where a part of the year `era` lies on the wide page and on `b`, which group it is in there, and its number.
pub(super) fn part_of(era: &str, b: &Board, flow: &Flow, id: &str) -> Option<(Box4, Box4, usize, usize)> {
    let k = b.parts.iter().position(|p| p.id == id)?; let p = &b.parts[k]; let wide = board::of(era)?.parts.iter().find(|p| p.id == id)?.at; Some((wide, flow.at(p.g, p.at, true), p.g, k))
}
/// Where each part went, and everything that lies on it with it.
pub(super) fn shifts(e: &Page, b: &Board, flow: &Flow) -> Vec<Shift> {
    if e.moved.is_empty() && e.phone.is_empty() { return vec![]; } let small = board::of(warren_page::like(&e.id)).is_none_or(|d| !std::ptr::eq(b, d));
    fn one(e: &Page, b: &Board, flow: &Flow, small: bool, k: usize, deep: usize) -> Shift {
        let p = &b.parts[k]; let up = if deep < 4 { p.up.checked_sub(1).filter(|u| *u != k).map(|u| one(e, b, flow, small, u, deep + 1)) } else { None }.unwrap_or_default(); let (m, own) = (e.moved.get(&p.id), e.phone.get(&p.id).filter(|_| small)); if m.is_none() && own.is_none() { return up; }
        // on the phone it goes where it was put there, or else as far as on the desk, for its size
        let Some((wide, here, ..)) = part_of(&e.id, b, flow, &p.id) else { return up }; let way = own.map_or_else(|| m.map_or(Way::default(), |m| Way::of(m, wide, here)), |o| Way::of(o, p.at, here)); let (off, z) = m.map_or((false, 0), |m| (m.off, m.z));
        let (mut way, d) = (way.then(&up.way), crate::settle::taken_back(e, small, &p.id)); (way.t[0], way.t[1]) = (way.t[0] + d[0], way.t[1] + d[1]);
        Shift { way, off: off || up.off, z: if z != 0 { z } else { up.z }, op: up.op }
    }
    (0..b.parts.len()).map(|k| one(e, b, flow, small, k, 0)).collect()
}
/// A picture that is a strip of pictures: how many, how many a second.
pub(super) fn strip(art: &str) -> (u32, f32) { let name = art.strip_prefix("era/").unwrap_or(art); board::all().iter().flat_map(|b| &b.1.art).find(|a| a.0 == name && a.3 > 1).map_or((1, 0.0), |a| (a.3, a.4)) }
/// Letters written by hand never were pixels, not even then.
fn soft(face: &str) -> bool { matches!(face, "hachi" | "yusei" | "mali" | "charm" | "greatvibes") }
pub(super) fn colour(t: &str) -> Option<[f32; 4]> { let h = t.strip_prefix('#')?; let n = u32::from_str_radix(h, 16).ok()?; Some(hex(if h.len() == 3 { let d = |s: u32| ((n >> s) & 15) * 17; (d(8) << 16) | (d(4) << 8) | d(0) } else { n })) }
/// The letters somebody gets who has not chosen any, and their colour.
/// What new letters are cut from there, so that they stand out from what they lie on.
pub(super) fn first_letters(era: &str) -> &'static str { Year::like(era).things(0.0).cut }
/// The same for words that would not be read in it.
pub(super) fn plain_letters(era: &str) -> &'static str { match first_letters(era) { "glitter" | "chrome" => "edge", v => v } }
pub(super) fn first_face(era: &str) -> (&'static str, u32) { Year::like(era).things(0.0).face }

/// So many of those who are on your page now have a plate on it; and what the names of those begin with.
const CALLERS: usize = 3; const HERE: &str = "here ";
/// What a thing is drawn with, besides itself.
struct Hand { year: Year, made: suit::Things, hue: f32, hard: bool, time: f32, song: Option<crate::data::Song>, plays: bool, /// a picture of theirs lies behind the page: words without a rim could be on anything
    over: bool }

impl Hand { fn of(e: &Page) -> Hand { let year = Year::like(&e.id); Hand { year, made: year.things(e.hue), hue: e.hue, hard: false, time: 0.0, song: None, plays: false, over: !e.ground.is_empty() } } }

/// Where the middles of such plates are: the first over the lower edge of the photo, the next ones over or under it, each as near as it finds room. `full`: what is in the way, and how much.
fn beside(p: Box4, sizes: &[[f32; 2]], full: &[(Box4, f32)], [w, foot]: [f32; 2]) -> Vec<[f32; 2]> {
    const GAP: f32 = 4.0; const FAR: f32 = 240.0; let (right, low) = (p[0] + p[2], p[1] + p[3]); let near = [p[0] - FAR, p[1] - 60.0, right + FAR, low + 160.0]; let mut full: Vec<(Box4, f32)> = full.iter().filter(|(r, _)| r[0] < near[2] && r[0] + r[2] > near[0] && r[1] < near[3] && r[1] + r[3] > near[1]).copied().collect(); let mut at: Vec<[f32; 2]> = vec![];
    for (n, [tw, th]) in sizes.iter().enumerate() {
        let (hw, hh) = (tw / 2.0, th / 2.0); let bound = |c: [f32; 2]| [c[0].min(w - 6.0 - hw).max(6.0 + hw), c[1].min(foot - hh).max(6.0 + hh)];
        // where they would be best: in line with the photo, or with the one before
        let best: Vec<[f32; 2]> = if n == 0 { [low, low - hh - 8.0].into_iter().flat_map(|y| [[p[0] + p[2] / 2.0, y], [right - hw + 10.0, y], [p[0] + hw - 10.0, y]]).collect() } else { let (c, s) = (at[n - 1], sizes[n - 1]); let y = (s[1] + th) / 2.0 + GAP; [c[0], c[0] + (tw - s[0]) / 2.0, c[0] - (tw - s[0]) / 2.0].into_iter().flat_map(|x| [[x, c[1] + y], [x, c[1] - y]]).collect() };
        let cost = |c: [f32; 2]| { let r = [c[0] - hw, c[1] - hh, *tw, *th]; let on: f32 = full.iter().map(|(o, bad)| ((r[0] + r[2]).min(o[0] + o[2]) - r[0].max(o[0])).max(0.0) * ((r[1] + r[3]).min(o[1] + o[3]) - r[1].max(o[1])).max(0.0) * bad).sum(); let d = best.iter().map(|b| (b[0] - c[0]).hypot(b[1] - c[1])).fold(f32::MAX, f32::min); on / (tw * th) * 3.5 + d / 400.0 };
        let mut to = (f32::MAX, [0.0; 2]); for c in best.iter().map(|c| bound(*c)) { let k = cost(c); if k < to.0 { to = (k, c); } }
        // (only where one of those is taken it has to be looked for)
        if to.0 > 0.06 { let (nx, ny) = (((near[2] - near[0]) / 14.0) as usize, ((near[3] - near[1]) / 9.0) as usize); for j in 0..=ny { for i in 0..=nx { let c = bound([near[0] + i as f32 * 14.0, near[1] + j as f32 * 9.0]); let k = cost(c) + 0.04; if k < to.0 { to = (k, c); } } } }
        full.push(([to.1[0] - hw - 1.0, to.1[1] - hh - GAP + 1.0, tw + 2.0, th + GAP * 2.0 - 2.0], 2.0)); at.push(to.1);
    } at
}

impl App {
    /// Where everything on somebody's page is, and the strokes of what they added, in the order it was added. `w`: how wide the page is.
    pub(super) fn lay_out(&mut self, pen: &mut Pen, i: usize, e: &Page, b: &Board, flow: &Flow, [w, h, wall]: [f32; 3], scroll: f32, moved: &[[f32; 2]], time: f32, there: &HashMap<String, f32>, mut ways: Vec<Shift>) -> (Lay, Vec<(i32, Vec<Item>)>) {
        let mut l = Lay::default(); if !there.is_empty() && !ways.is_empty() { for (k, p) in b.parts.iter().enumerate() { if let Some(o) = there.get(&format!("part {}", p.id)) { ways[k].op = *o; } } }
        for (k, p) in b.parts.iter().enumerate() {
            let s = ways.get(k).copied().unwrap_or_default(); let r = flow.at(p.g, p.at, true);
            l.all.push(Stood { id: p.id.clone(), part: Some(k), g: p.g, c: s.way.at([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]), half: [r[2] / 2.0 * s.way.s, r[3] / 2.0 * s.way.s], r: s.way.r, z: s.z, off: s.off, read: false });
        }
        let hand = Hand { hard: b.px != 0.0, time, song: self.song_of(i), plays: self.holds(i, "playing"), ..Hand::of(e) }; let mut out = vec![];
        for (t, p) in self.seated(i, e, b) {
            let t = &t; let Some((k, on)) = b.parts.iter().enumerate().find(|(_, o)| o.id == p.on) else { continue }; let g = on.g; let (y, high) = flow.closed(g, on.at, p.y); let (c, tw, r) = crate::settle::seat(&crate::settle::Place { y, ..p }, [on.at[0], on.at[1], on.at[2], high], flow.at(g, on.at, true), &ways.get(k).map_or(Way::default(), |s| s.way));
            let held = self.web.dress.held(&t.id).unwrap_or(tw); let o = b.off(g, [w, h], scroll, moved); let (items, high, drawn) = self.strokes_of(pen, t, &hand, None, [tw, held, r], [c[0] + o[0], c[1] + o[1]], there.get(&t.id).copied().unwrap_or(1.0), [h, wall]);
            let half = [tw / 2.0, high / 2.0]; let s = Stood { id: t.id.clone(), part: None, g, c, half, r, z: t.z, off: false, read: matches!(t.kind, Kind::Words | Kind::Link | Kind::Song) };
            let far = s.reach(); if c[1] + o[1] + far[1] > -40.0 && c[1] + o[1] - far[1] < h + 40.0 { out.push((t.z, items)); l.drawn.push((t.id.clone(), drawn)); } l.all.push(s);
        }
        l.shifts = ways; (l, out)
    }
    /// The strokes of one thing, `tw` wide, its middle at `at` in the window, how high it came out, and which part of what is said aloud is its own.
    fn strokes_of(&mut self, pen: &mut Pen, t: &warren_page::Thing, hand: &Hand, size: Option<[f32; 2]>, [tw, held, r]: [f32; 3], at: [f32; 2], op: f32, [h, wall]: [f32; 2]) -> (Vec<Item>, f32, [usize; 2]) {
        let was = std::mem::take(&mut pen.items); let clip = std::mem::replace(&mut pen.clip, NOCLIP); let natural = size.unwrap_or_else(|| self.natural(pen, t, hand)); let base = held / natural[0]; let px = pen.kit.px;
        // made at the size it has, so its letters are as sharp as the page's own, and then put where it stands
        pen.kit.px = px * base; let told = pen.told(); let full = pen.op; pen.op = full * op; self.stick(pen, t, hand, natural); pen.op = full; pen.kit.px = px;
        let k = tw / natural[0]; pen.clip = clip; pen.carry(0, told, &Way { s: k, r, t: at }, hand.hard, px, [clip[0].max(-1.0), clip[1].max(-1.0), clip[2].min(wall + 1.0), clip[3].min(h + 1.0)]);
        (std::mem::replace(&mut pen.items, was), natural[1] * k, [told, pen.told()])
    }
    /// What things do when they are pressed: a link opens, the song plays, a photo is seen large.
    pub(super) fn stuck_hits(&mut self, i: usize, b: &Board, lay: &Lay, touch: bool, at: &dyn Fn(usize, [f32; 2]) -> [f32; 2], z: f32) {
        let Some(e) = self.house.rooms[i].era.as_ref().map(|e| crate::settle::whole(e).into_owned()) else { return }; let _ = b; let mut v: Vec<(i32, usize)> = e.things.iter().enumerate().map(|(k, t)| (t.z, k)).collect(); v.sort();
        for (_, k) in v { let t = &e.things[k]; let act = match t.kind { Kind::Link => Act::Stuck(k), Kind::Song if self.song_of(i).is_some() => Act::Do(if self.holds(i, "tape") { play::Deed::Play } else { play::Deed::Listen }), Kind::Photo | Kind::Gif => Act::Stuck(k), _ => continue }; if let Some(s) = lay.find(&t.id, false) { self.mark(touch, at(s.g, s.c), s.half.map(|v| v * z), s.r, act); } }
        if i == 0 { for k in self.at_mine() { let id = format!("{HERE}{}", self.house.rooms[k].id); if let Some(s) = lay.find(&id, false) { self.mark(touch, at(s.g, s.c), s.half.map(|v| v * z), s.r, Act::Pop(To::One(k))); } } }
    }
    /// Who is on your page now, the newest first. The server says it of friends only, and not of who is hidden or busy; whoever is no friend any more, or gone, is not shown either.
    pub(super) fn at_mine(&self) -> Vec<usize> { self.net.callers.iter().rev().filter_map(|id| self.house.find(id)).filter(|k| { let r = &self.house.rooms[*k]; *k != 0 && r.bond == Bond::Friend && r.here && !r.busy }).take(CALLERS).collect() }
    #[cfg(test)] pub(super) fn my_own(&self) -> Page { self.house.rooms[0].era.clone().unwrap_or_default() }
    /// Your page with them on it: each on a plate of the year over the lower edge of your photo, or as near to it as they lie on nothing that is to be read, pressed or looked at. They are
    /// there for as long as those people are. Nobody else sees them, they are on no picture of the page, and nothing of them is kept: they are none of its things.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn callers_stand(&mut self, pen: &mut Pen, e: &Page, b: &Board, flow: &Flow, hide: &HashSet<usize>, prints: &HashMap<usize, Box4>, [w, h, wall]: [f32; 3], scroll: f32, moved: &[[f32; 2]], lay: &mut Lay, out: &mut Vec<(i32, Vec<Item>)>) {
        let who = self.at_mine(); if who.is_empty() || self.dressing() { return; } let on = ["photo", "headline", "about"].iter().find_map(|id| b.parts.iter().enumerate().find(|(k, p)| p.id == *id && !lay.shifts.get(*k).is_some_and(|s| s.off))); let Some((k, on)) = on else { return }; let g = on.g;
        let hand = Hand { hard: b.px != 0.0, ..Hand::of(e) }; let says = self.tr(Year::like(&e.id).calls()); let mut all = vec![];
        for i in who {
            let name = self.name(i); let short: String = name.chars().take(18).collect(); let text = says.replace("{}", if short.len() < name.len() { short.trim_end() } else { &name }); let t = warren_page::Thing { id: format!("{HERE}{}", self.house.rooms[i].id), kind: Kind::Link, text, ..Default::default() };
            let (face, l) = button(&hand); let wide = pen.kit.ty.measure(titled(&t), Some(face), l).0.clamp(24.0, 300.0).ceil() + hand.made.pad; all.push((t, [wide.min(b.w - 12.0), hand.made.tall]));
        }
        let a = &*self; let (mut full, me) = b.taken(g, flow, &lay.shifts, &|w: &str| a.holds(0, w), hide, prints); let Some(p) = me.or_else(|| crate::board::went(&lay.shifts, k + 1, flow.at(g, on.at, true))) else { return };
        full.extend(lay.all.iter().filter(|s| s.part.is_none() && s.g == g).map(|s| { let r = s.reach(); ([s.c[0] - r[0], s.c[1] - r[1], r[0] * 2.0, r[1] * 2.0], 1.0) })); full.push(([p[0], p[1], p[2], p[3] * 0.65], 0.8));
        let to = beside(p, &all.iter().map(|t| t.1).collect::<Vec<_>>(), &full, [b.w, h.min(b.tall) * 0.94]); let z = out.iter().map(|o| o.0).max().unwrap_or(0) + 1; let o = b.off(g, [w, h], scroll, moved);
        for ((t, size), c) in all.iter().zip(to) {
            let c = if b.px != 0.0 { [0, 1].map(|k| (c[k] - size[k] / 2.0).round() + size[k] / 2.0) } else { c }; let at = [c[0] + o[0], c[1] + o[1]]; let (items, high, drawn) = self.strokes_of(pen, t, &hand, Some(*size), [size[0], size[0], 0.0], at, 1.0, [h, wall]);
            if at[1] + high > -40.0 && at[1] - high < h + 40.0 { out.push((z, items)); lay.drawn.push((t.id.clone(), drawn)); } lay.all.push(Stood { id: t.id.clone(), part: None, g, c, half: [size[0] / 2.0, high / 2.0], r: 0.0, z, off: false, read: true });
        }
    }
    /// What a thing on the page you are at is called, for whoever listens.
    pub(super) fn stuck_name(&self, k: usize) -> Option<String> {
        let e = self.house.rooms[self.cur()].era.as_ref()?; let all = crate::settle::whole(e); let t = all.things.get(k)?; Some(match t.kind { Kind::Link => format!("{} {}", self.tr("ลิงก์"), titled(t)), Kind::Photo | Kind::Gif => format!("{} {}", self.tr("รูปที่"), all.things[..=k].iter().filter(|t| matches!(t.kind, Kind::Photo | Kind::Gif)).count()), _ => return None })
    }
    pub(super) fn press_stuck(&mut self, k: usize) {
        let i = self.cur(); let Some(t) = self.house.rooms[i].era.as_ref().and_then(|e| crate::settle::whole(e).things.get(k).cloned()) else { return };
        match t.kind { Kind::Link => match self.ours(&t.url).map(String::from) { Some(p) => self.go(&p), None => self.song_up(i, t.url) }, Kind::Photo | Kind::Gif => if let Pic::Photo(n) = self.pic(&t.photo) { self.act(Act::Peek(n)); }, _ => {} }
    }
    /// A thing by itself, no larger than `most` either way: for choosing how it is to look.
    pub(super) fn show_thing(&mut self, pen: &mut Pen, e: &Page, t: &warren_page::Thing, c: [f32; 2], most: f32) {
        let hand = Hand::of(e); let n = self.natural(pen, t, &hand); let k = most / n[0].max(n[1]); let (was, px, clip) = (std::mem::take(&mut pen.items), pen.kit.px, pen.clip); pen.kit.px = px * k; pen.clip = NOCLIP; let told = pen.told(); self.stick(pen, t, &hand, n); pen.kit.px = px; pen.clip = clip; pen.carry(0, told, &Way { s: k, r: 0.0, t: c }, false, px, clip); let mut new = std::mem::replace(&mut pen.items, was); pen.items.append(&mut new);
    }
    pub(super) fn wide_alone(&mut self, e: &Page, t: &warren_page::Thing) -> f32 { let hard = board::of(&e.id).is_some_and(|b| b.px != 0.0); let mut w = 1.0; self.pen(|a, pen| w = a.natural(pen, t, &Hand { hard, ..Hand::of(e) })[0]); w }
    /// How wide and high a thing is before it is made larger or smaller. Everything about it follows from its width, so it looks the same at every size.
    fn natural(&mut self, pen: &mut Pen, t: &warren_page::Thing, h: &Hand) -> [f32; 2] {
        match t.kind {
            Kind::Sticker if t.photo.is_empty() => warren_page::sticker(&t.of).map_or([100.0; 2], |s| [s.w, s.h]),
            Kind::Sticker | Kind::Gif | Kind::Photo => { let p = self.pic(&t.photo); let r = (pen.ratio)(p).clamp(0.45, 2.2); let round = t.of == "round"; let e = frame(t, h); [200.0, if round { 200.0 } else { (200.0 - e.0 * 2.0) / r + e.0 * 2.0 + e.1 }] }
            Kind::Words => { let (text, face, l) = lettering(pen, t, h); let (w, th) = pen.kit.ty.measure(&text, Some(&face), l); let e = if t.of == "edge" { 7.0 } else { 0.0 }; [w.max(6.0) + e * 2.0, th + e * 2.0] }
            Kind::Link => { let (face, l) = button(h); let (pad, tall) = (h.made.pad, h.made.tall);
                // narrow letters get a longer button, not a higher one: the rule for places counts on that height
                [(pen.kit.ty.measure(titled(t), Some(face), l).0.clamp(24.0, 300.0).ceil() + pad).max(tall / crate::settle::tall("link", titled(t), 0.0, 1.0)), tall] }
            Kind::Song => [240.0, h.made.song],
            Kind::Newer => [100.0; 2],
        }
    }
    /// One thing, its middle at nothing, as large as it is by nature.
    fn stick(&mut self, pen: &mut Pen, t: &warren_page::Thing, h: &Hand, [w, th]: [f32; 2]) {
        let at = [-w / 2.0, -th / 2.0, w, th]; let dye = |c: u32| hue(hex(c), h.hue); let own = colour(&t.ink);
        match t.kind {
            Kind::Sticker if t.photo.is_empty() => {
                let Some(s) = warren_page::sticker(&t.of) else { return }; let p = self.pic(s.art); let (n, fps) = strip(s.art); let f = if n > 1 { (h.time * fps) as u32 % n } else { 0 };
                pen.art(at, p, Some([0.0, f as f32 / n as f32, 1.0, 1.0 / n as f32]), 0.0, Fix::default(), None, None); if let Some(m) = t.stamped() { self.slip(pen, at, m); }
            }
            Kind::Sticker => { let p = self.pic(&t.photo); pen.art(at, p, Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix::default(), None, None); }
            Kind::Photo | Kind::Gif => { let p = self.pic(&t.photo); self.print_of(pen, t, h, p, at); }
            Kind::Words => {
                let (text, face, l) = lettering(pen, t, h); let e = if t.of == "edge" { 7.0 } else { 0.0 }; let ink = own.unwrap_or_else(|| dye(h.made.face.1));
                let first = pen.base(&text, &face, l); let (x, y) = (at[0] + e, at[1] + e + first); let mut say = |c: [f32; 4], by: [f32; 2], cloth| { pen.line(x, y, &text, &face, l, c, by, cloth, None); };
                match warren_page::letters(&t.of) {
                    Some(c) if !c.art.is_empty() => {
                        let p = self.pic(&format!("era/{}", c.art)); let z = match c.id { "glitter" => 120.0, "leopard" | "zebra" => 90.0, _ => 160.0 }; let shift = if c.id == "glitter" { [[0.0, 0.0], [23.0, 31.0], [47.0, 12.0]][(h.time * 5.0) as usize % 3] } else { [0.0; 2] };
                        for by in RING { say([1.0; 4], by.map(|v| v * 2.0), None); } let dark = own.unwrap_or_else(|| dye(0x2a0418)); for by in [[1.0, 1.0], [2.0, 2.0]] { say(dark, by, None); } let r = (pen.ratio)(p).max(0.2); pen.line(x, y, &text, &face, l, ink, [0.0; 2], Some((p, [z, z / r, x + shift[0], y + shift[1]])), None);
                    }
                    Some(_) => { for by in RING { say(ink, by.map(|v| v * 5.0), None); } for by in RING { say([1.0; 4], by.map(|v| v * 3.0), None); } say(ink, [0.0; 2], None); }
                    // (some years wrote nothing dark without a white rim)
                    None => { let rim = if h.made.rim && ink[0] + ink[1] + ink[2] < 2.4 { Some([1.0; 4]) } else if h.over { Some(rim_for(ink)) } else { None }; if let Some(c) = rim { for by in RING { say(c, by.map(|v| v * 2.0), None); } } say(ink, [0.0; 2], None); }
                }
            }
            Kind::Link => { let (face, l) = button(h); let base = |s: f32| (s * 0.36).round(); let text = pen.kit.ty.cut(titled(t), Some(face), Look { max: 300.0, ..l }, 1).unwrap_or_else(|| titled(t).to_string()); let tw = pen.kit.ty.measure(&text, Some(face), l).0; h.year.plate(pen, at, h.hue, own); let c = said(h, own); pen.line(((-tw) / 2.0).round(), base(l.size), &text, face, l, c, [0.0; 2], None, None); if h.made.drawn { pen.flat([(-tw / 2.0).round(), base(l.size) + 3.0, tw.round(), 1.0], [c[0], c[1], c[2], 0.35], 0.0, 0, 0.0, None); } }
            Kind::Newer => {} Kind::Song => self.player(pen, t, h, at, own),
        }
    }
    /// A photo the way that year framed one, or the way its owner asked for.
    fn print_of(&mut self, pen: &mut Pen, t: &warren_page::Thing, h: &Hand, p: Pic, at: [f32; 4]) {
        let [x, y, w, th] = at; let (e, foot) = frame(t, h); let pic = [x + e, y + e, w - e * 2.0, th - e * 2.0 - foot]; let own = colour(&t.ink); let white = [1.0; 4];
        match t.of.as_str() {
            "plain" => {}
            "round" => { pen.flat(at, own.unwrap_or(white), w / 2.0, 0, 0.0, None); let i = 5.0; pen.art([x + i, y + i, w - i * 2.0, th - i * 2.0], p, None, w / 2.0, Fix::default(), None, None); return; }
            "print" => { for (g, a) in [(3.0, 0.10), (1.5, 0.16)] { pen.flat([x - g + 1.0, y - g + 3.0, w + g * 2.0, th + g * 2.0], [0.0, 0.0, 0.0, a], 3.0, 0, 0.0, None); } pen.flat(at, own.unwrap_or(hex(0xfbf9f4)), 1.0, 0, 0.0, None); }
            of => (if of == "booth" { Year::BOOTH } else { h.year }).border(pen, at, h.hue, own),
        }
        pen.art(pic, p, None, if t.of.is_empty() { h.made.round } else { 0.0 }, Fix::default(), None, None);
    }
    /// The song, on a player of the year.
    fn player(&mut self, pen: &mut Pen, t: &warren_page::Thing, h: &Hand, at: [f32; 4], own: Option<[f32; 4]>) {
        let [x, y, w, th] = at; let c = said(h, own); let (title, by) = h.song.as_ref().map_or((if t.text.is_empty() { self.tr("ยังไม่ได้ใส่เพลง").to_string() } else { t.text.clone() }, String::new()), |s| (s.title.clone(), s.by.clone())); h.year.plate(pen, at, h.hue, own);
        let k = [x + th / 2.0 + 2.0, 0.0]; let z = 15.0; pen.flat([k[0] - z, -z, z * 2.0, z * 2.0], c, if h.made.square { 0.0 } else { z }, 0, if h.made.drawn { 1.5 } else { 0.0 }, None); let mark = if h.made.drawn { c } else { let o = bar::on(c); [o[0], o[1], o[2], 1.0] };
        // a triangle or two bars, in rows of a point each, which is how a player of the time had them
        if h.plays { for dx in [-5.0, 2.0] { pen.flat([k[0] + dx, -6.0, 3.0, 12.0], mark, 0.0, 0, 0.0, None); } } else { for n in 0..12 { let l = 10.0 - (n as f32 - 5.5).abs() * 1.8; pen.flat([k[0] - 4.0, -6.0 + n as f32, l.max(1.0), 1.0], mark, 0.0, 0, 0.0, None); } }
        let (face, l) = button(h); let l = Look { max: w - th - 20.0, ..l }; let tx = x + th + 6.0; let row = |pen: &mut Pen, y: f32, s: &str, face: &str, l: Look, a: f32| { let s = pen.kit.ty.cut(s, Some(face), l, 1).unwrap_or_else(|| s.to_string()); pen.line(tx, y, &s, face, l, [c[0], c[1], c[2], c[3] * a], [0.0; 2], None, None); };
        row(pen, if by.is_empty() { -1.0 } else { -6.0 }, &title, face, l, 1.0); if !by.is_empty() { row(pen, 8.0, &by, face, Look { size: (l.size - 2.0).max(8.0), ..l }, 0.75); } let long = w - th - 20.0; pen.flat([tx, y + th - 12.0, long, 2.0], [c[0], c[1], c[2], 0.3], 0.0, 0, 0.0, None);
        let far = if h.plays && self.tune.length > 0.0 { (self.tune.at / self.tune.length).clamp(0.0, 1.0) } else { 0.0 }; if far > 0.0 { pen.flat([tx, y + th - 12.0, (long * far).round(), 2.0], c, 0.0, 0, 0.0, None); }
    }
}
const RING: [[f32; 2]; 8] = [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0], [-0.71, -0.71], [0.71, -0.71], [-0.71, 0.71], [0.71, 0.71]];
/// Black or white, whichever is further from these letters: with it round them they are read on any picture.
fn rim_for(ink: [f32; 4]) -> [f32; 4] { let l = |c: f32| if c <= 0.04 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }; if 0.2126 * l(ink[0]) + 0.7152 * l(ink[1]) + 0.0722 * l(ink[2]) > 0.179 { [0.0, 0.0, 0.0, 1.0] } else { [1.0; 4] } }
/// How thick the edge round a photo is, and how much more of it there is at the foot.
fn frame(t: &warren_page::Thing, h: &Hand) -> (f32, f32) { match t.of.as_str() { "plain" => (0.0, 0.0), "round" => (5.0, 0.0), "print" => (10.0, 26.0), "booth" => (Year::BOOTH.things(0.0).edge, 0.0), _ => (h.made.edge, 0.0) } }
/// Whose frame a sticker booth had: any year can have one hung on its page.
fn titled(t: &warren_page::Thing) -> &str { if t.text.trim().is_empty() { t.url.split("//").nth(1).unwrap_or(&t.url).split('/').next().unwrap_or("") } else { t.text.trim() } }
/// Words with their lines ended, which letters they are in, and how those are set: one line as long as it is while that is
/// about twenty letters, rows of that length after.
fn lettering(pen: &mut Pen, t: &warren_page::Thing, h: &Hand) -> (String, String, Look) {
    let face = if t.face.is_empty() { h.made.face.0 } else { &t.face }; let size = 30.0; let l = Look { size, lead: 1.24, hard: h.hard && !soft(face), ..Look::default() }; let text = t.text.trim_end();
    let long = pen.kit.ty.measure(text, Some(face), l).0; let (text, lead) = if long > size * 12.0 { (pen.kit.ty.rows(text, Some(face), Look { max: size * 11.0, ..l }), 1.34) } else { (text.to_string(), 1.24) }; let side = if text.contains('\n') { Side::Centre } else { Side::Left }; (text, face.to_string(), Look { side, lead, ..l })
}
/// The letters on a button of the year.
fn button(h: &Hand) -> (&'static str, Look) { let (face, size, hard) = h.made.button; (face, Look { size, hard, ..Look::default() }) }
/// What is written on it.
fn said(h: &Hand, own: Option<[f32; 4]>) -> [f32; 4] { match own { Some(c) if h.made.drawn => c, Some(c) => { let o = bar::on(c); [o[0], o[1], o[2], 1.0] } None => h.made.ink } }
