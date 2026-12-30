//! sun & moon: one of the two is the day and the other the night. Which is which follows from who they are, so both see the same without having agreed
//! on it; and on either phone your own side is yours. The stars are on the side of the night.
use super::*;

const NIGHT: u32 = 0x16223f;
const DAY: u32 = 0xfdf6e2;
pub struct SunMoon;
/// Am I the day?
fn day(a: &App, s: &Suit) -> bool { let id = |i: usize| a.house.rooms.get(i).map_or("", |r| r.id.as_str()); s.who == 0 || id(0) <= id(s.who) }
impl Cut for SunMoon {
    fn least(&self) -> &'static Least { &Least { id: "sunmoon", called: "sun & moon", page: [""; 2], paper: DAY, ink: NIGHT, accent: 0xf2b632, letters: "tinos-700", cloth: Some(("era/w_day_sun.jpg", [420.0, 420.0])) } }
    /// Whoever is the night has it dark all round.
    fn cloth(&self, a: &App, s: &Suit) -> Cloth {
        let (sun, moon) = ([0.24, 0.16, 0.02], [0.93, 0.95, 1.0]); let face = Some("thai-400");
        if day(a, s) { Cloth { tone: Tone { paper: hex(DAY), ink: [0.1, 0.13, 0.23], soft: [0.34, 0.36, 0.44], line: [0.1, 0.13, 0.23, 0.18], lift: hex(0xf3e8c8) }, accent: hex(0xffd566), mine: sun, theirs: moon, face, size: 15.0, pad: [14.0, 9.0], round: 17.0 } }
        else { Cloth { tone: Tone { paper: hex(NIGHT), ink: [0.94, 0.95, 1.0], soft: [0.7, 0.75, 0.88], line: [1.0, 1.0, 1.0, 0.18], lift: hex(0x26365c) }, accent: hex(0x9db4ff), mine: moon, theirs: sun, face, size: 15.0, pad: [14.0, 9.0], round: 17.0 } }
    }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let d = day(a, s); filled(a, pen, r, if d { "era/w_day_sun.jpg" } else { "era/w_day_moon.jpg" }, 0x7f93ad); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        self.ground(a, pen, s, r); let d = day(a, s); let [x, y, w, h] = r; let t = a.breath();
        // (the night ends where the picture lets the day in: a slanted line, a little further over at the top)
        let night = |u: f32, v: f32| if d { u < 0.46 - 0.12 * v } else { u > 0.54 + 0.12 * (1.0 - v) };
        for n in 0..34u32 { let (u, v, k) = (dice(3, n * 3), dice(3, n * 3 + 1) * 0.8, dice(3, n * 3 + 2)); if !night(u, v) { continue; } let on = 0.25 + 0.75 * (t * (0.6 + k) + u * 40.0).sin().max(0.0).powi(2); let c = [x + w * u, y + h * v]; let z = 0.8 + 1.1 * k; pen.dot(c, z, [1.0, 1.0, 0.94], on); if k > 0.72 { let l = z * 7.0 * on; pen.flat([c[0] - l, c[1] - 0.35, l * 2.0, 0.7], [1.0, 1.0, 0.94, 0.6 * on], 0.0, 0, 0.0, None); pen.flat([c[0] - 0.35, c[1] - l, 0.7, l * 2.0], [1.0, 1.0, 0.94, 0.6 * on], 0.0, 0, 0.0, None); } }
        // one falls every now and then
        let k = (t / 11.0).fract() * 11.0; if k < 0.7 { let at = k / 0.7; let n = (t / 11.0) as u32; let from = [x + w * if d { 0.04 + 0.16 * dice(9, n) } else { 0.62 + 0.14 * dice(9, n) }, y + h * (0.05 + 0.4 * dice(9, n + 50))]; for b in 0..14 { let q = at - b as f32 * 0.022; if q > 0.0 { pen.dot([from[0] + q * w * 0.2, from[1] + q * w * 0.13], 1.5 * (1.0 - b as f32 / 14.0), [1.0; 3], (1.0 - b as f32 / 14.0) * (at * std::f32::consts::PI).sin()); } } }
    }
    fn head(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let c = self.cloth(a, s).tone; pen.flat(r, c.paper, 0.0, 0, 0.0, None); pen.flat([r[0], r[1] + r[3] - 1.0, r[2], 1.0], c.line, 0.0, 0, 0.0, None); }
    fn foot(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { let c = self.cloth(a, s).tone; pen.flat(r, c.paper, 0.0, 0, 0.0, None); pen.flat(f, c.lift, 20.0, 0, 0.0, None); }
    /// The day's are warm and have the sun on them; the night's are dark with a thin light round them.
    fn bubble(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, last: bool) {
        let round = 17f32.min(r[3] / 2.0); let sq = if !last { 0 } else if me { 4 } else { 8 }; let three = |c: u32| { let c = hex(c); [c[0], c[1], c[2]] };
        if day(a, s) == me { pen.ramp_in(r, [0xfff1b8, 0xffe38a, 0xffd566, 0xffcb52].map(three), [0.0, 0.35, 0.75, 1.0], [0.3, 0.95], round, sq, None); pen.flat(r, [1.0, 1.0, 1.0, 0.7], round, sq, 1.0, None); }
        else { pen.ramp_in(r, [0x2a3b6b, 0x22315a, 0x1b284b, 0x172240].map(three), [0.0, 0.35, 0.75, 1.0], [0.3, 0.95], round, sq, None); pen.flat(r, [0.72, 0.8, 1.0, 0.55], round, sq, 1.0, None); }
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, 17.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(16.0, 0), (12.0, 0)] }
}
