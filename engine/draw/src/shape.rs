//! Letters with a body. A flat shape is blown up like a foil balloon so it has a surface to reflect with.
/// Coverage of a shape, 0…1, one value per pixel.
#[derive(Clone)]
pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub a: Vec<f32>,
}

/// Four half floats per pixel, ready for the graphics card.
pub struct Form {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u16>,
}

/// Half a float, nearest. Nothing here is as large as two, and what is smaller than any screen shows is nothing: so it takes a few steps, not a few dozen.
fn half(v: f32) -> u16 {
    let b = v.to_bits(); let (sign, n) = ((b >> 16 & 0x8000) as u16, b & 0x7fff_ffff);
    if n < 0x3880_0000 { 0 } else { sign | ((n + 0x1000 - 0x3800_0000) >> 13) as u16 }
}

impl Form {
    fn from(w: usize, h: usize, f: impl Fn(usize) -> [f32; 4]) -> Form {
        let mut px = Vec::with_capacity(w * h * 4);
        for i in 0..w * h {
            px.extend(f(i).map(half));
        }
        Form { w, h, px }
    }
}

/// The mean of `2k + 1` neighbours, for each of `ks` once along the rows and once along the columns. Both ways as the memory lies, and
/// many at once: one row, then one column after the other took most of the time a page of neon needed to open.
pub fn meant(v: &mut Vec<f32>, w: usize, h: usize, ks: [usize; 3]) {
    const N: usize = 8;
    let (mut o, mut sum, mut few) = (vec![0f32; w * h], vec![0f32; w], vec![[0f32; N]; w]);
    let add = |s: &mut [f32], v: &[f32]| for (s, v) in s.iter_mut().zip(v) { *s += v; };
    let sub = |s: &mut [f32], v: &[f32]| for (s, v) in s.iter_mut().zip(v) { *s -= v; };
    for k in ks {
        let n = 1.0 / (2 * k + 1) as f32;
        for (v, o) in v.chunks(w * N).zip(o.chunks_mut(w * N)) {
            for (j, row) in v.chunks_exact(w).enumerate() { for (f, v) in few.iter_mut().zip(row) { f[j] = *v; } }
            let mut sum = [0f32; N];
            for f in &few[..k.min(w)] { add(&mut sum, f); }
            for i in 0..w {
                if i + k < w { add(&mut sum, &few[i + k]); }
                for (row, s) in o.chunks_exact_mut(w).zip(sum) { row[i] = s * n; }
                if i >= k { sub(&mut sum, &few[i - k]); }
            }
        }
        std::mem::swap(v, &mut o);
        sum.fill(0.0);
        for row in v.chunks_exact(w).take(k.min(h)) { add(&mut sum, row); }
        for i in 0..h {
            if i + k < h { add(&mut sum, &v[(i + k) * w..][..w]); }
            for (o, s) in o[i * w..][..w].iter_mut().zip(&sum) { *o = s * n; }
            if i >= k { sub(&mut sum, &v[(i - k) * w..][..w]); }
        }
        std::mem::swap(v, &mut o);
    }
}

impl Mask {
    pub fn padded(&self, pad: usize) -> Mask {
        let (w, h) = (self.w + pad * 2, self.h + pad * 2);
        let mut a = vec![0.0; w * h];
        for y in 0..self.h {
            a[(y + pad) * w + pad..][..self.w].copy_from_slice(&self.a[y * self.w..][..self.w]);
        }
        Mask { w, h, a }
    }

    /// Three box passes: a gaussian for all anyone can see. A wide one has nothing fine left in it, so it is made on a coarser grid
    /// (four of its cells or more to a sigma) and laid out from there: the halo of a neon name was eighteen walks over a million pixels.
    pub fn blurred(&self, sigma: f32) -> Mask {
        let r = (((4.0 * sigma * sigma + 1.0).sqrt() - 1.0) / 2.0).round().max(1.0);
        let d = [16, 8, 4, 2].into_iter().find(|d| sigma >= 4.0 * *d as f32).unwrap_or(1);
        if d == 1 {
            let mut a = self.a.clone();
            meant(&mut a, self.w, self.h, [r as usize; 3]);
            return Mask { w: self.w, h: self.h, a };
        }
        let mut c = self.coarser(d);
        // the cells and the way back from them are a blur of their own: what is left to do makes up the rest
        let (k, d) = (d as f32, d);
        let left = (r * (r + 1.0) - (k * k - 1.0) / 12.0 - k * k / 6.0) / (k * k);
        let of = |k: usize| ((2 * k + 1).pow(2) - 1) as f32 / 12.0;
        let low = (((4.0 * left + 1.0).sqrt() - 1.0) / 2.0) as usize;
        let ks = (0..4).map(|n| [low + (n > 0) as usize, low + (n > 1) as usize, low + (n > 2) as usize])
            .min_by(|a, b| { let far = |v: &[usize; 3]| (v.iter().map(|k| of(*k)).sum::<f32>() - left).abs(); far(a).total_cmp(&far(b)) }).unwrap();
        meant(&mut c.a, c.w, c.h, ks);
        c.finer(d, self.w, self.h)
    }

    /// Cells of `d` by `d` pixels, each their mean.
    fn coarser(&self, d: usize) -> Mask {
        let (w, h) = (self.w.div_ceil(d), self.h.div_ceil(d));
        let mut a = vec![0.0f32; w * h];
        for (y, row) in self.a.chunks_exact(self.w).enumerate() {
            for (a, v) in a[y / d * w..][..w].iter_mut().zip(row.chunks(d)) { *a += v.iter().sum::<f32>(); }
        }
        let n = 1.0 / (d * d) as f32;
        for v in &mut a { *v *= n; }
        Mask { w, h, a }
    }

    /// The way back: `w` by `h` pixels, straight from the middle of one cell to the middle of the next.
    fn finer(&self, d: usize, w: usize, h: usize) -> Mask {
        let at = |i: usize, most: usize| { let v = ((i as f32 + 0.5) / d as f32 - 0.5).clamp(0.0, (most - 1) as f32); let n = v as usize; (n, (n + 1).min(most - 1), v - n as f32) };
        let across: Vec<(usize, usize, f32)> = (0..w).map(|x| at(x, self.w)).collect();
        let wide = |y: usize, to: &mut [f32]| { let row = &self.a[y * self.w..][..self.w]; for (to, (l, r, k)) in to.iter_mut().zip(&across) { *to = row[*l] + (row[*r] - row[*l]) * k; } };
        let mut a = vec![0.0f32; w * h];
        let (mut top, mut low, mut has) = (vec![0.0f32; w], vec![0.0f32; w], usize::MAX);
        for (y, row) in a.chunks_exact_mut(w).enumerate() {
            let (n, m, k) = at(y, self.h);
            if n != has { if has != usize::MAX && n == has + 1 { std::mem::swap(&mut top, &mut low); } else { wide(n, &mut top); } wide(m, &mut low); has = n; }
            for ((o, t), l) in row.iter_mut().zip(&top).zip(&low) { *o = t + (l - t) * k; }
        }
        Mask { w, h, a }
    }
}

/// Solves `laplace(u) = -1` inside the shape, zero outside. The height is its square root: smooth, no creases.
/// Coarse grids first, so the middle of a fat letter fills in a few steps instead of hundreds.
/// What the coarse one knew is nearly all of it: the finest, which has three quarters of the work, has only its edges left to find.
fn balloon(m: &Mask, cell: f32, depth: u32, steps: usize) -> Vec<f32> {
    let (w, h) = (m.w, m.h);
    let deepest = depth == 0 || w < 24 || h < 24;
    let mut u = if deepest { vec![0.0f32; w * h] } else {
        let c = m.coarser(2);
        let a = balloon(&c, cell * 2.0, depth - 1, (steps * 2).min(22));
        Mask { w: c.w, h: c.h, a }.finer(2, w, h).a
    };
    // the runs of letter in each row: from where to where
    let mut runs: Vec<(u32, u32, u32)> = vec![];
    for (y, (u, a)) in u.chunks_exact_mut(w).zip(m.a.chunks_exact(w)).enumerate() {
        let mut from = None;
        for x in 0..w {
            let is = a[x] > 0.5;
            if !is { u[x] = 0.0; }
            let is = is && x > 0 && x + 1 < w && y > 0 && y + 1 < h;
            match from { None if is => from = Some(x), Some(f) if !is => { runs.push((y as u32, f as u32, x as u32)); from = None; } _ => {} }
        }
    }
    let (steps, over) = if deepest { (160, 1.9) } else if steps < 22 { (steps, 1.25) } else { (steps, 1.6) };
    let add = cell * cell;
    for _ in 0..steps {
        for odd in 0..2 {
            for &(y, from, to) in &runs {
                let (y, from, to) = (y as usize, from as usize, to as usize);
                let (above, rest) = u.split_at_mut(y * w);
                let (row, below) = rest.split_at_mut(w);
                let (above, below) = (&above[(y - 1) * w..][..w], &below[..w]);
                let mut x = from + ((from + y) & 1 != odd) as usize;
                while x < to {
                    row[x] += over * ((row[x - 1] + row[x + 1] + above[x] + below[x] + add) * 0.25 - row[x]);
                    x += 2;
                }
            }
        }
    }
    u
}

/// Channels: surface normal (each times coverage) and coverage. `twice`: `m` is twice as fine as the result.
pub fn solid(m: &Mask, fat: f32, twice: bool) -> Form {
    let m = m.padded(2);
    let mut top = balloon(&m, 1.0, 4, 6);
    for v in &mut top { *v = v.max(0.0).sqrt(); }
    if twice { meant(&mut top, m.w, m.h, [1; 3]); } else { soft(&mut top, m.w, m.h); }
    let up = 1.0 / fat;
    let n = |x: usize, y: usize| -> [f32; 4] {
        let i = y * m.w + x;
        if m.a[i] == 0.0 || x == 0 || y == 0 || x + 1 >= m.w || y + 1 >= m.h {
            return [0.0; 4];
        }
        let (gx, gy) = ((top[i + 1] - top[i - 1]) / 2.0, (top[i + m.w] - top[i - m.w]) / 2.0);
        let c = m.a[i];
        let k = c / (gx * gx + gy * gy + up * up).sqrt();
        [-gx * k, -gy * k, (up * k).max(0.02 * c), c]
    };
    if !twice { return Form::from(m.w, m.h, |i| n(i % m.w, i / m.w)); }
    let (w, h) = (m.w / 2, m.h / 2);
    Form::from(w, h, |i| {
        let (x, y) = (i % w * 2, i / w * 2);
        let q = [n(x, y), n(x + 1, y), n(x, y + 1), n(x + 1, y + 1)];
        std::array::from_fn(|k| (q[0][k] + q[1][k] + q[2][k] + q[3][k]) / 4.0)
    })
}

/// One part of each neighbour and two of itself, both ways: half of what three boxes of three do, in pixels twice as large.
fn soft(v: &mut [f32], w: usize, h: usize) {
    let mut row = vec![0.0f32; w];
    for v in v.chunks_exact_mut(w) {
        row.copy_from_slice(v);
        for (o, r) in v[1..w - 1].iter_mut().zip(row.windows(3)) { *o = (r[0] + r[1] * 2.0 + r[2]) * 0.25; }
    }
    let mut above = v[..w].to_vec();
    for y in 1..h - 1 {
        let (now, below) = v[y * w..].split_at_mut(w);
        for (((o, r), a), b) in now.iter_mut().zip(&mut row).zip(&mut above).zip(below.iter()) { *r = *o; *o = (*a + *o * 2.0 + b) * 0.25; }
        std::mem::swap(&mut above, &mut row);
    }
}

/// The shape and three blurs of it: what a lamp or a shadow throws. Returns the padding too, in pixels.
pub fn halo(m: &Mask, soft: [f32; 3]) -> (Form, usize) {
    let pad = (soft[2] * 2.6).ceil() as usize;
    let m = m.padded(pad);
    let b = soft.map(|s| m.blurred(s));
    (Form::from(m.w, m.h, |i| [m.a[i], b[0].a[i], b[1].a[i], b[2].a[i]]), pad)
}

/// A die-cut sticker: (cut, letters, soft cut, height), its shadow, and the padding.
pub fn sticker(m: &Mask, edge: f32, px: f32) -> (Form, Form, usize) {
    let pad = ((edge + 14.0) * px).ceil() as usize;
    let m = m.padded(pad);
    let near = m.blurred(edge * px / 2.1);
    let cut = Mask { w: m.w, h: m.h, a: near.a.iter().map(|v| ((v - 0.055) * 26.0).clamp(0.0, 1.0)).collect() };
    let (lift, low, press) = (cut.blurred(0.73 * px), cut.blurred(4.0 * px), m.blurred(0.4 * px));
    let face = Form::from(m.w, m.h, |i| [cut.a[i], m.a[i], low.a[i], lift.a[i] * 0.9 - press.a[i] * 0.12]);
    let shade = Form::from(m.w, m.h, |i| [0.0, lift.a[i], low.a[i], 0.0]);
    (face, shade, pad)
}

#[cfg(test)] mod tests {
    use super::*;
    fn word() -> Mask { let (w, h) = (300, 90); Mask { w, h, a: (0..w * h).map(|i| { let (x, y) = ((i % w) as f32 - 150.0, (i / w) as f32 - 45.0); if x.abs() < 100.0 && y.abs() < 24.0 && (x / 14.0).sin() > -0.4 { 1.0 } else { 0.0 } }).collect() } }
    #[test] fn a_wide_blur_made_small_is_the_same_blur() {
        for sigma in [2.2f32, 7.0, 9.0, 18.0, 32.0, 64.0] {
            let m = word().padded((sigma * 2.6) as usize); let r = (((4.0 * sigma * sigma + 1.0).sqrt() - 1.0) / 2.0).round() as usize; let mut whole = m.a.clone(); meant(&mut whole, m.w, m.h, [r; 3]);
            let far = m.blurred(sigma).a.iter().zip(&whole).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max); assert!(far < 0.025, "{sigma}: {far}");
        }
    }
    #[test] fn half_a_float_is_the_nearest_one() { for v in [0.0f32, 1.0, -1.0, 0.5, 0.333, -0.02, 1.9, 0.0001, 6.2e-5] { assert_eq!(half(v), half::f16::from_f32(v).to_bits(), "{v}"); } assert_eq!((half(1e-6), half(-1e-6)), (0, 0)); }
    #[test] fn letters_are_round_and_lean_the_way_their_edges_do() {
        let (w, h) = (240, 240); let m = Mask { w, h, a: (0..w * h).map(|i| if ((i % w) as f32 - 119.5).hypot((i / w) as f32 - 119.5) < 100.0 { 1.0 } else { 0.0 }).collect() };
        for twice in [true, false] { let f = solid(&m, 0.58, twice); let at = |x: usize, y: usize| -> [f32; 4] { std::array::from_fn(|k| half::f16::from_bits(f.px[(y * f.w + x) * 4 + k]).to_f32()) }; let mid = at(f.w / 2, f.h / 2); assert!(mid[0].abs() < 0.03 && mid[1].abs() < 0.03 && mid[2] > 0.99, "{mid:?}");
        let (l, r, t) = { let n = f.w / 7; (at(n, f.h / 2), at(f.w - 1 - n, f.h / 2), at(f.w / 2, n)) }; assert!(l[0] < -0.3 && r[0] > 0.3 && t[1] < -0.3, "{l:?} {r:?} {t:?}"); assert!((l[0] + r[0]).abs() < 0.03 && (l[0] - t[1]).abs() < 0.03, "{l:?} {r:?} {t:?}"); assert_eq!(at(1, 1), [0.0; 4]); }
    }
}
