//! Turns "a sheet of glass here, this word in gold there" into numbers for the painter, and keeps what it has already drawn.
use crate::{page::{NEON, Stuff}, shape::{self, Form}, text::{self, Look, Type}};
use std::collections::{HashMap, HashSet};
use warren_page::Way;

/// One thing to paint: see `piece` in paint/src/painter.wgsl for what each number means.
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Quad { pub a: [f32; 4], pub b: [f32; 4], pub tint: [f32; 4], pub m: [f32; 4], pub rect: [f32; 4], pub clip: [f32; 4] }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pic { None, Photo(u32), Still(u32), Poster(u32), Board(u32) }

#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub quad: Quad, pub pic: Pic }

#[derive(Debug, PartialEq)]
/// One room as it is right now: where on the window it is, its footage, its things.
pub struct Scene { pub film: u32, pub at: [f32; 2], pub size: [f32; 2], pub grade: [f32; 4], pub focus: f32, pub cut: Option<[f32; 4]>, pub items: Vec<Item> }

/// `early`: nothing on the window has it yet (app/early.rs).
pub enum Put { Ink { x: u32, y: u32, w: u32, h: u32, px: Vec<u8>, early: bool }, Form { x: u32, y: u32, w: u32, h: u32, px: Vec<u16>, early: bool } }
impl Put { pub fn early(&self) -> bool { let (Put::Ink { early, .. } | Put::Form { early, .. }) = self; *early } }
pub const INK: u32 = 4096;
pub const FORM: u32 = 2048;

#[derive(Default)]
struct Sheet { shelves: Vec<[u32; 3]>, top: u32 }
impl Sheet {
    fn place(&mut self, size: u32, w: u32, h: u32) -> Option<[u32; 2]> {
        let (w, h) = (w + 2, h + 2);
        if let Some(s) = self.shelves.iter_mut().filter(|s| s[1] >= h && s[1] <= h + h / 2 + 8 && s[2] + w <= size).min_by_key(|s| s[1]) { s[2] += w; return Some([s[2] - w + 1, s[0] + 1]); }
        if self.top + h > size || w > size { return None; }
        self.shelves.push([self.top, h, w]);
        self.top += h;
        Some([1, self.top - h + 1])
    }
}

#[derive(Clone, Copy)]
struct Drawn { rect: [f32; 4], w: f32, h: f32, base: f32, dx: f32, dy: f32, bw: f32, bh: f32, /// where in `Kit::marks` its emoji are
    marks: (usize, usize) }
#[derive(Clone, Copy)]
pub struct Shape { rect: [f32; 4], shade: [f32; 4], half: [f32; 2], ink: [f32; 2] }

#[derive(Default)]
pub struct Kit { pub ty: Type, pub px: f32, ink: Sheet, forms: Sheet, words: HashMap<String, Drawn>, shapes: HashMap<String, Shape>, marks: Vec<(u32, [f32; 3])>, /// every emoji seen so far: `Pic::Photo(EMOJI + n)`
    pub emoji: Vec<String>, seen: HashMap<String, u32>, /// those that were thrown away to make room, and of them the ones that are drawn again
    gone: HashSet<u32>, again: Vec<u32>, pub puts: Vec<Put>, pub full: bool, /// how many times everything was thrown away: what was drawn before the last one cannot be shown again
    pub turn: u32, /// what is written, and where, while somebody wants to hear it (app/spoken.rs)
    pub heard: Option<Vec<([f32; 4], String)>>, /// letters came that were on their way (`came`); names whose letters are not here yet, and how often they were asked for; those that were made without them
    /// how much may still be made in this frame, where it is made before anybody needs it: all of it when nothing is said. Something had to wait; names with a body are made too
    pub few: Option<u32>, pub short: bool, pub bodies: bool,
    news: bool, late: HashMap<String, u32>, poor: HashSet<String> }
/// A pane one sees through (`Pen::frost`), and the footage of a scene that has some: whatever was painted before it (paint/src/lib.rs). The numbers under it are for a second one.
pub const FROST: f32 = 19.0;
pub const BEHIND: u32 = u32::MAX - 1;
/// Nothing at all: what is painted on it is a picture one sees through where nothing is painted.
pub const GLASS: u32 = u32::MAX - 64;
/// Is this footage no footage: nothing that moves by itself?
pub fn stands(film: u32) -> bool { film >= u32::MAX - 64 }
/// Photos from this number up are emoji.
pub const EMOJI: u32 = 1 << 24;
/// And from these up they are a world's first picture (`Pic::Poster`), and the same one to stand behind a page until its film runs. A shell loads them like any other: "scene/tokyo-rain".
pub const POSTER: u32 = 1 << 25;
pub const STAGE: u32 = 1 << 26;

impl Kit {
    pub fn new(px: f32) -> Kit { Kit { px, ..Kit::default() } }
    /// Everything drawn so far is thrown away: the display changed, or a sheet ran out.
    pub fn clear(&mut self) {
        self.ink = Sheet::default(); self.words.clear(); self.marks.clear(); self.full = false; self.turn += 1;
        // a name that has a body has it from its own letters: others that came change nothing about it, and it is dear to make
        if std::mem::take(&mut self.news) { for k in self.poor.drain() { self.shapes.remove(&k); } self.puts.retain(|p| matches!(p, Put::Form { .. })); return; }
        self.forms = Sheet::default(); self.shapes.clear(); self.poor.clear(); self.puts.clear();
    }
    /// Is there enough of the sheet left to fill some of it before somebody needs it?
    pub fn roomy(&self) -> bool { self.ink.top < INK / 2 }
    /// Letters came: what is written is written anew, with them.
    pub fn came(&mut self) { self.news = self.news || !self.full; self.full = true; self.late.clear(); }

    fn ink(&mut self, w: usize, h: usize, px: Vec<u8>) -> [f32; 4] {
        let Some([x, y]) = self.ink.place(INK, w as u32, h as u32) else { self.full = true; return [0.0; 4] };
        self.puts.push(Put::Ink { x: x - 1, y: y - 1, w: w as u32 + 2, h: h as u32 + 2, px: framed(&px, w, h, 1), early: self.few.is_some() });
        [x, y, w as u32, h as u32].map(|v| v as f32 / INK as f32)
    }
    fn form(&mut self, f: Form) -> [f32; 4] {
        let Some([x, y]) = self.forms.place(FORM, f.w as u32, f.h as u32) else { self.full = true; return [0.0; 4] };
        let r = [x, y, f.w as u32, f.h as u32].map(|v| v as f32 / FORM as f32);
        self.puts.push(Put::Form { x: x - 1, y: y - 1, w: f.w as u32 + 2, h: f.h as u32 + 2, px: framed(&f.px, f.w, f.h, 4), early: self.few.is_some() });
        r
    }
    /// The number an emoji has among the pictures, whether it is here or on its way.
    fn emoji_no(&mut self, e: &str) -> u32 { if let Some(n) = self.seen.get(e) { return *n; } let n = EMOJI + self.emoji.len() as u32; self.emoji.push(e.into()); self.seen.insert(e.into(), n); n }
    /// It was thrown away: it is asked for when it is drawn the next time.
    pub fn lost_emoji(&mut self, n: u32) { self.gone.insert(n); }
    /// Those that have to be handed over once more: (number, which).
    pub fn emoji_again(&mut self) -> Vec<(u32, String)> { let e = &self.emoji; std::mem::take(&mut self.again).into_iter().filter_map(|n| Some((n, e.get((n - EMOJI) as usize)?.clone()))).collect() }
    fn wanted(&mut self, n: u32) { if !self.gone.is_empty() && self.gone.remove(&n) { self.again.push(n); } }
    fn words(&mut self, t: &str, face: Option<&str>, look: Look, px: f32) -> Drawn {
        let key = format!("{t}\u{1}{face:?}{look:?}{px}");
        if let Some(d) = self.words.get(&key) { return *d; }
        if self.few == Some(0) { self.short = true; return Drawn { rect: [0.0; 4], w: 0.0, h: 0.0, base: 0.0, dx: 0.0, dy: 0.0, bw: 0.0, bh: 0.0, marks: (0, 0) }; }
        let had = self.ty.made; let b = self.ty.draw(t, face, look, px); if let Some(n) = &mut self.few { *n = n.saturating_sub(self.ty.made.wrapping_sub(had)); }
        let rect = self.ink(b.px_w, b.px_h, b.a);
        let from = self.marks.len();
        for (e, at) in b.marks { let n = self.emoji_no(&e); self.marks.push((n, at)); }
        let d = Drawn { rect, w: b.w, h: b.h, base: b.base, dx: b.pad as f32, dy: b.pad as f32, bw: b.px_w as f32, bh: b.px_h as f32, marks: (from, self.marks.len()) };
        self.words.insert(key, d);
        d
    }
    /// A word `w` points wide in some material. Baked once at the size it is shown, then only placed.
    fn shape(&mut self, t: Option<&str>, face: &str, of: Stuff, w: f32) -> Shape {
        let px = self.px;
        let key = format!("{t:?}\u{1}{face}{of:?}{}@{px}", w.round());
        if let Some(s) = self.shapes.get(&key) { return *s; }
        // one of these is all that is made in its frame
        if let Some(n) = self.few { if n < 60 || !self.bodies { self.short |= self.bodies; let half = [w / 2.0, w * 0.2]; return Shape { rect: [0.0; 4], shade: [0.0; 4], half, ink: half }; } self.few = Some(0); }
        // on the web its letters may still be on their way: then its place is kept, for a moment, and it is not made twice
        if t.is_some_and(|t| !self.ty.whole(t, face)) { let n = self.late.entry(key.clone()).or_default(); *n += 1; if *n < 240 { let half = [w / 2.0, w * 0.2]; return Shape { rect: [0.0; 4], shade: [0.0; 4], half, ink: half }; } self.poor.insert(key.clone()); }
        let mask = |ty: &mut Type, k: f32, tube: f32| match t { Some(t) => ty.mask(t, Some(face), w * k, tube), None => text::disc(w * k) };
        let pts = |v: usize, k: f32| v as f32 / k / 2.0;
        let s = match of {
            Stuff::Neon => {
                let k = px.min(2.0);
                let thin = matches!(face, "greatvibes" | "monoton" | "marker");
                let m = if t.is_none() { ring(w * k) } else { mask(&mut self.ty, k, if thin { 0.0 } else { 0.05 }) };
                let soft = if t.is_none() { [1.6, 5.0, 10.0] } else { [2.2, 9.0, 32.0] };
                let ink = [pts(m.w, k), pts(m.h, k)];
                let (f, pad) = shape::halo(&m, soft.map(|s| s * k));
                Shape { half: [ink[0] + pad as f32 / k, ink[1] + pad as f32 / k], ink, rect: self.form(f), shade: [0.0; 4] }
            }
            Stuff::Foil => {
                let k = px.min(2.5);
                let m = if t.is_none() { text::disc(w * k * 0.72) } else { mask(&mut self.ty, k, 0.0) };
                let ink = [pts(m.w, k), pts(m.h, k)];
                let (f, s, pad) = shape::sticker(&m, 6.0, k);
                Shape { half: [ink[0] + pad as f32 / k, ink[1] + pad as f32 / k], ink, rect: self.form(f), shade: self.form(s) }
            }
            _ => {
                // (where a point is two pixels or more, those are fine enough to feel for its edges)
                let twice = px < 2.0;
                let m = mask(&mut self.ty, if twice { px * 2.0 } else { px }, 0.0);
                let f = shape::solid(&m, 0.58, twice);
                let half = [pts(f.w, px), pts(f.h, px)];
                let k = 1.0;
                let (sh, _) = shape::halo(&mask(&mut self.ty, k, 0.0), [2.0, 7.0, 18.0]);
                Shape { half, ink: half, rect: self.form(f), shade: self.form(sh) }
            }
        };
        self.shapes.insert(key, s);
        s
    }
}

/// The same pixels with one blank one all round. It goes up with them, so what a sheet held before never shows at an edge.
fn framed<T: Copy + Default>(px: &[T], w: usize, h: usize, n: usize) -> Vec<T> {
    let row = (w + 2) * n;
    let mut o = vec![T::default(); row * (h + 2)];
    for y in 0..h { o[(y + 1) * row + n..][..w * n].copy_from_slice(&px[y * w * n..][..w * n]); }
    o
}

fn ring(px: f32) -> shape::Mask {
    let d = text::disc(px * 0.8);
    let c = d.w as f32 / 2.0;
    let r = px * 0.4;
    shape::Mask { w: d.w, h: d.h, a: (0..d.w * d.h).map(|i| (px * 0.045 + 0.5 - (((i % d.w) as f32 + 0.5 - c).hypot((i / d.w) as f32 + 0.5 - c) - r + px * 0.05).abs()).clamp(0.0, 1.0)).collect() }
}

pub const NOCLIP: [f32; 4] = [-1e5, -1e5, 1e5, 1e5];
#[derive(Clone, Copy)]
pub struct Glass { pub r: f32, pub frost: f32, pub rim: f32, pub water: f32, pub tint: [f32; 3], pub dark: f32, pub shadow: f32 }
impl Default for Glass { fn default() -> Self { Glass { r: 22.0, frost: 3.2, rim: 13.0, water: 0.0, tint: [0.04, 0.04, 0.06], dark: 0.3, shadow: 1.0 } } }

/// How a photo was treated before it went on the page.
#[derive(Clone, Copy, Debug)]
pub struct Fix { pub sat: f32, pub con: f32, pub bri: f32, pub tint: [f32; 4] }
impl Default for Fix { fn default() -> Self { Fix { sat: 1.0, con: 1.0, bri: 1.0, tint: [1.0; 4] } } }
/// Turned by `2` radians about a point (`0`, `1`).
pub type Spin = Option<[f32; 3]>;
fn spun(c: [f32; 2], s: Spin) -> ([f32; 2], f32) { match s { None => (c, 0.0), Some([x, y, r]) => { let (d, k, n) = ([c[0] - x, c[1] - y], r.cos(), r.sin()); ([x + d[0] * k - d[1] * n, y + d[0] * n + d[1] * k], r) } } }

/// What letters are filled with: a colour, three of them from side to side, or every colour there is, once in `1 / step` points.
#[derive(Clone, Copy, Debug)]
pub enum Paint { Flat([f32; 4]), Ramp([[f32; 3]; 3], f32), Hue { from: f32, step: f32, a: f32 } }

/// Draws into one room. `op` fades everything after it, `clip` cuts it (softly, top and bottom).
pub struct Pen<'a> { pub kit: &'a mut Kit, pub items: Vec<Item>, pub op: f32, pub clip: [f32; 4], pub ratio: &'a dyn Fn(Pic) -> f32, /// has it arrived?
    pub here: &'a dyn Fn(Pic) -> bool }

impl Pen<'_> {
    fn put(&mut self, kind: f32, c: [f32; 2], rot: f32, half: [f32; 2], r: f32, tint: [f32; 4], m: [f32; 4], rect: [f32; 4], pic: Pic) {
        if self.op <= 0.003 || c[1] - half[1] - 80.0 > self.clip[3] || c[1] + half[1] + 80.0 < self.clip[1] { return; }
        self.items.push(Item { quad: Quad { a: [kind, c[0], c[1], rot], b: [half[0], half[1], r, self.op], tint, m, rect, clip: self.clip }, pic });
    }
    /// Everything drawn since `from` goes this way: larger, turned, somewhere else. Straight edges stay on whole pixels when
    /// `whole`. What was meant to be larger is drawn with `kit.px` that much higher first, so its letters are as sharp as any.
    pub fn carry(&mut self, from: usize, told: usize, way: &Way, whole: bool, px: f32, see: [f32; 4]) {
        let snap = |v: f32| (v * px).round() / px; let k = way.s; let way = if whole && way.r == 0.0 { Way { t: way.t.map(snap), ..*way } } else { *way };
        for q in self.items[from..].iter_mut().map(|i| &mut i.quad) {
            let c = way.at([q.a[1], q.a[2]]); (q.a[1], q.a[2], q.a[3]) = (c[0], c[1], q.a[3] + way.r); q.b[0] *= k; q.b[1] *= k; q.b[2] *= k;
            match q.a[0] as i32 { 11 => q.m[0] = if whole && q.m[0] > 0.0 { snap(q.m[0] * k).max(1.0 / px) } else { q.m[0] * k }, 12 => q.rect = q.rect.map(|v| v * k), 15 => q.m = q.m.map(|v| v * k), _ => {} }
            // letters keep their size, dot for dot
            if whole && q.a[3] == 0.0 && matches!(q.a[0] as i32, 15 | 16) { for (c, h) in [(1, 0), (2, 1)] { q.a[c] = snap(q.a[c] - q.b[h]) + q.b[h]; } }
            if whole && q.a[3] == 0.0 && k != 1.0 && matches!(q.a[0] as i32, 11 | 12 | 14) { for (c, h) in [(1, 0), (2, 1)] { let (lo, hi) = (snap(q.a[c] - q.b[h]), snap(q.a[c] + q.b[h])); let hi = hi.max(lo + 1.0 / px); (q.a[c], q.b[h]) = ((lo + hi) / 2.0, (hi - lo) / 2.0); } }
            // what it was cut by is a box that stands straight: the one round the turned one
            let e = [[0, 1], [2, 1], [0, 3], [2, 3]].map(|[x, y]| way.at([q.clip[x], q.clip[y]])); let side = |n: usize, f: fn(f32, f32) -> f32| e.iter().map(|p| p[n]).reduce(f).unwrap_or(0.0); let cut = [side(0, f32::min), side(1, f32::min), side(0, f32::max), side(1, f32::max)]; let cut = if whole { cut.map(snap) } else { cut };
            q.clip = [see[0].max(cut[0]), see[1].max(cut[1]), see[2].min(cut[2]), see[3].min(cut[3])];
        }
        // whoever listens finds the words where they went, and not at all when that is out of sight
        if let Some(all) = &mut self.kit.heard && told < all.len() {
            let new: Vec<_> = all.drain(told..).filter_map(|([x, y, w, h], t)| { let c = way.at([x + w / 2.0, y + h / 2.0]); let (s, n) = (way.r.sin().abs(), way.r.cos().abs()); let (w, h) = ((w * n + h * s) * k, (w * s + h * n) * k); (c[0] > see[0] && c[0] < see[2] && c[1] > see[1] && c[1] < see[3]).then_some(([c[0] - w / 2.0, c[1] - h / 2.0, w, h], t)) }).collect(); all.extend(new);
        }
    }
    /// How much has been written for whoever listens (`carry` takes it along from here).
    pub fn told(&self) -> usize { self.kit.heard.as_ref().map_or(usize::MAX, Vec::len) }
    pub fn room(&mut self, w: f32, h: f32) { self.put(0.0, [w / 2.0, h / 2.0], 0.0, [w / 2.0, h / 2.0], 0.0, [0.0; 4], [0.0; 4], [0.0; 4], Pic::None) }
    pub fn glass(&mut self, x: f32, y: f32, w: f32, h: f32, g: Glass) { self.slab([x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0], 0.0, g) }
    pub fn slab(&mut self, c: [f32; 2], half: [f32; 2], rot: f32, g: Glass) {
        self.put(1.0, c, rot, half, g.r.min(half[0]).min(half[1]), [g.tint[0], g.tint[1], g.tint[2], g.dark], [g.frost, g.rim, g.water, g.shadow], [0.0; 4], Pic::None)
    }
    // ---- the flat things old pages were built from: no light falls on them (kinds 11 to 17, cut hard at the clip)
    /// `ring` > 0 paints only a border that wide; `sq` names the corners left square (1 top left, then clockwise 2, 4, 8).
    pub fn flat(&mut self, [x, y, w, h]: [f32; 4], c: [f32; 4], r: f32, sq: u32, ring: f32, spin: Spin) { let (m, a) = spun([x + w / 2.0, y + h / 2.0], spin); self.put(11.0, m, a, [w / 2.0, h / 2.0], r, c, [ring, sq as f32, 0.0, 0.0], [0.0; 4], Pic::None) }
    /// What lies there now: the last thing painted over that point that nothing shows through, when it is of one colour or of a few that run into each other.
    pub fn lies(&self, p: [f32; 2]) -> Option<[f32; 3]> {
        let q = self.items.iter().rev().map(|i| &i.quad).find(|q| matches!(q.a[0] as i32, 11 | 12 | 13 | 14) && (p[0] - q.a[1]).abs() < q.b[0] && (p[1] - q.a[2]).abs() < q.b[1] && match q.a[0] as i32 { 11 => q.m[0] == 0.0 && q.m[2] == 0.0 && q.tint[3] > 0.97, _ => true })?;
        match q.a[0] as i32 { 11 => Some([q.tint[0], q.tint[1], q.tint[2]]), 14 => { let one = |v: f32| { let v = v as u32; [v >> 16 & 255, v >> 8 & 255, v & 255].map(|b| b as f32 / 255.0) }; let all = q.rect.map(one); Some([0, 1, 2].map(|i| all.iter().map(|c| c[i]).sum::<f32>() / 4.0)) } _ => None }
    }
    /// A pane one sees through as through ground glass: `c` is its colour, and how much of that there is (1: nothing shows through). Only in a scene that stands on `BEHIND`.
    pub fn frost(&mut self, [x, y, w, h]: [f32; 4], c: [f32; 4], vivid: f32, r: f32, sq: u32) { self.put(FROST, [x + w / 2.0, y + h / 2.0], 0.0, [w / 2.0, h / 2.0], r, c, [vivid, sq as f32, 0.0, 0.0], [0.0; 4], Pic::None) }
    /// A soft shadow of that box: it reaches `far` out of it, and as much again into it.
    pub fn soft(&mut self, [x, y, w, h]: [f32; 4], a: f32, r: f32, far: f32) { self.put(11.0, [x + w / 2.0, y + h / 2.0], 0.0, [w / 2.0 + far, h / 2.0 + far], r + far, [0.0, 0.0, 0.0, a], [0.0, 0.0, far * 2.0, 0.0], [0.0; 4], Pic::None) }
    /// The same in any colour: a shadow, or light that comes out from under something.
    pub fn glow(&mut self, [x, y, w, h]: [f32; 4], c: [f32; 4], r: f32, far: f32) { self.put(11.0, [x + w / 2.0, y + h / 2.0], 0.0, [w / 2.0 + far, h / 2.0 + far], r + far, c, [0.0, 0.0, far * 2.0, 0.0], [0.0; 4], Pic::None) }
    /// Four colours along `d`, each at its place.
    pub fn ramp(&mut self, at: [f32; 4], cs: [[f32; 3]; 4], ps: [f32; 4], d: [f32; 2], r: f32, spin: Spin) { self.ramp_in(at, cs, ps, d, r, 0, spin) }
    /// The same with some corners left square, as in `flat`.
    #[allow(clippy::too_many_arguments)]
    pub fn ramp_in(&mut self, [x, y, w, h]: [f32; 4], cs: [[f32; 3]; 4], ps: [f32; 4], d: [f32; 2], r: f32, sq: u32, spin: Spin) {
        let one = |c: [f32; 3]| { let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round()); b[0] * 65536.0 + b[1] * 256.0 + b[2] };
        let (m, a) = spun([x + w / 2.0, y + h / 2.0], spin); self.put(14.0, m, a, [w / 2.0, h / 2.0], r, [d[0], d[1], sq as f32, 1.0], ps, cs.map(one), Pic::None)
    }
    /// One colour thinning out along `d`: as strong as `a[0]` until `at[0]` of the way, `a[1]` from `at[1]` on.
    pub fn fade(&mut self, [x, y, w, h]: [f32; 4], c: [f32; 3], a: [f32; 2], at: [f32; 2], d: [f32; 2], r: f32) { self.put(18.0, [x + w / 2.0, y + h / 2.0], 0.0, [w / 2.0, h / 2.0], r, [c[0], c[1], c[2], 1.0], [d[0], d[1], 0.0, 0.0], [a[0], a[1], at[0], at[1]], Pic::None) }
    /// A picture repeated: `z` is its size, then where the first one starts.
    pub fn tile(&mut self, at: [f32; 4], pic: Pic, z: [f32; 4], r: f32, flip: bool, hue: f32, spin: Spin) { self.reel(at, pic, z, r, flip, hue, spin, [1.0, 0.0]) }
    /// One made for smooth pages: larger than it is, it is drawn out softly instead of pixel for pixel.
    pub fn sheet(&mut self, [x, y, w, h]: [f32; 4], pic: Pic, z: [f32; 4], r: f32, hue: f32, spin: Spin) { let (m, a) = spun([x + w / 2.0, y + h / 2.0], spin); self.put(12.0, m, a, [w / 2.0, h / 2.0], r, [1.0; 4], [2.0, hue, 1.0, 0.0], z, pic) }
    /// The same from a strip of `reel[0]` pictures one under the other, showing number `reel[1]`.
    #[allow(clippy::too_many_arguments)]
    pub fn reel(&mut self, [x, y, w, h]: [f32; 4], pic: Pic, z: [f32; 4], r: f32, flip: bool, hue: f32, spin: Spin, reel: [f32; 2]) { let (m, a) = spun([x + w / 2.0, y + h / 2.0], spin); self.put(12.0, m, a, [w / 2.0, h / 2.0], r, [1.0; 4], [f32::from(flip), hue, reel[0], reel[1]], z, pic) }
    /// A picture as it is; `flood` fills its outline with one colour instead (a white edge, a shadow).
    pub fn art(&mut self, [x, y, w, h]: [f32; 4], pic: Pic, uv: Option<[f32; 4]>, r: f32, f: Fix, flood: Option<[f32; 4]>, spin: Spin) {
        let uv = uv.unwrap_or_else(|| self.crop(pic, w / 2.0, h / 2.0));
        let (m, a) = spun([x + w / 2.0, y + h / 2.0], spin); self.put(13.0, m, a, [w / 2.0, h / 2.0], r, flood.unwrap_or(f.tint), [f.sat, f.con, f.bri, f32::from(flood.is_some())], uv, pic)
    }
    /// Words standing on the line `y`. `cloth` fills the letters with a picture: its size, and where in the room the first one starts. Gives back how wide and high they are.
    pub fn line(&mut self, x: f32, y: f32, t: &str, face: &str, look: Look, c: [f32; 4], by: [f32; 2], cloth: Option<(Pic, [f32; 4])>, spin: Spin) -> [f32; 2] {
        if t.is_empty() { return [0.0; 2]; }
        let px = self.kit.px; let d = self.kit.words(t, Some(face), look, px);
        let (ox, oy) = ((x * px).round() - d.dx + by[0] * px, ((y - d.base) * px).round() - d.dy + by[1] * px);
        let (m, a) = spun([(ox + d.bw / 2.0) / px, (oy + d.bh / 2.0) / px], spin); let half = [d.bw / 2.0 / px, d.bh / 2.0 / px];
        match cloth { Some((p, z)) => self.put(15.0, m, a, half, 0.0, [1.0; 4], [z[0], z[1], z[2] - ox / px, z[3] - oy / px], d.rect, p), None => self.put(16.0, m, a, half, 0.0, c, [0.0; 4], d.rect, Pic::None) }
        self.emoji((ox + d.dx) / px, (oy + d.dy) / px, d, c, spin); self.hear([x, y - d.base, d.w, d.h], t);
        [d.w, d.h]
    }
    /// Words on the line `y` in some paint, moved `by` a little: what the ways people write are made of (words.rs). Nobody hears them from here.
    #[allow(clippy::too_many_arguments)]
    pub fn ink(&mut self, [x, y]: [f32; 2], t: &str, face: Option<&str>, look: Look, paint: Paint, by: [f32; 2], spin: Spin) {
        if t.trim().is_empty() || self.op <= 0.003 || y + look.size * 2.0 < self.clip[1] || y - look.size * 3.0 > self.clip[3] { return; } let px = self.kit.px; let d = self.kit.words(t, face, look, px);
        let (ox, oy) = ((x * px).round() - d.dx + (by[0] * px).round(), ((y - d.base) * px).round() - d.dy + (by[1] * px).round()); let (m, r) = spun([(ox + d.bw / 2.0) / px, (oy + d.bh / 2.0) / px], spin); let one = |c: [f32; 3]| { let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round()); b[0] * 65536.0 + b[1] * 256.0 + b[2] };
        let (c, how) = match paint { Paint::Flat(c) => (c, [0.0; 4]), Paint::Ramp([a, b, c], k) => ([1.0, 1.0, 1.0, k], [one(a), one(b), one(c), 1.0]), Paint::Hue { from, step, a } => ([1.0, 1.0, 1.0, a], [from, step, 0.0, 2.0]) };
        self.put(16.0, m, r, [d.bw / 2.0 / px, d.bh / 2.0 / px], 0.0, c, how, d.rect, Pic::None); if look.fat == 0.0 && look.soft == 0.0 { self.emoji((ox + d.dx) / px, (oy + d.dy) / px, d, c, spin); }
    }
    /// Where the first line of these words stands, from the top of their box.
    pub fn base(&mut self, t: &str, face: &str, look: Look) -> f32 { let px = self.kit.px; self.kit.words(t, Some(face), look, px).base }
    /// A finished board, put on the window: dot for dot when `sharp`.
    pub fn board(&mut self, at: [f32; 4], pic: Pic, sharp: bool) { self.put(17.0, [at[0] + at[2] / 2.0, at[1] + at[3] / 2.0], 0.0, [at[2] / 2.0, at[3] / 2.0], 0.0, [1.0; 4], [f32::from(sharp), 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 1.0], pic) }

    /// Crops a picture to the box. Of one that is higher the top stays: that is where somebody has their head, and /@name does the same.
    pub fn crop(&self, pic: Pic, w: f32, h: f32) -> [f32; 4] {
        let (have, want) = ((self.ratio)(pic).max(0.01), w / h);
        if have > want { let k = want / have; [(1.0 - k) * 0.5, 0.0, k, 1.0] } else { let k = have / want; [0.0, 0.0, 1.0, k] }
    }
    pub fn print(&mut self, c: [f32; 2], half: [f32; 2], rot: f32, pic: Pic, of: Stuff) {
        let u = half[0] / 113.0;
        let (edge, foot) = (9.0 * u, 30.0 * u);
        let rect = self.crop(pic, half[0] - edge, half[1] - (edge + foot) / 2.0);
        let metal = match of { Stuff::Chrome => 1.0, Stuff::Gold => 2.0, _ => 0.0 };
        self.put(2.0, c, rot, half, 0.0, [1.0; 4], [edge, foot, half[0] * 2.0 * self.kit.px, metal], rect, pic);
    }
    pub fn pic(&mut self, c: [f32; 2], half: [f32; 2], rot: f32, r: f32, pic: Pic, rim: f32, dim: f32, shadow: f32) {
        let rect = self.crop(pic, half[0], half[1]);
        self.put(8.0, c, rot, half, r.min(half[0]).min(half[1]), [1.0; 4], [dim, rim, half[0] * 2.0 * self.kit.px, shadow], rect, pic);
    }
    pub fn veil(&mut self, x: f32, y: f32, w: f32, h: f32, dark: f32, fade: f32) { self.put(9.0, [x + w / 2.0, y + h / 2.0], 0.0, [w / 2.0, h / 2.0], 0.0, [0.0, 0.0, 0.0, dark], [fade, 0.0, 0.0, 0.0], [0.0; 4], Pic::None) }
    pub fn dot(&mut self, c: [f32; 2], r: f32, colour: [f32; 3], a: f32) { self.put(9.0, c, 0.0, [r, r], r, [colour[0], colour[1], colour[2], a], [0.0; 4], [0.0; 4], Pic::None) }

    fn emoji(&mut self, x: f32, y: f32, d: Drawn, [r, g, b, a]: [f32; 4], spin: Spin) {
        for k in d.marks.0..d.marks.1 { let (n, [mx, my, s]) = self.kit.marks[k]; self.kit.wanted(n); let tint = if self.kit.emoji[(n - EMOJI) as usize].starts_with('=') { [r, g, b, a] } else { [1.0, 1.0, 1.0, a] }; self.art([x + mx, y + my, s, s], Pic::Photo(n), Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix { tint, ..Fix::default() }, None, spin); }
    }
    /// One emoji by itself, `s` large, its left upper corner at `x`, `y`: where there are hundreds of them, and none of them is among words.
    pub fn face(&mut self, e: &str, [x, y]: [f32; 2], s: f32) { let n = self.kit.emoji_no(e); self.kit.wanted(n); self.art([x, y, s, s], Pic::Photo(n), Some([0.0, 0.0, 1.0, 1.0]), 0.0, Fix::default(), None, None); }
    /// Words, their first line's top at `y`. Gives back how wide and high they came out.
    pub fn text(&mut self, x: f32, y: f32, t: &str, face: Option<&str>, look: Look, colour: [f32; 3], a: f32) -> [f32; 2] {
        if t.is_empty() { return [0.0, 0.0]; }
        let px = self.kit.px;
        let d = self.kit.words(t, face, look, px);
        let x = match look.side { Side::Left => x, Side::Centre => x - d.w / 2.0, Side::Right => x - d.w };
        let (ox, oy) = ((x * px).round() - d.dx, (y * px).round() - d.dy);
        self.put(3.0, [(ox + d.bw / 2.0) / px, (oy + d.bh / 2.0) / px], 0.0, [d.bw / 2.0 / px, d.bh / 2.0 / px], 0.0, [colour[0], colour[1], colour[2], a], [0.0; 4], d.rect, Pic::None);
        self.emoji((ox + d.dx) / px, (oy + d.dy) / px, d, [colour[0], colour[1], colour[2], a], None); self.hear([x, y, d.w, d.h], t);
        [d.w, d.h]
    }
    /// Words cut hard where the clip ends, all round: what is being typed (app/edit.rs).
    pub fn typed(&mut self, x: f32, y: f32, t: &str, face: Option<&str>, look: Look, c: [f32; 4]) {
        if t.is_empty() { return; } let px = self.kit.px; let d = self.kit.words(t, face, look, px); let (ox, oy) = ((x * px).round() - d.dx, (y * px).round() - d.dy);
        self.put(16.0, [(ox + d.bw / 2.0) / px, (oy + d.bh / 2.0) / px], 0.0, [d.bw / 2.0 / px, d.bh / 2.0 / px], 0.0, c, [0.0; 4], d.rect, Pic::None); self.emoji((ox + d.dx) / px, (oy + d.dy) / px, d, c, None);
    }
    /// Keeps what was written where it can be seen, while somebody is listening.
    pub fn hear(&mut self, r: [f32; 4], t: &str) { let c = self.clip; if self.op > 0.4 && let Some(all) = &mut self.kit.heard && r[0] + r[2] / 2.0 > c[0] && r[0] + r[2] / 2.0 < c[2] && r[1] + r[3] / 2.0 > c[1] && r[1] + r[3] / 2.0 < c[3] { all.push((r, t.into())); } }
    /// Something is laid over this place: what was written there is not read any more, nor by whoever listens.
    pub fn hush(&mut self, [x, y, w, h]: [f32; 4]) { if let Some(all) = &mut self.kit.heard { for (r, t) in all.iter_mut() { let (a, b) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0); if a > x && a < x + w && b > y && b < y + h { t.clear(); } } } }
    /// What was written since `from` is told in one go instead: the whole of a name that had to be cut, a number with what it counts.
    pub fn hear_instead(&mut self, from: usize, r: [f32; 4], t: &str) { if let Some(all) = &mut self.kit.heard { all.truncate(from); } self.hear(r, t); }
    pub fn icon(&mut self, c: [f32; 2], path: &'static str, size: f32, colour: [f32; 3], a: f32) {
        let px = self.kit.px;
        let n = (size * px).round();
        let key = format!("icon{:x}@{n}", path.as_ptr() as usize);
        let rect = match self.kit.words.get(&key) { Some(d) => d.rect, None => {
            let rect = self.kit.ink(n as usize, n as usize, text::icon(path, n as usize));
            self.kit.words.insert(key, Drawn { rect, w: size, h: size, base: size, dx: 0.0, dy: 0.0, bw: n, bh: n, marks: (0, 0) });
            rect
        } };
        let at = |v: f32| ((v * px - n / 2.0).round() + n / 2.0) / px;
        self.put(3.0, [at(c[0]), at(c[1])], 0.0, [n / 2.0 / px; 2], 0.0, [colour[0], colour[1], colour[2], a], [0.0; 4], rect, Pic::None);
    }
    /// A word (or, without one, a disc) in a material. `base` is the width it is baked at, `w` the width it is shown at.
    pub fn word(&mut self, c: [f32; 2], w: f32, base: f32, rot: f32, t: Option<&str>, face: &str, of: Stuff, colour: u8) -> [f32; 2] {
        let s = self.kit.shape(t, face, of, base);
        let k = w / base;
        let half = [s.half[0] * k, s.half[1] * k];
        let shade = |p: &mut Self, dy: f32, a: f32, half: [f32; 2]| p.put(5.0, [c[0] + dy * 0.2, c[1] + dy], rot, half, 0.0, [0.0, 0.0, 0.0, a], [0.0; 4], s.shade, Pic::None);
        match of {
            Stuff::Neon => { let n = NEON[colour as usize % NEON.len()]; self.put(6.0, c, rot, half, 0.0, [n[0], n[1], n[2], 1.0], [1.0, 0.0, 0.0, 0.0], s.rect, Pic::None) }
            Stuff::Foil => { shade(self, 3.5, 0.7, half); self.put(7.0, c, rot, half, 0.0, [0.043, 0.043, 0.05, 1.0], [1.0, base * 0.0031, 0.0, 0.0], s.rect, Pic::None) }
            _ => {
                let pad = 47.0 * k; // the blur's reach at one pixel a point: shape::halo pads 18 x 2.6
                shade(self, 9.0 * k.min(1.0), if of == Stuff::Glass { 0.3 } else { 0.5 }, [half[0] + pad, half[1] + pad]);
                let (kind, tint, oil) = match of { Stuff::Glass => (10.0, [1.0; 3], 0.0), Stuff::Gold => (4.0, [1.0, 0.81, 0.48], 0.0), Stuff::Pearl => (4.0, [1.0; 3], 0.85), _ => (4.0, [1.0; 3], 0.0) };
                self.put(kind, c, rot, half, 0.0, [tint[0], tint[1], tint[2], 1.0], [oil, 0.15, 0.0, 0.0], s.rect, Pic::None);
            }
        }
        [s.ink[0] * k, s.ink[1] * k]
    }
}
use crate::text::Side;
