//! vaporwave: a road with palms on both sides, played from a tape that was recorded over too often. Every message has the shadow of another colour, as if
//! the inks had not been laid quite on each other (engine/eras/cores-net.mjs).
use super::*;

const NIGHT: u32 = 0x2b1146;
const PINK: u32 = 0xff7ad1;
const CYAN: u32 = 0x35e6f2;
pub struct Vaporwave;
impl Cut for Vaporwave {
    fn least(&self) -> &'static Least { &Least { id: "vaporwave", called: "vaporwave", page: [""; 2], paper: NIGHT, ink: 0xffe6fb, accent: PINK, letters: "tinos-400i", cloth: Some(("era/w_vaporwave.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { let c = s.dye(CYAN); Cloth { tone: Tone { paper: s.dye(NIGHT), ink: [1.0, 0.92, 0.98], soft: [0.86, 0.70, 0.93], line: [c[0], c[1], c[2], 0.35], lift: s.dye(0x40205f) }, accent: s.dye(PINK), mine: [0.17, 0.04, 0.26], theirs: [1.0, 0.94, 0.99], face: Some("arimo-400"), size: 15.0, pad: [14.0, 9.0], round: 0.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_vaporwave.jpg", 0xc77fd8); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let [x, y, w, h] = r; let t = a.breath();
        // where the tape is worn: a band of it goes up through the picture
        let at = y + h - (h + 90.0) * (t / 8.0).fract(); pen.fade([x, at, w, 46.0], [1.0, 0.9, 1.0], [0.0, 0.30], [0.0, 1.0], [0.0, 1.0], 0.0); let beat = (t * 14.0) as u32; for n in 0..13u32 { let (u, v, k) = (dice(beat + n, 5), dice(beat + n, 6), dice(beat + n, 7)); pen.flat([x + w * u - 40.0, at + 6.0 + 42.0 * v, 30.0 + 150.0 * k, 1.5], if n % 3 == 0 { s.dye(CYAN) } else if n % 3 == 1 { s.dye(PINK) } else { [1.0; 4] }, 0.0, 0, 0.0, None); }
        // what the machine wrote over it
        let z = 17.0 * (w / 402.0).clamp(1.0, 1.35); let look = Look { size: z, ..Look::default() }; let k = t as u32; let code = format!("SP  {}:{:02}:{:02}", k / 3600, k / 60 % 60, k % 60); for (words, v) in [("PLAY", 0.0), (code.as_str(), z * 1.45)] { for (d, c) in [(1.5, [0.0, 0.0, 0.0, 0.55]), (0.0, [1.0; 4])] { pen.line(x + 18.0 + d, y + 34.0 + v + d, words, "cousine-700", look, c, [0.0; 2], None, None); } }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); let (a, b) = (s.dye(PINK), s.dye(CYAN)); let (a, b) = ([a[0], a[1], a[2]], [b[0], b[1], b[2]]); pen.ramp([x, y + h - 2.0, w, 2.0], [a, a, b, b], [0.0, 0.1, 0.9, 1.0], [1.0, 0.0], 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { let [x, y, w, _] = r; pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); let (a, b) = (s.dye(PINK), s.dye(CYAN)); let (a, b) = ([a[0], a[1], a[2]], [b[0], b[1], b[2]]); pen.ramp([x, y, w, 2.0], [b, b, a, a], [0.0, 0.1, 0.9, 1.0], [1.0, 0.0], 0.0, None); pen.flat(f, s.dye(0x40205f), 0.0, 0, 0.0, None); pen.flat(f, s.dye(CYAN), 0.0, 0, 1.0, None); }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) {
        let [x, y, w, h] = r; pen.flat([x + if me { -4.0 } else { 4.0 }, y + 4.0, w, h], s.dye(if me { CYAN } else { PINK }), 0.0, 0, 0.0, None); if me { pen.ramp(r, [0xffb3e4, 0xff9fdc, 0xff8ad5, PINK].map(|c| { let c = s.dye(c); [c[0], c[1], c[2]] }), [0.0, 0.3, 0.7, 1.0], [0.0, 1.0], 0.0, None); } else { pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); pen.flat(r, s.dye(CYAN), 0.0, 0, 1.0, None); }
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, 0.0, 0) }
}
