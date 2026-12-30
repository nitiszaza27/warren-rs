//! Paints everything somebody wears on one page: suits <out folder> <room id>… (`--features sheet`). DARK=1, PX=1, HOUSE=<file> another house.
use std::fs;
use warren_host::{Host, instance};
fn rgba(p: &str) -> (u32, u32, Vec<u8>) { let i = image::open(p).unwrap_or_else(|e| panic!("{p}: {e}")).to_rgba8(); (i.width(), i.height(), i.into_raw()) }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let px = std::env::var("PX").ok().and_then(|p| p.parse().ok()).unwrap_or(2.0); fs::create_dir_all(&a[0]).unwrap(); #[cfg(feature = "trial")] if std::env::var("TRIAL").is_ok() { warren_core::app::trial::put(true); }
    let house = serde_json::from_str(&fs::read_to_string(std::env::var("HOUSE").unwrap_or("house.json".into())).unwrap()).unwrap();
    let mut host = pollster::block_on(Host::new(instance(wgpu::Backends::PRIMARY), None, house, 1446.0, 920.0, px)).unwrap();
    for f in fs::read_dir("fonts").unwrap().flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { host.font(p.file_stem().unwrap().to_str().unwrap(), fs::read(&p).unwrap()); } }
    for (i, id) in Host::worlds().iter().enumerate() { let (pw, ph, px) = rgba(&format!("../public/kit/scenes/{id}.jpg")); host.poster(i as u32, pw, ph, &px); }
    host.app.manner("th", std::env::var("DARK").is_ok_and(|d| d == "1"));
    for who in &a[1..] {
        host.app.everything(who);
        for (i, k) in host.app.wants() {
            if k.starts_with("emoji:") { continue; }
            let (pw, ph, mut px) = rgba(&k.strip_prefix("era/").map_or(format!("../public/kit/pfp/{k}.jpg"), |f| format!("eras/art/{f}")));
            for p in px.chunks_exact_mut(4) { let a = p[3] as u16; for c in &mut p[..3] { *c = ((*c as u16 * a + 127) / 255) as u8; } }
            host.photo(i, pw, ph, &px);
        }
        host.app.everything(who); let scenes = host.app.everything(who); let (pw, ph, px) = host.paint(scenes);
        image::save_buffer(format!("{}/{who}.png", a[0]), &px, pw, ph, image::ColorType::Rgba8).unwrap(); println!("{who} {pw}x{ph}");
    }
}
