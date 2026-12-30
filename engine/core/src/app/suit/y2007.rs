//! 2007: a profile somebody spent a night on. Zebra behind everything, black boxes with a hot pink line round them, letters
//! cut out of glitter. Read this one before making another.
use super::*;

const PINK: u32 = 0xff1493;
const INK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

pub struct Y2007;
impl Cut for Y2007 {
    fn least(&self) -> &'static Least { &Least { id: "2007", called: "2007 scene", page: [include_str!("../../../../eras/2007.json"), include_str!("../../../../eras/2007.phone.json")], paper: 0x000000, ink: 0xffffff, accent: PINK, letters: "marker", cloth: Some(("era/zebra2.png", [204.0, 264.0])) } }
    fn albums(&self) -> (&'static str, f32) { ("My Pics", 3.5) }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let pink = s.dye(PINK); let pale = s.dye(0xffa6d6);
        Cloth { tone: Tone { paper: INK, ink: [1.0; 3], soft: [pale[0] * 0.8, pale[1] * 0.8, pale[2] * 0.8], line: [pink[0], pink[1], pink[2], 0.5], lift: [pink[0] * 0.17, pink[1] * 0.17, pink[2] * 0.17, 1.0] }, accent: pink, mine: chats::reads(pink), theirs: [1.0; 3], face: Some("dejavu-400"), size: 13.5, pad: [13.0, 9.0], round: 0.0 }
    }
    /// Zebra, with the lamp turned down so that what was said is brighter, and what twinkled on every one of those pages.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let t = a.breath(); self.weave(a, pen, s, r, r, 1.25, 0.0); pen.flat(r, [0.0, 0.0, 0.0, 0.46], 0.0, 0, 0.0, None);
        let p = a.pic("era/tw_sparkle_pink.png"); let step = (t * 9.0) as u32; for n in 0..18u32 { let (k, lap) = ((step + n * 5) % 16, (step + n * 5) / 16); twinkle(pen, p, [x + w * dice(n + lap * 31, 3), y + h * dice(n + lap * 31, 4)], k, 1.0 + (n % 3) as f32, s.hue); }
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let pink = s.dye(PINK);
        let p = a.hung(s, &["big"], "era/bffs.jpg"); if p == Pic::None { return pen.flat([x, y + h - 4.0, w, 4.0], pink, 0.0, 0, 0.0, None); } let c = [x + w * 0.7, y + h * 0.47]; let (pw, ph) = (h * 1.02, h * 0.86); let turn = Some([c[0], c[1], 0.07]); let b = [c[0] - pw / 2.0, c[1] - ph / 2.0, pw, ph];
        pen.flat([b[0] - 6.0, b[1] - 6.0, pw + 12.0, ph + 12.0], INK, 0.0, 0, 0.0, turn); pen.flat([b[0] - 3.0, b[1] - 3.0, pw + 6.0, ph + 6.0], pink, 0.0, 0, 0.0, turn); pen.art(b, p, None, 0.0, Fix::default(), None, turn); pen.flat([x, y + h - 4.0, w, 4.0], pink, 0.0, 0, 0.0, None);
    }
    fn frame(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { rims(pen, r, &[(3.0, s.dye(PINK)), (2.0, INK), (2.0, [1.0; 4])]) }
    fn name(&self, a: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] {
        let pink = s.dye(PINK); let look = Look { size, fat: size * 0.012, ..Look::default() };
        // small ones are white with a pink edge to one side: the glitter has black in it, and there it is as large as half a letter
        if small(pen, t, "marker", look, at[2]) { return words(pen, t, "marker", at, look, &[(1.0, 1.0, pink), (0.5, 0.5, pink)], [1.0; 4], None); }
        let p = a.pic("era/crystal.jpg"); let k = (size / 17.0).clamp(1.0, 2.4); let g = (size * 1.6).round(); let mut under = vec![]; for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, -1.3), (0.0, 1.3), (-1.3, 0.0), (1.3, 0.0)] { under.push((dx * k, dy * k, pink)); }
        // the glitter lies thin on white letters: at full strength its black is a hole in them
        let size = words(pen, t, "marker", at, look, &under, [1.0; 4], None); let was = pen.op; pen.op *= 0.5; words(pen, t, "marker", at, look, &[], [1.0; 4], Some((p, [g, g, at[0], at[1]]))); pen.op = was; size
    }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; pen.flat(r, INK, 0.0, 0, 0.0, None); dashes(pen, [x, y + h - 2.0, w], 2.0, 4.0, 8.0, s.dye(PINK)); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) { let [x, y, w, _] = r; let pink = s.dye(PINK); pen.flat(r, INK, 0.0, 0, 0.0, None); dashes(pen, [x, y, w], 2.0, 4.0, 8.0, pink); pen.flat(field, [pink[0] * 0.12, pink[1] * 0.12, pink[2] * 0.12, 1.0], 0.0, 0, 0.0, None); pen.flat(field, pink, 0.0, 0, 1.5, None); }
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        let k = size / 2.0; let turn = Some([c[0], c[1], rot]); let e = (size * 0.06).max(2.0);
        pen.flat([c[0] - k, c[1] - k, size, size], INK, 0.0, 0, 0.0, turn); pen.flat([c[0] - k + 1.0, c[1] - k + 1.0, size - 2.0, size - 2.0], s.dye(PINK), 0.0, 0, 0.0, turn); a.likeness(pen, s, [c[0] - k + 1.0 + e, c[1] - k + 1.0 + e, size - 2.0 - e * 2.0, size - 2.0 - e * 2.0], 0.0, Fix { con: 1.12, ..Fix::default() }, turn);
        let g = turned(c, [k * 0.56, k * 0.98], rot); let z = size * 0.42; let look = Look { size: z, side: Side::Centre, ..Look::default() }; for (dx, dy, col) in [(-1.2, 0.0, INK), (1.2, 0.0, INK), (0.0, -1.2, INK), (0.0, 1.4, INK), (0.0, 0.0, s.dye(0xff8fd0))] { let w = pen.kit.ty.measure("<3", Some("marker"), look).0; pen.line(g[0] - w / 2.0 + dx, g[1] + dy, "<3", "marker", look, col, [0.0; 2], None, Some([g[0], g[1], rot])); }
    }
    fn print(&self, c: &Cloth) -> (f32, f32, [f32; 4]) { (5.0, 5.0, c.accent) }
    fn letter(&self, _: &Suit, c: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("marker", c.tone.lift, [c.accent[0], c.accent[1], c.accent[2]]) }
    /// The line round it goes on and off, as every blinkie did.
    fn glints(&self, _: &mut App, pen: &mut Pen, a: [f32; 3], [x, y, w, h]: [f32; 4], _: u32, t: f32) { let on = (t * 2.5) as u32 % 2 == 0; let c = if on { [a[0], a[1], a[2], 1.0] } else { [0.0, 0.0, 0.0, 1.0] }; let n = ((w * 2.0 + h * 2.0) / 22.0) as u32;
        // (one that comes to a corner is broken there and goes on along the next side: nothing of it is outside the frame)
        for k in 0..n { let d = k as f32 * 22.0 + if on { 0.0 } else { 11.0 }; for (from, long, side) in [(0.0, w, 0), (w, h, 1), (w + h, w, 2), (w * 2.0 + h, h, 3)] { let (a, b) = ((d - from).max(0.0), (d + 11.0 - from).min(long)); if b - a > 0.01 { pen.flat(match side { 0 => [x + a, y, b - a, 3.0], 1 => [x + w - 3.0, y + a, 3.0, b - a], 2 => [x + w - b, y + h - 3.0, b - a, 3.0], _ => [x, y + h - b, 3.0, b - a] }, c, 0.0, 0, 0.0, None); } } }
    }
    fn says(&self) -> u32 { 0xe0108a }

    fn first(&self) -> &'static str { "kittie" }
    fn window(&self, name: &str) -> String { format!("(*) {name} - Conversation") }
    fn nudge(&self, _: &str) -> Option<String> { Some("You have just sent a nudge!".into()) }
    fn lining(&self) -> [f32; 2] { [7.0, 6.0] }
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let (x, y, w) = (t.x + 9.0, t.y, t.w - 18.0);
        if t.note {
            let h = t.say(pen, x, y + 13.0, t.text, "dejacond-700", 11.0, 15.0, w, Side::Left, hex(0xcc0000))[1];
            if t.draw { for v in [y + 8.0, y + 16.0 + h] { pen.flat([x, v, w, 1.0], hex(0xcccccc), 0.0, 0, 0.0, None); } }
            return h + 26.0;
        }
        let head = if t.first { t.say(pen, x, y, &format!("{} says:", t.who), "dejacond-400", 11.0, 15.0, w, Side::Left, hex(0x7a7a7a))[1] } else { 0.0 };
        if let Some((p, a)) = t.photo { let (pw, ph) = (150.0, (150.0 / a).min(160.0).round()); if t.draw { pen.art([x + 10.0, y + head + 2.0, pw, ph], p, None, 0.0, Fix::default(), None, None); pen.flat([x + 9.0, y + head + 1.0, pw + 2.0, ph + 2.0], hex(0x8a9cc8), 0.0, 0, 1.0, None); } return head + ph + 9.0; }
        let (face, size, lead, col) = if t.me { ("dejacond-400", 12.0, 18.0, hex(0x0a3bb0)) } else { ("comic-700", 13.0, 19.0, ink(hue(hex(0xe0108a), t.hue))) };
        head + t.say(pen, x + 10.0, y + head, t.text, face, size, lead, w - 10.0, Side::Left, col)[1] + 5.0
    }
    fn things(&self, _: f32) -> Things { Things { cut: "glitter", face: ("marker", 0xff2d9b), rim: false, button: ("dejavu-700", 11.0, true), pad: 26.0, tall: 24.0, song: 54.0, ink: [1.0; 4], drawn: false, square: false, edge: 7.0, round: 0.0 } }
    fn calls(&self) -> &'static str { "{} is viewing ur page!!" }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let c = own.unwrap_or(hue(hex(0xff2d9b), turn)); pen.flat(at, hex(0x111111), 3.0, 0, 0.0, None); let s = |c: [f32; 4]| [c[0], c[1], c[2]]; pen.ramp(inside(at, 1.0), [s(toward(c, 1.0, 0.55)), s(toward(c, 1.0, 0.18)), s(c), s(toward(c, 0.0, 0.2))], [0.0, 0.5, 0.51, 1.0], [0.0, 1.0], 2.0, None); }
    fn border(&self, pen: &mut Pen, at: [f32; 4], _: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or(hex(0x111111)), 0.0, 0, 0.0, None); pen.flat(inside(at, 3.0), [1.0; 4], 0.0, 0, 0.0, None); }
}
