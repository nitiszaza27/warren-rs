//! Skies and far places: what one looks at from a long way off, most of it at night.
use super::kit::*;
use std::{f32::consts::{PI, TAU}, sync::OnceLock};

pub const ALL: &[(&str, fn() -> Art)] = &[("moon", moon), ("planet", planet), ("sunset", sunset), ("towers", towers), ("wave", wave), ("storm", storm), ("ufo", ufo), ("peak", peak), ("beacon", beacon)];

// ---- what several of them need
/// Soft noise in a room, 0 to 1.
fn n3(p: V) -> f32 {
    let (i, j, k) = (p.x.floor(), p.y.floor(), p.z.floor()); let s = |t: f32| t * t * (3.0 - 2.0 * t); let (a, b, c) = (s(p.x - i), s(p.y - j), s(p.z - k));
    let h = |x: i32, y: i32, z: i32| hash(i as i32 + x, j as i32 + y, k as i32 + z);
    mix(mix(mix(h(0, 0, 0), h(1, 0, 0), a), mix(h(0, 1, 0), h(1, 1, 0), a), b), mix(mix(h(0, 0, 1), h(1, 0, 1), a), mix(h(0, 1, 1), h(1, 1, 1), a), b), c)
}
fn fog3(p: V, n: usize) -> f32 { let (mut s, mut a, mut all, mut p) = (0.0, 0.5, 0.0, p); for _ in 0..n { s += a * n3(p); all += a; a *= 0.5; p = p * 2.03 + v(7.1, 3.3, 5.7); } s / all }
/// Noise with sharp crests, as mountains have.
fn crest(x: f32, y: f32, n: usize) -> f32 { let (mut s, mut a, mut all, mut k, mut w) = (0.0, 0.5, 0.0, 1.0, 1.0); for o in 0..n { let c = 1.0 - (cloud(x * k + o as f32 * 9.7, y * k - o as f32 * 4.1, 1) * 2.0 - 1.0).abs(); let c = c * c; s += a * c * w; all += a; w = c.clamp(0.2, 1.0); a *= 0.46; k *= 2.07; } s / all }
/// `n` cells across half the picture; about `many` of them hold a star.
fn stars(u: f32, w: f32, n: f32, many: f32, k: i32) -> f32 {
    let (x, y) = (u * n, w * n); let (i, j) = (x.floor(), y.floor()); let h = |s: i32| hash(i as i32, j as i32, k + s); if h(0) > many { return 0.0; }
    let big = h(3).powi(5); let r = 0.1 + 0.16 * big; let d = (x - i - 0.3 - 0.4 * h(1)).hypot(y - j - 0.3 - 0.4 * h(2)); (0.35 + 0.65 * h(4)) * step(r, r * 0.3, d)
}
/// Fir trees along a line: how high they reach here, as a part of `tall`.
fn firs(u: f32, every: f32, k: i32) -> f32 {
    let i = (u / every).floor(); let mut top = 0.0f32;
    for c in -1..=1 { let c = i as i32 + c; let mid = (c as f32 + 0.25 + 0.5 * hash(c, 1, k)) * every; let tall = 0.5 + 0.5 * hash(c, 2, k); let off = (u - mid).abs() / every;
        // from the top down: wider, in steps, as branches hang
        let mut t = 1.0f32; while t > 0.0 { let layer = ((1.0 - t) * 7.0).fract(); let half = (1.0 - t) * 0.5 * (0.5 + 0.65 * layer) + 0.02; if off < half * tall { break; } t -= 0.03; } top = top.max(t.max(0.0) * tall); }
    top
}

// ---- the moon over water
fn moon() -> Art {
    /// Round holes with a wall about them, `n` in a unit; how high the ground is.
    fn holes(p: V, n: f32, k: i32) -> f32 {
        let q = p * n; let (i, j, l) = (q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32); let mut h = 0.0;
        for a in -1..=1 { for b in -1..=1 { for c in -1..=1 { let (x, y, z) = (i + a, j + b, l + c); let r = 0.14 + 0.5 * hash(x, y, z + k).powi(3); if hash(x, y, z + k + 4) < 0.35 { continue; } let m = v(x as f32 + hash(x, y, z + k + 1), y as f32 + hash(x, y, z + k + 2), z as f32 + hash(x, y, z + k + 3)); let d = (q - m).len() / r; if d < 1.6 { h += r * (if d < 1.0 { (d * d * d - 1.0) * 0.42 } else { 0.0 } + if d < 1.0 { 0.2 * (-(d - 1.0).powi(2) * 60.0).exp() } else { 0.2 * (-(d - 1.0) * 5.5).exp() }); } } } } h / n
    }
    /// The dark plains one knows it by: middle, half sizes, how dark.
    const SEAS: [[f32; 5]; 12] = [[-0.27, 0.5, 0.31, 0.27, 1.0], [0.27, 0.45, 0.19, 0.17, 1.0], [0.46, 0.14, 0.23, 0.18, 1.0], [0.8, 0.29, 0.075, 0.12, 1.0], [0.74, -0.08, 0.12, 0.18, 0.85], [0.54, -0.27, 0.1, 0.1, 0.8], [-0.7, 0.24, 0.2, 0.36, 0.95], [-0.52, -0.06, 0.24, 0.2, 0.85], [-0.57, -0.41, 0.11, 0.1, 0.95], [-0.24, -0.32, 0.22, 0.18, 0.85], [0.07, 0.22, 0.1, 0.08, 0.6], [0.02, 0.82, 0.42, 0.05, 0.6]];
    fn disc(x: f32, y: f32) -> f32 {
        let s = v(x, y, (1.0 - x * x - y * y).max(0.0).sqrt()); let high = |p: V| holes(p, 3.4, 0) * 0.55 + holes(p, 7.5, 40) * 0.8 + holes(p, 17.0, 80) * 0.9 + (fog3(p * 9.0, 4) - 0.5) * 0.02;
        let (wx, wy) = (x + (fog3(s * 5.0, 4) - 0.5) * 0.26, y + (fog3(s * 5.0 + v(9.0, 0.0, 0.0), 4) - 0.5) * 0.26); let mut sea = 0.0f32; for m in SEAS { let d = ((wx - m[0]) / m[2]).hypot((wy - m[1]) / m[3]); sea = sea.max(m[4] * step(1.12, 0.82, d)); }
        let e = 0.006; let h = high(s); let deep = mix(0.75, 0.22, sea); let n = v(x - (high(s + v(e, 0.0, 0.0)) - h) / e * deep, y - (high(s + v(0.0, e, 0.0)) - h) / e * deep, s.z).unit();
        // young holes, and what they threw out
        let mut ray = 0.0f32; for (cx, cy, far, arms) in [(-0.13, -0.68, 0.95, 11.0), (-0.33, 0.16, 0.3, 9.0), (-0.62, 0.14, 0.17, 7.0)] { let (dx, dy) = (x - cx, y - cy); let d = dx.hypot(dy); let a = dy.atan2(dx); let arm = (0.5 + 0.5 * (a * arms + 3.0 * (a * 3.0).sin()).sin()).powi(3) * (0.5 + 0.8 * cloud(x * 14.0, y * 14.0, 2)); ray = ray.max(step(far, 0.0, d) * arm * 0.8).max(step(0.07 * far + 0.03, 0.03 * far, d)); }
        let ground = mix(0.84, 0.3, sea) + ray * 0.34 + (fog3(s * 11.0, 3) - 0.5) * 0.18; ground * mix(0.9, n.dot(v(-0.62, 0.42, 0.66).unit()).max(0.0) * 1.35, 0.62) * (0.8 + 0.2 * s.z)
    }
    fn art(u: f32, w: f32) -> f32 {
        const Y: f32 = 0.2; const R: f32 = 0.66; const SHORE: f32 = -0.4; let d = u.hypot(w - Y) / R;
        if w > SHORE {
            let far = SHORE + 0.05 + 0.12 * cloud(u * 2.2 + 3.0, 1.0, 3) + 0.05 * u * u; let close = SHORE + 0.015 + 0.17 * step(0.05, 1.0, u.abs() + 0.12 * (u * 3.0).sin()) + 0.07 * firs(u, 0.05, 5) * (0.35 + 0.65 * step(0.1, 0.6, u.abs()));
            if w < close { return 0.012; } if w < far { return 0.07 + 0.1 * step(far - 0.09, far - 0.2, w); }
            let mut l = if d < 1.0 { let (s, c) = 0.45f32.sin_cos(); let (x, y) = (u / R, (w - Y) / R); disc(x * c - y * s, x * s + y * c) * step(1.0, 0.985, d) } else { stars(u, w, 13.0, 0.3, 3) * step(1.1, 1.5, d) * 0.8 };
            l += 0.2 * (-(d - 1.0).max(0.0) * 5.0).exp() * step(0.97, 1.02, d);
            // two thin clouds before it
            let c = cloud(u * 2.4 + 5.0, w * 17.0, 4); let veil = step(0.5, 0.68, c) * (step(0.12, 0.0, (w + 0.14 + 0.05 * u).abs()) + 0.8 * step(0.06, 0.0, (w - 0.3 - 0.1 * u).abs()) * step(-0.1, 0.5, u)); return mix(l, 0.06, (veil * 0.95).min(1.0));
        }
        // the water: flat waves, smaller the further off
        let deep = SHORE - w; let far = 0.1 / (deep + 0.012); let n = cloud(u * far * 5.5 + 40.0, far * 16.0, 3); let n2 = cloud(u * far * 14.0, far * 40.0, 2); let wide = 0.3 + deep * 0.3; let path = step(wide * 1.6, wide * 0.1, u.abs()); let fine = cloud(u * far * 9.0 + 3.0, w * 60.0 + 0.5 * (u * 9.0).sin(), 2); let lit = step(0.0, 0.08, path * 0.62 + (n - 0.5) * 1.1 + (n2 - 0.5) * 0.4 + (fine - 0.5) * (0.5 + 1.9 * deep) - 0.38 - 0.1 * deep);
        0.02 + lit * 0.95 * step(0.0, 0.03, deep) + 0.05 * n * step(0.9, 0.2, u.abs())
    }
    Art::Flat(art)
}

// ---- a planet with rings
fn planet() -> Art {
    const R: f32 = 0.43; const FLAT: f32 = 0.91;
    /// From the middle out, in planets: how much of it is there, and how light it is.
    fn band(r: f32) -> (f32, f32) {
        if !(1.24..2.26).contains(&r) { return (0.0, 0.0); } let fine = cloud(r * 46.0, 3.0, 3); let thin = step(1.24, 1.3, r) * step(2.26, 2.24, r);
        let much = if r < 1.5 { 0.3 + 0.3 * fine } else if r < 1.93 { 0.86 + 0.14 * fine } else if r < 2.02 { 0.03 } else if (r - 2.19).abs() < 0.012 { 0.05 } else { 0.72 }; (much * thin, mix(0.55, 1.0, fine) * if r > 2.02 { 0.72 } else if r < 1.5 { 0.5 } else { 1.0 })
    }
    fn hit(o: V, d: V) -> Option<f32> { let (o, d) = (v(o.x, o.y / FLAT, o.z), v(d.x, d.y / FLAT, d.z)); let (a, b, c) = (d.dot(d), o.dot(d), o.dot(o) - R * R); let q = b * b - a * c; if q < 0.0 { None } else { Some((-b - q.sqrt()) / a) } }
    fn art(u: f32, w: f32) -> f32 {
        // we look up at the rings from a little below, the sun comes from a little above: so their shadow falls where we see it
        let turn = |p: V| p.rz(0.36).rx(0.33); let sun = v(-0.3, 0.27, 0.9).unit(); let (o, d) = (turn(v(u, w, 3.0)), turn(v(0.0, 0.0, -1.0))); let here = sun.rx(-0.33).rz(-0.36);
        let sky = stars(u, w, 11.0, 0.26, 9) * 0.85 + 0.01; let ball = hit(o, d); let tr = -o.y / d.y; let on = o + d * tr; let (much, lit) = band(on.x.hypot(on.z) / R);
        let mut l = sky; let dark = hit(on, sun).is_some_and(|t| t > 0.0); let ring = lit * if dark { 0.025 } else { 0.98 };
        if let Some(t) = ball {
            let p = o + d * t; let n = v(p.x, p.y / FLAT / FLAT, p.z).unit(); let lat = p.y / R; let lon = p.x.atan2(p.z); let sway = (fog3(v(p.x * 9.0, p.y * 26.0, p.z * 9.0), 3) - 0.5) * 0.1; let b = cloud((lat + sway) * 7.0 + 20.0, 0.5, 3); let mut ground = 0.42 + 0.62 * step(0.25, 0.75, b);
            // an old storm
            let eye = ((lon - 0.12) * 1.0).hypot((lat + 0.5) * 2.4); ground = mix(ground, if eye < 0.17 { 1.0 } else { 0.3 }, step(0.3, 0.2, eye)); ground *= mix(1.0, 0.6, step(0.75, 1.0, lat.abs()));
            let ts = -p.y / sun.y; let shade = if ts > 0.0 { let q = p + sun * ts; band(q.x.hypot(q.z) / R).0 } else { 0.0 }; l = ground * (n.dot(sun).max(0.0).powf(0.8) * (1.0 - 0.93 * shade) * 1.12 + 0.012) + 0.05 * (1.0 + n.dot(d)).powi(3);
        }
        if ball.is_none_or(|t| tr < t) { l = mix(l, ring, much); }
        // its nearest moon
        for (x, y, r) in [(0.56, 0.6, 0.06), (-0.62, -0.5, 0.028)] { let q = v((u - x) / r, (w - y) / r, 0.0); let k = q.len(); if k < 1.0 { let n = v(q.x, q.y, (1.0 - k * k).sqrt()); l = n.dot(here).max(0.0) * (0.75 + 0.4 * cloud(q.x * 3.0, q.y * 3.0, 2)); } } l
    }
    Art::Flat(art)
}

// ---- the sun of an old game
fn sunset() -> Art {
    /// The ground: flat along the middle, hills of flat pieces to both sides.
    fn corner(i: i32, j: i32) -> f32 { let off = (i as f32).abs(); let rise = step(1.5, 6.0, off); rise * (0.35 + 2.1 * hash(i, j, 77)) * (0.7 + 0.5 * step(4.0, 14.0, j as f32)) }
    fn high(x: f32, z: f32) -> (f32, f32) {
        let (i, j) = (x.floor(), z.floor()); let (a, b) = (x - i, z - j); let (i, j) = (i as i32, j as i32); let (p, q) = (corner(i, j), corner(i + 1, j + 1));
        let h = if a > b { let r = corner(i + 1, j); p + (r - p) * a + (q - r) * b } else { let r = corner(i, j + 1); p + (r - p) * b + (q - r) * a }; let edge = a.min(1.0 - a).min(b.min(1.0 - b)); (h, edge)
    }
    fn art(u: f32, w: f32) -> f32 {
        const LOW: f32 = -0.3; const TALL: f32 = 1.05; let d = v(u * 0.8, (w - LOW) * 0.8, 1.0); let o = v(0.5, TALL, 0.0); let mut t = 1.0; let mut was = t; let mut land = None;
        while t < 26.0 { let p = o + d * t; if p.y < high(p.x, p.z).0 { let (mut a, mut b) = (was, t); for _ in 0..8 { let m = (a + b) / 2.0; let p = o + d * m; if p.y < high(p.x, p.z).0 { b = m } else { a = m } } land = Some(b); break; } if p.y > 3.6 && d.y > 0.0 { break; } was = t; t += 0.015 + t * 0.005; }
        let (sx, sy) = (u, w - 0.17); let r = sx.hypot(sy);
        if let Some(t) = land {
            let p = o + d * t; let (h, edge) = high(p.x, p.z); let e = 0.05; let n = v(high(p.x - e, p.z).0 - high(p.x + e, p.z).0, 2.0 * e, high(p.x, p.z - e).0 - high(p.x, p.z + e).0).unit(); let wide = 0.02 + t * 0.0032; let line = step(wide * 1.7, wide * 0.5, edge) * (1.0 / (1.0 + t * 0.045)); let halo = (-edge * 9.0).exp() * 0.2;
            let flat = step(0.25, 0.0, h); let shine = flat * step(0.75, 0.0, u.abs() / (0.62 + (LOW - w) * 0.4)) * (0.42 * step(0.75, 0.0, LOW - w)); let side = (1.0 - flat) * (n.dot(v(-p.x.signum() * 0.7, 0.35, 0.6)).max(0.0) * 0.22); return (0.012 + side + shine + halo + line * 0.95).min(1.0);
        }
        // cut into strips, the lower the wider the gaps
        const R: f32 = 0.6; let down = (0.2 - sy) / (R + 0.2); let strip = (down * 7.5).fract(); let gap = down > 0.0 && strip < 0.12 + 0.5 * down; let sky = 0.02 + 0.3 * (-(r - R).max(0.0) * 4.2).exp() * step(-0.2, 0.3, w + 0.1) + 0.3 * step(0.5, 0.0, w - LOW); let sky = sky + stars(u, w, 11.0, 0.28, 21) * step(0.8, 1.0, r);
        let sun = 0.78 + 0.22 * step(-R, R * 0.6, sy); if gap { mix(sky, 0.1, step(R, R - 0.02, r)) } else { mix(sky, sun, step(R, R - 0.008, r)) }
    }
    Art::Flat(art)
}

// ---- a street between towers
fn towers() -> Art {
    /// Every house: its low and high corner, and which one it is.
    fn town() -> &'static Vec<(V, V, i32)> {
        static T: OnceLock<Vec<(V, V, i32)>> = OnceLock::new(); T.get_or_init(|| { let mut o = vec![]; let mut add = |x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, k: i32| o.push((v(x0.min(x1), y0, z0), v(x0.max(x1), y1, z1), k));
            for s in [-1i32, 1] { let mut z = 0.2; for i in 0..8 { let h = |k| hash(i, s, 50 + k); let long = 1.5 + h(0); let near = s as f32 * (1.12 + 0.3 * h(1)); let tall = [9.0, 6.4, 8.5, 5.0, 7.8, 6.0, 8.0, 7.0][(i as usize + if s > 0 { 3 } else { 0 }) % 8] * (0.85 + 0.3 * h(2)); let k = i * 2 + (s + 1) / 2;
                add(near, s as f32 * 6.0, 0.0, tall * 0.62, z, z + long, k); add(near + s as f32 * 0.35, s as f32 * 6.0, 0.0, tall, z + 0.2, z + long - 0.2, k + 40); add(near - s as f32 * 0.06, s as f32 * 6.0, tall * 0.6, tall * 0.62, z - 0.03, z + long + 0.03, 99); z += long + 0.25; } }
            // the one at the end
            for (n, (half, top)) in [(1.5, 5.0), (1.15, 7.6), (0.8, 9.4), (0.42, 10.4), (0.05, 13.0)].iter().enumerate() { add(0.25 - half, 0.25 + half, 0.0, *top, 19.0 + n as f32 * 0.2, 22.0, 80 + n as i32); } o })
    }
    /// Signs that stand out from the walls: x, y, z, half height
    const SIGNS: [[f32; 4]; 6] = [[-0.96, 1.75, 2.7, 0.5], [0.95, 1.3, 3.2, 0.4], [-0.95, 2.8, 5.0, 0.7], [0.96, 2.7, 5.8, 0.75], [0.95, 1.2, 7.8, 0.4], [-0.95, 1.5, 8.6, 0.5]];
    fn boxed(o: V, d: V, lo: V, hi: V) -> Option<(f32, u8)> { let f = |o: f32, d: f32, a: f32, b: f32| { let (p, q) = ((a - o) / d, (b - o) / d); (p.min(q), p.max(q)) }; let (x, y, z) = (f(o.x, d.x, lo.x, hi.x), f(o.y, d.y, lo.y, hi.y), f(o.z, d.z, lo.z, hi.z)); let (a, b) = (x.0.max(y.0).max(z.0), x.1.min(y.1).min(z.1)); if a > b || a < 0.0 { None } else { Some((a, if a == x.0 { 0 } else if a == y.0 { 1 } else { 2 })) } }
    fn haze(d: V) -> f32 { let up = d.y / d.z.max(0.05); 0.04 + 1.05 * (-(d.x / d.z).hypot(0.12) * 1.8 - (up - 0.1).max(0.0) * 0.95).exp() }
    fn see(o: V, d: V) -> f32 {
        let mut best: Option<(f32, u8, i32)> = None; for (lo, hi, k) in town() { if let Some((t, s)) = boxed(o, d, *lo, *hi) && best.is_none_or(|b| t < b.0) { best = Some((t, s, *k)); } } let air = haze(d);
        let mut l = air; let mut t = 60.0;
        if let Some((at, side, k)) = best { t = at; let p = o + d * t; let across = if side == 0 { p.z } else { p.x };
            l = if side == 1 || k == 99 { 0.05 } else {
                // each house has its own windows: panes, tall strips, or long bands
                let kind = k % 3; let (ww, hh) = [(0.16, 0.2), (0.12, 0.36), (0.36, 0.17)][kind as usize]; let (x, y) = (across / ww, p.y / hh); let (i, j) = (x.floor(), y.floor()); let (a, b) = (x - i, y - j); let pane = step(0.1, 0.18, a) * step(0.9, 0.82, a) * step(0.2, 0.3, b) * step(0.9, 0.82, b);
                let floor = hash(j as i32, k, 7); let on = hash(i as i32, j as i32, k) < 0.2 + 0.5 * (floor > 0.8) as i32 as f32; let bright = 0.55 + 0.45 * hash(i as i32, j as i32, k + 9); let blind = if hash(i as i32, j as i32, k + 5) > 0.7 && b > 0.55 { 0.45 } else { 1.0 };
                let mut wall = 0.014 + 0.012 * (side == 2) as i32 as f32; if p.y < 0.4 { let shop = (across * 2.3).rem_euclid(1.0); wall += step(0.36, 0.33, p.y) * step(0.05, 0.07, p.y) * step(0.05, 0.1, shop) * step(0.95, 0.9, shop) * (0.2 + 0.45 * hash((across * 2.3).floor() as i32, 5, k)) * (hash((across * 2.3).floor() as i32, 4, k) > 0.5) as i32 as f32; } else if on { wall = mix(wall, bright * blind * step(0.6, 3.0, t).max(0.35), pane); } else { wall += 0.03 * pane; } wall }; }
        for (n, s) in SIGNS.iter().enumerate() { let m = v(s[0], s[1], s[2]); let half = v(0.15, s[3], 0.04); if let Some((ts, side)) = boxed(o, d, m - half, m + half) && ts < t { t = ts; let q = o + d * ts - m; let e = (half.x - q.x.abs()).min(half.y - q.y.abs()); let rows = ((q.y / 0.17 + n as f32 * 0.3).rem_euclid(1.0) - 0.5).abs(); l = if side != 2 { 0.4 } else if e < 0.03 { 1.0 } else if n % 3 == 1 && q.x.hypot((rows) * 0.17) < 0.062 { 0.95 } else if n % 3 != 1 && e > 0.06 && rows < 0.27 { 0.95 } else { 0.08 }; } }
        let thick = 1.0 - (-(t / 22.0).powf(2.0)).exp(); mix(l, air, thick)
    }
    fn art(u: f32, w: f32) -> f32 {
        let d = v(u * 0.66, w * 0.66, 1.0).rx(-0.33); let o = v(0.08, 0.42, 0.0); let mut l;
        if d.y < 0.0 && { let p = o + d * (-o.y / d.y); p.x.abs() < 1.12 } {
            // a wet street: the same again, upside down and broken
            let t = -o.y / d.y; let p = o + d * t; let n = cloud(p.x * 7.0, p.z * 2.6, 3) - 0.5; let r = v(d.x + n * 0.09, -d.y * (1.0 + n * 0.9), d.z); l = 0.02 + see(p, r) * (0.55 + 0.5 * step(0.4, 0.6, cloud(p.x * 2.0 + 4.0, p.z * 1.2, 3)));
            let walk = p.z > 1.35 && p.z < 1.75 && (p.x * 5.0).rem_euclid(1.0) < 0.55 && p.x.abs() < 0.95; if walk { l = l.max(0.5); }
        } else { l = see(o, d); }
        // lamps of cars, two and two
        for (x, z) in [(-0.42, 4.2), (-0.36, 6.6), (-0.42, 9.5), (0.45, 5.4), (0.4, 8.2)] { for s in [-0.09, 0.09] { let m = (v(x + s, 0.14, z) - o).unit(); let off = (d.unit() - m).len(); let near = 0.1 / z; l += 0.9 * step(near * 0.75, near * 0.35, off) + 0.25 * (-off * 28.0).exp(); } } l
    }
    Art::Flat(art)
}

// ---- one great wave
fn wave() -> Art {
    fn art(x: f32, y: f32) -> f32 {
        const CX: f32 = 0.2; const CY: f32 = -0.04; const SEA: f32 = -0.52;
        // the sky, and a low sun inside the curl
        let sd = (x - 0.3).hypot(y + 0.06); let sky = 0.04 + 0.5 * (-sd * 1.7).exp() + 0.16 * step(0.3, -0.5, y); let bars = cloud(x * 1.6 + 2.0, y * 13.0, 3); let mut l = sky + 0.1 * (bars - 0.5); l = mix(l, 1.0, step(0.2, 0.19, sd));
        // round the middle of the curl: `go` from the tip of the lip back over the top, down the face and out to the trough
        let (dx, dy) = ((x - CX) * 0.94, y - CY); let r = dx.hypot(dy); let go = (dy.atan2(dx) - 0.12).rem_euclid(TAU); let claw = step(1.5, 0.0, go); let teeth = claw * (0.17 * (cloud(go * 8.0, 2.0, 2) - 0.38) + 0.07 * (cloud(go * 22.0, 5.0, 1) - 0.5)) * step(0.0, 0.5, go); let ri = 0.4 + 0.08 * step(1.6, 4.4, go) - teeth.max(-0.03);
        let thick = 0.012 + 0.1 * step(0.0, 0.35, go) + 0.17 * step(0.2, 1.7, go) + 0.5 * step(1.6, 3.0, go); let lump = 0.17 * (cloud(go * 6.0, 9.0, 3) - 0.42) * step(0.0, 0.5, go); let ro = ri + thick + lump * step(2.4, 1.0, go); let back = -0.62 + 1.15 * step(-1.25, 0.12, x) + 0.03 * (cloud(x * 6.0, 4.0, 3) - 0.5); let sea = SEA + 0.03 * (cloud(x * 3.0, 1.0, 2) - 0.5) + 0.05 * step(0.3, 1.0, x);
        let curl = go < 4.6 && r > ri && (r < ro || (y < back && x < CX)); let low = y < sea; if !(curl || low) {
            // drops that flew off
            let near = (r - ro).max(0.0); let fly = step(0.3, 0.0, near) * step(2.6, 0.6, go); let (i, j) = ((x * 34.0).floor(), (y * 34.0).floor()); let h = hash(i as i32, j as i32, 31); let q = (x * 34.0 - i - 0.25 - 0.5 * hash(i as i32, j as i32, 32)).hypot(y * 34.0 - j - 0.25 - 0.5 * hash(i as i32, j as i32, 33)); if h < fly * 0.42 { l = mix(l, 0.98, step(0.12 + 0.5 * h, 0.05, q)); } return l;
        }
        // water runs up the face: lines that follow the curl, finer towards the lip
        let s = ((r - ri) / 0.5).max(0.0); let run = cloud(s * 13.0 + 0.6 * cloud(go * 1.5, s * 3.0, 2), go * 1.3, 3); let run2 = cloud(s * 34.0, go * 2.4 + 7.0, 2); let mut body = 0.02 + 0.75 * step(0.56, 0.74, run) + 0.3 * step(0.6, 0.8, run2); body *= step(1.25, 0.1, s) * 0.8 + 0.2; body *= 0.35 + 0.65 * step(4.8, 2.0, go);
        // thin water lets the sun through
        let thin = step(0.12, 0.0, r - ri) * step(3.4, 1.2, go); body = body.max(thin * 0.45 + 0.2 * thin * run);
        if low && !(curl && y > sea) { let deep = sea - y; let n = cloud(x * 4.0, deep * 22.0 / (0.3 + deep), 3); body = 0.03 + 0.7 * step(0.56, 0.68, n) * step(0.75, 0.0, (x - 0.32).abs()); }
        // foam: heaps along the outside of the lip
        let edge = ro - r; let heap = cloud(x * 11.0 + 3.0, y * 11.0, 3); let width = (0.06 + 0.13 * step(0.0, 0.8, go)) * step(3.0, 1.6, go); let foam = if curl && edge > -0.02 && go < 3.0 { step(0.0, 0.05, width * (0.45 + 1.3 * heap) - edge) } else { 0.0 }; let foam = foam.max(claw * step(0.35, 0.0, go) * 0.9); let lit = 0.62 + 0.75 * (cloud(x * 11.0 + 3.12, y * 11.0 - 0.18, 3) - cloud(x * 11.0 + 2.88, y * 11.0 + 0.18, 3)) + 0.3; mix(body, lit.clamp(0.35, 1.0), foam)
    }
    Art::Flat(art)
}

// ---- lightning
fn storm() -> Art {
    /// The way it takes: from, to, how thick.
    fn bolt() -> &'static Vec<([f32; 2], [f32; 2], f32)> {
        static B: OnceLock<Vec<([f32; 2], [f32; 2], f32)>> = OnceLock::new();
        fn go(o: &mut Vec<([f32; 2], [f32; 2], f32)>, a: [f32; 2], b: [f32; 2], thick: f32, k: i32, deep: u32) {
            let n = if deep == 0 { 22 } else { 10 }; let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let long = dx.hypot(dy); let mut was = a;
            for i in 1..=n { let t = i as f32 / n as f32; let off = |f: f32, s: i32| cloud(t * f + 3.7 * k as f32, s as f32 + k as f32, 1) - 0.5; let ends = (t * (1.0 - t) * 4.0).min(1.0); let side = (off(3.0, 1) * 0.42 + off(8.0, 2) * 0.2 + off(17.0, 3) * 0.1) * long * ends * 0.75; let p = [a[0] + dx * t - dy / long * side, a[1] + dy * t + dx / long * side]; let th = thick * if deep == 0 { 1.0 } else { 1.0 - 0.75 * t }; o.push((was, p, th));
                if deep < 2 && hash(i, k, 91) < if deep == 0 { 0.42 } else { 0.3 } && t > 0.12 && t < 0.8 { let left = if hash(i, k, 92) < 0.5 { -1.0 } else { 1.0 }; let far = long * (0.28 + 0.25 * hash(i, k, 93)) * (1.1 - t * 0.6); let turn = left * (0.45 + 0.45 * hash(i, k, 94)); let (s, c) = turn.sin_cos(); let (ux, uy) = (dx / long, dy / long); go(o, p, [p[0] + (ux * c - uy * s) * far, p[1] + (ux * s + uy * c) * far], th * 0.5, k * 7 + i, deep + 1); } was = p; }
        }
        B.get_or_init(|| { let mut o = vec![]; go(&mut o, [0.2, 0.62], [-0.1, -0.56], 0.033, 3, 0); o })
    }
    fn art(u: f32, w: f32) -> f32 {
        const LOW: f32 = -0.56; let mut core = 0.0f32; let mut glow = 0.0f32; let mut near = 9.0f32; for (a, b, th) in bolt() { let d = line2(u, w, *a, *b, 0.0); near = near.min(d); core = core.max(step(th * 1.05, th * 0.55, d)); glow = glow.max(th / 0.033 * (-d * 12.0).exp()); }
        if w < LOW { let deep = LOW - w; let far = 0.12 / (deep + 0.02); let row = (((u + 0.1) * far * 5.5 + 0.35 * cloud(far * 3.0, 2.0, 2)) * TAU).sin() * 0.5 + 0.5; let grass = 0.2 + 0.45 * row + 0.16 * cloud(u * 60.0, w * 14.0, 2); let lit = (-((u + 0.1) / (0.22 + deep * 1.1)).powi(2)).exp(); return 0.015 + lit * (0.25 + 0.75 * step(0.42, 0.62, grass)) * step(0.5, 0.0, deep) * 0.75; }
        // the cloud: heaps whose undersides are lit by the bolt
        let heaps = |x: f32, y: f32, k: i32| { let (i, j) = (x.floor() as i32, y.floor() as i32); let mut h = 0.0f32; for a in -1..=1 { for b in -1..=1 { let (p, q) = (i + a, j + b); let r = 0.65 + 0.45 * hash(p, q, k); let d = (x - p as f32 - hash(p, q, k + 1)).powi(2) + (y - q as f32 - hash(p, q, k + 2)).powi(2); h = h.max((r * r - d).max(0.0).sqrt() * (0.7 + 0.3 * hash(p, q, k + 3))); } } h };
        let puff = |x: f32, y: f32| { let (x, y) = (x + 0.1 * cloud(x * 3.0, y * 3.0, 3), y * 1.25 + 0.1 * cloud(x * 3.0 + 9.0, y * 3.0, 3)); heaps(x * 3.1, y * 3.1, 5) * 0.55 + heaps(x * 6.7 + 3.0, y * 6.7, 25) * 0.27 + heaps(x * 14.0, y * 14.0 + 2.0, 45) * 0.12 + 0.2 * (cloud(x * 9.0, y * 9.0, 4) - 0.5) };
        let h = puff(u, w); let (tx, ty) = (0.12 - u, 0.3 - w); let far = tx.hypot(ty); let e = 0.02; let rise = h - puff(u + tx / (far + 0.05) * e, w + ty / (far + 0.05) * e);
        let roof = 0.3 + 0.16 * (cloud(u * 2.2 + 2.0, 5.0, 3) - 0.5) + 0.1 * u; let inside = step(roof - 0.1, roof + 0.1, w); let fire = (-far * 1.75).exp(); let heap = (0.02 + fire * (0.1 + 0.95 * h * h + rise * 4.2)).clamp(0.0, 0.95); let rain = 0.5 + 0.5 * cloud(u * 26.0 + w * 5.0, w * 0.9, 2); let below = 0.02 + 0.12 * fire * rain + 0.16 * step(-0.2, LOW, w) * (-((u + 0.1) * 1.4).powi(2)).exp();
        let mut l = mix(below, heap, inside) * step(1.3, 0.7, w.max(u.abs())) + glow * 0.4; l = mix(l, 1.0, core * step(0.5, 0.36, w));
        // one tree, and poles that go off into the distance
        let (x, y) = ((u - 0.42) / 0.2, (w - LOW) / 0.2); let crown = (x.hypot((y - 1.05) * 1.25) - 0.62) + 0.5 * (cloud(x * 4.0 + 5.0, y * 4.0, 3) - 0.5); let trunk = (x + 0.06 * (y * 5.0).sin()).abs() - 0.06 - 0.05 * step(0.4, 0.0, y); if crown < 0.0 || (trunk < 0.0 && y < 1.0) { l = 0.012; }
        for i in 0..5 { let z = 1.0 + i as f32 * 0.75; let (px, tall) = (-0.28 - 0.5 / z, 0.34 / z); let (dx, dy) = ((u - px).abs(), w - LOW); if dy < tall && dx < 0.011 / z || ((dy - tall * 0.86).abs() < 0.009 / z || (dy - tall * 0.7).abs() < 0.009 / z) && dx < 0.06 / z { l = 0.012; } } l
    }
    Art::Flat(art)
}

// ---- somebody is being fetched
/// A drum that stands up.
fn drum(p: V, r: f32, half: f32, round: f32) -> f32 { coin(v(p.x, p.z, p.y), r, half, round) }
fn ufo() -> Art {
    const UP: f32 = 0.42;
    fn map(p: V) -> (f32, Stuff) {
        let p = (p - v(0.0, UP, 0.0)).rz(-0.1).rx(0.1); let r = p.x.hypot(p.z); if r.hypot(p.y) > 1.1 { return (r.hypot(p.y) - 1.0, CHROME); }
        // two shallow bowls, a lip where they meet, steps on top
        let top = egg(p, v(0.76, 0.17, 0.76)); let low = egg(p + v(0.0, 0.02, 0.0), v(0.7, 0.2, 0.7)); let mut hull = top.max(-p.y).min(low.max(p.y)); hull = melt(hull, drum(p, 0.8, 0.018, 0.016), 0.05); hull = melt(hull, drum(p - v(0.0, 0.15, 0.0), 0.36, 0.035, 0.02), 0.03); hull = cut_soft(hull, (r - 0.55).hypot(p.y - 0.135) - 0.016, 0.02);
        let a = p.z.atan2(p.x); let n = 14.0; let turn = (a / TAU * n).round() / n * TAU; let q = p.ry(turn); let bulb = ball(q - v(0.655, -0.062, 0.0), 0.047); let seam = (q.z.abs() - 0.004).max(p.y - 0.2).max(-p.y + 0.02).max(0.2 - r); hull = cut(hull, seam.max(-(top + 0.012)));
        let dome = ball(p - v(0.0, 0.16, 0.0), 0.27); let glass = Stuff { base: 0.3, metal: 0.55, gloss: 200.0, glow: 0.25 }; let mouth = drum(p + v(0.0, 0.215, 0.0), 0.26, 0.03, 0.015);
        near(near((hull * 0.8, Stuff { base: 0.42, metal: 0.55, ..CHROME }), (bulb, LAMP)), near((dome, glass), (mouth, LAMP)))
    }
    /// One cow, about 1 long, looking to the right; below 0 is cow.
    fn cow(x: f32, y: f32) -> f32 {
        let trunk = box2(x + 0.06, y - 0.03, 0.36, 0.185, 0.1); let hip = disc2(x + 0.33, y - 0.07, 0.155); let chest = disc2(x - 0.2, y - 0.0, 0.2); let neck = line2(x, y, [0.22, 0.1], [0.42, 0.22], 0.12); let head = poly2(x, y, &[[0.37, 0.35], [0.5, 0.36], [0.68, 0.2], [0.7, 0.1], [0.56, 0.07], [0.4, 0.14]]) - 0.025; let ear = line2(x, y, [0.38, 0.33], [0.25, 0.32], 0.036); let horn = line2(x, y, [0.4, 0.36], [0.36, 0.46], 0.02).min(line2(x, y, [0.36, 0.46], [0.41, 0.52], 0.014)).min(line2(x, y, [0.48, 0.37], [0.53, 0.46], 0.02)).min(line2(x, y, [0.53, 0.46], [0.5, 0.52], 0.014));
        let leg = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| line2(x, y, a, b, 0.062).min(line2(x, y, b, c, 0.042)); let legs = leg([0.26, -0.1], [0.36, -0.26], [0.29, -0.42]).min(leg([0.12, -0.1], [0.13, -0.29], [0.04, -0.43])).min(leg([-0.36, -0.05], [-0.37, -0.26], [-0.49, -0.39])).min(leg([-0.24, -0.08], [-0.2, -0.29], [-0.29, -0.44])); let tail = line2(x, y, [-0.46, 0.15], [-0.58, 0.25], 0.02).min(line2(x, y, [-0.58, 0.25], [-0.68, 0.17], 0.02)).min(disc2(x + 0.7, y - 0.14, 0.045)); let udder = disc2(x + 0.12, y + 0.17, 0.075);
        trunk.min(hip).min(chest).min(neck).min(head).min(ear).min(horn).min(legs).min(tail).min(udder)
    }
    fn egg2(x: f32, y: f32, a: f32, b: f32) -> f32 { (x / a).hypot(y / b) + 0.5 * (cloud(x * 14.0 + 3.0, y * 14.0 + 5.0, 1) - 0.5) }
    fn art(u: f32, w: f32) -> f32 {
        const LOW: f32 = -0.5; let r = Room { eye: v(0.0, 0.12, 4.6), to: v(0.0, 0.0, 0.0), wide: 0.212, sun: v(-0.7, 0.7, 0.45), fill: 0.2, rim: 0.8, back: |_, _| -1.0, ..room(map) };
        let ship = if w > 0.05 { r.light(u, w) } else { -1.0 }; if ship >= 0.0 { return ship; }
        // the light it lets down
        let (top, foot) = (0.24, -0.68); let k = ((top - w) / (top - foot)).clamp(0.0, 1.2); let half = 0.21 + 0.27 * k; let off = (u - 0.03) / half; let beam = if w < top + 0.05 { step(1.0, 0.93, off.abs()) * (1.0 - 0.15 * k) * (0.8 + 0.2 * off * off) } else { 0.0 };
        let hill = LOW + 0.06 * (cloud(u * 2.0 + 1.0, 2.0, 2) - 0.5) + 0.075 * firs(u, 0.075, 8) * step(0.3, 0.6, u.abs()); let mut l;
        if w < hill { let deep = (LOW - w).max(0.0); let spot = ((u - 0.03) / 0.5).hypot((w - foot) / 0.12); let far = 0.1 / (deep + 0.05); let corn = cloud(u * far * 26.0, far * 9.0, 2); let on = step(1.08, 0.94, spot); l = 0.015 + 0.12 * step(0.5, 0.75, corn) * step(2.4, 1.0, spot); if w < LOW - 0.02 || spot < 1.0 { l = mix(l, 0.75 + 0.35 * corn, on); } }
        else { l = 0.03 + 0.14 * step(0.5, LOW, w) + stars(u, w, 10.0, 0.3, 41); }
        if w > foot { l = mix(l, 0.9, beam * 0.92); }
        let (s, c) = 0.3f32.sin_cos(); let (x, y) = ((u - 0.02) / 0.43, (w + 0.22) / 0.43); let d = cow(x * c + y * s, y * c - x * s); if d < 0.0 { let (cx, cy) = (x * c + y * s, y * c - x * s); let patch = egg2(cx + 0.2, cy - 0.1, 0.13, 0.09).min(egg2(cx - 0.1, cy + 0.02, 0.09, 0.12)).min(egg2(cx + 0.4, cy + 0.0, 0.05, 0.08)); return if d < -0.022 && patch < 1.0 { 0.62 } else { 0.012 }; } l
    }
    Art::Flat(art)
}

// ---- a mountain under the stars
fn peak() -> Art {
    fn high(x: f32, z: f32, n: usize) -> f32 {
        // four sides that are not alike, bent a little, then broken into ribs
        let bend = 0.16 * (cloud(x * 2.0 + 8.0, z * 2.0, 2) - 0.5); let (a, b) = (x + bend, z - bend * 0.7); let side = (a * 0.98 + b * 0.35).max(-a * 0.86 + b * 0.42).max(b * 0.95 - a * 0.05).max(-b * 0.9 + a * 0.2); let main = 1.22 - side * 1.28; let left = 0.62 - ((x + 0.95) * 0.85).abs().max((z + 0.35).abs()) * 0.95; let right = 0.52 - ((x - 0.95) * 0.75).abs().max((z + 0.3).abs()) * 0.8; let big = main.max(left).max(right).max(-0.3);
        big + (crest(x * 1.9 + 3.0, z * 1.9, n) - 0.42) * 0.42 * step(1.32, 0.8, big)
    }
    fn art(u: f32, w: f32) -> f32 {
        let trees = (-0.83 + 0.2 * firs(u, 0.085, 61)).max(-0.86 + 0.3 * firs(u, 0.12, 64)) + 0.16 * u * u; if w < trees { return 0.01; }
        let o = v(0.15, 0.42, 3.6); let d = v(u * 0.36, w * 0.36 + 0.035, -1.0).unit(); let mut t = 2.0; let mut land = None; for _ in 0..240 { let p = o + d * t; let h = p.y - high(p.x, p.z, 4); if h < 0.0015 { land = Some(p); break; } t += (h * 0.32).max(0.0015); if t > 5.4 { break; } }
        let mist = step(-0.4, -0.8, w) * (0.35 + 0.4 * cloud(u * 2.5, w * 7.0, 4));
        if let Some(p) = land {
            let e = 0.006; let g = |x: f32, z: f32| high(x, z, 7); let n = v(g(p.x - e, p.z) - g(p.x + e, p.z), 2.0 * e, g(p.x, p.z - e) - g(p.x, p.z + e)).unit(); let sun = v(-0.9, 0.42, 0.12).unit(); let mut clear = 1.0f32; let mut s = 0.03; while s < 0.9 { let q = p + sun * s; clear = clear.min(0.5 + (q.y - high(q.x, q.z, 3)) / s * 5.0); s += 0.04; } let clear = clear.clamp(0.0, 1.0);
            let snow = step(0.3, 0.42, n.y + 0.14 * (cloud(p.x * 5.0, p.y * 24.0, 2) - 0.5)); let ground = mix(0.16, 1.0, snow); return mix(ground * (n.dot(sun).max(0.0) * clear * 1.3 + 0.03 + 0.06 * n.z.max(0.0)), 0.5, mist);
        }
        // a sky full of them, and the one that falls
        let band = (-((w - 0.55 + u * 0.55) * 3.0).powi(2)).exp() * (0.3 + 0.9 * cloud(u * 4.0 + 6.0, w * 4.0, 5)); let mut l = 0.02 + 0.17 * band + 0.1 * step(0.5, -0.4, w) + stars(u, w, 12.0, 0.26, 71) + stars(u, w, 30.0, 0.12 + 0.4 * band, 72) * 0.6;
        let (a, b) = ([0.3f32, 0.86f32], [0.7f32, 0.46f32]); let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let k = (((u - a[0]) * dx + (w - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0); let far = line2(u, w, a, b, 0.0); l += step(0.007 + 0.017 * k, 0.002, far) * k.powf(0.5) * 1.3 + 0.25 * k * (-far * 28.0).exp() + 1.4 * (-(u - b[0]).hypot(w - b[1]) * 32.0).exp(); mix(l, 0.42, mist)
    }
    Art::Flat(art)
}

// ---- a lighthouse in fog
fn beacon() -> Art {
    /// Round stones with cracks between them.
    fn lumps(p: V) -> f32 { let f = |p: V| (n3(p) * 2.0 - 1.0).abs(); f(p) * 0.55 + f(p * 2.1 + v(3.0, 1.0, 7.0)) * 0.27 + f(p * 4.3) * 0.12 }
    const LAMP_AT: f32 = 0.52;
    fn map(p: V) -> (f32, Stuff) {
        let r = p.x.hypot(p.z); let a = p.z.atan2(p.x);
        // the tower: wider at its foot, banded, with a few windows on its way up
        let y = (p.y + 0.72) / 1.1; let wide = mix(0.235, 0.135, y.clamp(0.0, 1.0).powf(0.75)); let tower = ((r - wide) * 0.9).max(p.y - 0.36).max(-0.95 - p.y); let hole = |h: f32, x: f32| block(p - v(x, h, 0.22), v(0.024, 0.045, 0.14), 0.01); let tower = cut(tower, hole(0.16, 0.04).min(hole(-0.22, -0.03)).min(hole(-0.58, 0.05))); let band = (y * 3.1 + 0.1).rem_euclid(1.0) < 0.66; let wall = Stuff { base: if band { 0.86 } else { 0.07 }, metal: 0.0, gloss: 18.0, glow: 0.0 };
        // the walk round the top, its rail, the lamp room and its roof
        let walk = drum(p - v(0.0, 0.375, 0.0), 0.215, 0.018, 0.008).min(drum(p - v(0.0, 0.335, 0.0), 0.175, 0.025, 0.015)); let q = p.ry((a / TAU * 14.0).round() / 14.0 * TAU); let rail = rod(q, v(0.2, 0.38, 0.0), v(0.2, 0.49, 0.0), 0.006).min((r - 0.2).hypot(p.y - 0.49) - 0.008).min((r - 0.2).hypot(p.y - 0.44) - 0.005);
        let glass = drum(p - v(0.0, LAMP_AT, 0.0), 0.098, 0.085, 0.01); let q = p.ry((a / TAU * 8.0).round() / 8.0 * TAU); let bars = rod(q, v(0.105, 0.42, 0.0), v(0.105, 0.62, 0.0), 0.008).min((r - 0.105).hypot(p.y - 0.435) - 0.012); let roof = cone(p, v(0.0, 0.6, 0.0), v(0.0, 0.7, 0.0), 0.11, 0.03).max(0.605 - p.y).min(drum(p - v(0.0, 0.612, 0.0), 0.15, 0.012, 0.008)).min(ball(p - v(0.0, 0.76, 0.0), 0.028)).min(rod(p, v(0.0, 0.7, 0.0), v(0.0, 0.88, 0.0), 0.006));
        // rock, and the keeper's house
        let rock = egg(p - v(0.0, -1.02, 0.0), v(0.85, 0.34, 0.6)) - 0.27 * (lumps(p * 2.7) - 0.25) - 0.05 * (fog3(p * 11.0, 3) - 0.5); let h = p - v(0.4, -0.66, 0.1); let hut = block(h, v(0.16, 0.09, 0.11), 0.005); let gable = ((h.y - 0.09) * 0.7 + (h.z.abs() - 0.12) * 0.7).max(h.x.abs() - 0.18).max(0.08 - h.y); let lit = block(h - v(-0.05, 0.0, 0.11), v(0.028, 0.032, 0.01), 0.002);
        let iron = Stuff { base: 0.1, metal: 0.2, gloss: 60.0, glow: 0.0 }; near(near(near((tower, wall), (walk.min(rail).min(bars).min(roof), iron)), near((glass, LAMP), (lit, LAMP))), near(near((rock * 0.5, Stuff { base: 0.24, gloss: 6.0, ..CLAY }), (hut, of(0.7))), (gable, of(0.12))))
    }
    fn art(u: f32, w: f32) -> f32 {
        let r = Room { eye: v(0.0, -0.35, 4.6), to: v(0.0, -0.08, 0.0), wide: 0.212, sun: v(-0.8, 0.45, 0.55), fill: 0.13, rim: 0.25, back: |_, _| -1.0, ..room(map) }; let thing = r.light(u, w); let (lx, ly) = (0.0, 0.615);
        let mist = cloud(u * 2.3 + 4.0, w * 4.5, 5); let (x, y) = (u - lx, w - ly);
        // one arm comes towards us, the other goes away
        let arm = |a: f32, open: f32, start: f32| { let (s, c) = a.sin_cos(); let (along, off) = (x * c + y * s, y * c - x * s); if along < 0.0 { return 0.0; } let half = start + along * open; step(1.0, 0.7, off.abs() / half) / (1.0 + along * 0.35) }; let front = arm(PI + 0.36, 0.3, 0.05); let rear = arm(0.3, 0.13, 0.04); let near = x.hypot(y);
        let sea = -0.62; let mut l = if thing >= 0.0 { thing } else if w < sea { let far = 0.1 / (sea - w + 0.02); let n = cloud(u * far * 7.0, far * 15.0, 3); let shore = 0.95 * (1.0 - ((w + 1.02) / 0.52).powi(2)).max(0.0).sqrt(); let surf = step(0.2, 0.0, u.abs() - shore) * step(0.35, 0.55, cloud(u * 9.0, w * 16.0, 3)); 0.02 + (0.55 * step(0.55, 0.7, n) * step(0.9, 0.0, (u + 0.6).abs())).max(surf * 0.9) } else { 0.015 + 0.07 * mist + 0.07 * step(-0.1, sea, w) + rear * (0.45 + 0.6 * mist) };
        l = mix(l, 1.0, (front * (0.35 + 0.8 * mist)).min(0.95) * if thing >= 0.0 { step(0.02, 0.14, near) * 0.75 } else { 1.0 }); l += 0.75 * (-near * 13.0).exp() + 0.12 * (-near * 3.5).exp(); l
    }
    Art::Flat(art)
}
