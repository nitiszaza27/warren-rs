//! A picture that only the system's own readers or rav1d understand (HEIC, TIFF, AVIF) is read by another Warren, which does nothing else and
//! is gone afterwards. A damaged file can end those in ways nothing inside one program gets over: rav1d is called through C's doors, and a
//! panic may not pass through one; what Windows' readers do is their own business. So it ends that one, and here it is no picture.
use image::RgbaImage;
use std::{io::{Read, Write}, path::Path, process::{Command, Stdio}, sync::mpsc::{self, RecvTimeoutError}, time::Duration};

/// What the other one is started with.
pub const WORD: &str = "--picture";
/// Nobody waits longer for a picture.
const LONG: Duration = Duration::from_secs(20);
const MOST: u64 = 120_000_000;

pub fn read(exe: &Path, bytes: &[u8]) -> Option<RgbaImage> {
    let mut c = Command::new(exe).arg(WORD).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?; let (mut to, from) = (c.stdin.take()?, c.stdout.take()?);
    let (done, wait) = mpsc::channel::<()>(); let end = std::thread::spawn(move || { if wait.recv_timeout(LONG) == Err(RecvTimeoutError::Timeout) { let _ = c.kill(); } c.wait().is_ok_and(|s| s.success()) });
    let mut out = vec![]; let all = to.write_all(bytes).is_ok(); drop(to); let _ = from.take(MOST * 4 + 8).read_to_end(&mut out); drop(done); if !end.join().unwrap_or(false) || !all || out.len() < 8 { return None; }
    let px = out.split_off(8); let n = |i: usize| u32::from_le_bytes([out[i], out[i + 1], out[i + 2], out[i + 3]]); (px.len() as u64 == u64::from(n(0)) * u64::from(n(4)) * 4).then(|| RgbaImage::from_raw(n(0), n(4), px))?
}
/// The other one: the file comes in, how wide and high it is and its pixels go out. Whatever goes wrong, it ends without a word.
pub fn serve(decode: impl FnOnce(&[u8]) -> Option<RgbaImage>) -> ! {
    std::panic::set_hook(Box::new(|_| std::process::exit(3))); let mut b = vec![]; let i = std::io::stdin().take(200 << 20).read_to_end(&mut b).ok().and_then(|_| decode(&b)).filter(|i| u64::from(i.width()) * u64::from(i.height()) <= MOST);
    let Some(i) = i else { std::process::exit(2) }; let mut o = std::io::stdout().lock(); let ok = o.write_all(&[i.width().to_le_bytes(), i.height().to_le_bytes()].concat()).and_then(|()| o.write_all(i.as_raw())).and_then(|()| o.flush()).is_ok(); std::process::exit(i32::from(!ok))
}
