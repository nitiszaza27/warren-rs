//! cybercore: everything somebody pinned on one wall, printed in one blue, seen on a screen that is drawn anew from top to bottom. What is said there is a
//! small window with its corners marked (engine/eras/cores-net.mjs).
use super::*;

const VOID: u32 = 0x03031c;
const ICE: u32 = 0xdff0ff;
const VOLT: u32 = 0x1a2bf0;
const LINE: u32 = 0x6fa4ff;
pub struct Cybercore;
impl Cut for Cybercore {
    fn least(&self) -> &'static Least { &Least { id: "cybercore", called: "cybercore", page: [""; 2], paper: VOID, ink: ICE, accent: VOLT, letters: "michroma", cloth: Some(("era/w_cybercore.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { let i = s.dye(ICE); let i = [i[0], i[1], i[2]]; let l = s.dye(LINE); Cloth { tone: Tone { paper: s.dye(VOID), ink: i, soft: [0.60, 0.74, 0.98], line: [l[0], l[1], l[2], 0.4], lift: s.dye(0x0b0d3a) }, accent: s.dye(LINE), mine: [1.0; 3], theirs: i, face: Some("dejacond-400"), size: 15.0, pad: [14.0, 9.0], round: 0.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_cybercore.jpg", 0x0a0c5c); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let [x, y, w, h] = r; let t = a.breath();
        // the picture comes down the screen, and for a moment what it has just passed is brighter
        let tall = h * 0.34; let at = y - tall + (h + tall * 2.0) * (t / 6.5).fract(); let c = [0.42, 0.66, 1.0]; pen.fade([x, at - tall, w, tall], c, [0.0, 0.26], [0.0, 1.0], [0.0, 1.0], 0.0); pen.flat([x, at, w, 1.5], [0.85, 0.95, 1.0, 0.75], 0.0, 0, 0.0, None);
        // it is looking for something: a frame that jumps from one thing to the next
        const SEEN: [(f32, f32, f32, f32); 6] = [(0.10, 0.03, 0.52, 0.12), (0.34, 0.24, 0.40, 0.16), (0.60, 0.17, 0.30, 0.13), (0.50, 0.56, 0.38, 0.14), (0.04, 0.86, 0.40, 0.11), (0.42, 0.62, 0.42, 0.20)];
        let turn = t / 2.6; let (u, v, bw, bh) = SEEN[turn as usize % SEEN.len()]; let k = (turn.fract() * 7.0).min(1.0); let grow = (1.0 - k) * 26.0; let side = w.min(h * 0.6); let q = [x + w * u - grow, y + h * v - grow, side * bw + grow * 2.0, h * bh + grow * 2.0]; ticks(pen, q, 16.0, 2.0, [0.86, 0.95, 1.0, 0.9 * k]);
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, s.dye(VOID), 0.0, 0, 0.0, None); pen.flat([x, y + h - 1.0, w, 1.0], s.dye(LINE), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { let [x, y, w, _] = r; pen.flat(r, s.dye(VOID), 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], s.dye(LINE), 0.0, 0, 0.0, None); pen.flat(f, s.dye(0x0b0d3a), 0.0, 0, 0.0, None); ticks(pen, f, 9.0, 1.5, s.dye(LINE)); }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) {
        if me { pen.flat(r, s.dye(VOLT), 0.0, 0, 0.0, None); ticks(pen, r, 8.0, 1.5, s.dye(0xbcd6ff)); } else { pen.flat(r, s.dye(0x05062a), 0.0, 0, 0.0, None); let l = s.dye(LINE); pen.flat(r, [l[0], l[1], l[2], 0.45], 0.0, 0, 1.0, None); ticks(pen, r, 8.0, 1.5, l); }
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, 0.0, 0) }
}
/// Only the four corners of a frame, `n` long and `k` thick.
fn ticks(pen: &mut Pen, [x, y, w, h]: [f32; 4], n: f32, k: f32, c: [f32; 4]) { let n = n.min(w / 2.0).min(h / 2.0); for (u, v) in [(x, y), (x + w, y), (x, y + h), (x + w, y + h)] { let (l, t) = (if u > x { u - n } else { u }, if v > y { v - k } else { v }); pen.flat([l, t, n, k], c, 0.0, 0, 0.0, None); pen.flat([if u > x { u - k } else { u }, if v > y { v - n } else { v }, k, n], c, 0.0, 0, 0.0, None); } }
