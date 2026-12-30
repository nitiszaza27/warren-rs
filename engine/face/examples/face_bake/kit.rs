//! What our own pictures are made with: solids that are walked up to (signed distances), a lamp, a sky and a camera. Only how light a point is comes out,
//! because that is all a look sees (../../src/looks.rs). Nothing here ships: a picture is made once, looked at, and kept.
#![allow(dead_code)]
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct V { pub x: f32, pub y: f32, pub z: f32 }
/// x to the right, y up, z towards who looks
pub const fn v(x: f32, y: f32, z: f32) -> V { V { x, y, z } }
impl Add for V { type Output = V; fn add(self, o: V) -> V { v(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V { type Output = V; fn sub(self, o: V) -> V { v(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Neg for V { type Output = V; fn neg(self) -> V { v(-self.x, -self.y, -self.z) } }
impl Mul<f32> for V { type Output = V; fn mul(self, k: f32) -> V { v(self.x * k, self.y * k, self.z * k) } }
impl V {
    pub fn dot(self, o: V) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn unit(self) -> V { self * (1.0 / self.len().max(1e-9)) }
    pub fn cross(self, o: V) -> V { v(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn abs(self) -> V { v(self.x.abs(), self.y.abs(), self.z.abs()) }
    pub fn max(self, k: f32) -> V { v(self.x.max(k), self.y.max(k), self.z.max(k)) }
    /// turned about an axis, in radians: the thing turns the other way
    pub fn rx(self, a: f32) -> V { let (s, c) = a.sin_cos(); v(self.x, self.y * c - self.z * s, self.y * s + self.z * c) }
    pub fn ry(self, a: f32) -> V { let (s, c) = a.sin_cos(); v(self.x * c + self.z * s, self.y, self.z * c - self.x * s) }
    pub fn rz(self, a: f32) -> V { let (s, c) = a.sin_cos(); v(self.x * c - self.y * s, self.x * s + self.y * c, self.z) }
    /// the left half is the right one, mirrored
    pub fn both(self) -> V { v(self.x.abs(), self.y, self.z) }
}
pub fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
/// 0 below `a`, 1 above `b`, smooth between (also the other way about)
pub fn step(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

// ---- solids: how far a point is from one; below 0 is inside
pub fn ball(p: V, r: f32) -> f32 { p.len() - r }
pub fn egg(p: V, r: V) -> f32 { let (a, b) = (v(p.x / r.x, p.y / r.y, p.z / r.z), v(p.x / r.x / r.x, p.y / r.y / r.y, p.z / r.z / r.z)); let k = a.len(); k * (k - 1.0) / b.len().max(1e-6) }
/// half sizes, and how round its edges are
pub fn block(p: V, half: V, r: f32) -> f32 { let q = p.abs() - half + v(r, r, r); q.max(0.0).len() + q.x.max(q.y).max(q.z).min(0.0) - r }
/// from a to b, `r` thick
pub fn rod(p: V, a: V, b: V, r: f32) -> f32 { cone(p, a, b, r, r) }
/// the same, thick at a and thin at b
pub fn cone(p: V, a: V, b: V, ra: f32, rb: f32) -> f32 { let (pa, ba) = (p - a, b - a); let h = (pa.dot(ba) / ba.dot(ba).max(1e-9)).clamp(0.0, 1.0); (pa - ba * h).len() - mix(ra, rb, h) }
/// lies flat in x and y, its hole looks at us
pub fn ring(p: V, big: f32, small: f32) -> f32 { let q = (p.x.hypot(p.y) - big).hypot(p.z); q - small }
/// a drum whose flat side looks at us
pub fn coin(p: V, r: f32, half: f32, round: f32) -> f32 { let (a, b) = (p.x.hypot(p.y) - r + round, p.z.abs() - half + round); a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - round }
/// a flat shape (its own distance `d` in x and y) given a thickness, with round edges
pub fn thick(d: f32, z: f32, half: f32, round: f32) -> f32 { let (a, b) = (d + round, z.abs() - half + round); a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - round }
/// a flat shape blown up like a balloon: `tall` in its middle
pub fn puffed(d: f32, z: f32, tall: f32, soft: f32) -> f32 { let h = tall * (1.0 - (1.0 + (d / soft).clamp(-1.0, 0.0)).powi(2)).max(0.0).sqrt(); if d > 0.0 { d.hypot(z) } else { (z.abs() - h) * 0.6 } }

// ---- flat shapes, in x and y
pub fn disc2(x: f32, y: f32, r: f32) -> f32 { x.hypot(y) - r }
pub fn box2(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 { let (a, b) = (x.abs() - w + r, y.abs() - h + r); a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - r }
pub fn line2(x: f32, y: f32, a: [f32; 2], b: [f32; 2], r: f32) -> f32 { let (px, py, bx, by) = (x - a[0], y - a[1], b[0] - a[0], b[1] - a[1]); let h = ((px * bx + py * by) / (bx * bx + by * by).max(1e-9)).clamp(0.0, 1.0); (px - bx * h).hypot(py - by * h) - r }
/// any shape with straight edges
pub fn poly2(x: f32, y: f32, p: &[[f32; 2]]) -> f32 { let mut d = f32::MAX; let mut s = 1.0; let n = p.len(); let mut j = n - 1; for i in 0..n { let (ex, ey, wx, wy) = (p[j][0] - p[i][0], p[j][1] - p[i][1], x - p[i][0], y - p[i][1]); let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0); let (bx, by) = (wx - ex * t, wy - ey * t); d = d.min(bx * bx + by * by); let c = [y >= p[i][1], y < p[j][1], ex * wy > ey * wx]; if c.iter().all(|c| *c) || c.iter().all(|c| !*c) { s = -s; } j = i; } s * d.sqrt() }
/// `points` points, from `far` to `near` the middle; the first one up
pub fn star2(x: f32, y: f32, points: usize, far: f32, near: f32) -> f32 { let n = points * 2; let p: Vec<[f32; 2]> = (0..n).map(|i| { let a = i as f32 / n as f32 * std::f32::consts::TAU; let r = if i % 2 == 0 { far } else { near }; [a.sin() * r, a.cos() * r] }).collect(); poly2(x, y, &p) }
/// about 1 high and wide, its middle near 0
pub fn heart2(x: f32, y: f32) -> f32 { let (x, y) = (x.abs(), y + 0.5); if y + x > 1.0 { return (x - 0.25).hypot(y - 0.75) - 0.35355; } let a = x * x + (y - 1.0) * (y - 1.0); let m = 0.5 * (x + y).max(0.0); let b = (x - m) * (x - m) + (y - m) * (y - m); a.min(b).sqrt() * (x - y).signum() }

// ---- put together
pub fn join(a: f32, b: f32) -> f32 { a.min(b) }
/// as if they had melted into each other over `k`
pub fn melt(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
pub fn cut(a: f32, b: f32) -> f32 { a.max(-b) }
pub fn cut_soft(a: f32, b: f32, k: f32) -> f32 { -melt(-a, b, k) }
pub fn both(a: f32, b: f32) -> f32 { a.max(b) }

// ---- what things are made of
#[derive(Clone, Copy, Debug)] pub struct Stuff { /// how light it is by itself, 0 to 1
    pub base: f32, /// how much it is a mirror
    pub metal: f32, /// how sharp the lamp shows in it: 5 is skin, 200 is glass
    pub gloss: f32, /// light of its own
    pub glow: f32 }
pub const CLAY: Stuff = Stuff { base: 0.75, metal: 0.0, gloss: 12.0, glow: 0.0 };
pub const BLACK: Stuff = Stuff { base: 0.06, metal: 0.12, gloss: 60.0, glow: 0.0 };
pub const PLASTIC: Stuff = Stuff { base: 0.62, metal: 0.05, gloss: 45.0, glow: 0.0 };
pub const CHROME: Stuff = Stuff { base: 0.5, metal: 0.92, gloss: 160.0, glow: 0.0 };
pub const LAMP: Stuff = Stuff { base: 1.0, metal: 0.0, gloss: 1.0, glow: 1.0 };
pub fn of(base: f32) -> Stuff { Stuff { base, ..CLAY } }
/// The nearer of two things keeps what it is made of.
pub fn near(a: (f32, Stuff), b: (f32, Stuff)) -> (f32, Stuff) { if b.0 < a.0 { b } else { a } }

/// The same for the same place, 0 to 1.
pub fn hash(x: i32, y: i32, k: i32) -> f32 { let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ (k as u32).wrapping_mul(0xc2b2_ae3d); h ^= h >> 15; h = h.wrapping_mul(0x2c1b_3c6d); h ^= h >> 12; h = h.wrapping_mul(0x297a_2d39); h ^= h >> 15; (h >> 8) as f32 / 16_777_216.0 }
/// Clouds: soft noise, 0 to 1, `n` layers
pub fn cloud(x: f32, y: f32, n: usize) -> f32 { let (mut s, mut a, mut k, mut all) = (0.0, 0.5, 1.0, 0.0); for o in 0..n { let (px, py) = (x * k, y * k); let (i, j) = (px.floor(), py.floor()); let (u, w) = (px - i, py - j); let (u, w) = (u * u * (3.0 - 2.0 * u), w * w * (3.0 - 2.0 * w)); let h = |a: i32, b: i32| hash(i as i32 + a, j as i32 + b, o as i32); s += a * mix(mix(h(0, 0), h(1, 0), u), mix(h(0, 1), h(1, 1), u), w); all += a; a *= 0.5; k *= 2.03; } s / all }

/// A picture. `Flat`: how light a place is, u and w from -1 to 1, to the right and UP. `Solid`: things in a room.
pub enum Art { Flat(fn(f32, f32) -> f32), Solid(Room) }
pub struct Room { /// how far everything is, and what is nearest is made of. Keep things within 1.3 of the middle
    pub map: fn(V) -> (f32, Stuff), /// where the camera stands; it looks at `to`
    pub eye: V, pub to: V, /// how much it sees: 0.35 is a long lens, 0.8 a wide one
    pub wide: f32, /// where the main light comes from
    pub sun: V, /// how light it is where the sun does not reach
    pub fill: f32, /// the light round the edges, from behind
    pub rim: f32, /// what is behind, by u and w as in `Flat`
    pub back: fn(f32, f32) -> f32 }
pub fn room(map: fn(V) -> (f32, Stuff)) -> Room { Room { map, eye: v(0.0, 0.25, 4.0), to: v(0.0, 0.0, 0.0), wide: 0.36, sun: v(-0.6, 0.9, 0.7), fill: 0.16, rim: 0.5, back: dusk } }
/// behind a thing: dark, and lighter round the middle
pub fn dusk(u: f32, w: f32) -> f32 { 0.05 + 0.26 * (-(u * u + (w - 0.1).powi(2)) * 1.6).exp() }
pub fn dark(_: f32, _: f32) -> f32 { 0.03 }
pub fn white(u: f32, w: f32) -> f32 { 0.97 - 0.12 * (u * u + w * w) }

/// What a mirror has to show: a studio, with a long window and a dark floor.
fn studio(d: V) -> f32 { let up = d.y; let sky = mix(0.12, 0.85, step(-0.05, 0.9, up)); let floor = mix(0.02, 0.3, step(-1.0, -0.05, up)); let mut l = if up > 0.0 { sky } else { floor }; l += 0.9 * step(0.16, 0.05, (up - 0.42).abs()) * step(-0.9, 0.2, -d.x); l += 0.5 * step(0.1, 0.02, (d.x - 0.7).abs()) * step(-0.2, 0.3, up); l * 1.05 }
impl Room {
    fn walk(&self, o: V, d: V, far: f32) -> Option<f32> { let mut t = 0.0; for _ in 0..220 { let h = (self.map)(o + d * t).0; if h < 0.0006 * (1.0 + t * 0.2) { return Some(t); } t += h * 0.82; if t > far { break; } } None }
    fn normal(&self, p: V) -> V { let e = 0.0009; let f = |x, y, z| (self.map)(p + v(x, y, z)).0; v(f(e, 0.0, 0.0) - f(-e, 0.0, 0.0), f(0.0, e, 0.0) - f(0.0, -e, 0.0), f(0.0, 0.0, e) - f(0.0, 0.0, -e)).unit() }
    fn shade(&self, p: V, d: V, deep: u32) -> f32 {
        let (_, m) = (self.map)(p); if m.glow >= 1.0 { return m.base * m.glow; } let n = self.normal(p); let sun = self.sun.unit();
        // how much of the sun gets here, softer the further what is in its way
        let mut clear = 1.0f32; let mut t = 0.02; for _ in 0..60 { let h = (self.map)(p + n * 0.004 + sun * t).0; clear = clear.min(0.5 + 0.5 * h / (0.05 * t)); if clear <= 0.0 || t > 4.0 { break; } t += h.clamp(0.008, 0.2); } let clear = clear.clamp(0.0, 1.0); let clear = clear * clear * (3.0 - 2.0 * clear);
        let mut open = 1.0; for i in 1..6 { let h = i as f32 * 0.055; open -= (h - (self.map)(p + n * h).0).max(0.0) * (1.9 / (1.6f32).powi(i)); } let open = open.clamp(0.0, 1.0);
        let lamp = n.dot(sun).max(0.0) * clear; let sky = (0.55 + 0.45 * n.y) * open; let half = (sun - d).unit(); let shine = n.dot(half).max(0.0).powf(m.gloss) * clear * (0.25 + m.gloss / 160.0).min(1.1); let edge = (1.0 + n.dot(d)).clamp(0.0, 1.0); let rim = edge.powi(3) * self.rim * open;
        let mut l = m.base * (lamp * 1.02 + sky * self.fill * 1.6) + shine + rim * (0.35 + m.base * 0.65) + m.glow * m.base;
        if m.metal > 0.0 { let r = d - n * (2.0 * d.dot(n)); let seen = if deep < 2 && let Some(t) = self.walk(p + n * 0.006, r, 5.0) { self.shade(p + n * 0.006 + r * t, r, deep + 1) } else { studio(r) }; let k = (m.metal + (1.0 - m.metal) * edge.powi(5)).min(1.0); l = mix(l, seen * (0.5 + 0.5 * open) + shine * 0.7, k); } l
    }
    pub fn light(&self, u: f32, w: f32) -> f32 { let f = (self.to - self.eye).unit(); let r = f.cross(v(0.0, 1.0, 0.0)).unit(); let up = r.cross(f); let d = (f + r * (u * self.wide) + up * (w * self.wide)).unit(); match self.walk(self.eye, d, 12.0) { Some(t) => self.shade(self.eye + d * t, d, 0), None => (self.back)(u, w) } }
}
impl Art { pub fn light(&self, u: f32, w: f32) -> f32 { match self { Art::Flat(f) => f(u, w), Art::Solid(r) => r.light(u, w) } } }
