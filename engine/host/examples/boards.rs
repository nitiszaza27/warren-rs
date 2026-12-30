//! Paints one era off screen, without the app: boards <era> <out.png> [w h scroll time] [id=words …] [hue=radians] [alone] [if=friend,song,…]
//! <era>.phone is the one for a phone. Without a size, the whole page.
use std::{collections::{BTreeMap, HashMap}, fs};
use warren_core::{app::DARK, board::{Board, Flow, View}, pen::{Kit, NOCLIP, Pen, Pic, Scene}};
use warren_paint::{Painter, STILL};
use warren_host::instance;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, or: f32| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(or);
    let b: Board = serde_json::from_str(&fs::read_to_string(format!("eras/{}.json", a[0])).expect("an era: 1998 2001 2007 2009 2014")).unwrap(); // from the file, so a new board needs no build
    let (w, h, scroll, time) = (n(2, b.w), n(3, b.h), n(4, 0.0), n(5, 0.0)); let so: Vec<String> = a.iter().find_map(|s| s.strip_prefix("if=")).unwrap_or("theirs,friend,writes,song,post,line,note:0,note:1,note:2,note:3,friend:0,friend:1,friend:2,friend:3,friend:4,friend:5,friend:6,friend:7").split(',').map(String::from).collect(); let has = |w: &str| so.iter().any(|s| s == w);
    let words: BTreeMap<String, String> = a.iter().skip(2).filter_map(|s| s.split_once('=')).map(|(k, v)| (k.into(), v.replace("\\n", "\n"))).collect();
    let i = instance(wgpu::Backends::PRIMARY);
    let ad = pollster::block_on(i.request_adapter(&Default::default())).unwrap();
    let (d, q) = pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor { required_limits: wgpu::Limits::default().using_resolution(ad.limits()), ..Default::default() })).unwrap();
    let mut p = Painter::new(d, q, STILL);
    p.film_bytes(DARK, 8, 8, &[[14u8, 14, 17, 255]; 64].concat(), 32, STILL);
    let px = if b.px > 0.0 { b.px } else { 2.0 };
    let mut kit = Kit::new(px);
    for f in fs::read_dir("fonts").unwrap().flatten() { let f = f.path(); if f.extension().is_some_and(|e| e == "ttf") { kit.ty.add(f.file_stem().unwrap().to_str().unwrap(), fs::read(&f).unwrap()); } }
    let mut ratios = HashMap::new();
    for (i, art) in b.art.iter().enumerate() {
        let f = if art.0 == "@me" { "../public/kit/pfp/tears.jpg".into() } else { format!("eras/art/{}", art.0) };
        let mut im = image::open(&f).unwrap_or_else(|e| panic!("{f}: {e}")).to_rgba8();
        for p in im.pixels_mut() { let k = p[3] as u32; for c in 0..3 { p[c] = (p[c] as u32 * k / 255) as u8; } }
        ratios.insert(Pic::Photo(i as u32), im.width() as f32 / im.height() as f32);
        p.picture(Pic::Photo(i as u32), im.width(), im.height(), &im);
    }
    let pic = |k: &str, _: Option<&str>| (Pic::Photo(b.art.iter().position(|a| a.0 == k).unwrap_or(0) as u32), false);
    let ratio = |p: Pic| ratios.get(&p).copied().unwrap_or(1.0);
    let hue = words.get("hue").and_then(|h| h.parse().ok()).unwrap_or(0.0);
    let (letters, fit) = Default::default(); let flow: Flow = b.flow(&mut kit.ty, &words, &letters, &has, &[]);
    let nobody = Default::default(); let v = View { asks: &nobody, shifts: &[], held: None, things: &[], w, h, scroll, moved: &[], alone: a.iter().any(|s| s == "alone"), words: &words, hue, pic: &pic, time, clock: (23, 58), cast: None, has: &has, far: &|_| 0.4, turn: 0.0, flow: &flow, others: None, wall: w, long: 0.0, seam: None, behind: None, fit: &fit, letters: &letters };
    let paint = |kit: &mut Kit| { let mut pen = Pen { kit, items: vec![], op: 1.0, clip: NOCLIP, ratio: &ratio, here: &|_| true }; b.draw(&mut pen, &v); pen.items };
    let t = std::time::Instant::now(); let items = paint(&mut kit); let first = t.elapsed();
    let t = std::time::Instant::now(); let same = paint(&mut kit) == items; let again = t.elapsed();
    p.put(std::mem::take(&mut kit.puts));
    let (count, full) = (items.len(), kit.full);
    let scene = Scene { film: DARK, at: [0.0; 2], size: [w, h], grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items };
    let (pw, ph) = ((w * px).round() as u32, (h * px).round() as u32);
    let out = p.read(pw, ph, [w, h], px, time, &[scene]);
    image::save_buffer(&a[1], &out, pw, ph, image::ColorType::Rgba8).unwrap();
    println!("{} {pw}x{ph}: {count} things, first {first:?}, again {again:?}, the same twice {same}, sheet full {full}", a[0]);
}
