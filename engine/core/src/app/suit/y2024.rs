//! 2024: hi, i'm. One long sentence about somebody, begun for them, with what they filled in marked as with a pen. Paper that is nearly
//! white, black letters, one pale colour, and no photograph needed.
use super::*;

const PAPER: u32 = 0xfbfaf7;
const INK: u32 = 0x161616;
const MARK: u32 = 0xbcdcff;
const LINE: u32 = 0xdedbd2;
const SOFT: u32 = 0x6d6a63;

pub struct Y2024;
impl Cut for Y2024 {
    fn least(&self) -> &'static Least { &Least { id: "2024", called: "2024 เติมคำ", page: [include_str!("../../../../eras/2024.json"), include_str!("../../../../eras/2024.phone.json")], paper: PAPER, ink: INK, accent: MARK, letters: "inter-700", cloth: None } }
    fn stays(&self) -> &'static [&'static str] { &["me"] }
    fn asks(&self) -> &'static [&'static str] { &["into", "ask"] }
    fn calls(&self) -> &'static str { "{} is typing" }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { Cloth { tone: Tone { paper: hex(PAPER), ink: [0.086; 3], soft: [0.40, 0.39, 0.36], line: hex(LINE), lift: hex(0xf1efe8) }, accent: s.dye(MARK), mine: [0.086; 3], theirs: [0.086; 3], face: None, size: 15.0, pad: [14.0, 9.0], round: 16.0 } }
    fn wall(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { pen.flat(r, hex(PAPER), 0.0, 0, 0.0, None); }
    fn brim(&self, _: &App, _: &Suit) -> (f32, [f32; 4]) { (1.0, hex(LINE)) }
    fn corners(&self) -> [(f32, u32); 2] { [(16.0, 0), (0.0, 0)] }
    /// What is filled in is marked, and a name is what they filled in first.
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(MARK), 0.0, 0, 0.0, None); }
    fn panel(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { pen.flat(r, hex(PAPER), 16.0, 0, 0.0, None); pen.flat(r, hex(LINE), 16.0, 0, 1.0, None); }
    fn frame(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) -> [f32; 4] { rims(pen, r, &[(1.0, hex(LINE)), (6.0, hex(PAPER))]) }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { pen.flat(r, if me { s.dye(MARK) } else { hex(0xf1efe8) }, 18.0, 0, 0.0, None); }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 0.0, 18.0, 0) }
    fn head(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, hex(PAPER), 0.0, 0, 0.0, None); pen.flat([x, y + h - 1.0, w, 1.0], hex(LINE), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4], field: [f32; 4]) { pen.flat(r, hex(PAPER), 0.0, 0, 0.0, None); pen.flat([r[0], r[1], r[2], 1.0], hex(LINE), 0.0, 0, 0.0, None); pen.flat(field, hex(0xf1efe8), field[3].min(44.0) / 2.0, 0, 0.0, None); }
    fn lining(&self) -> [f32; 2] { [8.0, 8.0] }
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 { soft(pen, t, [hue(hex(MARK), t.hue), hex(INK), hex(0xf1efe8), hex(INK)], hex(SOFT)) }
    fn albums(&self) -> (&'static str, f32) { ("pictures", 0.0) }
    fn things(&self, _: f32) -> Things { Things { cut: "", face: ("inter-700", INK), rim: false, button: ("inter-700", 15.0, false), pad: 34.0, tall: 44.0, song: 62.0, ink: [1.0; 4], drawn: false, square: false, edge: 0.0, round: 16.0 } }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], _: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or(hex(INK)), at[3].min(62.0) / 2.0, 0, 0.0, None); }
    fn border(&self, _: &mut Pen, _: [f32; 4], _: f32, _: Option<[f32; 4]>) {}
}
