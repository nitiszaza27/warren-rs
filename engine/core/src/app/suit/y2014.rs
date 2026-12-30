//! 2014: a page nobody was meant to find. Pale paper, thin letters set wide apart, photographs with the colour washed out of
//! them, and one blue: the blue of messages. It is the quiet one, so what carries it is a single photograph, never a pattern.
use super::*;

const BLUE: u32 = 0x0a6cf0;
const WHITE: [f32; 4] = [1.0; 4];
/// Every colour of it twice: by day, and in a dark app. Half of those pages were black, with the same letters, the same hairline and the same photographs on them: that is its night.
type Ink = [u32; 2];
const PAPER: Ink = [0xf4f4f3, 0x0f1012];
const SHEET: Ink = [0xffffff, 0x17181b];
const LIFT: Ink = [0xf1f1f0, 0x212327];
const HAIR: Ink = [0xdcdcdc, 0x383b41];
const BAR: Ink = [0xf7f7f7, 0x1b1c20];
const RULE: Ink = [0xc8c8c8, 0x3e4147];
const NAME: Ink = [0x222222, 0xe6e8ea];
const THEIRS: Ink = [0xe5e5ea, 0x2a2c31];
fn by(a: &App, c: Ink) -> [f32; 4] { hex(c[usize::from(a.dark)]) }
/// Left in the sun: little colour, black that is only grey. At night the same with the light out.
fn faded(a: &App) -> Fix { if a.dark { Fix { sat: 0.2, con: 0.86, bri: 0.78, tint: [0.955, 0.98, 1.0, 1.0] } } else { Fix { sat: 0.22, con: 0.74, bri: 1.24, tint: [0.965, 0.985, 1.0, 1.0] } } }

/// One photograph, `pw` wide, at the right end of `r`. What is left of it is the same one turned over, so its paper simply goes on. `mid` is how far down it the middle of `r` is.
fn bleed(pen: &mut Pen, p: Pic, [x, y, w, h]: [f32; 4], pw: f32, mid: f32, flip: bool, fix: Fix) {
    let ratio = (pen.ratio)(p).max(0.2); let pw = pw.max(h * ratio); let ph = pw / ratio; let top = y + (h * 0.5 - ph * mid).clamp(h - ph, 0.0);
    for k in 0..(w / pw).ceil() as usize { let uv = if (k % 2 == 1) != flip { [1.0, 0.0, -1.0, 1.0] } else { [0.0, 0.0, 1.0, 1.0] }; pen.art([x + w - pw * (k + 1) as f32, top, pw + 1.0, ph], p, Some(uv), 0.0, fix, None, None); }
}
/// The photo they hung third on their page. When they did not: the boots in the sample house, and trees in the mist for everybody else.
fn third(a: &mut App, s: &Suit) -> (Pic, bool) { match a.hung(s, &["three"], "") { Pic::None => { let boots = a.born(s.who); (a.pic(if boots { "era/t_boots.jpg" } else { "era/t_pine.jpg" }), boots) } p => (p, false) } }
/// The photo in a place of their page: what they hung there, else one they posted, the newest first. That is how the page itself is filled.
fn photo(a: &mut App, s: &Suit, slot: &str, nth: usize, or: &str) -> Pic {
    match a.hung(s, &[slot], or) { Pic::None => { let k = a.posts_of(s.who).into_iter().flat_map(|k| a.house.posts[k].photos.iter()).nth(nth).cloned(); a.pic(&k.unwrap_or_default()) } p => p }
}

/// White paper with a hairline, and the place on it for a photograph.
fn panelled(a: &App, pen: &mut Pen, r: [f32; 4]) -> [f32; 4] { let [x, y, w, h] = r; pen.flat(r, by(a, SHEET), 0.0, 0, 0.0, None); lines(pen, r, 1.0, by(a, HAIR)); let e = if w.min(h) > 200.0 { 10.0 } else { 6.0 }; [x + e, y + e, w - e * 2.0, h - e * 2.0] }
/// The same letters in any ink: white, on a photograph.
pub fn thin(pen: &mut Pen, t: &str, at: [f32; 3], size: f32, ink: [f32; 4]) -> [f32; 3] {
    // Thai has no thin letters in that face, and set as wide apart its words fall to pieces
    let thai = thai(t); let (face, k, track) = if thai { ("sarabun", 0.86, 0.07) } else { ("inter-300", 0.92, 0.24) };
    // where there is no room for that they move together before they get smaller
    let mut look = Look { size: size * k, track: size * track, ..Look::default() }; let over = pen.kit.ty.measure(t, Some(face), look).0 - at[2]; if over > 0.0 { look.track = (look.track - over / t.chars().count() as f32).max(size * 0.03); }
    words(pen, t, face, at, look, &[], ink, None)
}

pub struct Y2014;
impl Cut for Y2014 {
    fn calls(&self) -> &'static str { "{} is here rn" }
    fn least(&self) -> &'static Least { &Least { id: "2014", called: "2014 grunge", page: [include_str!("../../../../eras/2014.json"), include_str!("../../../../eras/2014.phone.json")], paper: 0xffffff, ink: 0x222222, accent: BLUE, letters: "inter-300", cloth: None } }
    fn albums(&self) -> (&'static str, f32) { ("archive", 0.0) }
    fn cloth(&self, a: &App, s: &Suit) -> Cloth {
        let blue = deep(s.dye(BLUE), 0.172);
        Cloth { tone: Tone { paper: by(a, SHEET), ink: if a.dark { [0.87; 3] } else { [0.133; 3] }, soft: if a.dark { [0.62; 3] } else { [0.43; 3] }, line: by(a, HAIR), lift: by(a, LIFT) }, accent: blue, mine: [1.0; 3], theirs: if a.dark { [0.93; 3] } else { [0.0; 3] }, face: Some("arimo-400"), size: 15.0, pad: [13.0, 7.0], round: 13.0 }
    }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [_, _, w, h] = r; let paper = by(a, PAPER); pen.flat(r, paper, 0.0, 0, 0.0, None); if h <= 150.0 { return; } // the top of a card: `trim` has it
        // wide, it comes in from the right and the paper takes over; on a phone it is all there is.
        let (p, boots) = third(a, s); let wide = w > h * 1.3; bleed(pen, p, r, if wide { w * 0.5 } else { w }, 0.5 + if boots { 0.14 } else { 0.0 }, boots, faded(a));
        if wide { pen.fade(r, [paper[0], paper[1], paper[2]], [1.0, 0.0], [0.48, 0.76], [1.0, 0.0], 0.0); }
    }
    fn weave(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4], _: [f32; 4], _: f32, round: f32) { pen.flat(r, by(a, SHEET), round, 0, 0.0, None); if round > 0.0 { pen.flat(r, by(a, HAIR), round, 0, 1.0, None); } }
    /// (its cloth is white paper, and at the end of a row that is a hole: there lies the photograph their page is known by)
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4]) {
        let (p, _) = third(a, s); let wide = (r[2] * 1.2).max(150.0).round(); let z = [wide, (wide / (pen.ratio)(p).max(0.2)).round()]; pen.flat(r, by(a, HAIR), 0.0, 0, 0.0, None);
        for (q, over) in super::downward(r, (r[0] + (r[2] - wide) / 2.0).round(), all[1], z) { pen.art(q, p, Some(if over { [0.0, 1.0, 1.0, -1.0] } else { [0.0, 0.0, 1.0, 1.0] }), 0.0, faded(a), None, None); }
    }
    fn brim(&self, a: &App, _: &Suit) -> (f32, [f32; 4]) { (1.0, by(a, HAIR)) }
    fn tab(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { pen.flat(r, by(a, SHEET), 0.0, 0, 0.0, None); }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let edge = self.edge(w); if edge > 0.0 { let p = match a.hung(s, &["three"], "") { Pic::None => a.pic("era/t_pine.jpg"), p => p }; bleed(pen, p, r, w, 0.5, false, faded(a)); }
        pen.flat([x + edge, y, w - edge * 2.0, h], by(a, SHEET), 0.0, 0, 0.0, None); if edge > 0.0 { for v in [x + edge, x + w - edge - 1.0] { pen.flat([v, y, 1.0, h], by(a, HAIR), 0.0, 0, 0.0, None); } }
    }
    /// The photograph their page is known by, left in the sun, and mist going through it.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let t = a.breath(); let (p, boots) = third(a, s); pen.flat(r, by(a, PAPER), 0.0, 0, 0.0, None); bleed(pen, p, r, w, 0.5 + if boots { 0.14 } else { 0.0 }, boots, faded(a));
        let c = by(a, PAPER); for n in 0..4 { let k = n as f32; let u = ((t * (0.012 + 0.004 * k) + k * 0.31).fract() * 2.0 - 0.75) * w; let v = y + h * (0.16 + 0.23 * k); pen.glow([x + u, v, w * 0.7, h * 0.05], [c[0], c[1], c[2], 0.30], h * 0.025, h * 0.10); }
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        // the top of their page as it was: photographs in white cards, in columns that never lined up
        let [x, y, w, h] = r; let c = (w * 0.29).round(); let g = 8.0;
        // (whoever has no photo of their own yet: the sky, the trees, and in front of them their face, or its letter)
        for (slot, nth, or, still, col, top, tall) in [("two", 1, "era/t_light.jpg", "era/t_sky.jpg", 2.0, -0.28, 0.78), ("three", 2, "era/t_sky.jpg", "era/t_pine.jpg", 2.0, 0.56, 0.8), ("one", 0, "era/t_boots.jpg", "", 1.0, 0.13, 1.1)] {
            let p = match photo(a, s, slot, nth, or) { Pic::None => a.pic(still), p => p }; let q = panelled(a, pen, [x + w - (c + g) * col, y + (h * top).round(), c, (h * tall).round()]); if p == Pic::None { let fix = faded(a); a.likeness(pen, s, q, 0.0, fix, None); } else { pen.art(q, p, None, 0.0, faded(a), None, None); }
        }
    }
    fn panel(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { panelled(a, pen, r); }
    fn frame(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) -> [f32; 4] { rims(pen, r, &[(1.0, by(a, HAIR)), (if r[2].min(r[3]) > 200.0 { 9.0 } else { 5.0 }, by(a, SHEET))]) }
    fn name(&self, a: &mut App, pen: &mut Pen, _: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] { thin(pen, t, at, size, by(a, NAME)) }
    fn bubble(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { pen.flat(r, if me { deep(s.dye(BLUE), 0.172) } else { by(a, THEIRS) }, 16.0f32.min(r[3] / 2.0), 0, 0.0, None); }
    fn head(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, by(a, BAR), 0.0, 0, 0.0, None); pen.flat([x, y + h - 1.0, w, 1.0], by(a, RULE), 0.0, 0, 0.0, None); }
    fn foot(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4], field: [f32; 4]) { let [x, y, w, _] = r; pen.flat(r, by(a, BAR), 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], by(a, RULE), 0.0, 0, 0.0, None); pen.flat(field, by(a, SHEET), 6.0, 0, 0.0, None); pen.flat(field, by(a, RULE), 6.0, 0, 1.0, None); }
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        let k = size / 2.0; let turn = Some([c[0], c[1], rot]); let e = (size * 0.07).max(2.5); let b = [c[0] - k, c[1] - k, size, size];
        pen.flat(b, by(a, SHEET), 0.0, 0, 0.0, turn); pen.flat(b, by(a, HAIR), 0.0, 0, 1.0, turn); let fix = Fix { sat: 0.0, ..faded(a) }; a.likeness(pen, s, [b[0] + e, b[1] + e, size - e * 2.0, size - e * 2.0], 0.0, fix, turn);
        let g = turned(c, [k * 0.5, k * 0.72], rot); let look = Look { size: size * 0.5, side: Side::Centre, ..Look::default() }; let w = pen.kit.ty.measure("x", Some("gelasio-400i"), look).0; pen.line(g[0] - w / 2.0, g[1], "x", "gelasio-400i", look, WHITE, [0.0; 2], None, Some([g[0], g[1], rot]));
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 0.0, 16.0, 0) }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (9.0, 26.0, PRINT) }
    fn says(&self) -> u32 { 0x2f6f74 }
    fn photograph(&self) -> Option<&'static str> { Some("era/t_pine.jpg") }

    fn first(&self) -> &'static str { "earn" }
    fn stays(&self) -> &'static [&'static str] { &["rain"] }
    fn posts(&self) -> bool { true }
    fn nudge(&self, name: &str) -> Option<String> { Some(format!("you are now following {name}")) }
    fn lining(&self) -> [f32; 2] { [4.0, 8.0] }
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let (x, y, w) = (t.x, t.y, t.w); if t.note { return t.say(pen, x + w / 2.0, y + 7.0, t.text, "arimo-400", 10.0, 14.0, w, Side::Centre, hex(0x8e8e93))[1] + 12.0; }
        let tail = if t.tail.is_some() { 15.0 } else { 0.0 };
        let (fill, ink) = if t.me { (hex(0x1287ff), WHITE) } else { (hex(0xe5e5ea), hex(0)) };
        let h = if let Some((p, a)) = t.photo {
            let (pw, ph) = (172.0, (172.0 / a).min(190.0)); let bx = if t.me { x + w - pw - 6.0 } else { x };
            if t.draw { pen.flat([bx, y, pw + 6.0, ph + 6.0], fill, 16.0, 0, 0.0, None); pen.art([bx + 3.0, y + 3.0, pw, ph], p, None, 13.0, Fix::default(), None, None); }
            ph + 6.0
        } else {
            let look = Look { size: 14.0, lead: 18.0 / 14.0, max: 188.0, hard: t.hard, ..Look::default() };
            let (tw, th) = pen.kit.ty.measure(t.text, Some("arimo-400"), look); let (bw, bh) = (tw.max(8.0) + 24.0, th + 10.0); let bx = if t.me { x + w - bw } else { x };
            if t.draw { pen.flat([bx, y, bw, bh], fill, 16.0f32.min(bh / 2.0), 0, 0.0, None); }
            t.say(pen, bx + 12.0, y + 5.0, t.text, "arimo-400", 14.0, 18.0, 188.0, Side::Left, ink); bh
        };
        if let Some(s) = t.tail { t.say(pen, x + w - 4.0, y + h + 2.0, s, "arimo-400", 10.0, 13.0, f32::INFINITY, Side::Right, hex(0x8e8e93)); }
        h + 3.0 + tail
    }
    fn things(&self, _: f32) -> Things { Things { cut: "", face: ("gelasio-400i", 0x222222), rim: false, button: ("arimo-400", 13.0, false), pad: 26.0, tall: 30.0, song: 58.0, ink: hex(0x333333), drawn: true, square: false, edge: 0.0, round: 3.0 } }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], _: f32, _: Option<[f32; 4]>) { pen.flat(at, WHITE, 3.0, 0, 0.0, None); pen.flat(at, hex(0xd8d8d8), 3.0, 0, 1.0, None); }
    /// A photo lies there as it is.
    fn border(&self, _: &mut Pen, _: [f32; 4], _: f32, _: Option<[f32; 4]>) {}
}
