//! lofi: the city at night behind a wet window. Drops run down it, and what is said is lit as the lights out there are.
use super::*;

const NIGHT: u32 = 0x10151f;
pub struct Lofi;
impl Cut for Lofi {
    fn least(&self) -> &'static Least { &Least { id: "lofi", called: "lofi", page: [""; 2], paper: NIGHT, ink: 0xf3efe4, accent: 0xf0b85a, letters: "yusei", cloth: Some(("era/w_lofi.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { Cloth { tone: Tone { paper: s.dye(NIGHT), ink: [0.96, 0.94, 0.9], soft: [0.68, 0.72, 0.8], line: [1.0, 1.0, 1.0, 0.15], lift: s.dye(0x222a3b) }, accent: s.dye(0xf3bf66), mine: [0.17, 0.1, 0.02], theirs: [0.95, 0.96, 1.0], face: Some("thai-400"), size: 15.0, pad: [14.0, 9.0], round: 16.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_lofi.jpg", 0x131a26); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let [x, y, w, h] = r; let t = a.breath();
        // a drop stands, gathers and runs, stands again; behind it the way it came stays wet for a moment
        for n in 0..22u32 { let (u, v, k) = (dice(41, n * 3), dice(41, n * 3 + 1), dice(41, n * 3 + 2)); let at = t * (0.022 + 0.05 * k) + v; let (step, part) = ((at * 7.0).floor(), (at * 7.0).fract()); let run = ((step + if part < 0.55 { 0.0 } else { let q = (part - 0.55) / 0.45; q * q * (3.0 - 2.0 * q) }) / 7.0 + u * 5.3).fract(); let z = 1.6 + 2.4 * k; let c = [x + w * u + (run * 22.0 + u * 9.0).sin() * 2.5, y - 10.0 + (h + 20.0) * run]; let long = 16.0 + 46.0 * k * if part > 0.55 { 1.0 } else { 0.55 };
            pen.fade([c[0] - z * 0.42, c[1] - long, z * 0.84, long], [0.82, 0.88, 1.0], [0.0, 0.20], [0.0, 1.0], [0.0, 1.0], z * 0.4); pen.flat([c[0] - z, c[1] - z * 1.15, z * 2.0, z * 2.4], [0.70, 0.78, 0.95, 0.42], z, 0, 0.0, None); pen.dot([c[0] - z * 0.3, c[1] - z * 0.35], z * 0.32, [1.0; 3], 0.85); }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { pen.flat(r, s.dye(NIGHT), 0.0, 0, 0.0, None); pen.flat(f, s.dye(0x222a3b), 20.0, 0, 0.0, None); }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, last: bool) { let round = 16f32.min(r[3] / 2.0); let sq = if !last { 0 } else if me { 4 } else { 8 }; let three = |c: u32| { let c = s.dye(c); [c[0], c[1], c[2]] }; if me { pen.glow([r[0] + 4.0, r[1] + 3.0, r[2] - 8.0, r[3] - 6.0], [1.0, 0.68, 0.25, 0.42], round, 12.0); pen.ramp_in(r, [0xffd58c, 0xf8c670, 0xf0b65a, 0xe9aa4c].map(three), [0.0, 0.35, 0.75, 1.0], [0.0, 1.0], round, sq, None); } else { pen.flat(r, s.dye(0x25304a), round, sq, 0.0, None); pen.flat(r, [0.62, 0.74, 1.0, 0.4], round, sq, 1.0, None); } }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, 16.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(16.0, 0), (12.0, 0)] }
}
