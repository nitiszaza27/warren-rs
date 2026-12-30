//! 2020: a bedroom at two in the morning. A strip of lights under the ceiling lights the wall, a ring light holds the phone, and the
//! name over the bed is a neon sign. The colour of the strip is whoever's room it is; the room itself is the same for all of them.
//! The light was worked out, not drawn (engine/eras/light).
use super::*;
use chats::clear;

/// The strip, the light at the desk, the dark.
const STRIP: u32 = 0xff5fd2;
const DESK: u32 = 0x6f4bff;
const DARK: u32 = 0x07050b;
const PAPER: u32 = 0x0e0916;
const LIFT: u32 = 0x211930;
/// What is so bright that it is nearly white.
const HOT: u32 = 0xfff0fb;
/// A message: from the colour of the desk to that of the strip, dark enough for white on it.
const SENT: [u32; 2] = [0x6a3cff, 0xd0249c];
/// Twenty lights of the strip and the wall it lights: how large the picture is, and how far down it they are.
const LED: [f32; 2] = [232.0, 580.0];
const AT: f32 = 145.0;
/// The room (engine/eras/light/2020.rs): its size, the middle of the ring light, how large the glass of the phone in it is.
const ROOM: [f32; 2] = [2000.0, 860.0];
const RING: [f32; 2] = [560.0, 446.0];
const GLASS: [f32; 2] = [216.0, 432.0];

fn rgb(c: [f32; 4]) -> [f32; 3] { [c[0], c[1], c[2]] }
/// The wall under the strip, which goes along `down` points under the top of `all`. Under the light it is dark, however far that goes.
fn lit(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, down: f32) {
    let [x, y, w, h] = r; let p = a.pic("era/v_led.jpg"); pen.flat(r, s.dye(DARK), 0.0, 0, 0.0, None); let (tw, th) = ((LED[0] * k).round(), (LED[1] * k).round()); let top = (all[1] + down - AT * k).round(); let end = (y + h).min(top + th);
    if end > y { pen.tile([x, y, w, end - y], p, [tw, th, all[0] - x, top - y], 0.0, false, s.hue, None); }
}
/// The light tube something is framed in.
fn tube(pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { let (c, h) = (s.dye(STRIP), s.dye(HOT)); let low = toward(c, 0.0, 0.55); rims(pen, r, &[(1.5, low), (1.0, c), (1.5, h), (1.0, c), (1.0, low)]) }
/// The colours of a message, from one corner to the other.
fn sent(pen: &mut Pen, s: &Suit, r: [f32; 4], round: f32) { let [a, b] = SENT.map(|c| rgb(deep(s.dye(c), 0.172))); let m = std::array::from_fn(|i| (a[i] + b[i]) / 2.0); pen.ramp(r, [a, a, m, b], [0.0, 0.05, 0.5, 1.0], [0.55, 0.83], round, None); }

pub struct Y2020;
impl Cut for Y2020 {
    fn calls(&self) -> &'static str { "{} เข้าร่วมแล้ว" }
    fn least(&self) -> &'static Least { &Least { id: "2020", called: "2020 e-girl e-boy", page: [include_str!("../../../../eras/2020.json"), include_str!("../../../../eras/2020.phone.json")], paper: PAPER, ink: 0xf5effb, accent: STRIP, letters: "itim", cloth: Some(("era/v_led.jpg", LED)) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let c = s.dye(STRIP); let paper = s.dye(PAPER); let lift = s.dye(LIFT);
        Cloth { tone: Tone { paper, ink: rgb(s.dye(0xf5effb)), soft: clear(rgb(s.dye(0xb5a9c6)), lift), line: [c[0], c[1], c[2], 0.32], lift }, accent: c, mine: [1.0; 3], theirs: rgb(s.dye(0xf5effb)), face: None, size: 15.0, pad: [14.0, 8.0], round: 14.0 }
    }
    fn albums(&self) -> (&'static str, f32) { ("photo dump", 0.0) }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let k = if r[3] < 200.0 { 0.7 } else { 1.0 }; lit(a, pen, s, r, r, k, (r[3] * 0.09).clamp(9.0, 40.0)); }
    /// The wall under the strip, dark enough for words.
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let p = s.dye(PAPER); lit(a, pen, s, r, r, 1.0, 13.0); pen.fade([r[0], r[1] + 26.0, r[2], (r[3] - 26.0).max(0.0)], rgb(p), [0.0, 0.42], [0.0, 0.12], [0.0, 1.0], 0.0); }
    /// The strip goes along under the bar, and what is said hangs in its light. The lights themselves are the only loud thing in it.
    /// The room itself: the strip under the ceiling, the ring light on its stand, and the lights going slowly from one colour to the next, as whoever has them lets them.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let t = a.breath(); let s = &Suit { hue: s.hue + 0.075 * (t * 0.16).sin(), ..*s }; let k = (h * 0.86 / ROOM[1]).max(w / ROOM[0]); let p = a.pic("era/v_room.jpg"); pen.flat(r, s.dye(DARK), 0.0, 0, 0.0, None);
        let at = [(w * 0.5 - RING[0] * k).clamp(w - ROOM[0] * k, 0.0), 0.0]; let end = (ROOM[1] * k).min(h); pen.sheet([x, y, w, end], p, [ROOM[0] * k, ROOM[1] * k, at[0], at[1]], 0.0, s.hue, None); let d = s.dye(DARK); pen.fade([x, y + end * 0.6, w, end * 0.4 + 1.0], [d[0], d[1], d[2]], [0.0, 1.0], [0.0, 1.0], [0.0, 1.0], 0.0);
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn edge(&self, _: f32) -> f32 { 0.0 }
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, round: f32) {
        // round a face it is a ring of light, as round a story
        if round > 0.0 { let [a, b, c] = [DESK, STRIP, 0xffc2ec].map(|c| rgb(s.dye(c))); return pen.ramp(r, [a, b, c, c], [0.0, 0.55, 1.0, 1.0], [0.6, -0.8], round, None); }
        lit(a, pen, s, r, all, k, 9.0);
    }
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4]) { lit(a, pen, s, r, all, 0.62, 10.0); }
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (1.5, s.dye(STRIP)) }
    /// A padlock on a chain, as worn round the neck.
    fn charm(&self, a: &mut App, pen: &mut Pen, s: &Suit, [x, y, w, h]: [f32; 4]) {
        let (chain, lock) = (a.pic("era/v_chain.png"), a.pic("era/v_lock.png")); let k = (h / 44.0).clamp(0.7, 1.3); let (pitch, thick) = (34.0 * k, 18.0 * k);
        // two ends that hang from the edge and meet in the lock
        let (l, m, low) = (x + w - 104.0 * k, x + w - 62.0 * k, y + h * 0.42);
        for from in [l, m * 2.0 - l] { let (dx, dy) = (m - from, low - y); let long = dx.hypot(dy); let c = [(from + m) / 2.0, y + dy / 2.0]; let at = [c[0] - long / 2.0, c[1] - thick / 2.0, long, thick]; pen.tile(at, chain, [pitch, thick, 0.0, 0.0], 0.0, false, s.hue, Some([c[0], c[1], (dy / dx).atan()])); }
        pen.tile([m - 18.0 * k, low - 13.0 * k, 36.0 * k, 46.0 * k], lock, [36.0 * k, 46.0 * k, 0.0, 0.0], 0.0, false, s.hue, Some([m, low, 0.07]));
    }
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(PAPER), 0.0, 0, 0.0, None); }
    /// The ring light on their desk, with them on the phone in it.
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let k = (h / 330.0).max(0.3); let c = [x + (w * 0.72).min(RING[0] * k), y + h * 0.5]; let p = a.pic("era/v_room.jpg"); pen.tile(r, p, [ROOM[0] * k, ROOM[1] * k, c[0] - RING[0] * k - x, c[1] - RING[1] * k - y], 0.0, false, s.hue, None);
        let (gw, gh) = (GLASS[0] * k, GLASS[1] * k); a.likeness(pen, s, [c[0] - gw / 2.0, c[1] - gh / 2.0, gw, gh], 29.0 * k, Fix::default(), None); pen.flat([x, y + h - 1.5, w, 1.5], s.dye(STRIP), 0.0, 0, 0.0, None);
    }
    fn panel(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(PAPER), 0.0, 0, 0.0, None); let c = s.dye(STRIP); pen.flat(r, [c[0], c[1], c[2], 0.7], 0.0, 0, 1.5, None); }
    fn frame(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] { tube(pen, s, r) }
    fn print(&self, _: &Cloth) -> (f32, f32, [f32; 4]) { (4.0, 4.0, [0.0, 0.0, 0.0, 1.0]) }
    /// A neon sign: the light round the letters first, then the tube.
    fn name(&self, _: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] {
        let c = s.dye(STRIP); let look = Look { size, ..Look::default() }; let was = pen.op; for (far, k) in [(0.34, 0.55), (0.12, 0.95)] { pen.op = was * k; words(pen, t, "itim", at, Look { soft: (size * far).max(1.5), ..look }, &[], c, None); } pen.op = was; words(pen, t, "itim", at, look, &[], s.dye(HOT), None)
    }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { let round = 18.0f32.min(r[3] / 2.0); if me { sent(pen, s, r, round); } else { pen.flat(r, s.dye(LIFT), round, 0, 0.0, None); } }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 0.0, 18.0, 0) }
    fn head(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(PAPER), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) { pen.flat(r, s.dye(PAPER), 0.0, 0, 0.0, None); pen.flat(field, s.dye(LIFT), 20.0f32.min(field[3] / 2.0), 0, 0.0, None); }
    /// The same face twice over in the light of the tube, and the heart that was put on everything.
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        let k = size / 2.0; let turn = Some([c[0], c[1], rot]); let e = (size * 0.05).max(1.5); let b = [c[0] - k, c[1] - k, size, size]; let round = size * 0.16;
        pen.flat(b, s.dye(STRIP), round, 0, 0.0, turn); pen.flat(inside(b, e * 0.4), s.dye(HOT), round - e * 0.4, 0, 0.0, turn); pen.flat(inside(b, e), s.dye(STRIP), round - e, 0, 0.0, turn); a.likeness(pen, s, inside(b, e * 1.4), round - e * 1.4, Fix { sat: 1.12, con: 1.06, ..Fix::default() }, turn);
        let p = a.pic("era/v_heart.png"); let z = size * 0.44; let g = turned(c, [k * 0.74, k * 0.76], rot); for (d, c) in [(z * 0.13, s.dye(PAPER)), (0.0, s.dye(0xff2f92))] { pen.art([g[0] - (z + d) / 2.0, g[1] - (z + d) / 2.0, z + d, z + d], p, None, 0.0, Fix::default(), Some(c), Some([g[0], g[1], rot])); }
    }
    fn letter(&self, s: &Suit, c: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("itim", c.tone.lift, rgb(s.dye(STRIP))) }
    /// The strip set to run: three lights go round after each other, each with a tail.
    fn glints(&self, _: &mut App, pen: &mut Pen, c: [f32; 3], [x, y, w, h]: [f32; 4], _: u32, t: f32) {
        let round = (w + h) * 2.0; if round < 1.0 { return; } let at = |d: f32| { let d = d.rem_euclid(round); if d < w { [x + d, y + 1.5] } else if d < w + h { [x + w - 1.5, y + d - w] } else if d < w * 2.0 + h { [x + w - (d - w - h), y + h - 1.5] } else { [x + 1.5, y + h - (d - w * 2.0 - h)] } };
        for k in 0..3 { let head = t * 150.0 + round * k as f32 / 3.0; for n in 0..14 { let f = 1.0 - n as f32 / 14.0; let p = at(head - n as f32 * 9.0); if n < 4 { pen.dot(p, 6.0, c, 0.10 * f); } pen.dot(p, 1.9, std::array::from_fn(|i| c[i] + (1.0 - c[i]) * f), f); } }
    }
    fn says(&self) -> u32 { 0xc02a9a }

    fn first(&self) -> &'static str { "vin" }
    fn posts(&self) -> bool { true }
    fn nudge(&self, name: &str) -> Option<String> { Some(format!("you pinged {name}")) }
    fn lining(&self) -> [f32; 2] { [10.0, 8.0] }
    /// What was written while somebody was live: a name in a colour, and the words over the room.
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let (x, y, w) = (t.x + 6.0, t.y, t.w - 12.0); let turned = |c: u32| hue(hex(c), t.hue); let grey = hex(0xa79db5);
        if t.note { return t.say(pen, x, y + 4.0, t.text, "inter-400", 12.5, 18.0, w, Side::Left, grey)[1] + 9.0; }
        let head = if t.first { t.say(pen, x, y + 4.0, t.who, "inter-700", 12.5, 18.0, w, Side::Left, if t.me { hex(0x8fd8ff) } else { turned(0xff9be3) })[1] + 4.0 } else { 0.0 };
        let mut h = head; if let Some((p, a)) = t.photo { let (pw, ph) = (150.0, (150.0 / a).min(200.0).round()); if t.draw { pen.art([x, y + h + 2.0, pw, ph], p, None, 8.0, Fix::default(), None, None); } h += ph + 7.0; } else { h += t.say(pen, x, y + h, t.text, "inter-400", 14.0, 20.0, w, Side::Left, WHITE)[1] + 2.0; }
        if let Some(s) = t.tail { h += t.say(pen, x, y + h, s, "inter-400", 11.0, 15.0, w, Side::Left, grey)[1] + 2.0; } h
    }
    fn things(&self, _: f32) -> Things { Things { cut: "", face: ("itim", HOT), rim: false, button: ("inter-700", 13.0, false), pad: 30.0, tall: 32.0, song: 58.0, ink: WHITE, drawn: false, square: false, edge: 4.0, round: 12.0 } }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let round = 16.0f32.min(at[3] / 2.0); if let Some(c) = own { return pen.flat(at, c, round, 0, 0.0, None); } let [a, b] = SENT.map(|c| rgb(deep(hue(hex(c), turn), 0.172))); let m = std::array::from_fn(|i| (a[i] + b[i]) / 2.0); pen.ramp(at, [a, a, m, b], [0.0, 0.05, 0.5, 1.0], [0.8, 0.6], round, None); }
    fn border(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let c = own.unwrap_or(hue(hex(STRIP), turn)); pen.flat(at, c, 14.0, 0, 0.0, None); pen.flat(inside(at, 1.2), toward(c, 1.0, 0.85), 13.0, 0, 0.0, None); pen.flat(inside(at, 2.6), c, 12.0, 0, 0.0, None); }
}
const WHITE: [f32; 4] = [1.0; 4];
