//! coquette: paper with bows on it, a hem of lace, and roses that were laid down there. All of it photographed (engine/eras/cores.mjs).
use super::*;

const ROSE: u32 = 0xe7899f;
const WINE: u32 = 0x5e1f33;
pub struct Coquette;
impl Cut for Coquette {
    fn least(&self) -> &'static Least { &Least { id: "coquette", called: "coquette", page: [""; 2], paper: 0xfff4f4, ink: WINE, accent: ROSE, letters: "greatvibes", cloth: Some(("era/w_coquette.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { let i = s.dye(WINE); Cloth { tone: Tone { paper: s.dye(0xfff4f4), ink: [i[0], i[1], i[2]], soft: [0.49, 0.26, 0.33], line: [i[0], i[1], i[2], 0.2], lift: s.dye(0xfde2e6) }, accent: s.dye(0xf7b9c6), mine: [0.33, 0.08, 0.16], theirs: [0.33, 0.1, 0.17], face: Some("sarabun"), size: 15.5, pad: [15.0, 9.0], round: 18.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) {
        filled(a, pen, r, "era/w_coquette.jpg", 0xfce9eb); let [x, y, w, h] = r; let one = Some([0.0, 0.0, 1.0, 1.0]); let (lace, rose) = (a.pic("era/lace.png"), a.pic("era/roses.png")); let k = (h * 0.075).min(w * 0.17).clamp(8.0, 62.0);
        pen.tile([x, y, w, k], lace, [k * 520.0 / 120.0, k, 0.0, 0.0], 0.0, false, 0.0, None);
        // a bed of them along the foot, the ones behind first
        let z = (w * 0.44).min(h * 0.34).min(260.0); let n = (w / (z * 0.72)).ceil() as i32; for (back, up, big) in [(true, 0.30, 0.8), (false, 0.0, 1.0)] { for i in 0..=n { let z = z * big; let u = x + (i as f32 + if back { 0.5 } else { 0.0 }) * w / n as f32; let dy = dice(17, i as u32 * 2 + u32::from(back)) * z * 0.16; let q = [u - z / 2.0, y + h - z * 0.5 - z * up + dy, z, z * 222.0 / 330.0]; pen.art(q, rose, if (i + i32::from(back)) % 2 == 0 { one } else { Some([1.0, 0.0, -1.0, 1.0]) }, 0.0, Fix::default(), None, None); } }
    }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let [x, y, w, h] = r; let t = a.breath(); let p = a.pic("era/w_petal.png");
        // petals, each at its own pace, turning over as they come down
        for n in 0..9u32 { let (u, v, k) = (dice(5, n * 4), dice(5, n * 4 + 1), dice(5, n * 4 + 2)); let at = (t * (0.018 + 0.016 * k) + v).fract(); let z = 13.0 + 15.0 * k; let turn = t * (0.35 + 0.5 * u) * if n % 2 == 0 { 1.0 } else { -1.0 } + v * 6.0; let c = [x + w * u + (t * 0.7 + v * 6.0).sin() * 22.0, y + (h + 80.0) * at - 40.0]; let flat = 0.45 + 0.55 * (t * 0.9 + u * 6.0).cos().abs(); pen.art([c[0] - z / 2.0, c[1] - z * flat / 2.0, z, z * flat], p, Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix::default(), None, Some([c[0], c[1], turn])); }
    }
    fn head(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, s.dye(0xfff4f4), 0.0, 0, 0.0, None); let p = a.pic("era/lace.png"); let z = 14.0; pen.tile([x, y + h - z, w, z], p, [z * 520.0 / 120.0, z, 0.0, 0.0], 0.0, false, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { pen.flat(r, s.dye(0xfff4f4), 0.0, 0, 0.0, None); pen.flat([r[0], r[1], r[2], 1.0], s.dye(0xf3bcc7), 0.0, 0, 0.0, None); pen.flat(f, [1.0; 4], 20.0, 0, 0.0, None); pen.flat(f, s.dye(0xf3bcc7), 20.0, 0, 1.2, None); }
    /// The first of a few is tied with a bow.
    fn bubble(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, first: bool, _: bool) {
        let [x, y, w, h] = r; let round = 18f32.min(h / 2.0); pen.flat(r, s.dye(if me { 0xf7b9c6 } else { 0xfffafa }), round, 0, 0.0, None); let q = inside(r, 2.5); pen.flat(q, if me { [1.0, 1.0, 1.0, 0.8] } else { s.dye(0xf3bcc7) }, round - 2.5, 0, 1.0, None);
        if first && w > 40.0 { let p = a.pic("era/bow.png"); let z = 21.0; let c = [if me { x + w - 13.0 } else { x + 13.0 }, y + 1.0]; pen.art([c[0] - z / 2.0, c[1] - z * 0.42, z, z * 0.9], p, Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix { sat: 1.15, ..Fix::default() }, None, Some([c[0], c[1], if me { 0.35 } else { -0.35 }])); }
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 3.5, 18.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(16.0, 0), (12.0, 0)] }
}
