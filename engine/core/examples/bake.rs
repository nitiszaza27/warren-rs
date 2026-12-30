//! What it costs to give a word a body, part by part: bake
use std::time::Instant;
use warren_core::{shape::{Mask, halo, solid, sticker}, text::Type};
fn ms(mut f: impl FnMut()) -> f32 { let mut v: Vec<f32> = (0..5).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f32() * 1000.0 }).collect(); v.sort_by(f32::total_cmp); v[1] }
fn main() {
    let mut ty = Type::new(); for f in std::fs::read_dir("fonts").unwrap().flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { ty.add(p.file_stem().unwrap().to_str().unwrap(), std::fs::read(&p).unwrap()); } }
    for (name, w) in [("sadboy", 520.0f32), ("vibecodeuser", 760.0)] { for px in [1.0f32, 2.0] {
        let mut m = Mask { w: 0, h: 0, a: vec![] }; let a = ms(|| m = ty.mask(name, Some("anton"), w * px * 2.0, 0.0)); let mut n = m.clone(); let b = ms(|| n = ty.mask(name, Some("anton"), w * px, 0.05)); let one = ty.mask(name, Some("anton"), w, 0.0);
        println!("{name:<13} {w} at {px}: mask {}x{} {a:.1}, solid {:.1} (from half as many each way {:.1}), its shade {:.1} | neon mask {b:.1}, halo {:.1} | sticker {:.1}", m.w, m.h, ms(|| { solid(&m, 0.58, true); }), ms(|| { solid(&n, 0.58, false); }), ms(|| { halo(&one, [2.0, 7.0, 18.0]); }), ms(|| { halo(&n, [2.2 * px, 9.0 * px, 32.0 * px]); }), ms(|| { sticker(&n, 6.0, px); }));
        if let Ok(d) = std::env::var("PICS") { let h = ty.mask(name, Some("anton"), w * px, 0.0); for (f, as_) in [(solid(&m, 0.58, true), "twice"), (solid(&h, 0.58, false), "once")] { pic(&format!("{d}/{name}-{px}-{as_}.ppm"), &f); } }
    } }
}
/// In gold, lit from the upper left. PICS=<folder>
fn pic(to: &str, f: &warren_core::shape::Form) {
    let v = |p: u16| { let (s, e, m) = (p >> 15, p >> 10 & 31, p & 1023); if e == 0 { 0.0 } else { (1.0 + m as f32 / 1024.0) * 2f32.powi(e as i32 - 15) * if s == 1 { -1.0 } else { 1.0 } } }; let mut o = format!("P6 {} {} 255\n", f.w, f.h).into_bytes();
    for p in f.px.chunks_exact(4) { let n = [v(p[0]), v(p[1]), v(p[2]), v(p[3])]; let up = n[2].max(0.02); let l = (-n[0] * 0.3 - n[1] * 0.7 + up * 0.65).max(0.0).powi(3) + (1.0 - up).powi(2) * 0.5; for c in [1.0, 0.81, 0.48] { o.push((((0.15 + l) * c * n[3]).sqrt().min(1.0) * 255.0) as u8); } } std::fs::write(to, o).unwrap();
}
