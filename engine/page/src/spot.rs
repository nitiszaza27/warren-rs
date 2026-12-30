//! Where a part or a thing is. The top of lib.rs says it in words.
use crate::{Moved, Thing, Year, year};

/// left, top, width, height
pub type Box4 = [f32; 4];
pub(crate) fn middle(b: Box4) -> [f32; 2] { [b[0] + b[2] / 2.0, b[1] + b[3] / 2.0] }

/// Made larger, turned, and put somewhere else: `p` becomes `s · turn(p, r) + t`. What is on a part goes its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way { pub s: f32, pub r: f32, pub t: [f32; 2] }
impl Default for Way { fn default() -> Way { Way { s: 1.0, r: 0.0, t: [0.0; 2] } } }
fn turn(p: [f32; 2], r: f32) -> [f32; 2] { if r == 0.0 { return p; } let (n, c) = r.sin_cos(); [p[0] * c - p[1] * n, p[0] * n + p[1] * c] }
impl Way {
    /// How a part goes that lies at `here` (and at `wide` on the wide page) when it was moved like this.
    pub fn of(m: &Moved, wide: Box4, here: Box4) -> Way {
        let (c, k) = (middle(here), ratio(wide, here)); let q = turn([c[0] * m.s, c[1] * m.s], m.r); Way { s: m.s, r: m.r, t: [c[0] + m.x * k[0] - q[0], c[1] + m.y * k[1] - q[1]] }
    }
    pub fn at(&self, p: [f32; 2]) -> [f32; 2] { let q = turn([p[0] * self.s, p[1] * self.s], self.r); [q[0] + self.t[0], q[1] + self.t[1]] }
    pub fn back(&self, p: [f32; 2]) -> [f32; 2] { let q = turn([p[0] - self.t[0], p[1] - self.t[1]], -self.r); [q[0] / self.s, q[1] / self.s] }
    /// This one first, then `o`.
    pub fn then(&self, o: &Way) -> Way { Way { s: self.s * o.s, r: self.r + o.r, t: o.at(self.t) } }
    pub fn stays(&self) -> bool { *self == Way::default() }
}
/// How much larger a part is here than on the wide page, across and down.
pub fn ratio(wide: Box4, here: Box4) -> [f32; 2] { [here[2] / wide[2].max(1.0), here[3] / wide[3].max(1.0)].map(|k| if (k - 1.0).abs() < 0.001 { 1.0 } else { k.clamp(0.1, 10.0) }) }
fn swell(k: f32) -> f32 { k.clamp(0.45, 1.3) }

/// The part a thing belongs to in this year, how far from its middle it stands, and whether it goes where the part goes.
pub fn home(era: &str, t: &Thing) -> Option<(&'static str, [f32; 2], bool)> {
    let y = year(era)?; if t.on.is_empty() { let p = nearest(y, [t.x, t.y])?; let c = middle(p.1); return Some((p.0, [t.x - c[0], t.y - c[1]], false)); }
    if let Some(p) = y.part(&t.on) { return Some((p.id, [t.x, t.y], true)); }
    // this year has no such part: on the photo, which all of them have, and not further off than its edge
    let p = y.part("photo")?; let most = |v: f32, side: f32| v.clamp(-side / 2.0 - 30.0, side / 2.0 + 30.0); Some((p.id, [most(t.x, p.at[2]), most(t.y, p.at[3])], true))
}
/// The part nearest to a point of the wide page.
pub fn nearest(y: &'static Year, p: [f32; 2]) -> Option<(&'static str, Box4)> {
    let far = |b: Box4| { let d = |v: f32, a: f32, w: f32| (a - v).max(v - a - w).max(0.0); d(p[0], b[0], b[2]).hypot(d(p[1], b[1], b[3])) };
    y.parts.iter().filter(|q| !q.fixed).min_by(|a, b| (far(a.at), a.at[2] * a.at[3]).partial_cmp(&(far(b.at), b.at[2] * b.at[3])).unwrap_or(std::cmp::Ordering::Equal)).map(|q| (q.id, q.at))
}
/// A thing on a page: its middle, how wide it is, how far it is turned. `wide` and `here`: its part's box on the wide page and on this one, `way` the way that part goes, `from` how far it stands from the part's middle, `most` how wide the page is.
pub fn place(t: &Thing, from: [f32; 2], wide: Box4, here: Box4, way: &Way, most: f32) -> ([f32; 2], f32, f32) {
    let (c, k) = (middle(here), ratio(wide, here)); (way.at([c[0] + from[0] * k[0], c[1] + from[1] * k[1]]), (t.w * swell(k[0]) * way.s).min(most), t.r + way.r)
}
/// The other way round: what a thing has to say to be here.
pub fn unplace(at: [f32; 2], w: f32, r: f32, wide: Box4, here: Box4, way: &Way) -> ([f32; 2], f32, f32) {
    let (c, k) = (middle(here), ratio(wide, here)); let p = way.back(at); ([(p[0] - c[0]) / k[0], (p[1] - c[1]) / k[1]], w / swell(k[0]) / way.s, r - way.r)
}
