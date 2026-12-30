//! Small things one keeps: flowers, fruit, dice, a key and its lock, a bear.
use super::kit::*;
use std::f32::consts::{PI, TAU};

pub const ALL: &[(&str, fn() -> Art)] = &[("rose", rose), ("tulip", tulip), ("mushroom", mushroom), ("cherry", cherry), ("candle", candle), ("dice", dice), ("key", key), ("lock", lock), ("crown", crown), ("bear", bear), ("balloon", balloon), ("mirrorball", mirrorball)];

// ---- tools shared by some of them
/// a star of light with four thin arms, `s` long
fn glint(u: f32, w: f32, cx: f32, cy: f32, s: f32) -> f32 {
    let (x, y) = (((u - cx) / s).abs(), ((w - cy) / s).abs()); if x > 1.0 || y > 1.0 { return 0.0; }
    let arm = |a: f32, b: f32| (-(b / (0.004 + 0.05 * (1.0 - a).powi(2))).powi(2)).exp() * (1.0 - a);
    (arm(x, y).max(arm(y, x)) * 1.3 + 0.9 * (-(x * x + y * y) * 55.0).exp()).min(1.0)
}
/// a bent rod from a over b to c
fn curve(p: V, a: V, b: V, c: V, ra: f32, rb: f32) -> f32 {
    const N: usize = 9; let at = |t: f32| a * ((1.0 - t) * (1.0 - t)) + b * (2.0 * t * (1.0 - t)) + c * (t * t);
    let mut d = f32::MAX; let mut from = a; for i in 1..=N { let t = i as f32 / N as f32; let to = at(t); d = d.min(cone(p, from, to, mix(ra, rb, t - 1.0 / N as f32), mix(ra, rb, t))); from = to; } d
}
/// Lies along x from 0 to `len`, its face up, and hangs by `bend` at its tip. Also says how much of a vein is here.
fn leaf(p: V, len: f32, wide: f32, bend: f32, fold: f32) -> (f32, f32) {
    let t = (p.x / len).clamp(0.0, 1.0); let z = p.z.abs(); let half = wide * (t.powf(0.75) * PI).sin().max(0.0) * (1.0 + 0.05 * (t * 70.0).sin());
    let rib = (z * 0.9 - p.x) / len * 9.0; let line = step(0.13, 0.03, (rib - rib.round()).abs()).max(step(0.035, 0.012, z / wide * 0.4)); let s = -bend * t * t + fold * z * (1.0 + 0.4 * (t * 9.0).sin()) - 0.012 * line;
    let d = ((p.y - s).abs() - 0.014).max(z - half).max(-p.x).max(p.x - len); (d * 0.55, line)
}
/// soft noise in space, -1 to 1
fn fuzz(p: V) -> f32 {
    let (i, j, k) = (p.x.floor(), p.y.floor(), p.z.floor()); let s = |t: f32| t * t * (3.0 - 2.0 * t); let (u, w, q) = (s(p.x - i), s(p.y - j), s(p.z - k)); let h = |a: i32, b: i32, c: i32| hash(i as i32 + a, j as i32 + b, k as i32 + c);
    let flat = |c: i32| mix(mix(h(0, 0, c), h(1, 0, c), u), mix(h(0, 1, c), h(1, 1, c), u), w); mix(flat(0), flat(1), q) * 2.0 - 1.0
}

// ---- flowers
/// One round of a rose's petals: pieces of a ball's skin, each with one side under the next.
fn petals(p: V, n: i32, r: f32, high: f32, open: f32, curl: f32, turn: f32) -> (f32, f32) {
    let q = v(p.x, p.y - high, p.z); let rho = q.x.hypot(q.z); let l = q.len(); if l > r + 0.5 { return (l - r - 0.4, 0.0); }
    let up = rho.atan2(-q.y); let each = TAU / n as f32; let a = q.x.atan2(q.z) - turn; let k0 = (a / each).round() as i32; let mut best = (f32::MAX, 0.0);
    for k in k0 - 1..=k0 + 1 {
        let b = a - k as f32 * each; let w = each * 1.02; let s = b / w; let h = hash(k.rem_euclid(n), n, (r * 100.0) as i32); let top = (open + (h - 0.5) * 0.14 + 0.035 * (s * 6.0 + h * 9.0).sin()) * (0.3 + 0.7 * (1.0 - s.abs().min(1.0).powf(2.6)).sqrt());
        let lip = (up - top + 0.42).max(0.0); let skin = r * (1.0 + (h - 0.5) * 0.05) + 0.06 * b * (r + 0.4) + curl * lip * lip * (1.0 + 0.8 * s * s); let d = ((l - skin).abs() - 0.012 - 0.007 * step(top - 0.12, top, up)).max((up - top) * r * 0.6).max((s.abs() - 1.0) * w * rho.max(0.05)); if d < best.0 { best = (d, (up / top).clamp(0.0, 1.0)); }
    } (best.0 * 0.48, best.1)
}
/// Looked down into: petal round petal, leaves under it.
fn rose() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let far = ball(p, 1.45); if far > 0.3 { return (far, CLAY); } let p = p.rz(0.1).ry(0.5);
        let mut b = (f32::MAX, 0.0f32); for (n, r, high, open, curl, turn) in [(2, 0.12, 0.6, 2.4, 0.0, 0.3), (3, 0.23, 0.52, 2.2, 0.0, 1.4), (3, 0.37, 0.43, 2.05, 0.1, 0.2), (4, 0.53, 0.34, 1.88, 0.3, 2.0), (5, 0.71, 0.25, 1.72, 0.55, 0.95), (5, 0.9, 0.16, 1.58, 0.8, 0.3)] { let d = petals(p, n, r, high, open, curl, turn); if d.0 < b.0 { b = d; } }
        let rose = (b.0, Stuff { base: 0.14 + 0.72 * b.1.powf(2.2), gloss: 9.0, ..CLAY }); let mut all = rose;
        for (a, lift) in [(0.35f32, 0.1f32), (2.35, 0.0), (4.35, 0.05)] { let q = p.ry(a) - v(0.6, -0.2 - lift, 0.0); let l = leaf(q, 0.72, 0.3, 0.2, 0.25); all = near(all, (l.0, Stuff { base: 0.17 + 0.2 * l.1, gloss: 25.0, ..CLAY })); } all
    }
    Art::Solid(Room { eye: v(0.0, 3.5, 2.6), to: v(0.02, 0.05, 0.08), wide: 0.295, sun: v(-0.65, 0.9, 0.5), fill: 0.2, rim: 0.3, back: |u, w| 0.02 + 0.05 * (-(u * u + w * w)).exp(), ..room(map) })
}
/// A tulip as an X-ray sees it: thin skins that add up, brightest where they stand on edge.
fn tulip() -> Art {
    fn thick_at(p: V) -> f32 {
        let mut s = 0.0; let y = p.y;
        // the cup: three petals inside, three outside
        if y > -0.02 && y < 1.02 { let rho = p.x.hypot(p.z); if rho < 0.62 { let a = p.x.atan2(p.z); for (turn, r, tall) in [(0.35f32, 0.43f32, 0.98f32), (0.35 + PI / 3.0, 0.52, 0.86)] {
            let each = TAU / 3.0; let a = a - turn; let k = (a / each).round(); for j in [0.0, 1.0] { let b = a - (k + if a / each > k { j } else { -j }) * each; let t = y / tall; if t > 1.0 { continue; } let skin = r * ((t.max(0.0)).powf(0.42) * (1.0 - 0.42 * t.powi(3))) - 0.16 * b * b * t * r; let half = 1.22 * (1.0 - t.powi(4)).max(0.0).sqrt(); let e = half - b.abs(); if e < 0.0 { continue; }
                let vein = 1.0 + 0.3 * (b * 34.0 / (1.15 - 0.5 * t)).sin() + 3.2 * step(0.07, 0.0, e) + 0.9 * step(0.05, 0.0, b.abs()) * (1.0 - t); s += vein * (-((rho - skin) / 0.016).powi(2)).exp(); } } } }
        // what stands in it
        if y > -0.05 && y < 0.55 { let pistil = cone(p, v(0.0, 0.02, 0.0), v(0.0, 0.34, 0.0), 0.05, 0.036).min(egg(p - v(0.0, 0.37, 0.0), v(0.085, 0.035, 0.085))); s += 1.3 * step(0.012, -0.012, pistil); let a = p.x.atan2(p.z); let e = PI / 3.0; let a2 = a - (a / e).round() * e; let rho = p.x.hypot(p.z); let q = v(rho * a2.sin(), y, rho * a2.cos()); let thread = cone(q, v(0.0, 0.03, 0.06), v(0.0, 0.26, 0.17), 0.012, 0.009); s += 0.9 * step(0.008, -0.004, thread) + 1.5 * step(0.012, -0.012, egg(q - v(0.0, 0.34, 0.185), v(0.03, 0.095, 0.03))); }
        // the stalk is a pipe; two leaves hold it
        if y < 0.05 { let bend = 0.07 * (y * 1.7).sin(); let rho = (p.x - bend).hypot(p.z); s += 0.9 * (-((rho - 0.062) / 0.014).powi(2)).exp() + 0.2 * step(0.062, 0.05, rho); }
        for (side, far, tall, low) in [(1.0f32, 0.68f32, 1.28f32, -1.16f32), (-1.0, 0.58, 0.98, -1.2)] { let t = (y - low) / tall; if !(0.0..1.0).contains(&t) { continue; } let q = p.ry(side * 0.35); let x = q.x * side; let mid = 0.03 + far * (0.25 * t + 0.75 * t * t); let half = 0.24 * (t.powf(0.6) * PI).sin().max(0.0); let e = half - q.z.abs(); if e < 0.0 { continue; } let skin = mid - 1.5 * q.z * q.z; s += (0.75 + 0.35 * (q.z * 150.0).sin() + 2.4 * step(0.03, 0.0, e)) * (-((x - skin) / 0.015).powi(2)).exp(); }
        s
    }
    Art::Flat(|u, w| {
        let (x, y) = (u * 0.9 + 0.04, w * 0.9 + 0.24); const N: i32 = 150; let mut s = 0.0; let d = v(0.0, -0.26, -1.0).unit(); let from = v(x, y - 0.03, 0.0) - d * 0.95; let shake = hash((u * 4000.0) as i32, (w * 4000.0) as i32, 1); for i in 0..N { s += thick_at((from + d * ((i as f32 + shake) / N as f32 * 1.9)).rz(-0.1)); }
        let l = 1.0 - (-s * 0.07).exp(); 0.01 + 1.12 * l.powf(1.25)
    })
}

// ---- from the wood and the garden
/// Two of them at night, lit from under their caps.
fn mushroom() -> Art {
    /// stands on y = 0, its cap about 1 wide; `k` turns its spots
    fn one(p: V, k: i32, lean: f32) -> (f32, Stuff) {
        let c = (p - v(0.0, 0.62, 0.0)).rx(lean); let rho = c.x.hypot(c.z); let a = c.x.atan2(c.z);
        let gill = 0.014 * (a * 44.0).cos() * step(0.1, 0.25, rho); let hollow = egg(c - v(0.0, -0.17, 0.0), v(0.5, 0.2, 0.5)) + gill; let dome = egg(c, v(0.62, 0.46, 0.62)).max(-c.y - 0.13); let cap = cut_soft(dome, hollow * 0.7, 0.05);
        let under = hollow < 0.03 && c.y < 0.06; let mut out = (cap * 0.85, if under { Stuff { base: (0.62 + 26.0 * gill) * step(0.62, 0.3, rho), gloss: 8.0, glow: 0.95, metal: 0.0 } } else { Stuff { base: 0.1, metal: 0.1, gloss: 60.0, glow: 0.0 } });
        // the white bits left of its veil
        if dome.abs() < 0.12 && c.y > -0.1 { let n = c.unit(); let mut spot = f32::MAX; for (i, (lat, m, off)) in [(0.12f32, 7, 0.0f32), (0.52, 6, 0.5), (0.95, 4, 0.1), (1.4, 1, 0.0)].iter().enumerate() { let e = TAU / *m as f32; let t = a + off * e + k as f32 * 0.9; let j = (t / e).round(); let h = hash(j.rem_euclid(*m as f32) as i32, i as i32, k); let g = hash(j.rem_euclid(*m as f32) as i32, i as i32, k + 7); let (ang, la) = (j * e - off * e - k as f32 * 0.9 + (h - 0.5) * 0.3 * e, lat + (g - 0.5) * 0.18); let to = v(ang.sin() * la.cos(), la.sin(), ang.cos() * la.cos()); spot = spot.min((n - to).len() - (0.12 + 0.09 * g) - 0.011 * (n.x * 19.0 + n.y * 27.0 + h * 9.0).sin()); }
            let bump = thick(spot * 0.5, dome - 0.002, 0.036, 0.034); out = near(out, (bump * 0.8, Stuff { base: 0.95, gloss: 6.0, glow: 0.4, metal: 0.0 })); }
        // the stalk with its skirt
        let bend = v(p.x - 0.05 * (p.y * 4.0).sin(), p.y, p.z); let sa = bend.x.atan2(bend.z); let line = 0.006 * (sa * 17.0 + p.y * 3.0).sin(); let stalk = melt(cone(bend, v(0.0, 0.1, 0.0), v(0.0, 0.6, 0.0), 0.175, 0.125), egg(bend - v(0.0, 0.06, 0.0), v(0.235, 0.17, 0.235)), 0.08) + line; let sr = bend.x.hypot(bend.z); let skirt = ((sr - 0.13 - (0.44 - p.y).max(0.0) * 0.95 + 0.02 * (sa * 9.0).sin() * step(0.44, 0.3, p.y)).abs() * 0.7 - 0.014).max((p.y - 0.36).abs() - 0.075);
        near(out, (stalk.min(skirt * 0.75) * 0.85, Stuff { base: 0.55 + 22.0 * line, gloss: 7.0, glow: 0.1 + 0.75 * step(0.05, 0.5, p.y), metal: 0.0 }))
    }
    fn map(p: V) -> (f32, Stuff) {
        let q = (p - v(-0.24, -0.86, -0.08)).rz(0.07); let far = ball(q - v(0.0, 0.75, 0.0), 1.15); let mut all = if far > 0.3 { (far, CLAY) } else { let k = 1.36; let a = one(q * (1.0 / k), 1, 0.13); (a.0 * k, a.1) };
        let q = (p - v(0.66, -0.88, 0.42)).rz(-0.2); let far = ball(q - v(0.0, 0.35, 0.0), 0.55); all = near(all, if far > 0.2 { (far, CLAY) } else { let k = 0.62; let a = one(q * (1.0 / k), 4, -0.12); (a.0 * k, a.1) });
        // moss
        let g = p.y + 0.86 + 0.12 * p.x * p.x + 0.1 * p.z * p.z; let g = if g < 0.15 { g - 0.05 * fuzz(p * 7.0) - 0.025 * fuzz(p * 27.0) } else { g }; near(all, (g * 0.6, Stuff { base: 0.12, gloss: 8.0, ..CLAY }))
    }
    Art::Solid(Room { eye: v(0.0, -0.36, 4.2), to: v(0.03, -0.07, 0.0), wide: 0.3, sun: v(-0.55, 0.75, 0.75), fill: 0.2, rim: 1.1, back: |u, w| 0.02 + 0.2 * (-(u * u * 1.1 + (w + 0.25).powi(2) * 2.5) * 1.6).exp() * (0.5 + cloud(u * 2.0 + 5.0, w * 3.0, 3)) + (0..16).map(|i| { let h = |k| hash(i, 3, k); let d = (u - h(1) * 1.7 + 0.85).hypot(w - 1.0 + h(2) * 1.1); let r = 0.012 + 0.022 * h(3); (0.3 + 0.7 * h(4)) * step(r, r * 0.6, d) + 0.15 * (-(d / r * 0.4).powi(2)).exp() }).sum::<f32>(), ..room(map) })
}
/// Two on one twig, wet and nearly black, before white.
fn cherry() -> Art {
    const SKIN: Stuff = Stuff { base: 0.07, metal: 0.16, gloss: 190.0, glow: 0.0 };
    fn fruit(p: V, r: f32) -> f32 { let rho = p.x.hypot(p.z); let q = v(p.x, p.y - 0.34 * r * (-(rho / r * 3.2).powi(2)).exp() * -step(-0.2, 0.6, p.y / r), p.z); let crease = 0.03 * r * (-(q.x / r * 7.0).powi(2)).exp() * step(-0.2, 0.3, p.z / r); (egg(q, v(r * 1.04, r * 0.96, r)) + crease) * 0.72 }
    fn map(p: V) -> (f32, Stuff) {
        let (a, b, top) = (v(-0.47, -0.42, 0.0), v(0.43, -0.56, 0.3), v(0.12, 0.92, -0.05)); let one = fruit((p - a).rz(0.2).ry(0.5), 0.47).min(fruit((p - b).rz(-0.22).ry(-0.3), 0.49));
        let pane = |q: V| { let q = q.unit(); let (x, y) = (q.x + 0.42 + 0.12 * q.y, q.y - 0.5); q.z > 0.0 && box2(x, y, 0.17, 0.19, 0.05) < 0.0 && x.abs() > 0.016 && (y + 0.02).abs() > 0.016 }; let lit = if (p - a).len() < (p - b).len() { pane(p - a) } else { pane(p - b) }; let mut all = (one, if lit { Stuff { base: 0.97, glow: 0.9, ..SKIN } } else { SKIN }); let far = p.y - -0.35; if far > -0.2 { let stem = curve(p, a + v(0.06, 0.27, 0.0), v(-0.3, 0.45, 0.0), top, 0.026, 0.022).min(curve(p, b + v(-0.05, 0.28, 0.0), v(0.5, 0.45, 0.1), top, 0.026, 0.022)).min(rod(p, top + v(-0.07, 0.02, 0.0), top + v(0.09, 0.05, 0.0), 0.05)); all = near(all, (stem, Stuff { base: 0.22, gloss: 30.0, ..CLAY })); }
        let q = (p - top).rz(0.62).rx(-0.95); let l = leaf(v(q.x, q.y, q.z), 1.02, 0.31, 0.2, 0.22); near(all, (l.0, Stuff { base: 0.3 + 0.4 * l.1, gloss: 40.0, ..CLAY }))
    }
    Art::Solid(Room { eye: v(0.0, 0.7, 4.2), to: v(0.06, 0.02, 0.0), wide: 0.335, sun: v(-0.55, 0.85, 0.8), fill: 0.25, rim: 0.15, back: |u, w| 0.99 - 0.03 * (u * u + w * w) - 0.22 * (-((u - 0.02) * 1.3).powi(2) - ((w + 0.8) * 5.0).powi(2)).exp(), ..room(map) })
}

// ---- on the shelf
/// Burnt halfway down, in a holder with a ring for the finger.
fn candle() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let rho = p.x.hypot(p.z); let a = p.x.atan2(p.z);
        // wax: a hollow on top, a rim that has run over
        let rim = 0.17 + 0.035 * (a * 2.0 + 0.6).sin() + 0.02 * (a * 5.0).sin(); let mut wax = thick(rho - 0.3 + 0.012 * (p.y * 9.0 + a * 2.0).sin(), p.y + 0.3 - (rim - 0.17) * 0.5, 0.46 + (rim - 0.17) * 0.5, 0.05); wax = cut_soft(wax, egg(p - v(0.0, 0.24, 0.0), v(0.23, 0.15, 0.23)), 0.05);
        for (t, len, w) in [(-0.75f32, 0.5f32, 0.05f32), (-0.2, 0.3, 0.042), (0.32, 0.66, 0.055), (0.95, 0.42, 0.045), (1.7, 0.5, 0.05), (-1.5, 0.3, 0.05)] { let q = v(t.sin() * 0.3, 0.0, t.cos() * 0.3); wax = melt(wax, cone(p, q + v(0.0, 0.13, 0.0), q * 1.05 + v(0.0, 0.13 - len, 0.0), w * 0.7, w * 1.25), 0.05); }
        let warm = (-(0.2 - p.y).max(0.0) * 3.4).exp(); let mut all = (wax * 0.85, Stuff { base: 0.72, metal: 0.0, gloss: 30.0, glow: 0.85 * warm });
        // the flame leans a little; dark at its foot
        let f = v(p.x - 0.05 * ((p.y - 0.3) * 3.0).sin(), p.y, p.z); let t = ((f.y - 0.29) / 0.62).clamp(0.0, 1.0); let fat = 0.155 * (t.powf(0.55) * PI).sin().max(0.0).powf(0.85) * (1.15 - 0.5 * t); let flame = ((f.x.hypot(f.z) - fat) * 0.45).max(f.y - 0.91).max(0.29 - f.y); let core = step(0.0, 0.4, t); all = near(all, (flame, Stuff { base: 0.3 + 0.7 * core, glow: 1.0, ..LAMP })); all = near(all, (curve(p, v(0.0, 0.05, 0.0), v(0.0, 0.25, 0.0), v(0.045, 0.36, 0.02), 0.02, 0.014), of(0.02)));
        // the holder: a cup, a dish with a rim, a ring for the finger
        let brass = Stuff { base: 0.4, metal: 0.72, gloss: 90.0, glow: 0.0 }; let cup = ((rho - 0.35 - 0.05 * step(-0.55, -0.42, p.y)).abs() - 0.022).max((p.y + 0.58).abs() - 0.15); let dish = { let h = -0.78 + 0.16 * step(0.5, 0.82, rho); ((p.y - h).abs() * 0.8 - 0.022).max(rho - 0.84) }; let lip = (rho - 0.84).hypot(p.y + 0.62) - 0.036; let hold = p.ry(-0.55); let grip = ring(hold - v(0.98, -0.5, 0.0), 0.15, 0.036); let foot = (rho - 0.42).hypot((p.y + 0.8) * 1.2) - 0.05;
        near(all, (melt(cup, dish, 0.05).min(lip).min(foot).min(grip) * 0.8, brass))
    }
    Art::Flat(|u, w| {
        let room = Room { eye: v(0.0, 1.15, 4.3), to: v(0.06, 0.0, 0.0), wide: 0.285, sun: v(-0.35, 0.8, 0.8), fill: 0.16, rim: 0.5, back: |u, w| { let d = u.hypot(w - 0.5); 0.015 + 0.3 * (-d * d * 5.0).exp() + 0.16 * (-d * 1.7).exp() }, ..room(map) };
        let d = (u + 0.04).hypot((w - 0.5) * 0.8); room.light(u, w) + 0.16 * (-d * d * 22.0).exp()
    })
}
/// Thrown: a white one near, a black one behind it.
fn dice() -> Art {
    const H: f32 = 0.5;
    /// `H` is half its width. Also says how far the middle of the nearest dot is.
    fn die(p: V) -> (f32, f32) {
        let body = both(block(p, v(H, H, H), 0.09), ball(p, H * 1.56)); let a = p.abs(); let (x, y, z, n) = if a.z >= a.x && a.z >= a.y { (p.x, p.y, a.z, if p.z > 0.0 { 5 } else { 2 }) } else if a.x >= a.y { (p.y, p.z, a.x, if p.x > 0.0 { 3 } else { 4 }) } else { (p.x, p.z, a.y, if p.y > 0.0 { 6 } else { 1 }) };
        const O: f32 = 0.265; let (ax, ay) = (x.abs(), y.abs()); let mut d = f32::MAX; if n % 2 == 1 { d = ax.hypot(ay); } if n >= 2 && x * y > 0.0 || n >= 4 { d = d.min((ax - O).hypot(ay - O)); } if n == 6 { d = d.min((ax - O).hypot(ay)); }
        (cut_soft(body, d.hypot(z - H - 0.035) - 0.118, 0.012), d)
    }
    fn map(p: V) -> (f32, Stuff) {
        let q = (p - v(-0.36, -0.34, 0.35)).rz(0.32).rx(0.62).ry(0.7); let (a, da) = die(q); let r = (p - v(0.44, 0.47, -0.45)).rz(-0.5).rx(0.3).ry(-0.62).rz(PI / 2.0); let (b, db) = die(r);
        near((a * 0.9, if da < 0.108 { Stuff { base: 0.02, metal: 0.05, gloss: 60.0, glow: 0.0 } } else { Stuff { base: 0.88, metal: 0.05, gloss: 80.0, glow: 0.0 } }), (b * 0.9, if db < 0.108 { Stuff { base: 1.0, gloss: 20.0, glow: 0.25, metal: 0.0 } } else { Stuff { base: 0.03, metal: 0.13, gloss: 120.0, glow: 0.0 } }))
    }
    Art::Solid(Room { eye: v(0.0, 0.2, 4.4), to: v(0.02, 0.03, 0.0), wide: 0.335, sun: v(-0.35, 1.0, 1.0), fill: 0.36, rim: 0.35, back: |u, w| mix(0.02, 0.86, step(-0.5, 0.75, u * 0.6 + w * 0.8)), ..room(map) })
}
/// For a door nobody has seen: three rings, a stem with collars, and its bit.
fn key() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = p.rz(-0.72).ry(0.45) - v(0.0, 0.02, 0.0); let m = p.both(); let mut d = f32::MAX;
        if p.y > -0.1 {
            // the bow: a clover of rings with a smaller ring and a bead in each
            let up = v(p.x, p.y - 0.86, p.z); let side = v(m.x - 0.29, p.y - 0.42, p.z); for (q, x, y) in [(up, 0.0f32, -0.075f32), (side, -0.07, 0.03)] { let i = q - v(x, y, 0.0); d = d.min(ring(q, 0.225, 0.052)).min(ring(i, 0.115, 0.032)); }
            d = d.min(ball(p - v(0.0, 1.16, 0.0), 0.06)).min(ball(m - v(0.565, 0.37, 0.0), 0.055)).min(ball(m - v(0.27, 0.76, 0.0), 0.05)); d = melt(d, coin(p - v(0.0, 0.53, 0.0), 0.12, 0.075, 0.04), 0.05); d = melt(d, cone(p, v(0.0, 0.4, 0.0), v(0.0, 0.1, 0.0), 0.05, 0.1), 0.05);
        }
        // the stem, turned on a lathe
        let rho = p.x.hypot(p.z); let along = |y: f32, r: f32, h: f32| (rho - r).max(0.0).hypot(p.y - y) - h; let stem = rod(p, v(0.0, 0.2, 0.0), v(0.0, -1.1, 0.0), 0.074); d = d.min(stem).min(along(0.1, 0.1, 0.045)).min(along(0.0, 0.075, 0.03)).min(along(-0.08, 0.085, 0.032)).min(along(-0.52, 0.075, 0.032)).min(along(-1.13, 0.05, 0.05));
        // the bit, with its steps and slots
        let (x, y) = (p.x - 0.28, p.y + 0.82); let mut bit = box2(x, y, 0.27, 0.225, 0.02); bit = cut(bit, box2(x - 0.12, y, 0.055, 0.075, 0.0).min(box2(x - 0.12, y, 0.17, 0.028, 0.0))).max(-box2(x - 0.03, y - 0.23, 0.045, 0.1, 0.0)).max(-box2(x - 0.03, y + 0.23, 0.045, 0.1, 0.0)); d = d.min(thick(bit, p.z, 0.055, 0.015)); (d * 0.9, Stuff { base: 0.9, metal: 0.5, gloss: 110.0, glow: 0.0 })
    }
    Art::Flat(|u, w| { let r = Room { eye: v(0.0, 0.3, 4.4), to: v(0.0, 0.0, 0.0), wide: 0.298, sun: v(-0.4, 0.8, 1.2), fill: 0.3, rim: 0.7, back: |_, _| 0.018, ..room(map) }; r.light(u, w).max(glint(u, w, 0.45, 0.5, 0.36)).max(glint(u, w, -0.5, -0.42, 0.2)) })
}
/// A heart that is shut.
fn lock() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = p.ry(-0.5).rx(0.12); let q = p - v(0.0, -0.36, 0.0); let k = 1.5; let h = heart2(q.x / k, q.y / k) * k; let steel = Stuff { base: 0.85, metal: 0.5, gloss: 90.0, glow: 0.0 };
        // the body: a thick plate, a frame standing up round it, the face swelling inside the frame
        let body = thick(h, q.z, 0.2, 0.05); let frame = thick((h + 0.075).abs() - 0.055, q.z, 0.27, 0.035); let face = puffed(h + 0.14, q.z, 0.3, 0.4); let mut d = body.min(frame).min(face.max(-q.z));
        // rivets along the frame
        let m = q.both(); for (x, y) in [(0.36f32, 0.535f32), (0.66, 0.3), (0.52, -0.1), (0.25, -0.4)] { d = d.min(egg(m - v(x, y, 0.26), v(0.036, 0.036, 0.03))); }
        // where the key goes
        let (x, y) = (q.x, q.y - 0.05); let hole = disc2(x, y - 0.06, 0.088).min(poly2(x, y, &[[-0.04, 0.04], [0.04, 0.04], [0.085, -0.22], [-0.085, -0.22]])); let plate = thick(hole - 0.075, q.z - 0.3, 0.05, 0.02); d = d.min(plate); d = cut(d, thick(hole, q.z - 0.3, 0.16, 0.01)); let deep = hole < 0.004 && q.z > 0.1 && q.z < 0.3;
        let mut all = (d * 0.8, if deep { of(0.0) } else if h < -0.115 && h > -0.2 && q.z < 0.232 { Stuff { base: 0.12, metal: 0.25, ..steel } } else { steel });
        // the shackle
        let s = p - v(0.0, 0.6, 0.0); let arch = if s.y > 0.0 { ring(s, 0.34, 0.088) } else { v((s.x.abs() - 0.34).abs(), 0.0, s.z).len() - 0.088 }.max(-s.y - 0.6); let collar = { let c = v(p.x.abs() - 0.34, p.y - 0.33, p.z); (c.x.hypot(c.z) - 0.1).max(0.0).hypot(c.y) - 0.035 }; all = near(all, (arch.min(collar), CHROME)); all
    }
    Art::Solid(Room { eye: v(0.0, 0.35, 4.3), to: v(0.0, 0.02, 0.0), wide: 0.3, sun: v(-0.5, 0.8, 0.9), fill: 0.25, rim: 0.5, back: |u, w| 0.012 + 0.045 * step(1.3, 0.2, u.hypot(w)), ..room(map) })
}
/// Looked into from above: dark inside, stones round the foot.
fn crown() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let far = ball(p, 1.25); if far > 0.3 { return (far, CHROME); } let p = p.rz(0.16).rx(-0.06).ry(0.2) + v(0.0, 0.1, 0.0); let rho = p.x.hypot(p.z); let a = p.x.atan2(p.z); let gold = Stuff { base: 0.9, metal: 0.45, gloss: 100.0, glow: 0.0 };
        const N: f32 = 8.0; let e = TAU / N; let b = a - (a / e).round() * e; let y = p.y; let wall = 0.7 + 0.2 * step(-0.4, 0.8, y); let s = (b / (e * 0.5)).abs();
        // the points, cut out of a wall that opens upwards
        let top = 0.02 + 0.56 * (1.0 - s).max(0.0).powf(1.7); let q = v(rho * b.sin(), y, rho * b.cos() - wall); let hole = disc2(q.x, y - 0.03, 0.062); let sheet = (q.z.abs() - 0.022).max((y - top) * 0.45).max(-0.5 - y).max(-hole); let edge = (((y - top) * 0.45).abs().hypot(q.z) - 0.028).max(-0.2 - y); let mut d = sheet.min(edge) * 0.75; let lining = q.z < -0.012 && y < top - 0.05;
        d = d.min(ball(q - v(0.0, 0.63, 0.0), 0.078)).min(ball(q - v(0.0, 0.52, 0.0), 0.045));
        // the ring it stands on, with beads along both sides
        d = d.min(thick((y + 0.36).abs() - 0.13, rho - wall, 0.05, 0.02)); let ee = TAU / 44.0; let bb = a - (a / ee).round() * ee; let bead = v(rho * bb.sin(), (y + 0.36).abs() - 0.15, rho * bb.cos() - wall - 0.02); d = d.min(ball(bead, 0.044));
        // stones: a long one under every point, a round one between
        let g = b.abs() - e * 0.5; let long = egg(v(q.x, y + 0.36, q.z - 0.05), v(0.115, 0.082, 0.065)); let round = ball(v(rho * g.sin(), y + 0.36, rho * g.cos() - wall - 0.04), 0.055); let set = (v(q.x * 0.72, y + 0.36, 0.0).len() - 0.095).hypot(q.z - 0.05) - 0.016; d = d.min(set * 0.8);
        near((d, if lining { Stuff { base: 0.05, metal: 0.06, gloss: 20.0, glow: 0.0 } } else { gold }), (long.min(round), Stuff { base: 0.06, metal: 0.3, gloss: 190.0, glow: 0.0 }))
    }
    Art::Flat(|u, w| { let r = Room { eye: v(0.0, 2.0, 4.0), to: v(0.0, 0.02, 0.0), wide: 0.3, sun: v(-0.5, 0.7, 1.0), fill: 0.3, rim: 0.6, back: |u, w| 0.02 + 0.06 * step(1.0, 0.0, u.hypot(w + 0.1)), ..room(map) }; r.light(u, w).max(glint(u, w, -0.5, 0.52, 0.3)).max(glint(u, w, 0.42, -0.4, 0.2)) })
}
/// Somebody's, for years. Taken with a flash.
fn bear() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let wall = p.z + 0.95; let floor = p.y + 1.02; let back = (melt(wall, floor, 1.0), of(0.62)); let far = ball(p, 1.3); if far > 0.3 { return near((far, CLAY), back); }
        let p = p.ry(-0.32); let m = p.both(); let hd = (p - v(0.0, 0.42, 0.03)).rz(0.12); let h = hd.both();
        let mut fur = egg(hd, v(0.46, 0.41, 0.4)); fur = melt(fur, cut_soft(egg(h - v(0.36, 0.36, -0.03), v(0.18, 0.18, 0.1)), egg(h - v(0.365, 0.35, 0.09), v(0.105, 0.105, 0.06)), 0.03), 0.04); fur = melt(fur, egg(hd - v(0.0, -0.1, 0.34), v(0.215, 0.165, 0.17)), 0.05);
        let trunk = melt(egg(p - v(0.0, -0.32, 0.0), v(0.43, 0.46, 0.37)), egg(p - v(0.0, -0.45, 0.08), v(0.42, 0.36, 0.36)), 0.1); fur = melt(fur, trunk, 0.04); let arm = cone(m, v(0.36, -0.06, 0.05), v(0.6, -0.42, 0.26), 0.13, 0.15); let leg = cone(m, v(0.28, -0.74, 0.12), v(0.44, -0.78, 0.55), 0.2, 0.185); fur = fur.min(arm).min(leg);
        // the seams, then the hair
        let seam = (-(p.x / 0.012).powi(2)).exp() * step(-0.05, 0.05, p.z) * step(0.0, -0.1, p.y); fur += 0.016 * seam; if fur < 0.05 { fur += 0.011 * fuzz(v(p.x * 52.0, p.y * 26.0 + p.z * 9.0, p.z * 52.0)) + 0.012 * fuzz(v(p.x * 120.0, p.y * 55.0, p.z * 120.0)); }
        let light = hd.z > 0.3 && egg(hd - v(0.0, -0.1, 0.34), v(0.215, 0.165, 0.2)) < 0.02 && fur < 0.03; let inner = egg(h - v(0.365, 0.35, 0.09), v(0.115, 0.115, 0.1)) < 0.0; let mut all = (fur * 0.75, of(if light || inner { 0.8 } else { 0.38 }));
        // soles
        let sole = egg((m - v(0.455, -0.775, 0.715)).ry(-0.1), v(0.15, 0.165, 0.045)); all = near(all, (sole, of(0.82)));
        // eyes, nose, the thread of its mouth
        all = near(all, (egg(h - v(0.165, 0.05, 0.355), v(0.062, 0.066, 0.045)).min(egg(hd - v(0.0, -0.035, 0.495), v(0.075, 0.05, 0.035))), Stuff { base: 0.015, metal: 0.1, gloss: 150.0, glow: 0.0 })); let (x, y) = (hd.x, hd.y); if hd.z > 0.3 { let mouth = line2(x, y, [0.0, -0.06], [0.0, -0.14], 0.009).min(((x.abs() - 0.055).hypot(y + 0.135) - 0.055).abs().max(y + 0.135) - 0.009); all = near(all, (thick(mouth, egg(hd - v(0.0, -0.1, 0.34), v(0.215, 0.165, 0.17)), 0.025, 0.005) * 0.7, of(0.02))); }
        // a bow at its neck
        let b = p - v(0.0, 0.03, 0.39); let bm = b.both().rz(0.12); let loops = { let q = bm - v(0.2, 0.0, 0.0); let half = 0.05 + 0.08 * step(-0.18, 0.12, q.x); let crease = 0.013 * (q.y / half * 6.0).cos() * step(0.12, -0.16, q.x); ((q.y.abs() - half).max(q.x.abs() - 0.16 + 0.02 * (q.y * 20.0).cos()) + 0.03).max(q.z.abs() - 0.045 - crease) - 0.03 }; let ends = block(b.both().rz(0.85) - v(0.2, 0.02, -0.02), v(0.14, 0.05, 0.018), 0.012); let knot = egg(b, v(0.065, 0.07, 0.07)); near(near(all, (loops.min(ends).min(knot) * 0.7, Stuff { base: 0.92, metal: 0.0, gloss: 30.0, glow: 0.0 })), back)
    }
    Art::Solid(Room { eye: v(0.0, 0.55, 4.2), to: v(0.0, -0.08, 0.0), wide: 0.3, sun: v(0.32, 0.42, 1.0), fill: 0.12, rim: 0.05, back: dark, ..room(map) })
}
/// Twisted out of one long balloon, cast in metal, on a shining floor.
fn balloon() -> Art {
    const SHINE: Stuff = Stuff { base: 0.95, metal: 0.72, gloss: 160.0, glow: 0.0 }; const FLOOR: Stuff = Stuff { base: 0.01, metal: 0.11, gloss: 80.0, glow: 0.0 };
    /// one part of it, a little thinner at its ends
    fn part(p: V, a: V, b: V, r: f32) -> f32 { let c = p - (a + b) * 0.5; let n = (b - a).unit(); let y = c.dot(n); let l = (b - a).len() * 0.5 + r * 0.95; let k = ((y / l).abs().powf(2.8) + (c.dot(c) - y * y) / (r * r)).sqrt(); (k - 1.0) * r * 0.85 }
    fn map(p: V) -> (f32, Stuff) {
        let floor = p.y + 0.93; let q = p.ry(-0.55); let far = ball(p, 1.25); if far > 0.3 { return near((far, CHROME), (floor, FLOOR)); }
        let m = v(q.x, q.y, q.z.abs()); let body = part(q, v(-0.2, -0.05, 0.0), v(0.36, -0.03, 0.0), 0.215); let neck = part(q, v(-0.47, 0.17, 0.0), v(-0.5, 0.33, 0.0), 0.17); let ear = part(m, v(-0.4, 0.62, 0.16), v(-0.24, 0.95, 0.24), 0.15); let nose = part(q, v(-0.72, 0.53, 0.0), v(-0.96, 0.47, 0.0), 0.175).min(egg(q - v(-1.155, 0.43, 0.0), v(0.055, 0.045, 0.045))); let fore = part(m, v(-0.42, -0.24, 0.18), v(-0.46, -0.72, 0.24), 0.18); let hind = part(m, v(0.58, -0.24, 0.18), v(0.62, -0.72, 0.24), 0.18); let tail = part(q, v(0.66, 0.2, 0.0), v(0.84, 0.6, 0.0), 0.105).min(cone(q, v(0.89, 0.69, 0.0), v(0.93, 0.79, 0.0), 0.03, 0.055));
        // where it is twisted
        let knots = ball(q - v(-0.43, 0.0, 0.0), 0.13).min(ball(q - v(-0.5, 0.52, 0.0), 0.13)).min(ball(q - v(0.58, 0.03, 0.0), 0.13)); near((melt(body.min(neck).min(ear).min(nose).min(fore).min(hind).min(tail), knots, 0.02) * 0.95, SHINE), (floor, FLOOR))
    }
    Art::Solid(Room { eye: v(0.0, 0.62, 4.4), to: v(-0.05, 0.0, 0.0), wide: 0.31, sun: v(-0.5, 1.0, 0.8), fill: 0.4, rim: 0.12, back: |_, w| 0.015 + 0.06 * step(0.9, -0.1, w), ..room(map) })
}
/// A ball of small mirrors in a dark hall, and what it throws at the walls.
fn mirrorball() -> Art {
    Art::Flat(|u, w| {
        const R: f32 = 0.64; let (x, y) = (u, w + 0.1); let r = x.hypot(y); let stars = [(-0.27f32, 0.2f32, 0.42f32), (0.3, -0.16, 0.22), (0.12, 0.44, 0.2)].iter().fold(0.0f32, |s, (a, b, k)| s.max(glint(x, y, *a, *b, *k)));
        let rows = 19.0; if r < R {
            let n = v(x / R, y / R, (1.0 - r * r / R / R).max(0.0).sqrt()).rx(0.32).rz(0.1).ry(0.3); let lat = n.y.clamp(-1.0, 1.0).asin(); let i = ((lat / PI + 0.5) * rows).floor(); let mid = ((i + 0.5) / rows - 0.5) * PI; let many = (mid.cos() * rows * 2.0).round().max(3.0); let lon = (n.x.atan2(n.z) / TAU + 0.5) * many; let j = lon.floor(); let (fx, fy) = ((lon - j - 0.5).abs(), ((lat / PI + 0.5) * rows - i - 0.5).abs());
            let seam = step(0.5, 0.42, fx.max(fy)); let a = ((j + 0.5) / many - 0.5) * TAU; let h = |k| hash(i as i32, j as i32, k) - 0.5; let t = v(a.sin() * mid.cos(), mid.sin(), a.cos() * mid.cos()); let t = (t + v(h(1), h(2), h(3)) * 0.13).unit().ry(-0.3).rz(-0.1).rx(-0.32);
            // every mirror looks at another place of the hall
            let z = t.z; let to = v(2.0 * z * t.x, 2.0 * z * t.y, 2.0 * z * z - 1.0); let lamp = |l: V, k: f32| to.dot(l.unit()).max(0.0).powf(k); let l = 0.09 + 0.3 * step(-0.7, 0.9, n.x * -0.6 + n.y * 0.6 + n.z * 0.3) + 1.3 * lamp(v(-0.75, 0.65, 0.5), 6.0) + 0.9 * lamp(v(0.85, -0.35, 0.35), 14.0) + 0.6 * lamp(v(0.3, 0.95, 0.1), 16.0) + 0.45 * lamp(v(-0.5, -0.8, 0.1), 12.0) + 0.75 * (h(4) + 0.5).powi(5) + 0.1 * (h(5) + 0.5); let bent = 1.0 + 0.25 * (fx - fy); return (l * bent * seam + 0.01).max(stars);
        }
        // its cap and the cord
        let cap = box2(x - 0.055, y - R, 0.085, 0.05, 0.015).min(box2(x - 0.055, y - R - 0.3, 0.008, 0.3, 0.0)); if cap < 0.0 { return 0.35 + 0.4 * step(0.08, -0.08, x); }
        // spots of light: the same rows, thrown outwards
        let far = (r / R).ln() * 5.2; let i = far.floor(); let many = 18.0; let turn = (x.atan2(y) / TAU + 0.5) * many + i * 0.5; let j = turn.floor(); let h = |k| hash(i as i32 + 40, (j.rem_euclid(many)) as i32, k); let (fx, fy) = ((turn - j - 0.5 + (h(1) - 0.5) * 0.35).abs(), (far - i - 0.5 + (h(2) - 0.5) * 0.3).abs()); let soft = 0.05 + 0.06 * i; let spot = step(0.24 + soft, 0.2 - soft * 0.5, fx.max(fy)); let on = step(0.55, 0.7, h(3)) * (0.3 + 0.7 * h(4)); let halo = 0.05 * (-(r - R) * 5.0).exp(); (0.015 + halo + 0.5 * spot * on).max(stars)
    })
}
