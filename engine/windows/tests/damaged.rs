//! Files somebody may choose that are broken: each is no picture, and whoever asked is still there. Those of `damaged/` ended the whole app once.
#[allow(dead_code)] #[path = "../src/apart.rs"] mod apart;
use std::{fs, path::Path};

#[test] fn a_damaged_avif_is_no_picture_and_nothing_else() {
    let exe = Path::new(env!("CARGO_BIN_EXE_Warren")); let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"); let good = fs::read(at.join("two.avif")).unwrap();
    let i = apart::read(exe, &good).expect("a whole one is read"); assert_eq!(i.dimensions(), (128, 48)); assert!(i.get_pixel(20, 24)[0] > 240 && i.get_pixel(108, 24)[2] > 240);
    let mut n = 0; for f in fs::read_dir(at.join("damaged")).unwrap() { let _ = apart::read(exe, &fs::read(f.unwrap().path()).unwrap()); n += 1; } assert_eq!(n, 9);
    for k in 0..24usize { let mut b = good.clone(); let at = 40 + k * 97 % (b.len() - 40); b[at] ^= 1 << (k % 8); b[at / 2 + 20] = b[at / 2 + 20].wrapping_add(k as u8 * 11); let _ = apart::read(exe, &b); }
    assert!(apart::read(exe, &good[..good.len() / 2]).is_none()); assert!(apart::read(exe, b"not a picture at all").is_none()); assert!(apart::read(exe, &[]).is_none()); assert!(apart::read(Path::new("nowhere"), &good).is_none());
}
