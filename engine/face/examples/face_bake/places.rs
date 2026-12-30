//! Rooms and streets with nobody in them. Their light comes from lamps inside the picture, so they bring a small way of their own to walk and to shade.
use super::kit::*;

pub const ALL: &[(&str, fn() -> Art)] = &[("tvs", tvs), ("corridor", corridor), ("door", door), ("stairs", stairs), ("vending", vending), ("lamp", lamp), ("road", road), ("pool", pool), ("booth", booth), ("rain", window)];

// ---- shared: a camera, a walk, lamps that stand somewhere
type M = (f32, Stuff);
/// Which way one looks at `u`, `w` of the picture.
fn ray(eye: V, to: V, wide: f32, u: f32, w: f32) -> V { let f = (to - eye).unit(); let r = f.cross(v(0.0, 1.0, 0.0)).unit(); (f + r * (u * wide) + r.cross(f) * (w * wide)).unit() }
fn walk(map: impl Fn(V) -> M, o: V, d: V, far: f32) -> Option<f32> { let mut t = 0.0; for _ in 0..260 { let h = map(o + d * t).0; if h < 0.0006 * (1.0 + t * 0.4) { return Some(t); } t += h * 0.9; if t > far { break; } } None }
fn norm(map: impl Fn(V) -> M, p: V) -> V { let e = 0.0012; let f = |x, y, z| map(p + v(x, y, z)).0; v(f(e, 0.0, 0.0) - f(-e, 0.0, 0.0), f(0.0, e, 0.0) - f(0.0, -e, 0.0), f(0.0, 0.0, e) - f(0.0, 0.0, -e)).unit() }
/// How much of what shines at `to` gets to p; `soft` is how wide the lamp is.
fn clear(map: impl Fn(V) -> M, p: V, to: V, soft: f32) -> f32 { let l = to - p; let far = l.len(); let d = l * (1.0 / far); let (mut c, mut t) = (1.0f32, 0.015); for _ in 0..70 { if t > far - 0.03 { break; } let h = map(p + d * t).0; c = c.min(0.5 + 0.5 * h / (soft * t)); if c <= 0.0 { return 0.0; } t += h.clamp(0.012, 0.4); } let c = c.clamp(0.0, 1.0); c * c * (3.0 - 2.0 * c) }
/// How open a place is, over `r`.
fn open(map: impl Fn(V) -> M, p: V, n: V, r: f32) -> f32 { let mut o = 1.0; for i in 1..6 { let h = i as f32 * r / 5.0; o -= (h - map(p + n * h).0).max(0.0) / r * 1.5 / 1.5f32.powi(i); } o.clamp(0.0, 1.0) }
/// What a small lamp at `at` gives a place that looks to `n`.
fn from(p: V, n: V, at: V) -> f32 { let l = at - p; let q = l.dot(l); n.dot(l).max(0.0) / (q.sqrt() * (q + 0.08)) }
fn bounce(d: V, n: V) -> V { d - n * (2.0 * d.dot(n)) }
fn gleam(n: V, d: V, l: V, k: f32) -> f32 { n.dot((l.unit() - d).unit()).max(0.0).powf(k) }

/// A heap of old televisions, some of them still on.
fn tvs() -> Art {
    // where, how large, turned, tipped, and what is on
    const S: [(V, V, f32, f32, i32); 7] = [
        (v(-0.62, 0.50, 0.0), v(0.62, 0.50, 0.40), 0.16, 0.0, 1), (v(0.68, 0.46, -0.02), v(0.60, 0.46, 0.40), -0.24, 0.0, 2), (v(-0.42, 1.36, 0.0), v(0.52, 0.38, 0.36), -0.08, 0.03, 4), (v(0.58, 1.29, 0.02), v(0.44, 0.37, 0.34), -0.34, 0.0, 0),
        (v(0.02, 2.06, 0.0), v(0.46, 0.35, 0.32), 0.2, -0.04, 5), (v(-1.02, 0.25, 0.80), v(0.33, 0.25, 0.26), 0.5, 0.0, 6), (v(0.42, 0.29, 0.86), v(0.37, 0.29, 0.28), -0.22, 0.0, 3)];
    fn set(p: V, i: usize) -> (V, V) { let (at, half, yaw, tip, _) = S[i]; ((p - at).ry(-yaw).rz(tip), half) }
    fn map(p: V) -> M {
        let mut m = (p.y, Stuff { base: 0.3, gloss: 30.0, ..CLAY });
        for i in 0..S.len() {
            let (q, h) = set(p, i); let far = block(q, h + v(0.03, 0.02, 0.05), 0.0); if far > 0.16 { if far < m.0 { m.0 = far; } continue; }
            let k = h.y; let shade = [0.5, 0.34, 0.62, 0.45, 0.36, 0.7, 0.55][i]; let mut case = melt(block(q - v(0.0, 0.0, h.z * 0.45), v(h.x, h.y, h.z * 0.55), 0.05), block(q + v(0.0, 0.0, h.z * 0.35), h * 0.78, 0.1), 0.08);
            // the opening, the glass in it, and the strip with its knobs
            let (cx, w, t) = (-h.x * 0.17, h.x * 0.7, h.y * 0.78); let hole = box2(q.x - cx, q.y, w, t, k * 0.3); case = cut_soft(case, thick(hole, q.z - h.z, 0.07, 0.02), 0.03);
            let glass = both((q.z - h.z + 0.012 + 0.024 * (((q.x - cx) / w).powi(2) + (q.y / t).powi(2))) * 0.85, hole.max(-(q.z - h.z + 0.25))); let kx = h.x * 0.78;
            let knob = coin(v(q.x - kx, (q.y - k * 0.38).abs() - k * 0.17, q.z - h.z - 0.01), k * 0.1, 0.035, 0.012); let slit = v(q.x - kx, (q.y + k * 0.42) - ((q.y + k * 0.42) / 0.05).round().clamp(-3.0, 3.0) * 0.05, q.z - h.z); case = cut(case, block(slit, v(h.x * 0.1, 0.011, 0.03), 0.004));
            m = near(m, near((case, Stuff { base: shade, gloss: 40.0, metal: 0.04, glow: 0.0 }), near((glass, Stuff { base: i as f32, glow: 2.0, ..LAMP }), (knob, Stuff { base: 0.8, gloss: 80.0, ..PLASTIC }))));
        }
        // rabbit ears, and cables that hang down
        let e = p - v(0.02, 2.42, 0.0); let ears = rod(e, v(0.0, 0.0, 0.0), v(-0.3, 0.42, 0.0), 0.014).min(rod(e, v(0.02, 0.0, 0.0), v(0.36, 0.36, 0.05), 0.014)).min(egg(e, v(0.13, 0.06, 0.1))); m = near(m, (ears, Stuff { base: 0.85, ..PLASTIC }));
        const C: [V; 9] = [v(0.3, 2.0, -0.2), v(0.62, 1.98, -0.1), v(0.96, 1.76, 0.0), v(1.16, 1.36, 0.08), v(1.27, 0.7, 0.14), v(1.34, 0.12, 0.3), v(1.26, 0.02, 0.7), v(1.0, 0.02, 1.15), v(0.62, 0.02, 1.42)];
        if p.x < 0.2 { m.0 = m.0.min(0.28 - p.x); return m; } if block(p - v(0.82, 1.0, 0.6), v(0.56, 1.05, 0.9), 0.0) > 0.2 { m.0 = m.0.min(block(p - v(0.82, 1.0, 0.6), v(0.54, 1.03, 0.88), 0.0)); return m; }
        // the points are joined by a smooth curve
        let curve = |i: usize, t: f32| { let (a, b, c, d) = (C[i.max(1) - 1], C[i], C[i + 1], C[(i + 2).min(8)]); (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5 };
        let mut wire = 9.0f32; for i in 0..8 { if rod(p, C[i], C[i + 1], 0.12) > wire { continue; } let mut a = C[i]; for k in 1..=4 { let b = curve(i, k as f32 / 4.0); wire = wire.min(rod(p, a, b, 0.018)); a = b; } } near(m, (wire * 0.9, Stuff { base: 0.55, ..PLASTIC }))
    }
    fn on(i: usize, q: V) -> f32 {
        let h = S[i].1; let (x, y) = ((q.x + h.x * 0.17) / (h.x * 0.7), q.y / (h.y * 0.78)); let line = 0.9 + 0.1 * (y * 90.0).sin(); let edge = 1.0 - 0.35 * (x * x + y * y) * 0.5;
        line * edge * match S[i].4 { 1 => 0.4 + 0.75 * hash((x * 34.0).floor() as i32, (y * 26.0).floor() as i32, i as i32) + 0.25 * step(0.25, 0.0, (y - 0.3).abs()), 2 => 1.0 - 0.45 * step(0.2, 0.05, (y + 0.35).abs()), 3 => 1.0 - 0.13 * ((x + 1.0) * 3.5).floor(), 4 => 0.03 + 1.3 * step(0.09, 0.02, y.abs()) * step(1.0, 0.7, x.abs()), 5 => { let r = (x * h.x * 0.7).hypot(y * h.y * 0.78) / h.y; if r < 0.62 { 1.0 - 0.95 * step(0.03, 0.01, (r - 0.36).abs() - 0.06) } else { 0.1 } }, 6 => 0.9, _ => 0.05 }
    }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(-1.0, 1.05, 6.4); let d = ray(eye, v(0.0, 1.27, 0.1), 0.262, u, w); let back = |_: V| 0.015;
        let shade = |p: V, d: V| {
            let m = map(p).1; let glass = m.glow > 1.5; let n = norm(map, p); let key = v(-3.2, 4.4, 3.4); let ao = open(map, p, n, 0.25);
            if glass { let i = m.base as usize; let (q, _) = set(p, i); let r = bounce(d, n); let sheen = 0.5 * step(0.12, 0.02, (r.x + 0.45).abs()) * step(0.0, 0.3, r.y) + 0.06; return on(i, q) + if S[i].4 == 0 { sheen } else { 0.0 }; }
            let mut l = 0.03 + 0.42 * n.dot(key.unit()).max(0.0) * clear(map, p + n * 0.004, key, 0.1) + 0.05 * n.y.max(0.0);
            for (at, half, yaw, _, kind) in S { let power = match kind { 0 => continue, 4 => 0.1, 2 | 6 => 0.6, _ => 0.4 }; let f = v(0.0, 0.0, 1.0).ry(yaw); let c = at + f * (half.z + 0.12); let to = p - c; if to.dot(f) > -0.1 { l += power * from(p, n, c + f * 0.1) * half.x; } }
            m.base * l * (0.25 + 0.75 * ao) + 0.35 * gleam(n, d, key - p, m.gloss) * clear(map, p + n * 0.004, key, 0.1) * step(0.35, 0.5, m.base) + 0.1 * (1.0 + n.dot(d)).powi(3) * ao
        };
        match walk(map, eye, d, 14.0) { Some(t) if t < 12.0 => { let p = eye + d * t; let mut l = shade(p, d); if p.y < 0.012 { let n = v(0.0, 1.0, 0.0); let r = bounce(d, n); let seen = walk(map, p + n * 0.01, r, 5.0).map_or(0.02, |t| shade(p + r * t, r)); l = l * 0.7 + seen * 0.4; l = mix(l, back(d), step(6.4, 8.2, t)); } l } _ => back(d) }
    }
    Art::Flat(light)
}

/// A corridor that does not end. Some of its lamps are dead.
fn corridor() -> Art {
    const L: f32 = 2.4;
    fn map(p: V) -> M {
        let k = (p.z / L).round(); let z = p.z - k * L; let q = v(p.x.abs(), p.y, z); let hall = box2(p.x, p.y - 1.15, 1.0, 1.15, 0.0); let niche = block(q - v(1.0, 0.98, 0.0), v(0.13, 0.98, 0.42), 0.0); let mut d = -hall.min(niche);
        // frames of the doors, handles, a rail along the wall
        let trim = both(thick(box2(z, p.y - 0.98, 0.5, 1.06, 0.0), q.x - 1.0, 0.03, 0.008), -box2(z, p.y - 0.9, 0.42, 1.06, 0.0)); d = d.min(trim); d = d.min(rod(q, v(1.08, 0.98, 0.3), v(1.08, 0.98, 0.2), 0.018)); d = d.min(block(v(q.x - 1.0, p.y - 0.05, z), v(0.02, 0.06, 9.0), 0.005).max(0.45 - z.abs()));
        (d, CLAY)
    }
    fn alive(i: i32) -> f32 { match i { -1 | -2 | -4 | -5 | -8 | -9 | -12 => 1.0, -3 | -7 => 0.03, _ => if i < -9 { 0.8 } else { 1.0 } } }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(-0.3, 1.0, 0.1); let d = ray(eye, v(0.02, 1.12, -4.0), 0.6, u, w);
        let shade = |p: V, floor: bool| {
            let n = norm(map, p); let k = (p.z / L - 0.5).round(); let z = p.z - (k + 0.5) * L; if p.y > 2.28 && p.x.abs() < 0.46 && z.abs() < 0.72 { let a = alive(k as i32); let grid = step(0.012, 0.02, p.x.abs()) * step(0.435, 0.42, p.x.abs()) * step(0.7, 0.685, z.abs()); return a * (0.55 + 0.45 * grid) + 0.1 * grid + 0.03; }
            let mut l = 0.02; for j in -2..=2 { let i = k as i32 + j; for s in [-0.4, 0.4] { let at = v(0.0, 2.27, (i as f32 + 0.5) * L + s); let to = (p - at).unit(); l += alive(i) * 1.05 * from(p, n, at) * (0.15 + (-to.y).max(0.0)); } if n.y < -0.5 { l += alive(i) * 0.1 / (1.0 + (p.z - (i as f32 + 0.5) * L).powi(2)); } }
            let zz = p.z - (p.z / L).round() * L; let base = if floor { let c = ((p.x * 2.0).floor() + (p.z * 2.0).floor()) as i32 & 1; [0.85, 0.1][c as usize] } else if p.x.abs() > 1.05 { 0.42 } else if n.y < -0.5 { 0.6 * { let g = (p.x * 2.0 + 0.5).fract().abs().min((p.z * 2.0).rem_euclid(1.0)); 0.6 * step(0.0, 0.04, g).max(0.5) } } else if p.y < 0.95 && zz.abs() > 0.5 { 0.3 } else { 0.85 };
            base * l * (0.3 + 0.7 * open(map, p, n, 0.2))
        };
        let end = |t: f32| (-t * 0.04).exp(); match walk(map, eye, d, 60.0) { Some(t) => { let p = eye + d * t; let floor = p.y < 0.01; let mut l = shade(p, floor); if floor { let r = v(d.x, -d.y, d.z); let f = 0.16 + 0.6 * (1.0 + d.y).powi(4); if let Some(s) = walk(map, p + v(0.0, 0.01, 0.0), r, 40.0) { l = l * (1.0 - f * 0.5) + shade(p + r * s, false) * f; } } l * end(t) } None => 0.0 }
    }
    Art::Flat(light)
}

/// A door alone on a plain, open, and it is day behind it.
fn door() -> Art {
    const W: f32 = 0.47; const H: f32 = 2.06;
    fn map(p: V) -> M {
        let hole = box2(p.x, p.y - H * 0.5 + 0.5, W, H * 0.5 + 0.5, 0.0); let post = |w: f32, z: f32, half: f32| both(thick(box2(p.x, p.y - (H + w) * 0.5 + 0.25, W + w, (H + w) * 0.5 + 0.25, 0.005), z, half, 0.012), -hole); let frame = post(0.12, p.z, 0.075).min(post(0.075, p.z, 0.1)).min(block(p - v(0.0, H + 0.14, 0.0), v(W + 0.17, 0.028, 0.125), 0.01));
        // the leaf hangs on the right and stands wide open
        let q = (p - v(W, 0.0, 0.09)).ry(-1.92) + v(W, 0.0, 0.0); let mut leaf = block(q - v(0.0, H * 0.5, 0.0), v(W - 0.006, H * 0.5 - 0.012, 0.024), 0.004); let x = q.x.abs() - 0.205; let z = q.z.abs();
        for (y, h) in [(1.44, 0.44), (0.47, 0.32)] { let b = box2(x, q.y - y, 0.145, h, 0.0); leaf = cut(leaf, thick(b, z - 0.03, 0.02, 0.0)); leaf = leaf.min(thick(b + 0.04, z, 0.018, 0.006)); }
        let g = v(q.x + W - 0.075, q.y - 1.0, z); let knob = egg(g - v(0.0, 0.0, 0.085), v(0.036, 0.036, 0.026)).min(rod(g, v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.08), 0.012)).min(coin(g - v(0.0, 0.0, 0.026), 0.042, 0.006, 0.003));
        near(near((p.y, of(0.3)), (frame, of(0.7))), near((leaf, of(0.72)), (knob, CHROME)))
    }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(-2.5, 1.25, 5.3); let d = ray(eye, v(0.08, 0.98, 0.25), 0.28, u, w); let beam = v(-0.34, -0.5, 1.0).unit(); let hole = |x: f32, y: f32| box2(x, y - H * 0.5, W, H * 0.5, 0.0);
        let inside = |p: V| if p.z <= 0.0 { 0.0 } else { let s = p.z / beam.z; let q = p - beam * s; let soft = 0.012 + 0.035 * s; step(soft, -soft, hole(q.x, q.y)) };
        let night = |d: V| { let (a, b) = (d.x / -d.z * 34.0, d.y / -d.z * 34.0); let (i, j) = (a.floor(), b.floor()); let s = hash(i as i32, j as i32, 5); let r = (a - i - 0.2 - 0.6 * hash(i as i32, j as i32, 6)).hypot(b - j - 0.2 - 0.6 * hash(i as i32, j as i32, 7)); let star = if s > 0.86 { step(0.13, 0.03, r) * (0.3 + 5.0 * (s - 0.86)) } else { 0.0 }; 0.006 + star * step(0.0, 0.12, d.y) };
        let hit = walk(map, eye, d, 30.0); let gate = { let t = -eye.z / d.z; let p = eye + d * t; if hole(p.x, p.y) < 0.0 && hit.is_none_or(|h| h > t) { Some((t, p)) } else { None } };
        let mut l = if let Some((_, p)) = gate { return 1.0 - 0.1 * step(0.8, 0.0, p.y); } else if let Some(t) = hit {
            let p = eye + d * t; let m = map(p).1; let n = norm(map, p); let q = p + n * 0.004; let mut l = 0.0;
            if p.z > 0.0 { for (x, y) in [(-0.25, 0.5), (0.25, 0.5), (0.0, 1.05), (-0.25, 1.6), (0.25, 1.6)] { let at = v(x, y, 0.02); let out = (p - at).unit().z.max(0.0); if out > 0.0 { l += 0.2 * from(p, n, at) * (0.25 + out) * clear(map, q, at, 0.25); } } }
            let s = p.z / beam.z; l += 2.6 * inside(p) * n.dot(-beam).max(0.0) * clear(map, q, p - beam * (s - 0.02).max(0.03), 0.05); let moon = v(-0.8, 0.9, 0.35).unit(); l += if p.y < 0.012 { 0.06 } else { 0.16 * n.dot(moon).max(0.0) + 0.025 };
            let base = if p.y < 0.012 { let c = ((p.x * 1.6 + 0.5).floor() + (p.z * 1.6).floor()) as i32 & 1; [0.62, 0.3][c as usize] * (0.85 + 0.3 * cloud(p.x * 9.0, p.z * 9.0, 3)) } else { m.base }; let mut l = base * l * (0.3 + 0.7 * open(map, p, n, 0.12)); if m.metal > 0.5 { l += 0.7 * gleam(n, d, v(-1.0, 0.8, 0.2), 20.0) + 0.15; } if p.y < 0.012 { l = mix(l, night(v(d.x, 0.0, d.z)), step(7.0, 26.0, t)); } l
        } else { night(d) };
        // the air in front of it is lit too
        let far = hit.unwrap_or(12.0).min(12.0); let mut air = 0.0; for i in 0..36 { let t = 3.0 + (i as f32 + 0.5) * 0.12; if t > far { break; } let p = eye + d * t; if p.y > 0.0 { air += inside(p) * (-p.z * 0.75).exp(); } } l += air * 0.022; l
    }
    Art::Flat(light)
}

/// Steps with nothing under them, up to a light.
fn stairs() -> Art {
    fn at(i: f32) -> V { let a = i * 0.052; v(2.6 * (1.0 - a.cos()) , i * 0.165, -3.9 * a.sin()) }
    fn map(p: V) -> M { let mut d = 9.0f32; for i in 0..21 { let q = p - at(i as f32); if q.len() - 0.8 < d { d = d.min(block(q.ry(i as f32 * 0.036), v(0.74, 0.04, 0.15), 0.008)); } } (d, CLAY) }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(-2.3, 3.1, 3.3); let to = v(0.42, 2.72, -1.6); let d = ray(eye, to, 0.42, u, w); let high = at(20.0) + v(0.25, 2.6, -0.6); let sun = at(20.0) + v(0.25, 0.75, -0.9); let s = (sun - eye).unit(); let off = (1.0 - d.dot(s)).max(0.0).sqrt() * 1.4142; let sky = |off: f32| step(0.152, 0.146, off) + 0.3 * (-(off - 0.146).max(0.0) * 13.0).exp() * step(0.6, 0.2, off) + 0.006;
        match walk(map, eye, d, 14.0) { Some(t) => { let p = eye + d * t; let n = norm(map, p); let l = (high - p).unit(); let q = (sun - p).len(); let lamp = n.dot(l).max(0.0) * clear(map, p + n * 0.004, high, 0.025); 0.012 + 2.9 * lamp / (0.6 + q * 0.42) + 0.05 * n.z.max(0.0) + 0.4 * gleam(n, d, l, 14.0) + 0.05 * (1.0 + n.dot(d)).powi(2) } None => sky(off) }
    }
    Art::Flat(light)
}

/// A machine that sells drinks, alone at night.
fn vending() -> Art {
    const W: f32 = 0.5; const H: f32 = 0.92; const D: f32 = 0.38;
    fn map(p: V) -> M {
        let q = p - v(0.0, H + 0.05, 0.0); let far = block(q, v(W + 0.02, H + 0.06, D + 0.04), 0.0); let ground = (p.y, of(0.22)); if far > 0.3 { return near(ground, (far, CLAY)); }
        let win = q - v(-0.085, 0.24, D); let mut body = block(q, v(W, H, D), 0.025); body = cut(body, block(win, v(0.365, 0.5, 0.3), 0.012)); body = body.min(thick((box2(win.x, win.y, 0.378, 0.513, 0.02)).abs() - 0.012, win.z, 0.014, 0.006));
        // the flap below, and what stands on the right: a small screen, slots, keys
        body = cut_soft(body, block(q - v(-0.085, -0.6, D), v(0.3, 0.105, 0.06), 0.015), 0.01); let flap = block((q - v(-0.085, -0.58, D - 0.03)).rx(-0.2), v(0.285, 0.085, 0.008), 0.004); let side = q - v(0.39, 0.0, D); body = cut(body, block(side - v(0.0, 0.02, 0.0), v(0.05, 0.008, 0.03), 0.002)); body = cut(body, block(side - v(0.0, -0.18, 0.0), v(0.035, 0.05, 0.03), 0.01));
        let kx = side.x - (side.x / 0.04).round().clamp(-1.0, 1.0) * 0.04; let ky = side.y - 0.22 - ((side.y - 0.22) / 0.045).round().clamp(-2.0, 1.0) * 0.045; let keys = block(v(kx, ky, side.z), v(0.014, 0.015, 0.012), 0.004); let small = block(side - v(0.0, 0.42, 0.0), v(0.055, 0.045, 0.004), 0.002); let top = block(q - v(0.0, 0.83, D), v(W - 0.05, 0.05, 0.006), 0.004); let feet = block(v(p.x.abs() - 0.42, p.y - 0.03, p.z.abs() - 0.3), v(0.04, 0.03, 0.04), 0.005);
        // cans and bottles, by row and column
        let r = win - v(0.0, 0.0, -0.15); let row = (r.y / 0.325).round().clamp(-1.0, 1.0); let col = ((r.x - 0.0605) / 0.121).round().clamp(-3.0, 2.0); let c = v(r.x - 0.0605 - col * 0.121, r.y - row * 0.325 + 0.118, r.z); let tall = row > 0.5 || (row < 0.5 && row > -0.5 && col < -0.5); let round = c.x.hypot(c.z);
        let can = if tall { thick(round - 0.036, c.y - 0.075, 0.075, 0.015).min(cone(c, v(0.0, 0.15, 0.0), v(0.0, 0.2, 0.0), 0.028, 0.013)).min(thick(round - 0.016, c.y - 0.212, 0.012, 0.003)) } else { thick(round - 0.041, c.y - 0.065, 0.065, 0.012) }; let shelf = block(v(r.x, r.y - row * 0.325 + 0.135, r.z + 0.02), v(0.36, 0.014, 0.12), 0.003); let tag = block(v(c.x, r.y - row * 0.325 + 0.135, r.z - 0.105), v(0.036, 0.012, 0.006), 0.002);
        let dark = 0.05 + 0.4 * hash(col as i32 / 2, row as i32, 41); let mut m = near(ground, (body, Stuff { base: 0.4, gloss: 50.0, ..PLASTIC })); m = near(m, near((can, Stuff { base: dark, gloss: 30.0, ..CLAY }), (shelf, of(0.5)))); m = near(m, near((tag, LAMP), (keys, Stuff { base: 0.9, ..PLASTIC }))); m = near(m, near((small, Stuff { base: 0.75, ..LAMP }), (top, LAMP))); near(m, near((flap, BLACK), (feet, BLACK)))
    }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(2.35, 1.0, 5.0); let d = ray(eye, v(0.0, 0.88, 0.1), 0.23, u, w); let back = |_: V| 0.008;
        let shade = |p: V, d: V| {
            let m = map(p).1; if m.glow >= 1.0 { return m.base; } let n = norm(map, p); let q = p - v(0.0, H + 0.05, 0.0); let win = q - v(-0.085, 0.24, D); let within = win.x.abs() < 0.37 && win.y.abs() < 0.505 && win.z < -0.002 && win.z > -0.31; let e = p + n * 0.004;
            if within { if win.z < -0.29 { return 0.97; } let tube = v(-0.085, H + 0.05 + 0.72, D - 0.03); let l = 0.3 + 0.35 * n.z.max(0.0) + 0.25 * from(p, n, tube); return m.base * l * (0.4 + 0.6 * open(map, p, n, 0.08)) + 0.4 * gleam(n, d, v(-0.3, 0.6, 1.0), 25.0) * step(0.0, 0.05, win.z + 0.2) + 0.03; }
            let mut l = 0.02; if p.z > D - 0.03 { for (x, y, k) in [(-0.3, 1.45, 1.0), (0.1, 1.45, 1.0), (-0.3, 1.0, 1.0), (0.1, 1.0, 1.0), (0.0, 1.8, 0.7)] { let at = v(x, y, D + 0.03); l += k * 3.2 * from(p, n, at) * (p - at).unit().z.max(0.0) * clear(map, e, at + v(0.0, 0.0, 0.04), 0.3); } } if n.z > 0.5 && p.y > 0.05 { l += 0.62; }
            let moon = v(0.9, 0.8, -0.1); l += 0.13 * n.dot(moon.unit()).max(0.0); m.base * l * (0.3 + 0.7 * open(map, p, n, 0.15)) + 0.3 * (1.0 + n.dot(d)).powi(3) * step(0.0, 0.1, p.y) + 0.25 * gleam(n, d, moon, 40.0) * step(0.3, 0.4, m.base)
        };
        match walk(map, eye, d, 20.0) { Some(t) => { let p = eye + d * t; let mut l = shade(p, d); if p.y < 0.012 { l *= 0.75 + 0.5 * cloud(p.x * 22.0, p.z * 22.0, 3); let wet = step(0.42, 0.56, cloud(p.x * 1.7 + 3.0, p.z * 1.7 + 8.0, 3)); let n = v((cloud(p.x * 14.0, p.z * 14.0, 2) - 0.5) * 0.05 * (1.5 - wet), 1.0, (cloud(p.x * 14.0 + 40.0, p.z * 14.0, 2) - 0.5) * 0.05 * (1.5 - wet)).unit(); let r = bounce(d, n); let seen = walk(map, p + v(0.0, 0.01, 0.0), r, 6.0).map_or(back(r), |t| shade(p + r * t, r)); l = l * mix(1.0, 0.5, wet) + seen * mix(0.14, 0.62, wet); l = mix(l, back(d), step(8.0, 17.0, t)); } l } None => back(d) }
    }
    Art::Flat(light)
}

/// A street lamp in the fog, and a bench nobody sits on.
fn lamp() -> Art {
    const TOP: V = v(-0.25, 4.12, 0.0);
    fn map(p: V) -> M {
        let pole = cone(p, v(1.05, 0.0, 0.0), v(1.05, 3.6, 0.0), 0.075, 0.05).min(thick((p.x - 1.05).hypot(p.z) - 0.13, p.y - 0.2, 0.22, 0.03)); let a = p - v(0.45, 3.6, 0.0); let bow = if a.y > 0.0 && a.x > 0.0 { ring(a, 0.6, 0.04) } else { 9.0 }; let arm = rod(p, v(0.45, 4.2, 0.0), v(0.0, 4.2, 0.0), 0.04); let h = p - TOP; let head = cut(egg(h - v(0.0, 0.05, 0.0), v(0.5, 0.16, 0.2)), h.y + 0.02); let glass = egg(h - v(-0.04, 0.0, 0.0), v(0.34, 0.1, 0.14));
        let b = p - v(-0.42, 0.0, 0.1); let seat = block(v(b.x, b.y - 0.45, (b.z + 0.1).abs() - 0.1), v(0.78, 0.022, 0.075), 0.01).min(block(v(b.x, (b.y - 0.75).abs() - 0.1, b.z + 0.27 + (b.y - 0.75) * 0.2), v(0.78, 0.07, 0.018), 0.01)); let leg = v(b.x.abs() - 0.6, b.y, b.z); let legs = rod(leg, v(0.0, 0.0, 0.06), v(0.0, 0.45, 0.04), 0.024).min(rod(leg, v(0.0, 0.0, -0.3), v(0.0, 0.95, -0.34), 0.024)).min(rod(leg, v(0.0, 0.42, 0.06), v(0.0, 0.42, -0.3), 0.024));
        near(near((p.y, of(0.35)), (pole.min(bow).min(arm).min(head), of(0.12))), near((glass, LAMP), (seat.min(legs), of(0.12))))
    }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(-2.6, 1.0, 9.0); let d = ray(eye, v(-0.02, 2.12, 0.0), 0.255, u, w); let hit = walk(map, eye, d, 26.0); let mut l = 0.02;
        if let Some(t) = hit { let p = eye + d * t; let m = map(p).1; if m.glow >= 1.0 { return 1.0; } let n = norm(map, p); let e = TOP - v(0.0, 0.12, 0.0); let c = (e - p).unit().y; l = m.base * 5.0 * from(p, n, e) * step(0.62, 0.86, c) * clear(map, p + n * 0.006, e, 0.05); if p.y < 0.01 { l *= 0.7 + 0.6 * cloud(p.x * 12.0, p.z * 12.0, 3); } l *= (-(t - 9.0).max(0.0) * 0.2).exp(); }
        let far = hit.unwrap_or(15.0).min(15.0); let mut fog = 0.0; for i in 0..60 { let t = 6.2 + (i as f32 + 0.5) * 0.11; if t > far { break; } let p = eye + d * t; let low = step(0.95, 2.4, p.y); let share = if p.z > -0.12 { low } else { 2.0 - low }; let q = p - TOP + v(0.0, 0.05, 0.0); let r = q.len(); let c = -q.y / r.max(0.01); let thickness = 0.45 + 1.1 * cloud(p.x * 0.9 + p.z * 0.6 + 7.0, p.y * 1.1 - p.z * 0.3, 4); fog += (0.62 * step(0.7, 0.9, c) / (r * 1.2 + 0.25) + 0.04 / (r * r + 0.05)) * thickness * share; } l + fog * 0.115 + 0.012
    }
    Art::Flat(light)
}

/// A road through trees, as far as the headlights go.
fn road() -> Art {
    fn bend(z: f32) -> f32 { let k = (-z - 4.0).max(0.0); 0.011 * k * k }
    fn map(p: V) -> M {
        let x = p.x - bend(p.z); let mut m = (p.y + 0.12 * step(1.9, 3.4, x.abs()) - 0.1 * step(2.6, 5.0, x.abs()) , of(0.2));
        for (side, gap) in [(-1.0f32, 1.9f32), (1.0, 2.2)] { for row in 0..2 { let g = gap * (1.0 + row as f32 * 0.25); let i = (p.z / g).round(); let s = (side as i32) * 3 + row * 11; let (a, b, c) = (hash(i as i32, s, 1), hash(i as i32, s, 2), hash(i as i32, s, 3)); let q = v(x - side * (2.75 + row as f32 * 1.3 + a * 0.8), p.y, p.z - i * g - (b - 0.5) * g * 0.4); let r = 0.11 + 0.1 * c; let lean = (a - 0.5) * 0.12; let t = cone(q, v(0.0, -0.2, 0.0), v(lean * 5.0, 6.0, 0.0), r, r * 0.45); let mut wood = t; if t < 1.0 { let flip = if b > 0.5 { 1.0 } else { -1.0 }; for (h, l) in [(1.7 + c, 0.9), (2.5 + a, -0.8), (3.2 + b, 0.7)] { let o = v(lean * h * 0.83, h, 0.0); wood = wood.min(cone(q, o, o + v(l * flip, 0.75, 0.25 * flip), r * 0.36, 0.012)); } } m = near(m, (wood * 0.8, of(0.8))); } } m
    }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(0.55, 1.15, 0.0); let d = ray(eye, v(0.42, 1.18, -6.0), 0.5, u, w); let Some(t) = walk(map, eye, d, 46.0) else { return 0.01 }; let p = eye + d * t; let n = norm(map, p); let x = p.x - bend(p.z); let ground = p.y < 0.2 && map(p).1.base < 0.5;
        let base = if ground { if x.abs() < 1.95 { let line = step(0.075, 0.055, x.abs()) * step(0.05, 0.0, (p.z.rem_euclid(2.6) - 0.9).abs() - 0.85); let side = step(0.05, 0.03, (x.abs() - 1.72).abs()); let worn = 0.55 + 0.6 * cloud(p.x * 9.0, p.z * 9.0, 3); mix(0.045 + 0.06 * cloud(p.x * 30.0, p.z * 30.0, 2), 1.7, line.max(side) * worn.min(1.0)) } else { 0.08 + 0.45 * cloud(x * 14.0, p.z * 5.0, 3).powi(2) } } else { let ring = cloud(p.y * 7.0, (p.x * 3.0).floor() + p.z.floor(), 2); 0.95 - 0.7 * step(0.6, 0.72, ring) };
        // two lamps low at the front, and the light they throw is a cone
        let mut l = 0.0; for s in [-0.6, 0.6] { let at = v(0.55 + s, 0.75, 0.5); let q = p - at; let r = q.len(); let k = q * (1.0 / r); let cone = step(0.8, 0.985, k.dot(v(0.0, -0.03, -1.0).unit())); let face = if ground { 0.5 + 0.5 * n.dot(-k).max(0.0) } else { n.dot(-k).max(0.0) }; l += cone * face * 9.0 / (6.0 + r * r * 0.55); }
        base * l * 3.0 + 0.01
    }
    Art::Flat(light)
}

/// How light bends on its way through water: bright threads with calm between them.
fn threads(x: f32, y: f32) -> f32 { let (x, y) = (x + 0.35 * (y * 1.7 + 1.0).sin() + 0.12 * (y * 5.1).sin(), y + 0.35 * (x * 1.9).sin() + 0.12 * (x * 4.7 + 2.0).sin()); let (i, j) = (x.floor() as i32, y.floor() as i32); let (mut a, mut b) = (9.0f32, 9.0f32); for dy in -1..=1 { for dx in -1..=1 { let (cx, cy) = (i + dx, j + dy); let r = (cx as f32 + 0.1 + 0.8 * hash(cx, cy, 71) - x).hypot(cy as f32 + 0.1 + 0.8 * hash(cx, cy, 72) - y); if r < a { b = a; a = r; } else if r < b { b = r; } } } let e = b - a; step(0.2, 0.0, e).powi(2) + 0.35 * step(0.55, 0.0, e) }
/// A tiled pool with a ladder, and the light of the water on its walls.
fn pool() -> Art {
    const WATER: f32 = -0.95;
    fn ladder(p: V) -> f32 { let q = v(p.x.abs() - 0.3, p.y, p.z); let bow = if q.y > 0.42 { ring(v(q.z + 0.1, q.y - 0.42, q.x), 0.26, 0.032) } else { 9.0 }; let front = rod(q, v(0.0, 0.42, 0.16), v(0.0, -2.2, 0.16), 0.032); let back = rod(q, v(0.0, 0.42, -0.36), v(0.0, 0.0, -0.36), 0.032).min(thick(q.x.hypot(q.z + 0.36) - 0.07, q.y, 0.015, 0.006)); let y = p.y + 0.18; let k = (y / 0.36).round().clamp(-6.0, 0.0); let rung = block(v(p.x, y - k * 0.36, p.z - 0.16), v(0.3, 0.018, 0.055), 0.012); bow.min(front).min(back).min(rung) }
    fn map(p: V) -> M { let deck = both(p.y, p.z); let left = both(p.y, p.x + 1.55); let floor = p.y + 2.1; let lip = block(v(0.0, p.y + 0.02, p.z), v(1.0, 0.035, 0.03), 0.02).max(-1.6 - p.x); near((deck.min(left).min(floor).min(lip), of(0.85)), (ladder(p), CHROME)) }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(1.6, 0.85, 2.9); let d = ray(eye, v(-0.08, -0.2, 0.1), 0.35, u, w);
        fn tile(a: f32, b: f32) -> f32 { let (x, y) = ((a / 0.17).rem_euclid(1.0) - 0.5, (b / 0.17).rem_euclid(1.0) - 0.5); let i = hash((a / 0.17).floor() as i32, (b / 0.17).floor() as i32, 81); step(0.485, 0.44, x.abs().max(y.abs())) * (0.86 + 0.14 * i) + 0.12 }
        fn skin(p: V, n: V) -> f32 { let under = p.y < WATER; let (a, b) = if n.y.abs() > 0.6 { (p.x, p.z) } else if n.z.abs() > 0.6 { (p.x, p.y) } else { (p.z, p.y) }; let t = tile(a, b); if n.y > 0.6 && p.y > -0.1 { return 0.13 * t + 0.02; } let band = p.y > -0.2 && p.y < -0.03 && n.y < 0.5; let c = threads(a * 1.7 + p.z * 0.4, b * 1.7 + p.x * 0.3); let l = if under { 0.12 + 0.8 * c } else { 0.13 + 0.75 * c * step(0.1, -0.7, p.y) }; l * t * if band { 0.22 } else { 0.95 } }
        fn seen(p: V, d: V) -> f32 { let (_, m) = map(p); let n = norm(map, p); if m.metal > 0.5 { let r = bounce(d, n); let up = r.y; let mut l = if up > 0.0 { mix(0.45, 1.0, step(0.1, 0.6, up)) } else { mix(0.8, 0.25, step(0.0, -0.8, up)) }; l += 0.8 * step(0.1, 0.03, (r.x - 0.5).abs()) * step(-0.2, 0.4, up); return l; } skin(p, n) * (0.35 + 0.65 * open(map, p, n, 0.22)) * mix(0.55, 1.0, clear(|q| (ladder(q), CHROME), p + n * 0.01, p + v(0.5, 0.9, 1.6), 0.12)) }
        let t = walk(map, eye, d, 14.0); let sink = if d.y < 0.0 { (WATER - eye.y) / d.y } else { 99.0 }; if t.is_none_or(|t| t > sink) && sink < 14.0 { let p = eye + d * sink; if p.z > 0.0 && p.x > -1.55 { let (sx, sz) = ((p.x * 5.0 + (p.z * 3.0).sin()).cos() * 0.035 + (p.z * 9.0 + p.x * 4.0).sin() * 0.018, (p.z * 6.0 + (p.x * 3.5).sin()).cos() * 0.035); let n = v(sx, 1.0, sz).unit(); let r = bounce(d, n); let up = walk(map, p + v(0.0, 0.01, 0.0), r, 8.0).map_or(0.05, |t| seen(p + r * t, r)); let f = 0.06 + 0.94 * (1.0 + d.dot(n)).clamp(0.0, 1.0).powi(4); let k = (d + n * -0.28).unit(); let down = walk(map, p - v(0.0, 0.01, 0.0), k, 6.0).map_or(0.1, |t| seen(p + k * t, k) * (-t * 0.35).exp()); return down * (1.0 - f) * 0.85 + up * f + 0.5 * step(0.985, 0.998, n.dot((v(-0.2, 0.9, -0.6).unit() - d).unit())); } }
        match t { Some(t) => seen(eye + d * t, d), None => 0.008 }
    }
    Art::Flat(light)
}

/// A phone box, lit from inside, its receiver off the hook.
fn booth() -> Art {
    const W: f32 = 0.46;
    fn shell(p: V) -> f32 {
        let h = 2.2; let q = if p.x.abs() > p.z.abs() { v(p.z, p.y, p.x.abs()) } else { v(p.x, p.y, p.z.abs()) }; let far = block(p - v(0.0, 1.25, 0.0), v(W + 0.05, 1.27, W + 0.05), 0.0); if far > 0.25 { return far; }
        let post = block(v(q.x.abs() - W + 0.045, p.y - h * 0.5, q.z - W + 0.045), v(0.055, h * 0.5, 0.055), 0.01); let foot = block(v(q.x, p.y - 0.16, q.z - W + 0.03), v(W, 0.16, 0.03), 0.008).min(block(p - v(0.0, 0.03, 0.0), v(W + 0.04, 0.035, W + 0.04), 0.01)); let head = block(v(q.x, p.y - 2.1, q.z - W + 0.03), v(W, 0.12, 0.04), 0.01); let r = p.y - 0.32 - 0.2075; let k = (r / 0.2075).round().clamp(0.0, 6.0); let bar = block(v(q.x, r - k * 0.2075, q.z - W + 0.03), v(W, 0.016, 0.016), 0.003); let up = block(v(q.x.abs() - 0.255, p.y - 1.15, q.z - W + 0.03), v(0.015, 0.86, 0.016), 0.003);
        let lid = block(p - v(0.0, 2.24, 0.0), v(W + 0.045, 0.035, W + 0.045), 0.012); let dome = both(both(ball(v(q.x, p.y - 1.75, 0.0), 0.72), q.z - W + 0.02), 2.24 - p.y).max(both(ball(v(0.0, p.y - 1.75, q.z), 0.72), q.x.abs() - W + 0.02)); post.min(foot).min(head).min(bar).min(up).min(lid).min(dome)
    }
    fn map(p: V) -> M {
        let mut m = near((p.y, of(0.3)), (shell(p), Stuff { base: 0.32, gloss: 40.0, ..PLASTIC })); if p.x.abs() < W && p.z.abs() < W { let back = block(p - v(0.0, 1.05, -W + 0.03), v(W - 0.05, 1.0, 0.01), 0.002).min(block(p - v(-W + 0.03, 1.05, 0.0), v(0.01, 1.0, W - 0.05), 0.002)); m = near(m, (back, of(0.95))); let q = p - v(0.05, 1.32, -W + 0.12); let phone = block(q, v(0.16, 0.24, 0.08), 0.03); let dial = coin(q - v(0.03, 0.04, 0.09), 0.07, 0.014, 0.005); let slot = block(q - v(0.05, 0.17, 0.08), v(0.05, 0.02, 0.012), 0.004); let c = v(q.x + 0.13, q.y + 0.2, q.z - 0.05); let cord = v(c.x + 0.03 * (c.y * 5.0).sin(), 0.0, c.z).len().max(c.y.abs() - 0.28) * 0.7 - 0.01; let r = (q - v(-0.15, -0.58, 0.05)).rz(0.25); let ear = rod(r, v(0.0, 0.1, 0.0), v(0.0, -0.1, 0.0), 0.022).min(ball(r - v(0.02, 0.12, 0.0), 0.045)).min(ball(r - v(0.02, -0.12, 0.0), 0.045)); let shelf = block(p - v(0.0, 0.9, -W + 0.14), v(0.3, 0.014, 0.1), 0.004); m = near(m, near((phone.min(shelf).min(ear), Stuff { base: 0.08, ..PLASTIC }), near((dial.min(slot), of(0.7)), (cord, of(0.1))))); let tube = block(p - v(0.0, 2.02, 0.0), v(0.2, 0.02, 0.2), 0.01); m = near(m, (tube, LAMP)); } m
    }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(2.0, 0.62, 5.4); let d = ray(eye, v(0.0, 1.2, 0.0), 0.262, u, w); let hit = walk(map, eye, d, 24.0); let bulb = v(0.0, 1.95, 0.0); let sky = 0.008;
        let mut l = match hit { Some(t) => { let p = eye + d * t; let m = map(p).1; if m.glow >= 1.0 { 1.0 } else { let n = norm(map, p); let e = p + n * 0.004; let ground = p.y < 0.012; let mut l = 0.9 * from(p, n, bulb) * clear(|q| (shell(q), CLAY), e, bulb, 0.03); if p.x.abs() < W && p.z.abs() < W { l += 0.62 * open(map, p, n, 0.1); } let moon = v(-0.7, 0.8, 1.0); let mut o = l * m.base; if ground { o = o * 15.0 * (0.7 + 0.6 * cloud(p.x * 16.0, p.z * 16.0, 3)) + 0.02; o = mix(o, sky, step(6.0, 12.0, t)); } else { o += m.base * 0.45 * n.dot(moon.unit()).max(0.0) + 0.25 * gleam(n, d, moon, 30.0) * m.base + 0.02; } o } } None => sky };
        // the panes are a little milky, so the light stands in them
        let far = hit.unwrap_or(20.0); let mut milk = 0.0; for i in 0..40 { let t = 4.8 + (i as f32 + 0.5) * 0.045; if t > far { break; } let p = eye + d * t; if p.x.abs() < W - 0.03 && p.z.abs() < W - 0.03 && p.y > 0.3 && p.y < 2.0 { milk += 0.045 * (0.5 + 0.35 * p.y); } } l += milk * 0.3; l
    }
    Art::Flat(light)
}

/// Rain on a window, and the lights of a city behind it.
fn window() -> Art {
    fn frame(p: V) -> M {
        let (w, h) = (0.8, 1.02); let y = p.y; let hole = box2(p.x, y, w, h, 0.0); let outer = both(thick(box2(p.x, y, w + 0.13, h + 0.13, 0.01), p.z, 0.07, 0.015), -hole); let inner = both(thick(box2(p.x, y, w + 0.02, h + 0.02, 0.0), p.z + 0.01, 0.035, 0.01), -box2(p.x, y, w - 0.05, h - 0.05, 0.0)); let cross = block(v(p.x, y, p.z + 0.01), v(0.028, h, 0.03), 0.01).min(block(v(p.x, y - 0.22, p.z + 0.01), v(w, 0.028, 0.03), 0.01)); let sill = block(p - v(0.0, -h - 0.1, 0.16), v(w + 0.24, 0.035, 0.24), 0.012); let c = p - v(0.42, -h - 0.065, 0.15); let cup = cut(thick(c.x.hypot(c.z) - 0.125, c.y - 0.14, 0.14, 0.012), thick(c.x.hypot(c.z) - 0.108, c.y - 0.2, 0.17, 0.0)).min(ring(v(c.x - 0.14, c.y - 0.15, c.z), 0.075, 0.02));
        near((outer.min(inner).min(cross).min(sill), of(0.36)), (cup, of(0.4)))
    }
    /// The city: lamps so far out of focus that they are discs.
    fn city(x: f32, y: f32) -> f32 {
        let roof = 0.25 + 0.5 * hash((x / 0.34).floor() as i32, 7, 91) - 0.35 * step(0.0, 1.6, x.abs()); let mut l = mix(0.02, 0.13 * step(1.9, 0.0, y), step(-0.03, 0.03, y - roof)); for (k, size) in [(0, 0.46f32)] { let (gx, gy) = (x / size, y / size); let (i, j) = (gx.floor() as i32, gy.floor() as i32); for dy in -1..=1 { for dx in -1..=1 { let (a, b) = (i + dx, j + dy); let on = hash(a, b, 90 + k); let py = (b as f32 + 0.5) * size; if on > mix(0.0, 0.9, step(0.62, 0.3, py)) { continue; } let (cx, cy) = (a as f32 + 0.3 + 0.4 * hash(a, b, 92 + k), b as f32 + 0.3 + 0.4 * hash(a, b, 94 + k)); let r = (0.3 + 0.2 * hash(a, b, 96 + k)) * size; let q = (gx - cx).hypot(gy - cy) * size; let power = 0.42 + 0.8 * hash(a, b, 98 + k).powi(2); l += power * step(r, r - 0.025, q) * (0.75 + 0.35 * step(r - 0.07, r - 0.02, q)); } } } l
    }
    fn light(u: f32, w: f32) -> f32 {
        let eye = v(-1.15, -0.45, 4.3); let d = ray(eye, v(0.0, -0.08, 0.0), 0.29, u, w); let glass = -(eye.z + 0.02) / d.z; let p = eye + d * glass;
        if let Some(t) = walk(frame, eye, d, 9.0) { let q = eye + d * t; let n = norm(frame, q); let room = 0.3 * n.dot(v(-0.8, 0.5, 0.55).unit()).max(0.0); let out = if q.z < 0.4 { 0.5 * city(q.x * 1.2 + n.x * 0.3, q.y + 0.2) * (n.z.abs() < 0.8) as i32 as f32 } else { 0.0 }; if t < glass + 0.6 { return (0.012 + frame(q).1.base * (room + out * 1.6)) * (0.4 + 0.6 * open(frame, q, n, 0.12)); } }
        if p.x.abs() > 0.93 || p.y.abs() > 1.15 { return 0.008; }
        // drops: small ones that hold, large ones that ran and left a trail
        let (mut nx, mut ny, mut wet) = (0.0, 0.0, 0.0f32); for (k, s) in [(0, 0.15f32), (1, 0.085), (2, 0.11)] { let (gx, gy) = (p.x / s, p.y / s + k as f32 * 0.37); let (i, j) = (gx.floor(), gy.floor()); let (a, b) = (i as i32, j as i32); if hash(a, b, 110 + k) > [0.24, 0.16, 0.2][k as usize] { continue; } let r = 0.08 + 0.26 * hash(a, b, 111 + k); let (x, y) = (gx - i - 0.5 - (0.5 - r) * 1.2 * (hash(a, b, 112 + k) - 0.5), gy - j - 0.5 - (0.5 - r) * 1.2 * (hash(a, b, 113 + k) - 0.5)); let q = x.hypot(y * if y > 0.0 { 0.8 } else { 1.05 }) / r; if q < 1.0 { let h = (1.0 - q * q).sqrt(); nx = x / r; ny = y / r; wet = 1.0f32.min(h * 3.0); } }
        let (gx, s) = (p.x / 0.23, 0.23); let i = gx.floor(); let a = i as i32; if hash(a, 0, 120) < 0.6 { let cx = 0.5 + 0.3 * (hash(a, 1, 120) - 0.5); let y0 = -0.8 + 1.4 * hash(a, 2, 120); let x = (gx - i - cx) * s + 0.012 * (p.y * 9.0 + a as f32).sin(); let y = p.y - y0; if y > 0.0 { let thin = 0.02 * (1.0 - y * 0.5).max(0.2); let bead = 0.75 + 0.25 * (y * 60.0).sin(); if x.abs() < thin * bead { nx = x / thin * 0.9; ny = 0.0; wet = 0.9; } } let q = (x / 0.042).hypot(y / if y > 0.0 { 0.075 } else { 0.05 }); if q < 1.0 { nx = x / 0.042; ny = y / 0.06; wet = 1.0; } }
        let (cx, cy) = (p.x * 0.8 + d.x * 2.0, p.y * 0.8 + d.y * 2.0); let plain = city(cx, cy); if wet <= 0.0 { return plain; } let bent = city(cx - nx * 1.3, cy - ny * 1.3); let rim = nx.hypot(ny).min(1.0); let l = bent * 1.15 * (1.0 - 0.75 * rim.powi(5)) + 0.65 * step(0.3, 0.1, (nx + 0.35).hypot(ny - 0.4)) + 0.12 * step(0.5, -0.8, ny); mix(plain, l, wet)
    }
    Art::Flat(light)
}
