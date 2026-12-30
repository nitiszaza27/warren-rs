//! 2008: glass. A place computed out of light (engine/eras/light.sh: the sky, a hill, the water under it and what grows at the
//! bottom), and everything else is a pane of glass in front of that. White paper in the panes, buttons in two halves, air on
//! its way up. The world behind is a picture; what is drawn here is only its edges.
use super::*;

const BLUE: u32 = 0x0a7fc4;
const INK: u32 = 0x0d2b40;
const LINE: u32 = 0x4d88a9;
const WHITE: [f32; 4] = [1.0; 4];
/// A button's two halves: what you say, what they say, a bar.
const MINE: [u32; 4] = [0xf0f9ff, 0xd2ebfb, 0xa9daf5, 0xc2e8fc];
const THEIRS: [u32; 4] = [0xfdfdfe, 0xeff2f4, 0xdfe5e9, 0xe9eef1];
const BAR: [u32; 4] = [0xf6fbff, 0xdcecf7, 0xc6deee, 0xd9eaf5];
fn rgb(c: [f32; 4]) -> [f32; 3] { [c[0], c[1], c[2]] }
/// Two halves and a line between them that nobody drew. What is higher than a button keeps the light at its top.
fn gel(pen: &mut Pen, r: [f32; 4], cs: [[f32; 4]; 4], round: f32) { let k = if r[3] > 46.0 { 21.0 / r[3] } else { 0.49 }; pen.ramp(r, cs.map(rgb), [0.0, k, k + 0.004, 1.0], [0.0, 1.0], round, None); }
/// The same with its two lines: a dark one, and inside it a white one, as if light came in at the edge.
fn key(pen: &mut Pen, r: [f32; 4], cs: [[f32; 4]; 4], line: [f32; 4], round: f32) { pen.flat(r, line, round, 0, 0.0, None); let q = inside(r, 1.0); gel(pen, q, cs, round - 1.0); pen.flat(q, [1.0, 1.0, 1.0, 0.75], round - 1.0, 0, 1.0, None); }

/// The place itself, over `r`: `see` is how much of its height is looked at, `mid` which part of it lies in the middle (0 the sky, 0.44 the waterline, 1 the deep).
fn place(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], see: f32, mid: f32, round: f32) {
    const RATIO: f32 = 2880.0 / 1360.0; let [_, _, w, h] = r; let tall = (h / see).max(w / RATIO); let wide = tall * RATIO; let p = a.pic("era/a_top.jpg");
    // (until it has come: the blue of its sky)
    pen.ramp(r, [0x2a97dc, 0x8fd0ee, 0x12b4d4, 0x0088ae].map(|c| rgb(s.dye(c))), [0.0, 0.36, 0.45, 1.0], [0.0, 1.0], round, None); pen.sheet(r, p, [wide, tall, (w * 0.5 - wide * 0.505).clamp(w - wide, 0.0), (h * 0.5 - tall * mid).clamp(h - tall, 0.0)], round, s.hue, None);
}
/// Water from above with the sun on its floor, for what is too small to have a sky in it.
fn water(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], z: f32, round: f32) { let p = a.pic("era/pool.jpg"); pen.flat(r, s.dye(0x3fb4d4), round, 0, 0.0, None); pen.sheet(r, p, [z, z, all[0] - r[0], all[1] - r[1]], round, s.hue, None); }
/// A soap bubble, `d` across, its middle at `c`.
fn soap(a: &mut App, pen: &mut Pen, c: [f32; 2], d: f32) { let p = a.pic("era/a_bubble.png"); pen.art([c[0] - d / 2.0, c[1] - d / 2.0, d, d], p, None, 0.0, Fix::default(), None, None); }

/// The whole of it, from the sky to what grows at the bottom: how high both pictures are together, for one 2880 wide, and where in it the water begins.
const LAKE: [f32; 3] = [2880.0, 1360.0 + 853.0, 0.272];
/// A talk in that place: over the water a little sky and the hill, under it the light coming down, and the bed at its foot. Air goes up from there and is gone where it comes out.
fn lake(a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) {
    let t = a.breath(); let k = (h / LAKE[1]).max(w / LAKE[0]); let (wide, top, bed) = (LAKE[0] * k, 1360.0 * k, 853.0 * k); let end = y + h; let low = (end - bed).round(); let high = low - top; let pan = ((w - wide) * 0.52 + 9.0 * (t * 0.13).sin()).clamp(w - wide, 0.0);
    let (p, q) = (a.pic("era/a_top.jpg"), a.pic("era/a_bed.jpg")); pen.ramp([x, y, w, h], [0x2a97dc, 0x8fd0ee, 0x12b4d4, 0x0a93a4].map(|c| rgb(s.dye(c))), [0.0, 0.25, 0.32, 1.0], [0.0, 1.0], 0.0, None);
    pen.sheet([x, y, w, low - y], p, [wide, top, pan, high - y], 0.0, s.hue, None); pen.sheet([x, low, w, end - low], q, [wide, bed, pan, 0.0], 0.0, s.hue, None);
    let over = high + (top + bed) * LAKE[2]; let deep = end - over; for n in 0..18u32 {
        let d = |k| dice(n + 31, k); let size = 7.0 + 34.0 * d(1) * d(1) * d(1) + 6.0 * d(2); let k = (t / (9.0 + 9.0 * d(3)) + d(4)).fract(); let v = end + size - (deep + size * 0.6) * k; let u = x + w * (0.04 + 0.92 * d(5)) + (t * (0.9 + d(6)) + d(7) * 6.0).sin() * (3.0 + size * 0.16);
        let was = pen.op; pen.op *= ((1.0 - k) * 9.0).min(1.0); soap(a, pen, [u, v], size * (0.8 + 0.2 * k)); pen.op = was;
    }
}

pub struct Y2008;
impl Cut for Y2008 {
    fn calls(&self) -> &'static str { "{} แวะมาหา ^^" }
    fn least(&self) -> &'static Least { &Least { id: "2008", called: "2008 aero", page: [include_str!("../../../../eras/2008.json"), include_str!("../../../../eras/2008.phone.json")], paper: 0xf7fbfe, ink: INK, accent: BLUE, letters: "thai-400", cloth: Some(("era/pool.jpg", [230.0, 230.0])) } }
    fn albums(&self) -> (&'static str, f32) { ("อัลบั้มรูป", 0.0) }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let ink = s.dye(INK); let soft = deep(s.dye(0x4b6d83), 0.14); let line = s.dye(LINE); let blue = deep(s.dye(BLUE), 0.19);
        Cloth { tone: Tone { paper: s.dye(0xf7fbfe), ink: rgb(ink), soft: rgb(soft), line: [line[0], line[1], line[2], 0.45], lift: s.dye(0xe4f1fa) }, accent: blue, mine: rgb(deep(s.dye(0x0a2c44), 0.03)), theirs: [0.09, 0.12, 0.15], face: Some("thai-400"), size: 15.0, pad: [13.0, 8.0], round: 6.0 }
    }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let wide = r[2] > r[3] * 1.8; place(a, pen, s, r, if wide { 0.74 } else { 1.0 }, if wide { 0.36 } else { 0.5 }, 0.0); }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let edge = self.edge(w); let paper = s.dye(0xf9fcff); if edge > 0.0 { self.ground(a, pen, s, r); }
        let q = [x + edge, y, w - edge * 2.0, h]; if edge > 0.0 { let g = [q[0] - 9.0, y - 12.0, q[2] + 18.0, h + 24.0]; pen.glow(g, [0.0, 0.09, 0.2, 0.5], 0.0, 12.0); pen.flat(g, [1.0, 1.0, 1.0, 0.42], 0.0, 0, 0.0, None); for (v, c) in [(g[0], [0.02, 0.12, 0.2, 0.7]), (g[0] + 1.0, [1.0, 1.0, 1.0, 0.7]), (g[0] + g[2] - 1.0, [0.02, 0.12, 0.2, 0.7]), (g[0] + g[2] - 2.0, [1.0, 1.0, 1.0, 0.7])] { pen.flat([v, y, 1.0, h], c, 0.0, 0, 0.0, None); } }
        pen.flat(q, paper, 0.0, 0, 0.0, None); let sky = s.dye(0xcfe9f9); pen.fade([q[0], y, q[2], h.min(260.0)], rgb(sky), [1.0, 0.0], [0.0, 1.0], [0.0, 1.0], 0.0);
        if edge > 0.0 { for v in [q[0] - 1.0, q[0] + q[2]] { pen.flat([v, y, 1.0, h], [0.03, 0.16, 0.25, 0.65], 0.0, 0, 0.0, None); } }
    }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { lake(a, pen, s, r); }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, round: f32) { water(a, pen, s, r, all, 230.0 * k, round); }
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], _: [f32; 4]) { place(a, pen, s, r, 0.52, 0.40, 0.0); }
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (1.0, s.dye(0x2f6f96)) }
    fn charm(&self, a: &mut App, pen: &mut Pen, _: &Suit, [x, y, w, h]: [f32; 4]) { let p = a.pic("era/a_drops.png"); let d = (h * 1.9).clamp(44.0, 84.0); pen.art([x + w - d * 0.80, y + h * 0.42 - d * 0.5, d, d], p, None, 0.0, Fix::default(), None, None); }
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { key(pen, r, BAR.map(|c| s.dye(c)), s.dye(LINE), 5.0); }
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) {
        // the photo of their page in the largest bubble, and air under it
        let p = a.hung(s, &["big", "small"], "era/a_tank.jpg"); let d = (h * 0.86).round(); let c = [x + w * 0.76, y + h * 0.48]; if p != Pic::None { let k = d * 0.90; pen.art([c[0] - k / 2.0, c[1] - k / 2.0, k, k], p, None, k / 2.0, Fix::default(), None, None); } soap(a, pen, c, d);
        for (u, v, z) in [(0.52, 0.30, 0.26), (0.58, 0.70, 0.15), (0.45, 0.62, 0.10), (0.95, 0.24, 0.20)] { soap(a, pen, [x + w * u, y + h * v], h * z); } pen.flat([x, y + h - 1.0, w, 1.0], [0.03, 0.18, 0.28, 0.5], 0.0, 0, 0.0, None);
    }
    fn corners(&self) -> [(f32, u32); 2] { [(7.0, 0), (5.0, 0)] }
    fn panel(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(LINE), 7.0, 0, 0.0, None); let q = inside(r, 1.0); pen.flat(q, s.dye(0xf7fbfe), 6.0, 0, 0.0, None); let c = s.dye(0xd9edf9); pen.fade([q[0], q[1], q[2], q[3].min(40.0)], rgb(c), [0.9, 0.0], [0.0, 1.0], [0.0, 1.0], 6.0); pen.flat(q, WHITE, 6.0, 0, 1.0, None); }
    /// A pane with the photo in it: a dark line, light in the edge of the glass, water behind, and the same two lines the other way round where the photo begins.
    fn frame(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] {
        let e = if r[2].min(r[3]) > 200.0 { 9.0 } else { 6.0 }; pen.glow([r[0], r[1] + 2.0, r[2], r[3]], [0.0, 0.09, 0.2, 0.28], 7.0, 7.0); pen.flat(r, [0.03, 0.16, 0.26, 1.0], 7.0, 0, 0.0, None); let q = inside(r, 1.0); water(a, pen, s, q, q, 260.0, 6.0); pen.flat(q, [1.0, 1.0, 1.0, 0.34], 6.0, 0, 0.0, None); pen.flat(q, [1.0, 1.0, 1.0, 0.8], 6.0, 0, 1.0, None);
        rims(pen, inside(r, e - 2.0), &[(1.0, [1.0, 1.0, 1.0, 0.7]), (1.0, [0.03, 0.18, 0.28, 0.85])])
    }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (6.0, 6.0, PRINT) }
    fn name(&self, _: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] { words(pen, t, "thai-400", at, Look { size, ..Look::default() }, &[(0.0, 1.0, [1.0, 1.0, 1.0, 0.85])], deep(s.dye(0x0b3f66), 0.08), None) }
    fn letter(&self, s: &Suit, _: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("thai-400", s.dye(0xbfe3f6), rgb(deep(s.dye(0x0b4a78), 0.1))) }
    /// Glass that stands in the water: its shadow, light along its upper half, and a bright line inside its edge.
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) {
        pen.glow([r[0], r[1] + 2.0, r[2], r[3]], [0.0, 0.12, 0.24, 0.34], 12.0, 6.0); if me { key(pen, r, MINE.map(|c| s.dye(c)), s.dye(0x2a6f9f), 12.0); } else { key(pen, r, THEIRS.map(hex), hex(0x6f8592), 12.0); }
        let up = [r[0] + 5.0, r[1] + 2.0, r[2] - 10.0, (r[3] * 0.42).min(15.0)]; pen.fade(up, [1.0; 3], [0.85, 0.12], [0.0, 1.0], [0.0, 1.0], (up[3] / 2.0).min(7.0));
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, 12.0, 0) }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.ramp(r, BAR.map(|c| rgb(s.dye(c))), [0.0, 0.49, 0.5, 1.0], [0.0, 1.0], 0.0, None); pen.flat([x, y + h - 1.0, w, 1.0], s.dye(0x7fa9c2), 0.0, 0, 0.0, None); pen.flat([x, y + h - 2.0, w, 1.0], [1.0, 1.0, 1.0, 0.7], 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) { let [x, y, w, _] = r; pen.ramp(r, BAR.map(|c| rgb(s.dye(c))), [0.0, 0.49, 0.5, 1.0], [0.0, 1.0], 0.0, None); pen.flat([x, y, w, 1.0], s.dye(0x7fa9c2), 0.0, 0, 0.0, None); pen.flat([x, y + 1.0, w, 1.0], [1.0, 1.0, 1.0, 0.7], 0.0, 0, 0.0, None); pen.flat(field, WHITE, 5.0, 0, 0.0, None); pen.flat(field, s.dye(0x6d9cb8), 5.0, 0, 1.0, None); }
    /// Their face in a bubble.
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) { let k = size * 0.86; let turn = Some([c[0], c[1], rot]); a.likeness(pen, s, [c[0] - k / 2.0, c[1] - k / 2.0, k, k], k / 2.0, Fix::default(), turn); let p = a.pic("era/a_bubble.png"); pen.art([c[0] - size / 2.0, c[1] - size / 2.0, size, size], p, None, 0.0, Fix::default(), None, turn); }
    /// Air on its way up.
    /// Air going up over it: the same bubbles as in their talks, not rings that somebody drew.
    fn glints(&self, a: &mut App, pen: &mut Pen, _: [f32; 3], [x, y, w, h]: [f32; 4], seed: u32, t: f32) { for n in 0..9u32 { let (u, v) = (dice(seed, n * 5 + 1), dice(seed, n * 5 + 2)); let d = 9.0 + 25.0 * v * v; let k = (t * (0.07 + 0.05 * dice(seed, n * 5 + 3)) + dice(seed, n)).fract(); let at = [x + w * (0.05 + 0.9 * u) + (3.0 + d * 0.12) * (t * 1.3 + v * 6.0).sin(), y + h + d - (h + d * 1.6) * k]; let was = pen.op; pen.op *= ((1.0 - k) * 8.0).min(1.0); soap(a, pen, at, d); pen.op = was; } }

    fn first(&self) -> &'static str { "oat" }
    fn stays(&self) -> &'static [&'static str] { &["big"] }
    fn lining(&self) -> [f32; 2] { [5.0, 8.0] }
    /// Who said it and when in one line, what they said under it, a little further in.
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let (x, y, w) = (t.x + 6.0, t.y, t.w - 14.0);
        if t.note { let h = t.say(pen, x + 14.0, y + 10.0, t.text, "thai-400", 12.0, 17.0, w - 14.0, Side::Left, hex(0x5c7688))[1]; if t.draw { pen.dot([x + 5.0, y + 19.0], 3.5, rgb(hex(0xf08a1c)), 1.0); for v in [y + 5.0, y + 15.0 + h] { pen.flat([x, v, w, 1.0], hex(0xd5e4ee), 0.0, 0, 0.0, None); } } return h + 23.0; }
        let head = if t.first { let when = t.say(pen, x + w, y + 3.0, t.when, "thai-400", 12.0, 17.0, f32::INFINITY, Side::Right, hex(0x7b919f))[0]; let look = Look { size: 12.5, ..Look::default() }; let who = pen.kit.ty.cut(t.name, Some("thai-700"), Look { max: w - when - 12.0, ..look }, 1).unwrap_or(t.name.into()); t.say(pen, x, y + 3.0, &who, "thai-700", 12.5, 17.0, f32::INFINITY, Side::Left, if t.me { hex(0x0a63b8) } else { hex(0x2f7a16) }); 22.0 } else { 0.0 };
        let h = if let Some((p, a)) = t.photo { let (pw, ph) = (160.0, (160.0 / a).min(170.0).round()); if t.draw { pen.flat([x + 8.0, y + head + 1.0, pw + 8.0, ph + 8.0], hex(0x9cb7c8), 3.0, 0, 0.0, None); pen.flat([x + 9.0, y + head + 2.0, pw + 6.0, ph + 6.0], WHITE, 2.0, 0, 0.0, None); pen.art([x + 12.0, y + head + 5.0, pw, ph], p, None, 0.0, Fix::default(), None, None); } ph + 14.0 } else { t.say(pen, x + 9.0, y + head, t.text, "thai-400", 13.5, 20.0, w - 11.0, Side::Left, hex(0x10222f))[1] + 4.0 };
        if let Some(s) = t.tail { t.say(pen, x + w, y + head + h, s, "thai-400", 11.0, 14.0, f32::INFINITY, Side::Right, hex(0x7b919f)); } head + h + if t.tail.is_some() { 16.0 } else { 0.0 }
    }
    fn things(&self, _: f32) -> Things { Things { cut: "", face: ("thai-700", 0x0a5f9e), rim: true, button: ("thai-400", 14.0, false), pad: 28.0, tall: 30.0, song: 58.0, ink: hex(0x0a2c44), drawn: false, square: false, edge: 7.0, round: 0.0 } }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let cs = match own { Some(c) => [toward(c, 1.0, 0.9), toward(c, 1.0, 0.7), toward(c, 1.0, 0.46), toward(c, 1.0, 0.64)], None => MINE.map(|c| hue(hex(c), turn)) }; key(pen, at, cs, hue(hex(0x2f6f96), turn), 4.0); }
    fn border(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let c = own.unwrap_or(hue(hex(0x8fd0ee), turn)); pen.flat(at, [0.03, 0.16, 0.26, 0.85], 6.0, 0, 0.0, None); let q = inside(at, 1.0); pen.ramp(q, [rgb(toward(c, 1.0, 0.75)), rgb(toward(c, 1.0, 0.45)), rgb(toward(c, 1.0, 0.25)), rgb(toward(c, 1.0, 0.45))], [0.0, 0.3, 0.6, 1.0], [0.35, 0.94], 5.0, None); pen.flat(q, [1.0, 1.0, 1.0, 0.8], 5.0, 0, 1.0, None); pen.flat(inside(at, 6.0), [0.03, 0.18, 0.28, 0.85], 0.0, 0, 0.0, None); }
}
