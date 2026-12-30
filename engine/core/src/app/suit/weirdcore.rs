//! weirdcore: a hill nobody is on, under a sky that looks back, photographed by something cheap; and what is said there comes up as a window of a
//! computer that has something to tell you. The eyes are one person's, cut out (engine/eras/cores.mjs).
use super::*;

const GREY: u32 = 0xc0c0c0;
const NAVY: u32 = 0x000082;
/// Raised, as everything was there that could be pressed: light from the top left.
fn raised(pen: &mut Pen, r: [f32; 4], c: [f32; 4]) {
    let [x, y, w, h] = r; pen.flat(r, c, 0.0, 0, 0.0, None); let (l, d) = ([1.0, 1.0, 1.0, 0.95], [0.0, 0.0, 0.0, 0.85]);
    pen.flat([x, y, w, 1.0], l, 0.0, 0, 0.0, None); pen.flat([x, y, 1.0, h], l, 0.0, 0, 0.0, None); pen.flat([x, y + h - 1.0, w, 1.0], d, 0.0, 0, 0.0, None); pen.flat([x + w - 1.0, y, 1.0, h], d, 0.0, 0, 0.0, None);
}
/// Where they float: across and down, how wide, which eye, turned over, when they shut.
const EYES: [(f32, f32, f32, bool, bool, f32); 8] = [(0.30, 0.15, 0.36, false, false, 0.0), (0.76, 0.29, 0.29, true, true, 2.3), (0.44, 0.41, 0.22, true, false, 4.1), (0.62, 0.07, 0.17, false, true, 5.2), (0.94, 0.12, 0.42, false, false, 3.0), (0.05, 0.33, 0.38, true, false, 6.4), (0.19, 0.53, 0.14, false, false, 1.2), (0.84, 0.50, 0.16, true, false, 7.5)];
pub struct Weirdcore;
impl Cut for Weirdcore {
    fn least(&self) -> &'static Least { &Least { id: "weirdcore", called: "weirdcore", page: [""; 2], paper: GREY, ink: 0x000000, accent: NAVY, letters: "arimo-700", cloth: Some(("era/w_weirdcore.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { Cloth { tone: Tone { paper: s.dye(GREY), ink: [0.0; 3], soft: [0.17; 3], line: [0.0, 0.0, 0.0, 0.4], lift: s.dye(0xd9d9d9) }, accent: s.dye(NAVY), mine: [1.0; 3], theirs: [0.0; 3], face: Some("arimo-400"), size: 15.0, pad: [12.0, 8.0], round: 0.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_weirdcore.jpg", 0x1f7be8); eyes(a, pen, r, 0.9); }
    fn wall(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) {
        filled(a, pen, r, "era/w_weirdcore.jpg", 0x1f7be8); let t = a.breath(); eyes(a, pen, r, t);
        // said by nobody, in the letters whatever had no letters of its own came in
        let [x, y, w, h] = r; for (u, v, z, l) in [(0.10, 0.70, 21.0, "you have been here before"), (0.52, 0.88, 15.0, "do you remember the way out")] { let z = z * (w / 402.0).clamp(1.0, 1.5); pen.line(x + w * u, y + h * v, l, "tinos-400", Look { size: z, ..Look::default() }, [0.93, 0.05, 0.05, 1.0], [0.0; 2], None, None); }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { raised(pen, r, s.dye(GREY)); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { raised(pen, r, s.dye(GREY)); let [x, y, w, h] = f; pen.flat(f, [1.0; 4], 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], [0.0, 0.0, 0.0, 0.8], 0.0, 0, 0.0, None); pen.flat([x, y, 1.0, h], [0.0, 0.0, 0.0, 0.8], 0.0, 0, 0.0, None); pen.flat([x, y + h - 1.0, w, 1.0], s.dye(0xdedede), 0.0, 0, 0.0, None); }
    /// The first of a few has the bar with the cross on it.
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, first: bool, _: bool) {
        let [x, y, w, _] = r; if first && w > 40.0 { let b = [x, y - 10.0, w, 11.0]; raised(pen, b, s.dye(GREY)); let n = s.dye(NAVY); pen.ramp([x + 1.0, y - 9.0, w - 2.0, 9.0], [[n[0], n[1], n[2]], [n[0], n[1], n[2]], [0.03, 0.4, 0.75], [0.06, 0.52, 0.82]], [0.0, 0.2, 0.8, 1.0], [1.0, 0.0], 0.0, None); let q = [x + w - 11.0, y - 8.0, 9.0, 7.0]; raised(pen, q, s.dye(GREY)); for d in [-1.0, 1.0] { pen.flat([q[0] + 1.5, q[1] + 3.0, 6.0, 1.1], [0.0, 0.0, 0.0, 1.0], 0.0, 0, 0.0, Some([q[0] + 4.5, q[1] + 3.5, 0.72 * d])); } }
        raised(pen, r, s.dye(if me { NAVY } else { GREY }));
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, 0.0, 0) }
}
fn eyes(a: &mut App, pen: &mut Pen, [x, y, w, h]: [f32; 4], t: f32) {
    // (as large as the place is, but on a desk there are not eyes the size of a plate)
    let k = w.min(h * 0.62).min(560.0); let art = [a.pic("era/w_eye.png"), a.pic("era/w_eye2.png")];
    for (n, (u, v, z, which, over, shut)) in EYES.into_iter().enumerate() {
        let n = n as f32; let c = [x + w * u + (t * 0.21 + n * 1.7).sin() * k * 0.018, y + h * v + (t * 0.33 + n * 2.1).sin() * k * 0.022];
        // each of them shuts now and then, and not all of them at once
        let b = (t + shut) % (6.5 + n * 0.9); let open = if b < 0.26 { 1.0 - (b / 0.26 * std::f32::consts::PI).sin() * 0.94 } else { 1.0 }; let (ew, eh) = (k * z, k * z * 0.56 * open); let uv = if over { [1.0, 0.0, -1.0, 1.0] } else { [0.0, 0.0, 1.0, 1.0] }; pen.art([c[0] - ew / 2.0, c[1] - eh / 2.0, ew, eh], art[usize::from(which)], Some(uv), 0.0, Fix::default(), None, None);
    }
}
