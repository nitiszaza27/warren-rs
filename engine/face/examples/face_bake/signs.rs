//! Things that were on old screens, given a body: pointers, the waiting glass, windows, a folder, and what was drawn in squares built out of cubes.
use super::kit::*;

pub const ALL: &[(&str, fn() -> Art)] = &[("cursor", cursor), ("pointer", pointer), ("hourglass", hourglass), ("folder", folder), ("errors", window), ("smile", smile), ("pixelheart", pixelheart), ("pc", pc), ("play", play), ("pixelghost", pixelghost)];

/// What a drawing in squares says of the square (i, j), counted from its upper left corner.
fn sign(rows: &[&str], i: i32, j: i32) -> u8 { if i < 0 || j < 0 { return b'.'; } rows.get(j as usize).and_then(|r| r.as_bytes().get(i as usize)).copied().unwrap_or(b'.') }
/// A drawing in squares, each a row of cubes going back: `deep` says how many stand before and behind the middle one (below 0: none). Which square is nearest comes with it.
fn cubes(p: V, rows: &[&str], c: f32, round: f32, deep: impl Fn(u8, i32, i32) -> i32) -> (f32, u8, i32, i32) {
    let (w, h) = (rows[0].len() as f32, rows.len() as f32); let far = block(p, v(w * c * 0.5, h * c * 0.5, c * 3.5), 0.0); if far > c { return (far, b'.', 0, 0); }
    let (x, y) = (p.x / c + w * 0.5 - 0.5, h * 0.5 - 0.5 - p.y / c); let (i, j) = (x.round() as i32, y.round() as i32); let mut best = (c, b'.', i, j); let half = v(c * 0.494, c * 0.494, c * 0.494);
    for b in j - 1..=j + 1 { for a in i - 1..=i + 1 { let s = sign(rows, a, b); if s == b'.' { continue; } let k = deep(s, a, b); if k < 0 { continue; } let z = p.z - (p.z / c).round().clamp(-k as f32, k as f32) * c; let d = block(v((x - a as f32) * c, (y - b as f32) * c, z), half, round); if d < best.0 { best = (d, s, a, b); } } }
    best
}

/// The arrow everybody has moved, thick as a tile, and its shadow on the wall.
fn cursor() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = p.ry(0.55).rx(-0.2); let wall = p.z + 0.62; let q = p.rz(0.06); let (x, y) = (q.x + 0.42, q.y - 0.98);
        const ARROW: [[f32; 2]; 7] = [[0.0, 0.0], [0.0, -1.72], [0.39, -1.35], [0.67, -2.0], [0.99, -1.86], [0.71, -1.22], [1.24, -1.22]];
        let room = block(q, v(0.9, 1.15, 0.3), 0.0); let shade = Stuff { base: 0.5 * (-(p.x * p.x + p.y * p.y) * 0.2).exp(), gloss: 6.0, ..CLAY }; if room > 0.3 { return near((room, BLACK), (wall, shade)); }
        let d = poly2(x, y, &ARROW); let edge = thick(d - 0.03, q.z, 0.2, 0.035); let face = thick(d + 0.075, q.z - 0.1, 0.15, 0.04);
        near(near((edge, Stuff { base: 0.05, metal: 0.22, gloss: 90.0, glow: 0.0 }), (face, Stuff { base: 0.97, metal: 0.04, gloss: 60.0, glow: 0.0 })), (wall, shade))
    }
    Art::Solid(Room { eye: v(0.0, 0.0, 4.8), wide: 0.29, sun: v(-0.75, 0.75, 1.0), fill: 0.3, ..room(map) })
}

const HAND: [&str; 18] = [
    ".....##..........",
    "....#oo#.........",
    "....#oo#.........",
    "....#oo#.........",
    "....#oo###.......",
    "....#oo#oo###....",
    "....#oo#oo#oo##..",
    ".##.#oo#oo#oo#o#.",
    "#oo##oo#oo#oo#oo#",
    "#ooo#oooooooooo##",
    ".#oo#ooooooooooo#",
    "..#ooooooooooooo#",
    "..#ooooooooooooo#",
    "...#oooooooooooo#",
    "...#ooooooooooo#.",
    "....#oooooooooo#.",
    "....#oooooooooo#.",
    "....############."];
/// The hand that comes when something can be pressed.
fn pointer() -> Art {
    fn map(p: V) -> (f32, Stuff) { let q = p.ry(-0.5).rx(0.16).rz(-0.1); let (d, s, ..) = cubes(q, &HAND, 0.112, 0.014, |s, _, _| if s == b'o' { 2 } else { 1 }); (d, if s == b'#' { BLACK } else { Stuff { base: 0.95, metal: 0.03, gloss: 40.0, glow: 0.0 } }) }
    Art::Solid(Room { eye: v(0.0, 0.1, 4.8), wide: 0.28, sun: v(0.4, 0.7, 1.0), fill: 0.25, rim: 0.3, back: |u, w| 0.03 + 0.85 * (-(u * u + w * w) * 1.25).exp(), ..room(map) })
}

/// How far from the glass of the hourglass: two bulbs with a neck.
fn bulbs(q: V, less: f32) -> f32 { let y = q.y.abs(); let r = q.x.hypot(q.z); let a = v(r, y - 0.44, 0.0); melt(egg(a, v(0.5, 0.45, 0.5)), rod(v(r, q.y, 0.0), v(0.0, -0.2, 0.0), v(0.0, 0.2, 0.0), 0.055), 0.16) + less }
/// How the waiting glass stands.
fn stands(p: V) -> V { p.rz(0.17).rx(-0.24) * 1.07 }
/// Its two lids and three posts.
fn frame(q: V) -> f32 {
    let y = q.y.abs(); let drum = |r: f32, at: f32, half: f32, round: f32| coin(v(q.x, q.z, y - at), r, half, round); let lid = drum(0.66, 0.99, 0.055, 0.03).min(drum(0.56, 0.9, 0.05, 0.025)).min(drum(0.5, 1.07, 0.04, 0.03));
    let turn = std::f32::consts::TAU / 3.0; let a = q.z.atan2(q.x) + turn * 0.75; let a = a - (a / turn).round() * turn; let r = q.x.hypot(q.z); let post = v(r * a.cos() - 0.56, q.y, r * a.sin());
    let pole = rod(post, v(0.0, -0.9, 0.0), v(0.0, 0.9, 0.0), 0.034 + 0.012 * (1.0 - (q.y * 2.4).abs()).max(0.0)); let knot = egg(v(post.x, y - 0.0, post.z), v(0.075, 0.05, 0.075)).min(egg(v(post.x, y - 0.74, post.z), v(0.065, 0.06, 0.065)));
    lid.min(melt(pole, knot, 0.03) * 0.9)
}
/// The glass that says: wait.
fn hourglass() -> Art {
    fn sand(q: V) -> f32 { let r = q.x.hypot(q.z); let top = (q.y - 0.46 - r * 0.3).max(-q.y + 0.03); let low = (q.y + 0.4 + r * 0.62 - 0.05 * (1.0 - r * 3.0).max(0.0)) * 0.84; let run = rod(q, v(0.0, 0.1, 0.0), v(0.0, -0.5, 0.0), 0.017); bulbs(q, 0.045).max(top.min(low) * 0.9).min(run) }
    fn inside(p: V) -> (f32, Stuff) { let q = stands(p); near((frame(q), CHROME), (sand(q), Stuff { base: 1.0, metal: 0.0, gloss: 4.0, glow: 0.22 })) }
    fn outside(p: V) -> (f32, Stuff) { let q = stands(p); near((frame(q), Stuff { base: 0.0, glow: 1.0, ..LAMP }), (bulbs(q, 0.0) * 0.9, Stuff { base: 0.0, metal: 0.05, gloss: 170.0, glow: 0.0 })) }
    fn seen(u: f32, w: f32) -> f32 {
        let r = Room { eye: v(0.0, 0.2, 4.8), wide: 0.29, sun: v(-0.7, 0.7, 0.8), rim: 0.7, back: |u, w| 0.0 + 0.1 * (-(u * u * 3.0 + w * w) * 2.4).exp(), ..room(inside) };
        let g = Room { map: outside, eye: r.eye, to: r.to, wide: r.wide, sun: r.sun, fill: 0.0, rim: 2.4, back: |_, _| 0.0 }; let g = g.light(u, w).min(1.0); let l = r.light(u, w).min(1.0); 1.0 - (1.0 - l) * (1.0 - g * 0.9)
    }
    Art::Flat(seen)
}

/// A folder that is open, and what is kept in it shines.
fn folder() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = p.rx(-0.34).ry(-0.5) - v(0.0, -0.2, -0.1); let far = block(p, v(1.05, 1.0, 0.6), 0.0); if far > 0.4 { return (far, CLAY); }
        let card = Stuff { base: 0.72, metal: 0.03, gloss: 22.0, glow: 0.0 };
        // the back, with its tab
        let b = p - v(0.0, 0.0, -0.16); let back = melt(box2(b.x, b.y + 0.05, 0.92, 0.6, 0.06), box2(b.x + 0.5, b.y - 0.52, 0.36, 0.16, 0.07), 0.05); let back = thick(back, b.z, 0.022, 0.012);
        // the front leans towards us from the lower edge
        let f = (p - v(0.0, -0.65, -0.1)).rx(-0.34); let front = thick(box2(f.x, f.y - 0.5, 0.94, 0.5, 0.07), f.z, 0.024, 0.014); let fold = rod(p, v(-0.9, -0.66, -0.13), v(0.9, -0.66, -0.13), 0.035);
        // two sheets, the nearer with a corner turned down, lines and a small picture
        let sheet = |q: V, w: f32, h: f32| { let d = box2(q.x, q.y, w, h, 0.01).max((q.x + q.y - (w + h) + 0.24) * 0.7071); (thick(d, q.z + 0.03 * (q.x * 2.0).sin(), 0.008, 0.004) * 0.9, d) };
        let s = (p - v(0.1, 0.26, 0.02)).rx(-0.16).rz(-0.07); let (one, d) = sheet(s, 0.68, 0.72); let ink = (0..4).map(|i| box2(s.x - 0.02 - if i < 2 { 0.24 } else { 0.0 }, s.y - 0.42 + i as f32 * 0.13, if i < 2 { 0.26 } else { 0.5 }, 0.022, 0.0)).fold(9.0, f32::min).min(box2(s.x + 0.32, s.y - 0.38, 0.17, 0.14, 0.0)); let ear = thick(poly2(s.x, s.y, &[[0.44, 0.72], [0.44, 0.48], [0.68, 0.48]]), s.z - 0.012, 0.008, 0.004);
        let t = (p - v(-0.12, 0.2, -0.07)).rx(-0.08).rz(0.09); let (two, _) = sheet(t, 0.66, 0.7);
        let paper = |k: f32| Stuff { base: k, metal: 0.0, gloss: 8.0, glow: 0.6 }; let lit = if ink < 0.0 && d < -0.02 { 0.1 } else { 1.0 };
        near(near(near((back.min(fold), card), (front, Stuff { base: mix(0.45, 0.95, step(0.0, 1.0, f.y)), ..card })), (one, paper(lit))), near((two, paper(0.4)), (ear, paper(0.36))))
    }
    Art::Solid(Room { eye: v(0.0, 0.1, 4.8), wide: 0.265, sun: v(-0.1, 0.3, 1.0), fill: 0.12, rim: 0.7, back: |u, w| 0.004 + 0.12 * (-(u * u * 1.6 + (w - 0.7).powi(2) * 2.6)).exp(), ..room(map) })
}

/// One window that says something went wrong: the lower edge of its bar, its cross, the sign, two lines nobody reads, and a button.
fn dialog(q: V) -> (f32, Stuff) {
    const W: f32 = 0.74; const H: f32 = 0.46; let slab = block(q, v(W, H, 0.05), 0.012); if slab > 0.1 { return (slab - 0.06, PLASTIC); }
    let (x, y) = (q.x, q.y); let grey = Stuff { base: 0.84, metal: 0.02, gloss: 30.0, glow: 0.0 }; let ink = Stuff { base: 0.03, metal: 0.03, gloss: 30.0, glow: 0.0 };
    let bar = box2(x, y - H + 0.12, W - 0.035, 0.085, 0.0); let mut m = grey; if q.z > 0.03 { if bar < 0.0 { m = Stuff { base: mix(0.02, 0.2, step(-W, W, x)), ..ink }; } else if box2(x, y, W - 0.018, H - 0.018, 0.0) > 0.0 { m = Stuff { base: if x + y * W / H < 0.0 && x < W - 0.03 || y > H - 0.03 { 1.0 } else { 0.12 }, ..grey }; } }
    let lines = box2(x - 0.17, y - 0.1, 0.38, 0.022, 0.0).min(box2(x - 0.07, y - 0.01, 0.28, 0.022, 0.0)); if q.z > 0.03 && lines < 0.0 { m = ink; }
    let title = box2(x + 0.42, y - H + 0.12, 0.2, 0.02, 0.0); if q.z > 0.03 && title < 0.0 { m = Stuff { base: 1.0, ..grey }; }
    // the small button with a cross
    let k = v(x - W + 0.115, y - H + 0.12, q.z - 0.05); let shut = block(k, v(0.062, 0.062, 0.025), 0.01); let cross = |x: f32, y: f32, l: f32, r: f32| ((x.abs() - y.abs()).abs() * 0.7071 - r).max(x.abs() - l); let shut = (shut, if cross(k.x, k.y, 0.035, 0.011) < 0.0 { ink } else { Stuff { base: 0.9, ..grey } });
    // the round sign
    let s = v(x + 0.46, y - 0.05, q.z - 0.05); let sign = coin(s, 0.16, 0.05, 0.03); let sign = (sign, if cross(s.x, s.y, 0.082, 0.026) < 0.0 { Stuff { base: 1.0, glow: 0.3, ..grey } } else { Stuff { base: 0.07, metal: 0.08, gloss: 80.0, glow: 0.0 } });
    let b = v(x, y + 0.27, q.z - 0.05); let push = block(b, v(0.2, 0.075, 0.035), 0.018); let push = (push, if box2(b.x, b.y, 0.07, 0.016, 0.0) < 0.0 && b.z > 0.02 { ink } else { Stuff { base: 0.92, ..grey } }); let hem = (block(b, v(0.222, 0.097, 0.012), 0.004), ink);
    near(near((slab, m), shut), near(sign, near(push, hem)))
}
/// One of them never came alone.
fn window() -> Art {
    fn map(p: V) -> (f32, Stuff) { let p = p.rx(-0.12).ry(-0.46) * 0.89; let at = |x: f32, y: f32, z: f32| { let (d, m) = dialog(p - v(x, y, z)); (d * 1.12, m) }; near(near(at(0.17, -0.29, 0.36), at(0.0, 0.03, 0.0)), at(-0.17, 0.35, -0.36)) }
    Art::Solid(Room { eye: v(0.0, 0.2, 4.8), wide: 0.29, sun: v(-0.3, 0.4, 1.0), fill: 0.2, rim: 0.4, back: |u, w| 0.004 + 0.1 * step(0.9, 0.0, u.hypot(w + 0.1)), ..room(map) })
}

/// A ball that smiles.
fn smile() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let far = ball(p, 1.1); if far > 0.12 { return (far, CLAY); } let q = p.rx(-0.06).ry(0.19).rz(0.17); let n = q.unit(); if n.z < 0.0 { return (far, Stuff { base: 0.9, metal: 0.05, gloss: 120.0, glow: 0.0 }); }
        let (x, y) = (n.x.atan2(n.z), n.y.asin()); let eye = { let (a, b) = ((x.abs() - 0.3) / 0.105, (y - 0.3) / 0.215); (a.hypot(b) - 1.0) * 0.105 };
        let bow = x.hypot(y - 0.12) - 0.66; let mouth = (bow.abs() - 0.075 * step(0.72, 0.0, x.abs()) - 0.012).max(y - 0.02); let nook = line2(x.abs(), y, [0.585, 0.0], [0.715, 0.052], 0.016); let face = eye.min(melt(mouth, nook, 0.05));
        let dip = 0.075 * step(0.03, -0.05, face); let swell = 0.02 * step(0.16, 0.0, face); (ball(p, 1.1) * 0.7 + dip * 0.7 - swell * 0.7, if face < 0.0 { Stuff { base: 0.015, metal: 0.05, gloss: 90.0, glow: 0.0 } } else { Stuff { base: 0.9, metal: 0.06, gloss: 140.0, glow: 0.0 } })
    }
    Art::Solid(Room { eye: v(0.0, 0.1, 4.8), wide: 0.29, sun: v(-0.55, 0.8, 0.9), fill: 0.3, rim: 0.3, back: |_, _| 0.004, ..room(map) })
}

const HEART: [&str; 11] = [
    "..ooo...ooo..",
    ".owwoo.ooooo.",
    "owwoooooooooo",
    "owooooooooooo",
    "ooooooooooooo",
    ".ooooooooooo.",
    "..ooooooooo..",
    "...ooooooo...",
    "....ooooo....",
    ".....ooo.....",
    "......o......"];
/// A life, out of a game that never was: black, before a white screen, and it has begun to come apart.
fn pixelheart() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let q = p.rx(-0.16).ry(-0.42) - v(-0.08, -0.12, 0.0); let c = 0.146; let all = block(q, v(1.3, 1.2, 0.9), 0.0); if all > 0.3 { return (all, CLAY); }
        let (d, s, ..) = cubes(q, &HEART, c, 0.02, |s, i, j| { let inner = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(a, b)| sign(&HEART, i + a, j + b) != b'.'); if s == b'.' { -1 } else { 1 + inner as i32 } });
        // those that have left
        let gone = [(v(1.0, 0.76, 0.15), 0.5, 0.07), (v(0.82, 0.97, 0.1), 0.9, 0.052), (v(1.04, 0.99, 0.0), 0.3, 0.034)].iter().map(|(at, a, r)| block((q - *at).ry(*a).rx(*a), v(*r, *r, *r), 0.012)).fold(9.0, f32::min);
        (d.min(gone), if s == b'w' && gone > d { Stuff { base: 1.0, glow: 0.8, ..PLASTIC } } else { Stuff { base: 0.05, metal: 0.16, gloss: 70.0, glow: 0.0 } })
    }
    Art::Solid(Room { eye: v(0.0, 0.0, 4.8), wide: 0.285, sun: v(-0.5, 0.6, 0.9), fill: 0.13, rim: 0.2, back: |u, w| 0.95 - 0.35 * step(0.5, 1.4, u.hypot(w)), ..room(map) })
}

const ARROW: [&str; 12] = ["o.......", "oo......", "ooo.....", "oooo....", "ooooo...", "oooooo..", "ooooooo.", "oooooooo", "ooooo...", "oo.oo...", "o...oo..", "....oo.."];
/// The computer that stood on every desktop, twice: on the desk and on the screen.
fn pc() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = p.rx(-0.36).ry(0.5) - v(0.0, 0.0, 0.0); let floor = p.y + 0.84; let mat = Stuff { base: 0.2 * (-(p.x * p.x + p.z * p.z) * 0.7).exp(), metal: 0.0, gloss: 5.0, glow: 0.0 }; let beige = Stuff { base: 0.8, metal: 0.03, gloss: 35.0, glow: 0.0 }; let ink = Stuff { base: 0.04, metal: 0.05, gloss: 60.0, glow: 0.0 };
        // the tower: two drives, a button, a light, and slits for the air
        let t = p - v(-0.66, -0.06, 0.0); let mut tower = block(t, v(0.27, 0.78, 0.56), 0.035); let f = v(t.x, t.y, t.z - 0.56); if tower < 0.1 { let slot = block(f - v(0.0, 0.52, 0.0), v(0.2, 0.075, 0.02), 0.01).min(block(f - v(0.0, 0.32, 0.0), v(0.2, 0.075, 0.02), 0.01)); tower = cut(tower, (slot.abs() - 0.008).max(-0.02 - f.z)); let k = ((f.y + 0.5) / 0.06).round().clamp(-2.0, 2.0); tower = cut(tower, block(f - v(0.0, -0.5 + k * 0.06, 0.0), v(0.18, 0.013, 0.04), 0.0)); }
        let dark = block(f - v(0.0, 0.52, 0.0), v(0.15, 0.012, 0.012), 0.0).min(block(f - v(0.03, 0.33, 0.0), v(0.12, 0.01, 0.012), 0.0)); let press = coin(f - v(0.1, 0.05, 0.0), 0.055, 0.03, 0.012); let lamp = ball(f - v(-0.1, 0.05, 0.0), 0.028);
        // the monitor, its foot, and what it shows
        let q = (p - v(0.34, 0.12, 0.04)).ry(0.0); let mut m = melt(block(q, v(0.66, 0.56, 0.2), 0.06), block(q - v(0.0, 0.0, -0.38), v(0.46, 0.4, 0.26), 0.12), 0.14); m = cut_soft(m, block(q - v(0.0, 0.035, 0.22), v(0.54, 0.41, 0.09), 0.05), 0.03); let glass = block(q - v(0.0, 0.035, 0.1), v(0.55, 0.42, 0.05), 0.02);
        let (x, y) = (q.x, q.y - 0.035); let (i, j) = (((x + 0.2) / 0.052).floor() as i32, ((0.3 - y) / 0.052).floor() as i32); let shown = Stuff { base: if sign(&ARROW, i, j) == b'o' { 1.0 } else { 0.05 + 0.16 * step(0.75, 0.0, (x + 0.1).hypot(y)) }, ..LAMP };
        let foot = coin(v(q.x, q.z + 0.15, q.y + 0.6), 0.22, 0.09, 0.02).min(block(q - v(0.0, -0.9 + 0.0, -0.1), v(0.4, 0.045, 0.34), 0.03)); let foot = foot.min(coin(v(q.x, q.z + 0.12, q.y + 0.74), 0.2, 0.16, 0.02)); let knob = coin(q - v(0.52, -0.485, 0.2), 0.03, 0.02, 0.006);
        near(near(near((tower.min(m).min(foot), beige), (glass, shown)), near((dark.min(knob), ink), (press, beige))), near((lamp, LAMP), (floor, mat)))
    }
    Art::Solid(Room { eye: v(0.0, 0.0, 5.4), to: v(0.0, -0.06, 0.0), wide: 0.262, sun: v(-0.25, 0.75, 1.0), fill: 0.2, rim: 0.06, back: |_, _| 0.0, ..room(map) })
}

/// The button in the middle of a video that has not begun.
fn play() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let q = p.ry(-0.4).rx(-0.2); let far = coin(q, 1.05, 0.4, 0.0); if far > 0.3 { return (far, CLAY); } let r = q.x.hypot(q.y);
        let rim = ring(v(q.x, q.y, q.z), 0.95, 0.1).min(coin(q + v(0.0, 0.0, 0.1), 1.0, 0.14, 0.05)); let body = both(ball(q + v(0.0, 0.0, 1.28), 1.55), r - 0.9);
        let t = poly2(q.x, q.y, &[[-0.24, 0.38], [-0.24, -0.38], [0.42, 0.0]]) - 0.09; let mark = thick(t, q.z - 0.26, 0.14, 0.05);
        near(near((rim, Stuff { base: 0.9, metal: 0.72, ..CHROME }), (body, Stuff { base: 0.02, metal: 0.13, gloss: 120.0, glow: 0.0 })), (mark, Stuff { base: 1.0, metal: 0.0, gloss: 40.0, glow: 0.35 }))
    }
    Art::Solid(Room { eye: v(0.0, 0.0, 4.8), wide: 0.275, sun: v(0.5, 0.9, 0.8), rim: 0.4, back: |u, w| 0.5 + 0.5 * (-(u * u + w * w) * 0.7).exp(), ..room(map) })
}

const GHOST: [&str; 17] = [
    "......ooooo......",
    "....ooooooooo....",
    "...ooooooooooo...",
    "..ooooooooooooo..",
    "..oooeeoooeeooo..",
    "..oooeeoooeeooo..",
    "..oooeeoooeeooo..",
    "..ooooooooooooooo",
    "ooooooooeoooooooo",
    "ooooooooeooooooo.",
    "ooooooooooooooo..",
    "..ooooooooooooo..",
    "..ooooooooooooo..",
    "...ooooooooooooo.",
    "...oooooooooooooo",
    "...ooo..oooo..ooo",
    "....o....oo....o."];
/// Somebody who was here before, in cubes.
fn pixelghost() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let floor = p.y + 1.16; let q = (p - v(0.0, 0.12, 0.0)).ry(0.42).rz(-0.08); let (d, s, ..) = cubes(q, &GHOST, 0.107, 0.008, |s, i, j| { let (x, y) = ((i as f32 - 8.0) / 6.6, ((3 - j).max(0) as f32) / 4.6); let k = (((1.15 - x * x - y * y).max(0.0) * 14.0).sqrt() as i32).min(3); if s == b'e' { k - 1 } else { k } });
        let black = s == b'e' && q.z > 0.0; near((d, if black { Stuff { base: 0.0, metal: 0.0, gloss: 60.0, glow: 0.0 } } else { Stuff { base: 0.95, metal: 0.0, gloss: 18.0, glow: 0.12 } }), (floor, Stuff { base: 0.5 * (-(p.x * p.x + p.z * p.z) * 1.4).exp(), metal: 0.0, gloss: 4.0, glow: 0.0 }))
    }
    Art::Solid(Room { eye: v(0.0, 0.5, 4.8), wide: 0.29, sun: v(-0.4, 0.8, 1.0), fill: 0.14, rim: 0.05, back: |_, _| 0.0, ..room(map) })
}
