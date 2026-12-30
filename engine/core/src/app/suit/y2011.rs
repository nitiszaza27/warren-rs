//! 2011: black, one flat colour, and letters so large and so thin that they do not fit. Nothing here is made to look like a thing:
//! no shine, no paper, no shadow, no round corner. What there is instead is type that runs off the edge, squares that stand in a
//! grid, a photograph from side to side, and everything going one way.
use super::*;

const PINK: u32 = 0xe3007f;
const TILE: u32 = 0x2b2b2b;
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const WHITE: [f32; 4] = [1.0; 4];
/// Thin where it is large; where it is small nobody could read that.
fn cut(size: f32) -> &'static str { if size < 21.0 { "thai-400" } else { "thai-200" } }
/// What you say: the same colour with half the light.
fn dim(c: [f32; 4]) -> [f32; 4] { [c[0] * 0.56, c[1] * 0.56, c[2] * 0.56, 1.0] }

/// Their name as large as `r` is high and larger, begun at its left side and cut off wherever it ends.
fn shout(a: &App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4], size: f32, c: [f32; 4]) {
    let name = a.name(s.who); let look = Look { size, track: -size * 0.03, ..Look::default() }; let clip = held(pen, [x, y, w, h]); pen.line(x + size * 0.02, y + h * 0.5 + size * 0.32, &name, "thai-200", look, c, [0.0; 2], None, None); pen.clip = clip;
}
/// A sign of the year's, white, `d` across.
fn sign(a: &mut App, pen: &mut Pen, which: &str, c: [f32; 2], d: f32) { let p = a.pic(which); pen.art([c[0] - d / 2.0, c[1] - d / 2.0, d, d], p, None, 0.0, Fix::default(), None, None); }
/// The corner of a bubble that points at who says it.
fn beak(pen: &mut Pen, c: [f32; 2], d: f32, col: [f32; 4]) { let k = d * std::f32::consts::FRAC_1_SQRT_2; pen.flat([c[0] - k, c[1] - k, k * 2.0, k * 2.0], col, 0.0, 0, 0.0, Some([c[0], c[1], std::f32::consts::FRAC_PI_4])); }

pub struct Y2011;
impl Cut for Y2011 {
    fn calls(&self) -> &'static str { "{} just checked in" }
    fn least(&self) -> &'static Least { &Least { id: "2011", called: "2011 metro", page: [include_str!("../../../../eras/2011.json"), include_str!("../../../../eras/2011.phone.json")], paper: 0x000000, ink: 0xffffff, accent: PINK, letters: "thai-200", cloth: None } }
    fn albums(&self) -> (&'static str, f32) { ("collection", 0.0) }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let pink = s.dye(PINK);
        Cloth { tone: Tone { paper: BLACK, ink: [1.0; 3], soft: [0.66; 3], line: [1.0, 1.0, 1.0, 0.2], lift: [0.125, 0.125, 0.125, 1.0] }, accent: pink, mine: chats::reads(dim(pink)), theirs: chats::reads(pink), face: Some("thai-400"), size: 15.0, pad: [12.0, 8.0], round: 0.0 }
    }
    /// The photo of their page from edge to edge. Whoever hung none has their colour, and their name on it, larger than there is room for.
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; pen.flat(r, BLACK, 0.0, 0, 0.0, None); let p = a.hung(s, &["big"], "era/m_street.jpg");
        if p != Pic::None { let u = pen.crop(p, w / 2.0, h / 2.0); pen.art(r, p, Some(u), 0.0, Fix { bri: 0.62, ..Fix::default() }, None, None); return; }
        let c = s.dye(PINK); pen.flat(r, c, 0.0, 0, 0.0, None); let z = (h * 0.9).min(w * 0.62); shout(a, pen, s, [x, y, w, h], z, [1.0, 1.0, 1.0, 0.24]);
    }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; pen.flat(r, BLACK, 0.0, 0, 0.0, None); let e = self.edge(w); if e <= 0.0 { return; } let gap = 5.0; let z = e - gap * 2.0; let p = a.hung(s, &["small", "big"], "era/m_window.jpg"); let pink = s.dye(PINK);
        for (side, at) in [x + gap, x + w - e + gap].into_iter().enumerate() { let mut v = y - z * (0.3 + 0.4 * side as f32); let mut n = side * 3; while v < y + h { let q = [at, v, z, z]; match (n * 5 + 2) % 7 { 0 | 3 => pen.flat(q, hex(TILE), 0.0, 0, 0.0, None), 5 if p != Pic::None => { let u = pen.crop(p, z / 2.0, z / 2.0); pen.art(q, p, Some(u), 0.0, Fix::default(), None, None); } _ => pen.flat(q, pink, 0.0, 0, 0.0, None) } v += z + gap; n += 1; } }
    }
    /// Black, and where there is room the squares of their first screen go by on both sides of it.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let t = a.breath(); pen.flat(r, BLACK, 0.0, 0, 0.0, None); let p = a.hung(s, &["big"], "era/m_street.jpg"); let z = (h * 0.44).min(w * 0.62);
        if p == Pic::None { pen.flat(r, dim(s.dye(PINK)), 0.0, 0, 0.0, None); } else {
            // (a little larger than it has to be, so that there is somewhere to go)
            let ratio = (pen.ratio)(p).max(0.2); let tall = h.max(w * 1.12 / ratio); let wide = tall * ratio; let go = 0.5 - 0.5 * (t * 0.05 + 0.9).cos(); let (u, v) = ((wide - w) / wide, (tall - h) / tall); pen.art(r, p, Some([u * go, v * 0.5, 1.0 - u, 1.0 - v]), 0.0, Fix { bri: 0.58, ..Fix::default() }, None, None);
        }
        shout(a, pen, s, [x - 14.0 * (t * 0.05).sin(), y, w + 14.0, z * 1.16], z, [1.0, 1.0, 1.0, 0.30]);
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], _: [f32; 4]) { let c = s.dye(PINK); pen.flat(r, c, 0.0, 0, 0.0, None); let p = a.hung(s, &["big"], "era/m_street.jpg"); if p != Pic::None { let [x, y, w, h] = r; let q = [x + w * 0.42, y, w * 0.58, h]; let u = pen.crop(p, q[2] / 2.0, q[3] / 2.0); pen.art(q, p, Some(u), 0.0, Fix::default(), None, None); } }
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (2.0, s.dye(PINK)) }
    /// An arrow in a ring: there is more, that way.
    fn charm(&self, a: &mut App, pen: &mut Pen, _: &Suit, [x, y, w, h]: [f32; 4]) { let d = (h * 0.56).clamp(17.0, 30.0); sign(a, pen, "era/m_next.png", [x + w + d * 0.5 + 7.0, y + h * 0.5], d); }
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(PINK), 0.0, 0, 0.0, None); }
    /// The upper right corner of their first screen, cut where the card ends.
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) {
        pen.flat([x, y, w, h], BLACK, 0.0, 0, 0.0, None); let gap = (h * 0.045).max(4.0); let z = ((h - gap) * 0.56).round(); let pink = s.dye(PINK); let right = x + w; let low = y + h - gap - z * 0.62;
        let p = a.hung(s, &["big", "small"], "era/m_street.jpg"); let wide = [right - z * 2.0 - gap, y, z * 2.0 + gap, z]; pen.flat(wide, pink, 0.0, 0, 0.0, None); if p != Pic::None { let u = pen.crop(p, wide[2] / 2.0, z / 2.0); pen.art(wide, p, Some(u), 0.0, Fix::default(), None, None); } else { shout(a, pen, s, wide, z * 0.9, WHITE); }
        let step = z + gap; for (n, c) in [pink, hex(TILE), pink].into_iter().enumerate() { pen.flat([right - step * (n + 1) as f32 + gap, low, z, z], c, 0.0, 0, 0.0, None); } pen.flat([right - step * 3.0 + gap, y - z * 0.42, z, z], hex(TILE), 0.0, 0, 0.0, None); let k = z * 0.42; for (n, which) in [(0.0, "era/m_note.png"), (2.0, "era/m_say.png")] { sign(a, pen, which, [right - step * (n + 1.0) + gap + z / 2.0, low + z * 0.34], k); }
    }
    fn panel(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, hex(0x1c1c1c), 0.0, 0, 0.0, None); pen.flat([r[0], r[1], r[2], 3.0], s.dye(PINK), 0.0, 0, 0.0, None); }
    /// A photo is a tile: nothing round it but the black between it and the next, and a bar of their colour it stands on.
    fn frame(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { let e = if r[2].min(r[3]) > 200.0 { 6.0 } else { 4.0 }; pen.flat(r, BLACK, 0.0, 0, 0.0, None); let [x, y, w, h] = inside(r, e); pen.flat([x, y + h - 4.0, w, 4.0], s.dye(PINK), 0.0, 0, 0.0, None); [x, y, w, h - 4.0] }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (0.0, 0.0, PRINT) }
    fn name(&self, _: &mut App, pen: &mut Pen, _: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] { let look = Look { size, track: if size < 21.0 { 0.0 } else { -size * 0.02 }, ..Look::default() }; let face = cut(fitted(pen, t, cut(size), look, at[2]).size); words(pen, t, face, at, look, &[], WHITE, None) }
    fn letter(&self, s: &Suit, _: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("thai-200", s.dye(PINK), [1.0; 3]) }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, first: bool, last: bool) { let c = s.dye(PINK); let c = if me { dim(c) } else { c }; pen.flat(r, c, 0.0, 0, 0.0, None); if me && last { beak(pen, [r[0] + r[2] - 15.0, r[1] + r[3] - 0.5], 7.0, c); } if !me && first { beak(pen, [r[0] + 15.0, r[1] + 0.5], 7.0, c); } }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 0.0, 0.0, 0) }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, _, h] = r; pen.flat(r, BLACK, 0.0, 0, 0.0, None); pen.flat([x, y + h - 3.0, r[2], 3.0], hex(TILE), 0.0, 0, 0.0, None); pen.flat([x, y + h - 3.0, r[2] * 0.24, 3.0], s.dye(PINK), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4], field: [f32; 4]) { pen.flat(r, BLACK, 0.0, 0, 0.0, None); pen.flat(field, [0.125, 0.125, 0.125, 1.0], 0.0, 0, 0.0, None); pen.flat(field, [0.55, 0.55, 0.55, 1.0], 0.0, 0, 2.0, None); }
    /// Straight, whatever way it was put: a square with a smaller one in its corner.
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, _: f32) { let k = size / 2.0; pen.flat([c[0] - k - 2.0, c[1] - k - 2.0, size + 4.0, size + 4.0], BLACK, 0.0, 0, 0.0, None); a.likeness(pen, s, [c[0] - k, c[1] - k, size, size], 0.0, Fix::default(), None); let z = (size * 0.3).round(); let q = [c[0] + k - z, c[1] + k - z, z, z]; pen.flat(q, s.dye(PINK), 0.0, 0, 0.0, None); sign(a, pen, "era/m_note.png", [q[0] + z / 2.0, q[1] + z / 2.0], z * 0.66); }
    /// Five dots go across, all one way: quick, slow where they pass the middle, quick again.
    fn glints(&self, _: &mut App, pen: &mut Pen, _: [f32; 3], [x, y, w, _]: [f32; 4], _: u32, t: f32) { for n in 0..5 { let k = ((t - n as f32 * 0.17) / 3.4).rem_euclid(1.0) * 1.35; if k >= 1.0 { continue; } let v = k * 2.0 - 1.0; let at = 0.5 + 0.13 * v + 0.42 * v * v * v; pen.flat([x + w * at - 2.0, y + 7.0, 4.0, 4.0], [1.0, 1.0, 1.0, (1.0 - v * v).sqrt().min(1.0)], 0.0, 0, 0.0, None); } }

    fn first(&self) -> &'static str { "fon" }
    fn window(&self, name: &str) -> String { name.to_lowercase() }
    fn lining(&self) -> [f32; 2] { [0.0, 6.0] }
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let (x, y, w) = (t.x, t.y, t.w); let grey = hex(0x9b9b9b); if t.note { return t.say(pen, x + 2.0, y + 6.0, t.text, "thai-400", 13.0, 19.0, w - 4.0, Side::Left, grey)[1] + 14.0; }
        let pink = hue(hex(PINK), t.hue); let c = if t.me { dim(pink) } else { pink }; let ink = chats::reads(c); let ink = [ink[0], ink[1], ink[2], 1.0]; let (full, off) = ((w * 0.84).round(), if t.me { 0.0 } else { 7.0 }); let bx = if t.me { x + w - full } else { x };
        let h = if let Some((p, a)) = t.photo { let (pw, ph) = (full - 12.0, ((full - 12.0) / a).min(230.0).round()); if t.draw { pen.flat([bx, y + off, full, ph + 12.0], c, 0.0, 0, 0.0, None); let u = pen.crop(p, pw / 2.0, ph / 2.0); pen.art([bx + 6.0, y + off + 6.0, pw, ph], p, Some(u), 0.0, Fix::default(), None, None); } ph + 12.0 }
        else { let look = Look { size: 15.0, lead: 22.0 / 15.0, max: full - 22.0, hard: t.hard, ..Look::default() }; let th = pen.kit.ty.measure(t.text, Some("thai-400"), look).1; let h = th + 32.0; if t.draw { pen.flat([bx, y + off, full, h], c, 0.0, 0, 0.0, None); } t.say(pen, bx + 11.0, y + off + 7.0, t.text, "thai-400", 15.0, 22.0, full - 22.0, Side::Left, ink); t.say(pen, bx + full - 10.0, y + off + h - 23.0, t.when, "thai-400", 12.0, 18.0, f32::INFINITY, Side::Right, [ink[0], ink[1], ink[2], 0.8]); h };
        if t.draw { if t.me { beak(pen, [bx + full - 18.0, y + h - 0.5], 7.0, c); } else if t.first { beak(pen, [bx + 18.0, y + off + 0.5], 7.0, c); } }
        let under = off + h + if t.me { 7.0 } else { 0.0 }; if let Some(s) = t.tail { t.say(pen, x + w, y + under, s, "thai-400", 12.0, 17.0, f32::INFINITY, Side::Right, grey); } under + 6.0 + if t.tail.is_some() { 18.0 } else { 0.0 }
    }
    fn things(&self, _: f32) -> Things { Things { cut: "", face: ("thai-200", 0xffffff), rim: false, button: ("thai-400", 15.0, false), pad: 28.0, tall: 38.0, song: 62.0, ink: WHITE, drawn: false, square: true, edge: 0.0, round: 0.0 } }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or(hue(hex(PINK), turn)), 0.0, 0, 0.0, None); }
    fn border(&self, _: &mut Pen, _: [f32; 4], _: f32, _: Option<[f32; 4]>) {}
}
