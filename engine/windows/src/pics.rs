//! Pictures: read, turned the right way up, no larger than they are seen, in the colours a screen takes. Off the main thread, all of it.
use image::{DynamicImage, ImageDecoder, ImageReader, RgbaImage, imageops::{self, FilterType}, metadata::Orientation};
use std::{io::Cursor, path::Path, sync::{Arc, Mutex, mpsc}};

pub struct Pic { pub w: u32, pub h: u32, pub px: Vec<u8> }

/// A few hands for what takes long. The rest of the machine is for whatever else somebody has open.
#[derive(Clone)]
pub struct Hands(mpsc::Sender<Box<dyn FnOnce() + Send>>);
impl Hands {
    pub fn new() -> Hands {
        let (to, jobs) = mpsc::channel::<Box<dyn FnOnce() + Send>>(); let jobs = Arc::new(Mutex::new(jobs));
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4)) { let jobs = jobs.clone(); std::thread::spawn(move || loop { let Ok(job) = jobs.lock().unwrap_or_else(|e| e.into_inner()).recv() else { return }; job(); }); }
        Hands(to)
    }
    pub fn take(&self, job: impl FnOnce() + Send + 'static) { let _ = self.0.send(Box::new(job)); }
}

/// Files come from anywhere, and whoever reads them may stumble over one that is damaged: that is no picture (or no song), and not the end of
/// Warren. Whatever else falls ends it, see `main`.
pub fn careful<T>(f: impl FnOnce() -> Option<T>) -> Option<T> { let was = CAREFUL.replace(true); let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); CAREFUL.set(was); r.ok().flatten() }
thread_local! { static CAREFUL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
pub fn is_careful() -> bool { CAREFUL.get() }

/// The picture in these bytes, its longer side `max` at most; `None`: dot for dot, as the parts of a page must meet to the pixel.
pub fn read(bytes: &[u8], max: Option<u32>) -> Option<Pic> { careful(|| pic(any(bytes)?, max)) }
fn pic(mut i: RgbaImage, max: Option<u32>) -> Option<Pic> {
    if let Some(m) = max { i = roomy(i, m); }
    let (w, h) = i.dimensions(); let mut px = i.into_raw();
    // see-through pixels carry less colour: what the painter expects
    for p in px.chunks_exact_mut(4) { let a = u16::from(p[3]); if a < 255 { for c in &mut p[..3] { *c = ((u16::from(*c) * a + 127) / 255) as u8; } } }
    Some(Pic { w, h, px })
}
fn open(bytes: &[u8]) -> Option<RgbaImage> {
    let mut d = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?.into_decoder().ok()?; let (w, h) = d.dimensions(); if u64::from(w) * u64::from(h) > 120_000_000 { return None; }
    let (icc, turn) = (d.icc_profile().ok().flatten(), d.orientation().unwrap_or(Orientation::NoTransforms));
    let mut i = DynamicImage::from_decoder(d).ok()?; i.apply_orientation(turn); let mut i = i.into_rgba8(); if let Some(icc) = icc { to_srgb(&mut i, &icc); } Some(i)
}
/// A phone's camera writes in more colours than sRGB, and says so in the file. Taken as they are they come out dull.
fn to_srgb(i: &mut RgbaImage, icc: &[u8]) {
    use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};
    let Ok(from) = ColorProfile::new_from_slice(icc) else { return }; if from.color_space != DataColorSpace::Rgb { return; }
    let Ok(t) = from.create_transform_8bit(Layout::Rgba, &ColorProfile::new_srgb(), Layout::Rgba, TransformOptions::default()) else { return };
    let row = i.width() as usize * 4; let mut out = vec![0; row]; for r in i.as_mut().chunks_exact_mut(row) { if t.transform(r, &mut out).is_ok() { r.copy_from_slice(&out); } }
}
/// No larger than `max` on its longer side; but of one that is far longer than wide (a conversation of ten screens in one picture) the shorter side keeps 900, or it would be a stripe nobody can read, as long as a graphics card takes it. The same in apple/shell/Clean.swift and web/site/photo.js.
fn roomy(i: RgbaImage, max: u32) -> RgbaImage { let (w, h) = i.dimensions(); let long = (900 * u64::from(w.max(h)) / u64::from(w.min(h).max(1))).clamp(u64::from(max), 8192) as u32; shrink(i, long) }
/// Halved, thirded… by plain averages while it is far too large, then the rest of the way with a filter that keeps edges.
fn shrink(i: RgbaImage, max: u32) -> RgbaImage {
    let (w, h) = i.dimensions(); let long = w.max(h); if long <= max { return i; }
    let to = |v: u32| ((u64::from(v) * u64::from(max) + u64::from(long) / 2) / u64::from(long)).max(1) as u32; let (tw, th) = (to(w), to(h));
    let n = (long / (max * 2)).max(1); let i = if n < 2 { i } else {
        let (nw, nh) = ((w / n).max(1), (h / n).max(1)); let src = i.as_raw(); let (row, k) = (w as usize * 4, (n * n) as u32);
        RgbaImage::from_fn(nw, nh, |x, y| { let mut s = [0u32; 4]; for dy in 0..n { let at = (y * n + dy) as usize * row + (x * n) as usize * 4; for p in src[at..at + n as usize * 4].chunks_exact(4) { let a = u32::from(p[3]); for c in 0..3 { s[c] += u32::from(p[c]) * a; } s[3] += a; } } let a = s[3].max(1); image::Rgba([((s[0] + a / 2) / a) as u8, ((s[1] + a / 2) / a) as u8, ((s[2] + a / 2) / a) as u8, ((s[3] + k / 2) / k) as u8]) })
    };
    imageops::resize(&i, tw, th, FilterType::CatmullRom)
}

/// How long the longer side of a photo is that leaves this machine.
const SENT: u32 = 1600;
fn any(bytes: &[u8]) -> Option<RgbaImage> { open(bytes).or_else(|| crate::apart::read(&std::env::current_exe().ok()?, bytes)) }
/// Keeps a copy of somebody's photo, small enough to be quick, and of one that moves its frames beside it. Gives back its name.
pub fn keep(bytes: &[u8], home: &Path) -> Option<String> { careful(|| { let k = save(roomy(any(bytes)?, SENT), home)?; if let Some(g) = gif(bytes) { crate::write(&home.join(format!("{k}.gif")), &g).ok()?; } Some(k) }) }
/// Its name, and how it is shaped, for its place to be right before it is painted.
pub fn shaped(k: String, home: &Path) -> String { match image::image_dimensions(home.join(format!("{k}.jpg"))) { Ok((w, h)) if h > 0 => format!("{k}#{:.4}", w as f32 / h as f32), _ => k } }
/// The same for one that was pasted: its pixels.
pub fn keep_raw(w: usize, h: usize, px: Vec<u8>, home: &Path) -> Option<String> { careful(|| save(roomy(RgbaImage::from_raw(w as u32, h as u32, px)?, SENT), home)) }

/// What was painted here, this large, as a JPEG this good.
pub fn card(px: Vec<u8>, [w, h]: [u32; 2], good: u8) -> Option<Vec<u8>> {
    let i = image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(w, h, px)?).into_rgb8(); let mut out = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, good).encode_image(&i).ok()?; Some(out)
}

/// What a picture is sent as, and its kind: every upload goes through here. A camera writes into a photo where it was taken, by whom and
/// with what; none of that leaves this machine. A photo is turned upright and written anew, unless it is one of ours and says nothing
/// but its picture; one that moves keeps its frames and how often they go round. `most`: how many bytes the server takes.
pub fn to_send(bytes: &[u8], most: usize) -> Option<(Vec<u8>, &'static str)> { careful(|| sendable(bytes, most)) }
fn sendable(bytes: &[u8], most: usize) -> Option<(Vec<u8>, &'static str)> {
    if let Some(g) = gif(bytes).filter(|g| g.len() <= most) { return Some((g, "gif")); } if says_nothing(bytes) && bytes.len() <= most { return Some((bytes.to_vec(), "jpeg")); }
    let mut i = roomy(any(bytes)?, SENT); loop { let j = jpeg(i.clone())?; if j.len() <= most { return Some((j, "jpeg")); } let long = i.width().max(i.height()); if long < 200 { return None; } i = shrink(i, long * 3 / 4); }
}
/// Only this piece of a photo (from its left, its top, how wide and how high, each 0 to 1), drawn anew.
pub fn piece(bytes: &[u8], c: [f32; 4]) -> Option<(Vec<u8>, &'static str)> { careful(|| {
    let i = any(bytes)?; let (w, h) = (i.width() as f32, i.height() as f32); let (x, y) = (((c[0] * w).round().max(0.0) as u32).min(i.width() - 1), ((c[1] * h).round().max(0.0) as u32).min(i.height() - 1));
    let i = image::imageops::crop_imm(&i, x, y, ((c[2] * w).round().max(1.0) as u32).min(i.width() - x), ((c[3] * h).round().max(1.0) as u32).min(i.height() - y)).to_image(); let long = i.width().max(i.height()); Some((jpeg(if long > 1024 { shrink(i, 1024) } else { i })?, "jpeg"))
}) }
/// Is this a JPEG with nothing in it but the picture? No notes of a camera (EXIF, XMP and their like), no comment, nothing after its end.
fn says_nothing(b: &[u8]) -> bool {
    if b.get(..2) != Some(&[0xff, 0xd8]) { return false; } let mut at = 2;
    loop {
        let Some(&[0xff, m]) = b.get(at..at + 2) else { return false }; if m == 0xd9 { return at + 2 == b.len(); } let Some(n) = b.get(at + 2..at + 4).map(|n| usize::from(u16::from_be_bytes([n[0], n[1]]))) else { return false };
        // the frame of the file, without a small picture in it; tables; the picture
        if !(matches!(m, 0xc0..=0xcf | 0xda | 0xdb | 0xdd) || (m == 0xe0 && n == 16) || (m == 0xee && n == 14)) || n < 2 { return false; } at += 2 + n;
        if m == 0xda { while let Some(w) = b.get(at..at + 2) { if w[0] == 0xff && !matches!(w[1], 0 | 0xd0..=0xd7) { break; } at += 1; } }
    }
}
/// A GIF with its frames, their times and how often they go round, and nothing else that was written in it.
fn gif(b: &[u8]) -> Option<Vec<u8>> {
    if !matches!(b.get(..6)?, b"GIF87a" | b"GIF89a") { return None; } let table = |f: u8| if f & 0x80 != 0 { 3 << ((f & 7) + 1) } else { 0 }; let mut at = 13 + table(*b.get(10)?); let mut out = b.get(..at)?.to_vec(); let mut time: &[u8] = &[]; let mut frames = 0;
    // a row of pieces, each with its length before it, up to an empty one
    let row = |mut i: usize| -> Option<usize> { loop { let n = usize::from(*b.get(i)?); i += 1 + n; if n == 0 { return Some(i); } } };
    loop {
        match *b.get(at)? {
            0x2c => { let to = row(at + 10 + table(*b.get(at + 9)?) + 1)?; out.extend(std::mem::take(&mut time)); out.extend(b.get(at..to)?); (at, frames) = (to, frames + 1); }
            0x21 => { let to = row(at + 2)?; match *b.get(at + 1)? { 0xf9 => time = b.get(at..to)?, 0xff if matches!(b.get(at + 2..at + 14)?, b"\x0bNETSCAPE2.0" | b"\x0bANIMEXTS1.0") && b.get(at + 14..at + 16)? == [3, 1] => { out.extend(b.get(at..at + 18)?); out.push(0); } 0x01 => time = &[], _ => {} } at = to; }
            0x3b => break, _ => return None
        }
    }
    out.push(0x3b); (frames > 0).then_some(out)
}
fn jpeg(mut i: RgbaImage) -> Option<Vec<u8>> {
    // a JPEG has no see-through: paper shows there
    for p in i.pixels_mut() { let a = u32::from(p[3]); if a < 255 { for c in 0..3 { p[c] = ((u32::from(p[c]) * a + 255 * (255 - a) + 127) / 255) as u8; } p[3] = 255; } }
    let mut out = vec![]; DynamicImage::ImageRgba8(i).into_rgb8().write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88)).ok()?; Some(out)
}
fn save(i: RgbaImage, home: &Path) -> Option<String> { let key = format!("my-{}", crate::random()); crate::write(&home.join(format!("{key}.jpg")), &jpeg(i)?).ok()?; Some(key) }

#[cfg(test)] mod tests {
    use super::*;
    fn png(i: &RgbaImage) -> Vec<u8> { let mut b = vec![]; i.write_to(&mut Cursor::new(&mut b), image::ImageFormat::Png).unwrap(); b }
    #[test] fn a_picture_is_no_larger_than_asked_and_keeps_its_shape() {
        let i = RgbaImage::from_fn(3000, 2000, |x, _| image::Rgba([if x < 1500 { 255 } else { 0 }, 0, 0, 255])); let p = read(&png(&i), Some(1400)).unwrap(); assert_eq!((p.w, p.h), (1400, 933)); assert_eq!(&p.px[..4], &[255, 0, 0, 255]); assert_eq!(&p.px[1399 * 4..1400 * 4], &[0, 0, 0, 255]);
        let p = read(&png(&i), None).unwrap(); assert_eq!((p.w, p.h), (3000, 2000)); let tall = RgbaImage::new(3, 9000); assert_eq!(shrink(tall, 1400).dimensions(), (1, 1400));
        // what is far longer than wide can still be read, and never is longer than can be painted
        assert_eq!([(1170, 5064), (240, 9000), (4000, 900), (3000, 2000)].map(|(w, h)| roomy(RgbaImage::new(w, h), 1400).dimensions()), [(900, 3895), (218, 8192), (4000, 900), (1400, 933)]);
    }
    #[test] fn see_through_pixels_carry_less_colour() { let i = RgbaImage::from_pixel(2, 2, image::Rgba([200, 100, 0, 128])); assert_eq!(&read(&png(&i), None).unwrap().px[..4], &[100, 50, 0, 128]); }
    #[test] fn a_phone_held_upright_gives_an_upright_photo() {
        // a JPEG with the note cameras leave: turn me a quarter to the right
        let mut b = vec![]; DynamicImage::ImageRgb8(image::RgbImage::from_fn(40, 20, |x, _| image::Rgb([if x < 20 { 250 } else { 5 }; 3]))).write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 95)).unwrap();
        let exif: &[u8] = &[0xff, 0xe1, 0, 34, b'E', b'x', b'i', b'f', 0, 0, b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0]; let mut t = b[..2].to_vec(); t.extend(exif); t.extend(&b[2..]);
        let p = read(&t, None).unwrap(); assert_eq!((p.w, p.h), (20, 40)); assert!(p.px[0] > 200 && p.px[p.px.len() - 4] < 50, "its left side is up now");
    }
    #[test] fn a_photo_somebody_adds_is_kept_small() { let d = std::env::temp_dir().join(crate::random()); std::fs::create_dir_all(&d).unwrap(); for (from, to) in [((2800, 2100), (1600, 1200)), /* twice as wide as high is long already: its short side stays 900 */ ((2800, 1400), (1800, 900))] { let k = keep(&png(&RgbaImage::from_pixel(from.0, from.1, image::Rgba([0, 0, 0, 0]))), &d).unwrap(); let p = read(&std::fs::read(d.join(k + ".jpg")).unwrap(), None).unwrap(); assert_eq!((p.w, p.h), to); assert!(p.px[0] > 250, "nothing becomes paper"); } std::fs::remove_dir_all(d).unwrap(); }
    #[test] fn a_damaged_file_is_no_picture_and_not_the_end() {
        assert_eq!(careful(|| -> Option<u8> { panic!("a reader stumbled") }), None); assert!(!is_careful()); assert_eq!(careful(|| Some(7)), Some(7));
        let i = RgbaImage::from_fn(60, 40, |x, y| image::Rgba([(x * 4) as u8, (y * 6) as u8, (x * y) as u8, 255])); let d = std::env::temp_dir().join(crate::random()); std::fs::create_dir_all(&d).unwrap();
        for f in [image::ImageFormat::Png, image::ImageFormat::Jpeg, image::ImageFormat::Gif, image::ImageFormat::WebP, image::ImageFormat::Bmp] {
            let mut b = vec![]; if f == image::ImageFormat::Jpeg { DynamicImage::ImageRgba8(i.clone()).into_rgb8().write_to(&mut Cursor::new(&mut b), f) } else { i.write_to(&mut Cursor::new(&mut b), f) }.unwrap(); assert!(open(&b).is_some(), "{f:?}");
            for k in 0..200usize { let mut t = b.clone(); for j in 0..1 + k % 5 { let at = (k * 7919 + j * 104_729) % t.len(); t[at] = t[at].wrapping_add((k * 31 + j) as u8 | 1); } if k % 7 == 0 { t.truncate(t.len() * (k % 90 + 5) / 100); } let _ = (careful(|| open(&t)), careful(|| Some(gif(&t))), careful(|| Some(says_nothing(&t)))); }
        }
        std::fs::remove_dir_all(d).unwrap();
    }
    fn has(b: &[u8], what: &[u8]) -> bool { b.windows(what.len()).any(|w| w == what) }
    #[test] fn where_a_photo_was_taken_is_never_sent() {
        // what a phone writes: held upright, a place (made up: 1 N 2 E), the same once more in words, a comment, and a film behind the end
        let mut b = vec![]; DynamicImage::ImageRgb8(image::RgbImage::from_fn(40, 20, |x, _| image::Rgb([if x < 20 { 250 } else { 5 }; 3]))).write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 95)).unwrap();
        let e = |tag: u16, kind: u16, n: u32, v: u32| [tag.to_le_bytes().to_vec(), kind.to_le_bytes().to_vec(), n.to_le_bytes().to_vec(), v.to_le_bytes().to_vec()].concat(); let deg = |d: u32| [d, 1, 0, 1, 0, 1].map(u32::to_le_bytes).concat();
        let tiff = [b"II*\0\x08\0\0\0".to_vec(), vec![2, 0], e(0x112, 3, 1, 6), e(0x8825, 4, 1, 38), vec![0; 4], vec![4, 0], e(1, 2, 2, u32::from(b'N')), e(2, 5, 3, 92), e(3, 2, 2, u32::from(b'E')), e(4, 5, 3, 116), vec![0; 4], deg(1), deg(2)].concat();
        let part = |m: u8, d: &[u8]| [&[0xff, m], ((d.len() + 2) as u16).to_be_bytes().as_slice(), d].concat(); let t = [b[..2].to_vec(), part(0xe1, &[b"Exif\0\0", tiff.as_slice()].concat()), part(0xe1, b"http://ns.adobe.com/xap/1.0/\0<x exif:GPSLatitude='1,0N'/>"), part(0xfe, b"at home"), b[2..].to_vec(), b"ftypmp42 a film".to_vec()].concat();
        assert!(has(&t, &deg(1)) && !says_nothing(&t)); let d = std::env::temp_dir().join(crate::random()); std::fs::create_dir_all(&d).unwrap(); let k = keep(&t, &d).unwrap(); let kept = std::fs::read(d.join(k + ".jpg")).unwrap(); std::fs::remove_dir_all(d).unwrap();
        // whichever way it comes: as it is, or kept first
        for s in [to_send(&t, 1 << 20).unwrap(), to_send(&kept, 1 << 20).unwrap()] {
            assert_eq!(s.1, "jpeg"); for w in [b"Exif".as_slice(), b"ns.adobe.com", b"GPS", b"at home", b"ftyp", &deg(1)] { assert!(!has(&s.0, w), "{w:?} is still in it"); } assert!(says_nothing(&s.0)); let p = read(&s.0, None).unwrap(); assert_eq!((p.w, p.h), (20, 40)); assert!(p.px[0] > 200 && p.px[p.px.len() - 4] < 50, "upright");
        }
        assert_eq!(to_send(&kept, 1 << 20).unwrap().0, kept, "one of ours is not written twice"); let big = png(&RgbaImage::from_fn(900, 900, |x, y| image::Rgba([(x * y) as u8, (x * 7) as u8, (y * 13) as u8, 255]))); assert!(to_send(&big, 60_000).unwrap().0.len() <= 60_000, "never more than the server takes"); assert!(to_send(b"something else", 1 << 20).is_none());
    }
    #[test] fn a_gif_keeps_its_frames_and_nothing_else() {
        use image::{AnimationDecoder, Delay, Frame, codecs::gif::{GifDecoder, GifEncoder, Repeat}}; let mut b = vec![]; { let mut g = GifEncoder::new(&mut b); g.set_repeat(Repeat::Finite(3)).unwrap(); for n in 0..3u8 { g.encode_frame(Frame::from_parts(RgbaImage::from_pixel(8, 6, image::Rgba([n * 80, 0, 0, 255])), 0, 0, Delay::from_numer_denom_ms(120, 1))).unwrap(); } }
        let end = b.len() - 1; let t = [&b[..end], b"\x21\xfe\x07at home\0", b"\x21\xff\x0bXMP DataXMP\x05GPS 1\0", &b[end..], b"after the end"].concat(); let (s, kind) = to_send(&t, 1 << 20).unwrap(); assert_eq!(kind, "gif"); for w in [b"at home".as_slice(), b"XMP", b"GPS", b"after"] { assert!(!has(&s, w)); } assert!(has(&s, b"NETSCAPE2.0\x03\x01\x03\0"), "three times round");
        let f = GifDecoder::new(Cursor::new(&s)).unwrap().into_frames().collect_frames().unwrap(); assert_eq!((f.len(), f[2].delay().numer_denom_ms().0, f[2].buffer().get_pixel(3, 3)[0]), (3, 120, 160)); assert!(gif(&t[..60]).is_none() && gif(b"GIF89a").is_none()); assert_eq!(to_send(&t, 40).map(|s| s.1), None, "too much even as a still"); 
    }
}
