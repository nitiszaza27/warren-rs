//! What it costs to lay out whom one comes to in "ปัดดู", one after the other: HOUSE=<file> deck [width] [height] [points]. The file: house.json, or what
//! `node scripts/pace-app.mjs <server> --view desk --house <file>` writes of whoever is signed in. For each: its three longest frames and what was made in them.
use std::time::Instant;
use warren_core::{app::App, pen::Put};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let (w, h, px) = (a.first().copied().unwrap_or(1440.0), a.get(1).copied().unwrap_or(860.0), a.get(2).copied().unwrap_or(2.0));
    let mut app = App::new(serde_json::from_str(&std::fs::read_to_string(std::env::var("HOUSE").unwrap_or("house.json".into())).expect("a house")).expect("reads")); app.resize(w, h, px, [0.0; 2]); app.clock(1_798_044_480_000, 420); app.manner("th", true);
    for f in std::fs::read_dir("fonts").unwrap().flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { app.kit().ty.add(p.file_stem().unwrap().to_str().unwrap(), std::fs::read(&p).unwrap()); } }
    for _ in 0..60 { app.tick(1.0 / 60.0); app.frame(); app.boards(); } app.key("2");
    for n in 0..std::env::var("PAGES").ok().and_then(|v| v.parse().ok()).unwrap_or(12) {
        let mut v: Vec<(f32, usize, String)> = vec![];
        for k in 0..60 { app.kit().puts.clear(); let t = Instant::now(); app.tick(1.0 / 60.0); app.frame(); let one = t.elapsed().as_secs_f32() * 1000.0; let t = Instant::now(); app.boards(); let two = t.elapsed().as_secs_f32() * 1000.0;
            let (mut ink, mut form) = ((0, 0), (0, 0)); for p in &app.kit().puts { match p { Put::Ink { w, h, .. } => { ink.0 += 1; ink.1 += w * h; } Put::Form { w, h, .. } => { form.0 += 1; form.1 += w * h; } } } v.push((one + two, k, format!("{one:.1} + {two:.1}: {} words {} K, {} bodies {} K", ink.0, ink.1 / 1000, form.0, form.1 / 1000))); }
        v.sort_by(|a, b| b.0.total_cmp(&a.0)); println!("{n:2} {:<28} {}", app.at(), v[..3].iter().map(|v| format!("frame {:2}: {}", v.1, v.2)).collect::<Vec<_>>().join(" | ")); app.key("down");
    }
}
