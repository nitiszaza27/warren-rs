//! 2009: a blog decorated until nothing plain was left, by somebody who did the same to her phone. Leopard behind, lace and
//! rows of stones at every edge, photos out of a sticker booth, and in the middle of it all a white card with small raspberry
//! letters, because the diary was there to be read.
use super::*;

const PINK: u32 = 0xff7dbb;
const HOT: u32 = 0xff4fa0;
const WHITE: [f32; 4] = [1.0; 4];
/// How large one stone is, and the leopard before it repeats.
const GEM: f32 = 11.0;
const FUR: f32 = 132.0;
/// The turned corner of what is pressed: a key of that phone.
pub const KEY: f32 = 13.0;

fn rgb(c: [f32; 4]) -> [f32; 3] { [c[0], c[1], c[2]] }
fn leopard(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], z: f32, from: f32) { let p = a.pic("era/leopard2.jpg"); pen.flat(r, s.dye(0xf2a59a), 0.0, 0, 0.0, None); pen.tile(r, p, [z, z, 0.0, from], 0.0, false, s.hue, None); }
/// A row of stones glued along `y`, whole ones only.
fn stones(a: &mut App, pen: &mut Pen, [x, y, w]: [f32; 3], z: f32) { let p = a.pic("era/gem.png"); let n = (w / z).ceil().max(1.0); pen.tile([x, y, w, z], p, [w / n, z, 0.0, 0.0], 0.0, false, 0.0, None); }
/// The hem of everything: a ribbon along the top of `r`, or along its foot, with lace sewn on it and stones on that. Two layers of lace: one is too thin to be seen on leopard.
fn hem(a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4], foot: bool, gem: f32) {
    let p = a.pic("era/lace2.png"); let (ribbon, long) = (gem + h * 0.36, h - gem * 0.6); let at = |tall: f32, off: f32| if foot { y + h - tall - off } else { y + off };
    pen.flat([x, at(ribbon, 0.0), w, ribbon], s.dye(0xff8cc2), 0.0, 0, 0.0, None); for _ in 0..2 { pen.tile([x, at(long, gem * 0.6), w, long], p, [long * 8.67, long, 0.0, 0.0], 0.0, foot, 0.0, None); } stones(a, pen, [x, at(gem, 0.0), w], gem);
}
/// Something cut out, `w` wide with its middle at `c`, in the colours they turned everything to.
fn thing(a: &mut App, pen: &mut Pen, s: &Suit, name: &str, c: [f32; 2], [w, h]: [f32; 2], rot: f32) { let p = a.pic(name); /* a point inside its edge: past it the picture begins again */ let r = [c[0] - w / 2.0 + 1.0, c[1] - h / 2.0 + 1.0, w - 2.0, h - 2.0]; pen.tile(r, p, [w, h, -1.0, -1.0], 0.0, false, s.hue, Some([c[0], c[1], rot])); }
/// One out of the booth: white round it, and a pink line round that.
fn sticker(a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], [w, h]: [f32; 2], edge: f32, rot: f32) {
    let turn = Some([c[0], c[1], rot]); let b = [c[0] - w / 2.0, c[1] - h / 2.0, w, h]; let out = |e: f32| [b[0] - e, b[1] - e, w + e * 2.0, h + e * 2.0];
    // the year's own is cut out taller than anything here: only her face and hair
    let (p, uv) = match a.hung(s, &["big", "me"], "") { Pic::None if a.born(s.who) => (a.pic("era/yuna.png"), Some([0.0, 0.1, 0.8, 0.8 * (520.0 / 674.0) * h / w])), p => (p, None) };
    pen.flat(out(edge + 1.5), s.dye(HOT), 1.5, 0, 0.0, turn); pen.flat(out(edge), WHITE, 1.0, 0, 0.0, turn); let fix = Fix { bri: 1.04, ..Fix::default() }; if p == Pic::None { a.likeness(pen, s, b, 0.0, fix, turn); } else { pen.art(b, p, uv, 0.0, fix, None, turn); }
}

pub struct Y2009;
impl Cut for Y2009 {
    fn least(&self) -> &'static Least { &Least { id: "2009", called: "2009 gyaru", page: [include_str!("../../../../eras/2009.json"), include_str!("../../../../eras/2009.phone.json")], paper: 0xffffff, ink: 0xa3145e, accent: HOT, letters: "hachi", cloth: Some(("era/leopard2.jpg", [FUR; 2])) } }
    fn albums(&self) -> (&'static str, f32) { ("プリ帳 สมุดรูป", 4.0) }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let deep = |c: u32| rgb(deep(s.dye(c), 0.135));
        Cloth { tone: Tone { paper: WHITE, ink: deep(0xa3145e), soft: deep(0xc2417f), line: s.dye(0xffb0d4), lift: s.dye(0xffe6f2) }, accent: super::deep(s.dye(0xe0107a), 0.17), mine: rgb(s.dye(0x4d0029)), theirs: deep(0xa3145e), face: Some("dejacond-400"), size: 14.0, pad: [13.0, 8.0], round: 3.0 }
    }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { leopard(a, pen, s, r, FUR, 0.0); }
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, round: f32) { let p = a.pic("era/leopard2.jpg"); let z = FUR * k; pen.flat(r, s.dye(0xf2a59a), round, 0, 0.0, None); pen.tile(r, p, [z, z, all[0] - r[0], all[1] - r[1]], round, false, s.hue, None); }
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (2.0, s.dye(HOT)) }
    fn charm(&self, a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) { stones(a, pen, [x, y, w], 8.0); thing(a, pen, s, "era/bow.png", [x + w - h * 0.6, y + h * 0.42], [h * 1.42, h * 1.27], 0.22); }
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, WHITE, 0.0, 0, 0.0, None); lines(pen, r, 1.5, s.dye(HOT)); }
    fn edge(&self, w: f32) -> f32 { if w > 560.0 { (w * 0.06).clamp(34.0, 70.0).round() } else { 0.0 } }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let edge = self.edge(w); if edge > 0.0 { leopard(a, pen, s, r, FUR, 0.0); }
        pen.flat([x + edge, y, w - edge * 2.0, h], s.dye(0xfff0f7), 0.0, 0, 0.0, None);
        if edge > 0.0 { let p = a.pic("era/gem.png"); let z = h / (h / GEM).ceil(); for v in [x + edge - GEM, x + w - edge] { pen.tile([v, y, GEM, h], p, [GEM, z, 0.0, 0.0], 0.0, false, 0.0, None); } for v in [x + edge, x + w - edge - 2.0] { pen.flat([v, y, 2.0, h], s.dye(PINK), 0.0, 0, 0.0, None); } }
    }
    /// Satin with what was in her bag lying on it, lace and stones along the top, butterflies.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let edge = self.edge(w); let t = a.breath(); let p = a.pic("era/satin.jpg"); let z = w.max(h) * 1.04; pen.flat(r, s.dye(0xf79aa8), 0.0, 0, 0.0, None); pen.sheet(r, p, [z, z, (w - z) * (0.5 + 0.3 * (t * 0.05).sin()), (h - z) * 0.5], 0.0, s.hue, None); let c = rgb(s.dye(0xffd3e6)); pen.flat(r, [c[0], c[1], c[2], 0.30], 0.0, 0, 0.0, None);
        if edge > 0.0 { for v in [x, x + w - edge] { leopard(a, pen, s, [v, y, edge, h], FUR, 0.0); } let p = a.pic("era/gem.png"); let z = h / (h / GEM).ceil(); for v in [x + edge - GEM, x + w - edge] { pen.tile([v, y, GEM, h], p, [GEM, z, 0.0, 0.0], 0.0, false, 0.0, None); } }
        for n in 0..12u32 { let turn = t * 0.45 + dice(n, 1); let (lap, k) = (turn.floor() as u32, turn.fract()); let (u, v) = (dice(n + lap * 13, 2), dice(n + lap * 13, 3)); let k = (k * std::f32::consts::PI).sin().max(0.0); pen.icon([x + w * u, y + h * v], GLINT, 6.0 + 15.0 * k, [1.0; 3], k); }
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r;
        let z = w * 1.5; let p = a.pic("era/satin.jpg"); pen.tile(r, p, [z, z, w - z, h - z * 0.92], 0.0, false, s.hue, None);
        hem(a, pen, s, [x, y + h - 34.0, w, 34.0], true, 9.0); let c = [x + w - h * 0.62, y + h * 0.52]; sticker(a, pen, s, c, [h * 0.76, h * 0.92], 4.0, 0.07);
        thing(a, pen, s, "era/bow.png", [c[0] - h * 0.38, y + h * 0.2], [h * 0.5, h * 0.45], -0.3); thing(a, pen, s, "era/fly1.png", [x + w * 0.27, y + h * 0.36], [h * 0.46, h * 0.42], -0.2);
    }
    fn panel(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let pink = s.dye(PINK); pen.flat([x - 3.0, y - 3.0, w + 6.0, h + 6.0], WHITE, 0.0, 0, 0.0, None); pen.flat([x - 3.0, y - 3.0, w + 6.0, h + 6.0], pink, 0.0, 0, 1.0, None); pen.flat([x - 1.0, y - 1.0, w + 2.0, h + 2.0], pink, 0.0, 0, 1.0, None); stones(a, pen, [x - 3.0, y - 7.0, w + 6.0], GEM);
    }
    fn frame(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { rims(pen, r, &[(2.0, s.dye(HOT)), (if r[2].min(r[3]) > 200.0 { 7.0 } else { 5.0 }, WHITE)]) }
    fn name(&self, _: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] {
        let look = Look { size, fat: size * 0.03, ..Look::default() }; let ink = deep(s.dye(0xff1f8f), 0.17);
        // small ones are not cut out like a sticker, white and then pink all round: the two lines close every loop. What is left of them is a pale pink to one side
        if small(pen, t, "hachi", look, at[2]) { return words(pen, t, "hachi", at, Look { fat: size * 0.02, ..look }, &[(1.0, 1.0, s.dye(0xffb0d6))], ink, None); }
        let k = (size / 22.0).clamp(0.8, 2.0); let edge = s.dye(0xc40f66); let mut under = vec![]; let ring = |n: usize, r: f32| (0..n).map(move |i| { let t = i as f32 / n as f32 * std::f32::consts::TAU; (t.cos() * r, t.sin() * r) });
        for (dx, dy) in ring(16, 3.1 * k) { under.push((dx + 0.4 * k, dy + 0.9 * k, edge)); } for (dx, dy) in ring(12, 2.1 * k) { under.push((dx, dy, WHITE)); }
        words(pen, t, "hachi", at, look, &under, ink, None)
    }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) {
        let k = KEY.min(r[3] / 2.0); if !me { pen.flat(r, WHITE, k, 0, 0.0, None); pen.flat(r, s.dye(PINK), k, 0, 1.0, None); return; }
        pen.ramp(r, [0xffb9da, 0xff90c4, 0xff74b4, 0xffa6d0].map(|c| rgb(s.dye(c))), [0.0, 0.5, 0.52, 1.0], [0.0, 1.0], k, None); pen.flat(r, s.dye(0xd4186f), k, 0, 1.0, None);
    }
    fn head(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        // the top of every card on that page: leopard, and a white pill on it that says what is under it. On a phone it goes up behind
        // the clock, which cannot be read on fur; its ends are no rounder there than round one line, or they run through the way back
        let [x, y, w, h] = r; leopard(a, pen, s, r, 130.0, 0.0); let b = [x + 6.0, y + 5.0, w - 12.0, h - 12.0]; let k = (b[3] / 2.0).min(22.0); pen.flat(b, WHITE, k, 0, 0.0, None); pen.flat(b, s.dye(HOT), k, 0, 2.0, None); pen.flat([x, y + h - 2.0, w, 2.0], s.dye(PINK), 0.0, 0, 0.0, None);
    }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) {
        let [x, y, w, _] = r; pen.ramp(r, [0xffe3f1, 0xffd2e7, 0xffc4df, 0xffc4df].map(|c| rgb(s.dye(c))), [0.0, 0.5, 1.0, 1.0], [0.0, 1.0], 0.0, None); pen.flat([x, y, w, 2.0], s.dye(HOT), 0.0, 0, 0.0, None);
        let k = KEY.min(field[3] / 2.0); pen.flat(field, WHITE, k, 0, 0.0, None); pen.flat(field, s.dye(0xf15a9f), k, 0, 1.0, None);
    }
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        let (w, h) = (size * 0.84, size); let turn = Some([c[0], c[1], rot]); let e = (size * 0.07).max(2.5); let b = [c[0] - w / 2.0, c[1] - h / 2.0, w, h];
        pen.flat(b, s.dye(HOT), 2.0, 0, 0.0, turn); pen.flat([b[0] + 1.0, b[1] + 1.0, w - 2.0, h - 2.0], WHITE, 1.5, 0, 0.0, turn); a.likeness(pen, s, [b[0] + e, b[1] + e, w - e * 2.0, h - e * 2.0], 0.0, Fix { bri: 1.06, ..Fix::default() }, turn);
        let g = turned(c, [-w * 0.36, -h * 0.4], rot); thing(a, pen, s, "era/bow.png", g, [size * 0.5, size * 0.45], rot - 0.3);
    }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 1.0, KEY - 1.0, 0) }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (6.0, 6.0, PRINT) }
    fn letter(&self, _: &Suit, c: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("hachi", c.tone.lift, c.tone.ink) }
    /// Rhinestones that catch the light one after another.
    fn glints(&self, _: &mut App, pen: &mut Pen, _: [f32; 3], [x, y, w, h]: [f32; 4], seed: u32, t: f32) { for n in 0..9u32 { let turn = t * 0.8 + dice(seed, n); let (lap, k) = (turn.floor() as u32, turn.fract()); let (u, v) = (dice(seed + lap, n * 3 + 1), dice(seed + lap, n * 3 + 2)); let c = if n % 3 == 0 { [x + 5.0 + v * 6.0, y + u * h] } else if n % 3 == 1 { [x + w - 5.0 - v * 6.0, y + u * h] } else { [x + u * w, y + 6.0 + v * 34.0] }; let z = (k * std::f32::consts::PI).sin().max(0.0); pen.icon(c, GLINT, 8.0 + 14.0 * z, [1.0; 3], z); } }
    fn says(&self) -> u32 { 0xff5fa8 }

    fn first(&self) -> &'static str { "yuki" }
    fn window(&self, name: &str) -> String { format!("♡ {name} ♡") }
    fn nudge(&self, _: &str) -> Option<String> { Some("ぶるぶる♡ สั่นใส่แล้ว!!".into()) }
    fn lining(&self) -> [f32; 2] { [0.0, 0.0] }
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let (x, y, w) = (t.x, t.y, t.w); let (deep, pink) = (hex(0xa3145e), hex(0xff4fa0));
        let dots = |pen: &mut Pen, y: f32| for n in 0..(w / 4.0) as usize { pen.flat([x + n as f32 * 4.0, y, 2.0, 2.0], hex(0xffb0d4), 0.0, 0, 0.0, None); };
        if t.note { let h = t.say(pen, x + w / 2.0, y + 5.0, t.text, "yusei", 13.0, 19.0, w - 20.0, Side::Centre, pink)[1]; if t.draw { dots(pen, y + h + 10.0); } return h + 12.0; }
        let look = Look { size: 13.0, lead: 19.0 / 13.0, max: w - 20.0, hard: t.hard, ..Look::default() };
        let (pw, ph) = t.photo.map_or((0.0, 0.0), |p| (112.0, (112.0 / p.1).min(120.0).round()));
        let th = if t.photo.is_some() { ph + 10.0 } else { pen.kit.ty.measure(t.text, Some("dejacond-400"), look).1 }; let h = 4.0 + 13.0 + th + 3.0;
        if t.draw && t.me { pen.flat([x, y, w, h], hex(0xffe1f0), 0.0, 0, 0.0, None); }
        let head = format!("{} {}", t.name, t.when);
        let (tx, side) = if t.me { (x + w - 10.0, Side::Right) } else { (x + 10.0, Side::Left) };
        t.say(pen, tx, y + 4.0, head.trim(), "dejacond-400", 10.0, 13.0, f32::INFINITY, side, pink);
        if let Some((p, _)) = t.photo { let px = if t.me { tx - pw - 6.0 } else { tx }; if t.draw { pen.flat([px, y + 20.0, pw + 6.0, ph + 6.0], WHITE, 0.0, 0, 0.0, None); pen.art([px + 3.0, y + 23.0, pw, ph], p, None, 0.0, Fix::default(), None, None); pen.flat([px - 1.0, y + 19.0, pw + 8.0, ph + 8.0], hue(hex(0xff7dbb), t.hue), 0.0, 0, 1.0, None); } }
        else { t.say(pen, tx, y + 17.0, t.text, "dejacond-400", 13.0, 19.0, w - 20.0, side, deep); }
        if t.draw { dots(pen, y + h); }
        h + 2.0
    }
    // (it wrote nothing without a white rim: its pink lies on pink)
    fn things(&self, _: f32) -> Things { Things { cut: "edge", face: ("hachi", 0xff2d8a), rim: true, button: ("yusei", 15.0, false), pad: 34.0, tall: 30.0, song: 54.0, ink: [1.0; 4], drawn: false, square: false, edge: 8.0, round: 0.0 } }
    fn calls(&self) -> &'static str { "足あと ♡ {}" }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let c = own.unwrap_or(hue(hex(HOT), turn)); let r = (at[3] / 2.0).min(18.0); pen.flat(at, c, r, 0, 0.0, None); pen.flat(inside(at, 1.5), WHITE, r - 1.5, 0, 0.0, None); pen.flat(inside(at, 3.5), c, r - 3.5, 0, 0.0, None); }
    fn border(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or(hue(hex(HOT), turn)), 4.0, 0, 0.0, None); pen.flat(inside(at, 2.0), WHITE, 3.0, 0, 0.0, None); }
}
