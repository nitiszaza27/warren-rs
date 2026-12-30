//! Parts of a body, statues, and what is worn over a face. Nobody who exists.
use super::kit::*;
use std::{f32::consts::{PI, TAU}, sync::OnceLock};

pub const ALL: &[(&str, fn() -> Art)] = &[("eye", eye), ("skull", skull), ("hand", hand), ("wings", wings), ("bust", bust), ("lips", lips), ("mask", mask), ("halo", halo), ("helmet", helmet)];

/// A smooth line through points; `t` from 0 to 1.
fn along(p: &[[f32; 2]], t: f32) -> [f32; 2] {
    let n = p.len() - 1; let t = t.clamp(0.0, 1.0) * n as f32; let i = (t as usize).min(n - 1); let k = t - i as f32;
    let at = |i: isize| p[i.clamp(0, n as isize) as usize]; let i = i as isize; let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
    std::array::from_fn(|n| b[n] + 0.5 * k * (c[n] - a[n] + k * (2.0 * a[n] - 5.0 * b[n] + 4.0 * c[n] - d[n] + k * (3.0 * (b[n] - c[n]) + d[n] - a[n]))))
}
fn bump(x: f32, wide: f32) -> f32 { (-(x / wide) * (x / wide)).exp() }

// ---------------------------------------------------------------- eye

/// The two lids: how high the opening's upper and lower edges are at x.
fn lids(x: f32) -> (f32, f32) {
    let t = ((x + 0.8) / 1.6).clamp(0.0, 1.0); let base = mix(-0.17, 0.0, t);
    (base + 0.46 * (PI * t.powf(0.82)).sin().max(0.0).powf(mix(1.25, 0.72, step(0.0, 0.5, t))), base - 0.23 * (PI * t.powf(1.2)).sin().max(0.0).powf(mix(1.3, 0.85, step(0.0, 0.5, t))))
}
struct Lash { p: [[f32; 2]; 7], r: f32, low: [f32; 2], high: [f32; 2] }
fn lash(root: [f32; 2], mid: [f32; 2], tip: [f32; 2], r: f32) -> Lash {
    let p: [[f32; 2]; 7] = std::array::from_fn(|i| { let t = i as f32 / 6.0; std::array::from_fn(|n| mix(mix(root[n], mid[n], t), mix(mid[n], tip[n], t), t)) });
    let low = std::array::from_fn(|n| p.iter().map(|p| p[n]).fold(9.0, f32::min) - 0.02); let high = std::array::from_fn(|n| p.iter().map(|p| p[n]).fold(-9.0, f32::max) + 0.02); Lash { p, r, low, high }
}
fn lashes() -> &'static Vec<Lash> {
    static L: OnceLock<Vec<Lash>> = OnceLock::new(); L.get_or_init(|| {
        let mut all = vec![];
        for i in 0..64 { let k = i as f32 / 63.0; let h = |n| hash(i, n, 3) - 0.5; let meet = (1.0 - (i % 3) as f32) * 0.011; let x = mix(-0.62, 0.79, k) + h(0) * 0.012; let y = lids(x).0 + 0.012; let lean = mix(-0.75, 1.05, k) + h(1) * 0.3; let long = mix(0.15, 0.33, (k * 1.25).min(1.0)) * (1.0 + h(2) * 0.45);
            all.push(lash([x, y], [x + lean * long * 0.55, y + long * 0.25], [x + lean * long * 0.95 + meet + h(3) * 0.02, y + long * (1.0 - 0.28 * lean.abs())], 0.0125)); }
        for i in 0..38 { let k = i as f32 / 37.0; let h = |n| hash(i, n, 4) - 0.5; let x = mix(-0.45, 0.74, k) + h(0) * 0.02; let y = lids(x).1 - 0.045; let lean = mix(-0.5, 0.9, k) + h(1) * 0.4; let long = mix(0.07, 0.14, k) * (1.0 + h(2) * 0.5);
            all.push(lash([x, y], [x + lean * long * 0.3, y - long * 0.6], [x + lean * long, y - long * 0.9], 0.0065)); }
        all
    })
}
/// One open eye from near, a window in it.
fn eye() -> Art {
    // how far the skin stands out
    fn skin(x: f32, y: f32) -> f32 {
        let (up, low) = lids(x); let ball = 0.46 * step(0.0, 1.0, 1.0 - ((x - 0.02) / 1.15).powi(2) - ((y - 0.02) / 0.9).powi(2)); let in_it = step(1.02, 0.62, x.abs()); let fold = up + 0.17 + 0.05 * (x + 0.1); let over = step(-0.01, 0.1, y - fold);
        ball * (1.0 - over * 0.5 * in_it) + over * 0.19 * in_it - 0.05 * bump(y - fold, 0.024) * in_it - 0.03 * bump(y - (low - 0.21 - 0.05 * x), 0.06) * in_it + 0.02 * bump(y - low + 0.04, 0.03) * in_it + 0.004 * cloud(x * 26.0, y * 26.0, 2) + 0.25 * step(-0.55, -1.2, x) * step(0.8, -0.4, y)
    }
    fn draw(u: f32, w: f32) -> f32 {
        let (x, y) = (u * 0.995 + w * 0.07, w * 0.995 - u * 0.07); let (x, y) = (x * 0.98, y * 0.98 + 0.03); let (up, low) = lids(x); let (a, b) = (up - y, y - low); let mut l;
        if a > 0.0 && b > 0.0 && x.abs() < 0.8 {
            // the white, round, and in the shade of the lid
            let (ix, iy, big) = (0.02, 0.07, 0.355); let (dx, dy) = (x - ix, y - iy); let r = dx.hypot(dy); let q = r / big;
            l = 0.93 - 0.62 * (dx.abs() / 0.8).powf(1.8) - 0.1 * step(0.0, 0.5, dx); let vein = cloud(x * 5.0 + 3.0, y * 16.0 + (x * 9.0).sin(), 3); l -= 0.14 * step(0.03, 0.0, (vein - 0.5).abs()) * step(0.45, 0.75, dx.abs());
            // the iris: threads that run to the middle
            if q < 1.04 {
                let t = dy.atan2(dx); let (c, s) = (t.cos(), t.sin()); let fine = cloud(c * 17.0 + q * 0.9 + 40.0, s * 17.0 + 40.0, 2); let wide = cloud(c * 5.5 + q * 1.5 + 9.0, s * 5.5 + 20.0, 2); let frill = 0.5 + 0.09 * (cloud(c * 6.0 + 50.0, s * 6.0 + 50.0, 2) - 0.5);
                let mut i = 0.12 + 0.95 * step(0.28, 0.78, fine * 0.62 + wide * 0.38); i *= 0.34 + 0.6 * step(0.25, -0.35, dy + 0.35 * dx); i += 0.3 * bump(q - frill, 0.05); i *= mix(0.55, 1.0, step(0.36, 0.5, q)); i *= 1.0 - 0.93 * step(0.8, 0.99, q); i = mix(i, 0.0, step(0.385, 0.355, q)); l = mix(i, l * 0.8, step(0.985, 1.04, q));
            }
            l *= mix(0.28, 1.0, step(0.0, 0.2, a)); l *= mix(0.6, 1.0, step(0.0, 0.07, b));
            // the window, bent by the ball
            let (wx, wy) = (dx + 0.135, dy - 0.115); let (wx, wy) = (wx + wy * wy * 0.5 + 0.12 * wy, wy + wx * wx * 0.7 - 0.05 * wx); let pane = box2(wx.abs() - 0.056, wy.abs() - 0.066, 0.049, 0.058, 0.01); l = mix(l, 1.0, step(0.005, -0.004, pane) * step(0.0, 0.05, a));
            let far = box2(dx - 0.17 + dy * 0.3, dy + 0.17, 0.05, 0.022, 0.02); l += 0.3 * step(0.03, -0.02, far); l += 0.45 * bump(b - 0.013, 0.007) * step(0.3, 0.75, cloud(x * 4.0 + 1.0, 2.0, 2)) * step(0.72, 0.55, x.abs());
            // where the lids meet
            let duct = step(-0.62, -0.74, x); l = mix(l, 0.42 + 0.25 * bump((x + 0.72).hypot(y + 0.13), 0.02), duct);
        } else {
            let e = 0.004; let h = skin(x, y); let n = v((h - skin(x + e, y)) / e, (h - skin(x, y + e)) / e, 1.0).unit(); let s = v(-0.62, 0.5, 0.62).unit(); let lamp = n.dot(s).max(0.0);
            l = 0.05 + 0.86 * lamp.powf(1.3) + 0.25 * n.dot((s + v(0.0, 0.0, 1.0)).unit()).max(0.0).powf(30.0); l *= mix(1.0, 0.12, step(0.3, 1.15, (x * 0.9 + 0.12).hypot(y * 0.95 - 0.02)));
            // the wet edge below, and the dark line the lashes stand in
            let end = step(0.8, 0.74, x.abs()); if b < 0.0 && b > -0.05 { l = mix(l, 0.82, step(-0.05, -0.025, b) * 0.85 * end); } if a < 0.0 { l *= mix(1.0, mix(0.06, 1.0, step(0.01, 0.055, -a)), step(0.86, 0.78, x.abs())); }
        }
        for h in lashes() { if x < h.low[0] || x > h.high[0] || y < h.low[1] || y > h.high[1] { continue; } let mut d = f32::MAX; for i in 0..6 { let r = h.r * (1.0 - i as f32 / 6.4); d = d.min(line2(x, y, h.p[i], h.p[i + 1], r)); } l = mix(l, 0.015, step(0.004, -0.004, d)); }
        l
    }
    Art::Flat(draw)
}

// ---------------------------------------------------------------- skull

fn skull() -> Art {
    const BONE: Stuff = Stuff { base: 0.86, metal: 0.0, gloss: 18.0, glow: 0.0 }; const TOOTH: Stuff = Stuff { base: 0.98, metal: 0.0, gloss: 60.0, glow: 0.0 };
    /// a row of teeth on a bow: `big` its size, from `top` down to `low`
    fn teeth(p: V, big: f32, top: f32, low: f32) -> f32 {
        let (x, z) = (p.x, (p.z - 0.2) * 0.86); let t = x.atan2(z); let r = x.hypot(z); let wide = 0.27; let i = ((t / wide).floor()).clamp(0.0, 5.0); let t = t - (i + 0.5) * wide; let long = [0.0, 0.012, -0.012, 0.01, 0.016, 0.02][i as usize]; let (a, b) = (r * t.sin(), r * t.cos() - big);
        let k = step(low, top, p.y); let half = big * wide * 0.5 * mix(0.99, 0.84, k); block(v(a, p.y - (top + low + long) * 0.5, b), v(half, (top - low - long) * 0.5, mix(0.03, 0.045, k)), 0.022) * 0.8
    }
    fn map(p: V) -> (f32, Stuff) {
        let p = p.ry(0.62).rx(-0.05); if p.len() > 1.25 { return (p.len() - 1.15, BONE); } let side = p.x; let p = p.both();
        let mut d = egg(p - v(0.0, 0.3, -0.2), v(0.54, 0.54, 0.68)); d = melt(d, egg(p - v(0.0, 0.32, 0.12), v(0.45, 0.4, 0.4)), 0.16); d = cut_soft(d, egg(p - v(0.62, 0.1, 0.16), v(0.17, 0.27, 0.24)), 0.1);
        // brow, cheek, and the thin bow back to the ear
        d = melt(d, rod(p, v(0.07, 0.175, 0.49), v(0.25, 0.23, 0.45), 0.052), 0.07); d = melt(d, rod(p, v(0.25, 0.23, 0.45), v(0.415, 0.08, 0.3), 0.045), 0.05);
        let mut c = cone(p, v(0.415, 0.08, 0.3), v(0.37, -0.12, 0.33), 0.045, 0.065); c = melt(c, cone(p, v(0.37, -0.12, 0.33), v(0.17, -0.24, 0.39), 0.065, 0.06), 0.06); c = melt(c, cone(p, v(0.38, -0.13, 0.28), v(0.44, -0.03, -0.17), 0.05, 0.034), 0.05); d = melt(d, c, 0.05);
        d = melt(d, cone(p, v(0.0, 0.05, 0.27), v(0.0, -0.3, 0.27), 0.19, 0.215), 0.09); d = melt(d, cone(p, v(0.0, 0.18, 0.47), v(0.0, 0.03, 0.56), 0.04, 0.035), 0.05);
        // holes for the eyes, the nose
        let q = (p - v(0.222, 0.05, 0.52)).rz(-0.16); let hole = melt(egg(q, v(0.155, 0.135, 0.3)), block(q, v(0.13, 0.108, 0.2), 0.07), 0.05); d = cut_soft(d, hole, 0.035);
        let nose = melt(egg((p - v(0.046, -0.135, 0.56)).rz(0.12), v(0.046, 0.062, 0.16)), cone(p, v(0.03, -0.1, 0.54), v(0.01, 0.0, 0.6), 0.04, 0.015), 0.04); d = cut_soft(d, nose.max(0.006 - p.x), 0.02);
        d = melt(d, cone(p, v(0.0, -0.21, 0.5), v(0.0, -0.215, 0.545), 0.02, 0.008), 0.03);
        // the roots under the bone
        let bow = p.x.atan2((p.z - 0.2) * 0.86); d -= 0.007 * (bow / 0.27 * TAU - PI).cos() * step(-0.2, -0.27, p.y) * step(1.5, 1.0, bow);
        // the crack
        let (cx, cy) = (side + 0.2, p.y - 0.5); let crack = (cx + 0.05 * (cy * 23.0).sin() + 0.03 * (cy * 51.0).sin() - cy * 0.4).abs() - 0.006 * step(-0.2, 0.1, cy); if side < 0.0 && p.z > 0.0 { d = cut(d, crack.max(-0.16 - cy).max(-d - 0.03)); }
        let deep = step(0.44, 0.3, p.z) * step(0.03, -0.01, hole) + step(0.5, 0.42, p.z) * step(0.02, -0.01, nose); let mut o = (d * 0.85, Stuff { base: BONE.base * (1.0 - 0.97 * deep.min(1.0)), ..BONE }); o = near(o, (teeth(p, 0.232, -0.33, -0.475), TOOTH));
        // the lower jaw, a little open
        let j = v(0.42, -0.06, -0.1); let q = (p - j).rx(-0.1) + j; let mut m = cone(q, v(0.09, -0.75, 0.4), v(0.35, -0.55, -0.02), 0.085, 0.07); m = melt(m, egg(q - v(0.0, -0.76, 0.42), v(0.15, 0.085, 0.09)), 0.08); let r = q.x.hypot((q.z - 0.19) * 0.88) - 0.2; m = melt(m, block(v(r, q.y + 0.665, 0.0), v(0.042, 0.075, 0.1), 0.03).max(-q.z), 0.06);
        m = melt(m, block((q - v(0.385, -0.34, -0.09)).rx(-0.12), v(0.035, 0.24, 0.115), 0.03), 0.09); m = melt(m, rod(q, v(0.4, -0.12, -0.15), v(0.415, -0.05, -0.17), 0.04), 0.05); o = near(o, (m * 0.85, BONE)); near(o, (teeth(q - v(0.0, 0.0, -0.012), 0.215, -0.49, -0.61), TOOTH))
    }
    Art::Solid(Room { eye: v(0.0, 0.05, 4.6), to: v(0.0, 0.0, 0.0), wide: 0.235, sun: v(-0.75, 0.75, 0.75), fill: 0.1, rim: 0.7, back: |u, w| 0.03 + 0.2 * step(1.2, 0.0, (u - 0.5).hypot(w + 0.3)), ..room(map) })
}

// ---------------------------------------------------------------- hand

struct Finger { p: [V; 4], r: [f32; 4], back: V }
struct Hand { f: Vec<Finger>, thumb: Finger }
fn bones() -> &'static Hand {
    static H: OnceLock<Hand> = OnceLock::new(); H.get_or_init(|| {
        let bend = |base: V, long: [f32; 3], curl: [f32; 3], lean: f32, r: [f32; 4]| { let mut p = [base; 4]; let mut a = 0.0; for i in 0..3 { a += curl[i]; p[i + 1] = p[i] + v(0.0, a.cos(), -a.sin()).rz(lean) * long[i]; } Finger { p, r, back: v(0.0, a.sin(), a.cos()).rz(lean) } };
        Hand { f: vec![
            bend(v(-0.27, 0.0, 0.0), [0.37, 0.235, 0.17], [0.05, 0.18, 0.12], 0.05, [0.088, 0.077, 0.066, 0.053]),
            bend(v(-0.09, 0.04, 0.025), [0.41, 0.27, 0.18], [0.42, 0.42, 0.25], 0.0, [0.09, 0.08, 0.068, 0.055]),
            bend(v(0.09, 0.01, 0.015), [0.38, 0.25, 0.18], [0.62, 0.55, 0.3], -0.04, [0.086, 0.076, 0.064, 0.053]),
            bend(v(0.25, -0.07, -0.02), [0.29, 0.18, 0.155], [0.7, 0.5, 0.3], -0.12, [0.077, 0.066, 0.056, 0.046]) ],
            thumb: Finger { p: [v(-0.17, -0.66, -0.07), v(-0.42, -0.36, -0.2), v(-0.5, -0.08, -0.27), v(-0.49, 0.13, -0.29)], r: [0.125, 0.093, 0.083, 0.06], back: v(-0.75, 0.1, 0.65) } }
    })
}
fn hand() -> Art {
    const SKIN: Stuff = Stuff { base: 0.64, metal: 0.0, gloss: 16.0, glow: 0.0 }; const NAIL: Stuff = Stuff { base: 0.72, metal: 0.06, gloss: 90.0, glow: 0.0 };
    fn finger(q: V, f: &Finger) -> (f32, f32) {
        let mut d = cone(q, f.p[0], f.p[1], f.r[0], f.r[1] * 0.93); d = melt(d, cone(q, f.p[1], f.p[2], f.r[1] * 0.96, f.r[2] * 0.93), 0.03); d = melt(d, cone(q, f.p[2], f.p[3], f.r[2] * 0.97, f.r[3]), 0.03); for i in 1..3 { d = melt(d, ball(q - f.p[i] - f.back * 0.012, f.r[i] * 0.95), 0.03); }
        // the nail lies on the last bone
        let y = (f.p[3] - f.p[2]).unit(); let z = (f.back - y * f.back.dot(y)).unit(); let x = y.cross(z); let c = q - (f.p[3] - y * (f.r[3] * 0.35)); let l = v(c.dot(x), c.dot(y), c.dot(z)); let r = f.r[3];
        let pad = v(l.x, l.y, l.z - r * 0.62); let bed = egg(pad, v(r * 0.76, r * 1.2, r * 0.52)); d = cut_soft(d, bed - 0.002, 0.012); let nail = egg(pad + v(0.0, 0.0, r * 0.06), v(r * 0.73, r * 1.17, r * 0.51)); (d, nail)
    }
    fn map(p: V) -> (f32, Stuff) {
        // from the picture into the hand
        let q = p.rz(0.78).rx(0.2).ry(0.85); let q = v(-q.x, q.y, q.z) * 0.8 + v(-0.1, 0.02, -0.08); let h = bones();
        let far = rod(q, v(0.0, 0.3, -0.1), v(0.0, -2.0, 0.0), 0.62); if far > 0.25 { return (far - 0.1, SKIN); }
        let mut d = f32::MAX; let mut nail = f32::MAX; for (i, f) in h.f.iter().enumerate() { let (a, b) = finger(q, f); d = if i == 0 { a } else { melt(d, a, 0.022) }; nail = nail.min(b); }
        // the palm: four bones and what is between them
        let mut palm = f32::MAX; for (i, f) in h.f.iter().enumerate() { let from = v(-0.13 + 0.09 * i as f32, -0.78, 0.0); let b = cone(q, from, f.p[0] - v(0.0, 0.02, 0.02), 0.125, 0.098); palm = if i == 0 { b } else { melt(palm, b, 0.1) }; } for f in &h.f { palm = melt(palm, ball(q - f.p[0] - v(0.0, 0.0, 0.038), 0.078), 0.035); palm = melt(palm, rod(q, v(f.p[0].x * 0.35, -0.75, 0.1), f.p[0] + v(0.0, -0.04, 0.085), 0.02), 0.05); }
        palm = melt(palm, egg(q - v(0.17, -0.45, -0.08), v(0.15, 0.32, 0.12)), 0.08); d = melt(d, palm, 0.05);
        let (t, b) = finger(q, &h.thumb); nail = nail.min(b); d = melt(d, t, 0.07); d = melt(d, cone(q, v(-0.3, -0.42, -0.12), v(-0.24, -0.1, -0.05), 0.07, 0.05), 0.1);
        // the wrist
        let mut arm = melt(cone(q, v(-0.1, -0.78, 0.0), v(-0.13, -2.4, 0.0), 0.13, 0.2), cone(q, v(0.1, -0.78, 0.0), v(0.13, -2.4, 0.0), 0.12, 0.19), 0.12); arm = melt(arm, ball(q - v(0.17, -0.93, 0.07), 0.07), 0.06); d = melt(d, arm, 0.1);
        near((d * 0.9, SKIN), (nail * 0.9, NAIL))
    }
    Art::Solid(Room { eye: v(0.0, 0.0, 4.6), wide: 0.25, sun: v(-0.65, 0.85, 0.45), fill: 0.09, rim: 0.7, back: |u, w| { let r = (u - 0.72).hypot(w - 0.52); 0.02 + 0.2 * step(0.7, 0.0, r) + 0.95 * bump(r, 0.075) }, ..room(map) })
}

// ---------------------------------------------------------------- wings

struct Feather { at: [f32; 2], dir: [f32; 2], long: f32, half: f32, bend: f32, row: usize, seed: i32 }
fn feathers() -> &'static Vec<Feather> {
    static F: OnceLock<Vec<Feather>> = OnceLock::new(); F.get_or_init(|| {
        // the bone the feathers stand on, and where the long ones end
        let arm = [[0.045, -0.2], [0.07, 0.04], [0.13, 0.26], [0.23, 0.42], [0.33, 0.49], [0.4, 0.52]]; let ends = [[0.1, -0.56], [0.23, -0.68], [0.4, -0.69], [0.56, -0.62], [0.71, -0.47], [0.82, -0.27], [0.88, -0.02], [0.87, 0.24], [0.79, 0.47], [0.67, 0.64]];
        let mut all = vec![]; for (row, (n, reach, half)) in [(11, 0.13, 0.042), (11, 0.26, 0.05), (11, 0.42, 0.057), (12, 0.63, 0.06), (17, 1.0, 0.054)].into_iter().enumerate() {
            for i in 0..n { let k = (i as f32 + if row % 2 == 0 { 0.5 } else { 0.1 }) / n as f32; let (a, e) = (along(&arm, k), along(&ends, k)); let j = 1.0 + 0.07 * (hash(i, row as i32, 5) - 0.5); let (dx, dy) = ((e[0] - a[0]) * reach * j, (e[1] - a[1]) * reach * j); let long = dx.hypot(dy).max(0.12); let d = dx.hypot(dy).max(1e-4);
                all.push(Feather { at: [a[0] - dx / d * 0.02, a[1] - dy / d * 0.02], dir: [dx / d, dy / d], long: long + 0.02, half, bend: mix(-0.03, 0.09, k) * long, row, seed: i * 7 + row as i32 * 131 }); }
        } all
    })
}
fn wings() -> Art {
    fn draw(u: f32, w: f32) -> f32 {
        let (x, y) = (u.abs(), w - 0.08); let mut over = 1.0f32; let mut best = None;
        for f in feathers() {
            let (qx, qy) = (x - f.at[0], y - f.at[1]); let s = qx * f.dir[0] + qy * f.dir[1]; if s < -0.05 || s > f.long + 0.08 { continue; } let k = s / f.long; let t = qy * f.dir[0] - qx * f.dir[1] - f.bend * 4.0 * k * (1.0 - k);
            if t.abs() > f.half + 0.1 { continue; } let c = k.clamp(0.0, 1.0); let half = f.half * (c / 0.3).min(1.0).powf(0.6) * (1.0 - ((c - 0.55) / 0.45).max(0.0).powf(2.2)).max(0.0).sqrt(); let mut d = t.abs() - half; if k < 0.0 { d = d.max(-s); } if k > 1.0 { d = t.hypot(s - f.long); }
            // here and there the vane has come apart
            let h = hash(f.seed, 1, 8); let at = 0.55 + 0.35 * h; let gap = 0.006 * step(0.0, 1.0, t.abs() / f.half) - (c - at - t.abs() / f.half * 0.05).abs() * f.long; if f.row > 2 && t * (h - 0.5) > 0.0 { d = d.max(gap); }
            if d < 0.0 { best = Some((f, c, t, half)); break; } over = over.min(d);
        }
        let Some((f, k, t, half)) = best else { return 0.012 + 0.05 * bump((u.abs() - 0.35).hypot(w), 0.6) };
        let e = t / half.max(0.004); let barb = ((k * f.long - t.abs() * 0.75) * 260.0).sin(); let mut l = 0.98 - 0.3 * e * e - 0.1 * e + 0.05 * barb; l *= mix(0.5, 1.0, step(0.0, 0.5, k)) * mix(1.0, 0.92, step(0.8, 1.0, k)); l -= 0.32 * step(0.0045, 0.0015, (t + 0.001).abs()) * step(1.0, 0.6, k);
        // the shade of what lies over it
        l *= mix(0.05, 1.0, step(-0.004, 0.07, over).powf(0.7)); l *= [1.0, 1.0, 1.0, 1.0, 1.04][f.row]; l * mix(0.72, 1.06, step(-0.7, 0.6, w + 0.3 * u.abs()))
    }
    Art::Flat(draw)
}

// ---------------------------------------------------------------- a face, for the bust

/// Calm, regular, of nobody. x is folded, it looks along z, its chin is at -0.6.
fn face(p: V) -> f32 {
    let mut d = egg(p - v(0.0, -0.02, 0.06), v(0.405, 0.57, 0.42)); d = melt(d, egg(p - v(0.0, 0.33, 0.16), v(0.36, 0.28, 0.3)), 0.12); d = melt(d, cone(p, v(0.27, -0.24, 0.0), v(0.06, -0.5, 0.33), 0.12, 0.09), 0.12); d = melt(d, egg(p - v(0.0, -0.505, 0.385), v(0.1, 0.085, 0.09)), 0.09);
    d = melt(d, egg(p - v(0.24, -0.05, 0.31), v(0.12, 0.09, 0.11)), 0.12); d = melt(d, egg(p - v(0.0, -0.31, 0.38), v(0.17, 0.13, 0.125)), 0.12); d = melt(d, egg(p - v(0.2, -0.24, 0.27), v(0.12, 0.14, 0.12)), 0.12); d = melt(d, rod(p, v(0.07, 0.185, 0.455), v(0.28, 0.185, 0.35), 0.04), 0.09);
    d = cut_soft(d, egg(p - v(0.17, 0.085, 0.545), v(0.12, 0.075, 0.1)), 0.09);
    let c = v(0.17, 0.08, 0.362); let q = p - c; d = melt(d, ball(q, 0.096), 0.012); let (x, y) = (q.x + 0.005, q.y + 0.004 - q.x * 0.1); let lens = x.hypot(y + 0.098) - 0.132; let lens = lens.max(x.hypot(y - 0.108) - 0.136); let lid = (ball(q, 0.111)).max(-lens).max(-0.05 - q.y * 0.4); d = melt(d, lid, 0.014);
    d = cut_soft(d, (ball(q, 0.118).abs() - 0.004).max((q.y - 0.052 + q.x * q.x * 3.0).abs() - 0.006), 0.01);
    // the nose, straight from the brow
    let mut n = cone(p, v(0.0, 0.2, 0.445), v(0.0, -0.12, 0.605), 0.044, 0.044); n = melt(n, ball(p - v(0.0, -0.145, 0.605), 0.05), 0.04); n = melt(n, egg(p - v(0.055, -0.165, 0.535), v(0.04, 0.038, 0.055)), 0.035); d = melt(d, n, 0.05); d = cut_soft(d, egg(p - v(0.03, -0.208, 0.56), v(0.018, 0.02, 0.032)), 0.012);
    // the mouth
    d = cut_soft(d, cone(p, v(0.0, -0.235, 0.535), v(0.0, -0.27, 0.525), 0.012, 0.018), 0.03); let up = melt(cone(p, v(0.028, -0.295, 0.488), v(0.135, -0.328, 0.43), 0.03, 0.01), egg(p - v(0.0, -0.308, 0.495), v(0.03, 0.02, 0.025)), 0.02); let low = melt(egg(p - v(0.045, -0.362, 0.478), v(0.062, 0.032, 0.038)), cone(p, v(0.03, -0.36, 0.47), v(0.13, -0.335, 0.43), 0.026, 0.01), 0.02);
    d = melt(d, up, 0.02); d = melt(d, low, 0.02); let y = p.y + 0.331 - 0.05 * p.x + 0.012 * bump(p.x, 0.03); d = cut_soft(d, y.abs().max((p.x - 0.15).max(0.44 - p.z)) - 0.004, 0.016); cut_soft(d, egg(p - v(0.0, -0.425, 0.505), v(0.08, 0.022, 0.03)), 0.05)
}

// ---------------------------------------------------------------- bust

struct Curl { at: V, x: V, y: V, z: V, r: f32, way: f32 }
fn curls() -> &'static Vec<Curl> {
    static C: OnceLock<Vec<Curl>> = OnceLock::new(); C.get_or_init(|| {
        let n = 150; let mut all = vec![]; for i in 0..n {
            let h = |k| hash(i, k, 6) - 0.5; let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32; let a = i as f32 * 2.399_963; let r = (1.0 - y * y).sqrt(); let z = v(a.cos() * r + h(0) * 0.08, y + h(1) * 0.08, a.sin() * r + h(2) * 0.08).unit(); let at = v(z.x * 0.475, 0.24 + z.y * 0.56, -0.14 + z.z * 0.6);
            // none on the face, none below the nape
            let front = at.z > 0.05 && at.y < 0.44 - 0.5 * at.x.abs().powi(2) && at.x.abs() < 0.4 + 0.1 * (0.2 - at.z); if front || at.y < -0.3 || (at.y < -0.12 && at.z > -0.05) { continue; }
            let x = v(0.0, 1.0, 0.0).cross(z).unit().rx(h(3)); let y = z.cross(x).unit(); let x = y.cross(z).unit(); all.push(Curl { at, x, y, z, r: 0.128 + 0.035 * h(4), way: if h(5) > 0.0 { 1.0 } else { -1.0 } });
        } all
    })
}
fn bust() -> Art {
    const MARBLE: Stuff = Stuff { base: 0.88, metal: 0.03, gloss: 30.0, glow: 0.0 };
    fn map(p: V) -> (f32, Stuff) {
        let q = p * 1.12 - v(0.02, -0.33, 0.0); let body = q.ry(0.3); let h = (q - v(0.0, -0.45, -0.1)).rz(0.07).rx(0.05).ry(0.62) + v(0.0, -0.45, -0.1); let near_head = (h - v(0.0, 0.1, 0.0)).len() - 0.95;
        // neck and chest, cut off in a bow
        let b = body.both(); let mut d = cone(body, v(0.0, -0.3, -0.12), v(0.0, -0.95, -0.14), 0.24, 0.27); d = melt(d, cone(b, v(0.3, -0.25, -0.12), v(0.05, -0.95, 0.1), 0.05, 0.05), 0.12); let mut chest = egg(body - v(0.0, -1.2, -0.14), v(0.74, 0.32, 0.34)); chest = melt(chest, cone(b, v(0.1, -0.98, -0.14), v(0.62, -1.12, -0.14), 0.16, 0.16), 0.15); chest = melt(chest, cone(b, v(0.05, -1.0, 0.14), v(0.5, -0.97, 0.0), 0.03, 0.03), 0.08); d = melt(d, chest, 0.16);
        let bow = 0.98 - v(body.x * 0.95, body.y + 0.33, body.z * 0.6).len(); d = cut_soft(d, bow, 0.03); let foot = melt(cone(body, v(0.0, -1.2, -0.1), v(0.0, -1.5, -0.1), 0.17, 0.2), coin((body - v(0.0, -1.52, -0.1)).rx(PI / 2.0), 0.34, 0.06, 0.03), 0.08); d = d.min(foot);
        if near_head > 0.15 { return (d.min(near_head) * 0.72, MARBLE); }
        let f = h.both(); let mut head = face(f); let mut hair = egg(h - v(0.0, 0.24, -0.14), v(0.48, 0.555, 0.6)); let open = egg(h - v(0.0, 0.0, 0.42), v(0.4, 0.5, 0.4)); hair = cut_soft(hair, open, 0.06);
        if hair < 0.2 { for c in curls() { let q = h - c.at; let r2 = q.dot(q); if r2 > 0.05 { hair = hair.min(r2.sqrt() - 0.17); continue; } let (a, b, z) = (q.dot(c.x), q.dot(c.y), q.dot(c.z)); let r = a.hypot(b); let turn = (b * c.way).atan2(a); let groove = (r / c.r * 11.0 - turn).cos() * step(c.r * 1.05, c.r * 0.7, r) * step(0.0, 0.02, r); let one = egg(v(a, b, z), v(c.r, c.r, 0.1)) - 0.013 * groove; hair = melt(hair, one, 0.012); } } else { hair -= 0.12; }
        head = head.min(hair); (melt(d, head, 0.03) * 0.72 , MARBLE)
    }
    Art::Solid(Room { eye: v(0.0, 0.0, 5.0), to: v(0.0, -0.02, 0.0), wide: 0.22, sun: v(-0.85, 0.75, 0.6), fill: 0.09, rim: 0.4, back: |u, w| { let r = u.hypot(w); 0.03 + 0.42 * step(0.86, 0.845, r) * mix(0.12, 1.0, step(-0.7, 0.9, u - 0.3 * w)) }, ..room(map) })
}

// ---------------------------------------------------------------- lips

/// A mouth from near, wet, a little open.
fn lips() -> Art {
    // the four lines of a mouth, by how far from its middle; x is folded
    fn edges(x: f32) -> [f32; 4] { let k = x / 0.84; let l = |v: [f32; 7]| { let p: [[f32; 2]; 7] = std::array::from_fn(|i| [v[i], 0.0]); along(&p, k)[0] }; [l([0.262, 0.318, 0.312, 0.252, 0.178, 0.095, 0.0]), l([0.03, 0.062, 0.082, 0.078, 0.056, 0.026, 0.0]), l([-0.112, -0.108, -0.092, -0.066, -0.036, -0.012, 0.0]), l([-0.455, -0.452, -0.425, -0.36, -0.262, -0.142, 0.0])] }
    fn high(x: f32, y: f32) -> (f32, u8, f32) {
        let a = x.abs(); let [t, tl, bt, b] = edges(a.min(0.84)); let k = (a / 0.84).min(1.0); let thin = (1.0 - k * k).max(0.0).sqrt(); let up = step(t, t + 0.12, y);
        let skin = 0.3 * bump(x.hypot(y * 1.05), 0.95) + (0.012 * bump(a - 0.15 + 0.1 * (y - 0.3), 0.07) - 0.01 * bump(x, 0.08)) * up - 0.1 * bump(y + 0.6, 0.12) * bump(x, 0.42) + 0.05 * bump(y + 0.95, 0.22) * bump(x, 0.5) - 0.06 * bump((a - 0.93).hypot(y * 0.8), 0.09) + 0.0015 * cloud(x * 30.0, y * 30.0, 2);
        let fan = x * (15.0 + 4.0 * a) / (1.0 + 0.5 * y.abs()); let crease = |s: f32, n: f32| { let c = cloud(fan * n + s, y * 1.8 + s, 2); (c - 0.5) * 0.024 * thin }; let ridge = 0.022 * thin;
        if a >= 0.84 || y > t || y < b { let off = if a >= 0.84 { (a - 0.84).hypot(y) } else if y > t { y - t } else { b - y }; return (skin + ridge * bump(off, 0.03), 0, off); }
        if y >= tl { let k = (y - tl) / (t - tl).max(1e-3); let round = (1.0 - (1.0 - (k / 0.42).min(1.0)).powi(2)).max(0.0).sqrt() * step(1.25, 0.25, k); return (skin + ridge * k + thin * 0.15 * round + 0.03 * thin * bump(x, 0.09) * bump(k - 0.25, 0.3) + crease(3.0, 1.0) * round, 1, (1.0 - k) * (t - tl)); }
        if y <= bt { let k = (bt - y) / (bt - b).max(1e-3); let pad = 1.0 + 0.12 * bump(a - 0.2, 0.14); let round = (1.0 - (1.0 - (k / 0.5).min(1.0)).powi(2)).max(0.0).sqrt() * (1.0 - ((k - 0.5) / 0.5).max(0.0).powi(2) * 0.75); return (skin + ridge * k + thin * 0.24 * pad * round + crease(9.0, 0.8) * round, 1, (1.0 - k) * (bt - b)); }
        (0.0, 2, tl - y)
    }
    fn draw(u: f32, w: f32) -> f32 {
        let (x, y) = (u * 0.993 + w * 0.12, w * 0.993 - u * 0.12); let (x, y) = (x * 1.07 / (1.0 + 0.09 * u), y * 1.07 - 0.05); let (h, what, off) = high(x, y); let a = x.abs();
        if what == 2 {
            // the teeth, in the shade of the lip, and nothing behind them
            let i = [0.0, 0.17, 0.31, 0.45, 0.6]; let n = (0..4).find(|n| a < i[n + 1]).unwrap_or(3); let mid = (i[n] + i[n + 1]) * 0.5; let k = ((a - mid) / (i[n + 1] - i[n]) * 2.0).abs(); let low = [-0.062, -0.044, -0.05, -0.02][n] + 0.022 * k.powi(5); let on = step(low - 0.004, low + 0.004, y) * step(1.0, 0.9, k); return on * mix(0.06, 0.86, step(0.0, 0.075, off)) * (1.0 - 0.3 * k * k) * step(0.62, 0.2, a);
        }
        let e = 0.004; let g = |dx: f32, dy: f32| { let (o, w, _) = high(x + dx, y + dy); if w == 2 { h - 0.01 } else { o } }; let n = v((g(-e, 0.0) - g(e, 0.0)) / (2.0 * e), (g(0.0, -e) - g(0.0, e)) / (2.0 * e), 1.0).unit(); let s = v(-0.42, 0.68, 0.6).unit(); let lamp = n.dot(s).max(0.0); let look = n * (2.0 * n.z) - v(0.0, 0.0, 1.0);
        let far = step(0.5, 1.2, (u + 0.08).hypot(w - 0.04));
        if what == 0 { let under = 1.0 - 0.6 * bump(y + 0.53 + 0.35 * x * x, 0.075) * step(0.7, 0.2, a); return (0.1 + 0.8 * lamp) * under * mix(0.45, 1.0, step(0.0, 0.03, off + step(0.9, 0.7, y + 1.0) * 0.0)) * mix(1.0, 0.14, far); }
        // wet: a long window and a small lamp show in them
        let window = step(0.36, 0.46, look.y) * step(0.82, 0.7, look.y) * step(-0.75, -0.6, look.x) * step(0.35, 0.2, look.x); let lamp2 = n.dot((s + v(0.0, 0.0, 1.0)).unit()).max(0.0).powf(60.0); let edge = (1.0 - n.z).powi(3); (0.035 + 0.3 * lamp + 0.75 * window + 0.6 * lamp2 + 0.25 * edge) * mix(0.35, 1.0, step(0.0, 0.03, off)) * mix(1.0, 0.45, far)
    }
    Art::Flat(draw)
}

// ---------------------------------------------------------------- mask

fn mask() -> Art {
    const WHITE: Stuff = Stuff { base: 0.92, metal: 0.05, gloss: 90.0, glow: 0.0 }; const SILK: Stuff = Stuff { base: 0.3, metal: 0.1, gloss: 40.0, glow: 0.0 }; const NOTHING: Stuff = Stuff { base: 0.0, metal: 0.0, gloss: 1.0, glow: 1.0 };
    fn map(p: V) -> (f32, Stuff) {
        let q = (p * 0.72).rz(-0.13).rx(0.02).ry(0.42) + v(0.0, -0.02, 0.14); let f = q.both(); let far = q.len() - 1.1; if far > 0.3 { return (far, WHITE); }
        // an egg that gets narrow to the chin; brows and nose are one line
        let g = v(f.x * (1.0 + 0.3 * step(0.15, -0.75, f.y)), f.y, f.z); let mut m = egg(g, v(0.47, 0.64, 0.42)); m = cut_soft(m, egg(f - v(0.185, 0.07, 0.5), v(0.15, 0.09, 0.13)), 0.12); m = melt(m, egg(f - v(0.22, -0.12, 0.27), v(0.12, 0.1, 0.11)), 0.12); m = melt(m, egg(f - v(0.0, -0.53, 0.25), v(0.09, 0.07, 0.08)), 0.1); m = melt(m, egg(f - v(0.0, -0.33, 0.33), v(0.12, 0.09, 0.08)), 0.1);
        let mut n = cone(f, v(0.0, 0.14, 0.405), v(0.0, -0.13, 0.51), 0.026, 0.034); n = melt(n, ball(f - v(0.0, -0.145, 0.515), 0.04), 0.03); n = melt(n, egg(f - v(0.042, -0.158, 0.455), v(0.03, 0.026, 0.04)), 0.03); m = melt(m, n, 0.05); let brow = cone(f, v(0.02, 0.13, 0.41), v(0.1, 0.205, 0.405), 0.022, 0.02).min(cone(f, v(0.1, 0.205, 0.405), v(0.22, 0.225, 0.345), 0.02, 0.016)).min(cone(f, v(0.22, 0.225, 0.345), v(0.345, 0.15, 0.24), 0.016, 0.006)); m = melt(m, brow, 0.045);
        let up = cone(f, v(0.022, -0.31, 0.415), v(0.115, -0.322, 0.37), 0.024, 0.005); let low = melt(egg(f - v(0.0, -0.362, 0.41), v(0.065, 0.028, 0.03)), cone(f, v(0.03, -0.355, 0.4), v(0.11, -0.325, 0.372), 0.02, 0.005), 0.02); let mouth = up.min(low); m = melt(m, mouth, 0.012); m = cut_soft(m, (f.y + 0.334 - 0.9 * f.x * f.x + 0.008 * bump(f.x, 0.02)).abs().max(f.x - 0.105).max(0.3 - f.z) - 0.002, 0.007);
        let edge = 0.06 + 0.12 * f.y * f.y; let mut d = m.max(-(m + 0.026)).max(edge - f.z); d = melt(d, m.hypot(f.z - edge) - 0.018, 0.02);
        // the holes one looks through
        let (x, y) = (f.x - 0.185, f.y - 0.075 - (f.x - 0.185) * 0.16); let lens = (x.hypot(y + 0.075) - 0.13).max(x.hypot(y - 0.1) - 0.147); d = cut_soft(d, lens.max(-f.z), 0.014);
        // painted: the lips, a line round the eyes, thin brows
        let line = ((f.x - 0.2).hypot(f.y - 0.1 - 0.05 * (f.x - 0.2)) - 0.18).abs().max((0.225 - f.y).max(0.085 - f.x)) - mix(0.012, 0.005, step(0.1, 0.36, f.x)); let ink = step(0.012, 0.008, mouth).max(step(0.018, 0.014, lens)).max(step(0.004, 0.0, line)); let skin = Stuff { base: mix(0.92, 0.05, ink), ..WHITE };
        // the ribbons it is tied with
        let t = 0.06 - q.y; let side = q.x.signum(); let (wave, slide) = ((t * 6.0 + side).sin() * 0.05, 0.46 + 0.2 * t + 0.03 * (t * 8.0 + side * 2.0).sin()); let ribbon = block(v(f.x - slide, 0.0, q.z - 0.02 - wave).ry((t * 5.0 + side).sin() * 0.8), v(0.055, 9.0, 0.006), 0.005).max(-t).max(t - 0.75 - 0.12 * side - f.x * 0.4) * 0.5; let knot = egg(f - v(0.462, 0.06, 0.06), v(0.035, 0.03, 0.035));
        let gone = egg(f - v(0.0, 0.0, 0.0), v(0.4, 0.5, 0.25)); near(near((d * 0.8 / 0.72, skin), (gone / 0.72, NOTHING)), (ribbon.min(knot) / 0.72, SILK))
    }
    Art::Solid(Room { eye: v(0.0, 0.0, 4.6), wide: 0.235, sun: v(-0.6, 0.85, 0.7), fill: 0.1, rim: 0.3, back: |u, w| { let x = u * 7.0 + 0.35 * (w * 1.7 + u * 3.0).sin(); let f = 0.5 + 0.5 * (x * 2.0 + (x * 0.7).sin()).sin(); 0.02 + 0.26 * f * f * step(1.5, 0.0, (u - 0.1).hypot(w - 0.3)) }, ..room(map) })
}

// ---------------------------------------------------------------- halo

fn halo() -> Art {
    const CLOTH: Stuff = Stuff { base: 0.11, metal: 0.0, gloss: 1.0e7, glow: 0.0 };
    fn map(p: V) -> (f32, Stuff) {
        let r = (p - v(0.05, 0.71, 0.0)).rx(PI / 2.0 - 0.32).ry(0.0).rz(0.0); let r = ring(r, 0.4, 0.016); let q = p.ry(-0.45); let b = q.both();
        // the hood, wide and round, fallen in rolls where the neck is, and a cloak that hangs from the shoulders
        let mut d = egg(q - v(0.0, 0.05, 0.0), v(0.39, 0.45, 0.44)); d = melt(d, egg(q - v(0.0, -0.08, 0.16), v(0.36, 0.4, 0.42)), 0.15); let sag = q.y + 0.16 * step(-0.5, 0.5, q.z); d = melt(d, egg(v(q.x, sag + 0.42, q.z), v(0.47, 0.2, 0.46)), 0.1);
        let mut s = cone(b, v(0.0, -0.62, 0.0), v(0.5, -0.86, 0.0), 0.32, 0.27); s = melt(s, cone(b, v(0.42, -0.84, 0.0), v(0.62, -2.0, 0.0), 0.32, 0.5), 0.25); d = melt(d, s, 0.1);
        if d < 0.14 { let a = q.x.atan2(q.z); let low = step(-0.5, -0.85, q.y); let hang = ((a * 9.0 + 1.4 * (q.y * 2.0 + a).sin()).sin() * 0.6 + (a * 17.0 + q.y * 2.0).sin() * 0.3) * 0.045 * low; let rolls = (0.5 + 0.5 * (sag * 27.0 + (a * 2.0 + 0.6).sin() * 1.3).sin()).powi(2) * 0.045 * step(-0.12, -0.24, sag) * step(-0.66, -0.55, sag); let creases = 0.012 * ((q.y * 9.0 - a * 3.5).sin() + (q.y * 15.0 + a * 5.0).sin() * 0.6) * step(0.45, 0.2, q.y) * step(-0.3, -0.1, sag); let seam = 0.01 * bump(q.x, 0.014) * step(0.0, 0.1, q.z) * step(-0.25, -0.1, sag); d -= hang + rolls + creases + seam; }
        near((d * 0.55, CLOTH), (r, LAMP))
    }
    Art::Solid(Room { eye: v(0.0, 0.05, 4.6), to: v(0.0, 0.0, 0.0), wide: 0.24, sun: v(-0.3, 1.0, 0.05), fill: 0.05, rim: 0.2, back: |u, w| { let g = bump((u - 0.05).hypot((w + 0.12) * 1.1), 0.72); let e = ((u - 0.045) / 0.36).hypot((w - 0.64) / 0.115) - 1.0; 0.03 + 0.8 * g + 0.3 * bump(e, 0.3) }, ..room(map) })
}

// ---------------------------------------------------------------- helmet

fn helmet() -> Art {
    const SHELL: Stuff = Stuff { base: 0.9, metal: 0.04, gloss: 50.0, glow: 0.0 }; const GREY: Stuff = Stuff { base: 0.34, metal: 0.1, gloss: 40.0, glow: 0.0 };
    const EYE: V = v(0.0, 0.1, 4.6);
    fn turn(p: V) -> V { p.rx(0.06).ry(0.52) }
    fn back(p: V) -> V { p.ry(-0.52).rx(-0.06) }
    /// what stands before the helmet: a dark sky, a planet, a floor of lines
    fn sees(d: V) -> f32 {
        if d.y < 0.02 { let k = 1.0 / (0.03 - d.y); let (x, z) = (d.x * k, d.z * k); let g = |a: f32| { let f = (a * 1.1).rem_euclid(1.0) - 0.5; step(0.07 + k * 0.006, 0.02, 0.5 - f.abs()) }; let line = g(x).max(g(z)); let far = step(16.0, 2.0, k); return 0.05 + 0.75 * line * far + 0.7 * step(9.0, 30.0, k); }
        let c = v(-0.42, 0.5, 0.75).unit(); let off = (d - c * d.dot(c)).len(); let mut l = 0.02 + 0.6 * bump(d.y, 0.09); if d.dot(c) > 0.0 && off < 0.34 { let up = v(0.0, 1.0, 0.0); let r = c.cross(up).unit(); let t = r.cross(c); let (a, b) = (d.dot(r) / 0.34, d.dot(t) / 0.34); let n = v(a, b, (1.0 - a * a - b * b).max(0.0).sqrt()); l = 0.06 + 0.95 * n.dot(v(-0.6, 0.55, 0.45).unit()).max(0.0) * (0.72 + 0.28 * step(0.4, 0.6, cloud(a * 1.5 + 4.0, b * 5.0 + a, 3))); } l
    }
    fn map(w: V) -> (f32, Stuff) {
        let p = turn(w); let far = w.len() - 1.3; if far > 0.3 { return (far, SHELL); } let c = v(0.0, 0.1, 0.0); let q = p - c; let b = q.both();
        let shape = egg(q, v(0.8, 0.8, 0.84)); let front = box2(q.x, q.y - 0.02, 0.58, 0.45, 0.36); let mut shell = cut_soft(shape, front.max(-q.z), 0.03); shell = melt(shell, (shape - 0.005).hypot(front - 0.02).max(-q.z) - 0.045, 0.02); let inside = egg(q, v(0.75, 0.75, 0.79)); let glass = inside.max(front - 0.02).max(-q.z);
        let mut o = (shell * 0.85, SHELL); if glass < o.0 { let n = v(q.x / 0.5625, q.y / 0.5625, q.z / 0.6241).unit(); let n = back(n); let d = (w - EYE).unit(); let r = d - n * (2.0 * d.dot(n)); let lit = sees(r) + 0.3 * (1.0 + n.dot(d)).clamp(0.0, 1.0).powi(3); o = (glass * 0.85, Stuff { base: lit, glow: 1.0, ..LAMP }); }
        // over the ears: a cap, a smaller one, a bolt; a lamp on it
        let e = b - v(0.79, 0.0, -0.06); let e = v(e.z, e.y, e.x); o = near(o, (coin(e, 0.25, 0.09, 0.03), SHELL)); o = near(o, (coin(e - v(0.0, 0.0, 0.1), 0.17, 0.05, 0.02), GREY)); o = near(o, (coin(e - v(0.0, 0.0, 0.15), 0.07, 0.03, 0.015), SHELL));
        let l = b - v(0.7, 0.5, 0.16); o = near(o, (block(l, v(0.09, 0.08, 0.17), 0.03), SHELL)); o = near(o, (coin(l - v(0.0, 0.0, 0.17), 0.058, 0.02, 0.01), LAMP));
        // the ridge over the head, the ring it is locked on, the collar
        o = near(o, (melt(egg(q, v(0.83, 0.83, 0.87)).max(q.x.abs() - 0.07).max(-q.y + 0.35), 9.0, 0.1), SHELL)); let k = (p - v(0.0, -0.68, -0.02)).rx(PI / 2.0); o = near(o, (coin(k, 0.62, 0.07, 0.03), GREY)); o = near(o, (coin(k - v(0.0, 0.0, 0.0), 0.58, 0.11, 0.04), SHELL));
        let a = (k.y.atan2(k.x) / TAU * 16.0).rem_euclid(1.0) - 0.5; let r = k.x.hypot(k.y); o = near(o, (block(v(a * TAU / 16.0 * r, r - 0.62, k.z), v(0.05, 0.03, 0.045), 0.012) * 0.8, SHELL)); near(o, (melt(cone(p, v(0.0, -0.95, -0.02), v(0.0, -1.5, -0.02), 0.6, 0.9), ring(k - v(0.0, 0.0, 0.17), 0.58, 0.1), 0.06), SHELL))
    }
    Art::Solid(Room { eye: EYE, to: v(0.02, -0.08, 0.0), wide: 0.262, sun: v(-0.7, 0.9, 0.55), fill: 0.12, rim: 0.4, back: |u, w| { let (a, b) = (u * 13.0, w * 13.0); let (i, j) = (a.floor(), b.floor()); let h = |k| hash(i as i32, j as i32, k); let r = (a - i - 0.2 - 0.6 * h(1)).hypot(b - j - 0.2 - 0.6 * h(2)); 0.02 + if h(3) > 0.62 { step(0.05 + 0.13 * h(4) * h(4), 0.0, r) } else { 0.0 } }, ..room(map) })
}
