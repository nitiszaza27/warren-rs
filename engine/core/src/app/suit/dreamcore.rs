//! dreamcore: water where no water is, a moon in the daytime, all of it in the colours of sweets; and one question, asked more than once.
use super::*;

const PINK: u32 = 0xfbe3f1;
const PLUM: u32 = 0x5b3563;
pub struct Dreamcore;
impl Cut for Dreamcore {
    fn least(&self) -> &'static Least { &Least { id: "dreamcore", called: "dreamcore", page: [""; 2], paper: PINK, ink: PLUM, accent: 0xb48be0, letters: "tinos-400i", cloth: Some(("era/w_dreamcore.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { let i = s.dye(PLUM); Cloth { tone: Tone { paper: s.dye(PINK), ink: [i[0], i[1], i[2]], soft: [0.43, 0.27, 0.47], line: [i[0], i[1], i[2], 0.22], lift: s.dye(0xf5d3ea) }, accent: s.dye(0xd9c2ff), mine: [0.24, 0.13, 0.33], theirs: [0.27, 0.15, 0.3], face: Some("sarabun"), size: 15.5, pad: [15.0, 9.0], round: 20.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_dreamcore.jpg", 0xf0c4de); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let [x, y, w, h] = r; let t = a.breath(); let z = 19.0 * (w / 402.0).clamp(1.0, 1.4);
        // the same words over and over, each a little fainter than the one before, as if somebody went away with them
        for n in 0..5 { let n = n as f32; let (dx, dy) = ((t * 0.4 + n * 0.55).sin() * 7.0, (t * 0.27 + n * 0.8).cos() * 4.0); pen.line(x + w * 0.09 + n * 9.0 + dx, y + h * 0.13 + n * z * 1.18 + dy, "are you real?", "tinos-400i", Look { size: z, ..Look::default() }, [1.0, 1.0, 1.0, 0.92 - n * 0.17], [0.0; 2], None, None); }
        // light on the water
        for n in 0..26u32 { let (u, v) = (dice(11, n * 3), dice(11, n * 3 + 1)); let on = (t * (0.5 + v * 0.7) + u * 9.0).sin().max(0.0).powi(4); let e = 1.0 + dice(11, n * 3 + 2) * 1.7; pen.flat([x + w * u, y + h * (0.56 + 0.42 * v), e * 9.0, e], [1.0, 1.0, 1.0, 0.8 * on], e / 2.0, 0, 0.0, None); }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { pen.ramp(r, [0xe6b3cd, 0xf0c6dd, 0xf6d6e8, 0xfbe3f1].map(|c| { let c = hex(c); [c[0], c[1], c[2]] }), [0.0, 0.4, 0.7, 1.0], [0.0, 1.0], 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { pen.flat(r, s.dye(PINK), 0.0, 0, 0.0, None); pen.flat(f, [1.0, 1.0, 1.0, 0.8], 20.0, 0, 0.0, None); }
    fn bubble(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4], me: bool, _: bool, last: bool) {
        // (soap: lighter where the light comes in, a rim that is nearly nothing)
        let round = 20f32.min(r[3] / 2.0); let sq = if !last { 0 } else if me { 4 } else { 8 }; let cs = if me { [0xe9dbff, 0xdcc7ff, 0xcfb4f8, 0xc9b2f2] } else { [0xffffff, 0xfff6fb, 0xffeaf5, 0xffe3f2] }; pen.ramp_in(r, cs.map(|c| { let c = hex(c); [c[0], c[1], c[2]] }), [0.0, 0.3, 0.75, 1.0], [0.0, 1.0], round, sq, None); pen.flat(r, [1.0, 1.0, 1.0, 0.85], round, sq, 1.2, None);
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.2, 20.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(18.0, 0), (12.0, 0)] }
}
