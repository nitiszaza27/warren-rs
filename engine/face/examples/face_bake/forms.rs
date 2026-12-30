//! Pure forms, mostly in metal: a spark, a sigil, a knot, a globe, spikes, a chain, poured chrome, barbed wire, a spring, and cubes that cannot be.
use super::kit::*;
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

pub const ALL: &[(&str, fn() -> Art)] = &[("spark", spark), ("sigil", sigil), ("knot", knot), ("globe", globe), ("spikes", spikes), ("chain", chain), ("blob", blob), ("drop", drop), ("wire", wire), ("spring", spring), ("cubes", cubes)];

const STEEL: Stuff = Stuff { base: 0.42, metal: 0.72, gloss: 70.0, glow: 0.0 };
/// A long lamp under the picture, where the camera does not see it: only so that metal has something light below.
fn under(p: V, left: f32, right: f32) -> (f32, Stuff) { (block(p - v(0.0, -2.7, 0.7), v(3.2, 0.04, 1.1), 0.02), Stuff { base: mix(left, right, step(-0.8, 1.8, p.x)), ..LAMP }) }

/// Nine rays where one was: for metal that shows itself in itself.
fn fine(r: &Room, u: f32, w: f32) -> f32 { let mut l = 0.0; for i in 0..9 { let (a, b) = ((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0); l += r.light(u + (a * 0.94 + b * 0.34) * 0.0009, w + (b * 0.94 - a * 0.34) * 0.0009).clamp(0.0, 1.0); } l / 9.0 }

/// The same with three, for what takes longer.
fn finer(r: &Room, u: f32, w: f32) -> f32 { [(-0.0009, 0.0003), (0.0003, -0.0009), (0.0006, 0.0006)].iter().map(|(a, b)| r.light(u + a, w + b).clamp(0.0, 1.0)).sum::<f32>() / 3.0 }

/// A fat star with four points, and a small one beside it.
fn spark() -> Art {
    fn star(p: V) -> f32 { let soft = |a: f32| (a * a + 0.0008).sqrt(); let (x, y) = (soft(p.x), soft(p.y)); let (x, y) = (x.max(y), x.min(y)); let c = 0.97; let d = if x < c { 0.945 - (x - c).hypot(y - c) } else { (y - 0.025 + 0.15 * (x - c)).max(x - 1.13) }; melt(puffed(d, p.z, 0.36, 0.4), ball(p, 0.2), 0.25) }
    fn map(p: V) -> (f32, Stuff) { let a = (p - v(-0.04, -0.04, 0.0)).ry(-0.26).rx(0.12).rz(-0.16); let k = 0.27; let b = (p - v(0.66, 0.66, -0.55)).ry(0.3).rz(0.1) * (1.0 / k); near((star(a).min(star(b) * k) * 0.75, CHROME), under(p, 0.95, 0.42)) }
    fn draw(u: f32, w: f32) -> f32 { fine(&Room { wide: 0.285, eye: v(0.0, 0.1, 4.0), back: |u, w| 0.02 + 0.1 * (-(u * u + w * w) * 2.4).exp(), ..room(map) }, u, w) }
    Art::Flat(draw)
}

/// A curved blade from `a` to `b`, sharp at both ends: `s` is how far it bends to the left, `w` how thick it gets, at `fat` of the way.
fn blade(x: f32, y: f32, a: [f32; 2], b: [f32; 2], s: f32, w: f32, fat: f32) -> f32 {
    let (ex, ey) = (b[0] - a[0], b[1] - a[1]); let l = ex.hypot(ey); let (ex, ey) = (ex / l, ey / l); let (mx, my) = (x - (a[0] + b[0]) / 2.0, y - (a[1] + b[1]) / 2.0); let (along, side) = (mx * ex + my * ey, (my * ex - mx * ey) * s.signum()); let s = s.abs(); let r = (l * l / 4.0 + s * s) / (2.0 * s); let up = side - s + r;
    let half = (l / 2.0 / r).asin(); let t = (along.atan2(up) / half + 1.0) / 2.0; if t <= 0.0 { return (x - a[0]).hypot(y - a[1]); } if t >= 1.0 { return (x - b[0]).hypot(y - b[1]); }
    let q = if t < fat { t / fat } else { (1.0 - t) / (1.0 - fat) }; (along.hypot(up) - r).abs() - w * q * (2.0 - q)
}
/// Curved blades round an axis.
fn sigil() -> Art {
    fn flat(x: f32, y: f32) -> f32 {
        let x = x.abs(); let t = ((y + 1.08) / 2.16).clamp(0.0, 1.0); let q = if t < 0.42 { t / 0.42 } else { (1.0 - t) / 0.58 }; let mut d = if y.abs() > 1.08 { x.hypot(y.abs() - 1.08) } else { x - 0.12 * q * q };
        for (a, b, s, w, f) in [([-0.16, -0.36], [0.6, 0.88], -0.4, 0.14, 0.45), ([0.12, -0.3], [1.05, -0.2], 0.27, 0.1, 0.45), ([-0.1, -0.2], [0.42, -0.97], 0.25, 0.1, 0.45), ([-0.06, -0.2], [0.27, 0.72], -0.16, 0.075, 0.5), ([0.55, 0.06], [1.0, 0.46], -0.13, 0.055, 0.35)] { d = melt(d, blade(x, y, a, b, s, w, f), 0.06); } d
    }
    fn map(p: V) -> (f32, Stuff) { let lamp = under(p, 0.75, 0.4); if p.z.abs() > 0.4 { return near((p.z.abs() - 0.3, CHROME), lamp); } let p = p.ry(0.2).rx(0.08); let d = flat(p.x, p.y); near((((p.z.abs() + d * 1.05) / 1.45).max(d) * 0.75, CHROME), lamp) }
    fn draw(u: f32, w: f32) -> f32 { fine(&Room { eye: v(0.0, 0.0, 4.0), wide: 0.3, back: |u, w| 0.015 + 0.05 * (-(u * u + w * w) * 2.0).exp(), ..room(map) }, u, w) }
    Art::Flat(draw)
}

/// One rope of black glass, knotted into itself three times.
fn knot() -> Art {
    const N: usize = 90; fn at(t: f32) -> V { let (s, c) = t.sin_cos(); let (s3, c3) = (t * 1.5).sin_cos(); let r = 0.62 + 0.3 * c3; v(r * s, r * c, 0.34 * s3) }
    static ROPE: LazyLock<[V; N]> = LazyLock::new(|| std::array::from_fn(|i| at(i as f32 / N as f32 * 2.0 * TAU)));
    fn map(p: V) -> (f32, Stuff) {
        let l = p.len(); if l > 1.5 { return (l - 1.3, CHROME); } let p = p.rx(0.35).ry(-0.3).rz(0.35); let rope = &*ROPE; let (mut best, mut i) = (9.0f32, 0); for (k, q) in rope.iter().enumerate() { let d = (p - *q).dot(p - *q); if d < best { best = d; i = k; } }
        // from the nearest of the marks to the very nearest place
        let mut t = i as f32 / N as f32 * 2.0 * TAU; for _ in 0..3 { let e = 0.01; let (a, b) = (at(t), (at(t + e) - at(t - e)) * (0.5 / e)); t += (p - a).dot(b) / b.dot(b); } ((p - at(t)).len() - 0.165, Stuff { base: 0.02, metal: 0.36, gloss: 160.0, glow: 0.0 })
    }
    fn back(u: f32, w: f32) -> f32 { let r = u.hypot(w); 0.04 + 0.95 * step(1.15, 0.8, r) }
    fn draw(u: f32, w: f32) -> f32 { finer(&Room { wide: 0.32, back, rim: 0.0, ..room(map) }, u, w) }
    Art::Flat(draw)
}

/// The world as wires, with something on its way round it.
fn globe() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let o = p; let q = p.rz(0.42).rx(1.18); let orbit = ring(q, 1.04, 0.019); let moon = ball(q - v(1.04 * 0.5f32.cos(), -1.04 * 0.5f32.sin(), 0.0), 0.085);
        let p = p.rx(0.42).rz(-0.36).ry(0.2); let r = p.len(); let big = 0.79; let wires = if (r - big).abs() > 0.2 { (r - big).abs() - 0.1 } else {
            let lat = (p.y / r.max(1e-6)).clamp(-1.0, 1.0).asin(); let n = PI / 6.0; let k = (lat / n).round().clamp(-2.0, 2.0); let a = big * (lat - k * n); let lon = p.x.atan2(p.z); let b = r * lat.cos() * (lon - (lon / n).round() * n).sin(); let fat = if k == 0.0 { 0.031 } else { 0.022 };
            ((r - big).hypot(a) - fat).min((r - big).hypot(b) - 0.022) };
        let here = step(-0.25, 0.25, o.z); let m = Stuff { base: mix(0.3, 0.95, here), metal: 0.0, gloss: 40.0, glow: 0.5 }; near((wires * 0.9, m), near((orbit, Stuff { base: mix(0.35, 0.9, here), glow: 0.4, ..CLAY }), (moon, LAMP)))
    }
    fn back(u: f32, w: f32) -> f32 { let far = hash((u * 60.0) as i32 + 90, (w * 60.0) as i32 + 90, 4); let r = u.hypot(w); 0.02 + 0.1 * (-(r * r) * 3.0).exp() + if far > 0.995 && r > 0.75 { 0.6 } else { 0.0 } }
    fn draw(u: f32, w: f32) -> f32 { fine(&Room { wide: 0.3, back, rim: 0.1, ..room(map) }, u, w) }
    Art::Flat(draw)
}

/// Black liquid that a magnet pulls into thorns.
fn spikes() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let l = p.len(); if l > 1.3 { return (l - 1.2, BLACK); } let mut q = p.rx(0.35).ry(0.5).rz(0.2);
        // the sixty mirrors of a twenty-sided ball: three spikes are enough for sixty-two
        let n = v(-0.5, -0.809_017, 0.309_017); for _ in 0..5 { q.x = q.x.abs(); q.y = q.y.abs(); let k = q.dot(n).min(0.0); q = q - n * (2.0 * k); }
        let thorn = |n: V, far: f32, r: f32| { let h = q.dot(n); let t = ((h - 0.3) / (far - 0.3)).clamp(0.0, 1.0); (q - n * mix(0.3, far, t)).len() - mix(r, 0.007, t.powf(0.7)) };
        let d = melt(melt(ball(q, 0.42), thorn(v(0.525_731, 0.0, 0.850_651), 1.1, 0.15), 0.14), melt(thorn(v(0.0, 0.356_822, 0.934_172), 0.98, 0.12), thorn(v(0.0, 0.0, 1.0), 0.8, 0.07), 0.05), 0.12); (d * 0.7, Stuff { base: 0.02, metal: 0.62, gloss: 160.0, glow: 0.0 })
    }
    fn draw(u: f32, w: f32) -> f32 { fine(&Room { wide: 0.31, back: white, rim: 0.0, sun: v(-0.5, 0.8, 0.9), ..room(map) }, u, w) }
    Art::Flat(draw)
}

/// Three heavy links.
fn chain() -> Art {
    /// one side of a link is where it was welded: a little thicker
    fn link(p: V) -> f32 { let q = v((p.x.abs() - 0.18).max(0.0), p.y, p.z); let weld = if p.y > 0.0 { 0.009 * (-(p.x / 0.045).powi(2)).exp() } else { 0.0 }; ring(q, 0.285, 0.13) - weld }
    fn map(p: V) -> (f32, Stuff) { let o = p; let p = p.ry(0.3).rx(0.1).rz(-0.8); let step = 0.655; let a = link((p - v(-step, 0.0, 0.0)).rx(0.45)); let b = link(p.rx(-1.05)); let c = link((p - v(step, 0.0, 0.0)).rx(0.35)); near((a.min(b).min(c) * 0.8, STEEL), under(o, 0.8, 0.3)) }
    fn draw(u: f32, w: f32) -> f32 { fine(&Room { wide: 0.31, back: |u, w| 0.03 + 0.2 * step(1.5, 0.0, (u - 0.8).hypot(w + 0.7)), ..room(map) }, u, w) }
    Art::Flat(draw)
}

/// Chrome that has been poured into the air, over a chequered floor.
fn blob() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let far = p.x.hypot(p.z); let tile = ((p.x / 0.6).floor() + (p.z / 0.6).floor()).rem_euclid(2.0); let floor = (p.y + 1.5, Stuff { base: mix(mix(0.02, 0.5, tile), 0.12, step(2.5, 8.0, far)), metal: 0.04, gloss: 60.0, glow: 0.25 });
        let q = p - v(0.0, 0.08, 0.0); let l = q.len(); if l > 1.5 { return near((l - 1.3, CHROME), floor); }
        let mut d = 9.0f32; for (c, r) in [(v(-0.5, -0.36, 0.0), 0.36), (v(-0.12, 0.08, 0.06), 0.42), (v(0.42, 0.2, 0.0), 0.3), (v(0.66, 0.6, 0.0), 0.16), (v(0.42, -0.56, 0.1), 0.17), (v(-0.62, 0.56, 0.1), 0.15), (v(0.08, 0.86, 0.0), 0.09)] { d = melt(d, ball(q - c, r), 0.26); } d += 0.02 * (q.x * 6.0 + q.y * 4.0).sin() * (q.y * 6.0 + q.z * 5.0).cos(); near((d * 0.75, CHROME), floor)
    }
    fn draw(u: f32, w: f32) -> f32 { fine(&Room { eye: v(0.0, 0.0, 4.0), to: v(0.0, 0.08, 0.0), wide: 0.31, back: |_, w| 0.015 + 0.07 * step(0.8, -0.1, w), ..room(map) }, u, w) }
    Art::Flat(draw)
}

/// What a drop does when it has fallen into quicksilver.
fn drop() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let r = p.x.hypot(p.z); if r > 2.1 { return ((r - 1.95).hypot((p.y + 0.62).max(0.0)) * 0.95, BLACK); } if p.y > 1.1 { return (p.y - 1.0, BLACK); } let h = 0.075 * (r * 19.0 - 1.0).cos() * (-r * 1.3).exp() * step(0.02, 0.3, r); let pool = (p.y + 0.62 - h) * 0.6; let jet = cone(p, v(0.0, -0.75, 0.0), v(0.0, 0.1, 0.0), 0.24, 0.09); let mut d = melt(pool, jet, 0.3); d = melt(d, ball(p - v(0.0, 0.27, 0.0), 0.225), 0.17); d = d.min(egg(p - v(0.02, 0.82, 0.0), v(0.13, 0.145, 0.13)) * 0.8);
        (d * 0.8, Stuff { metal: 0.94 * step(1.9, 0.9, r), base: 0.03, ..CHROME })
    }
    fn draw(u: f32, w: f32) -> f32 { let r = Room { eye: v(0.0, 1.45, 3.8), to: v(0.0, -0.05, 0.0), wide: 0.29, rim: 0.0, back: |_, _| 0.02, ..room(map) }; finer(&r, u, w) }
    Art::Flat(draw)
}

/// Barbed wire, closed into a ring, before a pale sky.
fn wire() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = p.rx(0.5).ry(0.35); let a = p.y.atan2(p.x); let big = 0.9 + 0.02 * (a * 2.0 + 1.0).sin(); let (x, y) = (p.x.hypot(p.y) - big, p.z - 0.05 * (a * 3.0).sin()); let far = x.hypot(y); if far > 0.5 { return (far - 0.4, STEEL); }
        let (s, c) = (a * 13.0).sin_cos(); let two = ((x * c + y * s).abs() - 0.048).hypot(y * c - x * s) - 0.048;
        let n = TAU / 9.0; let i = (a / n).round(); let along = big * (a - i * n); let turn = hash(i as i32, 3, 1) * 0.9; let coil = (far - 0.103).hypot(along.abs() - 0.037) - 0.036;
        let barb = |t: f32, z: f32, o: f32| { let (s, c) = t.sin_cos(); let (u, w) = (x * c + y * s, y * c - x * s); cone(v(u.abs(), w - o, along - z), v(0.0, 0.0, 0.0), v(0.3, 0.05, z * 1.2), 0.038, 0.005) };
        let d = two.min(coil).min(barb(turn, 0.037, 0.103)).min(barb(turn + 1.6, -0.037, -0.103)); (d * 0.7, Stuff { base: 0.1, metal: 0.5, gloss: 60.0, glow: 0.0 })
    }
    fn back(u: f32, w: f32) -> f32 { 0.8 + 0.2 * step(0.3, 0.7, cloud(u * 1.2 + 3.0, w * 2.0 + 5.0, 5)) }
    fn draw(u: f32, w: f32) -> f32 { fine(&Room { wide: 0.31, back, rim: 0.1, ..room(map) }, u, w) }
    Art::Flat(draw)
}

/// A thick coil, its last turns pressed together and cut flat.
fn spring() -> Art {
    const BIG: f32 = 0.47; const FAT: f32 = 0.118; const TURNS: f32 = 4.6;
    fn high(t: f32) -> f32 { let ramp = |x: f32| if x < -0.3 { 0.0 } else if x > 0.3 { x } else { (x + 0.3).powi(2) / 1.2 }; let u = t / TAU; 0.245 * u + 0.25 * (ramp(u - 0.8) - ramp(u - TURNS + 0.8)) }
    fn map(p: V) -> (f32, Stuff) {
        let o = p; let p = p.rz(-0.62).rx(-0.42); let y = p.y + high(TAU * TURNS) / 2.0; let r = p.x.hypot(p.z); let a = p.z.atan2(p.x).rem_euclid(TAU); let mut d = 9.0f32;
        for k in 0..5 { let t = a + TAU * k as f32; if t <= TAU * TURNS { d = d.min((r - BIG).hypot(y - high(t)) - FAT); } }
        for (t, s) in [(0.0, -1.0), (TAU * TURNS, 1.0)] { let (sn, c) = f32::sin_cos(t); let q = v(p.x, y, p.z) - v(BIG * c, high(t), BIG * sn); let along = (q.z * c - q.x * sn) * s; if along > -0.2 { let side = (q.x * c + q.z * sn).hypot(q.y); let (m, n) = (side - FAT + 0.02, along + 0.02); d = d.min(m.max(0.0).hypot(n.max(0.0)) + m.max(n).min(0.0) - 0.02); } }
        near((d * 0.8, Stuff { metal: 0.82, ..CHROME }), under(o, 0.65, 0.2))
    }
    fn draw(u: f32, w: f32) -> f32 { fine(&Room { wide: 0.32, back: |u, w| 0.03 + 0.3 * step(-0.2, 1.3, u * 0.7 - w * 0.7), ..room(map) }, u, w) }
    Art::Flat(draw)
}

std::thread_local! { static WHICH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
/// Twelve cubes in a triangle, each one in front of the next, all the way round.
fn cubes() -> Art {
    const HALF: f32 = 0.42;
    /// the way from one cube to the next, on each of the three sides: all of them come nearer
    const WAY: [V; 3] = [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)];
    fn place(i: usize) -> V { let mut p = v(0.0, 0.0, 0.0); for j in 0..i { p = p + WAY[j / 4]; } p }
    fn map(p: V) -> (f32, Stuff) {
        let i = WHICH.with(|w| w.get()); let one = |q: V| block(q, v(HALF, HALF, HALF), 0.04);
        let d = one(p).min(one(p - WAY[i / 4])).min(one(p + WAY[((i + 11) % 12) / 4])); (d, Stuff { base: 0.85, metal: 0.12, gloss: 60.0, glow: 0.0 })
    }
    fn draw(u: f32, w: f32) -> f32 {
        let f = v(-1.0, -1.0, -1.0).unit(); let r = f.cross(v(0.0, 1.0, 0.0)).unit(); let up = r.cross(f); let k = 2.85; let mid = (0..12).fold(v(0.0, 0.0, 0.0), |a, i| a + place(i)) * (1.0 / 12.0); let (u, w) = (u * k + mid.dot(r), w * k + mid.dot(up)); let at = |i: usize| { let c = place(i); (u - c.dot(r), w - c.dot(up)) };
        // the cubes that cover this place, the one in front first
        let over = |i: usize| { let (x, y) = at(i); [0.0f32, 1.0, 2.0].iter().all(|j| { let a = j * PI / 3.0; (x * a.cos() + y * a.sin()).abs() < HALF * 2.0f32.sqrt() }) }; let mut all: Vec<usize> = (0..12).filter(|i| over(*i)).collect(); all.sort_by(|a, b| if (a + 12 - b) % 12 < 6 { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
        for i in all { let (x, y) = at(i); WHICH.with(|w| w.set(i)); let eye = r * x + up * y - f * 6.0; let l = Room { eye, to: eye + f, sun: v(-0.12, 1.0, 0.42), fill: 0.2, rim: 0.0, back: |_, _| -1.0, ..room(map) }.light(0.0, 0.0); if l >= 0.0 { return l; } } 0.02
    }
    Art::Flat(draw)
}
