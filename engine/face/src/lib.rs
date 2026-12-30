//! Faces with a manner. A picture (somebody's own photo, one of ours, one their AI drew) goes in, and comes out the way a look has it: one-bit dots, a
//! blue screen photographed too close, a night camera, a print in two inks. The app does it on the spot, so every look is seen on one's own picture at
//! once; the Worker does it for good (../../worker/face), with the same lines, so what was chosen is what everybody sees.
//!
//!   dress(look, colour, &Photo, side)  ->  RGBA, `side` by `side`
//!
//! A look only ever sees how light a point is (`Tone`), and the picture's own colours where it wants them. Everything is counted in cells across the
//! picture and not in pixels: small or large it is the same picture.
#![forbid(unsafe_code)]
mod looks;
mod tone;
pub use looks::{LOOKS, Look};
pub use tone::{Photo, Tone};

/// The colours a look may be had in: its name in an address, the ground, what is drawn on it, and a second ink.
pub struct Ink { pub id: &'static str, pub paper: [u8; 3], pub ink: [u8; 3], pub too: [u8; 3] }
const fn ink(id: &'static str, paper: u32, ink: u32, too: u32) -> Ink { const fn c(v: u32) -> [u8; 3] { [(v >> 16) as u8, (v >> 8) as u8, v as u8] } Ink { id, paper: c(paper), ink: c(ink), too: c(too) } }
/// The first is what one gets who chose none.
pub const INKS: [Ink; 10] = [
    ink("ink", 0x101012, 0xf4f4f2, 0x8a8a90), ink("paper", 0xf4f2ec, 0x141414, 0x8d8a82), ink("blue", 0x0a18c8, 0xe9f0ff, 0x7fa2ff), ink("ice", 0x050b1e, 0x9fd0ff, 0x2f6bff), ink("green", 0x03130a, 0x5dff9b, 0x12a150),
    ink("lime", 0xc6f432, 0x10130a, 0x5b7a00), ink("pink", 0xffc4dd, 0xc3125f, 0xff5fa2), ink("red", 0x140304, 0xff4a3d, 0xa3120c), ink("orange", 0xf4511e, 0x1a0803, 0xffd2b8), ink("violet", 0x12062e, 0xc9a6ff, 0x7a3cff),
];
/// The number a colour has. What nobody knows is the first.
pub fn ink_of(id: &str) -> usize { INKS.iter().position(|k| k.id == id).unwrap_or(0) }
pub fn look_of(id: &str) -> Option<usize> { LOOKS.iter().position(|l| l.id == id) }

/// The largest that is made: a face is never shown larger.
pub const MOST: usize = 640;
pub fn dress(look: usize, colour: usize, p: &Photo, side: usize) -> Vec<u8> {
    let side = side.clamp(16, MOST); let l = &LOOKS[look.min(LOOKS.len() - 1)]; let mut out = vec![255u8; side * side * 4];
    (l.draw)(&mut looks::Sheet { px: &mut out, side }, &INKS[colour.min(INKS.len() - 1)], p); out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ramp(n: usize) -> Vec<u8> { (0..n * n).flat_map(|i| { let v = if (n / 4..n / 2).contains(&(i / n)) && i % n > n / 2 { 20 } else { ((i % n) * 255 / n) as u8 }; [v, v / 2, 255 - v, 255] }).collect() }
    #[test] fn every_look_paints_everything_and_is_the_same_twice() {
        let px = ramp(90); let p = Photo::new(&px, 90, 90).unwrap();
        for (n, l) in LOOKS.iter().enumerate() { for c in 0..INKS.len() { let a = dress(n, c, &p, 160); assert_eq!(a.len(), 160 * 160 * 4); assert!(a.chunks_exact(4).all(|p| p[3] == 255), "{}", l.id); assert_eq!(a, dress(n, c, &p, 160)); let first = &a[..4]; assert!(a.chunks_exact(4).any(|p| p != first), "{} is one colour", l.id); } }
    }
    #[test] fn what_is_no_picture_is_none() { assert!(Photo::new(&[], 0, 0).is_none()); assert!(Photo::new(&[0; 7], 2, 1).is_none()); assert!(Photo::new(&[0; 8], 2, 1).is_some()); }
    #[test] fn any_shape_and_any_size_is_taken() { for (w, h) in [(1, 1), (1, 400), (400, 1), (3, 5), (640, 360)] { let px = vec![90u8; w * h * 4]; let p = Photo::new(&px, w, h).unwrap(); for n in 0..LOOKS.len() { for s in [0, 16, 41, 2000] { assert_eq!(dress(n, 99, &p, s).len(), s.clamp(16, MOST).pow(2) * 4); } } } assert!(look_of("dots").is_some() && look_of("").is_none()); }
    #[test] fn names_are_what_an_address_takes() { for id in LOOKS.iter().map(|l| l.id).chain(INKS.iter().map(|k| k.id)) { assert!(!id.is_empty() && id.len() <= 12 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()), "{id}"); } }
}
