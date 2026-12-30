//! What stood on a desk. These two show how it is done: a solid thing with several materials, and one flat shape blown up.
use super::kit::*;

pub const ALL: &[(&str, fn() -> Art)] = &[("tube", tube), ("heart", heart), ("flip", flip), ("floppy", floppy), ("pad", pad), ("camera", camera), ("phones", phones), ("cassette", cassette), ("disc", disc), ("webcam", webcam), ("robot", robot)];

/// How a thing stands: turned (+ shows its right side), tipped (- shows its top), then rolled.
fn pose(p: V, turn: f32, tip: f32, roll: f32) -> V { p.rz(roll).rx(tip).ry(turn) }
/// a drum along x, and one that stands
fn axle(p: V, r: f32, half: f32, round: f32) -> f32 { coin(v(p.z, p.y, p.x), r, half, round) }
fn drum(p: V, r: f32, half: f32, round: f32) -> f32 { coin(v(p.x, p.z, p.y), r, half, round) }
/// the nearest of `n` places around the middle, as if it were the one at the right
fn around(x: f32, y: f32, n: f32) -> (f32, f32) { let s = std::f32::consts::TAU / n; let a = y.atan2(x); let a = a - (a / s).round() * s; let r = x.hypot(y); (r * a.cos(), r * a.sin()) }
/// the nearest of the steps from `a` to `b`, `s` apart: how far from it
fn every(x: f32, s: f32, a: f32, b: f32) -> f32 { x - ((x / s).round() * s).clamp(a, b) }
fn shown(l: f32) -> Stuff { Stuff { base: l.clamp(0.0, 1.0), ..LAMP } }
/// a star with few and thin points, cheap
fn spark2(x: f32, y: f32, n: f32, far: f32, close: f32) -> f32 { let (a, b) = around(x, y, n); let b = b.abs(); let h = std::f32::consts::PI / n; let (ex, ey) = (close * h.cos() - far, close * h.sin()); let l = ex.hypot(ey); let side = (ex * b - ey * (a - far)) / l; let t = ((a - far) * ex + b * ey) / (l * l); if t < 0.0 { (a - far).hypot(b) } else { -side } }
const TIN: Stuff = Stuff { base: 0.62, metal: 0.42, gloss: 70.0, glow: 0.0 };
const GLASS: Stuff = Stuff { base: 0.02, metal: 0.35, gloss: 200.0, glow: 0.0 };

/// A computer's screen from 1997, deep behind, with a face on it.
fn tube() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = p.rx(0.12).ry(0.5); let q = p - v(0.0, 0.16, 0.0);
        // the case, and behind it the narrower part the tube is in
        let mut case = melt(block(q, v(0.86, 0.72, 0.26), 0.09), cone(q, v(0.0, -0.02, -0.2), v(0.0, -0.06, -0.85), 0.62, 0.34), 0.16); case = cut_soft(case, block(q - v(0.0, 0.07, 0.3), v(0.7, 0.53, 0.14), 0.07), 0.05);
        let bend = v(q.x, q.y - 0.07, q.z + 1.92 - 0.2); let glass = both(ball(bend, 2.0), block(q - v(0.0, 0.07, 0.1), v(0.69, 0.52, 0.3), 0.05));
        // what it shows: two eyes and a mouth, and the lines of the screen
        let (x, y) = (q.x, q.y - 0.07); let face = box2(x.abs() - 0.2, y - 0.14, 0.045, 0.11, 0.02).min(both((x.hypot(y - 0.02) - 0.3).abs() - 0.035, y + 0.08)); let lit = step(0.015, -0.01, face); let on = 0.16 + 0.84 * lit + 0.04 * (y * 130.0).sin() + 0.1 * step(0.9, 0.0, x.hypot(y)); let shown = Stuff { base: on.max(0.0), glow: 1.0, ..LAMP };
        let foot = melt(cone(p, v(0.0, -0.5, -0.05), v(0.0, -0.78, -0.05), 0.24, 0.32), egg(p - v(0.0, -0.86, 0.0), v(0.6, 0.09, 0.46)), 0.1); let key = coin(q - v(0.68, -0.6, 0.25), 0.045, 0.03, 0.01); let slit = (0..4).map(|i| block(q - v(-0.62 + i as f32 * 0.09, -0.6, 0.26), v(0.028, 0.035, 0.02), 0.01)).fold(9.0, f32::min);
        near(near((cut(case, slit), PLASTIC), (glass, shown)), near((foot, PLASTIC), (key, LAMP)))
    }
    Art::Solid(Room { eye: v(0.0, 0.3, 4.6), to: v(0.0, -0.06, 0.0), wide: 0.31, ..room(map) })
}
/// A heart of poured metal.
fn heart() -> Art {
    fn map(p: V) -> (f32, Stuff) { let p = p.ry(-0.42).rx(0.08); let k = 1.62; let d = heart2(p.x / k, (p.y + 0.06) / k) * k; (melt(puffed(d, p.z, 0.44, 0.52), thick(d + 0.03, p.z, 0.05, 0.04), 0.1), CHROME) }
    Art::Solid(Room { wide: 0.31, back: |u, w| dusk(u, w) * 0.8, ..room(map) })
}

/// A phone that opens, lit from its own screen.
fn flip() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let w = p; let p = pose(p, 0.62, -0.2, 0.2) - v(-0.02, 0.0, 0.0); let silver = Stuff { base: 0.7, metal: 0.18, gloss: 60.0, glow: 0.0 };
        // the half with the keys
        let a = p - v(0.0, -0.56, -0.07); let mut low = thick(box2(a.x, a.y, 0.45 - 0.05 * a.y * a.y, 0.5, 0.17), a.z, 0.1, 0.045); let well = box2(a.x, a.y + 0.03, 0.385, 0.42, 0.13); low = cut(low, thick(well, a.z - 0.1, 0.022, 0.004)); let floor = thick(well, a.z - 0.06, 0.02, 0.0);
        let (kx, ky) = (every(a.x, 0.24, -0.24, 0.24), every(a.y + 0.375, 0.128, 0.0, 0.384)); let mut keys = thick(box2(kx, ky, 0.09, 0.038, 0.03), a.z - 0.085, 0.03, 0.015); let (nx, ny) = (a.x, a.y - 0.225);
        keys = keys.min(thick(box2(nx.abs() - 0.28, (ny.abs() - 0.075).abs() * 1.0, 0.065, 0.04, 0.03), a.z - 0.085, 0.03, 0.015)); let wheel = ring(v(nx, ny, a.z - 0.085), 0.115, 0.036); let mid = coin(v(nx, ny, a.z - 0.085), 0.055, 0.035, 0.015);
        // the lid
        let q = p.rx(-0.42); let b = q - v(0.0, 0.6, -0.05); let mut lid = thick(box2(b.x, b.y, 0.45 - 0.05 * b.y * b.y, 0.5, 0.15), b.z, 0.08, 0.04); let pane = box2(b.x, b.y - 0.0, 0.375, 0.42, 0.09); lid = cut(lid, thick(pane, b.z - 0.08, 0.016, 0.004)); let glass = thick(pane, b.z - 0.05, 0.02, 0.0);
        let (x, y) = (b.x, b.y + 0.05); let frame = box2(x, y, 0.3, 0.33, 0.02); let hear = box2(b.x, b.y - 0.355, 0.1, 0.014, 0.014);
        let skin = if frame < 0.0 { let (i, j) = ((x / 0.066 + 3.5).floor() as i32, (2.6 - y / 0.066).floor() as i32); let h: [u8; 6] = [0b0110110, 0b1111111, 0b1111111, 0b0111110, 0b0011100, 0b0001000]; let on = (0..7).contains(&i) && (0..6).contains(&j) && h[j as usize] >> i & 1 == 1; let bars = y > 0.235 && y < 0.24 + 0.055 * ((x + 0.27) / 0.12) && x > -0.27 && x < -0.13 && ((x + 0.27) / 0.035).fract() < 0.6; let cell = box2(x - 0.2, y - 0.262, 0.055, 0.025, 0.005) < 0.0; shown(if on || bars || cell { 0.05 } else { 0.8 + 0.18 * y / 0.33 + 0.05 * (y * 190.0).sin() }) } else if hear < 0.0 { of(0.0) } else { BLACK };
        // what they turn on
        let h = p - v(0.0, 0.02, -0.03); let mut pin = axle(h, 0.105, 0.43, 0.02); pin = cut(pin, (h.x.abs() - 0.24).abs() - 0.006); let aerial = cone(p, v(0.35, 0.0, -0.17), v(0.35, 0.36, -0.2), 0.05, 0.042);
        // a star on a string
        let c = w - v(0.7, -0.68, 0.1); let string = rod(w, v(0.38, 0.0, -0.12), v(0.62, -0.06, 0.02), 0.012).min(rod(w, v(0.62, -0.06, 0.02), v(0.7, -0.36, 0.1), 0.01)); let t = (w - v(0.7, -0.36, 0.1)).dot(v(-0.25, 0.94, -0.25)); let k = (t / 0.075).round().clamp(0.0, 4.0) * 0.075; let beads = ball(w - v(0.7, -0.36, 0.1) - v(-0.25, 0.94, -0.25) * k, 0.036);
        let star = if c.len() > 0.45 { c.len() - 0.35 } else { let c = c.rz(-0.12).ry(-0.25); puffed(spark2(c.y, c.x, 5.0, 0.31, 0.15), c.z, 0.1, 0.13) * 0.8 };
        let lit = Stuff { base: 0.85, glow: 0.55, ..PLASTIC };
        let m = near(near((low.min(lid), silver), (floor, BLACK)), near((glass, skin), (keys.min(mid), lit))); near(near(m, (wheel.min(pin), CHROME)), near((aerial.min(string), BLACK), (star.min(beads), Stuff { base: 0.9, metal: 0.35, gloss: 90.0, glow: 0.1 })))
    }
    Art::Solid(Room { eye: v(0.0, 0.2, 4.4), to: v(0.07, 0.0, 0.0), wide: 0.305, back: |u, w| 0.02 + 0.1 * (-((u + 0.1).powi(2) + (w - 0.2).powi(2)) * 2.5).exp(), rim: 0.9, sun: v(-0.2, 0.7, 1.1), fill: 0.22, ..room(map) })
}
/// A disk of 1.44 megabytes, dark in front of a window.
fn floppy() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = pose(p, -0.62, -0.3, 0.22); if p.abs().x > 1.2 || p.abs().z > 0.4 { return (block(p, v(0.95, 0.97, 0.1), 0.0), PLASTIC); }
        let (x, y) = (p.x, p.y); let edge = box2(x, y, 0.9, 0.93, 0.05).max((x + y - 1.7) * 0.7071); let mut case = thick(edge, p.z, 0.06, 0.018);
        // the door of metal, the way it slides, the paper, two holes and an arrow
        let track = box2(x - 0.02, y - 0.7, 0.66, 0.36, 0.02); case = cut(case, thick(track, p.z - 0.06, 0.016, 0.0)); let paper = box2(x, y + 0.4, 0.7, 0.56, 0.05); case = cut(case, thick(paper - 0.012, p.z - 0.06, 0.012, 0.0)); let holes = box2(x.abs() - 0.8, y + 0.8, 0.05, 0.05, 0.008); case = cut(case, holes); let arrow = poly2(x, y, &[[-0.84, 0.72], [-0.74, 0.72], [-0.79, 0.84]]); case = cut(case, thick(arrow, p.z - 0.06, 0.012, 0.0));
        let gate = box2(x - 0.12, y - 0.66, 0.47, 0.285, 0.02); let eye = box2(x - 0.31, y - 0.66, 0.125, 0.22, 0.015); let mut gate = thick(gate, p.z, 0.066, 0.008); gate = cut(gate, thick(eye, p.z - 0.07, 0.05, 0.0)); let deep = thick(eye, p.z - 0.02, 0.012, 0.0);
        let sheet = thick(paper, p.z - 0.05, 0.006, 0.0); let line = every(y + 0.45, 0.13, -0.26, 0.26).abs() < 0.008 && x.abs() < 0.6; let band = y > -0.02; let ink = if band { 0.22 } else if line { 0.3 } else { 0.95 };
        near(near((case, Stuff { base: 0.08, metal: 0.06, gloss: 25.0, glow: 0.0 }), (gate, Stuff { base: 0.8 + 0.06 * (y * 210.0).sin(), metal: 0.2, gloss: 30.0, glow: 0.0 })), near((sheet, of(ink)), (deep, of(0.02))))
    }
    Art::Solid(Room { eye: v(0.0, 0.2, 4.4), wide: 0.315, sun: v(0.75, 0.55, 1.0), fill: 0.22, rim: 0.9, back: |u, w| 0.2 + 0.78 * (-(u * u + w * w) * 0.75).exp(), ..room(map) })
}
/// What games were played with, on a cord.
fn pad() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = pose(p, 0.42, -0.3, 0.2) - v(0.0, 0.2, 0.0); let q = p.both(); let shell = Stuff { base: 0.72, metal: 0.06, gloss: 40.0, glow: 0.0 };
        let mut case = melt(block(p - v(0.0, 0.05, 0.0), v(0.55, 0.28, 0.13), 0.1), coin(q - v(0.6, 0.06, 0.0), 0.38, 0.16, 0.11), 0.1); case = melt(case, cone(q, v(0.7, -0.1, -0.03), v(0.88, -0.78, -0.08), 0.22, 0.17), 0.16); case = melt(case, coin(q - v(0.27, -0.24, -0.02), 0.22, 0.13, 0.06), 0.06); let seam = (p.z + 0.02).abs() - 0.006; case = cut(case, both(seam, -(case + 0.012)));
        let (dx, dy) = (p.x + 0.6, p.y - 0.09); let bowl = disc2(q.x - 0.6, q.y - 0.09, 0.25); case = cut_soft(case, thick(bowl, p.z - 0.19, 0.08, 0.01), 0.02); let cross = box2(dx, dy, 0.18, 0.06, 0.012).min(box2(dx, dy, 0.06, 0.18, 0.012)); let cross = thick(cross, p.z - 0.155, 0.055, 0.015) + 0.012 * step(0.1, 0.0, dx.hypot(dy));
        let (bx, by) = around(p.x - 0.6, p.y - 0.09, 4.0); let knobs = coin(v(bx - 0.145, by, p.z - 0.155), 0.066, 0.06, 0.02); let s = q - v(0.27, -0.24, 0.12); let well = coin(s, 0.185, 0.045, 0.02); let stalk = cone(s, v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.16), 0.07, 0.05); let mut cap = coin(s - v(0.0, 0.0, 0.18), 0.145, 0.035, 0.025); cap = cut_soft(cap, ball(s - v(0.0, 0.0, 0.42), 0.22), 0.02);
        let small = block(q - v(0.11, 0.12, 0.13), v(0.055, 0.022, 0.03), 0.015); let lamp = coin(p - v(0.0, 0.0, 0.13), 0.022, 0.012, 0.004); let top = block(q - v(0.6, 0.42, -0.02), v(0.2, 0.07, 0.09), 0.04); let bend = v(p.x - 0.22 * (((p.y - 0.4) * 2.2).cos() - 1.0) * -1.0, 0.0, p.z + 0.03); let cord = both(bend.len() - 0.032, 0.3 - p.y) * 0.6; let boot = rod(p, v(0.0, 0.3, -0.03), v(0.0, 0.42, -0.03), 0.06);
        let rubber = Stuff { base: 0.07, metal: 0.05, gloss: 14.0, glow: 0.0 };
        near(near((case, shell), (cross.min(knobs), BLACK)), near((well.min(stalk).min(cap).min(top).min(small).min(cord).min(boot), rubber), (lamp, LAMP)))
    }
    Art::Solid(Room { eye: v(0.0, 0.2, 4.4), to: v(0.0, 0.02, 0.0), wide: 0.29, sun: v(-0.8, 0.7, 1.0), fill: 0.2, rim: 0.7, back: |u, w| 0.02 + 0.42 * (-((u * 0.8).powi(2) + (w - 0.75).powi(2)) * 2.2).exp(), ..room(map) })
}
/// Four megapixels and a flash.
fn camera() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let o = p; let p = pose(p, 0.62, -0.3, -0.1) - v(0.08, -0.04, -0.12); let metal = Stuff { base: 0.82, metal: 0.12, gloss: 40.0, glow: 0.0 };
        let mut case = thick(box2(p.x, p.y, 0.94, 0.56, 0.14), p.z, 0.2, 0.06); case = cut(case, both((p.z + 0.03).abs() - 0.012, -(case + 0.02))); let l = p - v(0.24, -0.05, 0.0); let r = l.x.hypot(l.y);
        let collar = coin(l - v(0.0, 0.0, 0.2), 0.45, 0.04, 0.02); let one = coin(l - v(0.0, 0.0, 0.32), 0.385, 0.11, 0.015); let two = coin(l - v(0.0, 0.0, 0.5), 0.325, 0.11, 0.015); let mut three = coin(l - v(0.0, 0.0, 0.66), 0.27, 0.1, 0.02); three = cut_soft(three, cone(l, v(0.0, 0.0, 0.7), v(0.0, 0.0, 0.8), 0.13, 0.21), 0.01); let deep = coin(l - v(0.0, 0.0, 0.7), 0.215, 0.006, 0.0); let glass = both(ball(l - v(0.0, 0.0, 0.53), 0.23), r - 0.15); let rings = Stuff { base: if (r * 60.0).sin() > 0.0 { 0.05 } else { 0.12 }, metal: 0.05, gloss: 30.0, glow: 0.0 };
        let f = v(p.x + 0.52, p.y - 0.33, p.z - 0.2); let frame = block(f, v(0.2, 0.11, 0.02), 0.02); let flash = block(f, v(0.165, 0.08, 0.03), 0.01); let find = block(p - v(-0.16, 0.36, 0.2), v(0.07, 0.055, 0.015), 0.01); let grip = thick(box2(p.x + 0.76, p.y + 0.15, 0.05, 0.27, 0.05), p.z - 0.2, 0.045, 0.03); let red = coin(p - v(-0.3, 0.12, 0.2), 0.03, 0.015, 0.005);
        let g = o - v(-0.42, 0.29, 0.75); let glint = if g.len() > 0.6 { g.len() - 0.5 } else { thick(spark2(g.x, g.y, 4.0, 0.44, 0.042).min(disc2(g.x, g.y, 0.06)), g.z, 0.01, 0.0) }; let button = drum(p - v(-0.6, 0.58, 0.0), 0.12, 0.05, 0.02); let seat = drum(p - v(-0.6, 0.55, 0.0), 0.16, 0.03, 0.01); let (kx, ky) = around(p.x - 0.55, p.z, 24.0); let dial = drum(p - v(0.55, 0.59, 0.0), 0.17, 0.06, 0.015).max(-(disc2(kx - 0.175, ky, 0.012)));
        near(near(near((case, metal), (collar.min(button), CHROME)), near((one.min(three), Stuff { base: 0.5, metal: 0.4, ..metal }), (two, Stuff { base: 0.12, ..metal }))), near(near(near((glass, GLASS), (deep, rings)), (frame.min(find).min(grip), BLACK)), near(near((flash, shown(0.75 + 0.25 * (f.x * 90.0).sin())), (dial.min(seat), Stuff { base: 0.25, metal: 0.3, ..metal })), (red.min(glint), LAMP))))
    }
    Art::Solid(Room { eye: v(0.0, 0.2, 4.4), wide: 0.285, sun: v(-0.7, 0.9, 1.1), fill: 0.2, back: |u, w| 0.02 + 0.09 * (-((u + 0.5).powi(2) + (w - 0.45).powi(2)) * 2.2).exp(), to: v(0.1, -0.03, 0.0), ..room(map) })
}
/// Big ones, for the bus and the bedroom.
fn phones() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = pose(p, 0.62, -0.12, 0.1) - v(0.0, 0.02, 0.0); let q = p.both(); let matt = Stuff { base: 0.09, metal: 0.1, gloss: 22.0, glow: 0.0 };
        let far = if p.y > 0.0 { p.x.hypot(p.y) } else { q.x }; let band = both(box2(far - 0.8, p.z, 0.035, 0.13 - 0.05 * step(0.6, 0.0, p.y), 0.03), -0.02 - p.y); let pad = both(box2(far - 0.735, p.z, 0.05, 0.115, 0.045), 0.42 - p.y) * 0.9; let arm = rod(v(q.x, q.y, q.z.abs()), v(0.8, 0.02, 0.05), v(0.82, -0.2, 0.05), 0.018); let c = q - v(0.8, -0.44, 0.0); let c = c.rz(-0.1); let yoke = both(axle(c - v(0.04, 0.0, 0.0), 0.42, 0.05, 0.015), -axle(c, 0.385, 0.4, 0.0)).max(-c.y);
        let shell = axle(c, 0.37, 0.1, 0.05); let cap = axle(c - v(0.1, 0.0, 0.0), 0.29, 0.05, 0.025); let r = c.y.hypot(c.z); let trim = ring(v(c.z, c.y, c.x - 0.11), 0.3, 0.022); let mut plate = axle(c - v(0.14, 0.0, 0.0), 0.2, 0.025, 0.01); plate = plate.max(-((r - 0.12).abs() - 0.006).max(0.15 - c.x)); let soft = ring(v(c.z, c.y, c.x + 0.17), 0.26, 0.115); let cloth = axle(c + v(0.12, 0.0, 0.0), 0.2, 0.03, 0.0);
        near(near((band.min(shell).min(cap), matt), (pad.min(soft), Stuff { base: 0.16, metal: 0.0, gloss: 8.0, glow: 0.0 })), near(near((arm.min(yoke).min(trim), CHROME), (plate, Stuff { base: 0.8, metal: 0.3, gloss: 40.0, glow: 0.0 })), (cloth, of(0.02))))
    }
    Art::Solid(Room { eye: v(0.0, 0.2, 4.4), to: v(0.0, 0.0, 0.0), wide: 0.29, sun: v(0.7, 0.8, 0.8), rim: 1.0, back: |u, w| { let r = u.hypot(w - 0.05); 0.03 + 0.85 * step(0.7, 0.64, r) * (0.75 + 0.25 * w) + 0.12 * (-(r - 0.66).max(0.0) * 9.0).exp() }, ..room(map) })
}
/// Sixty minutes, thirty a side.
fn cassette() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let p = pose(p, -0.5, -0.28, 0.26) - v(0.0, 0.16, 0.0); let (x, y) = (p.x, p.y); let ax = x.abs(); let shell = Stuff { base: 0.78, metal: 0.05, gloss: 50.0, glow: 0.0 };
        let mut case = thick(box2(x, y, 1.02, 0.65, 0.06), p.z, 0.1, 0.02); let foot = both(box2(x, y + 0.5, 0.72, 0.15, 0.01), (ax - 0.62 + (y + 0.5) * 0.25) * 0.97); case = case.min(thick(foot, p.z, 0.135, 0.015));
        let label = box2(x, y - 0.12, 0.89, 0.43, 0.05); let pill = box2(x, y - 0.08, 0.6, 0.16, 0.16); case = cut(case, thick(label, p.z - 0.1, 0.012, 0.0)); case = cut(case, thick(pill, p.z - 0.1, 0.06, 0.0));
        let paper = thick(label.max(-pill + 0.01), p.z - 0.085, 0.008, 0.0); let stripe = y > 0.36 && every(y - 0.46, 0.065, -0.065, 0.065).abs() < 0.012 && ax < 0.8; let low = y < -0.13 && y > -0.23; let ink = if stripe { 0.95 } else if low { 0.9 } else { 0.07 };
        let hx = ax - 0.43; let hy = y - 0.08; let (tx, ty) = around(hx, hy, 6.0); let r = hx.hypot(hy); let hub = thick(((r - 0.115).abs() - 0.028).min(box2(tx - 0.075, ty, 0.03, 0.014, 0.004)), p.z - 0.07, 0.035, 0.008); let floor = thick(pill, p.z - 0.035, 0.01, 0.0); let wound = if x < 0.0 { 0.40 } else { 0.24 }; let reel = r < wound; let tape = Stuff { base: if r < 0.087 { 0.0 } else if reel { 0.13 + 0.05 * (r * 260.0).sin() } else { 0.55 }, metal: 0.1, gloss: 60.0, glow: 0.0 };
        let (cx, cy) = (x + 0.0, (y + 0.56) / 1.45); let far = cx.hypot(cy); let (a, b) = (far - 0.42, p.z); let t = cx * 3.4 + 0.5; let (sn, cs) = t.sin_cos(); let ribbon = both(box2(a * cs - b * sn, a * sn + b * cs, 0.006, 0.05, 0.0), cy) * 0.5; let (sx, sy) = (ax - 0.945, y.abs() - 0.575); let s = v(sx, sy, p.z - 0.1); let mut screw = coin(s, 0.042, 0.012, 0.006); screw = cut(screw, box2(sx, sy, 0.03, 0.007, 0.0).min(box2(sx, sy, 0.007, 0.03, 0.0)).max(0.1 - p.z)); let m = coin(p - v(0.0, -0.47, 0.135), 0.042, 0.012, 0.006); let holes = disc2(ax - 0.42, y + 0.56, 0.042).min(box2(ax - 0.2, y + 0.565, 0.03, 0.03, 0.005)); case = cut(case, holes);
        near(near((case, shell), (paper, of(ink))), near((hub, of(0.95)), near(near((floor, tape), (ribbon, Stuff { base: 0.3, metal: 0.55, gloss: 90.0, glow: 0.0 })), (screw.min(m), CHROME))))
    }
    Art::Solid(Room { eye: v(0.0, 0.2, 4.4), wide: 0.305, sun: v(0.5, 0.8, 0.9), back: |u, w| { let (a, b) = (u * 0.9 + w * 0.12, w + u * 0.3); 0.03 + 0.1 * step(-0.2, 0.3, (b * 26.0).sin()) * step(0.72, 0.66, a.abs()) * step(-0.95, 0.9, b) }, ..room(map) })
}
/// Light, taken apart by a disc.
fn disc() -> Art {
    const EYE: V = v(0.0, 0.25, 4.2);
    fn lie(p: V) -> V { pose(p, 0.5, -0.62, 0.35) }
    fn map(p: V) -> (f32, Stuff) {
        let q = lie(p); let r = q.x.hypot(q.y); let d = cut(coin(q, 1.06, 0.018, 0.008), r - 0.13); if d > 0.01 { return (d, PLASTIC); }
        // the grooves lie round the middle: a lamp shows where it is straight across them, once for every colour
        let see = (lie(EYE) - q).unit(); let (ox, oy) = (q.x / r, q.y / r); let mut l = 0.0;
        for (lamp, power, wide) in [(v(-1.2, 1.7, 1.6), 1.0, 0.36), (v(2.2, 0.6, 1.2), 0.85, 0.2), (v(0.4, -2.2, 1.8), 0.7, 0.16)] { let h = (lie(lamp) - q).unit() + see; let (a, b) = ((h.x * ox + h.y * oy).abs(), h.x * -oy + h.y * ox); let t = (a * 13.0).fract(); let c = 0.16 + 0.95 * step(0.0, 0.3, t) * step(1.0, 0.36, t); l += power * c * (-(b / wide).powi(2)).exp(); }
        let clear = r < 0.4; let ringed = (r - 0.34).abs() < 0.012 || (r - 0.2).abs() < 0.01 || (r - 0.41).abs() < 0.012 || r > 1.04; let base = if ringed { 0.8 } else if clear { 0.16 } else { 0.05 + l * 1.05 + if r > 0.8 { 0.05 } else { 0.0 } };
        (d, Stuff { base, metal: if clear { 0.15 } else { 0.2 }, gloss: 120.0, glow: 0.85 })
    }
    Art::Solid(Room { eye: EYE, wide: 0.3, back: |u, w| 0.02 + 0.06 * (-(u * u + w * w) * 2.0).exp(), rim: 0.3, ..room(map) })
}
/// It looks back.
fn webcam() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let o = v(0.0, 0.2, 0.0); let q = (p - o).rx(0.16).ry(0.36); let white = Stuff { base: 0.82, metal: 0.05, gloss: 60.0, glow: 0.0 }; let r = q.x.hypot(q.y);
        let mut eye = ball(q, 0.66); eye = cut(eye, both((q.z + 0.05).abs() - 0.01, 0.62 - q.len())); let (gx, gy) = around(q.x, q.y, 36.0); let nose = coin(q - v(0.0, 0.0, 0.58), 0.42, 0.12, 0.03).max(-disc2(gx - 0.428, gy, 0.016)); let nose = cut_soft(nose, cone(q, v(0.0, 0.0, 0.6), v(0.0, 0.0, 0.74), 0.2, 0.37), 0.015); let trim = ring(q - v(0.0, 0.0, 0.7), 0.375, 0.02).min(ring(q - v(0.0, 0.0, 0.62), 0.245, 0.018)); let glass = both(ball(q - v(0.0, 0.0, 0.36), 0.32), r - 0.235); let spot = ball(q - v(-0.085, 0.1, 0.655), 0.042);
        let lamp = ball(q - v(0.0, 0.53, 0.4), 0.035).min(spot); let ears = axle(q, 0.12, 0.69, 0.03); let slits = both(box2(every(q.x, 0.07, -0.07, 0.07), q.y + 0.47, 0.014, 0.05, 0.014), -q.z); eye = cut(eye, both(slits, 0.6 - q.len()));
        // what it sits in, and the cord
        let s = p - o; let cup = both((s.len() - 0.715).abs() - 0.035, s.y + 0.36) ; let cup = melt(cup, cone(p, v(0.0, -0.5, 0.0), v(0.0, -0.86, 0.0), 0.12, 0.16), 0.08); let foot = melt(cup, drum(p - v(0.0, -0.9, 0.0), 0.58, 0.05, 0.045), 0.12); let floor = p.y + 0.95; let bend = v(p.x - 0.35, 0.0, p.z + 0.62 + 0.0); let c = v(bend.x - 0.5, p.y + 0.9, bend.z + 0.25 * (p.x * 3.0).sin()); let cord = (c.y.hypot(c.z) - 0.035).max(0.2 - p.x) * 0.6;
        near(near((eye, white), near((trim, CHROME), (nose.min(ears), Stuff { base: 0.05, metal: 0.12, gloss: 40.0, glow: 0.0 }))), near(near((glass, GLASS), (lamp, LAMP)), near((foot, Stuff { base: 0.7, metal: 0.1, gloss: 40.0, glow: 0.0 }), near((cord, BLACK), (floor, Stuff { base: 0.02, metal: 0.12, gloss: 120.0, glow: 0.0 })))))
    }
    Art::Solid(Room { eye: v(0.0, 0.5, 4.4), to: v(0.03, -0.1, 0.0), wide: 0.28, sun: v(-0.7, 0.9, 1.0), fill: 0.16, rim: 0.15, back: |u, w| 0.03 + 0.26 * (-((w + 0.04) * 3.2).abs()).exp() * (1.0 - 0.5 * u * u), ..room(map) })
}
/// Made of tin, walks when it is wound up.
fn robot() -> Art {
    fn map(p: V) -> (f32, Stuff) {
        let o = p; let p = pose(p, 0.5, 0.0, 0.0); let q = p.both(); let z = p.z;
        // the head: eyes, a grille, a lamp on a spring, ears
        let h = p - v(0.0, 0.52, 0.0); let hq = h.both(); let mut head = block(h, v(0.4, 0.3, 0.3), 0.05); let mouth = box2(h.x, h.y + 0.17, 0.22, 0.065, 0.02); head = cut(head, thick(mouth, z - 0.3, 0.03, 0.0)); let teeth = both(thick(mouth, z - 0.29, 0.02, 0.0), every(h.x, 0.075, -0.15, 0.15).abs() - 0.016); let e = hq - v(0.17, 0.06, 0.3); let rims = ring(e, 0.125, 0.036); let eyes = both(ball(e + v(0.0, 0.0, 0.08), 0.13), e.x.hypot(e.y) - 0.1);
        let ear = axle(hq - v(0.42, 0.02, 0.0), 0.13, 0.05, 0.02).min(axle(hq - v(0.5, 0.02, 0.0), 0.06, 0.06, 0.01)); let coil = v(p.x, 0.0, z); let coil = coil.len() - 0.045 - 0.014 * (p.y * 150.0).sin(); let coil = both(coil, (p.y - 0.9).abs() - 0.09) * 0.5; let bulb = ball(p - v(0.0, 1.03, 0.0), 0.07);
        // the body: a gauge, three buttons, rivets
        let b = p - v(0.0, -0.22, 0.0); let body = block(b, v(0.47, 0.38, 0.29), 0.05); let panel = box2(b.x, b.y - 0.03, 0.36, 0.25, 0.04); let plate = thick(panel, z - 0.29, 0.03, 0.012); let (gx, gy) = (b.x + 0.15, b.y - 0.06); let dial = coin(v(gx, gy, z - 0.32), 0.14, 0.015, 0.0); let bezel = ring(v(gx, gy, z - 0.325), 0.145, 0.022); let needle = line2(gx, gy, [0.0, -0.04], [0.07, 0.08], 0.012) < 0.0; let ticks = { let (a, c) = around(gx, gy + 0.03, 14.0); a > 0.095 && c.abs() < 0.008 && gy > -0.04 }; let knob = coin(v(b.x - 0.2, every(b.y - 0.06, 0.1, -0.1, 0.1), z - 0.33), 0.034, 0.03, 0.012); let rivet = ball(v(b.x.abs() - 0.42, b.y.abs() - 0.33, z - 0.29), 0.022); let slot = box2(b.x + 0.15, b.y + 0.15, 0.12, 0.018, 0.018);
        let neck = drum(p - v(0.0, 0.19, 0.0), 0.17, 0.06, 0.02);
        // arms of rings, hands that grip; one is up
        let up = p.x > 0.0; let s = q - v(0.56, 0.0, 0.0); let a = if up { s.rz(-2.55) } else { s.rz(-0.22) }; let arm = both(a.x.hypot(a.z) - 0.085 - 0.016 * (a.y * 75.0).sin(), (a.y + 0.26).abs() - 0.24) * 0.6; let joint = ball(s, 0.13); let g = a - v(0.0, -0.62, 0.0); let hand = both((g.x.hypot(g.y) - 0.115).abs() - 0.035, g.z.abs() - 0.07).max(-both(g.x.abs() - 0.06, g.y)); let cuff = drum(a - v(0.0, -0.49, 0.0), 0.11, 0.035, 0.01);
        let legs = block(q - v(0.23, -0.74, 0.0), v(0.14, 0.18, 0.15), 0.03).min(block(q - v(0.23, -0.95, 0.06), v(0.19, 0.09, 0.28), 0.05));
        let floor = drum(o - v(0.0, -1.1, 0.0), 1.12, 0.05, 0.015); let pool = 0.62 * step(1.3, 0.3, o.x.hypot(o.z));
        let face = if needle || ticks || gx.hypot(gy) > 0.14 { of(0.03) } else { of(0.95) };
        let dark = Stuff { base: 0.08, ..PLASTIC }; let tin = near((head.min(body).min(legs).min(arm).min(hand).min(coil), TIN), (bezel.min(rivet).min(neck).min(joint).min(cuff), CHROME)); let light = near((eyes.min(bulb).min(knob), LAMP), (dial, face)); let paint = near((teeth.min(thick(slot, z - 0.3, 0.025, 0.0)), Stuff { base: 0.9, ..PLASTIC }), (plate, Stuff { base: 0.1, metal: 0.12, gloss: 50.0, glow: 0.0 }));
        near(near(tin, light), near(paint, near((ear.min(rims), dark), (floor, of(pool)))))
    }
    Art::Solid(Room { eye: v(0.0, 0.7, 4.6), to: v(0.04, -0.04, 0.0), wide: 0.285, sun: v(-0.5, 0.7, 1.0), fill: 0.22, back: |_, _| 0.02, ..room(map) })
}
