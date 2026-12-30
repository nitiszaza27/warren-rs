//! bff: what lay in the bag of two who are never seen apart, spread out on a school skirt; what they say to each other is cut out like the stickers from a photo booth.
use super::*;

const PLUM: u32 = 0x541034;
pub struct Bff;
impl Cut for Bff {
    fn least(&self) -> &'static Least { &Least { id: "bff", called: "bff", page: [""; 2], paper: 0xffeef5, ink: PLUM, accent: 0xff8fbd, letters: "mali", cloth: Some(("era/w_bff.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { let i = s.dye(PLUM); let i = [i[0], i[1], i[2]]; Cloth { tone: Tone { paper: s.dye(0xffeef5), ink: i, soft: [0.47, 0.2, 0.34], line: [i[0], i[1], i[2], 0.2], lift: s.dye(0xffd9e8) }, accent: s.dye(0xffa9cd), mine: i, theirs: [0.05, 0.2, 0.33], face: Some("mali"), size: 15.5, pad: [15.0, 9.0], round: 18.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_bff.jpg", 0xffd3e4); }
    fn wall(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) {
        let [x, y, z] = filled(a, pen, r, "era/w_bff.jpg", 0xffd3e4); let t = a.breath(); let (cd, fly) = (a.pic("era/cd.png"), a.pic("era/fly1.png")); let one = Some([0.0, 0.0, 1.0, 1.0]);
        // the disc goes round as it did in the player
        let (c, k) = ([x + z * 0.6, y + z * 0.17], z * 0.2); pen.glow([c[0] - k * 0.4, c[1] - k * 0.28, k * 0.8, k * 0.72], [0.3, 0.05, 0.15, 0.25], k * 0.36, 10.0); pen.art([c[0] - k / 2.0, c[1] - k * 0.403, k, k * 0.806], cd, one, 0.0, Fix::default(), None, Some([c[0], c[1], (t * 0.8).sin() * 0.16]));
        // and these flap: a few beats, then a while with their wings open
        for (n, (u, v, w, turn)) in [(0.39, 0.33, 0.13, -0.3), (0.67, 0.53, 0.10, 0.45), (0.12, 0.62, 0.12, 0.2), (0.90, 0.60, 0.11, -0.4)].into_iter().enumerate() {
            let n = n as f32; let beat = (t * 0.5 + n * 0.37).fract(); let open = if beat < 0.4 { 0.55 + 0.45 * (beat / 0.4 * std::f32::consts::TAU * 3.0).cos() } else { 1.0 }; let (bw, bh) = (z * w * open.max(0.12), z * w * 0.923); let c = [x + z * u + (t * 0.4 + n).sin() * z * 0.006, y + z * v + (t * 0.55 + n * 2.0).cos() * z * 0.008]; pen.art([c[0] - bw / 2.0, c[1] - bh / 2.0, bw, bh], fly, one, 0.0, Fix::default(), None, Some([c[0], c[1], turn]));
        }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(0xffeef5), 0.0, 0, 0.0, None); dashes(pen, [r[0], r[1] + r[3] - 3.0, r[2]], 1.5, 7.0, 12.0, s.dye(0xff8fbd)); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { pen.flat(r, s.dye(0xffeef5), 0.0, 0, 0.0, None); dashes(pen, [r[0], r[1] + 2.0, r[2]], 1.5, 7.0, 12.0, s.dye(0xff8fbd)); pen.flat(f, [1.0; 4], 20.0, 0, 0.0, None); pen.flat(f, s.dye(0xffb3d1), 20.0, 0, 1.5, None); }
    /// Cut out with a white margin, and lying a little above the cloth.
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { let round = 18f32.min(r[3] / 2.0); pen.glow([r[0] + 1.0, r[1] + 3.0, r[2] - 2.0, r[3] - 1.0], [0.35, 0.05, 0.18, 0.28], round, 5.0); pen.flat(r, [1.0; 4], round, 0, 0.0, None); pen.flat(inside(r, 3.0), if me { s.dye(0xffb3d1) } else { hex(0xc4e7ff) }, round - 3.0, 0, 0.0, None); }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 3.0, 18.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(16.0, 0), (12.0, 0)] }
}
