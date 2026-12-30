//! wintercore: snow in front of the house, late, under one lamp. What is said is sewn on like the patches of a jumper.
use super::*;

const WOOL: u32 = 0xa3212b;
const NIGHT: u32 = 0x231408;
pub struct Wintercore;
impl Cut for Wintercore {
    fn least(&self) -> &'static Least { &Least { id: "wintercore", called: "wintercore", page: [""; 2], paper: NIGHT, ink: 0xfdf4e6, accent: WOOL, letters: "itim", cloth: Some(("era/w_wintercore.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { Cloth { tone: Tone { paper: s.dye(NIGHT), ink: [0.99, 0.95, 0.9], soft: [0.84, 0.74, 0.62], line: [1.0, 0.94, 0.85, 0.2], lift: s.dye(0x42291a) }, accent: s.dye(WOOL), mine: [1.0, 0.97, 0.93], theirs: [0.3, 0.09, 0.08], face: Some("itim"), size: 16.0, pad: [16.0, 10.0], round: 12.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_wintercore.jpg", 0x3a200c); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let [x, y, w, h] = r; let t = a.breath();
        // the near ones are large, quick and soft; the far ones small and slow
        for n in 0..90u32 { let (u, v, k) = (dice(51, n * 3), dice(51, n * 3 + 1), dice(51, n * 3 + 2)); let k = k * k; let at = (t * (0.035 + 0.075 * k) + v).fract(); let c = [x + ((u * w + (t * 0.5 + v * 7.0).sin() * (8.0 + 16.0 * k) + t * 5.0 * k) % w + w) % w, y - 8.0 + (h + 16.0) * at]; let z = 0.9 + 3.0 * k; pen.dot(c, z, [1.0, 0.98, 0.94], 0.92 - 0.3 * k); }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); pen.flat(f, s.dye(0x42291a), 18.0, 0, 0.0, None); }
    /// Felt, with the thread it is sewn on by.
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) {
        let round = 12f32.min(r[3] / 2.0); pen.glow([r[0] + 1.0, r[1] + 2.0, r[2] - 2.0, r[3]], [0.0, 0.0, 0.0, 0.4], round, 4.0); pen.flat(r, s.dye(if me { WOOL } else { 0xfaf0e2 }), round, 0, 0.0, None); let c = if me { [1.0, 0.95, 0.9, 0.9] } else { s.dye(WOOL) }; let [x, y, w, h] = inside(r, 4.0);
        for v in [y, y + h - 1.4] { dashes(pen, [x + round, v, w - round * 2.0], 1.4, 5.0, 9.0, c); } let n = ((h - round * 2.0) / 9.0).floor().max(0.0) as i32; for v in [x, x + w - 1.4] { for i in 0..=n { let q = y + h / 2.0 - n as f32 * 4.5 + i as f32 * 9.0 - 2.5; pen.flat([v, q, 1.4, 5.0], c, 0.0, 0, 0.0, None); } }
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, 12.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(12.0, 0), (9.0, 0)] }
}
