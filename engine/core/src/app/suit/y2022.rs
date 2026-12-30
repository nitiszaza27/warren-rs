//! 2022: the cover of a magazine about one person. A photograph in black and white, whatever it was before, one flat colour, and their
//! name as large as there is room for. Black lines hold the rest apart, and nothing is round.
use super::*;

const PINK: u32 = 0xf29bbd;
const BLACK: u32 = 0x111111;

pub struct Y2022;
impl Cut for Y2022 {
    fn least(&self) -> &'static Least { &Least { id: "2022", called: "2022 ปกนิตยสาร", page: [include_str!("../../../../eras/2022.json"), include_str!("../../../../eras/2022.phone.json")], paper: 0xf8cbdc, ink: BLACK, accent: BLACK, letters: "anton", cloth: None } }
    fn stays(&self) -> &'static [&'static str] { &["me"] }
    fn asks(&self) -> &'static [&'static str] { &["about", "likes"] }
    fn calls(&self) -> &'static str { "{} is in the studio" }
    fn weave(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], _: [f32; 4], _: f32, round: f32) { pen.flat(r, s.dye(PINK), round, 0, 0.0, None); }
    /// Their colour, and the photograph of the cover at its end.
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], _: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, s.dye(PINK), 0.0, 0, 0.0, None); let p = a.hung(s, &["me"], "era/q_sea.jpg"); if p != Pic::None { let q = [x + w * 0.5, y, w * 0.5, h]; let u = pen.crop(p, q[2] / 2.0, h / 2.0); pen.art(q, p, Some(u), 0.0, Fix { sat: 0.0, con: 1.2, ..Fix::default() }, None, None); } }
    fn brim(&self, _: &App, _: &Suit) -> (f32, [f32; 4]) { (2.0, hex(BLACK)) }
    /// Their colour, and their name on it, larger than there is room for.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; pen.flat(r, s.dye(PINK), 0.0, 0, 0.0, None); let name = a.name(s.who); let size = (w * 0.62).min(h * 0.5); let look = Look { size, ..Look::default() };
        let clip = held(pen, r); pen.line(x + 6.0, y + h - size * 0.12, &name, "anton", look, [0.0, 0.0, 0.0, 0.07], [0.0; 2], None, None); pen.clip = clip;
    }
    fn letter(&self, s: &Suit, _: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("anton", s.dye(PINK), [0.067; 3]) }
    fn frame(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) -> [f32; 4] { rims(pen, r, &[(3.0, hex(BLACK))]) }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (0.0, 0.0, PRINT) }
    fn says(&self) -> u32 { PINK }
    fn albums(&self) -> (&'static str, f32) { ("issues", 0.0) }
    fn things(&self, _: f32) -> Things { Things { cut: "", face: ("anton", BLACK), rim: false, button: ("arimo-700", 14.0, false), pad: 30.0, tall: 40.0, song: 62.0, ink: hex(PINK), drawn: false, square: true, edge: 0.0, round: 0.0 } }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], _: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or(hex(BLACK)), 0.0, 0, 0.0, None); }
    fn border(&self, _: &mut Pen, _: [f32; 4], _: f32, _: Option<[f32; 4]>) {}
}
