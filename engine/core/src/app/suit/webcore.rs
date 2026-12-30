//! webcore: that hill and everything that was open on it, and the globe that went round the screen when nobody touched anything. They speak in windows, you in
//! the yellow note a computer said things in (engine/eras/cores-net.mjs).
use super::*;

const SAND: u32 = 0xece9d8;
const BLUE: u32 = 0x0a55e0;
const NOTE: u32 = 0xffffe1;
pub struct Webcore;
impl Webcore { fn bar(pen: &mut Pen, s: &Suit, r: [f32; 4], round: f32) { pen.ramp_in(r, [0x3f97ff, 0x0b5fe8, 0x0552da, 0x0a49b8].map(|c| { let c = s.dye(c); [c[0], c[1], c[2]] }), [0.0, 0.14, 0.82, 1.0], [0.0, 1.0], round, 6, None); } }
impl Cut for Webcore {
    fn least(&self) -> &'static Least { &Least { id: "webcore", called: "webcore", page: [""; 2], paper: SAND, ink: 0x101418, accent: BLUE, letters: "dejavu-700", cloth: Some(("era/w_webcore.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { Cloth { tone: Tone { paper: s.dye(SAND), ink: [0.05, 0.06, 0.08], soft: [0.32, 0.33, 0.30], line: [0.0, 0.0, 0.0, 0.25], lift: [1.0; 4] }, accent: s.dye(BLUE), mine: [0.05; 3], theirs: [0.05, 0.06, 0.08], face: Some("dejavu-400"), size: 13.5, pad: [13.0, 9.0], round: 3.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_webcore.jpg", 0x5aa8f0); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let [x, y, w, h] = r; let t = a.breath();
        // from one side of the glass to the other, and back wherever it comes to an end
        let back = |v: f32| { let k = v.rem_euclid(2.0); if k > 1.0 { 2.0 - k } else { k } }; let d = (w.min(h) * 0.24).clamp(70.0, 130.0); let p = a.pic("era/a_globe.png"); let c = [x + (w - d) * back(0.62 + t * 21.0 / (w - d).max(1.0)), y + (h - d) * back(0.18 + t * 27.0 / (h - d).max(1.0))]; pen.art([c[0], c[1], d, d], p, None, 0.0, Fix::default(), None, None);
        let p = a.pic("era/tw_sparkle.png"); let step = (t * 9.0) as u32; for n in 0..10u32 { let (k, lap) = ((step + n * 7) % 24, (step + n * 7) / 24); twinkle(pen, p, [x + w * dice(n + lap * 17, 3), y + h * dice(n + lap * 17, 4)], k, 1.0 + (n % 2) as f32, 0.0); }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.ramp(r, [0xfaf9f4, 0xf1efe2, SAND, 0xdcd8c0].map(|c| { let c = s.dye(c); [c[0], c[1], c[2]] }), [0.0, 0.3, 0.8, 1.0], [0.0, 1.0], 0.0, None); Self::bar(pen, s, [x, y + h - 4.0, w, 4.0], 0.0); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { let [x, y, w, _] = r; pen.flat(r, s.dye(SAND), 0.0, 0, 0.0, None); Self::bar(pen, s, [x, y, w, 4.0], 0.0); pen.flat(f, [1.0; 4], 0.0, 0, 0.0, None); pen.flat(f, s.dye(0x7f9db9), 0.0, 0, 1.0, None); }
    /// Theirs is a window, with its bar over the first of a few; yours the note, with its point at whoever says it.
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, first: bool, last: bool) {
        let [x, y, w, h] = r; pen.glow([x + 1.0, y + 2.0, w, h], [0.0, 0.08, 0.2, 0.42], 4.0, 5.0);
        if me { let line = [0.0, 0.0, 0.0, 1.0]; if last { let c = [x + w - 17.0, y + h - 1.0]; for (k, c1) in [(6.0, line), (4.6, s.dye(NOTE))] { pen.flat([c[0] - k, c[1] - k, k * 2.0, k * 2.0], c1, 0.0, 0, 0.0, Some([c[0], c[1], std::f32::consts::FRAC_PI_4])); } } pen.flat(r, line, 7.0, 0, 0.0, None); pen.flat([x + 1.0, y + 1.0, w - 2.0, h - 2.0], s.dye(NOTE), 6.0, 0, 0.0, None); return; }
        let b = s.dye(BLUE); if first && w > 40.0 { Self::bar(pen, s, [x, y - 9.0, w, 12.0], 4.0); let q = [x + w - 11.5, y - 7.0, 8.0, 7.0]; pen.flat(q, s.dye(0xe0502a), 1.5, 0, 0.0, None); pen.flat(q, [1.0, 1.0, 1.0, 0.8], 1.5, 0, 0.8, None); }
        pen.flat(r, b, 0.0, 0, 0.0, None); pen.flat([x + 2.0, y + if first { 1.0 } else { 2.0 }, w - 4.0, h - if first { 3.0 } else { 4.0 }], [1.0; 4], 0.0, 0, 0.0, None);
    }
    fn inside(&self, r: [f32; 4], me: bool, _: bool, _: bool) -> hands::Plate { if me { covers(r, 1.0, 6.0, 0) } else { covers(r, 2.0, 0.0, 0) } }
}
