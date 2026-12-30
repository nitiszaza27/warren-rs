//! Makes our own pictures, and shows them the way they will be seen.
//!
//!   cargo run --profile fast -p warren-face --example face_bake -- <out> [names…]     each picture (384 square, grey), and sheet.png: in light, in dots, in lines, on a blue screen, in metal, and as small as beside a name
//!   … -- <out> --looks <picture> [names of looks…]                               one picture, any file, in every look: looks.png; and in every colour of the first one named: inks.png
//!   … -- <out> --all                                                             every picture in one look each: all.png
use image::{Rgba, RgbaImage, imageops};
use std::{path::Path, time::Instant};
use warren_face::{INKS, LOOKS, Photo, dress, look_of};
mod beasts;
mod body;
mod desk;
mod forms;
mod kit;
mod places;
mod signs;
mod sky;
mod toys;
use kit::Art;

const SIDE: usize = 384;
/// Every file of pictures: a line here, and one above.
const FILES: &[&[(&str, fn() -> Art)]] = &[desk::ALL, sky::ALL, body::ALL, beasts::ALL, forms::ALL, signs::ALL, places::ALL, toys::ALL];

fn make(art: &Art) -> RgbaImage {
    let hands = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8); let mut px = vec![0u8; SIDE * SIDE]; let next = std::sync::atomic::AtomicUsize::new(0); let rows: Vec<_> = px.chunks_mut(SIDE).map(std::sync::Mutex::new).collect();
    std::thread::scope(|s| for _ in 0..hands { s.spawn(|| loop { let y = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); let Some(row) = rows.get(y) else { break }; let mut row = row.lock().unwrap(); for x in 0..SIDE { let mut l = 0.0; for (a, b) in [(0.125, 0.375), (0.375, 0.875), (0.625, 0.125), (0.875, 0.625)] { l += art.light((x as f32 + a) / SIDE as f32 * 2.0 - 1.0, 1.0 - (y as f32 + b) / SIDE as f32 * 2.0).clamp(0.0, 1.0); } row[x] = ((l / 4.0).powf(0.8) * 255.0) as u8; } }); });
    drop(rows); RgbaImage::from_fn(SIDE as u32, SIDE as u32, |x, y| { let v = px[y as usize * SIDE + x as usize]; Rgba([v, v, v, 255]) })
}
fn worn(p: &RgbaImage, look: &str, ink: Option<&str>, side: u32) -> RgbaImage { let l = look_of(look).unwrap_or(0); let k = ink.unwrap_or(LOOKS[l].ink); let px = Photo::new(p, p.width() as usize, p.height() as usize).unwrap(); RgbaImage::from_raw(side, side, dress(l, warren_face::ink_of(k), &px, side as usize)).unwrap() }
fn round(p: &RgbaImage, side: u32) -> RgbaImage { let mut o = imageops::resize(p, side, side, imageops::FilterType::Triangle); let r = side as f32 / 2.0; for (x, y, p) in o.enumerate_pixels_mut() { let k = (r - (x as f32 + 0.5 - r).hypot(y as f32 + 0.5 - r)).clamp(0.0, 1.0); for c in 0..3 { p[c] = (p[c] as f32 * k + 250.0 * (1.0 - k)) as u8; } } o }
fn sheet(rows: &[Vec<RgbaImage>], gap: u32) -> RgbaImage { let w = rows.iter().map(|r| r.iter().map(|i| i.width() + gap).sum::<u32>()).max().unwrap_or(1) + gap; let h = rows.iter().map(|r| r.iter().map(|i| i.height()).max().unwrap_or(0) + gap).sum::<u32>() + gap; let mut o = RgbaImage::from_pixel(w, h, Rgba([250, 250, 250, 255])); let mut y = gap; for r in rows { let mut x = gap; for i in r { imageops::overlay(&mut o, i, x as i64, y as i64); x += i.width() + gap; } y += r.iter().map(|i| i.height()).max().unwrap_or(0) + gap; } o }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let out = Path::new(a.first().expect("where to")); std::fs::create_dir_all(out).unwrap(); let rest = &a[1..];
    if rest.first().is_some_and(|r| r == "--looks") {
        let p = image::open(&rest[1]).unwrap().to_rgba8(); let some: Vec<&str> = if rest.len() > 2 { rest[2..].iter().map(|s| s.as_str()).collect() } else { LOOKS.iter().map(|l| l.id).collect() }; let t = Instant::now(); let all: Vec<RgbaImage> = some.iter().map(|l| worn(&p, l, None, 320)).collect(); println!("{:.1} ms a look", t.elapsed().as_secs_f32() * 1000.0 / some.len() as f32);
        let rows: Vec<Vec<RgbaImage>> = all.chunks(6).map(|r| r.to_vec()).collect(); sheet(&rows, 10).save(out.join("looks.png")).unwrap(); let inks: Vec<RgbaImage> = INKS.iter().map(|k| worn(&p, some[0], Some(k.id), 320)).collect(); sheet(&inks.chunks(5).map(|r| r.to_vec()).collect::<Vec<_>>(), 10).save(out.join("inks.png")).unwrap(); return;
    }
    let every: Vec<(&str, fn() -> Art)> = FILES.iter().flat_map(|f| f.iter().copied()).collect(); let show = rest.first().is_some_and(|r| r == "--all"); let some: Vec<_> = every.iter().filter(|e| show || rest.is_empty() || rest.iter().any(|r| r == e.0)).collect();
    let mut rows = vec![]; let mut one = vec![];
    for (n, (id, f)) in some.iter().enumerate() {
        let t = Instant::now(); let p = make(&f()); p.save(out.join(format!("{id}.png"))).unwrap(); println!("{id} {:.1} s", t.elapsed().as_secs_f32());
        if show { let l = &LOOKS[n % 9]; one.push(worn(&p, l.id, None, 240)); } else { let big = imageops::resize(&p, 240, 240, imageops::FilterType::Triangle); let dots = worn(&p, "dots", None, 480); let small = sheet(&[vec![round(&dots, 48), round(&worn(&p, "screen", None, 320), 48)], vec![round(&p, 48), round(&worn(&p, "print", None, 320), 48)]], 8); rows.push(vec![big, imageops::resize(&dots, 240, 240, imageops::FilterType::Triangle), worn(&p, "lines", None, 240), worn(&p, "screen", None, 240), worn(&p, "chrome", None, 240), small]); }
    }
    if show { sheet(&one.chunks(9).map(|r| r.to_vec()).collect::<Vec<_>>(), 8).save(out.join("all.png")).unwrap(); } else { sheet(&rows, 8).save(out.join("sheet.png")).unwrap(); }
}
