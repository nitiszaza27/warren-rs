//! Animals: some are solids in a room, some are flat and shaded by hand.
use super::kit::*;
use std::{f32::consts::{PI, TAU}, sync::LazyLock};

pub const ALL: &[(&str, fn() -> Art)] = &[("cat", cat), ("bunny", bunny), ("moth", moth), ("dolphin", dolphin), ("snake", snake), ("bat", bat), ("swan", swan), ("jelly", jelly), ("koi", koi)];

// ---- helpers
/// A smooth line through evenly spaced heights, t from 0 to 1.
fn run(t: f32, k: &[f32]) -> f32 { let n = k.len() - 1; let x = t.clamp(0.0, 1.0) * n as f32; let i = (x as usize).min(n - 1); let f = x - i as f32; let (a, b, c, d) = (k[i.saturating_sub(1)], k[i], k[i + 1], k[(i + 2).min(n)]); b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a))) }
/// Points on a smooth line through `k`, each with its thickness.
fn hose(k: &[[f32; 4]], n: usize) -> Vec<(V, f32)> { let of = |c: usize, t: f32| run(t, &k.iter().map(|p| p[c]).collect::<Vec<_>>()); (0..=n).map(|i| { let t = i as f32 / n as f32; (v(of(0, t), of(1, t), of(2, t)), of(3, t)) }).collect() }
/// How far from such a hose, and where along it (0 to 1).
fn to_hose(p: V, h: &[(V, f32)]) -> (f32, f32) { let mut best = (f32::MAX, 0.0); for i in 0..h.len() - 1 { let (a, b) = (h[i], h[i + 1]); let (pa, ba) = (p - a.0, b.0 - a.0); let t = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0); let d = (pa - ba * t).len() - mix(a.1, b.1, t); if d < best.0 { best = (d, (i as f32 + t) / (h.len() - 1) as f32); } } best }
/// A closed smooth outline through `k`.
fn outline(k: &[[f32; 2]], each: usize) -> Vec<[f32; 2]> { let n = k.len(); let mut o = vec![]; for i in 0..n { let p = [k[(i + n - 1) % n], k[i], k[(i + 1) % n], k[(i + 2) % n]]; for s in 0..each { let f = s as f32 / each as f32; o.push([0, 1].map(|c| { let (a, b, c, d) = (p[0][c], p[1][c], p[2][c], p[3][c]); b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a))) })); } } o }
fn turn(x: f32, y: f32, a: f32) -> (f32, f32) { let (s, c) = a.sin_cos(); (x * c - y * s, x * s + y * c) }
/// A sky of small stars, none near another.
fn stars(u: f32, w: f32, n: f32, many: f32) -> f32 { let (x, y) = (u * n, w * n); let (i, j) = (x.floor() as i32, y.floor() as i32); if hash(i, j, 71) > many { return 0.0; } let (a, b) = (0.25 + hash(i, j, 72) * 0.5, 0.25 + hash(i, j, 73) * 0.5); let (dx, dy) = ((x - x.floor() - a).abs() / n, (y - y.floor() - b).abs() / n); let big = 0.004 + 0.006 * hash(i, j, 74).powi(3); step(big, big * 0.3, dx.hypot(dy)) + 0.8 * step(big * 4.0, 0.0, dx.max(dy)) * step(0.004, 0.0, dx.min(dy)) }

// ---- a cat that looks up from beside the screen
fn cat() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let far = ball(p - v(0.0, -0.15, 0.0), 1.55); if far > 0.3 { return (far, CLAY); }
        let h = (p - v(0.0, 0.02, 0.0)).ry(-0.42).rz(-0.13).rx(0.06); let q = h.both();
        // the head
        let mut d = egg(h, v(0.66, 0.56, 0.54)); d = melt(d, egg(q - v(0.3, -0.18, 0.16), v(0.34, 0.26, 0.32)), 0.16); d = melt(d, cone(h, v(0.0, 0.16, 0.42), v(0.0, -0.1, 0.55), 0.13, 0.075), 0.12);
        let muzzle = egg(q - v(0.095, -0.225, 0.5), v(0.15, 0.115, 0.13)); d = melt(d, melt(muzzle, egg(h - v(0.0, -0.345, 0.42), v(0.13, 0.09, 0.11)), 0.03), 0.07);
        // ears: hollow cones, pressed flat
        let e = (q - v(0.4, 0.36, -0.06)).rz(0.3).ry(-0.25); let ez = v(e.x, e.y, e.z / 0.5); let shell = cone(ez, v(0.0, -0.05, 0.0), v(0.03, 0.6, 0.0), 0.29, 0.035) * 0.5; let hollow = cone(ez, v(0.0, 0.0, 0.22), v(0.03, 0.53, 0.09), 0.23, 0.02) * 0.5; let ear = cut_soft(shell, hollow, 0.03); d = melt(d, ear, 0.07);
        let inside = step(0.02, -0.0, hollow) * step(0.0, 0.1, e.y);
        // eyes sit in the head behind slanting lids
        let eye = v(0.262, 0.0, 0.352); let o = q - eye; let (ex, ey) = turn(o.x, o.y, -0.2); let slit = (ex.hypot(ey + 0.115) - 0.255).max(ex.hypot(ey - 0.075) - 0.225); let lid = cut_soft(ball(o, 0.22), both(slit, -o.z), 0.02); d = melt(d, lid, 0.05); d = cut_soft(d, both(slit + 0.004, -(o.z - 0.02)), 0.02);
        // the hair lies away from the nose
        let (cx, cy) = (h.x, h.y + 0.08); let (r, a) = (cx.hypot(cy), cx.atan2(cy)); let mut hair = 0.5; if d < 0.05 { hair = mix(0.5, cloud(a * 46.0 + r * 4.0, r * 6.0 + h.z * 5.0, 2), step(0.1, 0.4, r)); d -= (hair - 0.5) * 0.013; }
        // stripes, and white round the mouth
        let top = step(0.12, 0.26, h.y) * step(0.62, 0.45, a.abs()); let bars = step(0.35, 0.75, (a * 15.0).cos()) * top; let side = step(0.25, 0.7, ((q.y + 0.1) * 21.0 + q.x * 5.0).sin()) * step(0.44, 0.56, q.x) * step(0.25, 0.1, q.y); let mask = step(0.3, 0.18, (h.x / 1.1).hypot((h.y + 0.28) / 0.9)); let coat = mix(mix(0.78, 0.12, bars.max(side)), 1.0, mask); let coat = mix(coat, 0.95, step(0.1, 0.02, (slit - 0.01).abs()) * 0.55); let coat = mix(coat, 0.2 + 0.5 * step(0.55, 0.8, cloud(e.x * 40.0, e.y * 4.0, 1)) * step(0.0, 0.3, e.y) * step(0.45, 0.2, e.y), inside); let fur = Stuff { base: coat * (0.55 + 0.9 * hair), gloss: 8.0, ..CLAY };
        let mouth = line2(h.x.abs(), h.y, [0.0, -0.17], [0.0, -0.235], 0.006).min((((h.x.abs() - 0.075).hypot(h.y + 0.225) - 0.075).abs() - 0.006).max(h.y + 0.235)); let fur = if h.z > 0.3 && mouth < 0.004 { of(0.03) } else { fur };
        // what the eyes show: a ring of light, a wide pupil, two windows in it
        let (gx, gy) = (h.x - eye.x * h.x.signum(), o.y); let (lx, ly) = (gx + 0.035, gy + 0.005); let r2 = lx.hypot(ly); let iris = mix(0.62, 1.0, step(0.06, -0.12, ly)) * (0.86 + 0.14 * (lx.atan2(ly) * 22.0).sin()); let mut look = mix(0.02, iris, step(0.108, 0.122, r2)); look *= step(0.2, 0.18, r2); look = look.max(step(0.045, 0.035, (gx + 0.075).hypot(gy - 0.05))).max(0.8 * step(0.022, 0.014, (gx - 0.015).hypot(gy + 0.06))); let ball_ = (ball(o, 0.19), Stuff { base: look, glow: 1.0, ..LAMP });
        let nose = (melt(egg(h - v(0.0, -0.125, 0.625), v(0.062, 0.032, 0.04)), egg(h - v(0.0, -0.15, 0.62), v(0.026, 0.04, 0.035)), 0.02), Stuff { base: 0.2, metal: 0.05, gloss: 40.0, glow: 0.0 });
        let mut all = near(near((d * 0.72, fur), ball_), nose);
        if h.z > 0.2 && h.y < 0.1 { let w = [(-0.02f32, 0.05f32), (-0.045, -0.02), (-0.07, -0.1)].iter().map(|(y, t)| { let a = v(0.17, -0.2 + y, 0.56); let m = v(0.42, -0.165 + y + t, 0.62); let c = v(0.68, -0.18 + y + t * 1.7, 0.6); let b = v(0.92, -0.25 + y + t * 2.4, 0.5); cone(q, a, m, 0.008, 0.007).min(cone(q, m, c, 0.007, 0.006)).min(cone(q, c, b, 0.006, 0.003)) }).fold(9.0, f32::min); all = near(all, (w * 0.8, Stuff { base: 1.0, glow: 1.0, ..LAMP })); }
        // chest, collar and a small heart on it
        let mut chest = melt(egg(p - v(0.06, -1.25, -0.2), v(0.74, 0.72, 0.5)), cone(p, v(0.0, -0.3, -0.1), v(0.02, -0.8, -0.12), 0.38, 0.42), 0.2); let ch = if chest < 0.05 { cloud(p.x * 38.0, p.y * 9.0, 2) } else { 0.5 }; chest -= (ch - 0.5) * 0.016; let bib = step(0.42, 0.26, (p.x - 0.04).abs()).max(step(0.5, 0.8, ((p.y + p.x.abs() * 0.5) * 22.0).sin() * 0.5 + 0.5) * 0.6); all = near(all, (chest * 0.75, Stuff { base: mix(0.3, 0.95, bib) * (0.55 + 0.9 * ch), gloss: 8.0, ..CLAY }));
        let c = (p - v(0.0, -0.6, -0.1)).rx(0.2); let band = ((c.x / 1.02).hypot(c.z) - 0.425).hypot(c.y * 0.75) - 0.034; all = near(all, (band * 0.8, BLACK)); let t = (p - v(0.1, -0.8, 0.4)).ry(0.2); all = near(all, (puffed(heart2(t.x / 0.22, t.y / 0.22) * 0.22, t.z, 0.05, 0.07), CHROME)); all
    }
    Art::Solid(Room { eye: v(0.0, 0.1, 4.6), to: v(0.0, -0.02, 0.0), wide: 0.285, sun: v(-0.45, 0.75, 0.95), fill: 0.13, rim: 0.7, back: |u, w| 0.01 + 0.03 * step(0.9, 0.0, u.hypot(w)), ..room(map) })
}

// ---- a white rabbit on a round chessboard
fn bunny() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let tile = ((p.x * 1.45 + p.z * 1.45 + 0.5).floor() + (p.x * 1.45 - p.z * 1.45 + 0.3).floor()).rem_euclid(2.0); let top = p.y > -0.935; let floor = (coin(v(p.x, p.z, p.y + 0.98), 1.16, 0.06, 0.015), Stuff { base: if top { mix(0.02, 0.42, tile) } else { 0.7 }, metal: if top { 0.1 } else { 0.0 }, gloss: 60.0, glow: 0.0 });
        let far = ball(p - v(0.0, 0.05, 0.0), 1.3); if far > 0.3 { return near(floor, (far, CLAY)); }
        let b = p.ry(-0.5) - v(-0.02, 0.0, 0.0); let q = v(b.x, b.y, b.z.abs());
        // haunch, chest, legs
        let mut d = egg(b - v(0.3, -0.42, 0.0), v(0.52, 0.45, 0.38)); d = melt(d, egg(b - v(-0.17, -0.36, 0.0), v(0.33, 0.42, 0.28)), 0.22); d = melt(d, egg(q - v(0.36, -0.56, 0.24), v(0.34, 0.3, 0.17)), 0.05); d = melt(d, egg(q - v(0.12, -0.85, 0.3), v(0.32, 0.075, 0.095)), 0.04);
        d = melt(d, cone(q, v(-0.3, -0.45, 0.14), v(-0.38, -0.82, 0.13), 0.13, 0.07), 0.07); d = melt(d, egg(q - v(-0.45, -0.86, 0.13), v(0.14, 0.065, 0.08)), 0.04);
        // the head turns to who looks
        let h = (b - v(-0.36, 0.12, 0.05)).ry(-0.42).rz(0.05) * (1.0 / 1.14); let g = v(h.x, h.y, h.z.abs()); let mut k = egg(h, v(0.32, 0.255, 0.23)); k = melt(k, egg(h - v(-0.24, -0.07, 0.0), v(0.16, 0.14, 0.145)), 0.1); k = melt(k, egg(g - v(-0.09, -0.11, 0.11), v(0.19, 0.14, 0.13)), 0.08); d = melt(d, k * 1.14, 0.14);
        // ears, hollow in front, one a little lower
        let left = h.z > 0.0; let e = (g - v(0.07, 0.17, 0.09)).rx(if left { -0.1 } else { -0.2 }).rz(if left { 0.38 } else { 0.1 }); let e = e.ry(0.95); let ear = egg(e - v(0.0, 0.4, 0.0), v(0.14, 0.46, 0.07)); let hollow = egg(e - v(0.0, 0.42, 0.066), v(0.1, 0.385, 0.07)); let ear = cut_soft(ear, hollow, 0.02) * 1.14; d = melt(d, ear, 0.05); let inside = step(0.02, 0.0, hollow) * step(0.03, 0.0, ear);
        let tail = ball(b - v(0.8, -0.5, 0.0), 0.16); d = melt(d, tail, 0.03);
        let mut hair = 0.5; if d < 0.05 { let bend = cloud(b.x * 3.0 + b.z * 2.0, b.y * 3.0, 1); hair = cloud(b.x * 14.0 + b.z * 11.0, (b.y + 0.35 * b.x) * 34.0 + bend * 14.0, 2); d -= (hair - 0.5) * 0.008; }
        let fur = Stuff { base: mix(0.98, 0.34, inside) * (0.72 + 0.5 * hair), gloss: 7.0, ..CLAY };
        let o = g - v(-0.12, 0.055, 0.19); let eye = (egg(o, v(0.062, 0.066, 0.045)), if (o.x + 0.015).hypot(o.y - 0.03) < 0.016 { LAMP } else { Stuff { base: 0.01, metal: 0.03, gloss: 150.0, glow: 0.0 } }); let nose = (egg(h - v(-0.395, -0.03, 0.0), v(0.03, 0.026, 0.045)).min(line2(h.y, h.z, [-0.05, 0.0], [-0.1, 0.0], 0.006).max(k - 0.004).max(h.x + 0.2)), of(0.12)); let nose = (nose.0 * 1.14, nose.1); let eye = (eye.0 * 1.14, eye.1); let feel = if h.x < 0.0 { [(0.05f32, 0.02f32), (0.0, -0.05), (-0.06, -0.11)].iter().map(|(a, y)| cone(g, v(-0.33, -0.06, 0.07), v(-0.37 + a, y - 0.05, 0.36), 0.005, 0.003)).fold(9.0, f32::min) } else { 9.0 }; let nose = near(nose, (feel, Stuff { base: 0.8, ..LAMP }));
        near(floor, near(near((d * 0.75, fur), eye), nose))
    }
    Art::Solid(Room { eye: v(0.0, 0.75, 4.6), to: v(0.0, 0.0, 0.0), wide: 0.304, sun: v(-0.42, 0.75, 0.95), fill: 0.17, rim: 0.45, back: |_, _| 0.01, ..room(map) })
}

// ---- a moth, seen from above
fn moth() -> Art {
    static FORE: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| outline(&[[0.04, 0.2], [0.2, 0.36], [0.48, 0.53], [0.74, 0.62], [0.88, 0.6], [0.885, 0.48], [0.8, 0.3], [0.74, 0.1], [0.66, -0.08], [0.44, -0.08], [0.2, -0.04], [0.04, 0.02]], 5));
    static HIND: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| outline(&[[0.03, 0.08], [0.3, 0.06], [0.58, -0.02], [0.68, -0.2], [0.62, -0.42], [0.46, -0.6], [0.3, -0.68], [0.17, -0.6], [0.09, -0.4], [0.03, -0.16]], 5));
    /// One wing: where it starts, its eye, and how light it is there
    fn wing(x: f32, y: f32, d: f32, root: [f32; 2], eye: [f32; 3], long: f32) -> f32 {
        let (dx, dy) = (x - root[0], y - root[1]); let (r, a) = (dx.hypot(dy) / long, dy.atan2(dx)); let wave = 0.018 * (a * 26.0).sin(); let dust = cloud(x * 60.0, y * 60.0, 2) - 0.5;
        let mut l = mix(0.5, 0.86, step(0.25, 0.75, r)) + 0.1 * (cloud(x * 7.0, y * 7.0, 3) - 0.5); let band = |at: f32, w: f32| step(w, w * 0.4, (r + wave - at).abs());
        l = mix(l, 0.1, band(0.33, 0.035)); l = mix(l, 0.96, band(0.39, 0.03)); l = mix(l, 0.14, band(0.74, 0.03)); l = mix(l, 0.97, band(0.79, 0.03));
        // the edge: dark, with a row of light moons in it
        let rim = -d + 0.012 * (a * 40.0).sin(); l = mix(l, 0.13, step(0.085, 0.07, rim) * step(0.45, 0.6, r)); l = mix(l, 0.9, step(0.3, 0.75, (a * 40.0).cos()) * step(0.022, 0.012, (rim - 0.045).abs()) * step(0.5, 0.65, r)); l = mix(l, 0.75, step(0.016, 0.008, -d));
        l *= 1.0 - 0.3 * step(0.8, 1.0, (a * 20.0).cos().abs()) * step(0.05, 0.3, r); let e = (x - eye[0]).hypot((y - eye[1]) * 1.12) / eye[2];
        if e < 1.12 { l = 0.05; } if e < 0.94 { l = 0.98; } if e < 0.76 { l = mix(0.1, 0.55, step(0.35, 0.72, e)); } if e < 0.36 { l = 0.03; } if (x - eye[0] + eye[2] * 0.22).hypot(y - eye[1] - eye[2] * 0.22) < eye[2] * 0.13 { l = 1.0; }
        (l + dust * 0.22) * (0.72 + 0.28 * step(0.0, 0.25, r))
    }
    fn light(u: f32, w: f32) -> f32 {
        let (u, w) = turn(u, w, 0.22); let (x, y) = (u.abs() * 1.12, w * 1.12 - 0.03); let mut l = 0.01 + 0.02 * (-(u * u + w * w) * 2.2).exp(); if x.hypot(y) > 1.15 { return l; }
        let fore = poly2(x, y, &FORE); let hind = poly2(x, y, &HIND);
        if hind < 0.0 { l = wing(x, y, hind, [0.02, -0.02], [0.4, -0.3, 0.13], 0.72) * (0.9 - 0.2 * x); l *= 1.0 - 0.75 * step(0.09, 0.0, fore); }
        if fore < 0.0 { l = wing(x, y, fore, [0.02, 0.12], [0.5, 0.24, 0.105], 0.96); let lead = line2(x, y, [0.04, 0.2], [0.48, 0.53], 0.0).min(line2(x, y, [0.48, 0.53], [0.8, 0.62], 0.0)); l = l.max(0.9 * step(0.03, 0.012, lead)); l *= 0.82 + 0.25 * step(-0.1, 0.6, y); }
        // the body: a thick coat, then rings
        let hairy = cloud(x * 50.0, y * 14.0, 2); let edge = (hairy - 0.5) * 0.045; let chest = (x / 0.115).hypot((y - 0.13) / 0.18) - 1.0 + edge * 5.0; let belly = (x / (0.085 * step(-0.66, -0.2, y).max(0.25))).hypot(((y + 0.2) / 0.36).powi(3)) - 1.0 + edge * 4.0; let head = x.hypot((y - 0.33) * 1.15) - 0.062;
        if belly < 0.0 && y < 0.05 { let n = 1.0 - (x / 0.1).powi(2); l = mix(0.12, 0.95, step(-0.3, 0.6, (y * 62.0 + x * x * 160.0).sin())) * (0.35 + 0.65 * n) * (0.7 + 0.5 * hairy); }
        if head < 0.0 { l = 0.62 * (0.6 + 0.8 * hairy); if (x - 0.045).hypot(y - 0.35) < 0.02 { l = 0.02; } } if chest < 0.0 { l = (1.0 - 0.55 * (x / 0.12).powi(2)) * (0.62 + 0.62 * hairy) * mix(1.0, 0.18, step(0.035, 0.02, (x - 0.055).abs()) * step(0.0, 0.1, y)); }
        // feathered feelers
        if y > 0.33 && y < 0.8 { let t = ((y - 0.37) / 0.33).clamp(0.0, 1.0); let mid = 0.03 + 0.27 * t.powf(0.8) - 0.05 * t * t; let off = (x - mid) * 0.82; let wide = 0.075 * (t * PI).sin().max(0.0).powf(0.6); if y > 0.37 && y < 0.7 { let comb = 0.5 + 0.5 * ((y + off.abs() * 0.7) * 190.0).sin(); let on = step(0.012, 0.006, off.abs()).max(step(wide, wide * 0.8, off.abs()) * step(0.35, 0.6, comb) * 0.9); l = mix(l, 0.95, on); } }
        l
    }
    Art::Flat(light)
}

// ---- a dolphin over a night sea, as on a computer of 1999
fn dolphin() -> Art {
    const BIG: f32 = 1.12; const HALF: f32 = 0.86; const LONG: f32 = BIG * HALF * 2.0;
    fn sea(x: f32, z: f32) -> f32 { 0.05 * (x * 3.1 + z * 1.7).sin() + 0.035 * (z * 5.3 - x * 2.2 + 1.0).sin() + 0.018 * (x * 9.0 + z * 7.0).sin() + 0.012 * (z * 15.0 - x * 11.0).sin() }
    fn map(p: V) -> (f32, Stuff) {
        let foam = if p.y < -0.6 { let r = (p.x + 0.98).hypot(p.z - 0.05); step(0.55, 0.1, r) * step(0.35, 0.7, cloud(p.x * 9.0, p.z * 9.0, 3)) } else { 0.0 }; let water = ((p.y + 0.97 - if p.y < -0.6 { sea(p.x, p.z) + foam * 0.05 } else { 0.0 }) * 0.7, Stuff { base: mix(0.0, 0.95, foam), metal: mix(0.06, 0.0, foam), gloss: 80.0, glow: 0.0 });
        let far = ball(p, 1.4); if far > 0.3 { return near(water, (far, PLASTIC)); }
        // drops thrown up behind it
        let mut drops = 9.0f32; if p.x < -0.2 && p.y < 0.1 { for i in 0..24 { let (a, b, c) = (hash(i, 1, 5), hash(i, 2, 5), hash(i, 3, 5)); drops = drops.min(ball(p - v(-1.12 + a * 0.62, -0.86 + b * b * 0.75, -0.25 + c * 0.6), 0.007 + 0.022 * hash(i, 4, 5).powi(3))); } }
        let q = (p * (1.0 / 1.12)).ry(0.5) - v(0.16, -0.66, 0.0); let q = q.rz(-2.02); let a = q.y.atan2(q.x).clamp(-HALF, HALF); let s = 0.5 - a / HALF * 0.5; let (sn, cs) = a.sin_cos(); let off = q - v(cs * BIG, sn * BIG, 0.0); let up = off.x * cs + off.y * sn; let r = run(s, &[0.035, 0.062, 0.115, 0.175, 0.218, 0.235, 0.222, 0.185, 0.115]);
        let mut d = v(off.x, off.y, off.z * 1.06).len() - r;
        // the head: a round brow and a beak
        let (sn, cs) = (-HALF).sin_cos(); let e = q - v(cs * BIG, sn * BIG, 0.0); let h = v(e.x * sn - e.y * cs, e.x * cs + e.y * sn, e.z); d = melt(d, egg(h - v(0.0, 0.0, 0.0), v(0.19, 0.145, 0.14)), 0.1); let beak = cone(v(h.x, h.y * 1.25, h.z), v(0.08, -0.07, 0.0), v(0.37, -0.115, 0.0), 0.08, 0.042) * 0.8; d = melt(d, beak, 0.05); let mouth = line2(h.x, h.y, [0.38, -0.092], [0.12, -0.075], 0.004).min(line2(h.x, h.y, [0.12, -0.075], [0.02, -0.03], 0.004));
        // fins
        let l = (s - 0.5) * LONG; let fin = poly2(l, up, &[[0.2, 0.17], [0.08, 0.33], [-0.06, 0.45], [-0.14, 0.475], [-0.115, 0.36], [-0.12, 0.17]]); d = melt(d, thick(fin + 0.012, q.z, 0.022, 0.02) * 0.8, 0.06);
        let f = v(l - 0.42, up + 0.13, q.z.abs() - 0.15).rx(-0.75).rz(-0.75); let flap = thick(poly2(f.x, f.y, &[[0.08, 0.03], [0.07, -0.16], [0.0, -0.33], [-0.05, -0.4], [-0.07, -0.3], [-0.07, 0.03]]) + 0.012, f.z, 0.02, 0.018); d = melt(d, flap * 0.8, 0.05);
        let (sn, cs) = HALF.sin_cos(); let e = q - v(cs * BIG, sn * BIG, 0.0); let t = v(e.x * sn - e.y * cs, e.x * cs + e.y * sn, e.z.abs()); let fluke = poly2(t.x, t.z, &[[0.14, -0.02], [0.06, 0.06], [-0.01, 0.2], [-0.16, 0.43], [-0.27, 0.5], [-0.25, 0.32], [-0.19, 0.15], [-0.12, 0.0]]); d = melt(d, thick(fluke + 0.012, t.y + 0.12 * t.z * t.z, 0.022, 0.02) * 0.8, 0.05);
        // dark above, light below, with a line that swings along its side
        let side = up / r.max(0.03) + 0.35 * (s * 7.0 + 0.6).sin() * step(0.1, 0.4, s); let pale = step(0.1, -0.35, side) * step(0.03, 0.2, s); let mut skin = Stuff { base: mix(0.6, 1.0, pale), metal: 0.08, gloss: 36.0, glow: 0.0 }; if mouth < 0.0 && h.x > 0.0 { skin = of(0.05); } let eye = (ball(v(h.x + 0.01, h.y + 0.02, h.z.abs() - 0.138), 0.024), Stuff { base: 0.01, metal: 0.05, gloss: 120.0, glow: 0.0 });
        near(near(water, (drops, Stuff { base: 0.95, metal: 0.1, gloss: 60.0, glow: 0.35 })), near((d * 0.88, skin), (eye.0 * 1.12, eye.1)))
    }
    fn sky(u: f32, w: f32) -> f32 { let low = 0.24 * step(0.3, -0.4, w); let (x, y) = turn((u - 0.4) * 0.86, (w + 0.07) * 0.86, 0.3); let r = x.hypot(y); let ball = step(0.15, 0.143, r) * (0.12 + 0.85 * step(-0.14, 0.12, x * 0.7 + y * 0.7)) * (0.9 + 0.1 * (y * 60.0).sin()); let e = x.hypot(y * 4.2); let hoop = step(0.02, 0.012, (e - 0.245).abs()).max(0.6 * step(0.012, 0.006, (e - 0.285).abs())) * if r < 0.15 && y > 0.0 { 0.0 } else { 0.85 }; (0.01 + low * low * 1.6 + stars(u, w, 9.0, 0.5) * step(-0.2, 0.2, w) * step(0.15, 0.2, r)).max(ball).max(hoop) }
    Art::Solid(Room { eye: v(0.0, 0.1, 4.6), to: v(0.0, -0.05, 0.0), wide: 0.29, sun: v(-0.45, 0.9, 0.75), fill: 0.17, rim: 0.3, back: sky, ..room(map) })
}

// ---- a dark snake on a white ground
fn snake() -> Art {
    const END: f32 = TAU * 2.0 + 4.7;
    static NECK: LazyLock<Vec<(V, f32)>> = LazyLock::new(|| { let c = coil(END); hose(&[[c.0.x, c.0.y, c.0.z, c.1], [0.3, 0.0, -0.36, 0.17], [0.47, 0.24, -0.22, 0.165], [0.36, 0.5, -0.12, 0.155], [0.1, 0.66, -0.1, 0.145], [-0.1, 0.84, 0.0, 0.135], [-0.12, 0.95, 0.2, 0.13]], 22) });
    fn coil(t: f32) -> (V, f32) { let k = t / END; let big = mix(0.82, 0.4, k); (v(big * t.cos(), mix(-0.72, -0.16, k.powf(1.3)), big * t.sin()), 0.185 * step(-0.25, 0.4, k).min(1.0)) }
    /// scales: a net laid round the body, and the pattern on it
    fn skin(along: f32, a: f32) -> (f32, f32) { let (x, y) = (along * 13.0, a / TAU * 26.0); let (m, n) = (x + y * 0.5, x - y * 0.5); let (i, j) = ((m - m.floor() - 0.5).abs(), (n - n.floor() - 0.5).abs()); let up = 1.0 - (i.max(j) * 2.0).powi(3); let (cx, cy) = ((m.floor() + n.floor()) * 0.5 / 13.0, (m.floor() - n.floor()) / 26.0 * TAU); let saddle = ((cx * 7.0).sin() * 0.9 - ((cy - 1.6).abs() - 0.3)).clamp(-1.0, 1.0); (up, if saddle.abs() < 0.24 { 0.92 } else if saddle > 0.0 { 0.05 } else { 0.24 }) }
    fn map(p: V) -> (f32, Stuff) {
        let far = ball(p, 1.45); if far > 0.3 { return ((p.y + 0.9).min(far), Stuff { base: paper(p), ..LAMP }); }
        let a = p.z.atan2(p.x).rem_euclid(TAU); let mut best = (9.0f32, 0.0f32, 0.0f32);
        for k in -1..3 { let t = (a + k as f32 * TAU).clamp(0.0, END); let (c, r) = coil(t); let o = p - c; let d = o.len() - r; if d < best.0 { best = (d, t * 0.6, o.y.atan2(o.x * t.cos() + o.z * t.sin())); } }
        let (nd, ns) = to_hose(p, &NECK); if nd < best.0 { let i = ((ns * 22.0) as usize).min(21); let dir = (NECK[i + 1].0 - NECK[i].0).unit(); let o = p - mid(&NECK, ns); let side = dir.cross(v(0.0, 0.0, 1.0)).unit(); let top = side.cross(dir); best = (nd, END * 0.6 + ns * 1.75, o.dot(side).atan2(o.dot(top))); }
        let (mut d, mut tint, mut up) = (best.0, 0.1, 0.0); if d < 0.06 { let s = skin(best.1, best.2); up = s.0; tint = s.1; d -= up * 0.012; }
        // the head
        let h = ((p - v(-0.14, 0.97, 0.3)) * (1.0 / 1.45)).ry(0.35).rx(0.05); let q = h.both(); let mut k = egg(h - v(0.0, 0.0, 0.02), v(0.135, 0.092, 0.21)); k = melt(k, egg(q - v(0.085, -0.015, -0.06), v(0.085, 0.075, 0.13)), 0.05); k = melt(k, egg(h - v(0.0, -0.012, 0.17), v(0.085, 0.062, 0.1)), 0.06); k = melt(k, rod(q, v(0.085, 0.066, -0.02), v(0.06, 0.05, 0.13), 0.022), 0.03); let lip = (h.y + 0.03 - 0.15 * (h.z - 0.1).powi(2)).abs(); let k = k.max(-(lip - 0.004).max(k - 0.0).max(-0.008 - k)) * 1.45; let hd = k; let plate = 0.13 + 0.1 * step(0.0, 0.12, (q.x * 40.0).sin() * (h.z * 34.0).sin());
        if hd < d { up = 0.6; tint = if h.y < -0.03 { 0.85 } else { plate }; if lip < 0.006 { tint = 0.0; } } d = melt(d, hd, 0.06);
        let eye = q - v(0.1, 0.036, 0.1); let across = (eye.x * 0.6 - eye.z * 0.8).abs(); let seen = Stuff { base: if across < 0.007 || across.hypot(eye.y) > 0.031 { 0.0 } else { 0.92 }, ..LAMP }; let tongue = cone(h, v(0.0, -0.035, 0.24), v(0.0, -0.05, 0.36), 0.014, 0.01).min(cone(q, v(0.0, -0.05, 0.36), v(0.05, -0.1, 0.45), 0.01, 0.005)) * 1.45;
        let body = Stuff { base: tint * mix(0.25, 1.0, up), metal: 0.1 * up, gloss: 40.0, glow: 0.0 }; let floor = p.y + 0.9; let all = near((d * 0.8, body), near((ball(eye, 0.036) * 1.45, seen), (tongue, of(0.03)))); near(all, (floor, Stuff { base: paper(p) * (1.0 - 0.75 * step(0.29, 0.0, best.0).powi(2)), ..LAMP }))
    }
    fn mid(h: &[(V, f32)], s: f32) -> V { let x = s * (h.len() - 1) as f32; let i = (x as usize).min(h.len() - 2); h[i].0 + (h[i + 1].0 - h[i].0) * (x - i as f32) }
    fn paper(p: V) -> f32 { 0.97 - 0.04 * step(1.0, 4.0, p.len()) }
    Art::Solid(Room { eye: v(0.0, 1.35, 4.4), to: v(0.0, 0.03, 0.0), wide: 0.275, sun: v(-0.6, 1.0, 0.5), fill: 0.22, rim: 0.6, back: |_, _| 0.93, ..room(map) })
}

// ---- a bat before the moon
fn bat() -> Art {
    const WRIST: [f32; 2] = [0.33, 0.33]; const TIPS: [[f32; 2]; 5] = [[0.83, 0.1], [0.66, -0.17], [0.44, -0.29], [0.22, -0.33], [0.05, -0.24]];
    fn arc(a: [f32; 2], c: [f32; 2], b: [f32; 2], n: usize, o: &mut Vec<[f32; 2]>) { for i in 0..n { let t = i as f32 / n as f32; let s = 1.0 - t; o.push([0, 1].map(|k| s * s * a[k] + 2.0 * s * t * c[k] + t * t * b[k])); } }
    static WING: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| { let mut o = vec![]; arc([0.03, 0.14], [0.2, 0.15], WRIST, 6, &mut o); arc(WRIST, [0.66, 0.36], TIPS[0], 10, &mut o); for i in 0..4 { let (a, b) = (TIPS[i], TIPS[i + 1]); let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; let c = [mix(m[0], WRIST[0], 0.42), mix(m[1], WRIST[1], 0.42)]; arc(a, c, b, 8, &mut o); } o.push(TIPS[4]); o });
    static BONES: LazyLock<Vec<(Vec<[f32; 2]>, f32)>> = LazyLock::new(|| { let mut o = vec![]; for (i, t) in TIPS[..4].iter().enumerate() { let mut b = vec![]; arc(WRIST, [[0.64, 0.34], [0.58, 0.12], [0.41, 0.03], [0.24, 0.02]][i], *t, 8, &mut b); b.push(*t); o.push((b, 0.011)); } let mut arm = vec![]; arc([0.03, 0.1], [0.16, -0.02], WRIST, 6, &mut arm); arm.push(WRIST); o.push((arm, 0.021)); o });
    fn moon(u: f32, w: f32) -> f32 {
        let (x, y) = (u, w - 0.02); let r = x.hypot(y) / 0.86; if r > 1.0 { let mist = cloud(u * 2.2, w * 5.0, 4); return 0.03 + 0.3 * (-(r - 1.0) * 6.0).exp() + 0.1 * mist * step(1.6, 1.0, r); }
        let z = (1.0 - r * r).sqrt(); let k = 1.0 / (0.6 + 0.4 * z); let (a, b) = (x * k, y * k); let seas = step(0.46, 0.68, cloud(a * 2.4 + 3.1, b * 2.4 + 1.7, 4)); let mut l = 0.98 - 0.34 * seas + 0.12 * (cloud(a * 14.0, b * 14.0, 3) - 0.5);
        for i in 0..14 { let (cx, cy, s) = ((hash(i, 1, 9) - 0.5) * 1.6, (hash(i, 2, 9) - 0.5) * 1.6, 0.03 + 0.09 * hash(i, 3, 9).powi(2)); let (dx, dy) = (a - cx, b - cy); let d = dx.hypot(dy) / s; if d < 1.4 { l += 0.1 * step(0.3, 0.0, (d - 1.0).abs()) * (dx - dy) / s * -0.6 - 0.07 * step(1.0, 0.7, d); } } l * (0.8 + 0.2 * z.sqrt())
    }
    fn light(u: f32, w: f32) -> f32 {
        let sky = moon(u, w); let (x0, y0) = turn(u + 0.045, w - 0.05, -0.2); let near_ = 1.0 + 0.16 * x0; let (x0, y0) = (x0 / near_, y0 / near_); let (x, y) = (x0.abs(), y0 + 0.03); let mut l = sky; let wing = poly2(x, y, &WING);
        // light comes through the skin of the wing, not through the bones
        if wing < 0.004 { let bone = BONES.iter().map(|(b, r)| b.windows(2).map(|s| line2(x, y, s[0], s[1], 0.0)).fold(9.0, f32::min) - r).fold(9.0, f32::min); let veins = cloud(x * 26.0, y * 7.0, 3); let through = (0.1 + 0.2 * step(0.0, 0.1, bone) - 0.1 * veins) * (0.4 + sky * 0.9); l = if bone < 0.0 { 0.02 + 0.16 * step(-0.004, 0.0, bone) } else { through }; if wing > -0.006 { l = 0.03; } }
        let hook = line2(x, y, WRIST, [0.352, 0.378], 0.013).min(line2(x, y, [0.352, 0.378], [0.332, 0.412], 0.008)); if hook < 0.0 { l = 0.03; }
        // the body, the head with its large ears, small feet
        let hair = (cloud(x * 60.0, y * 16.0, 2) - 0.5) * 0.05; let body = (x / 0.095).hypot((y + 0.05) / 0.225) * 0.095 - 0.095 + hair * 0.5; let head = (x / 1.05).hypot(y - 0.2) - 0.092 + hair * 0.4; let ear = poly2(x, y, &[[0.012, 0.25], [0.03, 0.31], [0.08, 0.43], [0.105, 0.36], [0.1, 0.22]]) - 0.012; let foot = line2(x, y, [0.04, -0.22], [0.065, -0.33], 0.012);
        if body < 0.0 || foot < 0.0 { l = 0.03 + 0.2 * step(-0.03, 0.0, body) * (0.4 + hair * 14.0).max(0.0); } if ear < 0.0 { l = 0.03 + 0.24 * step(-0.012, -0.03, ear); }
        if head < 0.0 { l = 0.03 + 0.14 * step(-0.03, 0.0, head) * step(0.1, 0.25, y); let (ex, ey) = turn(x - 0.042, y - 0.215, -0.45); if (ex / 0.026).hypot(ey / 0.012) < 1.0 { l = 1.0; } let snout = x.hypot((y - 0.165) * 1.3); if snout < 0.03 { l = 0.2; } if (x - 0.01).hypot(y - 0.168) < 0.007 { l = 0.0; } if poly2(x, y, &[[0.012, 0.14], [0.026, 0.14], [0.019, 0.112]]) < 0.0 { l = 0.95; } } l
    }
    Art::Flat(light)
}

// ---- a swan on black water
fn swan() -> Art {
    const X: [f32; 8] = [-0.3, -0.56, -0.63, -0.5, -0.38, -0.42, -0.6, -0.74]; const Y: [f32; 8] = [-0.3, -0.12, 0.14, 0.38, 0.6, 0.82, 0.93, 0.86]; const T: [f32; 8] = [0.24, 0.17, 0.118, 0.095, 0.083, 0.077, 0.078, 0.07];
    static NECK: LazyLock<Vec<(V, f32)>> = LazyLock::new(|| (0..=30).map(|i| { let t = i as f32 / 30.0; (v(run(t, &X), run(t, &Y), 0.0), run(t, &T)) }).collect());
    /// the straight pieces find the place, the curve itself says how far
    fn neck(p: V) -> f32 { let (d, s) = to_hose(p, &NECK); if d > 0.06 { return d; } let at = |s: f32| (p - v(run(s, &X), run(s, &Y), 0.0)).len() - run(s, &T); const E: f32 = 0.02; let (a, b, c) = (at(s - E), at(s), at(s + E)); let bend = a - 2.0 * b + c; if bend < 1e-6 { return a.min(b).min(c); } at(s + (E * 0.5 * (a - c) / bend).clamp(-E, E)) }
    fn map(p: V) -> (f32, Stuff) {
        let r = (p.x + 0.1).hypot(p.z * 1.2); let wave = if p.y < -0.3 { 0.0026 * (r * 26.0).sin() * step(2.6, 0.5, r) + 0.003 * (p.z * 13.0 + (p.x * 3.0).sin() * 1.4).sin() } else { 0.0 }; let water = ((p.y + 0.42 - wave) * 0.85, Stuff { base: 0.02, metal: 0.6, gloss: 120.0, glow: 0.0 });
        let far = ball(p - v(0.05, 0.25, 0.0), 1.25); if far > 0.3 { return near(water, (far, CLAY)); }
        let p = p.ry(0.38); let q = v(p.x, p.y, p.z.abs());
        let mut d = egg(p - v(0.16, -0.3, 0.0), v(0.7, 0.27, 0.36)); d = melt(d, egg(p - v(-0.3, -0.28, 0.0), v(0.36, 0.3, 0.3)), 0.15); d = melt(d, cone(v(p.x, p.y, p.z * 0.6), v(0.6, -0.22, 0.0), v(1.02, 0.03, 0.0), 0.17, 0.03) * 0.8, 0.1);
        let mut fine = 0.5; if d < 0.05 { let (a, b) = (p.x * 6.0, p.y.atan2(p.z) * 2.6); let row = (a + 0.45 * (b * TAU).cos().abs() + 9.0).fract(); fine = row; d -= 0.01 * row * step(1.0, 0.92, row); }
        // two layers of feathers, spread from the shoulder like a fan
        let mut wing = 9.0f32; let s = q - v(-0.12, -0.2, 0.27); if s.len() < 1.35 { for i in 0..11 { let k = i as f32 / 10.0; let f = s.rx(-0.12 - 0.1 * k).rz(-mix(0.1, 1.12, k)); let len = mix(1.04, 0.7, k); wing = wing.min(egg(f - v(len * 0.52, 0.05 * (f.x / len).powi(2), 0.007 * i as f32), v(len * 0.5, 0.072, 0.026))); } for i in 0..9 { let k = i as f32 / 8.0; let f = s.rx(-0.14).rz(-mix(0.0, 1.2, k)); let len = mix(0.62, 0.44, k); wing = melt(wing, egg(f - v(len * 0.5, 0.0, 0.045 + 0.005 * i as f32), v(len * 0.52, 0.062, 0.03)), 0.01); } wing = melt(wing, egg(s - v(0.09, 0.03, 0.04), v(0.2, 0.13, 0.075)), 0.06); }
        let nd = melt(neck(p), egg((p - v(-0.75, 0.86, 0.0)).rz(-0.42), v(0.135, 0.088, 0.08)), 0.05); let white = Stuff { base: 0.86 + 0.14 * fine, gloss: 9.0, ..CLAY };
        let b = (p - v(-0.84, 0.82, 0.0)).rz(-0.42); let beak = cone(v(b.x, b.y * 1.2, b.z), v(0.0, 0.0, 0.0), v(-0.22, -0.02, 0.0), 0.052, 0.026) * 0.8; let knob = ball(b - v(-0.03, 0.045, 0.0), 0.034); let mask = b.x > -0.05; let beak = (beak.min(knob), if mask || knob < beak || b.x < -0.215 { BLACK } else { Stuff { base: 0.5, gloss: 40.0, ..CLAY } }); let eye = (ball(v(b.x - 0.05, b.y - 0.035, b.z.abs() - 0.066), 0.02), Stuff { base: 0.01, metal: 0.05, gloss: 150.0, glow: 0.0 });
        near(near(water, (melt(d, nd, 0.1) * 0.8, white)), near((wing * 0.7, Stuff { base: 0.97, gloss: 9.0, ..CLAY }), near(beak, eye)))
    }
    Art::Solid(Room { eye: v(0.0, 0.5, 4.7), to: v(0.0, 0.13, 0.0), wide: 0.265, sun: v(-0.55, 0.85, 0.6), fill: 0.13, rim: 0.2, back: |_, w| 0.01 + 0.03 * step(0.5, -0.2, w), ..room(map) })
}

// ---- a jellyfish: light through thin skin
fn jelly() -> Art {
    fn light(u: f32, w: f32) -> f32 {
        let (x, y) = turn((u - 0.03) * 1.02, (w - 0.24) * 1.02, -0.32); let mut l = 0.008 + 0.035 * (-((x * 1.2).powi(2) + (y - 0.1).powi(2)) * 2.4).exp(); const WIDE: f32 = 0.52; const TALL: f32 = 0.46; const TIP: f32 = 0.34;
        // thin threads from the rim; those behind are weaker
        if y < 0.12 { for i in 0..26 { let a = i as f32 / 26.0 * TAU + 0.1; let (s, c) = a.sin_cos(); let top = -0.02 - c * WIDE * TIP * 0.94; let t = top - y; if t < 0.0 { continue; } let long = 0.75 + 0.55 * hash(i, 1, 3); if t > long { continue; } let k = t / long; let mid = s * WIDE * 0.95 * (1.0 - 0.45 * k) + 0.05 * k * (k * 9.0 + hash(i, 2, 3) * 6.0).sin() + 0.09 * (t * 3.4 + 0.5).sin() * k + 0.012 * (t * 26.0 + i as f32).sin(); let thin = mix(0.0075, 0.003, k); l += (0.75 * (-((x - mid) / thin).powi(2)).exp() + 0.1 * (-((x - mid) / 0.024).powi(2)).exp()) * (1.0 - k).powf(0.7) * if c > 0.0 { 1.0 } else { 0.5 }; } }
        // four frilled arms from the middle
        if y < 0.16 { for i in 0..4 { let t = (0.16 - y) / (0.98 + 0.12 * hash(i, 5, 3)); if t > 1.0 { continue; } let side = i as f32 - 1.5; let mid = side * 0.085 * (1.0 + t * 0.6) + 0.07 * (t * 6.5 + side * 1.1).sin() * t + 0.09 * (t * 3.4 + 0.5).sin() * t; let frill = 0.75 + 0.5 * cloud(y * 34.0, i as f32 * 7.0 + (x > mid) as i32 as f32 * 3.0, 2); let half = 0.062 * (1.0 - t).powf(0.55) * frill; let d = (x - mid) / half.max(0.004); if d.abs() < 1.0 { let fold = cloud(d * 2.5 + i as f32 * 9.0, y * 30.0 + d.abs() * 5.0, 2); l += (0.12 + 0.6 * d.abs().powi(4) + 0.75 * step(0.45, 0.8, fold)) * (1.0 - t * 0.5) * step(0.0, 0.2, t); } } }
        // the bell: walk through it and gather what glows
        let (sn, cs) = TIP.sin_cos(); if (x / 0.62).hypot((y - 0.12) / 0.62) < 1.0 { const N: usize = 90; let mut sum = 0.0; for i in 0..N { let z = 0.62 - 1.24 * (i as f32 + 0.5) / N as f32; let p = v(x, y * cs + z * sn, z * cs - y * sn); let a = p.z.atan2(p.x); let flat = p.x.hypot(p.z); let edge = -0.05 + 0.018 * (a * 16.0).cos(); if p.y < edge { continue; } let r = v(p.x / WIDE, p.y / TALL, p.z / WIDE).len(); if r > 1.05 { continue; } let rib = 0.5 + 0.5 * (a * 16.0).cos(); let up = p.y / TALL; let shell = (-((r - 0.97) / 0.03).powi(2)).exp(); sum += shell * (0.36 + 1.5 * rib.powi(6) * step(0.98, 0.5, up) + 1.1 * step(0.12, 0.0, p.y - edge)); let inner = (-((r - 0.72) / 0.04).powi(2)).exp(); sum += 0.22 * inner; let (qx, qz) = (flat - 0.2, a * 2.0); let leaf = ((qx / 0.075).powi(2) + ((p.y - 0.2) / 0.07).powi(2)).sqrt(); sum += 0.62 * (-((leaf - 1.0) / 0.3).powi(2)).exp() * step(-0.75, -0.2, qz.cos()); } l += sum * 1.24 / N as f32 * 3.7; l += 0.25 * step(0.16, 0.0, ((x + 0.2) / 1.3).hypot(y - 0.33)); }
        // dust in the water
        l += stars(u, w, 7.0, 0.35) * 0.5 * step(0.4, 0.8, u.hypot(w)); l
    }
    Art::Flat(light)
}

// ---- two koi going round each other
fn koi() -> Art {
    const R: f32 = 0.53; const LONG: f32 = 2.12; const LEN: f32 = R * LONG;
    const HALF: [f32; 10] = [0.03, 0.1, 0.135, 0.152, 0.155, 0.145, 0.124, 0.096, 0.068, 0.05];
    /// (how much of the fish is here, how light it is)
    fn fish(u: f32, w: f32, kind: i32) -> (f32, f32) {
        // where along it (0 the nose, 1 the root of the tail) and how far to the side
        let a = w.atan2(u).rem_euclid(TAU); let s = a / LONG; let s = if s > 1.8 { s - TAU / LONG } else { s }; let sway = 0.035 * (s * 5.4 + 0.3).sin() * step(0.0, 0.5, s); let t = u.hypot(w) - R - sway; let along = s * LEN; let half = run(s, &HALF) * if s < 0.05 { (s.max(0.0) / 0.05).sqrt() } else { 1.0 };
        let mut o = (0.0, 0.0); let rays = |k: f32| 0.5 + 0.5 * k.sin();
        // tail: two lobes that trail
        if s > 0.94 && s < 1.5 { let k = (s - 0.94) / 0.42; let lobe = (t - 0.03 * k * k).abs() / (0.04 + 0.17 * k.powf(0.9)); let end = 1.0 - 0.52 * (1.0 - lobe).max(0.0).powf(1.2); if lobe < 1.0 && k < end { let l = (0.45 + 0.4 * rays(lobe * 40.0)) * (1.0 - 0.25 * k); o = (0.95 - 0.25 * k, l + 0.25 * step(0.88, 1.0, lobe)); } }
        // side fins, swept back, and the small pair behind
        for (at, len, mid, open) in [(0.27, 0.25, 0.85, 0.52), (0.66, 0.13, 0.95, 0.42)] { let (fx, fy) = (along - at * LEN, t.abs() - run(at, &HALF) * 0.75); if fy > 0.0 { let (r, a) = (fx.hypot(fy) / len, fx.atan2(fy)); let k = (a - mid) / open; let round = 1.0 - 0.32 * k * k - 0.12 * k; if k.abs() < 1.0 && r < round { o = (0.92, (0.42 + 0.42 * rays(k * 17.0)) * (1.0 - 0.25 * r) + 0.3 * step(0.9, 1.0, r / round)); } } }
        if s > 0.0 && s < 1.0 && t.abs() < half {
            let k = t / half; let n = (1.0 - k * k).max(0.0).sqrt(); let rough = (cloud(along * 11.0, t * 13.0 + 4.0, 2) - 0.5) * 0.1; let spots: &[[f32; 3]] = if kind == 0 { &[[0.09, 0.02, 0.055], [0.4, 0.07, 0.13], [0.62, -0.06, 0.1], [0.9, 0.0, 0.1]] } else { &[[0.32, -0.06, 0.12], [0.52, 0.08, 0.11], [0.79, 0.0, 0.1]] };
            let blot = spots.iter().map(|p| ((s - p[0]) * LEN).hypot((t - p[1]) * 1.1) - p[2] + rough).fold(9.0, f32::min); let dark = step(0.008, -0.008, blot); let coat = mix(0.98, if kind == 0 { 0.1 } else { 0.3 }, dark);
            // scales in rows, each with a light edge
            let (sx, sy) = (along * 25.0, t * 25.0); let row = sy.floor(); let (fx, fy) = ((sx + 0.5 * row.rem_euclid(2.0)).fract() - 0.5, sy - row - 0.5); let net = step(0.1, 0.02, (fx.hypot(fy * 1.1) - 0.5).abs()) * step(-0.1, 0.1, fx); let scaled = step(0.24, 0.32, s) * step(1.0, 0.8, k.abs()); let mut l = mix(coat, if dark > 0.5 { 0.42 } else { 0.55 }, 0.75 * net * scaled);
            l *= 0.3 + 0.7 * n.powf(0.8); l += 0.3 * step(0.2, 0.0, (k + 0.3).abs()) * step(0.02, 0.2, s) * step(1.0, 0.7, s) * dark;
            // the fin along its back, gills, eyes
            if s > 0.34 && s < 0.76 { let m = ((s - 0.34) / 0.42).powf(0.7); let wide = 0.03 * (m * PI).sin() + 0.004; let off = t - 0.012 * (s * 9.0).sin(); if (0.0..wide).contains(&off) { l = 0.62 + 0.3 * (along * 120.0 + off * 60.0).sin(); } else if (-0.014..0.0).contains(&off) || (wide..wide + 0.016).contains(&off) { l *= 0.45; } }
            let gill = (s - 0.235 + 0.06 * k * k).abs() - 0.004; if gill < 0.0 && k.abs() > 0.3 { l *= 0.35; } let (ex, ey) = ((s - 0.12) * LEN, t.abs() - 0.088); let e = ex.hypot(ey); if e < 0.026 { l *= 0.45; } if e < 0.018 { l = 0.01; } if (ex + 0.004).hypot(ey + 0.004) < 0.006 { l = 1.0; } if ((s - 0.045) * LEN).hypot(t.abs() - 0.03) < 0.007 { l *= 0.3; } o = (1.0, l);
        }
        // two feelers at the mouth
        let feel = line2(along, t.abs(), [0.03, 0.055], [-0.012, 0.082], 0.005); if feel < 0.0 && o.0 == 0.0 { o = (1.0, 0.7); } o
    }
    fn light(u: f32, w: f32) -> f32 {
        // rings on dark water, lit from the upper left
        let r = (u + 0.05).hypot(w - 0.03); let mut l = 0.012 + 0.015 * step(1.5, 0.2, (u + 0.6).hypot(w - 0.7)) + 0.055 * step(0.5, 1.0, (r * 34.0 + 0.8 * (cloud(u * 3.0, w * 3.0, 2) - 0.5)).sin()) * step(0.0, 0.25, r) * step(1.25, 0.3, r) * (0.55 + 0.45 * ((w - u) * 0.7 / r.max(0.01)));
        let at = |k: i32, x: f32, y: f32| { let (x, y) = turn(x, y, k as f32 * PI + 0.75); fish(x, y, k) }; for k in 0..2 { l *= 1.0 - 0.8 * at(k, u - 0.05, w + 0.06).0; } for k in 0..2 { let (on, v) = at(k, u, w); l = mix(l, v, on); } l
    }
    Art::Flat(light)
}
