//! 2016: the page of one track, made in a bedroom. Behind it the colours of its cover with everything else blurred away, every name on a
//! black label no wider than itself, one orange, and the wave of the song across it all. The rest is white, and flat.
use super::*;

const ORANGE: u32 = 0xff5500;
const BLUE: u32 = 0x0a8fd6;
const RED: u32 = 0xe8304f;
/// The label a name is on: black, whatever lies under it.
const LABEL: [f32; 4] = [0.03, 0.03, 0.03, 1.0];
/// By day, and in a dark app: that site was white and had no night, but everybody listened to it at night.
type Ink = [u32; 2];
const PAPER: Ink = [0xffffff, 0x1f1f22];
const LIFT: Ink = [0xf2f2f2, 0x2c2c30];
const HAIR: Ink = [0xe5e5e5, 0x414146];
fn by(a: &App, c: Ink) -> [f32; 4] { hex(c[usize::from(a.dark)]) }

/// The colours of the cover, as one piece over all of `r`: they are never seen to begin again.
fn sky(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], round: f32) {
    let p = a.pic("era/sky16.jpg"); let k = (all[2] / 1440.0).max(all[3] / 420.0); let z = [1440.0 * k, 420.0 * k]; pen.flat(r, s.dye(0x9c3f8c), round, 0, 0.0, None);
    pen.tile(r, p, [z[0], z[1], all[0] - r[0] + (all[2] - z[0]) / 2.0, all[1] - r[1] + (all[3] - z[1]) / 2.0], round, false, s.hue, None);
}
/// How loud the song is, part by part, `at` of it played.
fn wave(a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4], at: f32) {
    let z = [h * 1116.0 / 216.0, h]; for (art, from, to, turn) in [("era/wave16.png", at, 1.0, 0.0), ("era/wave16o.png", 0.0, at, s.hue)] { let p = a.pic(art); let (l, r) = ((w * from / 3.0).round() * 3.0, (w * to / 3.0).round() * 3.0); if r > l { pen.tile([x + l, y, r - l, h], p, [z[0], z[1], -l, 0.0], 0.0, false, turn, None); } }
}

pub struct Y2016;
impl Cut for Y2016 {
    // (no cloth for others to lay behind their page: its sky goes from one colour to another and would show where it begins again)
    fn least(&self) -> &'static Least { &Least { id: "2016", called: "2016 เพลงห้องนอน", page: [include_str!("../../../../eras/2016.json"), include_str!("../../../../eras/2016.phone.json")], paper: 0xffffff, ink: 0x333333, accent: ORANGE, letters: "arimo-400", cloth: None } }
    fn cloth(&self, a: &App, s: &Suit) -> Cloth {
        Cloth { tone: Tone { paper: by(a, PAPER), ink: if a.dark { [0.93; 3] } else { [0.2; 3] }, soft: if a.dark { [0.64; 3] } else { [0.42; 3] }, line: by(a, HAIR), lift: by(a, LIFT) }, accent: deep(s.dye(ORANGE), if a.dark { 0.4 } else { 0.24 }), mine: if a.dark { [0.93; 3] } else { [0.2; 3] }, theirs: if a.dark { [0.93; 3] } else { [0.2; 3] }, face: Some("arimo-400"), size: 15.0, pad: [13.0, 7.0], round: 3.0 }
    }
    fn calls(&self) -> &'static str { "{} มาแล้วว" }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { sky(a, pen, s, r, r, 0.0); }
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], _: f32, round: f32) { sky(a, pen, s, r, all, round); }
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4]) { sky(a, pen, s, r, all, 0.0); let h = (r[3] * 0.46).round(); wave(a, pen, s, [r[0] + 8.0, r[1] + ((r[3] - h) / 2.0).round(), r[2] - 16.0, h], 0.38); }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; let edge = self.edge(w); if edge > 0.0 { sky(a, pen, s, r, r, 0.0); } pen.flat([x + edge, y, w - edge * 2.0, h], by(a, PAPER), 0.0, 0, 0.0, None); }
    /// The colours of the cover, going over into each other, and the wave of the song at the foot, which is being played.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let t = a.breath(); let p = a.pic("era/sky16.jpg"); pen.flat(r, s.dye(0x9c3f8c), 0.0, 0, 0.0, None); let k = 1.16 + 0.10 * (t * 0.07).sin();
        if h > w { let (long, wide) = (h * k, w * 1.5); pen.sheet([x + w / 2.0 - h / 2.0, y + h / 2.0 - w / 2.0, h, w], p, [long, wide, (h - long) * (0.5 + 0.4 * (t * 0.05).cos()), (w - wide) * 0.5], 0.0, s.hue, Some([x + w / 2.0, y + h / 2.0, std::f32::consts::FRAC_PI_2])); }
        else { let long = (w * k).max(h * 1440.0 / 420.0); let wide = long * 420.0 / 1440.0; pen.sheet(r, p, [long, wide.max(h), (w - long) * (0.5 + 0.4 * (t * 0.05).cos()), (h - wide.max(h)) * 0.5], 0.0, s.hue, None); }
        let tall = (w * 0.24).clamp(64.0, 150.0); let was = pen.op; pen.op *= 0.55; wave(a, pen, s, [x, y + h - tall - 10.0, w, tall], (0.12 + t / 160.0).fract()); pen.op = was;
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn brim(&self, a: &App, _: &Suit) -> (f32, [f32; 4]) { (1.0, by(a, HAIR)) }
    fn tab(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { pen.flat(r, LABEL, 0.0, 0, 0.0, None); }
    fn beside(&self, _: &Cloth) -> [f32; 3] { [0.72; 3] }
    /// The wave of a song, small, for as far as there is no name.
    fn charm(&self, a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) { let k = (h * 0.62).round(); if w > 60.0 { wave(a, pen, s, [x + 6.0, y + ((h - k) / 2.0).round(), w - 14.0, k], 0.38); } }
    /// The top of that page: its colours, the wave, and the cover at the right.
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; sky(a, pen, s, r, r, 0.0); let c = (h - 20.0).max(0.0); let k = (h * 0.52).round(); wave(a, pen, s, [x + 12.0, y + h - k - 8.0, w - c - 36.0, k], 0.38); a.likeness(pen, s, [x + w - c - 10.0, y + 10.0, c, c], 0.0, Fix::default(), None);
    }
    fn panel(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { pen.flat(r, by(a, PAPER), 0.0, 0, 0.0, None); lines(pen, r, 1.0, by(a, HAIR)); }
    fn frame(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) -> [f32; 4] { rims(pen, r, &[(1.0, by(a, HAIR))]) }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (0.0, 0.0, PRINT) }
    fn letter(&self, s: &Suit, _: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("arimo-400", s.dye(0x9c3f8c), [1.0; 3]) }
    /// White on a black label that is as wide as the name.
    fn name(&self, _: &mut App, pen: &mut Pen, _: &Suit, t: &str, [x, y, max]: [f32; 3], size: f32) -> [f32; 3] {
        let by = (size * 0.32).round(); let look = fitted(pen, t, "arimo-400", Look { size: size * 0.92, ..Look::default() }, max - by * 2.0); let w = pen.kit.ty.measure(t, Some("arimo-400"), Look { max: f32::INFINITY, ..look }).0.min(max - by * 2.0);
        pen.flat([x, y - 1.0, (w + by * 2.0).ceil(), (size * 1.3).round() + 2.0], LABEL, 0.0, 0, 0.0, None); let [tw, h, low] = words(pen, t, "arimo-400", [x + by, y, max - by * 2.0], look, &[], [1.0; 4], None); [tw + by * 2.0, h, low]
    }
    /// Nothing round it: a line down the side, red for you and blue for them, as in the chat that forgot everything.
    fn bubble(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { let [x, y, w, h] = r; pen.flat(r, by(a, LIFT), 0.0, 0, 0.0, None); pen.flat([if me { x + w - 3.0 } else { x }, y, 3.0, h], s.dye(if me { RED } else { BLUE }), 0.0, 0, 0.0, None); }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 0.0, 0.0, 0) }
    fn head(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, by(a, PAPER), 0.0, 0, 0.0, None); pen.flat([x, y + h - 2.0, w, 2.0], by(a, HAIR), 0.0, 0, 0.0, None); pen.flat([x, y + h - 2.0, (w * 0.38).round(), 2.0], s.dye(ORANGE), 0.0, 0, 0.0, None); }
    fn foot(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4], field: [f32; 4]) { let [x, y, w, _] = r; pen.flat(r, by(a, PAPER), 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], by(a, HAIR), 0.0, 0, 0.0, None); pen.flat(field, by(a, LIFT), 4.0, 0, 0.0, None); }
    /// Their face in a circle, and on its edge how loud it is: three small bars, for nothing there can be pressed to hear it.
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        let k = size / 2.0; let turn = Some([c[0], c[1], rot]); let e = (size * 0.045).max(1.5); pen.flat([c[0] - k, c[1] - k, size, size], [1.0; 4], k, 0, 0.0, turn); a.likeness(pen, s, [c[0] - k + e, c[1] - k + e, size - e * 2.0, size - e * 2.0], k - e, Fix::default(), turn);
        if size > 36.0 { let u = (size * 0.05).round().max(2.0); let [w, h] = [u * 7.0, u * 6.0]; let [x, y] = [(c[0] + k - w + u).round(), (c[1] + k - h).round()]; pen.flat([x, y, w, h], LABEL, 0.0, 0, 0.0, None); for (n, t) in [2.0, 4.0, 3.0].into_iter().enumerate() { pen.flat([x + u * (1.0 + n as f32 * 2.0), y + h - u * (t + 1.0), u, u * t], s.dye(ORANGE), 0.0, 0, 0.0, None); } }
    }
    fn says(&self) -> u32 { ORANGE }

    fn first(&self) -> &'static str { "non" }
    fn nudge(&self, name: &str) -> Option<String> { Some(format!("you reposted {name}")) }
    fn lining(&self) -> [f32; 2] { [12.0, 10.0] }
    /// Whose it is in small capitals, over the first of what they said; a line down the side of all of it, and no bubble.
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        const F: &str = "arimo-400"; let (x, y, w) = (t.x, t.y, t.w); if t.note { return t.say(pen, x + w / 2.0, y + 6.0, t.text, F, 11.0, 15.0, w, Side::Centre, hex(0x8c8c8c))[1] + 8.0; }
        let c = hue(hex(if t.me { RED } else { BLUE }), t.hue); let mut top = y;
        if t.first {
            top += 10.0; let who = if t.me { "ME".into() } else { t.who.to_uppercase() }; let who = pen.kit.ty.cut(&who, Some("arimo-700"), Look { size: 11.0, max: w * 0.66, ..Look::default() }, 1).unwrap_or(who); t.say(pen, x, top, &who, "arimo-700", 11.0, 15.0, f32::INFINITY, Side::Left, c);
            if !t.when.is_empty() { t.say(pen, x + w, top, t.when, F, 11.0, 15.0, f32::INFINITY, Side::Right, hex(0x8c8c8c)); } top += 17.0;
        }
        let h = if let Some((p, a)) = t.photo { let (pw, ph) = (190.0, (190.0 / a).min(210.0).round()); if t.draw { pen.art([x + 11.0, top + 2.0, pw, ph], p, None, 0.0, Fix::default(), None, None); } ph + 4.0 } else { t.say(pen, x + 11.0, top, t.text, F, 15.0, 21.0, w - 14.0, Side::Left, hex(0x333333))[1].max(21.0) };
        if t.draw { pen.flat([x, top, 2.0, h], c, 0.0, 0, 0.0, None); }
        if let Some(s) = t.tail { t.say(pen, x + 11.0, top + h + 2.0, s, F, 11.0, 15.0, f32::INFINITY, Side::Left, hex(0x8c8c8c)); return top + h + 18.0 - y; } top + h - y
    }
    fn albums(&self) -> (&'static str, f32) { ("sets", 0.0) }
    // (the Thai letters everybody was given for nothing the winter before)
    fn things(&self, _: f32) -> Things { Things { cut: "", face: ("kanit", 0xff5500), rim: false, button: ("arimo-400", 13.0, false), pad: 26.0, tall: 30.0, song: 58.0, ink: hex(0x333333), drawn: true, square: false, edge: 0.0, round: 3.0 } }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], _: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or([1.0; 4]), 3.0, 0, 0.0, None); pen.flat(at, hex(0xe5e5e5), 3.0, 0, 1.0, None); }
    /// A cover is a cover: nothing round it.
    fn border(&self, _: &mut Pen, _: [f32; 4], _: f32, _: Option<[f32; 4]>) {}
}
