//! The looks as the Worker calls them: build.sh makes ../../worker/face/face.wasm of this. A picture is written into `room`, `dress` answers with where the
//! finished one lies, and both are given back.
use warren_face::{LOOKS, MOST, Photo, dress as put_on};

#[unsafe(no_mangle)] pub extern "C" fn room(n: usize) -> *mut u8 { Box::into_raw(vec![0u8; n].into_boxed_slice()) as *mut u8 }
/// # Safety
/// `p` came from `room(n)` or, with `n` = side x side x 4, from `dress`, and is given back once.
#[unsafe(no_mangle)] pub unsafe extern "C" fn done(p: *mut u8, n: usize) { drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n)) }); }
/// Nothing (0) for what is no picture or no look.
/// # Safety
/// `p` points at `w` x `h` x 4 bytes from `room`.
#[unsafe(no_mangle)] pub unsafe extern "C" fn dress(p: *const u8, w: usize, h: usize, look: usize, ink: usize, side: usize) -> *mut u8 {
    if p.is_null() || look >= LOOKS.len() || !(16..=MOST).contains(&side) { return std::ptr::null_mut(); } let Some(n) = w.checked_mul(h).and_then(|n| n.checked_mul(4)) else { return std::ptr::null_mut() };
    let px = unsafe { std::slice::from_raw_parts(p, n) }; let Some(photo) = Photo::new(px, w, h) else { return std::ptr::null_mut() }; Box::into_raw(put_on(look, ink, &photo, side).into_boxed_slice()) as *mut u8
}
