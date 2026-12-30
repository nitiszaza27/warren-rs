//! 2004: the journal of somebody who works nights at a club for goths. Wine-red velvet hangs at both sides with black lace along
//! its edge, between them it is black and written on a typewriter, and every photo has been through a photocopier.
use super::*;

const BLACK: u32 = 0x060405;
const SILVER: u32 = 0xc9ccd2;
const DIM: u32 = 0x7d8087;
const WINE: u32 = 0x7c1a2b;
const RED: u32 = 0xd2263f;
/// Photocopied: no colour, and hardly a grey.
const COPY: Fix = Fix { sat: 0.0, con: 1.4, bri: 1.06, tint: [1.0; 4] };

/// The lace standing along `x`, its closed side at the right (`left`: of a curtain at the left) or at the left, `w` wide.
fn lace(a: &mut App, pen: &mut Pen, [x, y, w, h]: [f32; 4], left: bool) { let p = a.pic(if left { "era/laceleft.png" } else { "era/laceright.png" }); pen.tile([x, y, w, h], p, [w, w * 300.0 / 77.0, 0.0, 0.0], 0.0, false, 0.0, None); }
/// The same hanging from `y`.
fn hem(a: &mut App, pen: &mut Pen, [x, y, w, h]: [f32; 4]) { let p = a.pic("era/lacedown.png"); pen.tile([x, y, w, h], p, [h * 300.0 / 77.0, h, 0.0, 0.0], 0.0, false, 0.0, None); }
fn velvet(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], k: f32) { let p = a.pic("era/velvet.jpg"); pen.flat(r, s.dye(0x2a040d), 0.0, 0, 0.0, None); pen.tile(r, p, [220.0 * k, 280.0 * k, 0.0, 0.0], 0.0, false, s.hue, None); }
/// A label as it was engraved a hundred years before: its corners are cut in, and the line goes round them. `n`: how far in.
fn label(pen: &mut Pen, [x, y, w, h]: [f32; 4], n: f32, fill: [f32; 4], line: [f32; 4], k: f32) {
    for (c, d) in [(line, 0.0), (fill, k)] { pen.flat([x + n + d, y + d, w - (n + d) * 2.0, h - d * 2.0], c, 0.0, 0, 0.0, None); for v in [x + d, x + w - n - d] { pen.flat([v, y + n + d, n, h - (n + d) * 2.0], c, 0.0, 0, 0.0, None); } }
}

pub struct Y2004;
impl Cut for Y2004 {
    fn least(&self) -> &'static Least { &Least { id: "2004", called: "2004 โกธ", page: [include_str!("../../../../eras/2004.json"), include_str!("../../../../eras/2004.phone.json")], paper: BLACK, ink: 0xe4e6ea, accent: RED, letters: "greatvibes", cloth: Some(("era/velvet.jpg", [220.0, 280.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let v = |c: u32| { let c = s.dye(c); [c[0], c[1], c[2]] }; let line = v(SILVER);
        Cloth { tone: Tone { paper: hex(BLACK), ink: v(0xe4e6ea), soft: v(0x9a9da5), line: [line[0], line[1], line[2], 0.32], lift: s.dye(0x17131a) }, accent: s.dye(RED), mine: [1.0; 3], theirs: v(0xe4e6ea), face: Some("dejavu-400"), size: 13.5, pad: [14.0, 9.0], round: 0.0 }
    }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let edge = self.edge(w); pen.flat(r, hex(BLACK), 0.0, 0, 0.0, None); if edge == 0.0 { return; } let l = (edge * 0.5).round();
        for (v, left) in [(x, true), (x + w - edge, false)] { velvet(a, pen, s, [v, y, edge, h], 1.0); lace(a, pen, [if left { v + edge - l } else { v }, y, l, h], left); }
    }
    /// The curtain, shut, with what light there is coming from above, and dust in it. Where there is room lace hangs down both sides.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let edge = self.edge(w); let t = a.breath(); let p = a.pic("era/velvet.jpg"); pen.flat(r, s.dye(0x2a040d), 0.0, 0, 0.0, None); pen.sheet(r, p, [330.0, 420.0, 0.0, 0.0], 0.0, s.hue, None); pen.fade(r, [0.02, 0.0, 0.01], [0.0, 0.72], [0.1, 1.0], [0.0, 1.0], 0.0); let l = (edge * 0.5).round().max(20.0);
        for (v, left) in [(x, false), (x + w - l, true)] { let was = pen.op; pen.op *= 0.9; lace(a, pen, [v, y, l, h], left); pen.op = was; }
        for n in 0..26u32 { let d = |k| dice(n + 5, k); let u = (d(1) + t * (0.004 + 0.006 * d(2))).fract(); let v = (d(3) + t * (0.006 + 0.008 * d(4))).fract(); let k = (u * std::f32::consts::PI).sin() * (v * std::f32::consts::PI).sin(); let z = 0.8 + 2.4 * d(5) * d(5); pen.dot([x + w * u + 6.0 * (t * 0.4 + d(6) * 6.0).sin(), y + h * v], z * 2.4, [1.0, 0.8, 0.74], k * 0.10); pen.dot([x + w * u + 6.0 * (t * 0.4 + d(6) * 6.0).sin(), y + h * v], z, [1.0, 0.93, 0.88], k * (0.35 + 0.4 * d(7))); }
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn edge(&self, w: f32) -> f32 { if w > 560.0 { (w * 0.075).clamp(34.0, 84.0).round() } else { 0.0 } }
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, round: f32) { let p = a.pic("era/velvet.jpg"); let k = k * 0.62; pen.flat(r, s.dye(0x4a0716), round, 0, 0.0, None); pen.tile(r, p, [220.0 * k, 280.0 * k, all[0] - r[0], all[1] - r[1]], round, false, s.hue, None); }
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4]) { self.weave(a, pen, s, r, all, 1.2, 0.0); let l = (r[2] * 0.3).min(22.0).round(); lace(a, pen, [r[0], r[1], l, r[3]], false); }
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (1.0, s.dye(SILVER)) }
    /// Lace along the top of the velvet, for as far as there is no name.
    fn charm(&self, a: &mut App, pen: &mut Pen, _: &Suit, [x, y, w, h]: [f32; 4]) { hem(a, pen, [x + 1.0, y + 1.0, w - 2.0, (h * 0.6).round()]); }
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { label(pen, r, 4.0, hex(BLACK), s.dye(SILVER), 1.0); }
    /// The curtain opens, and there is their photo.
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let side = (w * 0.17).round(); let l = (side * 0.42).round(); let p = a.hung(s, &["one", "two", "three", "four", "five", "six", "thing"], "era/club.jpg"); let gap = [x + side, y, w - side * 2.0, h]; pen.flat(gap, hex(BLACK), 0.0, 0, 0.0, None); if p != Pic::None { pen.art(gap, p, None, 0.0, COPY, None, None); }
        for (v, left) in [(x, true), (x + w - side, false)] { velvet(a, pen, s, [v, y, side, h], 0.8); lace(a, pen, [if left { v + side } else { v - l }, y, l, h], !left); } pen.flat([x, y + h - 1.0, w, 1.0], s.dye(SILVER), 0.0, 0, 0.0, None);
    }
    fn panel(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { label(pen, r, 7.0, hex(BLACK), s.dye(SILVER), 1.0); let c = s.dye(DIM); lines(pen, inside(r, 9.0), 1.0, [c[0], c[1], c[2], 0.32]); }
    fn albums(&self) -> (&'static str, f32) { ("scans", 0.0) }
    fn frame(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { rims(pen, r, &[(1.0, s.dye(SILVER)), (5.0, hex(BLACK)), (1.0, s.dye(DIM))]) }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (6.0, 6.0, hex(0xe9e8e4)) }
    fn letter(&self, s: &Suit, c: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("greatvibes", s.dye(0x2a040d), c.tone.ink) }
    fn name(&self, a: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] {
        // what is large is written with a pen dipped in silver; what is small comes out of the typewriter, for of that hand nothing can be read there
        let look = Look { size: size * 1.34, ..Look::default() }; if size < 26.0 || small(pen, t, "greatvibes", look, at[2]) { return words(pen, t, "elite", at, Look { size, ..Look::default() }, &[(1.0, 1.0, hex(0x000000))], s.dye(0xe4e6ea), None); }
        let look = if thai(t) { Look { size, ..look } } else { look }; let p = a.pic("era/silver.jpg"); let g = (size * 5.0).round(); let y = at[1] - (look.size - size) * 0.62;
        let [w, h, low] = words(pen, t, "greatvibes", [at[0], y, at[2]], look, &[(0.0, 2.0, hex(0x000000)), (1.0, 1.0, hex(0x000000)), (-1.0, 0.0, hex(0x000000))], s.dye(SILVER), Some((p, [g, g * 0.56, at[0], at[1]]))); [w, h.min(size * 1.5), low - (at[1] - y)]
    }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { if me { label(pen, r, 5.0, deep(s.dye(WINE), 0.1), s.dye(0xb5485b), 1.0); } else { label(pen, r, 5.0, s.dye(0x17131a), s.dye(DIM), 1.0); } }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(inside(r, 5.0), 0.0, 0.0, 0) }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, hex(BLACK), 0.0, 0, 0.0, None); let c = s.dye(SILVER); pen.flat([x, y + h - 1.0, w, 1.0], c, 0.0, 0, 0.0, None); pen.flat([x, y + h - 4.0, w, 1.0], [c[0], c[1], c[2], 0.35], 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) { let [x, y, w, _] = r; pen.flat(r, hex(BLACK), 0.0, 0, 0.0, None); let c = s.dye(SILVER); pen.flat([x, y, w, 1.0], c, 0.0, 0, 0.0, None); pen.flat([x, y + 3.0, w, 1.0], [c[0], c[1], c[2], 0.35], 0.0, 0, 0.0, None); label(pen, field, 5.0, s.dye(0x120e14), s.dye(DIM), 1.0); }
    /// The little square picture beside every entry: a photocopy of a face in two thin lines, and lace over the foot of it.
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        let k = size / 2.0; let turn = Some([c[0], c[1], rot]); let at = |d: f32| [c[0] - k + d, c[1] - k + d, size - d * 2.0, size - d * 2.0]; let e = (size * 0.035).round().max(1.0);
        pen.flat(at(0.0), hex(BLACK), 0.0, 0, 0.0, turn); pen.flat(at(e), s.dye(SILVER), 0.0, 0, 0.0, turn); pen.flat(at(e * 2.0), hex(BLACK), 0.0, 0, 0.0, turn); let r = at(e * 3.0); a.likeness(pen, s, r, 0.0, COPY, turn);
        if size > 40.0 { let h = (r[3] * 0.24).round(); let m = turned(c, [0.0, r[3] / 2.0 - h / 2.0], rot); let p = a.pic("era/lacedown.png"); let z = [h * 300.0 / 77.0, h]; pen.tile([m[0] - r[2] / 2.0, m[1] - h / 2.0, r[2], h], p, [z[0], z[1], (r[2] - z[0]) / 2.0, 0.0], 0.0, true, 0.0, Some([m[0], m[1], rot])); }
    }
    /// The mirror ball: small lights that go over everything in rows, slower than one thinks.
    fn glints(&self, _: &mut App, pen: &mut Pen, _: [f32; 3], [x, y, w, h]: [f32; 4], seed: u32, t: f32) {
        for n in 0..14u32 { let row = (n % 5) as f32; let u = (dice(seed, n) + t * (0.018 + row * 0.004)).fract(); let v = (row + 0.5 + dice(seed, n * 3 + 1) * 0.5) / 5.5; let bend = (u - 0.5) * (u - 0.5) * 0.35; let k = (u * std::f32::consts::PI).sin(); pen.dot([x + w * u, y + h * (v + bend).min(0.98)], 1.6 + dice(seed, n + 40) * 2.2, [1.0, 0.97, 0.94], k * (0.28 + 0.3 * dice(seed, n + 80))); }
    }

    fn first(&self) -> &'static str { "vesper" }
    fn window(&self, name: &str) -> String { let id: String = name.chars().filter(char::is_ascii_alphanumeric).take(10).collect::<String>().to_lowercase(); format!("{name} (~{}@velvet.basement)", if id.is_empty() { "guest" } else { &id }) }
    fn nudge(&self, name: &str) -> Option<String> { Some(format!("* you slap {name} around a bit with a large trout")) }
    fn lining(&self) -> [f32; 2] { [7.0, 6.0] }
    /// A line a message, with the time and the name in front of it, and what does not fit goes on under itself.
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        const F: &str = "cousine-700"; let (x, y, w) = (t.x + 8.0, t.y, t.w - 16.0); let red = ink(hue(hex(RED), t.hue)); let line = |s: f32| (12.0, 17.0, s);
        let (size, lead, _) = line(0.0); if t.note { return t.say(pen, x, y, &if t.text.starts_with('*') { t.text.to_string() } else { format!("*** {}", t.text) }, F, size, lead, w, Side::Left, hex(0x8e9198))[1].max(lead) + 3.0; }
        let who = pen.kit.ty.cut(t.who, Some(F), Look { size, max: w * 0.3, hard: t.hard, ..Look::default() }, 1).unwrap_or(t.who.into()); let mut n = 0.0; if !t.when.is_empty() { n = t.say(pen, x, y, &format!("[{}]", t.when), F, size, lead, f32::INFINITY, Side::Left, hex(0x6b6e75))[0].ceil() + 6.0; }
        n += t.say(pen, x + n, y, &format!("<{who}>"), F, size, lead, f32::INFINITY, Side::Left, if t.me { hex(0x9a9da5) } else { red })[0].ceil() + 6.0;
        if let Some((p, a)) = t.photo { let (pw, ph) = (150.0, (150.0 / a).min(170.0).round()); if t.draw { pen.flat([x + n, y + 1.0, pw + 2.0, ph + 2.0], hex(0x55555c), 0.0, 0, 1.0, None); pen.art([x + n + 1.0, y + 2.0, pw, ph], p, None, 0.0, Fix::default(), None, None); } return ph + 8.0; }
        t.say(pen, x + n, y, t.text, F, size, lead, w - n, Side::Left, hex(if t.me { 0xb9bcc3 } else { 0xf0f1f4 }))[1].max(lead) + 3.0
    }
    fn things(&self, _: f32) -> Things { Things { cut: "chrome", face: ("elite", RED), rim: false, button: ("elite", 14.0, true), pad: 26.0, tall: 28.0, song: 54.0, ink: hex(0xe4e6ea), drawn: false, square: true, edge: 7.0, round: 0.0 } }
    fn calls(&self) -> &'static str { "{} is reading this" }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { label(pen, at, 4.0, own.unwrap_or(hex(0x121114)), hue(hex(DIM), turn), 1.0); }
    fn border(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { pen.flat(at, hue(hex(SILVER), turn), 0.0, 0, 0.0, None); pen.flat(inside(at, 1.0), own.unwrap_or(hex(BLACK)), 0.0, 0, 0.0, None); pen.flat(inside(at, 6.0), hue(hex(DIM), turn), 0.0, 0, 0.0, None); }
}
