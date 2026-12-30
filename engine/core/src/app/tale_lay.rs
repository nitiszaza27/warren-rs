//! What lies on a story: words, emoji, GIFs and the stickers of the years, each where somebody put it, as large and as turned as they left it.
//! All of it is measured by the story and not by the window: a story is nine wide and sixteen high wherever it is shown, and whoever has
//! the old website sees the same thing in the same place (web/src/features/stories/StoryLayerView.svelte has the same numbers).
//! In the window one is made in, each can be pressed and carried; the one that was pressed last has its corners, and the words that are
//! written in the field under it are always those of one of them.
use super::{bar::solid, over::Over, pick::Picked, rest::Back, stuck, suit::{held, Suit}, write::{Gone, Make}, *};
use crate::{data::{Half, Lay, Story}, words};
use serde_json::{json, Value};
use warren_page::Way;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { /// where nothing lies on it; one of the things that lie on it
    Here, Take(usize), /// what the corners of the one that was pressed do
    Off, Plate, Under, Turn, /// one of the stickers
    Stick(usize) }

/// How large words are by nature, how wide they get before they go on under themselves; an emoji; a GIF: in widths of a story.
const WORDS: f32 = 0.064; const WIDE: f32 = 0.86; const FACE: f32 = 0.17; const PRINT: f32 = 0.36;
/// The line of a line of words.
const LEAD: f32 = 1.32;
/// Letters smaller than this are no words any more.
const READ: f32 = 9.0;
/// The most there are on one, and how small and large one can be made.
const MOST: usize = 30; const SMALL: f32 = 0.3; const LARGE: f32 = 6.0;
/// The ground that stands for the way somebody says things, where nobody knows it.
const OWN: &str = "#00000088";
/// The stickers as they are on the front door, where the old website finds them (worker/door/files.ts, `STICKERS`).
pub(super) const DOOR: [(&str, &str); 25] = [("bow", "bow"), ("rose", "rose"), ("roses", "roses"), ("butterfly", "fly1"), ("red-rose", "rose98"), ("candle", "candle"), ("gargoyle", "gargoyle"), ("moon", "moon"), ("disc", "cd"), ("phone", "flip"), ("parfait", "parfait-cut"), ("rhinestone", "gem"), ("lace", "lace"), ("rose-dot", "rosebullet"), ("fire", "firebar"), ("boots", "boots"), ("tapes", "tapes"),
    ("globe", "a_globe"), ("reef", "a_reef"), ("bubble", "a_bubble"), ("drops", "a_drops"), ("tile-say", "m_tile_say"), ("tile-note", "m_tile_note"), ("wave", "wave16o"), ("chain", "v_links")];
/// Where a picture was cut off straight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cut { No, Top, Foot }
/// Those that are offered for a story, how many dots wide each is, and where it was cut off. The rest are small pictures for a page of their
/// year, or strips: as large as one is here they would be nothing but blur and corners. (One that lies on a story already is still shown.)
pub(super) const OFFERED: [(&str, f32, Cut); 16] = [("globe", 440.0, Cut::No), ("reef", 440.0, Cut::No), ("drops", 320.0, Cut::No), ("tile-say", 300.0, Cut::No), ("tile-note", 300.0, Cut::No), ("bow", 300.0, Cut::Foot), ("rose", 150.0, Cut::No), ("roses", 330.0, Cut::No), ("butterfly", 130.0, Cut::No), ("gargoyle", 130.0, Cut::No), ("moon", 150.0, Cut::No), ("disc", 190.0, Cut::No), ("phone", 300.0, Cut::Top), ("parfait", 220.0, Cut::No), ("boots", 441.0, Cut::Foot), ("tapes", 168.0, Cut::No)];
/// How much larger than its own dots a picture may be put down, on a phone whose story is so many dots wide.
pub(super) const HOLD: f32 = 1.6; pub(super) const DOTS: f32 = 1206.0;
/// How large a sticker is put down first, and how high: no larger than it stays sharp; and one that was cut off stands where the story ends, as if it came in from there.
pub(super) fn put_first(id: &str) -> Option<(f32, Option<f32>)> {
    let o = OFFERED.iter().find(|o| o.0 == id)?; let k = warren_page::sticker(id)?; let s = (o.1 * HOLD / (DOTS * PRINT)).min(1.0); let half = PRINT * s * k.h / k.w / 2.0 * 9.0 / 16.0; Some((s, match o.2 { Cut::No => None, Cut::Top => Some(half), Cut::Foot => Some(1.0 - half) }))
}

pub(super) fn sticker_at(url: &str) -> Option<&'static warren_page::Sticker> { let name = url.strip_prefix("/door/")?.strip_suffix(".webp")?; warren_page::sticker(DOOR.iter().find(|d| d.1 == name)?.0) }
/// Where it is as long as nobody put it anywhere: over the foot of a photo, in the middle of anything else.
pub(super) fn placed(l: &Lay, photo: bool) -> Lay { if l.s > 0.0 { return l.clone(); } Lay { x: 0.5, y: if photo { 0.78 } else { 0.5 }, s: if photo { 1.0 } else { 1.15 }, r: 0.0, ..l.clone() } }
/// What it stands on: "own", "none", or a colour.
fn ground(l: &Lay, photo: bool) -> &str { if l.plate.is_empty() { if photo { "own" } else { "none" } } else { &l.plate } }
/// "#rgb", "#rrggbb", "#rrggbbaa".
fn colour(t: &str) -> Option<[f32; 4]> { let h = t.strip_prefix('#')?; let n = |s: &str| u8::from_str_radix(s, 16).ok(); let all: Vec<u8> = match h.len() { 3 | 4 => h.chars().map(|c| n(&format!("{c}{c}"))).collect::<Option<_>>()?, 6 | 8 if h.is_ascii() => (0..h.len() / 2).map(|k| n(&h[k * 2..k * 2 + 2])).collect::<Option<_>>()?, _ => return None }; let c = era::hex(u32::from(all[0]) << 16 | u32::from(all[1]) << 8 | u32::from(all[2])); Some([c[0], c[1], c[2], all.get(3).map_or(1.0, |a| f32::from(*a) / 255.0)]) }

/// What is in the hand: which one, how, where it was taken hold of, and how it was then.
#[derive(Clone, Debug)]
pub(super) struct Holds { k: usize, turn: bool, grab: [f32; 2], span: Option<[f32; 2]>, was: Lay }
/// The story in the window one is made in: where it is, and each thing on it as it lies there (its middle, half its size, how it is turned).
#[derive(Clone, Debug, Default)]
pub(super) struct Easel { at: [f32; 4], lies: Vec<([f32; 2], [f32; 2], f32)>, pub(super) held: Option<Holds>, /// the middle it fell into, from side to side and from top to bottom
    along: [bool; 2] }

// ---- as the server has it
/// What is on a story of the server's.
pub(super) fn lays_in(overlay: &Value) -> Vec<Lay> {
    let f = |l: &Value, k: &str, or: f32| l[k].as_f64().map_or(or, |v| v as f32);
    net::all(overlay, "layers").iter().filter_map(|l| {
        let at = Lay { x: f(l, "x", 0.5), y: f(l, "y", 0.5), s: f(l, "scale", 1.0).max(0.1), r: f(l, "rotation", 0.0), ..Lay::default() };
        Some(match net::s(l, "type") {
            "text" => {
                // (the letters and the colour of all of it are marks like any other here)
                let t = net::s(l, "text").trim(); let c = net::s(l, "color").to_ascii_lowercase(); let mut way = String::new(); for one in [words::faces().find(|n| *n == net::s(l, "font")).map(|n| format!("[font={n}]")), (!matches!(c.as_str(), "" | "#fff" | "#ffffff")).then(|| format!("[color={c}]"))].into_iter().flatten() { let new = words::toggled(&way, &one); if words::is_way(&new) { way = new; } }
                let bg = net::s(l, "bg").to_ascii_lowercase(); Lay { text: if way.is_empty() { t.into() } else { words::written(&way, t) }, plate: match bg.as_str() { "" => "none".into(), OWN => "own".into(), _ => bg }, side: match net::s(l, "align") { a @ ("left" | "right") => a.into(), _ => String::new() }, ..at }
            }
            "emoji" => Lay { emoji: net::s(l, "emoji").trim().into(), ..at },
            "gif" => { let gif = net::s(l, "gifUrl").to_string(); let (w, h) = (f(l, "gifWidth", 0.0), f(l, "gifHeight", 0.0)); let shape = if w > 0.0 && h > 0.0 { w / h } else { sticker_at(&gif).map_or(1.0, |s| s.w / s.h) }; Lay { still: net::s(l, "gifPoster").into(), gif, shape, ..at } }
            _ => return None,
        }).filter(Lay::there)
    }).collect()
}
/// The same on its way there. `photo`: it lies on one; `font`: the letters whoever sends it has where they chose none.
pub(super) fn lays_out(all: &[Lay], photo: bool, font: Option<&str>) -> Value {
    let round = |v: f32| json!((f64::from(v) * 10_000.0).round() / 10_000.0);
    all.iter().take(MOST).enumerate().map(|(n, l)| {
        let l = placed(l, photo); let mut v = json!({ "id": format!("l{n}"), "x": round(l.x.clamp(0.0, 1.0)), "y": round(l.y.clamp(0.0, 1.0)), "scale": round(l.s.clamp(0.1, 10.0)), "rotation": round(l.r.clamp(-360.0, 360.0)) });
        if l.words() { v["type"] = json!("text"); v["text"] = json!(l.text.chars().take(300).collect::<String>()); v["color"] = json!("#ffffff"); v["bg"] = match ground(&l, photo) { "own" => json!(OWN), "none" => Value::Null, c => json!(c) }; if let Some(f) = font.filter(|_| !l.text.contains("[font=")) { v["font"] = json!(f); } if !l.side.is_empty() { v["align"] = json!(l.side); } }
        else if !l.emoji.is_empty() { v["type"] = json!("emoji"); v["emoji"] = json!(l.emoji); }
        else { v["type"] = json!("gif"); v["gifUrl"] = json!(l.gif); if !l.still.is_empty() { v["gifPoster"] = json!(l.still); } let shape = l.shape.clamp(0.05, 20.0); v["gifWidth"] = json!((400.0 * shape.sqrt()).round()); v["gifHeight"] = json!((400.0 / shape.sqrt()).round()); }
        v
    }).collect()
}
/// All of its words, one under the other: for whoever hears it, for the small card of an answer to it. With their marks, and without.
pub(super) fn told(all: &[Lay]) -> [String; 2] { let raw = all.iter().map(|l| if l.emoji.is_empty() { l.text.trim() } else { &l.emoji }).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n"); [words::plain(&raw), words::kept(&raw)] }

impl App {
    // ---- how it looks
    /// What lies on this one. One from before there was anything has its words where they always were.
    pub(super) fn lays_on(&self, s: &Story) -> Vec<Lay> {
        if !s.lays.is_empty() { return s.lays.clone(); } if s.text.trim().is_empty() { return vec![]; } vec![Lay { text: if s.raw.is_empty() { s.text.clone() } else { s.raw.clone() }, plate: if s.mid { "none".into() } else { String::new() }, ..placed(&Lay::default(), s.photo.is_some() && !s.mid) }]
    }
    /// The one everybody sees through: a story in a window (`k` 1) or small, as a picture of itself.
    pub(super) fn story_face(&mut self, pen: &mut Pen, s: usize, r: [f32; 4], round: f32, k: f32) {
        let s = self.house.stories[s].clone(); self.tale_face(pen, &s, r, round, k);
    }
    /// The same of one that is in no row of today's.
    pub(super) fn tale_face(&mut self, pen: &mut Pen, s: &Story, r: [f32; 4], round: f32, k: f32) {
        let own = self.house.find(&s.by).and_then(|i| self.dressy(i)); let photo = s.photo.is_some() && !s.mid; let all = self.lays_on(s);
        // words alone, and small: then they are what there is to see, and not how they lie
        if k < 0.8 && !photo && all.iter().all(Lay::words) { let on = self.stands_on(s); return self.story_look(pen, own.as_ref(), on, false, [&s.text, &s.raw], r, round, k); }
        self.story_floor(pen, s, r, round, k >= 0.8); self.lay_all(pen, own.as_ref(), &all, r, photo, k >= 0.8);
    }
    /// The picture under it. (Of a film the shell brings the rest.)
    pub(super) fn stands_on(&mut self, s: &Story) -> Pic { match &s.photo { Some(p) => self.pic(&p.clone()), None => Pic::Poster(s.look as u32 % PLACES as u32) } }
    fn story_floor(&mut self, pen: &mut Pen, s: &Story, r: [f32; 4], round: f32, live: bool) {
        pen.flat(r, [0.1, 0.1, 0.11, 1.0], round, 0, 0.0, None); if s.photo.is_none() && let Some((d, c)) = wash(&s.wash) { return match c.as_slice() { [one] => pen.flat(r, [one[0], one[1], one[2], 1.0], round, 0, 0.0, None), many => { let n = many.len().min(4); let at = |k: usize| many[k.min(n - 1)]; let p = |k: usize| if k >= n { 1.0 + k as f32 * 0.001 } else { k as f32 / (n - 1) as f32 }; pen.ramp(r, [at(0), at(1), at(2), at(3)], [p(0), p(1), p(2), p(3)], d, round, None); } }; }
        // (of one so wide or so long that most of it would be cut off all of it is shown, on itself in the dark; the old website has the same two numbers)
        let p = self.stands_on(s); let own = self.ratios.get(&p).copied().or_else(|| (pen.here)(p).then(|| (pen.ratio)(p))).filter(|k| live && s.photo.is_some() && (*k > 0.85 || *k < 0.42)); pen.art(r, p, None, round, own.map_or(Fix::default(), |_| Fix { bri: 0.32, sat: 0.8, ..Fix::default() }), None, None);
        if let Some(k) = own { let (w, h) = if k > r[2] / r[3] { (r[2], (r[2] / k).max(2.0)) } else { ((r[3] * k).max(2.0), r[3]) }; pen.art([r[0] + (r[2] - w) / 2.0, r[1] + (r[3] - h) / 2.0, w, h], p, Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix::default(), None, None); }
    }
    /// Everything that lies on the story that is at `q`, the lowest first. `live`: large enough to move, and to be looked at. Gives back where each of them is.
    pub(super) fn lay_all(&mut self, pen: &mut Pen, own: Option<&Suit>, all: &[Lay], q: [f32; 4], photo: bool, live: bool) -> Vec<([f32; 2], [f32; 2], f32)> {
        let was = held(pen, q); let see = pen.clip; let v = all.iter().map(|l| { let l = placed(l, photo); let c = [q[0] + l.x * q[2], q[1] + l.y * q[3]]; let w = q[2]; let r = l.r.to_radians(); let spin = (r != 0.0).then_some([c[0], c[1], r]);
            let half = if l.words() {
                if !live && w * WORDS * l.s < READ { return (c, [0.0; 2], r); }
                // (what turns is drawn straight and then turned whole: letters, what they stand on and all)
                let (from, told) = (pen.items.len(), pen.told()); if r != 0.0 { pen.clip = NOCLIP; } let half = self.lay_words(pen, own, &l, c, w, photo); if r != 0.0 { pen.clip = see; let q = Way { s: 1.0, r, t: [0.0; 2] }.at(c); let px = pen.kit.px; pen.carry(from, told, &Way { s: 1.0, r, t: [c[0] - q[0], c[1] - q[1]] }, false, px, see); } half
            } else if !l.emoji.is_empty() {
                let h = w * FACE * l.s / 2.0; let p = self.pic(&format!("emoji+:{}", l.emoji)); pen.art([c[0] - h, c[1] - h, h * 2.0, h * 2.0], p, Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix::default(), None, spin); let e = l.emoji.clone(); pen.hear([c[0] - h, c[1] - h, h * 2.0, h * 2.0], &e); [h, h]
            } else {
                let h = [w * PRINT * l.s / 2.0, w * PRINT * l.s / l.shape.max(0.05) / 2.0]; let at = [c[0] - h[0], c[1] - h[1], h[0] * 2.0, h[1] * 2.0];
                match sticker_at(&l.gif) {
                    Some(s) => { let p = self.pic(s.art); let (n, fps) = stuck::strip(s.art); let f = if n > 1 && live { self.beat().map_or(0, |t| (t * fps) as u32 % n) } else { 0 }; pen.art(at, p, Some([0.0, f as f32 / n as f32, 1.0, 1.0 / n as f32]), 0.0, Fix::default(), None, spin); }
                    None => { let first = first_of(&l); let p = self.pic(&first); pen.art(at, p, Some([0.0, 0.0, 1.0, 1.0]), w * 0.012 * l.s, Fix::default(), None, spin); if live && first != l.gif || live && l.gif.to_ascii_lowercase().ends_with(".gif") { let far = h[0].hypot(h[1]); let r = if r == 0.0 { at } else { [c[0] - far, c[1] - far, far * 2.0, far * 2.0] }; let url = l.gif.clone(); self.flick(pen, p, &url, r); } }
                } h
            }; (c, half, r) }).collect(); pen.clip = was; v
    }
    /// Words on a story, their middle at `c`: in the letters of whoever put it up, on what they chose for them.
    fn lay_words(&mut self, pen: &mut Pen, own: Option<&Suit>, l: &Lay, c: [f32; 2], w: f32, photo: bool) -> [f32; 2] {
        let cl = own.map(|o| self.cloth(o)); let face = cl.and_then(|c| c.face); let size = w * WORDS * l.s; let k = size / 19.0; let side = match l.side.as_str() { "left" => Side::Left, "right" => Side::Right, _ => Side::Centre }; let look = Look { size, bold: face.is_none(), lead: LEAD, max: w * WIDE * l.s, side, ..Look::default() };
        let raw = &l.text; let t = words::plain(raw); let marks = words::kept(raw); let flow = self.flow(pen, &marks, face, Look { bold: false, ..look }, false); let (tw, th) = flow.as_ref().map_or_else(|| pen.kit.ty.measure(&t, face, look), |f| (f.0.size[0], f.0.size[1])); let on = ground(l, photo).to_string(); let col = colour(&on);
        let pad = match (on.as_str(), cl) { ("own", Some(c)) => [(c.pad[0] + 2.0) * k.max(0.7), (c.pad[1] + 1.0) * k.max(0.7)], ("own", None) => [14.0 * k, 8.0 * k], _ if col.is_some() => [size * 0.42, size * 0.16], _ => [0.0; 2] };
        let b = [(c[0] - tw / 2.0 - pad[0]).round(), (c[1] - th / 2.0 - pad[1]).round(), tw.ceil() + pad[0] * 2.0, th + pad[1] * 2.0]; let ty = b[1] + pad[1]; let x = match side { Side::Left => b[0] + pad[0], Side::Right => b[0] + b[2] - pad[0], Side::Centre => b[0] + b[2] / 2.0 };
        let ink = match (on.as_str(), own) { ("own", Some(o)) => { self.bubble(pen, o, b, false, true, true); self.cloth(o).theirs } ("own", None) => { pen.flat(b, [0.0, 0.0, 0.0, 0.55], 12.0 * k, 0, 0.0, None); WHITE } _ => { if let Some(c) = col { pen.flat(b, c, size * 0.32, 0, 0.0, None); } else { pen.soft([b[0] + 6.0 * k, b[1] + 6.0 * k, (b[2] - 12.0 * k).max(8.0 * k), (b[3] - 12.0 * k).max(8.0 * k)], if flow.is_some() { 0.3 } else { 0.14 }, 14.0 * k, 22.0 * k); if flow.is_none() { pen.text(x, ty + 1.5 * k, &t, face, look, [0.0; 3], 0.5); } } WHITE } };
        if let Some(f) = &flow { let (plate, round) = if on == "none" { ([b[0] - 14.0 * k, b[1] - 8.0 * k, b[2] + 28.0 * k, b[3] + 16.0 * k], 10.0 * k) } else { (b, cl.map_or(12.0 * k, |c| c.round.min(12.0))) }; let accent = cl.map_or(solid(ink), |c| c.accent); self.set_words(pen, f, face, [b[0] + pad[0], ty], ink, accent, Some((plate, round)), ""); } else { pen.text(x, ty, &t, face, look, ink, 1.0); }
        [b[2] / 2.0, b[3] / 2.0]
    }

    // ---- in the window it is made in
    /// What lies on it now, with what stands in the field.
    pub(super) fn lays_now(&self, m: &Make) -> Vec<Lay> { let mut v: Vec<Lay> = m.lays.iter().map(|l| Lay { text: l.said(), ..l.clone() }).collect(); let h = Half { text: self.text("story"), hand: m.hand.clone(), ..Half::default() }; if let Some(l) = v.get_mut(m.pen) { l.text = h.said(); } v }
    fn tale_made(&mut self) -> Option<&mut Make> { match &mut self.over { Some(Over::Make(m)) if m.story => Some(m), _ => None } }
    /// The story that is being made, at `q`, and hands on whatever lies on it.
    pub(super) fn easel(&mut self, pen: &mut Pen, m: &Make, q: [f32; 4], round: f32) {
        let own = self.dressy(0); let photo = m.photos.first().cloned(); let on = photo.is_some(); let s = Story { photo, look: m.look, wash: String::new(), ..Story::default() }; self.story_floor(pen, &s, q, round, true); self.hot(pen, q, Act::Lay(Do::Here));
        let mut all = self.lays_now(m); let hint = !all.iter().any(Lay::there) && !on || self.typing && all.get(m.pen).is_some_and(|l| !l.there()); let was = pen.op; if hint && let Some(l) = all.get_mut(m.pen) { l.text = Lay { text: self.tr("พิมพ์อะไรสักอย่าง").into(), hand: m.hand.clone(), ..Lay::default() }.said(); if !on || all.len() > 1 { pen.op *= if self.typing { 0.6 } else { 0.9 }; } }
        let op = pen.op; pen.op = was; let mut lies = vec![]; for (n, l) in all.iter().enumerate() { pen.op = if hint && n == m.pen { op } else { was }; if !l.there() { let l = placed(l, on); lies.push(([q[0] + l.x * q[2], q[1] + l.y * q[3]], [0.0; 2], 0.0)); continue; } lies.extend(self.lay_all(pen, own.as_ref(), std::slice::from_ref(l), q, on, true)); } pen.op = was;
        let clip = held(pen, q); for (n, (c, h, r)) in lies.iter().enumerate() { if h[0] > 0.0 && within(q, *c) { self.mark(true, *c, [h[0].max(19.0), h[1].max(19.0)], *r, Act::Lay(Do::Take(n))); } }
        // the middle of the story, while something lies in it
        let e = &self.quill.easel; if e.held.is_some() { if e.along[0] { pen.flat([(q[0] + q[2] / 2.0).round(), q[1], 1.0, q[3]], [1.0, 1.0, 1.0, 0.75], 0.0, 0, 0.0, None); } if e.along[1] { pen.flat([q[0], (q[1] + q[3] / 2.0).round(), q[2], 1.0], [1.0, 1.0, 1.0, 0.75], 0.0, 0, 0.0, None); } } pen.clip = clip;
        self.quill.easel.at = q; self.quill.easel.lies = lies; if !self.typing || self.wide() { self.lay_corners(pen, m, &all, q, on); }
    }
    /// The line round the one that was pressed, and what can be done with it at its corners. They stay on the story.
    fn lay_corners(&mut self, pen: &mut Pen, m: &Make, all: &[Lay], q: [f32; 4], photo: bool) {
        let Some(k) = m.pick else { return }; let (Some(l), Some((c, half, r))) = (all.get(k), self.quill.easel.lies.get(k).copied()) else { return }; if half[0] == 0.0 { return; } let busy = self.quill.easel.held.is_some(); let turning = self.quill.easel.held.as_ref().is_some_and(|h| h.turn);
        let clip = held(pen, [q[0] - 14.0, q[1] - 14.0, q[2] + 28.0, q[3] + 28.0]); let turn = Some([c[0], c[1], r]); let o = 5.0; let b = |o: f32| [c[0] - half[0] - o, c[1] - half[1] - o, (half[0] + o) * 2.0, (half[1] + o) * 2.0]; pen.flat(b(o + 1.0), [0.0, 0.0, 0.0, 0.4], 7.0, 0, 3.5, turn); pen.flat(b(o), [1.0; 4], 6.0, 0, 1.5, turn); pen.clip = clip; if busy && !turning { return; }
        let (sin, cos) = r.sin_cos(); let far = half.map(|h| (h + o + 1.0).max(27.0)); let ink = [0.07; 3]; let many = all.iter().filter(|l| l.there()).count() > 1; let top = k + 1 == all.len(); let on = ground(l, photo) != "none";
        for (x, y, d, icon) in [(-1.0, -1.0, Do::Off, icons::CLOSE), (1.0, -1.0, Do::Plate, icons::FONT), (-1.0, 1.0, Do::Under, if top { icons::BEHIND } else { icons::FRONT }), (1.0, 1.0, Do::Turn, icons::GROW)] {
            if turning && d != Do::Turn || d == Do::Plate && !l.words() || d == Do::Under && !many { continue; } let (dx, dy) = (x * far[0], y * far[1]); let p = [(c[0] + dx * cos - dy * sin).clamp(q[0] + 2.0, q[0] + q[2] - 2.0), (c[1] + dx * sin + dy * cos).clamp(q[1] + 2.0, q[1] + q[3] - 2.0)]; let z = 14.0;
            pen.flat([p[0] - z - 1.0, p[1] - z + 0.5, z * 2.0 + 2.0, z * 2.0 + 2.0], [0.0, 0.0, 0.0, 0.3], z + 1.0, 0, 0.0, None); pen.flat([p[0] - z, p[1] - z, z * 2.0, z * 2.0], [1.0; 4], z, 0, 0.0, None); if d == Do::Plate { /* (as they are now: on something, or bare) */ if on { pen.flat([p[0] - 9.0, p[1] - 7.0, 18.0, 14.0], solid(ink), 4.0, 0, 0.0, None); } pen.icon(p, icon, if on { 12.0 } else { 16.0 }, if on { [1.0; 3] } else { ink }, 1.0); } else { pen.icon(p, icon, 16.0, ink, 1.0); } self.mark(true, p, [22.0; 2], 0.0, Act::Lay(d));
        }
    }
    pub(super) fn lay_deed(&mut self, d: Do) {
        self.asks.push(Ask::Tick); let typing = self.typing; let wide = self.wide(); let Some(m) = self.tale_made() else { return };
        match d {
            // beside everything: what was in the hand is let go; with nothing in it, new words begin there
            Do::Here => { let had = m.pick.take().is_some(); if typing && !wide { self.asks.push(Ask::Blur); return; } if had { return; } let q = self.quill.easel.at; let at = self.quill.at; if q[2] < 1.0 || !within(q, at) { return self.write_soon("story"); } let p = [((at[0] - q[0]) / q[2]).clamp(0.05, 0.95), ((at[1] - q[1]) / q[3]).clamp(0.04, 0.96)]; self.begin_words(p); }
            Do::Take(k) => { let again = m.pick == Some(k); let of = m.lays.get(k).is_some_and(Lay::words); m.pick = Some(k); if of { self.pen_to(k); } if of && (again || wide || typing) { self.write_soon("story"); } else if typing { self.asks.push(Ask::Blur); } }
            Do::Off => { let Some(k) = m.pick else { return }; self.lay_off(k); }
            Do::Plate => { let photo = !m.photos.is_empty(); if let Some(l) = m.pick.and_then(|k| m.lays.get_mut(k)) { l.plate = if ground(l, photo) == "none" { "own" } else { "none" }.into(); } self.scribbled = Some(self.time); }
            Do::Under => { let Some(k) = m.pick.filter(|k| *k < m.lays.len()) else { return }; let to = if k + 1 == m.lays.len() { 0 } else { m.lays.len() - 1 }; let l = m.lays.remove(k); m.lays.insert(to, l); let moved = |n: usize| if n == k { to } else if to == 0 && n < k { n + 1 } else if to != 0 && n > k { n - 1 } else { n }; m.pen = moved(m.pen); m.pick = Some(to); self.scribbled = Some(self.time); }
            Do::Turn => self.tell("ลากเพื่อย่อ ขยาย หรือหมุน"),
            Do::Stick(n) => { let Some(s) = warren_page::stickers().get(n) else { return }; let (Some(d), Some((size, y))) = (DOOR.iter().find(|d| d.0 == s.id), put_first(s.id)) else { return }; self.pick_shut(); let moves = stuck::strip(s.art).0 > 1; self.lay_on(Lay { gif: format!("/door/{}.webp", d.1), still: if moves { format!("/door/still-{}.webp", d.1) } else { String::new() }, shape: s.w / s.h, s: size, y: y.unwrap_or(0.0), ..Lay::default() }); }
        }
    }
    /// New words, begun where it was pressed. The ones that were begun and have nothing in them are the ones that go there.
    fn begin_words(&mut self, p: [f32; 2]) {
        let none = self.text("story").trim().is_empty(); let Some(m) = self.tale_made() else { return }; let photo = !m.photos.is_empty(); let k = if none { m.pen } else { if m.lays.len() >= MOST { return self.tell("ใส่ได้ 30 ชิ้น เอาบางชิ้นออกก่อน"); } m.lays.push(Lay::default()); m.lays.len() - 1 };
        if let Some(l) = m.lays.get_mut(k) { *l = Lay { x: p[0], y: p[1], s: 1.0, plate: l.plate.clone(), ..placed(l, photo) }; } let k = self.pen_to(k); if let Some(m) = self.tale_made() { m.pick = Some(k); } self.write_soon("story");
    }
    /// The field writes these words from now on. What was in it stays with the ones it was for; if that is nothing, they go. Gives back where they are then.
    fn pen_to(&mut self, k: usize) -> usize {
        let t = self.text("story"); let Some(m) = self.tale_made() else { return k }; if m.pen == k || k >= m.lays.len() { return k; } let (was, mut k) = (m.pen, k); if let Some(l) = m.lays.get_mut(was) { l.text = t.trim().into(); l.hand = std::mem::take(&mut m.hand); if !l.there() { m.lays.remove(was); if was < k { k -= 1; } } }
        m.pen = k; m.pick = m.pick.map(|_| k); let l = &mut m.lays[k]; let t = std::mem::take(&mut l.text); m.hand = std::mem::take(&mut l.hand); self.texts.insert("story", t); self.quill.eye = Default::default(); self.scribbled = Some(self.time); k
    }
    /// Taken off, to be had back. The field always has words to write: when it was theirs, it begins anew.
    fn lay_off(&mut self, k: usize) {
        let t = self.text("story"); let Some(m) = self.tale_made() else { return }; if k >= m.lays.len() { return; } let key = made::key_of(m); let mut l = m.lays[k].clone(); if m.pen == k { l.text = t.trim().into(); l.hand = m.hand.clone(); } m.lays.remove(k); m.pick = None; let mut fresh = false;
        if m.pen == k { match m.lays.iter().rposition(Lay::words) { Some(n) => { m.pen = n; let l = &mut m.lays[n]; let t = std::mem::take(&mut l.text); m.hand = std::mem::take(&mut l.hand); self.texts.insert("story", t); } None => { m.pen = m.lays.len(); m.lays.push(Lay::default()); fresh = true; } } } else if m.pen > k { m.pen -= 1; } if fresh { self.texts.remove("story"); }
        self.scribbled = Some(self.time); if l.there() { let t = self.tr(if l.words() { "เอาคำออกแล้ว" } else if l.emoji.is_empty() && sticker_at(&l.gif).is_none() { "เอารูปออกแล้ว" } else { "เอาสติกเกอร์ออกแล้ว" }).into(); self.undo(t, Back::Made(Gone::Lay { key, at: k, lay: Box::new(l) })); }
    }
    /// It is had back, where it lay.
    pub(super) fn lay_back(&mut self, key: &str, at: usize, l: Lay) {
        match self.tale_made().filter(|m| made::key_of(m) == key) { Some(m) => { let at = at.min(m.lays.len()); m.lays.insert(at, l); if m.pen >= at { m.pen += 1; } m.pick = Some(at); if m.lays[at].words() { self.pen_to(at); } } None => { let h = self.house.half.entry(key.into()).or_default(); let at = at.min(h.lays.len()); h.lays.insert(at, l); if h.pen >= at { h.pen += 1; } } } self.scribbled = Some(self.time);
    }
    /// Something new on it, from whichever window it was chosen in: each a little beside the last, so that none is lost under another.
    pub(super) fn lay_on(&mut self, l: Lay) {
        let Some(m) = self.tale_made() else { return }; if m.lays.iter().filter(|l| l.there()).count() >= MOST { return self.tell("ใส่ได้ 30 ชิ้น เอาบางชิ้นออกก่อน"); } let n = m.lays.iter().filter(|l| !l.words()).count() % 6; let [x, y] = [[0.5, 0.36], [0.3, 0.24], [0.7, 0.24], [0.3, 0.52], [0.7, 0.52], [0.5, 0.64]][n]; m.lays.push(Lay { x, y: if l.y > 0.0 { l.y } else { y }, s: if l.s > 0.0 { l.s } else { 1.0 }, ..l }); m.pick = Some(m.lays.len() - 1); self.scribbled = Some(self.time); self.asks.push(Ask::Tick);
    }

    // ---- carried about
    /// Something of it is taken into the hand. False: there was nothing to take.
    pub(super) fn lay_up(&mut self, d: Do, at: [f32; 2]) -> bool {
        let e = self.quill.easel.clone(); if e.at[2] < 1.0 { return false; } let Some(m) = self.tale_made() else { return false }; let photo = !m.photos.is_empty(); let (k, turn) = match d { Do::Take(k) => (k, false), Do::Turn => match m.pick { Some(k) => (k, true), None => return false }, _ => return false }; let Some(l) = m.lays.get_mut(k) else { return false }; *l = placed(l, photo); let was = l.clone(); m.pick = Some(k); let of = was.words();
        self.quill.easel.held = Some(Holds { k, turn, grab: at, span: None, was }); if of { let k = self.pen_to(k); if let Some(h) = &mut self.quill.easel.held { h.k = k; } } self.asks.push(Ask::Tick); true
    }
    pub(super) fn lay_to(&mut self, at: [f32; 2]) {
        let e = self.quill.easel.clone(); let Some(h) = &e.held else { return }; let c = [e.at[0] + h.was.x * e.at[2], e.at[1] + h.was.y * e.at[3]];
        if h.turn { let (a, b) = ([h.grab[0] - c[0], h.grab[1] - c[1]], [at[0] - c[0], at[1] - c[1]]); self.lay_put(&h.clone(), [0.0; 2], b[0].hypot(b[1]) / a[0].hypot(a[1]).max(8.0), b[1].atan2(b[0]) - a[1].atan2(a[0])); } else { self.lay_put(&h.clone(), [at[0] - h.grab[0], at[1] - h.grab[1]], 1.0, 0.0); }
    }
    fn lay_put(&mut self, h: &Holds, by: [f32; 2], k: f32, turn: f32) {
        let q = self.quill.easel.at; let (mut x, mut y) = (h.was.x + by[0] / q[2], h.was.y + by[1] / q[3]); let mut along = [false; 2]; if by != [0.0; 2] { if ((x - 0.5) * q[2]).abs() < 7.0 { x = 0.5; along[0] = true; } if ((y - 0.5) * q[3]).abs() < 7.0 { y = 0.5; along[1] = true; } }
        // (upright, and a quarter and half of that, hold on to it a little)
        let mut r = (h.was.r + turn.to_degrees()).rem_euclid(360.0); if r > 180.0 { r -= 360.0; } if turn != 0.0 { let n = (r / 45.0).round() * 45.0; if (r - n).abs() < if n == 0.0 { 3.5 } else { 2.0 } { r = n; } } let s = (h.was.s * k).clamp(SMALL, LARGE);
        self.quill.easel.along = along; let i = h.k; if let Some(l) = self.tale_made().and_then(|m| m.lays.get_mut(i)) { (l.x, l.y, l.s, l.r) = (x.clamp(0.02, 0.98), y.clamp(0.02, 0.98), s, r); } self.scribbled = Some(self.time); self.asks.push(Ask::Tick);
    }
    pub(super) fn lay_down(&mut self) { if self.quill.easel.held.take().is_some() { self.quill.easel.along = [false; 2]; self.asks.push(Ask::Tick); } }
    /// Two fingers on it: it goes with them, grows and turns with them.
    pub(super) fn lay_pinch(&mut self, a: [f32; 2], b: [f32; 2]) -> bool {
        let (mid, span) = ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], [b[0] - a[0], b[1] - a[1]]); let e = self.quill.easel.clone(); let Some(m) = self.tale_made() else { return false };
        if e.held.as_ref().is_none_or(|h| h.span.is_none()) {
            // (the one between the fingers, or under one of them; else the one that was pressed last; else the only one)
            if !within(e.at, mid) { return false; } let under = |p: [f32; 2]| e.lies.iter().rposition(|(c, h, r)| { let (s, n) = (-r).sin_cos(); let d = [p[0] - c[0], p[1] - c[1]]; h[0] > 0.0 && (d[0] * n - d[1] * s).abs() < h[0].max(24.0) && (d[0] * s + d[1] * n).abs() < h[1].max(24.0) }); let shown: Vec<usize> = (0..e.lies.len()).filter(|k| e.lies[*k].1[0] > 0.0).collect();
            let Some(k) = under(mid).or(under(a)).or(under(b)).or(m.pick).or(if shown.len() == 1 { Some(shown[0]) } else { None }) else { return false }; if !self.lay_up(Do::Take(k), mid) { return false; } if let Some(h) = &mut self.quill.easel.held { h.span = Some(span); } if let Some(p) = &mut self.press { p.mode = Drag::Lay; p.moved = true; }
        }
        let Some(h) = self.quill.easel.held.clone() else { return false }; let s = h.span.unwrap_or(span); self.lay_put(&h, [mid[0] - h.grab[0], mid[1] - h.grab[1]], span[0].hypot(span[1]) / s[0].hypot(s[1]).max(1.0), span[1].atan2(span[0]) - s[1].atan2(s[0])); true
    }
    #[cfg(test)] pub(super) fn easel_at(&self) -> ([f32; 4], Vec<[f32; 2]>) { (self.quill.easel.at, self.quill.easel.lies.iter().map(|l| l.0).collect()) }

    // ---- what is chosen for it (pick.rs)
    pub(super) fn picked_for_tale(&mut self, p: Picked) {
        self.lay_on(match p { Picked::Emoji(e) => Lay { emoji: e, ..Lay::default() }, Picked::Gif(g) => Lay { gif: g.url, still: g.still, shape: if g.w > 0 && g.h > 0 { g.w as f32 / g.h as f32 } else { 1.0 }, ..Lay::default() } });
    }
    /// All of them, those of your year first: in the window things are chosen from.
    pub(super) fn tale_things(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let year = self.house.rooms[0].era.as_ref().map_or(String::new(), |e| e.id.clone()); let all = warren_page::stickers(); let mut v: Vec<usize> = (0..all.len()).filter(|k| put_first(all[*k].id).is_some()).collect(); v.sort_by_key(|k| !all[*k].of.contains(&year.as_str()));
        let cols = ((w - 20.0) / 84.0).floor().clamp(3.0, 9.0); let z = ((w - 20.0) / cols).floor(); let long = (v.len() as f32 / cols).ceil() * z + 16.0; self.hot(pen, [x, y, w, h], Act::Pane(Pane::Picks(super::pick::Tab::Things))); let slid = self.roll(Pane::Picks(super::pick::Tab::Things), long - h); let clip = held(pen, [x, y, w, h]);
        for (n, k) in v.into_iter().enumerate() { let s = &all[k]; let (c, l) = (n as f32 % cols, (n as f32 / cols).floor()); let r = [x + 10.0 + c * z, y + 8.0 + l * z - slid, z, z]; if r[1] > y + h || r[1] + z < y { continue; } self.glow(pen, r, 14.0); self.hot(pen, r, Act::Lay(Do::Stick(k))); let f = ((z - 20.0) / s.w).min((z - 20.0) / s.h); let (tw, th) = (s.w * f, s.h * f); let p = self.pic(s.art); let n = stuck::strip(s.art).0; pen.art([r[0] + (z - tw) / 2.0, r[1] + (z - th) / 2.0, tw, th], p, Some([0.0, 0.0, 1.0, 1.0 / n as f32]), 0.0, Fix::default(), None, None); } pen.clip = clip;
    }

    // ---- for whoever hears it
    pub(super) fn lay_said(&self, d: Do) -> Option<String> {
        Some(match d {
            Do::Here => self.tr("พื้นที่ว่างบนสตอรี่").into(), Do::Off => self.tr("เอาออก").into(), Do::Plate => self.tr("พื้นหลังคำ").into(), Do::Under => self.tr("สลับหน้าหลัง").into(), Do::Turn => self.tr("ลากเพื่อย่อ ขยาย หรือหมุน").into(),
            Do::Stick(k) => format!("{} {}", self.tr("สติกเกอร์"), self.tr(dress::named_sticker(warren_page::stickers().get(k)?.id))),
            Do::Take(k) => { let Some(Over::Make(m)) = &self.over else { return None }; let all = self.lays_now(m); let l = all.get(k)?; if !l.emoji.is_empty() { l.emoji.clone() } else if !l.gif.is_empty() { sticker_at(&l.gif).map_or("GIF".into(), |s| format!("{} {}", self.tr("สติกเกอร์"), self.tr(dress::named_sticker(s.id)))) } else { words::plain(&l.text) } }
        })
    }
    pub(super) fn lay_chosen(&self, d: Do) -> bool { let Some(Over::Make(m)) = &self.over else { return false }; match d { Do::Take(k) => m.pick == Some(k), _ => false } }
    /// A story as something that can be made anew: its words back in the field, the rest where it lay.
    pub(super) fn story_half(&self, s: &Story) -> Half {
        let mut lays: Vec<Lay> = self.lays_on(s).into_iter().map(|l| if l.words() { let (hand, text) = words::undone(&l.text); Lay { text, hand, ..l } } else { l }).collect(); let pen = match lays.iter().position(Lay::words) { Some(k) => k, None => { lays.push(Lay::default()); lays.len() - 1 } }; let l = &mut lays[pen]; let (text, hand) = (std::mem::take(&mut l.text), std::mem::take(&mut l.hand));
        Half { photos: s.photo.clone().into_iter().collect(), text, hand, look: s.look, lays, pen, ..Half::default() }
    }
}
pub(super) fn within(q: [f32; 4], p: [f32; 2]) -> bool { p[0] >= q[0] && p[1] >= q[1] && p[0] <= q[0] + q[2] && p[1] <= q[1] + q[3] }
/// The picture a GIF begins with. GIPHY has one beside every film of its own.
fn first_of(l: &Lay) -> String {
    let small = |u: &str| if u.starts_with("/media/") { net::media(u, 480, None) } else { u.to_string() }; if !l.still.is_empty() { return small(&l.still); } let (path, more) = l.gif.split_once('?').map_or((l.gif.as_str(), ""), |p| p); if let Some(p) = path.strip_suffix("/giphy.mp4") { return format!("{p}/giphy_s.gif{}{more}", if more.is_empty() { "" } else { "?" }); } small(&l.gif)
}
/// What the website stands words on when there is no photo: a colour, or "linear-gradient(160deg, #a, #b 40%, #c)". Which way it goes, and its colours.
pub(super) fn wash(t: &str) -> Option<([f32; 2], Vec<[f32; 3]>)> {
    if t.is_empty() { return None; } let cs: Vec<[f32; 3]> = t.match_indices('#').filter_map(|(k, _)| { let n = t[k + 1..].bytes().take_while(u8::is_ascii_hexdigit).count(); let c = colour(&t[k..k + 1 + n])?; Some([c[0], c[1], c[2]]) }).collect(); if cs.is_empty() { return None; }
    let deg = t.split_once("deg").and_then(|(a, _)| a.rsplit(['(', ' ']).next()?.parse::<f32>().ok()).unwrap_or(180.0).to_radians(); Some(([deg.sin(), -deg.cos()], cs))
}
