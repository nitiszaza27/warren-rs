//! 2001: a page that thinks it is a machine. A photo of cells down a microscope, chrome, thin white panels with one corner
//! left sharp, and the green screen of the phone everybody texted on.
use super::*;
use crate::pen::Spin;

const NAVY: u32 = 0x16324a;
const PALE: u32 = 0xe9f0f3;
const LCD: u32 = 0xb9d532;
/// The letters on that screen, and the box around what you sent.
const DARK: u32 = 0x1c2b05;
const ORANGE: u32 = 0xff5a00;

fn light(c: [f32; 4]) -> f32 { let lin = |v: f32| v.powf(2.2); 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]) }
/// The screen, turned: some colours come out too dark for dark letters, and are let up.
pub(super) fn lcd(s: &Suit) -> [f32; 4] { let mut c = s.dye(LCD); while light(c) < 0.46 { for v in &mut c[..3] { *v += (1.0 - *v) * 0.08; } } c }
/// No lighter than `most`: a turned colour can come out too light for the paper it is on.
fn deep(c: [f32; 4], most: f32) -> [f32; 4] { let k = (most / light(c).max(0.001)).powf(1.0 / 2.2).min(1.0); [c[0] * k, c[1] * k, c[2] * k, c[3]] }
fn rgb(c: [f32; 4]) -> [f32; 3] { [c[0], c[1], c[2]] }
/// The microscope photo, filling `r`: as one tile, so that it turns with everything else.
fn cells(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], wide: f32, at: [f32; 2]) { let p = a.pic("era/cells.jpg"); pen.tile(r, p, [wide, (wide * 0.666).round(), at[0], at[1]], 0.0, false, s.hue, None); }
fn silver(pen: &mut Pen, s: &Suit, r: [f32; 4], round: f32, sq: u32) { let (a, b) = (rgb(s.dye(0xfdfefe)), rgb(s.dye(0xcfdfe6))); pen.ramp_in(r, [a, b, b, b], [0.0, 1.0, 1.0, 1.0], [0.0, 1.0], round, sq, None); }
/// Something cut out of a photo with a white edge left round it, the way a sticker is.
fn cutout(pen: &mut Pen, p: Pic, r: [f32; 4], edge: f32, turn: Spin) { for k in 0..8 { let (n, c) = (k as f32 * std::f32::consts::TAU / 8.0).sin_cos(); pen.art([r[0] + c * edge, r[1] + n * edge, r[2], r[3]], p, Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix::default(), Some([1.0; 4]), turn); } pen.art(r, p, Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix::default(), None, turn); }

fn chrome(a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let p = a.pic("era/chrome.jpg"); pen.tile(r, p, [900.0, 506.0, 0.0, -150.0], 0.0, false, s.hue, None); }

pub struct Y2001;
impl Cut for Y2001 {
    fn least(&self) -> &'static Least { &Least { id: "2001", called: "2001 Y2K", page: [include_str!("../../../../eras/2001.json"), include_str!("../../../../eras/2001.phone.json")], paper: 0xf3f7f9, ink: NAVY, accent: ORANGE, letters: "michroma", cloth: Some(("era/cells.jpg", [520.0, 346.0])) } }
    fn albums(&self) -> (&'static str, f32) { ("ALBUMS", 0.0) }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth {
        let n = deep(s.dye(NAVY), 0.04); Cloth { tone: Tone { paper: s.dye(0xf3f7f9), ink: rgb(n), soft: rgb(deep(s.dye(0x2f4a60), 0.055)), line: [n[0], n[1], n[2], 0.28], lift: s.dye(0xdce7ec) }, accent: deep(s.dye(ORANGE), 0.115), mine: rgb(lcd(s)), theirs: rgb(s.dye(DARK)), face: Some("dejacond-400"), size: 14.5, pad: [13.0, 9.0], round: 0.0 }
    }
    fn ground(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let wide = r[2].max(r[3] * 1.502); cells(a, pen, s, r, wide, [0.0, -((wide * 0.666 - r[3]) / 2.0).max(0.0).round()]);
    }
    fn weave(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4], k: f32, round: f32) { let p = a.pic("era/cells.jpg"); let wide = (520.0 * k).max(all[2]).max(all[3] * 1.5); pen.tile(r, p, [wide, (wide * 0.666).round(), all[0] - r[0], all[1] - r[1]], round, false, s.hue, None); }
    fn swatch(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], all: [f32; 4]) { let p = a.pic("era/cells.jpg"); let z = [364f32.max(r[2]), (364f32.max(r[2]) * 0.666).round()]; for (q, over) in super::downward(r, all[0], all[1], z) { pen.tile(q, p, [z[0], z[1], 0.0, 0.0], 0.0, over, s.hue, None); } }
    fn brim(&self, _: &App, s: &Suit) -> (f32, [f32; 4]) { (1.0, s.dye(NAVY)) }
    fn charm(&self, a: &mut App, pen: &mut Pen, _: &Suit, [x, y, w, h]: [f32; 4]) { let p = a.pic("era/cd.png"); let d = h * 1.36; cutout(pen, p, [x + w - d * 0.86, y - h * 0.16, d, d * 153.0 / 190.0], 2.0, None); }
    fn corners(&self) -> [(f32, u32); 2] { [(16.0, 8), (9.0, 8)] }
    fn tab(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { pen.flat(r, s.dye(NAVY), 9.0, 8, 0.0, None); pen.flat(inside(r, 1.0), [1.0; 4], 8.0, 8, 0.0, None); silver(pen, s, inside(r, 2.5), 6.5, 8); }
    fn paper(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        // narrow, it is the phone itself; wide, it is her page, and only what was said is a screen
        let [x, y, w, h] = r; let edge = self.edge(w); if edge == 0.0 { pen.flat(r, lcd(s), 0.0, 0, 0.0, None); return; }
        let n = s.dye(NAVY); pen.flat(r, s.dye(PALE), 0.0, 0, 0.0, None); let g = [n[0], n[1], n[2], 0.06];
        for k in 1..(w / 30.0).ceil() as usize { pen.flat([x + k as f32 * 30.0, y, 1.0, h], g, 0.0, 0, 0.0, None); } for k in 1..(h / 30.0).ceil() as usize { pen.flat([x, y + k as f32 * 30.0, w, 1.0], g, 0.0, 0, 0.0, None); }
        let wide = (h * 1.502).max(500.0); for (v, line, at) in [(x, x + edge, 0.0), (x + w - edge, x + w - edge - 1.0, -wide * 0.6)] { cells(a, pen, s, [v, y, edge, h], wide, [at, 0.0]); pen.flat([line, y, 1.0, h], n, 0.0, 0, 0.0, None); }
    }
    /// The slide under the microscope, which somebody moves a little. What was said lies on it as the screen of her phone.
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [_, _, w, h] = r; let t = a.breath(); let wide = ((h + 60.0) * 1.502).max(w + 80.0) * (1.05 + 0.03 * (t * 0.11).sin()); let tall = wide * 0.666;
        let at = [(w - wide) * (0.5 + 0.42 * (t * 0.047).sin()), (h - tall) * (0.5 + 0.4 * (t * 0.061).cos())]; let p = a.pic("era/cells.jpg"); pen.flat(r, s.dye(0x6d8aa0), 0.0, 0, 0.0, None); pen.sheet(r, p, [wide, tall, at[0], at[1]], 0.0, s.hue, None);
    }
    fn air(&self) -> bool { true }
    fn bare(&self) -> bool { false }
    fn trim(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let n = s.dye(NAVY); let (cd, flip) = (a.pic("era/cd.png"), a.pic("era/flip.png"));
        let d = h * 0.92; cutout(pen, cd, [x + w * 0.4, y + h * 0.16, d, d * 153.0 / 190.0], 2.5, None); let ph = h * 1.3; cutout(pen, flip, [x + w - ph * 0.86, y - h * 0.2, ph * 300.0 / 349.0, ph], 2.5, None); pen.flat([x, y + h - 1.0, w, 1.0], n, 0.0, 0, 0.0, None);
    }
    fn panel(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, w, h] = r; let n = s.dye(NAVY); pen.flat([x + 4.0, y + 4.0, w, h], [n[0], n[1], n[2], 0.3], 16.0, 8, 0.0, None); pen.flat(r, n, 16.0, 8, 0.0, None); pen.flat([x + 1.0, y + 1.0, w - 2.0, h - 2.0], [1.0; 4], 15.0, 8, 0.0, None); silver(pen, s, [x + 4.0, y + 4.0, w - 8.0, h - 8.0], 12.0, 8);
        // the orange tag every box of hers has somewhere
        let t = [x + w - 48.0, y - 6.0, 26.0, 13.0]; pen.flat(t, deep(s.dye(ORANGE), 0.15), 0.0, 0, 0.0, None); pen.text(t[0] + 13.0, t[1] - 0.5, ">>", Some("silkscreen"), Look { size: 9.0, side: Side::Centre, ..Look::default() }, [1.0; 3], 1.0);
    }
    fn frame(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) -> [f32; 4] {
        let n = s.dye(NAVY); let p = a.pic("era/chrome.jpg"); let q = inside(r, 1.0); let wide = r[2].max(r[3] * 2.08); let high = wide * 0.562; lines(pen, r, 1.0, n);
        // the photo is black along its top: that part stays out of it
        for b in sides(q, 7.0) { pen.tile(b, p, [wide, high, q[0] - b[0], q[1] - b[1] - (high * 0.125).round()], 0.0, false, s.hue, None); } lines(pen, q, 1.5, [1.0, 1.0, 1.0, 0.7]); lines(pen, inside(q, 7.0), 1.0, n); inside(q, 8.0)
    }
    fn name(&self, a: &mut App, pen: &mut Pen, s: &Suit, t: &str, at: [f32; 3], size: f32) -> [f32; 3] {
        let n = s.dye(NAVY); let look = Look { size, track: -size * 0.05, ..Look::default() };
        // small ones are pressed into the metal: what shines in a large one is as dark as its edge, and closes every loop
        if small(pen, t, "michroma", look, at[2]) { return words(pen, t, "michroma", at, Look { track: 0.0, fat: size * 0.012, ..look }, &[(0.0, 1.0, [1.0, 1.0, 1.0, 0.8])], n, None); }
        let p = a.pic("era/chrome.jpg"); let k = (size / 38.0).clamp(0.5, 1.2); let z = (size * 6.8).round(); let far = (size * 0.06).max(1.5);
        let mut under = vec![(far, far, [n[0], n[1], n[2], 0.2])]; for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-0.7, -0.7), (0.7, -0.7), (-0.7, 0.7), (0.7, 0.7)] { under.push((dx * k, dy * k, n)); }
        words(pen, t, "michroma", at, look, &under, [1.0; 4], Some((p, [z, (z * 0.277).round(), at[0], at[1] - (size * 0.3).round()])))
    }
    fn bubble(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], me: bool, _: bool, last: bool) {
        let [x, y, w, h] = r; let d = s.dye(DARK); if me { pen.flat(r, d, 0.0, 0, 0.0, None); return; }
        let sq = if last { 8 } else { 0 }; pen.flat(r, d, 9.0, sq, 0.0, None); pen.flat([x + 1.5, y + 1.5, w - 3.0, h - 3.0], lcd(s), 7.5, sq, 0.0, None);
    }
    fn head(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) { let [x, y, w, h] = r; silver(pen, s, r, 0.0, 0); chrome(a, pen, s, [x, y + h - 6.0, w, 5.0]); for v in [y + h - 7.0, y + h - 1.0] { pen.flat([x, v, w, 1.0], s.dye(NAVY), 0.0, 0, 0.0, None); } }
    fn foot(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], field: [f32; 4]) {
        let [x, y, w, _] = r; let n = s.dye(NAVY); silver(pen, s, r, 0.0, 0); chrome(a, pen, s, [x, y + 1.0, w, 5.0]); for v in [y, y + 6.0] { pen.flat([x, v, w, 1.0], n, 0.0, 0, 0.0, None); }
        let [x, y, w, h] = field; pen.flat(field, n, 10.0, 0, 0.0, None); pen.flat([x + 2.0, y + 2.0, w - 4.0, h - 4.0], lcd(s), 8.0, 0, 0.0, None); pen.flat([x + 10.0, y + 2.0, w - 20.0, 2.0], [0.0, 0.0, 0.0, 0.12], 0.0, 0, 0.0, None);
    }
    fn stamp(&self, a: &mut App, pen: &mut Pen, s: &Suit, c: [f32; 2], size: f32, rot: f32) {
        let k = size / 2.0; let turn = Some([c[0], c[1], rot]); let n = s.dye(NAVY); let ball = |pen: &mut Pen, r: f32, col: [f32; 4]| pen.flat([c[0] - r, c[1] - r, r * 2.0, r * 2.0], col, r, 0, 0.0, None);
        ball(pen, k, n); ball(pen, k - 1.0, [1.0; 4]); ball(pen, k - 1.0 - size * 0.05, n); let r = k - 2.0 - size * 0.05; a.likeness(pen, s, [c[0] - r, c[1] - r, r * 2.0, r * 2.0], r, Fix { sat: 0.0, con: 1.5, bri: 1.15, tint: lcd(s) }, turn);
        let (tw, th) = (size * 0.46, size * 0.26); let g = turned(c, [k * 0.6, k * 0.8], rot); let turn = Some([g[0], g[1], rot]); pen.flat([g[0] - tw / 2.0 - 1.0, g[1] - th / 2.0 - 1.0, tw + 2.0, th + 2.0], n, 0.0, 0, 0.0, turn); pen.flat([g[0] - tw / 2.0, g[1] - th / 2.0, tw, th], deep(s.dye(ORANGE), 0.15), 0.0, 0, 0.0, turn);
        let look = Look { size: size * 0.24, ..Look::default() }; let m = pen.kit.ty.measure("+1", Some("silkscreen"), look).0; pen.line(g[0] - m / 2.0, g[1] + size * 0.08, "+1", "silkscreen", look, [1.0; 4], [0.0; 2], None, turn);
    }
    fn inside(&self, r: [f32; 4], me: bool, _: bool, last: bool) -> hands::Plate { if me { covers(r, 0.0, 0.0, 0) } else { covers(r, 1.5, 7.5, if last { 8 } else { 0 }) } }
    fn letter(&self, s: &Suit, c: &Cloth) -> (&'static str, [f32; 4], [f32; 3]) { ("michroma", lcd(s), c.tone.ink) }
    /// What a player showed while it played.
    fn glints(&self, _: &mut App, pen: &mut Pen, a: [f32; 3], [x, y, w, _]: [f32; 4], seed: u32, t: f32) { let r = [x + w - 58.0, y + 15.0, 44.0, 26.0]; pen.flat(r, [0.03, 0.05, 0.03, 0.9], 3.0, 0, 0.0, None); for n in 0..7u32 { let k = dice(seed + (t * 9.0) as u32 / (1 + n % 2), n) * (1.0 - n as f32 * 0.07); let z = (k * 5.0).round().max(1.0); for j in 0..z as u32 { pen.flat([r[0] + 5.0 + n as f32 * 5.0, r[1] + 20.0 - j as f32 * 4.0, 4.0, 3.0], if j > 3 { [1.0, 0.45, 0.2, 1.0] } else { [a[0], a[1], a[2], 1.0] }, 0.0, 0, 0.0, None); } } }
    fn says(&self) -> u32 { 0xb7d334 }

    fn first(&self) -> &'static str { "luna" }
    fn nudge(&self, _: &str) -> Option<String> { Some("vibrate sent".into()) }
    fn lining(&self) -> [f32; 2] { [3.0, 2.0] }
    fn told(&self, pen: &mut Pen, t: &Told) -> f32 {
        let (x, y, w) = (t.x, t.y, t.w); let dark = hex(0x1c2b05);
        if t.note { return t.say(pen, x + w / 2.0, y + 3.0, &format!("- {} -", t.text), "silkscreen", 8.0, 11.0, w, Side::Centre, dark)[1] + 11.0; }
        if let Some((p, a)) = t.photo { let (pw, ph) = (118.0, (118.0 / a).min(130.0).round()); let px = if t.me { x + w - pw - 2.0 } else { x + 2.0 }; if t.draw { pen.art([px, y + 2.0, pw, ph], p, None, 0.0, Fix { sat: 0.0, con: 1.7, bri: 1.1, tint: hex(0xb9d532) }, None, None); pen.flat([px - 1.0, y + 1.0, pw + 2.0, ph + 2.0], dark, 0.0, 0, 1.0, None); } return ph + 11.0; }
        let max = (w * 0.86).round(); let look = Look { size: 14.0, lead: 20.0 / 14.0, max, hard: t.hard, ..Look::default() };
        if !t.me { return t.say(pen, x + 2.0, y, t.text, "dejacond-400", 14.0, 20.0, max, Side::Left, dark)[1] + 7.0; }
        let (tw, th) = pen.kit.ty.measure(t.text, Some("dejacond-400"), look); let bw = tw.ceil() + 14.0; let bx = x + w - bw;
        if t.draw { pen.flat([bx, y, bw, th + 2.0], dark, 0.0, 0, 0.0, None); }
        t.say(pen, bx + 7.0, y + 1.0, t.text, "dejacond-400", 14.0, 20.0, max, Side::Left, hex(0xcfe94a)); th + 9.0
    }
    fn things(&self, turn: f32) -> Things { Things { cut: "chrome", face: ("michroma", NAVY), rim: false, button: ("michroma", 10.0, true), pad: 26.0, tall: 26.0, song: 50.0, ink: hue(hex(NAVY), turn), drawn: false, square: true, edge: 5.0, round: 0.0 } }
    fn calls(&self) -> &'static str { "user online: {}" }
    fn plate(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { let [x, y, _, th] = at; let n = hue(hex(NAVY), turn); let c = own.unwrap_or(hue(hex(0xc6f000), turn)); pen.flat(at, n, 0.0, 0, 0.0, None); pen.flat(inside(at, 1.0), c, 0.0, 0, 0.0, None); pen.flat([x + 3.0, y + 3.0, 3.0, th - 6.0], n, 0.0, 0, 0.0, None); }
    fn border(&self, pen: &mut Pen, at: [f32; 4], turn: f32, own: Option<[f32; 4]>) { pen.flat(at, own.unwrap_or(hue(hex(NAVY), turn)), 0.0, 0, 0.0, None); pen.flat(inside(at, 1.0), [1.0; 4], 0.0, 0, 0.0, None); }
}
