//! cabincore: a fire in the wood at night and everybody round it. What is said is typed on the paper labels one ties to things in a cabin; sparks go up.
use super::*;

const KRAFT: u32 = 0xd8b88c;
const CREAM: u32 = 0xf7ecd6;
const COAL: u32 = 0x1a1310;
pub struct Cabincore;
impl Cut for Cabincore {
    fn least(&self) -> &'static Least { &Least { id: "cabincore", called: "cabincore", page: [""; 2], paper: COAL, ink: CREAM, accent: 0xd9702a, letters: "elite", cloth: Some(("era/w_cabincore.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { let i = s.dye(CREAM); let i = [i[0], i[1], i[2]]; Cloth { tone: Tone { paper: s.dye(COAL), ink: i, soft: [0.80, 0.70, 0.58], line: [i[0], i[1], i[2], 0.2], lift: s.dye(0x33261f) }, accent: s.dye(KRAFT), mine: [0.2, 0.11, 0.05], theirs: [0.2, 0.13, 0.08], face: Some("elite"), size: 15.0, pad: [16.0, 9.0], round: 3.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_cabincore.jpg", 0x120d0a); }
    fn wall(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) {
        let [x, y, z] = filled(a, pen, r, "era/w_cabincore.jpg", 0x120d0a); let t = a.breath(); let fire = [x + z * 0.5, y + z * 0.80];
        // the light of it on everything, never twice the same, and what flies up out of it
        let on = 0.5 + 0.2 * (t * 7.3).sin() * (t * 3.1).cos() + 0.12 * (t * 13.7).sin(); pen.glow([fire[0] - z * 0.10, fire[1] - z * 0.10, z * 0.20, z * 0.16], [1.0, 0.45, 0.1, 0.34 * on], z * 0.08, z * 0.13);
        for n in 0..30u32 { let (u, v, k) = (dice(21, n * 3), dice(21, n * 3 + 1), dice(21, n * 3 + 2)); let at = (t * (0.07 + 0.07 * k) + v).fract(); let c = [fire[0] + (u - 0.5) * z * (0.10 + 0.42 * at) + (t * (0.8 + k) + u * 9.0).sin() * z * 0.012, fire[1] - at * z * 0.76]; let (z, on) = ((1.5 + 1.5 * k) * (1.0 - at * 0.5), (1.0 - at).powf(0.8) * (0.72 + 0.28 * (t * 9.0 + u * 20.0).sin())); pen.dot(c, z * 2.8, [1.0, 0.42, 0.08], on * 0.22); pen.dot(c, z, [1.0, 0.80 - 0.3 * at, 0.36 - 0.2 * at], on); }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(COAL), 0.0, 0, 0.0, None); pen.flat([r[0], r[1] + r[3] - 1.0, r[2], 1.0], s.dye(0x6d4a30), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { pen.flat(r, s.dye(COAL), 0.0, 0, 0.0, None); pen.flat([r[0], r[1], r[2], 1.0], s.dye(0x6d4a30), 0.0, 0, 0.0, None); pen.flat(f, s.dye(0x33261f), 4.0, 0, 0.0, None); }
    /// A label with two corners cut off and the hole for the string.
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) {
        let [x, y, w, h] = r; let c = s.dye(if me { KRAFT } else { CREAM }); let e = 9f32.min(h * 0.24); pen.glow([x + 2.0, y + 3.0, w - 4.0, h - 2.0], [0.0, 0.0, 0.0, 0.4], 3.0, 4.0);
        // (the side the hole is on is narrower: two steps of paper, and their corners rounded off as far as they go)
        let (a, b) = if me { ([x, y, w - e, h], [x + w - e * 2.0, y + e * 0.55, e * 2.0, h - e * 1.1]) } else { ([x + e, y, w - e, h], [x, y + e * 0.55, e * 2.0, h - e * 1.1]) }; pen.flat(a, c, e * 0.55, 0, 0.0, None); pen.flat(b, c, e * 0.5, 0, 0.0, None); let hole = [if me { x + w - e * 0.72 } else { x + e * 0.72 }, y + h / 2.0]; pen.dot(hole, 3.0, [0.55, 0.22, 0.12], 1.0); pen.dot(hole, 1.6, [0.08, 0.05, 0.04], 1.0);
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, 4.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(5.0, 0), (4.0, 0)] }
}
