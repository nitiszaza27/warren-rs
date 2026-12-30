//! 1998: a home page somebody made at night. Stars behind everything, purple lace, borders in two tones that pretend to
//! stand up from the glass, a bar of fire for a line, and the moon.
use super::*;
use crate::pen::Spin;

const PURPLE: u32 = 0x5b00a8;
const NIGHT: u32 = 0x0a0014;
/// What that browser made of `ridge #7b3fb0`: the side the light falls on, and the other.
const LIT: u32 = 0xb25bff;
const DIM: u32 = 0x40215c;
/// The one picture of the fire that is shown: twelve of them moving would keep every list awake.
const FIRE: [f32; 2] = [12.0, 3.0];

/// Dark enough for white letters, however far the colours were turned.
fn deep(c: [f32; 4]) -> [f32; 4] { let lin = |v: f32| v.powf(2.2); let l = 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]); let k = (0.15 / l.max(0.001)).powf(1.0 / 2.2).min(1.0); [c[0] * k, c[1] * k, c[2] * k, c[3]] }
/// A border `k` wide, lit from the top left; the other way round it is pressed in.
fn bevel(pen: &mut Pen, [x, y, w, h]: [f32; 4], k: f32, lit: [f32; 4], dim: [f32; 4], turn: Spin) { if turn.is_none() { for (n, b) in sides([x, y, w, h], k).into_iter().enumerate() { pen.flat(b, if n % 2 == 0 { lit } else { dim }, 0.0, 0, 0.0, None); } return; } pen.flat([x, y, w, h], dim, 0.0, 0, k, turn); pen.flat([x, y, w - k, k], lit, 0.0, 0, 0.0, turn); pen.flat([x, y, k, h - k], lit, 0.0, 0, 0.0, turn); }
/// `ridge`: up on the outside, down again on the inside.
fn ridge(pen: &mut Pen, s: &Suit, r: [f32; 4], k: f32, turn: Spin) { let (lit, dim) = (s.dye(LIT), s.dye(DIM)); bevel(pen, r, k, lit, dim, turn); bevel(pen, within(r, k), k, dim, lit, turn); }
fn within([x, y, w, h]: [f32; 4], k: f32) -> [f32; 4] { [x + k, y + k, w - k * 2.0, h - k * 2.0] }
fn stars(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], from: f32) { let p = a.pic("era/stars.png"); pen.flat(r, [0.0, 0.0, 0.0, 1.0], 0.0, 0, 0.0, None); pen.tile(r, p, [130.0, 130.0, 0.0, from], 0.0, false, s.hue, None); }
/// The lace, with a light behind it: in a strip as narrow as these it is too dark to be seen as what it is.
fn lace(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], from: f32) { let p = a.pic("era/lace98.png"); let c = s.dye(0x8a2be2); pen.flat(r, [0.0, 0.0, 0.0, 1.0], 0.0, 0, 0.0, None); pen.tile(r, p, [120.0, 120.0, 0.0, from], 0.0, false, s.hue, None); pen.flat(r, [c[0], c[1], c[2], 0.24], 0.0, 0, 0.0, None); }
/// The burning bar, `h` high: what is kept of it is its middle.
fn fire(a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) { let p = a.pic("era/firebar.png"); pen.reel([x, y, w, h], p, [156.0, 28.0, 0.0, -((28.0 - h) / 2.0).round()], 0.0, false, s.hue, None, FIRE); }
/// The moon, in a light of their own colour.
fn moon(a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], d: f32) { let p = a.pic("era/moon.png"); pen.art([c[0] - d / 2.0, c[1] - d / 2.0, d, d], p, Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix { bri: 1.12, tint: s.dye(0xd2b2ff), ..Fix::default() }, None, None); }
/// The gargoyle, its feet on `y`. The same picture looks left or right.
fn gargoyle(a: &mut App, pen: &mut Pen, x: f32, y: f32, h: f32, left: bool) { let p = a.pic("era/gargoyle.png"); let w = h * 130.0 / 172.0; pen.art([x, y - h, w, h], p, Some(if left { [1.0, 0.0, -1.0, 1.0] } else { [0.0, 0.0, 1.0, 1.0] }), 0.0, Fix { bri: 1.25, ..Fix::default() }, None, None); }

pub struct Y1998;
impl Cut for Y1998 {
    fn least(&self) -> &'static Least { &Least { id: "1998", called: "1998 โฮมเพจ", page: [include_str!("../../../../eras/1998.json"), include_str!("../../../../eras/1998.phone.json")], paper: NIGHT, ink: 0xe9dcff, accent: LIT, letters: "unifraktur", cloth: Some(("era/lace98.png", [120.0; 2])) } }
    fn albums(&self) -> (&'static str, f32) { ("My Photo Album", 0.0) }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let v = |c: u32| { let c = s.dye(c); [c[0], c[1], c[2]] }; let l = s.dye(LIT);
        Cloth { tone: Tone { paper: s.dye(NIGHT), ink: v(0xe9dcff), soft: v(0xb79fdc), line: [l[0], l[1], l[2], 0.4], lift: s.dye(0x1f0b38) }, accent: s.dye(0xff63d8), mine: [1.0; 3], theirs: v(0xe9dcff), face: Some("tinos-400"), size: 16.0, pad: [13.0, 8.0], round: 0.0 }
    }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { stars(a, pen, s, r, 0.0); }
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, round: f32) { let p = a.pic("era/lace98.png"); let c = s.dye(0x8a2be2); pen.flat(r, [c[0] * 0.24, c[1] * 0.24, c[2] * 0.24, 1.0], round, 0, 0.0, None); let was = pen.op; pen.op *= 0.8; pen.tile(r, p, [120.0 * k, 120.0 * k, all[0] - r[0], all[1] - r[1]], round, false, s.hue, None); pen.op = was; }
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (2.0, s.dye(LIT)) }
    fn charm(&self, a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) { moon(a, pen, s, [x + w - h * 1.1, y + h * 0.5], h * 0.92); gargoyle(a, pen, x + w - h * 0.92, y + h, h * 1.24, true); }
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); bevel(pen, r, 2.0, s.dye(LIT), s.dye(DIM), None); }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        // the night with most of its stars out, lace down the sides
        let [x, y, w, h] = r; let edge = self.edge(w); let n = s.dye(NIGHT); stars(a, pen, s, r, 0.0); pen.flat(r, [n[0], n[1], n[2], 0.55], 0.0, 0, 0.0, None);
        if edge > 0.0 { for (v, line) in [(x, x + edge - 4.0), (x + w - edge, x + w - edge)] { lace(a, pen, s, [v, y, edge, h], 0.0); for (d, c) in [(0.0, LIT), (2.0, DIM)] { pen.flat([line + d, y, 2.0, h], s.dye(c), 0.0, 0, 0.0, None); } } }
    }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        // the night with its stars out and the moon in it, two candles at the foot; where there is room, lace down the sides
        let [x, y, w, h] = r; let edge = self.edge(w); let t = a.breath(); stars(a, pen, s, r, 0.0); let c = s.dye(0x5b1f9e); pen.fade([x, y + h * 0.45, w, h * 0.55], [c[0], c[1], c[2]], [0.0, 0.42], [0.0, 1.0], [0.0, 1.0], 0.0);
        // (as those pictures moved: on and off, a few steps a second)
        let p = a.pic("era/tw_sparkle.png"); let step = (t * 8.0) as u32; for n in 0..16u32 { let k = (step + n * 7) % 22; twinkle(pen, p, [x + w * dice(n, 3), y + h * dice(n, 4)], k, 1.0 + (n % 3 / 2) as f32, 0.1 + s.hue); }
        let d = (w * 0.42).clamp(120.0, 210.0); let m = [x + w - edge - d * 0.62, y + d * 0.72]; pen.glow([m[0] - d * 0.4, m[1] - d * 0.4, d * 0.8, d * 0.8], [0.55, 0.32, 0.9, 0.5], d * 0.4, d * 0.34); moon(a, pen, s, m, d);
        if edge > 0.0 { for (v, line) in [(x, x + edge - 4.0), (x + w - edge, x + w - edge)] { lace(a, pen, s, [v, y, edge, h], 0.0); for (d, c) in [(0.0, LIT), (2.0, DIM)] { pen.flat([line + d, y, 2.0, h], s.dye(c), 0.0, 0, 0.0, None); } } }
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r;
        moon(a, pen, s, [x + w * 0.62, y + h * 0.46], h * 1.05); gargoyle(a, pen, x + w - h * 0.78, y + h - 8.0, h * 0.94, true); fire(a, pen, s, [x, y + h - 14.0, w, 14.0]);
    }
    fn panel(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); ridge(pen, s, r, 2.0, None); bevel(pen, within(r, 6.0), 1.0, s.dye(DIM), s.dye(LIT), None); }
    fn frame(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { ridge(pen, s, r, 3.0, None); within(r, 6.0) }
    fn name(&self, _: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] {
        let k = (size / 38.0).clamp(0.8, 2.0); let look = Look { size: size * 1.08, ..Look::default() }; let under = [(2.0 * k, 2.0 * k, s.dye(0x3a0060)), (k, k, s.dye(0x7a00b8))];
        // (small ones have one shadow, not two)
        let one = small(pen, t, "unifraktur", look, at[2]); words(pen, t, "unifraktur", at, look, &under[usize::from(one)..], s.dye(0xe9dcff), None)
    }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) {
        // a cell of a table: hers sunk into the page, yours a button that stands up from it
        if me { pen.flat(r, deep(s.dye(PURPLE)), 0.0, 0, 0.0, None); bevel(pen, r, 2.0, s.dye(LIT), s.dye(DIM), None); } else { pen.flat(r, s.dye(0x170629), 0.0, 0, 0.0, None); bevel(pen, r, 2.0, s.dye(DIM), s.dye(0x7b3fb0), None); }
    }
    fn head(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; stars(a, pen, s, r, 0.0); fire(a, pen, s, [x, y + h - 8.0, w, 8.0]); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) {
        // the grey box everybody wrote in, in the colours she gave her whole computer
        let [x, y, w, _] = r; pen.flat(r, s.dye(0x2a1146), 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], s.dye(DIM), 0.0, 0, 0.0, None); pen.flat([x, y + 1.0, w, 1.0], s.dye(LIT), 0.0, 0, 0.0, None);
        pen.flat(field, s.dye(NIGHT), 0.0, 0, 0.0, None); bevel(pen, field, 2.0, s.dye(0x14041f), s.dye(0x7b3fb0), None);
    }
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        let k = size / 2.0; let turn = Some([c[0], c[1], rot]); let e = (size * 0.045).round().max(1.0); let r = [c[0] - k, c[1] - k, size, size];
        pen.flat([r[0] - 1.0, r[1] - 1.0, size + 2.0, size + 2.0], [0.0, 0.0, 0.0, 1.0], 0.0, 0, 0.0, turn); ridge(pen, s, r, e, turn); a.likeness(pen, s, within(r, e * 2.0), 0.0, Fix { sat: 0.0, con: 1.25, ..Fix::default() }, turn);
        let g = turned(c, [k * 0.72, k * 0.72], rot); let z = size * 0.5; let p = a.pic("era/rose98.png"); pen.tile([g[0] - z / 2.0, g[1] - z / 2.0, z, z], p, [z, z, 0.0, 0.0], 0.0, false, s.hue, Some([g[0], g[1], rot]));
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 2.0, 0.0, 0) }
    fn print(&self, c: &Cloth) -> (f32, f32, [f32; 4]) { (3.0, 3.0, c.tone.line) }
    fn letter(&self, _: &Suit, c: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("unifraktur", c.tone.lift, c.tone.ink) }
    /// A candle somewhere beside it.
    fn glints(&self, _: &mut App, pen: &mut Pen, _: [f32; 3], [x, y, w, h]: [f32; 4], seed: u32, t: f32) { let k = 0.10 + 0.13 * dice((t * 8.0) as u32, seed) + 0.05 * (t * 2.1).sin(); for (r, d) in [([x, y, w * 0.6, h], [1.0, 0.0]), ([x, y + h * 0.5, w, h * 0.5], [0.0, -1.0])] { pen.fade(r, [1.0, 0.45, 0.12], [k.max(0.0), 0.0], [0.0, 1.0], d, 0.0); } }
    fn says(&self) -> u32 { 0x8f1d2f }

    fn first(&self) -> &'static str { "raven" }
    fn window(&self, name: &str) -> String { format!("{name} - Message Session") }
    fn nudge(&self, name: &str) -> Option<String> { Some(format!("*** you knocked on {name}'s door")) }
    fn lining(&self) -> [f32; 2] { [5.0, 4.0] }
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let (x, y, w) = (t.x + 6.0, t.y, t.w - 12.0);
        if t.note { return t.say(pen, x, y, t.text, "arimo-400", 13.0, 17.0, w, Side::Left, hex(0x808080))[1] + 6.0; }
        let n = t.say(pen, x, y, &format!("{}:", t.who), "arimo-700", 13.0, 17.0, f32::INFINITY, Side::Left, hex(if t.me { 0x0000ff } else { 0xcc0000 }))[0].ceil() + 5.0;
        if let Some((p, a)) = t.photo { let (pw, ph) = (150.0, (150.0 / a).min(170.0).round()); if t.draw { pen.flat([x + n, y + 1.0, pw + 2.0, ph + 2.0], hex(0x808080), 0.0, 0, 1.0, None); pen.art([x + n + 1.0, y + 2.0, pw, ph], p, None, 0.0, Fix::default(), None, None); } return ph + 10.0; }
        t.say(pen, x + n, y, t.text, "arimo-400", 13.0, 17.0, w - n, Side::Left, hex(0))[1].max(17.0) + 6.0
    }
    fn things(&self, _: f32) -> Things { Things { cut: "", face: ("comic-700", 0xff63d8), rim: false, button: ("arimo-700", 13.0, true), pad: 26.0, tall: 26.0, song: 54.0, ink: hex(0x000000), drawn: false, square: true, edge: 6.0, round: 0.0 } }
    fn calls(&self) -> &'static str { "~ {} is visiting right now ~" }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], _: f32, own: Option<[f32; 4]>) { let [x, y, w, th] = at; let c = own.unwrap_or(hex(0xc0c0c0)); pen.flat(at, hex(0), 0.0, 0, 0.0, None); pen.flat([x, y, w - 1.0, th - 1.0], toward(c, 1.0, 0.8), 0.0, 0, 0.0, None); pen.flat([x + 1.0, y + 1.0, w - 2.0, th - 2.0], toward(c, 0.0, 0.35), 0.0, 0, 0.0, None); pen.flat([x + 1.0, y + 1.0, w - 3.0, th - 3.0], c, 0.0, 0, 0.0, None); }
    fn border(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let [x, y, w, th] = at; let (a, b) = own.map_or((hue(hex(0xc79bff), turn), hue(hex(0x4b1a78), turn)), |c| (c, [c[0] * 0.45, c[1] * 0.45, c[2] * 0.45, 1.0])); pen.flat(at, b, 0.0, 0, 0.0, None); pen.flat([x, y, w - 2.0, th - 2.0], a, 0.0, 0, 0.0, None); pen.flat(within(at, 2.0), b, 0.0, 0, 0.0, None); pen.flat([x + 4.0, y + 4.0, w - 6.0, th - 6.0], a, 0.0, 0, 0.0, None); }
}
