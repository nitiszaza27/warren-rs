//! 2023: what is playing, on the screen of a phone. The cover, large, with round corners; behind it one deep colour that gets darker
//! further down; a line that says how far the song is; and what they have to say set as large as the words of a song.
use super::*;

const TOP: u32 = 0xa8324f;
const LOW: u32 = 0x3a1420;
const CARD: u32 = 0x5a1c2f;
const PALE: u32 = 0xe5b9c4;
/// What is meant to be seen on the dark: the colour of the page is as dark as its cards.
const ROSE: u32 = 0xf08aa2;
/// From above to below, as the page does.
fn dusk(pen: &mut Pen, s: &Suit, r: [f32; 4], [_, y, _, h]: [f32; 4], round: f32) {
    let (a, b) = (s.dye(TOP), s.dye(LOW)); pen.flat(r, b, round, 0, 0.0, None); let at = |v: f32| (1.0 - (v - y) / h.max(1.0)).clamp(0.0, 1.0); pen.fade(r, [a[0], a[1], a[2]], [at(r[1]), at(r[1] + r[3])], [0.0, 1.0], [0.0, 1.0], round);
}

pub struct Y2023;
impl Cut for Y2023 {
    fn least(&self) -> &'static Least { &Least { id: "2023", called: "2023 กำลังเล่น", page: [include_str!("../../../../eras/2023.json"), include_str!("../../../../eras/2023.phone.json")], paper: LOW, ink: 0xffffff, accent: TOP, letters: "inter-700", cloth: None } }
    fn stays(&self) -> &'static [&'static str] { &["me"] }
    fn calls(&self) -> &'static str { "{} is listening here" }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let p = s.dye(PALE); Cloth { tone: Tone { paper: s.dye(LOW), ink: [1.0; 3], soft: [p[0], p[1], p[2]], line: [1.0, 1.0, 1.0, 0.16], lift: s.dye(CARD) }, accent: s.dye(ROSE), mine: chats::reads(s.dye(TOP)), theirs: [1.0; 3], face: None, size: 15.0, pad: [14.0, 9.0], round: 14.0 }
    }
    fn weave(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], _: f32, round: f32) { dusk(pen, s, r, all, round); }
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4]) { dusk(pen, s, r, all, 0.0); let [x, y, w, h] = r; let p = a.hung(s, &["me"], "era/q_rain.jpg"); let z = h - 16.0; if p != Pic::None && w > z + 16.0 { let u = pen.crop(p, z / 2.0, z / 2.0); pen.art([x + w - z - 8.0, y + 8.0, z, z], p, Some(u), 5.0, Fix::default(), None, None); } }
    fn wall(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { dusk(pen, s, r, r, 0.0); }
    fn bare(&self) -> bool { false }
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (1.0, s.dye(CARD)) }
    fn corners(&self) -> [(f32, u32); 2] { [(12.0, 0), (8.0, 0)] }
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(LOW), 8.0, 0, 0.0, None); }
    fn panel(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(CARD), 14.0, 0, 0.0, None); }
    /// How far the song is, along the foot of the card.
    fn trim(&self, _: &mut App, pen: &mut Pen, _: &Suit, [x, y, w, h]: [f32; 4]) { let r = [x + 14.0, y + h - 14.0, w - 28.0, 4.0]; pen.flat(r, [1.0, 1.0, 1.0, 0.3], 2.0, 0, 0.0, None); pen.flat([r[0], r[1], (r[2] * 0.38).round(), 4.0], WHITE, 2.0, 0, 0.0, None); }
    fn frame(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { rims(pen, r, &[(6.0, s.dye(CARD))]) }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (0.0, 0.0, PRINT) }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { pen.flat(r, s.dye(if me { TOP } else { CARD }), 18.0, 0, 0.0, None); }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 0.0, 18.0, 0) }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(LOW), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) { pen.flat(r, s.dye(LOW), 0.0, 0, 0.0, None); pen.flat(field, s.dye(CARD), field[3].min(44.0) / 2.0, 0, 0.0, None); }
    fn says(&self) -> u32 { TOP }
    fn lining(&self) -> [f32; 2] { [8.0, 8.0] }
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 { soft(pen, t, [hue(hex(TOP), t.hue), WHITE, hue(hex(CARD), t.hue), WHITE], hue(hex(PALE), t.hue)) }
    fn albums(&self) -> (&'static str, f32) { ("albums", 0.0) }
    fn things(&self, turn: f32) -> Things { Things { cut: "", face: ("inter-700", 0xffffff), rim: false, button: ("inter-700", 15.0, false), pad: 34.0, tall: 44.0, song: 62.0, ink: hue(hex(LOW), turn), drawn: false, square: false, edge: 0.0, round: 10.0 } }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], _: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or(WHITE), at[3].min(62.0) / 2.0, 0, 0.0, None); }
    fn border(&self, _: &mut Pen, _: [f32; 4], _: f32, _: Option<[f32; 4]>) {}
}
const WHITE: [f32; 4] = [1.0; 4];
