//! AVIF, for a Windows that cannot read it by itself: the box around the picture (avif-parse) and the picture in it (rav1d, dav1d in Rust, called the way dav1d is).
use image::RgbaImage;
use rav1d::{include::dav1d::{data::Dav1dData, dav1d::Dav1dSettings, headers::{DAV1D_PIXEL_LAYOUT_I400, DAV1D_PIXEL_LAYOUT_I420, DAV1D_PIXEL_LAYOUT_I444}, picture::Dav1dPicture}, src::lib::{dav1d_close, dav1d_data_create, dav1d_data_unref, dav1d_default_settings, dav1d_get_picture, dav1d_open, dav1d_picture_unref, dav1d_send_data}};
use std::{mem::MaybeUninit, ptr::NonNull};

pub fn read(bytes: &[u8]) -> Option<RgbaImage> {
    if bytes.get(4..12)? != b"ftypavif" { return None; } let a = avif_parse::read_avif(&mut &*bytes).ok()?; let mut i = still(&a.primary_item, false)?;
    // what can be seen through is a second picture, in grey
    if let Some(m) = a.alpha_item.and_then(|m| still(&m, true)).filter(|m| m.dimensions() == i.dimensions()) { for (p, m) in i.pixels_mut().zip(m.pixels()) { p[3] = m[0]; if a.premultiplied_alpha && m[0] > 0 { for c in 0..3 { p[c] = (u32::from(p[c]) * 255 / u32::from(m[0])).min(255) as u8; } } } }
    Some(i)
}
/// One AV1 picture, its colours made ours. `grey`: only how light it is.
fn still(d: &[u8], grey: bool) -> Option<RgbaImage> {
    unsafe {
        let mut set = MaybeUninit::<Dav1dSettings>::uninit(); dav1d_default_settings(NonNull::from(&mut set).cast()); let mut set = set.assume_init(); (set.n_threads, set.max_frame_delay, set.frame_size_limit) = (2, 1, 120_000_000); let mut c = None; if dav1d_open(Some(NonNull::from(&mut c)), Some(NonNull::from(&mut set))).0 != 0 { return None; }
        let mut data = Dav1dData::default(); let to = dav1d_data_create(Some(NonNull::from(&mut data)), d.len()); let mut p = Dav1dPicture::default(); let mut got = false;
        if !to.is_null() { std::ptr::copy_nonoverlapping(d.as_ptr(), to, d.len()); if dav1d_send_data(c, Some(NonNull::from(&mut data))).0 == 0 { for _ in 0..64 { if dav1d_get_picture(c, Some(NonNull::from(&mut p))).0 == 0 { got = true; break; } } } }
        let i = if got { colours(&p, grey) } else { None }; if got { dav1d_picture_unref(Some(NonNull::from(&mut p))); } dav1d_data_unref(Some(NonNull::from(&mut data))); dav1d_close(Some(NonNull::from(&mut c))); i
    }
}
unsafe fn colours(p: &Dav1dPicture, grey: bool) -> Option<RgbaImage> {
    let (w, h, deep) = (p.p.w as usize, p.p.h as usize, p.p.bpc as u32); let (full, how) = unsafe { p.seq_hdr.map(|s| (s.as_ref().color_range != 0, s.as_ref().mtrx))? }; let none = grey || p.p.layout == DAV1D_PIXEL_LAYOUT_I400; let (sx, sy) = if p.p.layout == DAV1D_PIXEL_LAYOUT_I444 { (0, 0) } else { (1, usize::from(p.p.layout == DAV1D_PIXEL_LAYOUT_I420)) };
    // a plane's value, 0 to 1 over what it may be
    let at = |n: usize, x: usize, y: usize| -> f32 { unsafe { let b = p.data[n].unwrap_unchecked().as_ptr().cast::<u8>().offset(y as isize * p.stride[usize::from(n > 0)]); f32::from(if deep > 8 { b.cast::<u16>().add(x).read() } else { u16::from(b.add(x).read()) }) / ((1u32 << deep) - 1) as f32 } }; if p.data[0].is_none() || (!none && (p.data[1].is_none() || p.data[2].is_none())) { return None; }
    let (kr, kb) = match how { 1 => (0.2126, 0.0722), 9 | 10 => (0.2627, 0.0593), _ => (0.299, 0.114) }; let kg = 1.0 - kr - kb; let one = (255 << (deep - 8)) as f32 / ((1u32 << deep) - 1) as f32; let light = |v: f32| if full { v } else { (v / one * 255.0 - 16.0) / 219.0 }; let tint = |v: f32| if full { v - 128.0 / 255.0 * one } else { (v / one * 255.0 - 128.0) / 224.0 };
    let byte = |v: f32| (v * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    Some(RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        let (x, y) = (x as usize, y as usize); let l = at(0, x, y); if none { let v = byte(light(l)); return image::Rgba([v, v, v, 255]); } let (u, v) = (at(1, x >> sx, y >> sy), at(2, x >> sx, y >> sy)); if how == 0 { return image::Rgba([byte(light(v)), byte(light(l)), byte(light(u)), 255]); }
        let (l, u, v) = (light(l), tint(u), tint(v)); let (r, b) = (l + 2.0 * (1.0 - kr) * v, l + 2.0 * (1.0 - kb) * u); image::Rgba([byte(r), byte((l - kr * r - kb * b) / kg), byte(b), 255])
    }))
}

#[cfg(test)] mod tests {
    #[test] fn an_avif_is_read_and_something_else_is_not() {
        let d = include_bytes!("../tests/two.avif"); let i = super::read(d).expect("a picture"); assert_eq!(i.dimensions(), (128, 48)); let near = |x: u32, c: [u8; 3]| { let p = i.get_pixel(x, 24); for k in 0..3 { assert!(p[k].abs_diff(c[k]) < 12, "{p:?} is not {c:?}"); } }; near(20, [255, 0, 0]); near(108, [32, 64, 255]);
        assert!(super::read(&d[..d.len() / 2]).is_none()); assert!(super::read(b"not a picture at all").is_none()); let mut bad = d.to_vec(); for (n, b) in bad.iter_mut().enumerate().skip(300) { *b ^= (n * 37) as u8; } super::read(&bad);
    }
}
