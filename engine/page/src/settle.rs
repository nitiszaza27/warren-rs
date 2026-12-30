//! Where things go that nobody has put there: on the other size of a page, in a year that is worn for the first time, or
//! stuck on by somebody's AI without a word about where. What a hand did stays as it is.
//!
//! One rule. A thing stays where it would have been as long as it covers nothing there that it did not cover where somebody
//! put it. Else it goes to the nearest place that is free, a little smaller if that helps. The same page gives the same
//! answer in the app, on the server and in a browser: nothing is measured, all of it follows from the boxes. What was added
//! later never moves what was there before.
//!
//! `places` is the answer for a page: every thing on it, those a hand put there too. `settle` is the rule itself. What each year has in the way, on
//! both sizes, is in engine/eras/sizes.json (`sizes`), written from the boards by a test of warren-core.
use crate::{Box4, Kind, Page, Thing, Way, home, place, unplace, year};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, sync::OnceLock};

/// Something that is not to be covered. `of`: the part it is in. `bad`: how bad it is to lie on all of it; 1 for words, a button, a face.
#[derive(Clone, Debug, PartialEq)]
pub struct Full { pub of: String, pub at: [f32; 4], pub bad: f32 }
/// One size of one year. Both edges are left, top, right, bottom: `all` of it, and `edge`, between which its parts are (new things go there).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet { pub all: [f32; 4], pub edge: [f32; 4], pub full: Vec<Full> }
/// A thing: its middle, how far it reaches to each side, whether somebody put it on this very page, and how small it may become (1: not at all).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose { pub c: [f32; 2], pub half: [f32; 2], pub put: bool, pub least: f32 }

/// So little covered is nothing; so much may hang over the edge.
const LITTLE: f32 = 0.08;
const OVER: f32 = 0.12;
/// What is told as covered. The rule weighs a little of it against going further, so this is more than what it calls nothing.
const TOLD: f32 = 0.17;
/// How far a thing goes to be all free, in points.
const FAR: f32 = 900.0;
const STEP: f32 = 12.0;
/// How far over and under a part that does not scroll something of it may be.
const ROUND: f32 = 260.0;
/// What somebody put on a corner on the phone stays on that corner on a desk, unless it lies on more than this there.
const CORNER: f32 = 0.45;
/// So wide is the strip beside the parts of a wide page.
const BESIDE: f32 = 190.0;
/// Left of this is what nobody has put anywhere: two of those do not lie on each other because somebody wanted it so.
const NOWHERE: f32 = -9000.0;

fn cut(c: [f32; 2], h: [f32; 2], [x, y, w, t]: [f32; 4]) -> f32 { ((c[0] + h[0]).min(x + w) - (c[0] - h[0]).max(x)).max(0.0) * ((c[1] + h[1]).min(y + t) - (c[1] - h[1]).max(y)).max(0.0) }
/// How much of the smaller one of the two lies on the other.
fn on(c: [f32; 2], h: [f32; 2], b: [f32; 4]) -> f32 { let small = (h[0] * h[1] * 4.0).min(b[2] * b[3]); if small <= 0.0 { 0.0 } else { cut(c, h, b) / small } }
/// Wherever it was put, two thirds of it are on the page: a sliver at the edge is nothing anybody can read or take in hand.
fn in_sight([x, y, r, b]: &[f32; 4], c: [f32; 2], h: [f32; 2]) -> [f32; 2] { let k = |v: f32, a: f32, z: f32, h: f32| { let (lo, hi) = (a + h / 3.0, z - h / 3.0); if lo > hi { (a + z) / 2.0 } else { v.clamp(lo, hi) } }; [k(c[0], *x, *r, h[0]), k(c[1], *y, *b, h[1])] }
/// The same for something a hand holds, on its part: where it will be seen when it is let go there.
pub fn held_in(e: &Page, phone: bool, t: &Thing, p: Place) -> Place {
    let Some(s) = sizes(&e.id) else { return p }; let here = if phone { &s.phone } else { &s.wide }; let half = |c, w, r| loose(t, (c, w, r), true).half;
    let Some(k) = here.part(&p.on) else { let c = in_sight(&here.sheet.all, [p.x, p.y], half([p.x, p.y], p.w, p.r)); return Place { x: c[0], y: c[1], ..p } };
    let (b, way) = (here.parts[k].at, here.way(e, &s.wide, k, 0).0); let (c, w, r) = seat(&p, b, b, &way); let to = in_sight(&here.sheet.all, c, half(c, w, r)); if to == c { return p; } let (at, ..) = unseat(to, w, r, b, b, &way); Place { x: at[0], y: at[1], ..p }
}
/// How far a part that was moved is taken back, so that as much of it is seen. What on it stands goes with it.
pub fn taken_back(e: &Page, phone: bool, part: &str) -> [f32; 2] {
    if e.moved.is_empty() && e.phone.is_empty() { return [0.0; 2]; } let Some(s) = sizes(&e.id) else { return [0.0; 2] }; let here = if phone { &s.phone } else { &s.wide }; here.part(part).map_or([0.0; 2], |k| here.back(&here.went(e, &s.wide, k, 0).0, k))
}
fn boxed(c: [f32; 2], h: [f32; 2]) -> [f32; 4] { [c[0] - h[0], c[1] - h[1], h[0] * 2.0, h[1] * 2.0] }
/// How much of each part of a page a thing covers.
pub fn covers<'a>(s: &'a Sheet, c: [f32; 2], half: [f32; 2]) -> Vec<(&'a str, f32)> {
    let mut v: Vec<(&str, f32)> = vec![]; for f in &s.full { let much = on(c, half, f.at) * f.bad; if much > 0.0 { match v.iter_mut().find(|o| o.0 == f.of) { Some(o) => o.1 += much, None => v.push((&f.of, much)) } } } v
}

/// Where everything goes on `here`: its middle, and how much smaller it is. `was`: the page where somebody put these things, and where on it.
pub fn settle(here: &Sheet, things: &[Loose], was: Option<(&Sheet, &[Loose])>) -> Vec<([f32; 2], f32)> {
    let mut at: Vec<([f32; 2], f32)> = things.iter().map(|t| (t.c, 1.0)).collect(); let mut there: Vec<usize> = (0..things.len()).filter(|n| things[*n].put).collect();
    for n in (0..things.len()).filter(|n| !things[*n].put) {
        let t = things[n]; let mine = was.and_then(|(s, v)| v.get(n).map(|t| (covers(s, t.c, t.half), t)));
        // what it lay on before it may lie on here, as much as it did
        let may = |of: &str| mine.as_ref().and_then(|m| m.0.iter().find(|o| o.0 == of)).map_or(0.0, |o| o.1);
        let near: Vec<([f32; 4], f32)> = there.iter().map(|k| { let h = things[*k].half.map(|v| v * at[*k].1); (boxed(at[*k].0, h), was.and_then(|(_, v)| Some((v.get(n)?, v.get(*k)?))).map_or(0.0, |(a, b)| if a.c[0] < NOWHERE || b.c[0] < NOWHERE { 0.0 } else { on(a.c, a.half, boxed(b.c, b.half)) })) }).collect();
        let bad = |c: [f32; 2], h: [f32; 2]| -> f32 {
            let out = 1.0 - cut(c, h, [here.all[0], here.all[1], here.all[2] - here.all[0], here.all[3] - here.all[1]]) / (h[0] * h[1] * 4.0).max(1.0);
            covers(here, c, h).iter().map(|(of, much)| (much - may(of)).max(0.0)).sum::<f32>() + near.iter().map(|(b, lay)| (on(c, h, *b) - lay - LITTLE).max(0.0)).sum::<f32>() + (out - OVER).max(0.0) * 4.0
        };
        if bad(t.c, t.half) > LITTLE {
            let mut best = (f32::MAX, t.c, 1.0);
            for s in [1.0, 0.85, 0.7] { if s < t.least { break; }
                let h = t.half.map(|v| v * s); let (l, r) = (here.edge[0] + h[0], here.edge[2] - h[0]); let (top, end) = (here.edge[1] + h[1], here.edge[3] - h[1]); let mid = (here.edge[0] + here.edge[2]) / 2.0;
                let xs = if r > l { ((r - l) / STEP) as usize + 1 } else { 1 }; let from = (t.c[1] - FAR).max(top); let ys = (((t.c[1] + FAR).min(end) - from) / STEP).max(0.0) as usize + 1;
                for j in 0..ys { for i in 0..xs {
                    let c = [if r > l { l + i as f32 * STEP } else { mid }, from + j as f32 * STEP]; let cost = (c[0] - t.c[0]).hypot(c[1] - t.c[1]) / FAR + (1.0 - s) * 0.4; if cost >= best.0 { continue; }
                    let cost = cost + bad(c, h) * 2.5; if cost < best.0 { best = (cost, c, s); }
                } }
            }
            at[n] = (best.1, best.2);
        }
        there.push(n);
    }
    at
}

/// How much of the last of these is on something, when it is there.
fn crowded(s: &Sheet, all: &[Loose], (c, k): ([f32; 2], f32)) -> f32 { let Some((t, others)) = all.split_last() else { return 0.0 }; let h = t.half.map(|v| v * k); covers(s, c, h).iter().map(|o| o.1).sum::<f32>() + others.iter().map(|o| on(c, h, boxed(o.c, o.half))).sum::<f32>() }
/// For what finds no room where it belongs: all of the page, and on a desk a strip beside its parts as well, which most windows show.
fn wider(mut s: Sheet) -> Sheet { s.edge[2] = (s.edge[2] + BESIDE).min(s.all[2] - 24.0).max(s.edge[2]); s }

/// A part of a year on one size of it. `up`: the part it lies on, counted from 1. `fixed`: it does not scroll with the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Bit { pub id: String, pub at: Box4, pub up: usize, pub fixed: bool }
/// One size of a year: its parts as it laid them out, and what is in the way there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Size { pub parts: Vec<Bit>, pub sheet: Sheet }
/// Where a thing is on one size of a year. `on` is always a part that is there. `x` and `y` go from the middle of its box in `Size::parts` to
/// the thing's own middle, in points of that layout, before the part was moved. `seat` says where that is on the page as it is drawn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Place { pub id: String, pub on: String, pub x: f32, pub y: f32, pub w: f32, pub r: f32 }

/// Words are seldom as long as those the year came with, so a part is drawn higher or lower than it was laid out. What lies on it goes along; what lies beside it keeps its distance. (From `h` to `now`, and back.)
fn along(y: f32, h: f32, now: f32) -> f32 { if y.abs() * 2.0 <= h && h > 0.0 { y * now / h } else { y + (now - h) / 2.0 * y.signum() } }
/// Where a thing is on the page as it is drawn: its middle, how wide, how far turned. `laid`: the box of its part in `Size::parts`; `drawn`: that box now, before the part went its `way`.
pub fn seat(p: &Place, laid: Box4, drawn: Box4, way: &Way) -> ([f32; 2], f32, f32) { let c = mid(drawn); (way.at([c[0] + p.x, c[1] + along(p.y, laid[3], drawn[3])]), p.w * way.s, p.r + way.r) }
/// The other way round: x, y, w and r of something on this part that was put there by a hand.
pub fn unseat(at: [f32; 2], w: f32, r: f32, laid: Box4, drawn: Box4, way: &Way) -> ([f32; 2], f32, f32) { let (c, p) = (mid(drawn), way.back(at)); ([p[0] - c[0], along(p[1] - c[1], drawn[3], laid[3])], w / way.s, r - way.r) }

impl Size {
    fn part(&self, id: &str) -> Option<usize> { self.parts.iter().position(|p| p.id == id) }
    /// The way part number `k` went, with everything it lies on. On the phone it goes where it was put there, or else as far as on the desk, for its size.
    pub(crate) fn way(&self, e: &Page, desk: &Size, k: usize, deep: usize) -> (Way, bool) { let (mut w, off) = self.went(e, desk, k, deep); let id = &self.parts[k].id; if !e.moved.contains_key(id) && (std::ptr::eq(self, desk) || !e.phone.contains_key(id)) { return (w, off); } let d = self.back(&w, k); (w.t[0], w.t[1]) = (w.t[0] + d[0], w.t[1] + d[1]); (w, off) }
    /// (one that hangs over the edge by itself may do so as far as it did)
    fn back(&self, w: &Way, k: usize) -> [f32; 2] {
        let p = &self.parts[k]; if w.stays() { return [0.0; 2]; } let (b, was) = (p.at, mid(p.at)); let c = w.at(was); let to = in_sight(&self.sheet.all, c, reach(b[2] * w.s, b[3] * w.s, w.r)); let first = in_sight(&self.sheet.all, was, [b[2] / 2.0, b[3] / 2.0]);
        // (what does not scroll stands in the window, whose height is not the page's)
        [0, 1].map(|i| { if i == 1 && p.fixed { return 0.0; } let over = was[i] - first[i]; let d = to[i] - c[i]; if d * over < 0.0 { d.signum() * (d.abs() - over.abs()).max(0.0) } else { d } })
    }
    fn went(&self, e: &Page, desk: &Size, k: usize, deep: usize) -> (Way, bool) {
        let p = &self.parts[k]; let own = (!std::ptr::eq(self, desk)).then(|| e.phone.get(&p.id)).flatten().map(|m| Way::of(m, p.at, p.at)); let up = p.up.checked_sub(1).filter(|u| *u != k && deep < 4).map_or((Way::default(), false), |u| self.way(e, desk, u, deep + 1)); let off = e.moved.get(&p.id).is_some_and(|m| m.off); if let Some(w) = own { return (w.then(&up.0), off || up.1); } let Some((m, wide)) = e.moved.get(&p.id).and_then(|m| Some((m, desk.parts[desk.part(&p.id)?].at))) else { return up };
        (Way::of(m, wide, p.at).then(&up.0), m.off || up.1)
    }
    /// The part nearest to a point, when the parts went their ways: one that scrolls with the page, is not put away, and is there on the desk too.
    fn nearest(&self, desk: &Size, ways: &[(Way, bool)], to: [f32; 2]) -> Option<usize> {
        let far = |k: &usize| { let ((w, _), b) = (ways[*k], self.parts[*k].at); let (m, h) = (w.at(mid(b)), reach(b[2] * w.s, b[3] * w.s, w.r)); (((to[0] - m[0]).abs() - h[0]).max(0.0).hypot(((to[1] - m[1]).abs() - h[1]).max(0.0)), h[0] * h[1]) };
        (0..self.parts.len()).filter(|k| !self.parts[*k].fixed && !ways[*k].1 && desk.part(&self.parts[*k].id).is_some()).min_by(|a, b| far(a).partial_cmp(&far(b)).unwrap_or(std::cmp::Ordering::Equal))
    }
    /// A part that is not put away, for something that needs another one: where its owner says something about themselves, or shows themselves, before the rest.
    fn shown(&self, desk: &Size, ways: &[(Way, bool)]) -> Option<usize> { let on = |k: &usize| !ways[*k].1 && desk.part(&self.parts[*k].id).is_some(); ["about", "photo", "picture", "headline"].iter().filter_map(|i| self.part(i)).chain(0..self.parts.len()).filter(on).find(|k| !self.parts[*k].fixed).or_else(|| (0..self.parts.len()).find(on)) }
    /// What is in the way when the parts went theirs.
    fn now(&self, ways: &[(Way, bool)]) -> Sheet {
        let mut s = self.sheet.clone(); s.full.retain(|f| self.part(&f.of).is_none_or(|k| !ways[k].1));
        for f in &mut s.full { if let Some(k) = self.part(&f.of) { let (w, [x, y, fw, fh]) = (ways[k].0, f.at); if !w.stays() { let (c, h) = (w.at([x + fw / 2.0, y + fh / 2.0]), reach(fw * w.s, fh * w.s, w.r)); f.at = boxed(c, h); } } } s
    }
}
fn mid(b: Box4) -> [f32; 2] { [b[0] + b[2] / 2.0, b[1] + b[3] / 2.0] }

/// How wide the button of a link is that says this.
pub fn button(text: &str) -> f32 { (text.chars().count().max(6) as f32 * 9.0 + 40.0).clamp(110.0, 260.0) }
/// The page with its whole list of links on it. One that is only in the list is a thing like the others: it begins under what its owner says about themselves, and goes where there is room, until somebody takes it in hand.
pub fn whole(e: &Page) -> std::borrow::Cow<'_, Page> {
    let own = |u: &str| e.things.iter().any(|t| t.kind == Kind::Link && t.url == u); let Some(year) = year(&e.id).filter(|_| e.links.iter().any(|l| !own(&l.url))) else { return std::borrow::Cow::Borrowed(e) };
    let p = year.slot("about").and_then(|s| year.part(s.part)).filter(|p| !p.fixed).or_else(|| year.part("photo")); let (on, y) = p.map_or((String::new(), 200.0), |p| (p.id.to_string(), p.at[3] / 2.0 + 20.0)); let (n, mut all) = (e.count(), e.clone());
    for (k, l) in e.links.iter().filter(|l| !own(&l.url)).enumerate() { all.things.push(Thing { id: format!("t{}", n + 1 + k as u32), kind: Kind::Link, on: on.clone(), y, w: button(&l.title), text: l.title.clone(), url: l.url.clone(), ..Thing::default() }); } std::borrow::Cow::Owned(all)
}

/// A thing as the rule sees it: its middle, and how far it reaches.
pub fn loose(t: &Thing, (c, w, r): ([f32; 2], f32, f32), put: bool) -> Loose {
    let (kind, ratio) = match t.kind { Kind::Sticker if t.photo.is_empty() => ("sticker", crate::sticker(&t.of).map_or(1.0, |s| s.h / s.w.max(1.0))), Kind::Words => ("words", 1.0), Kind::Link => ("link", 1.0), Kind::Song => ("song", 1.0), _ => ("photo", 1.0) };
    // a sticker is no box, its corners are empty; and a link has to be read
    let soft = if t.kind == Kind::Sticker { 0.85 } else { 1.0 }; Loose { c, half: reach(w, tall(kind, &t.text, ratio, w), r).map(|v| v * soft), put, least: if t.kind == Kind::Link { 1.0 } else { 0.7 } }
}

/// Where everything on a page is: on a desk, or, with `phone`, there. `put`: did somebody put this one on this very size?
pub fn places(e: &Page, desk: &Size, phone: Option<&Size>, put: &dyn Fn(&str) -> bool) -> Vec<Place> { placed(e, desk, phone, put, false) }
/// `every`: also what is away with its part, where it would be.
fn placed(e: &Page, desk: &Size, phone: Option<&Size>, put: &dyn Fn(&str) -> bool, every: bool) -> Vec<Place> {
    let (all, here) = (whole(e), phone.unwrap_or(desk)); let ways = |s: &Size| -> Vec<(Way, bool)> { (0..s.parts.len()).map(|k| s.way(e, desk, k, 0)).collect() }; let (now, then) = (ways(here), ways(desk));
    // where it would be: its middle, how wide, how far turned, and the part it is measured from
    let lies = |s: &Size, ways: &[(Way, bool)], t: &Thing| -> Option<([f32; 2], f32, f32, usize)> {
        if let Some(p) = t.on_phone(&e.id).filter(|_| !std::ptr::eq(s, desk)) && let Some(k) = s.part(&p.on) { let b = s.parts[k].at; let (c, w, r) = seat(&Place { x: p.x, y: p.y, w: p.w, r: p.r, ..Place::default() }, b, b, &ways[k].0); return Some((c, w, r, k)); }
        // nobody ever put it anywhere on a desk, but on the phone somebody did: the same corner of the same part
        if t.loose && std::ptr::eq(s, desk) && let Some(p) = mirrored(&e.id, t) && let Some(k) = s.part(&p.on) { let b = s.parts[k].at; let (c, w, r) = seat(&Place { x: p.x, y: p.y, w: p.w, r: p.r, ..Place::default() }, b, b, &ways[k].0); return Some((c, w, r, k)); }
        let (id, from, goes) = home(&e.id, t)?; let k = s.part(id).filter(|_| desk.part(id).is_some()).or_else(|| s.part("photo"))?; let wide = desk.parts[desk.part(&s.parts[k].id)?].at; let way = if goes { ways[k].0 } else { Way::default() }; let (c, w, r) = place(t, from, wide, s.parts[k].at, &way, s.sheet.all[2]); Some((c, w, r, k))
    };
    let (mut v, mut mine, mut were, mut held) = (vec![], vec![], vec![], vec![]);
    for t in &all.things {
        let Some((mut c, w, mut r, mut k)) = lies(here, &now, t) else { continue }; let mut listed = e.thing(&t.id).is_none();
        // what stood on a part goes away with it, and comes back with it. A link does not: its owner put away the box, not the link, so it goes under another one
        if now[k].1 && !every { let Some(o) = (t.kind == Kind::Link).then(|| here.shown(desk, &now)).flatten() else { continue }; let b = here.parts[o].at; (c, r, k, listed) = (now[o].0.at([b[0] + b[2] / 2.0, b[1] + b[3] + 20.0]), 0.0, o, true); }
        let fixed = here.parts[k].fixed; let own = !listed && put(&t.id); let c = in_sight(&here.sheet.all, c, loose(t, (c, w, r), own).half);
        let own = own || !listed && t.loose && std::ptr::eq(here, desk) && mirrored(&e.id, t).is_some() && crowded(&here.now(&now), &[loose(t, (c, w, r), false)], (c, 1.0)) <= CORNER; held.push((fixed, own)); mine.push(loose(t, (c, w, r), fixed || own));
        were.push(lies(desk, &then, t).filter(|l| !listed && !t.loose && !then[l.3].1).map_or(Loose { c: [NOWHERE - 1.0; 2], ..mine[mine.len() - 1] }, |(c, w, r, _)| loose(t, (c, w, r), true))); v.push((t.id.clone(), c, w, r, k));
    }
    let to = if mine.iter().all(|l| l.put) { mine.iter().map(|l| (l.c, 1.0)).collect() } else { settle(&here.now(&now), &mine, phone.is_some().then(|| desk.now(&then)).as_ref().map(|s| (s, &were[..]))) };
    let mut to: Vec<([f32; 2], f32)> = to;
    // what is on a part that does not scroll stays on it. There too they make room for each other, around the part
    for n in (0..v.len()).filter(|n| held[*n] == (true, false)).collect::<Vec<_>>() {
        let there: Vec<usize> = (0..v.len()).filter(|k| held[*k].0 && (held[*k].1 || *k < n)).collect(); let mut all: Vec<Loose> = there.iter().map(|k| Loose { c: to[*k].0, half: mine[*k].half.map(|h| h * to[*k].1), ..mine[*k] }).collect();
        let (k, one) = (v[n].4, Loose { put: false, ..mine[n] }); let ((way, _), b, mut sheet) = (now[k], here.parts[k].at, here.now(&now)); let (m, h) = (way.at(mid(b)), reach(b[2] * way.s, b[3] * way.s, way.r)); let (a, o) = (sheet.all, one.half);
        sheet.edge = [(m[0] - h[0] - o[0]).max(a[0]), (m[1] - h[1] - ROUND).max(a[1]), (m[0] + h[0] + o[0]).min(a[2]), (m[1] + h[1] + ROUND).min(a[3])]; all.push(one); if let Some(q) = settle(&sheet, &all, None).last() { to[n] = *q; }
        // no room beside it: then on the page that scrolls, where there is some
        if crowded(&sheet, &all, to[n]) > LITTLE {
            let page = wider(here.now(&now)); let mut all: Vec<Loose> = (0..v.len()).filter(|k| *k != n && (!held[*k].0 || held[*k].1 || *k < n)).map(|k| Loose { c: to[k].0, half: mine[k].half.map(|h| h * to[k].1), ..mine[k] }).collect(); all.push(one);
            if let Some(q) = settle(&page, &all, None).last().filter(|q| crowded(&page, &all, **q) <= LITTLE) { to[n] = *q; held[n].0 = false; }
        }
    }
    v.into_iter().zip(to).enumerate().map(|(n, ((id, c, w, r, k), (to, s)))| {
        // one that went somewhere else belongs to the part nearest to it there
        let k = if to == c || held[n].0 { k } else { here.nearest(desk, &now, to).unwrap_or(k) };
        let b = here.parts[k].at; let (at, w, r) = unplace(to, w * s, r, b, b, &now[k].0); Place { id, on: here.parts[k].id.clone(), x: at[0], y: at[1], w, r }
    }).collect()
}

/// Both sizes of a year. `from`: how wide a window has to be for the wide one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sizes { pub from: f32, pub wide: Size, pub phone: Size }
pub fn sizes(year: &str) -> Option<&'static Sizes> {
    #[cfg(feature = "trial")] if let Some(s) = TRIAL.get() { return s.get(year); }
    static S: OnceLock<BTreeMap<String, Sizes>> = OnceLock::new(); S.get_or_init(|| read(&serde_json::from_str(include_str!("../../eras/sizes.json")).unwrap_or(Value::Null))).get(year)
}
#[cfg(feature = "trial")] thread_local! { static TRIAL: std::cell::Cell<Option<&'static BTreeMap<String, Sizes>>> = const { std::cell::Cell::new(None) }; }
/// In place of `sizes.json`, as `years::trial`.
#[cfg(feature = "trial")] pub fn trial(v: Option<&Value>) { TRIAL.set(v.map(|v| &*Box::leak(Box::new(read(v))))); }
fn read(v: &Value) -> BTreeMap<String, Sizes> {
    let four = |v: &Value| [0, 1, 2, 3].map(|n| v[n].as_f64().unwrap_or(0.0) as f32); let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let size = |v: &Value| { let parts = list(&v["parts"]); let id = |p: &Value| p["id"].as_str().unwrap_or("").to_string(); let up = |p: &Value| p["on"].as_str().and_then(|on| parts.iter().position(|q| q["id"] == on)).map_or(0, |n| n + 1);
        let full = list(&v["full"]).iter().map(|f| Full { of: f[0].as_str().unwrap_or("").into(), at: [1, 2, 3, 4].map(|n| f[n].as_f64().unwrap_or(0.0) as f32), bad: f[5].as_f64().unwrap_or(1.0) as f32 }).collect();
        Size { parts: parts.iter().map(|p| Bit { id: id(p), at: four(&p["at"]), up: up(p), fixed: p["fixed"].as_bool().unwrap_or(p["fixed"].as_i64() == Some(1)) }).collect(), sheet: Sheet { all: four(&v["all"]), edge: four(&v["edge"]), full } } };
    v.as_object().into_iter().flatten().map(|(y, v)| (y.clone(), Sizes { from: v["from"].as_f64().unwrap_or(0.0) as f32, wide: size(&v["wide"]), phone: size(&v["phone"]) })).collect()
}
/// The box of a part on the phone's page of a year, where that has it.
pub fn small(year: &str, part: &str) -> Option<Box4> { let s = &sizes(year)?.phone; Some(s.parts[s.part(part)?].at) }
/// What something lies on, by the names `years()` has: parts of the year with words, a face or a button under it, and other things. Not what it only
/// touches. The year's parts are as high as the year laid them out.
pub struct Under<'a> { e: &'a Page, here: &'static Size, ways: Vec<(Way, bool)>, sheet: Sheet, at: Vec<Place> }
impl<'a> Under<'a> {
    pub fn new(e: &'a Page, phone: bool) -> Option<Under<'a>> { let s = sizes(&e.id)?; let here = if phone { &s.phone } else { &s.wide }; let ways: Vec<(Way, bool)> = (0..here.parts.len()).map(|k| here.way(e, &s.wide, k, 0)).collect(); Some(Under { e, here, sheet: here.now(&ways), ways, at: on_page(e, phone) }) }
    fn lies(&self, id: &str) -> Option<([f32; 2], [f32; 2])> { let (t, q) = (self.e.thing(id)?, self.at.iter().find(|q| q.id == id)?); let k = self.here.part(&q.on)?; let b = self.here.parts[k].at; let (c, w, r) = seat(q, b, b, &self.ways[k].0); let l = loose(t, (c, w, r), true); Some((l.c, l.half)) }
    fn parts(sheet: &Sheet, c: [f32; 2], h: [f32; 2]) -> impl Iterator<Item = String> { covers(sheet, c, h).into_iter().filter(|(of, much)| !of.is_empty() && *much > TOLD).map(|v| v.0.to_string()).collect::<Vec<_>>().into_iter() }
    pub fn thing(&self, id: &str) -> Vec<String> { let Some((c, h)) = self.lies(id) else { return vec![] }; Self::parts(&self.sheet, c, h).chain(self.e.things.iter().filter(|t| t.id != id && self.lies(&t.id).is_some_and(|(d, g)| on(c, h, boxed(d, g)) > TOLD)).map(|t| t.id.clone())).collect() }
    pub fn part(&self, id: &str) -> Vec<String> {
        let Some(k) = self.here.part(id).filter(|k| !self.ways[*k].1) else { return vec![] }; let (w, b) = (self.ways[k].0, self.here.parts[k].at); let tied = |a: usize, b: usize| { let mut k = a; for _ in 0..5 { if k == b { return true; } match self.here.parts[k].up { 0 => break, u => k = u - 1 } } false };
        // (some lie on each other because the year has them so)
        let own: Vec<String> = Self::parts(&self.here.sheet, mid(b), [b[2] / 2.0, b[3] / 2.0]).collect();
        Self::parts(&self.sheet, w.at(mid(b)), reach(b[2] * w.s, b[3] * w.s, w.r)).filter(|o| !own.contains(o) && self.here.part(o).is_some_and(|o| !tied(o, k) && !tied(k, o))).collect()
    }
}
/// Where everything on a page is, on the desk or on the phone.
pub fn on_page(e: &Page, phone: bool) -> Vec<Place> {
    let Some(s) = sizes(&e.id) else { return vec![] }; places(e, &s.wide, phone.then_some(&s.phone), &|id| e.thing(id).is_some_and(|t| if phone { t.on_phone(&e.id).is_some() } else { !t.loose })).into_iter().map(|q| Place { x: crate::round(q.x, 100.0), y: crate::round(q.y, 100.0), w: crate::round(q.w, 100.0), r: crate::round(q.r, 10000.0), ..q }).collect()
}

/// Where a thing that was put somewhere on the phone would be on the wide page: at the same spot of the same part, for its size.
pub(crate) fn mirrored(year: &str, t: &Thing) -> Option<crate::Put> {
    let (p, s) = (t.on_phone(year)?, sizes(year)?); let (wide, here) = (s.wide.parts[s.wide.part(&p.on)?].at, s.phone.parts[s.phone.part(&p.on)?].at); let m = mid(here);
    let (at, w, r) = unplace([m[0] + p.x, m[1] + p.y], p.w, p.r, wide, here, &Way::default()); Some(crate::Put { on: p.on.clone(), x: crate::round(at[0], 10.0), y: crate::round(at[1], 10.0), w: crate::round(w, 10.0), r, ..Default::default() })
}
/// Where this thing would be on that size if nothing were in its way.
pub(crate) fn plain(e: &Page, id: &str, phone: bool) -> Option<Place> { let s = sizes(&e.id)?; placed(e, &s.wide, phone.then_some(&s.phone), &|_| true, true).into_iter().find(|q| q.id == id) }
/// A place for something new that covers nothing, or as little as can be, near where it says it is. `stay`: at the part it is on, because that was asked
/// for. It is as wide as it says. None: it cannot be said.
pub(crate) fn new(e: &Page, t: &Thing, stay: bool) -> Option<Place> {
    let u = Under::new(e, false)?; let k = u.here.part(&t.on)?; let (b, way) = (u.here.parts[k].at, u.ways[k].0); let (c, w, r) = seat(&Place { x: t.x, y: t.y, w: t.w, r: t.r, ..Place::default() }, b, b, &way);
    let mut all: Vec<Loose> = e.things.iter().filter_map(|t| u.lies(&t.id)).map(|(c, half)| Loose { c, half, put: true, least: 1.0 }).collect(); all.push(Loose { least: 1.0, ..loose(t, (c, w, r), false) });
    // round the part, half over its edge at most
    let mut sheet = u.sheet.clone(); if stay { let (m, h) = (way.at(mid(b)), reach(b[2] * way.s, b[3] * way.s, way.r)); let (o, a) = (w * 0.5, sheet.all); sheet.edge = [(m[0] - h[0] - o).max(a[0]), (m[1] - h[1] - o).max(a[1]), (m[0] + h[0] + o).min(a[2]), (m[1] + h[1] + o).min(a[3])]; }
    let (mut to, _) = *settle(&sheet, &all, None).last()?; let mut stay = stay;
    // nothing is free there: then as near as something is
    let much = crowded(&sheet, &all, (to, 1.0)); if much > LITTLE { let page = wider(u.sheet.clone()); if let Some(q) = settle(&page, &all, None).last().filter(|q| crowded(&page, &all, **q) < much * 0.5) { (to, stay) = (q.0, false); } }
    let k = if stay || to == c { k } else { u.here.nearest(u.here, &u.ways, to).unwrap_or(k) }; let (b, way) = (u.here.parts[k].at, u.ways[k].0); let (at, w, r) = unseat(to, w, r, b, b, &way); Some(Place { id: t.id.clone(), on: u.here.parts[k].id.clone(), x: at[0], y: at[1], w, r })
}

/// How high a thing is that is `w` wide, near enough to know what it covers. `kind` as in the document; `ratio`: a sticker's height by its width.
pub fn tall(kind: &str, text: &str, ratio: f32, w: f32) -> f32 {
    // marks over and under a letter take no room beside it, and Japanese letters take twice as much
    let long = |l: &str| l.chars().map(|c| match c as u32 { 0x300..=0x36f | 0xe31 | 0xe34..=0xe3a | 0xe47..=0xe4e | 0xfe00..=0xfe0f | 0x200d => 0.0, 0x2e80..=0x9fff | 0xf900..=0xfaff | 0xff00..=0xff60 | 0x1f000.. => 1.8, _ => 1.0 }).sum::<f32>();
    match kind {
        "sticker" => w * ratio, "song" => w * 0.23, "link" => w * 28.0 / (long(text).max(2.0) * 9.0 + 28.0),
        "words" => w * text.lines().count().max(1) as f32 * 1.3 / (text.lines().map(long).fold(1.0, f32::max) * 0.56), /* (most photos stand, and nobody tells the page how high theirs is) */ "photo" => w * 1.2, _ => w,
    }
}
/// How far something reaches to each side when it is turned.
pub fn reach(w: f32, h: f32, r: f32) -> [f32; 2] { let (s, c) = (r.sin().abs(), r.cos().abs()); [(w * c + h * s) / 2.0, (w * s + h * c) / 2.0] }

#[cfg(test)]
mod tests {
    #[test] fn two_that_lay_on_each_other_still_do_and_nobody_else_does() {
        let s = Sheet { all: [0.0, 0.0, 400.0, 800.0], edge: [0.0, 0.0, 400.0, 800.0], full: vec![] }; let a = Loose { c: [200.0, 300.0], half: [40.0; 2], put: false, least: 0.7 }; let b = Loose { c: [215.0, 310.0], ..a };
        let was = [Loose { c: [700.0, 300.0], put: true, ..a }, Loose { c: [715.0, 310.0], put: true, ..a }]; assert_eq!(settle(&s, &[a, b], Some((&s, &was))), [(a.c, 1.0), (b.c, 1.0)]); let to = settle(&s, &[a, b], None); assert_eq!(to[0], (a.c, 1.0)); assert!(on(to[1].0, [40.0 * to[1].1; 2], boxed(a.c, a.half)) <= LITTLE, "{to:?}");
    }
    #[test] fn a_thing_gets_smaller_for_a_narrow_place_and_a_link_does_not() {
        // nothing is free but a gap of 70, and this is 80 wide
        let full = [0.0, 235.0].map(|x| Full { of: "about".into(), at: [x, 0.0, 165.0, 800.0], bad: 1.0 }).to_vec(); let s = Sheet { all: [0.0, 0.0, 400.0, 800.0], edge: [0.0, 0.0, 400.0, 800.0], full }; let t = Loose { c: [120.0, 300.0], half: [40.0; 2], put: false, least: 0.7 };
        let (c, k) = settle(&s, &[t], None)[0]; assert!(k == 0.85 && (c[0] - 200.0).abs() < STEP, "{c:?} {k}"); let (c, k) = settle(&s, &[Loose { least: 1.0, ..t }], None)[0]; assert!(k == 1.0 && (c[0] - 200.0).abs() < STEP, "{c:?} {k}");
    }
    use super::*;
    fn full(of: &str, at: [f32; 4]) -> Full { Full { of: of.into(), at, bad: 1.0 } }
    fn loose(c: [f32; 2], half: [f32; 2]) -> Loose { Loose { c, half, put: false, least: 0.7 } }
    fn phone() -> Sheet { Sheet { all: [0.0, 0.0, 390.0, 1200.0], edge: [10.0, 0.0, 380.0, 1200.0], full: vec![full("title", [20.0, 40.0, 350.0, 40.0]), full("about", [20.0, 300.0, 350.0, 200.0])] } }

    #[test] fn what_lies_beside_a_part_keeps_its_distance_and_what_lies_on_it_goes_along() {
        let (laid, way) = ([10.0, 500.0, 370.0, 200.0], Way { s: 1.2, r: 0.2, t: [5.0, 9.0] }); let at = |y: f32, h: f32| seat(&Place { y, w: 50.0, ..Place::default() }, laid, [10.0, 500.0, 370.0, h], &Way::default()).0[1];
        assert_eq!((at(120.0, 80.0), at(-120.0, 80.0), at(50.0, 80.0)), (600.0, 480.0, 560.0)); assert_eq!(at(100.0, 80.0), 580.0);
        for h in [80.0, 200.0, 420.0] { for y in [-160.0, -100.0, -30.0, 0.0, 70.0, 100.0, 190.0] { let drawn = [10.0, 500.0, 370.0, h]; let (c, w, r) = seat(&Place { x: 30.0, y, w: 50.0, r: 0.1, ..Place::default() }, laid, drawn, &way); let (p, w, r) = unseat(c, w, r, laid, drawn, &way); assert!((p[0] - 30.0).abs() < 0.01 && (p[1] - y).abs() < 0.01 && (w - 50.0).abs() < 0.01 && (r - 0.1).abs() < 0.001, "{h} {y}: {p:?}"); } }
    }
    #[test] fn what_covers_nothing_stays() { let s = phone(); let t = loose([200.0, 200.0], [60.0, 60.0]); assert_eq!(settle(&s, &[t], None), [([200.0, 200.0], 1.0)]); }
    #[test] fn what_lies_on_words_goes_to_the_nearest_free_place() {
        let s = phone(); let v = settle(&s, &[loose([200.0, 330.0], [60.0, 40.0])], None); let (c, k) = v[0]; assert!(covers(&s, c, [60.0 * k, 40.0 * k]).iter().map(|o| o.1).sum::<f32>() <= LITTLE, "{v:?}"); assert!((c[1] - 330.0).abs() < 120.0, "not further than it has to: {v:?}");
    }
    #[test] fn what_somebody_put_on_words_may_lie_on_the_same_words() {
        let (s, w) = (phone(), Sheet { all: [0.0, 0.0, 1440.0, 900.0], edge: [100.0, 0.0, 900.0, 900.0], full: vec![full("about", [400.0, 300.0, 400.0, 100.0])] }); let t = loose([200.0, 330.0], [60.0, 40.0]);
        assert_eq!(settle(&s, &[t], Some((&w, &[Loose { c: [600.0, 340.0], ..t }]))), [([200.0, 330.0], 1.0)], "meant to be there"); assert!(settle(&s, &[t], Some((&w, &[Loose { c: [1200.0, 340.0], ..t }])))[0].0 != [200.0, 330.0], "it was beside them");
    }
    #[test] fn things_do_not_heap_up_and_what_is_new_moves_nobody() {
        let s = phone(); let v: Vec<Loose> = (0..6).map(|_| loose([200.0, 200.0], [55.0, 45.0])).collect(); let a = settle(&s, &v, None); assert_eq!(a[..5], settle(&s, &v[..5], None)[..]);
        for (n, x) in a.iter().enumerate() { for y in &a[..n] { let h = |k: f32| [55.0 * k, 45.0 * k]; assert!(on(x.0, h(x.1), boxed(y.0, h(y.1))) <= LITTLE * 2.0 + 0.01, "{a:?}"); } }
    }
    #[test] fn nothing_leaves_the_page() { let s = phone(); for x in [-300.0, 0.0, 385.0, 900.0] { let (c, k) = settle(&s, &[loose([x, 700.0], [90.0, 60.0])], None)[0]; assert!(c[0] - 90.0 * k >= -25.0 && c[0] + 90.0 * k <= 415.0, "{x}: {c:?} {k}"); } }
    #[test] fn what_a_hand_put_there_stays_and_others_give_way() { let s = phone(); let t = loose([200.0, 400.0], [60.0, 40.0]); let v = settle(&s, &[Loose { c: [200.0, 200.0], ..t }, Loose { c: [200.0, 200.0], put: true, ..t }], None); assert_eq!(v[1], ([200.0, 200.0], 1.0)); assert!(v[0].0 != [200.0, 200.0]); }
    #[test] fn what_nobody_put_anywhere_does_not_lie_on_each_other() {
        // two links that are only in the list, and two stickers that came along from another year where they lay on each other
        let page = |y: &str, ops: Value| crate::edit_json(&Page { id: y.into(), ..Page::default() }.json(), &ops.to_string()).doc; let sticker = serde_json::json!({ "do": "add", "thing": { "kind": "sticker", "of": crate::stickers()[0].id, "on": "photo", "x": 0, "y": 0, "w": 90 } });
        for y in crate::years() { let other = if y.id == "2007" { "1998" } else { "2007" };
            for (what, e) in [("links", page(y.id, serde_json::json!([{ "do": "link", "title": "my insta", "url": "https://a.example" }, { "do": "link", "title": "my tiktok", "url": "https://b.example" }]))), ("loose", page(other, serde_json::json!([sticker, sticker, { "do": "wear", "id": y.id }])))] {
                let (all, s) = (whole(&e), sizes(y.id).unwrap()); assert_eq!(all.things.len(), 2, "{} {what}", y.id);
                for phone in [false, true] {
                    let here = if phone { &s.phone } else { &s.wide }; let v: Vec<Loose> = on_page(&e, phone).iter().map(|q| { let b = here.parts[here.part(&q.on).unwrap()].at; super::loose(all.thing(&q.id).unwrap(), seat(q, b, b, &Way::default()), true) }).collect();
                    assert_eq!(v.len(), 2); let much = on(v[0].c, v[0].half, boxed(v[1].c, v[1].half)); assert!(much <= TOLD, "{} {what} phone: {phone}: {much} {v:?}", y.id);
                }
            }
        }
    }
    #[test] fn heights_are_near_enough() { assert!((tall("link", "my insta", 0.0, 112.0) - 30.0).abs() < 6.0); assert!((tall("sticker", "", 0.5, 100.0) - 50.0).abs() < 0.1); assert!(tall("words", "ที่นี่", 0.0, 100.0) > tall("words", "here we go", 0.0, 100.0)); }
}
