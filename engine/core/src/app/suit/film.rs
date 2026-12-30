//! No year: somebody who has not picked one. Their page stands in front of footage, so what they bring along is a still of that
//! film, its colour, and the typeface of the word they hung over it. Nothing here moves and nothing looks through anything: a
//! film that runs behind a line in a list would empty a battery for something nobody watches.
use super::*;

/// What there is to look at in each still, across and down: a crop is laid so that this stays in it. In the order of `WORLDS`.
const EYE: [[f32; 2]; WORLDS.len()] = [[0.62, 0.36], [0.36, 0.42], [0.6, 0.36], [0.5, 0.42], [0.57, 0.4], [0.7, 0.42], [0.66, 0.52], [0.42, 0.74], [0.5, 0.62], [0.66, 0.42], [0.53, 0.5], [0.8, 0.62], [0.72, 0.4], [0.5, 0.5]];
/// How much of the film a dark sheet hides: words lie on it, and white on the brightest still behind it still reads.
const SHEET: f32 = 0.84;
/// The paper a photo is printed on.
const PRINT: [f32; 4] = [0.955, 0.945, 0.92, 1.0];

/// How bright a colour is to the eye, 0 to 1 (WCAG).
fn light(c: [f32; 4]) -> f32 { let l = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }; 0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2]) }
/// `k` of the way from `a` to `b`.
fn mix(a: [f32; 4], b: [f32; 4], k: f32) -> [f32; 4] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
fn faint(c: [f32; 4], a: f32) -> [f32; 4] { [c[0], c[1], c[2], a] }
/// The film's own colour.
fn mine(a: &App, s: &Suit) -> [f32; 4] { let m = a.own_colour(s.who); hue([m[0], m[1], m[2], 1.0], s.hue) }
/// The same, as deep as it must be for white words to be read on it.
fn deep(c: [f32; 4]) -> [f32; 4] { let mut k = c; while light(k) > 0.175 { k = [k[0] * 0.96, k[1] * 0.96, k[2] * 0.96, 1.0]; } k }
/// The dark of the room the film is shown in.
fn dark(c: [f32; 4]) -> [f32; 4] { mix([0.04, 0.04, 0.046, 1.0], c, 0.075) }

/// The still, filling `r`, with what is worth seeing at `at` of the way across and down. `near`: how much closer than it has to be.
fn still(a: &App, pen: &mut Pen, s: &Suit, r: [f32; 4], at: [f32; 2], near: f32, dim: f32) {
    let k = a.world(s.who); let (w, p) = (&WORLDS[k], Pic::Poster(k as u32)); let have = (pen.ratio)(p).max(0.05); let wide = r[2].max(r[3] * have) * near; let z = [r[2] / wide, r[3] * have / wide];
    let from = |i: usize| (EYE[k][i] - at[i] * z[i]).clamp(0.0, 1.0 - z[i]); pen.art(r, p, Some([from(0), from(1), z[0], z[1]]), 0.0, Fix { sat: w.colour, con: w.contrast, bri: w.exposure.min(1.05) * dim, ..Fix::default() }, None, None);
}
/// The dark sheet again, over the strip of the still that is behind it.
fn bar(a: &App, pen: &mut Pen, s: &Suit, r: [f32; 4], down: f32) { still(a, pen, s, r, [0.6, down], 1.0, 0.8); pen.flat(r, faint(dark(mine(a, s)), SHEET), 0.0, 0, 0.0, None); }

pub struct Film;
impl Cut for Film {
    /// (There is no page to it, and what it is made of is the film itself: only its name is ever asked for.)
    fn least(&self) -> &'static Least { &Least { id: "film", called: "", page: [""; 2], paper: 0x0a0a0c, ink: 0xf7f7f7, accent: 0x2f6f74, letters: "inter-300", cloth: None } }
    fn cloth(&self, a: &App, s: &Suit) -> Cloth {
        let m = mine(a, s); let paper = dark(m); let soft = mix([0.68, 0.68, 0.7, 1.0], m, 0.12); let mut accent = m; while light(accent) < 0.3 { accent = mix(accent, [1.0; 4], 0.06); }
        Cloth { tone: Tone { paper, ink: [0.97; 3], soft: [soft[0], soft[1], soft[2]], line: mix(paper, [1.0; 4], 0.13), lift: mix(mix(paper, [1.0; 4], 0.075), m, 0.12) }, accent, mine: WHITE, theirs: [0.97; 3], face: None, size: 15.0, pad: [14.0, 8.0], round: 16.0 }
    }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        // further down the window a little more of the sky is seen: the film stays behind while the feed goes past it
        // where a photo is going to lie on it the lights are lower, so that the photo is what is looked at
        let down = ((r[1] + r[3] / 2.0 - a.top) / a.h).clamp(0.0, 1.0); still(a, pen, s, r, [0.6, 0.66 - down * 0.3], 1.0, if r[3] > 200.0 { 0.72 } else { 1.0 });
        let m = deep(mine(a, s)); pen.fade(r, [m[0], m[1], m[2]], [0.0, 0.36], [0.3, 1.0], [0.0, 1.0], 0.0);
    }
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], _: f32, round: f32) {
        // the part of the still that lies there when it fills `all`
        let k = a.world(s.who); let (w, p) = (&WORLDS[k], Pic::Poster(k as u32)); let have = (pen.ratio)(p).max(0.05); let wide = all[2].max(all[3] * have); let z = [1.0 / wide, have / wide]; let from = |i: usize| (EYE[k][i] - 0.5 * all[i + 2] * z[i]).clamp(0.0, (1.0 - all[i + 2] * z[i]).max(0.0));
        pen.art(r, p, Some([from(0) + (r[0] - all[0]) * z[0], from(1) + (r[1] - all[1]) * z[1], r[2] * z[0], r[3] * z[1]]), round, Fix { sat: w.colour, con: w.contrast, bri: w.exposure.min(1.05) * 0.86, ..Fix::default() }, None, None);
    }
    fn brim(&self, _: &App, _: &Suit) -> (f32, [f32; 4]) { (0.0, [0.0; 4]) }
    fn corners(&self) -> [(f32, u32); 2] { [(18.0, 0), (4.0, 0)] }
    fn tab(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, faint(dark(mine(a, s)), 0.8), 4.0, 0, 0.0, None); }
    fn edge(&self, w: f32) -> f32 { if w > 560.0 { (w * 0.07).clamp(30.0, 84.0).round() } else { 0.0 } }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        // the lights are down where people talk; the film goes on at the sides
        let [x, y, w, h] = r; let d = dark(mine(a, s)); let edge = self.edge(w); still(a, pen, s, r, [0.6, 0.5], 1.0, 0.8); pen.flat([x + edge, y, w - edge * 2.0, h], faint(d, SHEET), 0.0, 0, 0.0, None);
        if edge > 0.0 { for (v, a) in [(x, [0.0, SHEET]), (x + w - edge, [SHEET, 0.0])] { pen.fade([v, y, edge, h], [d[0], d[1], d[2]], a, [0.0, 1.0], [1.0, 0.0], 0.0); } }
    }
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let d = dark(mine(a, s)); pen.fade([r[0], r[1], r[2], r[3] + 1.0], [d[0], d[1], d[2]], [0.0, 1.0], [0.42, 0.98], [0.0, 1.0], 0.0);
    }
    fn panel(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, faint(dark(mine(a, s)), SHEET), 18.0, 0, 0.0, None); pen.flat(r, [1.0, 1.0, 1.0, 0.12], 18.0, 0, 1.0, None); }
    /// A print: paper all round, and the shadow it throws to its foot.
    fn frame(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] {
        if a.world(s.who) == PLAIN { return r; } // (whoever chose nothing: nothing round it)
        let [x, y, w, h] = r; pen.fade([x + 3.0, y + h, w - 2.0, 9.0], [0.0; 3], [0.4, 0.0], [0.0, 1.0], [0.0, 1.0], 0.0); pen.fade([x + w, y + 3.0, 5.0, h - 2.0], [0.0; 3], [0.25, 0.0], [0.0, 1.0], [1.0, 0.0], 0.0); rims(pen, r, &[((w.min(h) * 0.028).clamp(4.0, 10.0).round(), PRINT)])
    }
    fn name(&self, a: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] {
        // set like the word on their page, in the colour of what that is made of; without one, like the title of a film
        let word = a.house.rooms[s.who].page.things.iter().find_map(|t| if let What::Word { font, of, colour, .. } = &t.what { Some((font.clone(), *of, *colour)) } else { None });
        let ink = match word { Some((_, Stuff::Gold, _)) => [1.0, 0.87, 0.62, 1.0], Some((_, Stuff::Pearl, _)) => [0.98, 0.94, 0.96, 1.0], Some((_, Stuff::Neon, c)) => { let n = NEON[c as usize % NEON.len()]; mix([n[0], n[1], n[2], 1.0], [1.0; 4], 0.3) } _ => [0.97, 0.97, 0.97, 1.0] };
        // (in the app before this one they chose a colour for it; too dark for where it stands, it is as light as it must be)
        let ink = a.house.rooms[s.who].page.old.map_or(ink, |o| { let mut c = [o.ink[0], o.ink[1], o.ink[2], 1.0]; while light(c) < 0.32 { c = mix(c, [1.0; 4], 0.08); } c });
        let thai = thai(t);
        let (face, k, track) = match word.as_ref().map(|w| w.0.as_str()) { None | Some("") => if thai { ("thai-400", 0.94, 0.0) } else { ("inter-300", 0.94, if t.is_ascii() { size * 0.09 } else { 0.0 }) }, Some(f) => (f, match f { "greatvibes" => 1.28, "charm" | "pirata" => 1.14, "monoton" | "silkscreen" => 0.78, "anton" => 0.94, _ => 1.0 }, 0.0) };
        // the marks over Thai letters need the height a taller Latin letter would have had
        let k = if thai { 0.92f32.min(k) } else { k }; let z = (size * k * 2.0).round() / 2.0; let y = at[1] + if thai { (size * 0.1).round() } else { -((z - size) * 0.62).round() }; let [w, h, low] = words(pen, t, face, [at[0], y, at[2]], Look { size: z, track, ..Look::default() }, &[(0.0, 1.5, [0.0, 0.0, 0.0, 0.45])], ink, None); let low = low + y - at[1]; [w, h.min(size * 1.25).max(low), low]
    }
    fn bubble(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, first: bool, last: bool) {
        let c = if me { deep(mine(a, s)) } else { self.cloth(a, s).tone.lift }; let [x, y, w, h] = r; let round = 18f32.min(h / 2.0); pen.flat(r, c, round, 0, 0.0, None);
        // where one thing said follows another the corners are tighter
        let e = if me { x + w - 20.0 } else { x }; if !first { pen.flat([e, y, 20.0, 20.0], c, 5.0, 0, 0.0, None); } if !last { pen.flat([e, y + h - 20.0, 20.0, 20.0], c, 5.0, 0, 0.0, None); }
    }
    fn head(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; bar(a, pen, s, r, 0.5); pen.flat([x, y + h - 1.0, w, 1.0], [1.0, 1.0, 1.0, 0.12], 0.0, 0, 0.0, None); }
    fn foot(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) { let [x, y, w, _] = r; bar(a, pen, s, r, 0.5); pen.flat([x, y, w, 1.0], [1.0, 1.0, 1.0, 0.12], 0.0, 0, 0.0, None); pen.flat(field, self.cloth(a, s).tone.lift, field[3] / 2.0, 0, 0.0, None); }
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        if a.world(s.who) == PLAIN {
            // whoever chose nothing: their face in a round, or the letter their name begins with on what is theirs
            let r = [c[0] - size / 2.0, c[1] - size / 2.0, size, size]; if !a.house.rooms[s.who].face.is_empty() { let p = a.face(s.who); pen.art(r, p, None, size / 2.0, Fix::default(), None, None); return; }
            pen.flat(r, deep(mine(a, s)), size / 2.0, 0, 0.0, None); let t = a.initial(s.who); let look = Look { size: (size * 0.46).round(), ..Look::default() }; let w = pen.kit.ty.measure(&t, Some("inter-700"), look).0; pen.line(c[0] - w / 2.0, c[1] + look.size * 0.35, &t, "inter-700", look, [1.0; 4], [0.0; 2], None, None); return;
        }
        // a small print of their face, white at the foot like the ones pinned to their page
        let (w, h) = (size * 0.84, size); let turn = Some([c[0], c[1], rot]); let (x, y, e) = (c[0] - w / 2.0, c[1] - h / 2.0, (size * 0.07).max(2.0)); let r = [x + e, y + e, w - e * 2.0, w - e * 2.0];
        for (g, k) in [(0.5, 0.22), (2.0, 0.14)] { pen.flat([x - g, y - g + 1.0, w + g * 2.0, h + g * 2.0], [0.0, 0.0, 0.0, k], g + 1.0, 0, 0.0, turn); } pen.flat([x, y, w, h], PRINT, 1.5, 0, 0.0, turn);
        let none = a.house.rooms[s.who].face.is_empty(); let p = if none { Pic::Poster(a.world(s.who) as u32) } else { a.face(s.who) }; pen.art(r, p, None, 0.0, Fix { con: 1.06, ..Fix::default() }, None, turn);
        // (whoever has shown no face: many live in the same place, so the letter their name begins with stands over it)
        if none { pen.flat(r, [0.0, 0.0, 0.0, 0.45], 0.0, 0, 0.0, turn); let t = a.initial(s.who); let face = "inter-700"; let look = Look { size: (r[3] * 0.62).round(), ..Look::default() }; let w = pen.kit.ty.measure(&t, Some(face), look).0; pen.line(r[0] + (r[2] - w) / 2.0, r[1] + r[3] / 2.0 + look.size * 0.35, &t, face, look, [1.0; 4], [0.0; 2], None, turn); }
    }
    fn inside(&self, r: [f32; 4], me: bool, first: bool, last: bool) -> hands::Plate { hands::Plate { tight: Some((if me { r[0] + r[2] - 20.0 } else { r[0] }, !first, !last)), ..covers(r, 0.0, 18.0, 0) } }
}
