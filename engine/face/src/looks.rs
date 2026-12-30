//! The looks. Each is a kind of picture that exists: what a one-bit display, a tube, a night camera, a printing press or a pen makes of what is in front of it.
//! `own`: it brings its own colours, and none is offered beside it.
use crate::{Ink, Photo, tone::{Tone, light}};
use std::f32::consts::{PI, TAU};

pub struct Look { pub id: &'static str, pub own: bool, /// the colour it is shown in before anybody chose one
    pub ink: &'static str, pub(crate) draw: fn(&mut Sheet, &Ink, &Photo) }
const fn l(id: &'static str, own: bool, ink: &'static str, draw: fn(&mut Sheet, &Ink, &Photo)) -> Look { Look { id, own, ink, draw } }
pub const LOOKS: [Look; 22] = [
    l("dots", false, "ink", dots), l("screen", true, "blue", screen), l("mac", false, "paper", mac), l("glow", false, "ice", glow), l("night", true, "green", night), l("print", false, "pink", print), l("lines", false, "ink", lines),
    l("chrome", true, "ink", chrome), l("code", false, "green", code), l("glitch", true, "ink", glitch), l("heat", true, "red", heat), l("wire", false, "ice", wire), l("riso", true, "pink", riso), l("pocket", true, "lime", pocket), l("melt", false, "violet", melt),
    l("target", false, "ice", target), l("contour", false, "blue", contour), l("led", false, "red", led), l("spiral", false, "paper", spiral), l("ascii", false, "ink", ascii), l("xray", false, "ice", xray), l("blocks", false, "violet", blocks),
];

pub struct Sheet<'a> { pub px: &'a mut [u8], pub side: usize }
type C = [f32; 3];
impl Sheet<'_> {
    /// Every point, by where it is: 0 to 1 each way.
    fn each(&mut self, f: impl Fn(f32, f32) -> C) { let n = self.side; for (i, p) in self.px.chunks_exact_mut(4).enumerate() { let c = f(((i % n) as f32 + 0.5) / n as f32, ((i / n) as f32 + 0.5) / n as f32); for (o, v) in p.iter_mut().zip(c) { *o = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8; } } }
}
fn c(v: [u8; 3]) -> C { v.map(|v| v as f32 / 255.0) }
fn mix(a: C, b: C, k: f32) -> C { let k = k.clamp(0.0, 1.0); [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k] }
fn add(a: C, b: C, k: f32) -> C { [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k] }
fn times(a: C, k: f32) -> C { a.map(|v| v * k) }
fn step(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// Along a row of colours, evenly spaced.
fn along(row: &[C], t: f32) -> C { let t = t.clamp(0.0, 1.0) * (row.len() - 1) as f32; let i = (t as usize).min(row.len() - 2); mix(row[i], row[i + 1], t - i as f32) }
fn hex(v: u32) -> C { c([(v >> 16) as u8, (v >> 8) as u8, v as u8]) }
/// The same for the same place, always.
fn noise(x: usize, y: usize, k: u32) -> f32 { let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ k.wrapping_mul(0xc2b2_ae3d); h ^= h >> 15; h = h.wrapping_mul(0x2c1b_3c6d); h ^= h >> 12; h = h.wrapping_mul(0x297a_2d39); h ^= h >> 15; (h >> 8) as f32 / 16_777_216.0 }
/// How much of a point `far` inside an edge is painted, where a point is `px` wide. In quarters: nobody sees more, and the file is a third.
fn edge(far: f32, px: f32) -> f32 { ((far / px + 0.5).clamp(0.0, 1.0) * 4.0).round() / 4.0 }
fn bayer(x: usize, y: usize, bits: u32) -> f32 { let (x, y) = (x as u32, y as u32); let mut v = 0; for b in 0..bits { let (i, j) = (x >> b & 1, y >> b & 1); v |= ((i ^ j) << 1 | j) << (2 * (bits - 1 - b)); } (v as f32 + 0.5) / (1 << (2 * bits)) as f32 }
/// Which cell of `n`, and where in it.
fn cell(u: f32, n: usize) -> (usize, f32) { let v = u * n as f32; ((v as usize).min(n - 1), v.fract()) }
fn ground(k: &Ink) -> (C, C, C) { (c(k.paper), c(k.ink), c(k.too)) }
/// Is the ground the light one? Then what is dark in the picture is what is drawn.
fn light_paper(k: &Ink) -> bool { light(c(k.paper)) > light(c(k.ink)) }
/// How much ink a light place takes.
fn inked(k: &Ink, v: f32) -> f32 { if light_paper(k) { 1.0 - v } else { v } }

/// A one-bit display: every cell on or off, laid through the screen the landing has.
fn dots(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 80; let t = Tone::of(p, N).crisp(0.9); let (paper, ink, _) = ground(k); let fine = s.side >= N * 5; let on: Vec<bool> = (0..N * N).map(|i| inked(k, t.v[i]) * 1.04 - 0.02 > bayer(i % N, i / N, 3)).collect();
    s.each(|u, v| { let ((x, a), (y, b)) = (cell(u, N), cell(v, N)); if !on[y * N + x] { return paper; } if fine && (a > 0.86 || b > 0.86) { mix(ink, paper, 0.42) } else { ink } });
}
/// The first Macintosh: what a cell is off by is handed on to those beside it, and a quarter of it is dropped.
fn mac(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 160; let mut t = Tone::of(p, N).crisp(1.1); let (paper, ink, _) = ground(k); let mut on = vec![false; N * N];
    for y in 0..N { for x in 0..N { let was = t.v[y * N + x]; let lit = was > 0.5; on[y * N + x] = lit != light_paper(k); let off = (was - lit as u8 as f32) / 8.0; for (dx, dy) in [(1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (0, 2)] { let (x, y) = (x as isize + dx, y + dy); if x >= 0 && (x as usize) < N && y < N { t.v[y * N + x as usize] += off; } } } }
    s.each(|u, v| if on[cell(v, N).0 * N + cell(u, N).0] { ink } else { paper });
}
/// A tube photographed from too near: its stripes, the waves they make with the camera's own, and the light that runs over the edges.
fn screen(s: &mut Sheet, _: &Ink, p: &Photo) {
    const N: usize = 160; let t = Tone::of(p, N).crisp(0.6); let halo = t.soft(5); let row = [hex(0x02041c), hex(0x0a16a8), hex(0x1f4dff), hex(0x7fb8ff), hex(0xf4faff)];
    s.each(|u, v| {
        let (x, y) = (u - 0.5, v - 0.5); let r = x * x + y * y; let (u, v) = (0.5 + x * (1.0 + r * 0.12), 0.5 + y * (1.0 + r * 0.12)); let l = t.at(u, v) * 0.88 + halo.at(u, v) * 0.22;
        let wave = 0.5 + 0.5 * ((u * 23.0 + (v * 5.0).sin() * 1.3) * TAU * 0.5).sin() * ((v * 17.0 + (u * 4.0).cos() * 1.5) * TAU * 0.5).sin(); let stripe = (u * 110.0).fract(); let line = 0.86 + 0.14 * (v * 160.0 * TAU).cos(); let base = along(&row, l * 0.94 + 0.04);
        let tri = [step(0.5, 0.0, (stripe - 0.17).abs() * 1.7), step(0.5, 0.0, (stripe - 0.5).abs() * 1.7), step(0.5, 0.0, (stripe - 0.83).abs() * 1.7)]; let mut o = [0.0; 3]; for n in 0..3 { o[n] = base[n] * (0.62 + 0.62 * tri[n]) * line * (0.9 + 0.2 * wave); } times(add(o, hex(0x2038ff), halo.at(u, v) * 0.16), 1.06 - r * 0.8)
    });
}
/// Light that is too much for the film: it blooms, small crosses stand where it is brightest, and here and there the file is broken.
fn glow(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 160; let t = Tone::of(p, N).crisp(0.7); let (near, far) = (t.soft(3), t.soft(13)); let (paper, ink, too) = ground(k); let lit = light_paper(k); let seen = |x: isize, y: isize| { let v = t.get(x, y); if lit { 1.0 - v } else { v } };
    let mut stars = vec![]; for y in (6..N - 6).step_by(9) { for x in (6..N - 6).step_by(9) { let (x, y) = (x + (noise(x, y, 1) * 8.0) as usize, y + (noise(x, y, 2) * 8.0) as usize); if noise(x, y, 3) < 0.42 && seen(x as isize, y as isize) > 0.62 { stars.push((x as f32, y as f32, 1.5 + noise(x, y, 4) * 5.0)); } } }
    let broken = |x: usize, y: usize| noise(x / 16, y / 5, 7) > 0.955;
    s.each(|u, v| {
        let ((x, _), (y, _)) = (cell(u, N), cell(v, N)); let (bx, by) = if broken(x, y) { (((x / 5) * 5 + 2) as f32 / N as f32, ((y / 5) * 5 + 2) as f32 / N as f32) } else { (u, v) }; let of = |t: &Tone| { let v = t.at(bx, by); if lit { 1.0 - v } else { v } };
        let l = (of(&t) - 0.12).max(0.0) * 1.12; let mut o = add(mix(paper, ink, l), [too[0] - paper[0], too[1] - paper[1], too[2] - paper[2]], (of(&near) * 0.32 + of(&far) * 0.42 - 0.1).max(0.0) * (1.0 - l)); let (px, py) = (u * N as f32, v * N as f32);
        for (sx, sy, r) in &stars { let (dx, dy) = ((px - sx).abs(), (py - sy).abs()); if dx.min(dy) < 0.42 && dx.max(dy) < *r { o = mix(o, ink, 1.0 - dx.max(dy) / r); } } let g = (noise((u * 160.0) as usize, (v * 160.0) as usize, 9) - 0.5) * 0.07; o.map(|v| v + g)
    });
}
/// A camera that sees in the dark.
fn night(s: &mut Sheet, _: &Ink, p: &Photo) {
    const N: usize = 160; let t = Tone::of(p, N).crisp(0.8); let halo = t.soft(8); let row = [hex(0x010a04), hex(0x06401c), hex(0x1fae52), hex(0x8dffa6), hex(0xf3fff0)];
    s.each(|u, v| { let r = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt(); let l = t.at(u, v) * 0.86 + halo.at(u, v) * 0.3 - 0.05; let g = (noise((u * 160.0) as usize, (v * 160.0) as usize, 5) - 0.5) * 0.1; let line = 0.9 + 0.1 * (v * 120.0 * TAU).cos(); times(along(&row, l + g), line * (1.08 - step(0.36, 0.74, r) * 0.8)) });
}
fn screened(u: f32, v: f32, n: f32, turn: f32) -> (f32, f32, f32) { let (a, b) = (turn.sin(), turn.cos()); let (x, y) = ((u * b - v * a) * n, (u * a + v * b) * n); let (i, j) = (x.floor() + 0.5, y.floor() + 0.5); (((x - i).powi(2) + (y - j).powi(2)).sqrt(), (i * b + j * a) / n, (-i * a + j * b) / n) }
/// How far a dot reaches that covers `k` of its cell.
fn reach(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); if k < 0.72 { (k / PI).sqrt() } else { 0.479 + (k - 0.72) / 0.28 * 0.25 } }
/// Round dots, larger where there is more ink, as a cheap poster has them.
fn print(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: f32 = 46.0; let t = Tone::of(p, 80).crisp(1.0); let (paper, ink, _) = ground(k); let px = N / s.side as f32;
    s.each(|u, v| { let (d, x, y) = screened(u, v, N, PI / 4.0); mix(paper, ink, edge(reach(inked(k, t.at(x, y))) - d, px)) });
}
/// Lines of one pen that get thicker where it is dark and give way to what is there, as on a banknote.
fn lines(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: f32 = 44.0; let t = Tone::of(p, 160).crisp(0.8); let bend = t.soft(6); let (paper, ink, _) = ground(k); let px = N / s.side as f32;
    s.each(|u, v| { let y = (v + (bend.at(u, v) - 0.5) * 0.055) * N; let d = (y.fract() - 0.5).abs(); let w = inked(k, t.at(u, v)); mix(paper, ink, edge(0.045 + w * w * 0.47 - d, px)) });
}
/// Poured metal: the light places are raised, and what one sees is the room in them.
fn chrome(s: &mut Sheet, _: &Ink, p: &Photo) {
    const N: usize = 160; let raw = Tone::of(p, N); let t = raw.soft(2); let wide = t.soft(6); let room = [hex(0x05060a), hex(0x3a4358), hex(0xf7fbff), hex(0xaab6cc), hex(0x1a2030), hex(0x6f7d99), hex(0xffffff), hex(0x8fa2c4), hex(0x0a0c14)];
    s.each(|u, v| {
        let e = 1.6 / N as f32; let g = |t: &Tone| [t.at(u + e, v) - t.at(u - e, v), t.at(u, v + e) - t.at(u, v - e)]; let (a, b) = (g(&t), g(&wide)); let (gx, gy) = (a[0] * 3.0 + b[0] * 7.0, a[1] * 3.0 + b[1] * 7.0); let h = 1.0 / (1.0 + gx * gx + gy * gy).sqrt();
        let look = 0.5 + gy * h * 0.44 + gx * h * 0.2 + (wide.at(u, v) - 0.5) * 0.62; let shine = step(0.86, 1.0, (gx * -0.5 + gy * -0.75) * h + 0.32); add(mix(along(&room, look), [raw.at(u, v); 3], 0.16), [1.0; 3], shine * 0.7)
    });
}
// Letters of five by seven points, a row a number.
const RAMP: [[u8; 7]; 10] = [[0; 7], [0, 0, 0, 0, 0, 0, 4], [0, 0, 4, 0, 0, 4, 0], [0, 0, 0, 14, 0, 0, 0], [0, 0, 31, 0, 31, 0, 0], [0, 4, 4, 31, 4, 4, 0], [0, 21, 14, 31, 14, 21, 0], [10, 31, 10, 10, 31, 10, 0], [25, 26, 2, 4, 8, 11, 19], [14, 17, 23, 21, 23, 16, 15]];
const SIGNS: [[u8; 7]; 12] = [[14, 17, 19, 21, 25, 17, 14], [4, 12, 4, 4, 4, 4, 14], [31, 1, 2, 4, 8, 16, 31], [0, 31, 1, 6, 4, 8, 16], [4, 31, 17, 1, 2, 4, 8], [2, 4, 12, 20, 4, 4, 4], [31, 4, 4, 4, 4, 4, 31], [8, 31, 9, 9, 9, 17, 2], [4, 31, 4, 31, 4, 4, 4], [21, 21, 1, 2, 2, 4, 8], [16, 16, 24, 20, 16, 16, 16], [0, 14, 0, 0, 31, 0, 0]];
const DIGITS: [[u8; 7]; 10] = [SIGNS[0], SIGNS[1], [14, 17, 1, 2, 4, 8, 31], [30, 1, 1, 14, 1, 1, 30], [2, 6, 10, 18, 31, 2, 2], [31, 16, 30, 1, 1, 17, 14], [6, 8, 16, 30, 17, 17, 14], [31, 1, 2, 4, 8, 8, 8], [14, 17, 17, 14, 17, 17, 14], [14, 17, 17, 15, 1, 2, 12]];
/// Is this point of a letter's cell (six by eight) in the letter?
fn in_letter(g: &[u8; 7], a: f32, b: f32) -> bool { let (x, y) = ((a * 6.0) as usize, (b * 8.0) as usize); x < 5 && y < 7 && g[y] >> (4 - x) & 1 == 1 }
/// What a printer without pictures makes of it.
fn ascii(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 40; let t = Tone::of(p, 80).crisp(1.2); let (paper, ink, too) = ground(k); let rows = 30; let of = |x: usize, y: usize| inked(k, t.at((x as f32 + 0.5) / N as f32, (y as f32 + 0.5) / rows as f32));
    s.each(|u, v| { let ((x, a), (y, b)) = (cell(u, N), cell(v, rows)); let l = of(x, y); if in_letter(&RAMP[((l * 10.4) as usize).min(9)], a, b) { mix(too, ink, 0.35 + l * 0.8) } else { mix(paper, ink, l * l * 0.13) } });
}
/// Signs that fall down a black glass, bright where the picture is.
fn code(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 40; let rows = 30; let t = Tone::of(p, 80).crisp(1.0); let halo = t.soft(4); let (paper, ink, too) = ground(k); let dark = !light_paper(k);
    s.each(|u, v| { let ((x, a), (y, b)) = (cell(u, N), cell(v, rows)); let l = inked(k, t.at((x as f32 + 0.5) / N as f32, (y as f32 + 0.5) / rows as f32)); let fall = (noise(x, 0, 11) + y as f32 / rows as f32 * (0.7 + noise(x, 1, 11) * 0.6)).fract(); let l = l * (0.7 + 0.42 * fall) + 0.05 * fall; let back = mix(paper, too, inked(k, halo.at(u, v)) * if dark { 0.3 } else { 0.16 });
        if in_letter(&SIGNS[(noise(x, y, 12) * 12.0) as usize % 12], a, b) { if l > 0.8 && dark { mix(ink, [1.0; 3], (l - 0.8) * 3.0) } else { mix(back, if l < 0.4 { too } else { ink }, 0.06 + l * 1.25) } } else { back } });
}
/// A file that came through a bad line: rows that slipped, colours that lie beside each other, pieces from somewhere else.
fn glitch(s: &mut Sheet, _: &Ink, p: &Photo) {
    const N: usize = 160; let t = Tone::of(p, N).crisp(0.6); let coloured = |u: f32, v: f32| { let c = p.at(u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), 1.0 / N as f32); let (l, m) = (light(c), t.at(u, v)); c.map(|v| (v - l) * 1.25 + m) };
    let slip = |y: usize| { let band = y / 4; if noise(band / 3, 0, 21) > 0.7 { (noise(band, 1, 21) - 0.5) * 0.2 } else if noise(band, 2, 21) > 0.9 { (noise(band, 3, 21) - 0.5) * 0.42 } else { 0.0 } };
    s.each(|u, v| {
        let (y, _) = cell(v, N); let (x, _) = cell(u, N); let go = slip(y); let split = 0.013 + go.abs() * 0.12; let (bx, by) = (x / 20, y / 6); let alien = noise(bx, by, 23) > 0.965; let v2 = if alien { (v + noise(bx, by, 24)).fract() } else { v }; let at = |d: f32| coloured((u + go + d).rem_euclid(1.0), v2);
        let mut o = [at(-split)[0], at(0.0)[1], at(split)[2]]; if alien { let h = [hex(0xff2d78), hex(0x18e0ff), hex(0x2b2bff), hex(0xd6ff1f)][(noise(bx, by, 25) * 4.0) as usize % 4]; let l = light(o); o = mix(times(h, 0.25), h, l * 1.5); } let line = if y % 2 == 0 { 1.04 } else { 0.9 }; times(o, line).map(|c| c + (noise((u * 160.0) as usize, y, 26) - 0.5) * 0.04)
    });
}
/// How warm it is, by a camera that sees only that.
fn heat(s: &mut Sheet, _: &Ink, p: &Photo) {
    let t = Tone::of(p, 160); let near = t.soft(2); let row = [hex(0x05031a), hex(0x2a0a8c), hex(0x8a12b8), hex(0xe8265f), hex(0xff7a18), hex(0xffd42a), hex(0xfffbe0)];
    s.each(|u, v| { let l = near.at(u, v) * 0.8 + t.at(u, v) * 0.2; add(along(&row, l * 0.98 + 0.02), [1.0; 3], (noise((u * 160.0) as usize, (v * 160.0) as usize, 31) - 0.5) * 0.05) });
}
/// Only where one thing ends and the next begins, in one bent tube.
fn wire(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 160; let t = Tone::of(p, N).soft(1); let line = thin(&t, 0.05); let (near, far) = (line.soft(1), line.soft(5)); let (paper, ink, too) = ground(k); let dark = !light_paper(k);
    s.each(|u, v| { let l = near.at(u, v) * 2.6; if dark { let o = add(mix(paper, too, t.at(u, v) * 0.16), too, far.at(u, v) * 2.4); mix(o, mix(ink, [1.0; 3], 0.45), l - 0.12) } else { mix(paper, ink, l) } });
}
/// The lines of a drawing: where it is steepest across itself, one cell wide.
fn thin(t: &Tone, least: f32) -> Tone {
    let n = t.n; let steep: Vec<([f32; 2], f32)> = (0..n * n).map(|i| { let g = t.slope((i % n) as isize, (i / n) as isize); (g, g[0].hypot(g[1])) }).collect(); let at = |x: isize, y: isize| if x < 0 || y < 0 || x >= n as isize || y >= n as isize { 0.0 } else { steep[y as usize * n + x as usize].1 };
    let v = (0..n * n).map(|i| { let ([gx, gy], m) = steep[i]; let (x, y) = ((i % n) as isize, (i / n) as isize); if m < least || x == 0 || y == 0 || x == n as isize - 1 || y == n as isize - 1 { return 0.0; } let (dx, dy) = ((gx / m).round() as isize, (gy / m).round() as isize); if m >= at(x + dx, y + dy) && m > at(x - dx, y - dy) { step(least, least * 3.5, m) } else { 0.0 } }).collect(); Tone { n, v }
}
/// Two inks, one after the other, and the second sheet never lies quite where the first did.
fn riso(s: &mut Sheet, _: &Ink, p: &Photo) {
    const N: f32 = 58.0; let t = Tone::of(p, 80).crisp(0.9); let (paper, pink, blue) = (hex(0xf6f0e4), hex(0xff4f8b), hex(0x2447d8)); let px = N / s.side as f32;
    s.each(|u, v| { let ink = |o: C, c: C, k: f32| { [o[0] * (1.0 - k + k * c[0]), o[1] * (1.0 - k + k * c[1]), o[2] * (1.0 - k + k * c[2])] }; let (d, x, y) = screened(u - 0.008, v + 0.006, N, 1.309); let a = edge(reach(step(0.98, 0.3, t.at(x, y))) - d, px); let (d, x, y) = screened(u, v, N, 0.785); let b = edge(reach(step(0.6, 0.06, t.at(x, y))) - d, px); ink(ink(paper, pink, a), blue, b) });
}
/// Four greens, all that a pocket console had, and its camera made faces of them.
fn pocket(s: &mut Sheet, _: &Ink, p: &Photo) {
    const N: usize = 80; let t = Tone::of(p, N).crisp(1.0); let four = [hex(0x0f380f), hex(0x306230), hex(0x8bac0f), hex(0xc8dc3c)]; let fine = s.side >= N * 5; let of: Vec<usize> = (0..N * N).map(|i| ((t.v[i] * 3.0 + bayer(i % N, i / N, 2) * 0.98) as usize).min(3)).collect();
    s.each(|u, v| { let ((x, a), (y, b)) = (cell(u, N), cell(v, N)); let o = four[of[y * N + x]]; if fine && (a > 0.85 || b > 0.85) { mix(o, four[3], 0.16) } else { o } });
}
/// The light runs down: in every column what is bright is put in order.
fn melt(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 160; let mut t = Tone::of(p, N).crisp(0.5); let (paper, ink, too) = ground(k); let (a, b) = if light_paper(k) { (ink, paper) } else { (paper, ink) }; let row = [a, mix(a, too, 0.7), mix(too, b, 0.35), b];
    for x in 0..N { let least = 0.38 + noise(x / 3, 0, 51) * 0.22; let mut y = 0; while y < N { if t.v[y * N + x] < least { y += 1; continue; } let from = y; let most = 14 + (noise(x / 2, from / 9, 52) * 90.0) as usize; while y < N && t.v[y * N + x] >= least * 0.72 && y - from < most { y += 1; } let mut run: Vec<f32> = (from..y).map(|y| t.v[y * N + x]).collect(); run.sort_by(|a, b| b.total_cmp(a)); let long = run.len(); for (n, v) in run.into_iter().enumerate() { let y = from + n; let was = t.v[y * N + x]; t.v[y * N + x] = if long > 8 { v * 0.82 + was * 0.18 } else { was }; } } }
    s.each(|u, v| along(&row, t.v[cell(v, N).0 * N + cell(u, N).0]));
}
/// Somebody was found by a machine: boxes round what it holds for something, and its numbers.
fn target(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 160; let t = Tone::of(p, N).crisp(1.0); let (paper, ink, too) = ground(k); let (a, b) = if light_paper(k) { (ink, paper) } else { (paper, ink) }; let row = [a, mix(a, too, 0.75), mix(too, b, 0.5), b]; let mark = if light_paper(k) { ink } else { [1.0; 3] };
    // where there is most to see: the busiest places, away from each other
    let busy: Vec<f32> = (0..256).map(|i| { let (x, y) = (i % 16 * 10 + 5, i / 16 * 10 + 5); let mut m = 0.0; for dy in -4..5 { for dx in -4..5 { let g = t.slope(x as isize + dx, y as isize + dy); m += g[0].hypot(g[1]); } } let r = ((x as f32 - 80.0).powi(2) + (y as f32 - 80.0).powi(2)).sqrt(); m * step(74.0, 30.0, r) }).collect();
    let mut boxes: Vec<[f32; 3]> = vec![]; let mut left: Vec<usize> = (0..256).collect(); left.sort_by(|a, b| busy[*b].total_cmp(&busy[*a])); for i in left { let (x, y) = ((i % 16 * 10 + 5) as f32, (i / 16 * 10 + 5) as f32); if boxes.iter().all(|b| (b[0] - x).abs().max((b[1] - y).abs()) > 30.0) { boxes.push([x, y, [17.0, 11.0, 8.0, 13.0][boxes.len()]]); if boxes.len() == 4 { break; } } }
    s.each(|u, v| {
        let (x, y) = (u * N as f32, v * N as f32); let l = t.at(u, v); let band = (l * 6.0).floor() / 5.0; let mut o = along(&row, band * 0.8 + l * 0.2); if (y as usize).is_multiple_of(3) { o = times(o, 0.9); }
        for (n, [cx, cy, r]) in boxes.iter().enumerate() {
            let (dx, dy) = ((x - cx).abs(), (y - cy).abs()); let on = dx.max(dy) - r; if on.abs() < 0.55 && (n > 0 || dx.min(dy) > r * 0.45) { o = mark; } if n == 0 { if dx.min(dy) < 0.45 && dx.max(dy) < 3.5 { o = mark; } } else { let from = &boxes[0]; let (ax, ay, bx, by) = (from[0], from[1], *cx, *cy); let (vx, vy) = (bx - ax, by - ay); let len = vx.hypot(vy); let along = ((x - ax) * vx + (y - ay) * vy) / len; let off = ((x - ax) * vy - (y - ay) * vx).abs() / len; if off < 0.35 && along > from[2] * 1.2 && along < len - r * 1.2 { o = mix(o, mark, 0.75); } }
            let (tx, ty) = (x - (cx + r + 2.0), y - (cy - r)); if tx >= 0.0 && tx < 18.0 && (0.0..8.0).contains(&ty) { let d = (tx / 6.0) as usize; if in_letter(&DIGITS[(noise(n, d, 61) * 10.0) as usize % 10], (tx / 6.0).fract(), ty / 8.0) { o = mark; } }
        } o
    });
}
/// The heights of a map.
fn contour(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 160; const L: f32 = 9.0; let t = Tone::of(p, N).soft(2); let (paper, ink, _) = ground(k); let e = 1.0 / s.side as f32;
    s.each(|u, v| { let h = t.at(u, v) * L; let g = ((t.at(u + e, v) - t.at(u - e, v)).hypot(t.at(u, v + e) - t.at(u, v - e)) * L / 2.0).max(1e-4); let d = (h - h.round()).abs() / g * e; let thick = if (h.round() as i32) % 3 == 0 { 0.0052 } else { 0.0028 }; let on = edge(thick - d, e) * step(0.004, 0.02, g / e / 100.0 + 0.004); mix(mix(paper, ink, (t.at(u, v) * L).round() / L * 0.12), ink, on) });
}
/// A wall of lamps.
fn led(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 48; let t = Tone::of(p, N).crisp(0.9); let halo = t.soft(2); let (paper, ink, too) = ground(k); let dark = !light_paper(k); let off = if dark { mix(paper, too, 0.14) } else { mix(paper, ink, 0.1) }; let px = N as f32 / s.side as f32;
    s.each(|u, v| { let ((x, a), (y, b)) = (cell(u, N), cell(v, N)); let l = inked(k, t.v[y * N + x]); let d = (a - 0.5).hypot(b - 0.5); let lamp = if l < 0.5 { mix(off, too, l * 2.0) } else { mix(too, ink, l * 2.0 - 1.0) }; let lamp = if dark { mix(lamp, [1.0; 3], step(0.3, 0.0, d) * step(0.7, 1.0, l) * 0.7) } else { lamp }; mix(if dark { mix(paper, too, inked(k, halo.at(u, v)).powi(2) * 0.4) } else { paper }, lamp, edge(0.4 - d, px)) });
}
/// One line from the middle to the edge, and nothing else.
fn spiral(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: f32 = 34.0; let t = Tone::of(p, 160).crisp(0.9); let (paper, ink, _) = ground(k); let px = 2.0 * N / s.side as f32 * 0.72;
    s.each(|u, v| { let (x, y) = (u - 0.5, v - 0.5); let r = x.hypot(y) * 2.0 / 1.42 * N * 1.0; let turn = r - y.atan2(x) / TAU; let d = (turn - turn.round()).abs(); let w = inked(k, t.at(u, v)); mix(paper, ink, edge(0.05 + w * w * 0.44 - d, px)) });
}
/// Seen through: what is light is dark and the other way about, with light behind it.
fn xray(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 160; let t = Tone::of(p, N).crisp(0.7); let halo = t.soft(9); let (paper, ink, too) = ground(k); let (a, b) = if light_paper(k) { (ink, paper) } else { (paper, ink) }; let row = [a, mix(a, too, 0.55), mix(too, b, 0.45), b];
    s.each(|u, v| { let g = t.slope((u * N as f32) as isize, (v * N as f32) as isize); let l = 1.0 - t.at(u, v); let rim = (g[0].hypot(g[1]) * 1.6).min(0.7); add(along(&row, l * 0.74 * (1.0 - step(0.5, 0.75, (u - 0.5).hypot(v - 0.5)) * 0.6) + rim), too, (1.0 - halo.at(u, v)) * 0.12) });
}
/// So few cells that one has to know who it is. A photo keeps its colours, as few of them as fit.
fn blocks(s: &mut Sheet, k: &Ink, p: &Photo) {
    const N: usize = 32; let t = Tone::of(p, N).crisp(1.1); let (paper, ink, too) = ground(k); let (a, b) = if light_paper(k) { (ink, paper) } else { (paper, ink) }; let row = [a, mix(a, too, 0.8), mix(too, b, 0.45), b];
    let of: Vec<C> = (0..N * N).map(|i| { let (x, y) = (i % N, i / N); let l = ((t.v[i] * 4.0 + (bayer(x, y, 1) - 0.5) * 0.7).round() / 4.0).clamp(0.0, 1.0); along(&row, l) }).collect();
    s.each(|u, v| { let ((x, a), (y, b)) = (cell(u, N), cell(v, N)); let o = of[y * N + x]; if a < 0.1 || b < 0.1 { times(o, 1.12) } else if a > 0.9 || b > 0.9 { times(o, 0.84) } else { o } });
}
