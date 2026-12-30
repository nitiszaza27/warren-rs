//! Where things lie on a page as it is drawn. The answer is the one of engine/page (settle.rs), which the server and the front door give too.
use super::*;
use crate::{board::{self, Board}, settle::{self, Place}};
use std::{hash::{Hash, Hasher}, rc::Rc};
use warren_page::{Page, Thing};

/// Everything the places follow from, as a number.
fn mark(e: &Page, small: bool) -> u64 {
    let mut h = std::hash::DefaultHasher::new(); let f = |v: &[f32], h: &mut std::hash::DefaultHasher| for v in v { v.to_bits().hash(h); }; (&e.id, small, e.count()).hash(&mut h);
    for t in &e.things { (&t.id, &t.on, &t.text, &t.of, t.photo.is_empty(), t.loose).hash(&mut h); f(&[t.x, t.y, t.w, t.r], &mut h); if small && let Some(p) = t.on_phone(&e.id) { p.on.hash(&mut h); f(&[p.x, p.y, p.w, p.r], &mut h); } }
    for (k, m) in e.moved.iter().chain(e.phone.iter().filter(|_| small)) { (k, m.off).hash(&mut h); f(&[m.x, m.y, m.s, m.r], &mut h); } for l in &e.links { (&l.url, &l.title).hash(&mut h); } h.finish()
}
impl App {
    /// Where everything on this page is on this board, worked out once for as long as nothing changes.
    pub(super) fn places(&mut self, e: &Page, b: &Board) -> Rc<Vec<Place>> {
        if e.things.is_empty() && e.links.is_empty() { return Rc::default(); } let small = board::of(warren_page::like(&e.id)).is_none_or(|d| !std::ptr::eq(b, d)); let m = mark(e, small); if let Some(v) = self.web.places.get(&m) { return v.clone(); }
        let v = Rc::new(settle::on_page(e, small)); if self.web.places.len() > 60 { self.web.places.clear(); } self.web.places.insert(m, v.clone()); v
    }
    /// The things on a page and where each is now, also while the page is on its way to another one.
    pub(super) fn seated(&mut self, i: usize, e: &Page, b: &Board) -> Vec<(Thing, Place)> {
        let all = settle::whole(e); let way = self.web.glide.get(&i).map(|g| (g.0.shown().into_owned(), g.1)).filter(|g| g.0.id == e.id).zip(self.house.rooms[i].era.as_ref().map(|t| t.shown().into_owned()));
        let find = |v: &[Place], id: &str| v.iter().find(|p| p.id == id).cloned(); let Some(((from, since), to)) = way else { let v = self.places(e, b); return all.things.iter().filter_map(|t| Some((t.clone(), find(&v, &t.id)?))).collect() };
        let k = 1.0 - (1.0 - ((self.time - since) / keep::GLIDE).clamp(0.0, 1.0)).powi(3); let (a, z) = (self.places(&from, b), self.places(&to, b)); let l = |a: f32, b: f32| a + (b - a) * k;
        all.things.iter().filter_map(|t| Some((t.clone(), match (find(&a, &t.id), find(&z, &t.id)) { (Some(a), Some(z)) if a.on == z.on => Place { x: l(a.x, z.x), y: l(a.y, z.y), w: l(a.w, z.w), r: l(a.r, z.r), ..z }, (_, Some(z)) => Place { w: t.w / to.thing(&t.id).map_or(t.w, |o| o.w).max(1.0) * z.w, ..z }, (Some(a), None) => a, _ => return None }))).collect()
    }
    /// The middles of all things, on the page as it was laid out, and how far they reach up and down. While it is dressed an empty place is there whole when something lies on it: it does not shrink and grow under a hand.
    pub(super) fn lying(&mut self, i: usize, e: &Page, b: &Board) -> Vec<(usize, [f32; 2], f32)> { let whole = i == 0 && self.dressing(); self.seated(i, e, b).into_iter().filter_map(|(t, p)| { let o = b.parts.iter().find(|o| o.id == p.on)?; let c = [o.at[0] + o.at[2] / 2.0 + p.x, o.at[1] + o.at[3] / 2.0 + p.y]; Some((o.g, c, if whole { f32::INFINITY } else { settle::loose(&t, (c, p.w, p.r), true).half[1] })) }).collect() }
}
