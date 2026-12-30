//! What lies under what is put over it, and how light that is there. The app lays panes over somebody's page and a phone its clock; whether those
//! have to be light or dark is not said by anybody, it is read off what is painted. The arithmetic is the painter's (paint/src/painter.wgsl); of a
//! picture it knows how light each of its 64 parts is, which `Host` says when the picture comes.
use super::*;
use super::bar::Tone;
use crate::pen::FROST;

/// The colour of a picture part by part, eight by eight, each already as thin as it is there.
pub type Parts = [[f32; 4]; 64];
/// Reads that off its pixels. A few thousand of them say it: it is asked for every picture that comes.
pub fn parts(w: u32, h: u32, rgba: &[u8]) -> Parts {
    let mut all = [[0.0; 4]; 64]; let (w, h) = (w as usize, h as usize); if w == 0 || h == 0 || rgba.len() < w * h * 4 { return all; }
    for (k, p) in all.iter_mut().enumerate() { let (cx, cy) = (k % 8, k / 8); for n in 0..36 { let x = ((cx as f32 + (n % 6) as f32 / 6.0 + 0.08) / 8.0 * w as f32) as usize; let y = ((cy as f32 + (n / 6) as f32 / 6.0 + 0.08) / 8.0 * h as f32) as usize; let i = (y.min(h - 1) * w + x.min(w - 1)) * 4; for c in 0..4 { p[c] += rgba[i + c] as f32 / 255.0 / 36.0; } } } all
}
/// How dark and how light it gets anywhere: greys as light as the darkest and the lightest of it, without the last speck of either.
pub fn ends(w: u32, h: u32, rgba: &[u8]) -> [[f32; 3]; 2] {
    let (w, h) = (w as usize, h as usize); if w == 0 || h == 0 || rgba.len() < w * h * 4 { return [[0.0; 3], [1.0; 3]]; } const N: usize = 72;
    // (how light a sum of four numbers of 0 to 255 is, worked out once: every picture that comes asks for 15,000 of them)
    static LIGHT: std::sync::LazyLock<Vec<f32>> = std::sync::LazyLock::new(|| (0..=1020).map(|n| { let v = n as f32 / 1020.0; if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }).collect()); let light = &*LIGHT;
    let mut v: Vec<f32> = (0..N * N).map(|k| { let (x, y) = ((k % N) * w / N, (k / N) * h / N); let mut c = [0usize; 3]; for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let i = ((y + dy).min(h - 1) * w + (x + dx).min(w - 1)) * 4; for (k, c) in c.iter_mut().enumerate() { *c += rgba[i + k] as usize; } } 0.2126 * light[c[0]] + 0.7152 * light[c[1]] + 0.0722 * light[c[2]] }).collect();
    let mut nth = |n: usize| { let n = v.len() * n / 100; *v.select_nth_unstable_by(n, f32::total_cmp).1 }; let (dark, bright) = (nth(2), nth(98)); let grey = |l: f32| { let c = if l <= 0.0031 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 }; [c.clamp(0.0, 1.0); 3] }; [grey(dark), grey(bright)]
}
#[derive(Default)]
pub(super) struct Light { ends: HashMap<Pic, [[f32; 3]; 2]>, parts: HashMap<Pic, Box<Parts>>, /// what a phone has to write in at the top: light, or dark. None while a picture there has not come
    pub top: Option<bool>, /// what is painted of the page under the five at the foot, and under what lies at its top
    pub foot: Vec<[f32; 3]>, pub head: Vec<[f32; 3]>, /// how much shade a page gets at its very top: some are half dark and half light there, and a phone writes in one ink
    pub shade: f32 }

fn shine(c: [f32; 3]) -> f32 { let v = c.map(|v| if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }); 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2] }
/// How well light and dark letters are read where a phone has its clock and its battery: the worse of the two places counts.
fn read(v: [[f32; 3]; 2]) -> [f32; 2] { let v = v.map(shine); [v.map(|v| 1.05 / (v + 0.05)), v.map(|v| (v + 0.05) / 0.05)].map(|r| r[0].min(r[1])) }
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t) }

impl Light {
    pub fn ends(&self, pic: Pic) -> Option<[[f32; 3]; 2]> { self.ends.get(&pic).copied() }
    /// A picture's colour at `u`, 0 to 1 across and down. Premultiplied, like the picture.
    fn of(&self, pic: Pic, u: [f32; 2]) -> Option<[f32; 4]> { let p = self.parts.get(&pic)?; let [x, y] = u.map(|v| ((v.clamp(0.0, 1.0) * 8.0) as usize).min(7)); Some(p[y * 8 + x]) }
    /// What is seen at a point of the window. None when it is a picture nobody knows yet. (`web`: what the pages were painted with; on the window each is one picture.)
    fn at(&self, web: &era::Web, all: &[Scene], p: [f32; 2]) -> Option<[f32; 3]> {
        let mut c = Some([0.0; 3]);
        for s in all { let q = [p[0] - s.at[0], p[1] - s.at[1]]; if q[0] < 0.0 || q[1] < 0.0 || q[0] > s.size[0] || q[1] > s.size[1] || s.cut.is_some_and(|k| p[0] < k[0] || p[1] < k[1] || p[0] > k[2] || p[1] > k[3]) { continue; } self.through(web, &s.items, Some(s), q, &mut c); }
        c
    }
    /// One stroke after another, as they lie on each other at `q`. `s`: the room they stand in.
    fn through(&self, web: &era::Web, items: &[Item], s: Option<&Scene>, q: [f32; 2], c: &mut Option<[f32; 3]>) {
        let lay = |c: &mut Option<[f32; 3]>, new: [f32; 3], a: f32| { let a = a.clamp(0.0, 1.0); if a > 0.99 { *c = Some(new); } else if let Some(o) = c { *o = mix(*o, new, a); } };
            for i in items {
                let v = &i.quad; let (kind, half, op) = (v.a[0], [v.b[0], v.b[1]], v.b[3]); if kind == 15.0 || kind == 16.0 || q[0] < v.clip[0] || q[1] < v.clip[1] || q[0] > v.clip[2] || q[1] > v.clip[3] { continue; }
                let d = [q[0] - v.a[1], q[1] - v.a[2]]; let d = if v.a[3] == 0.0 { d } else { let (n, k) = v.a[3].sin_cos(); [k * d[0] + n * d[1], k * d[1] - n * d[0]] }; if d[0].abs() > half[0] || d[1].abs() > half[1] { continue; }
                let tint = [v.tint[0], v.tint[1], v.tint[2]]; let along = |x: f32, y: f32| (d[0] * x + d[1] * y) / ((half[0] * x).abs() + (half[1] * y).abs()).max(0.001) * 0.5 + 0.5;
                match kind as i32 {
                    0 => if let Some(s) = s.filter(|s| (s.film as usize) < WORLDS.len()) {
                        // the footage fills the room, and its corners are darker
                        let (have, want) = (1.78, s.size[0] / s.size[1]); let part = if have > want { [want / have, 1.0] } else { [1.0, have / want] }; let u = [q[0] / s.size[0] * part[0] + (1.0 - part[0]) * s.focus, q[1] / s.size[1] * part[1] + (1.0 - part[1]) * 0.5];
                        *c = self.of(Pic::Poster(s.film), u).map(|x| { let l = [x[0], x[1], x[2]].map(|v| v * v * s.grade[0]); let g = 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]; let (x, y) = ((q[0] / s.size[0] - 0.5) * 1.05, q[1] / s.size[1] - 0.5); let t = (((x * x + y * y).sqrt() * 1.25 - 0.25) / 0.7).clamp(0.0, 1.0); let dim = 1.0 - s.grade[3] * t * t * (3.0 - 2.0 * t); l.map(|v| ((0.16 + (g + (v - g) * s.grade[2] - 0.16) * s.grade[1]).max(0.0) * dim).sqrt().min(1.0)) });
                    }
                    // (a border has nothing in it, a shadow is all there so far in)
                    11 => { if v.m[0] > 0.0 && half[0] - d[0].abs() > v.m[0] && half[1] - d[1].abs() > v.m[0] { continue; } let a = if v.m[2] > 0.0 { let t = ((half[0] - d[0].abs()).min(half[1] - d[1].abs()) / v.m[2]).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) } else { 1.0 }; lay(c, tint, a * v.tint[3] * op); }
                    14 => { let t = along(v.tint[0], v.tint[1]); let one = |n: usize| { let i = v.rect[n] as u32; [i >> 16, i >> 8, i].map(|b| (b & 255) as f32 / 255.0) }; let mut x = one(0); for n in 0..3 { x = mix(x, one(n + 1), ((t - v.m[n]) / (v.m[n + 1] - v.m[n]).max(0.0001)).clamp(0.0, 1.0)); } lay(c, x, op); }
                    18 => { let t = ((along(v.m[0], v.m[1]) - v.rect[2]) / (v.rect[3] - v.rect[2]).max(0.0001)).clamp(0.0, 1.0); lay(c, tint, (v.rect[0] + (v.rect[1] - v.rect[0]) * t * t * (3.0 - 2.0 * t)) * op); }
                    12 | 13 => {
                        let u = if kind == 12.0 { let mut y = d[1] + half[1]; if v.m[0] > 0.5 { y = 2.0 * half[1] - y; } let f = |s: f32, z: f32, o: f32| ((s - o) / z.max(0.01)).rem_euclid(1.0); [f(d[0] + half[0], v.rect[0], v.rect[2]), (f(y, v.rect[1], v.rect[3]) + v.m[3]) / v.m[2].max(1.0)] } else { [v.rect[0] + (d[0] / half[0] * 0.5 + 0.5) * v.rect[2], v.rect[1] + (d[1] / half[1] * 0.5 + 0.5) * v.rect[3]] };
                        let Some(x) = self.of(i.pic, u) else { if op > 0.1 && half[0] * half[1] > 400.0 { *c = None; } continue }; let mut rgb = [x[0], x[1], x[2]].map(|v| v / x[3].max(0.004)); let mut a = x[3];
                        if kind == 12.0 { if v.m[1] != 0.0 { rgb = crate::board::turned(rgb, v.m[1]); } } else if v.m[3] > 0.5 { rgb = tint; a *= v.tint[3]; } else { rgb = std::array::from_fn(|k| (((rgb[k] - 0.5) * v.m[1] + 0.5).clamp(0.0, 1.0) * v.m[2]).clamp(0.0, 1.0) * tint[k]); }
                        lay(c, rgb, a * op);
                    }
                    9 => { let y = (d[1] / half[1] * 0.5 + 0.5).clamp(0.0, 1.0); let a = if v.m[0] > 0.0 { y.powf(v.m[0]) } else if v.m[0] < 0.0 { (1.0 - y).powf(-v.m[0]) } else { 1.0 }; lay(c, tint, a * v.tint[3] * op); }
                    1 => lay(c, tint, v.tint[3] * op), _ if kind == FROST => lay(c, tint, v.tint[3] * op),
                    // a page of some year: what it was painted with, in its own points
                    17 => match i.pic { Pic::Board(n) if web.seen.contains_key(&(n as usize)) => { let mut on = Some([0.0; 3]); let u = [d[0] / half[0] * 0.5 + 0.5, d[1] / half[1] * 0.5 + 0.5]; let (_, items, size) = &web.seen[&(n as usize)]; self.through(web, items, None, [u[0] * size[0], u[1] * size[1]], &mut on); *c = on; } _ => *c = None },
                    2 | 8 => *c = None, _ => {}
                }
            }
    }
    /// The same for a whole box: each of `n` columns of it. None as soon as one is not known.
    fn under(&self, web: &era::Web, all: &[Scene], [x, y, w, h]: [f32; 4], n: usize) -> Option<Vec<[f32; 3]>> {
        (0..n).map(|k| { let mut sum = [0.0; 3]; for t in 0..12 { let c = self.at(web, all, [x + w * (k as f32 + ((t % 4) as f32 + 0.5) / 4.0) / n as f32, y + h * ((t / 4) as f32 + 0.5) / 3.0])?; for i in 0..3 { sum[i] += c[i] / 12.0; } } Some(sum) }).collect()
    }
}

impl App {
    /// How light a picture is, part by part.
    /// The same, and how far it goes both ways.
    pub fn how_light_is(&mut self, pic: Pic, w: u32, h: u32, rgba: &[u8]) { self.touch.light.ends.insert(pic, ends(w, h, rgba)); self.how_light(pic, parts(w, h, rgba)); }
    pub fn how_light(&mut self, pic: Pic, parts: Parts) { self.touch.light.parts.insert(pic, Box::new(parts)); }
    /// What the five at the foot are written in now (for whoever measures it: examples/shots.rs).
    pub fn foot_ink(&self) -> Option<[f32; 3]> { (!self.deep()).then(|| self.bars_in().0.ink) }
    /// Reads what a page shows where the app is about to lay something over it.
    pub(super) fn look_under(&mut self, pages: &[Scene]) {
        let (w, l) = (self.w, &self.touch.light); let on = !self.wide() && self.place.paged() && !pages.is_empty(); let foot = bar::FOOT + self.safe[1];
        let (f, h) = if on { (l.under(&self.web, pages, [0.0, self.full - foot, w, foot * 0.6], 5), l.under(&self.web, pages, [0.0, self.safe[0] + 4.0, w, 40.0], 6)) } else { (None, None) }; let ends = if on { self.clock_on(pages) } else { None };
        // neither is read in both places: as little shade as makes the light one do
        let shade = ends.map_or(0.0, |v| { let [light, dark] = read(v); if light.max(dark) >= 3.0 { return 0.0; } let mut k = 0.0; while k < 0.5 && read(v.map(|c| c.map(|x| x * (1.0 - k))))[0] < 3.0 { k += 0.02; } k });
        let l = &mut self.touch.light; l.foot = f.unwrap_or_default(); l.head = h.unwrap_or_default(); l.shade = shade;
    }
    /// What is painted where a phone has its clock, and where its battery.
    fn clock_on(&self, all: &[Scene]) -> Option<[[f32; 3]; 2]> { let (w, s) = (self.w, self.safe[0]); if s < 18.0 || self.wide() { return None; } let zone = |x: f32| self.touch.light.under(&self.web, all, [w * x, s * 0.3, w * 0.26, s * 0.42], 1); Some([zone(0.07)?[0], zone(0.67)?[0]]) }
    /// That shade: it lies where only the phone writes, and is gone below.
    pub(super) fn shade_the_top(&self, pen: &mut Pen) { let k = self.touch.light.shade; if k > 0.0 { pen.fade([0.0, 0.0, self.w, self.safe[0] * 1.7], [0.0; 3], [k + 0.03, 0.0], [0.45, 1.0], [0.0, 1.0], 0.0); } }
    /// How thick a pane has to be so that what stands on it is read over `under`: at least `least`, and no thicker than it must.
    pub(super) fn coat(&self, under: &[[f32; 3]], c: &Tone, least: f32, thin: f32) -> f32 {
        let paper = [c.paper[0], c.paper[1], c.paper[2]]; let mut k = least; while k < 0.92 && under.iter().any(|u| { /* (what shows through is stronger in colour than it was: `glass`) */ let l = 0.299 * u[0] + 0.587 * u[1] + 0.114 * u[2]; let g = mix(u.map(|v| (l + (v - l) * 1.5).clamp(0.0, 1.0)), paper, k); chats::contrast(mix(g, c.ink, thin), g) < 5.0 }) { k += 0.04; } k.min(0.92).max(least)
    }
    /// What a phone writes in over all of it: whichever of light and dark is better read where its clock is and where its battery is. It does not go back and forth over what is neither.
    pub(super) fn read_the_top(&mut self, all: &[Scene]) {
        let new = self.clock_on(all).map(|v| { let [light, dark] = read(v); match self.touch.light.top { Some(true) => light * 1.15 > dark, Some(false) => light > dark * 1.15, None => light > dark } }); self.touch.light.top = new;
    }
}
