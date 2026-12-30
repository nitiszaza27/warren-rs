//! forestcore: pines in the fog, and the fog goes by. What is said has the colours of moss and of the air there, in the letters of a book.
use super::*;

const FOG: u32 = 0xe6ede6;
const PINE: u32 = 0x14251f;
pub struct Forestcore;
impl Cut for Forestcore {
    fn least(&self) -> &'static Least { &Least { id: "forestcore", called: "forestcore", page: [""; 2], paper: PINE, ink: FOG, accent: 0x5f8a6c, letters: "gelasio-400i", cloth: Some(("era/w_forestcore.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { let i = s.dye(FOG); let i = [i[0], i[1], i[2]]; Cloth { tone: Tone { paper: s.dye(PINE), ink: i, soft: [0.66, 0.76, 0.70], line: [i[0], i[1], i[2], 0.18], lift: s.dye(0x24392f) }, accent: s.dye(0xa9c7a4), mine: [0.93, 0.97, 0.93], theirs: [0.08, 0.16, 0.13], face: Some("sarabun"), size: 15.5, pad: [16.0, 9.0], round: 4.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_forestcore.jpg", 0x4d625a); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let [x, y, w, h] = r; let t = a.breath();
        // banks of it, each as wide as the place and lighter in the middle, slowly past each other
        for n in 0..5u32 { let (u, v, k) = (dice(31, n * 3), dice(31, n * 3 + 1), dice(31, n * 3 + 2)); let long = w * (0.9 + 0.7 * k); let tall = h * (0.10 + 0.08 * k); let cx = x - long + ((t * (6.0 + 9.0 * k) + u * (w + long * 2.0)) % (w + long * 2.0)); let cy = y + h * (0.34 + 0.56 * v); pen.glow([cx - long * 0.3, cy - tall * 0.12, long * 0.6, tall * 0.24], [0.86, 0.93, 0.90, 0.34], tall * 0.12, tall * 0.62); }
        // and once in a while birds go over
        let k = (t / 34.0).fract() * 34.0; if k < 14.0 { for b in 0..5 { let b = b as f32; let c = [x - 30.0 + (w + 120.0) * k / 14.0 - b * 15.0 - (b * 2.3).sin() * 6.0, y + h * 0.13 + (b * 1.9).sin() * 13.0 + (k * 0.9 + b).sin() * 5.0]; let up = (t * (7.0 + b * 0.4) + b).sin() * 0.55; for d in [-1.0f32, 1.0] { let q = [c[0] + d * 2.7, c[1] - up * 1.4]; pen.flat([q[0] - 3.0, q[1] - 0.6, 6.0, 1.2], [0.06, 0.11, 0.09, 0.85], 0.6, 0, 0.0, Some([q[0], q[1], -d * up])); } } }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(PINE), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { pen.flat(r, s.dye(PINE), 0.0, 0, 0.0, None); pen.flat(f, s.dye(0x24392f), 6.0, 0, 0.0, None); }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { let [x, y, w, h] = r; let c = s.dye(if me { 0x2f5241 } else { 0xdfe8df }); pen.flat(r, c, 4.0, 0, 0.0, None); pen.flat([if me { x + w - 3.0 } else { x }, y, 3.0, h], s.dye(if me { 0xa9c7a4 } else { 0x5f8a6c }), 0.0, 0, 0.0, None); }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 0.5, 4.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(4.0, 0), (3.0, 0)] }
}
