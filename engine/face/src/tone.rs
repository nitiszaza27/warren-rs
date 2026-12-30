//! A picture as a look sees it: how light it is at a place, with its lights and darks spread out first, so a dim photo gives as good a face as a bright one.

/// A picture as it came: RGBA, whatever its shape. Its middle square is what is used.
pub struct Photo<'a> { px: &'a [u8], w: usize, h: usize, /// the square of it that is seen: left, top, how long a side is
    cut: [f32; 3] }
impl<'a> Photo<'a> {
    pub fn new(px: &'a [u8], w: usize, h: usize) -> Option<Photo<'a>> { if w == 0 || h == 0 || px.len() != w.checked_mul(h)?.checked_mul(4)? { return None; } let s = w.min(h) as f32; Some(Photo { px, w, h, cut: [(w as f32 - s) / 2.0, (h as f32 - s) / 2.0, s] }) }
    /// The mean colour of a square around a place (0 to 1 each way), `r` of the side wide. Over white, where one sees through it.
    pub fn at(&self, x: f32, y: f32, r: f32) -> [f32; 3] {
        let [l, t, s] = self.cut; let r = (r * s / 2.0).max(0.5); let (cx, cy) = (l + x * s, t + y * s); let span = |c: f32, n: usize| { let a = (c - r).floor().max(0.0) as usize; let a = a.min(n - 1); (a, ((c + r).ceil().max(1.0) as usize).clamp(a + 1, n)) };
        let ((x0, x1), (y0, y1)) = (span(cx, self.w), span(cy, self.h)); let step = (((x1 - x0) * (y1 - y0)) as f32 / 36.0).sqrt().ceil().max(1.0) as usize; let mut sum = [0.0f32; 3]; let mut n = 0.0;
        for y in (y0..y1).step_by(step) { for x in (x0..x1).step_by(step) { let p = &self.px[(y * self.w + x) * 4..][..4]; let a = p[3] as f32 / 255.0; for c in 0..3 { sum[c] += p[c] as f32 / 255.0 * a + 1.0 - a; } n += 1.0; } }
        sum.map(|v| v / n)
    }
}
pub fn light([r, g, b]: [f32; 3]) -> f32 { r * 0.299 + g * 0.587 + b * 0.114 }

/// `n` by `n` cells of light, 0 to 1.
pub struct Tone { pub n: usize, pub v: Vec<f32> }
impl Tone {
    /// Spread out: the darkest hundredth is black, the lightest white, and the middle is pulled a little to the middle.
    pub fn of(p: &Photo, n: usize) -> Tone {
        let mut v: Vec<f32> = (0..n * n).map(|i| light(p.at((i % n) as f32 / n as f32 + 0.5 / n as f32, (i / n) as f32 / n as f32 + 0.5 / n as f32, 1.0 / n as f32))).collect();
        let mut s = v.clone(); s.sort_by(f32::total_cmp); let (lo, hi) = (s[s.len() / 100], s[s.len() - 1 - s.len() / 100]); let mid = s[s.len() / 2];
        if hi - lo > 0.04 { let m = ((mid - lo) / (hi - lo)).clamp(0.08, 0.92); let g = (0.42f32.ln() / m.ln()).clamp(0.62, 1.5); for x in &mut v { *x = ((*x - lo) / (hi - lo)).clamp(0.0, 1.0).powf(g); } } Tone { n, v }
    }
    pub fn get(&self, x: isize, y: isize) -> f32 { let m = self.n as isize - 1; self.v[(y.clamp(0, m) * self.n as isize + x.clamp(0, m)) as usize] }
    /// Between the cells, 0 to 1 each way.
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (x * self.n as f32 - 0.5, y * self.n as f32 - 0.5); let (a, b) = (x.floor(), y.floor()); let (i, j, u, w) = (a as isize, b as isize, x - a, y - b);
        (self.get(i, j) * (1.0 - u) + self.get(i + 1, j) * u) * (1.0 - w) + (self.get(i, j + 1) * (1.0 - u) + self.get(i + 1, j + 1) * u) * w
    }
    /// Edges stand out more: each cell away from the mean of those around it.
    pub fn crisp(mut self, k: f32) -> Tone { let b = self.soft(1.max(self.n / 48)); for (v, b) in self.v.iter_mut().zip(&b.v) { *v = (*v + (*v - b) * k).clamp(0.0, 1.0); } self }
    pub fn soft(&self, r: usize) -> Tone {
        let n = self.n; let pass = |v: &[f32], by: usize, along: usize| { let mut o = vec![0.0; n * n]; for line in 0..n { let at = |i: isize| v[line * along + i.clamp(0, n as isize - 1) as usize * by]; let r = r as isize; let mut s: f32 = (-r..=r).map(&at).sum(); for i in 0..n { o[line * along + i * by] = s / (2 * r + 1) as f32; s += at(i as isize + r + 1) - at(i as isize - r); } } o };
        let mut v = self.v.clone(); for _ in 0..2 { v = pass(&v, 1, n); v = pass(&v, n, 1); } Tone { n, v }
    }
    /// How steep it is at a place, and which way up is.
    pub fn slope(&self, x: isize, y: isize) -> [f32; 2] { let g = |a: isize, b: isize| self.get(x + a, y + b); [(g(1, -1) + 2.0 * g(1, 0) + g(1, 1) - g(-1, -1) - 2.0 * g(-1, 0) - g(-1, 1)) / 4.0, (g(-1, 1) + 2.0 * g(0, 1) + g(1, 1) - g(-1, -1) - 2.0 * g(0, -1) - g(1, -1)) / 4.0] }
}
