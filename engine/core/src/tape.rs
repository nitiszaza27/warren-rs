//! A song somebody chose for their page, on machines that do not make a new file of it (the browser, Windows). It goes as it is, but without what
//! programs and shops write into one beside the sound: pictures, notes, and in a bought one the name and address of whoever bought it.
/// What may be sent: the sound, what kind of file it is, what it is called and who made it, as far as the file says so.
pub struct Tape { pub data: Vec<u8>, pub kind: &'static str, pub title: String, pub by: String }
/// How many bytes the server takes (shared/limits.ts).
pub const MOST: usize = 20 << 20;

/// `name`: what the file is called. None: this is no song that plays everywhere.
pub fn clean(d: &[u8], name: &str) -> Option<Tape> {
    let stem = name.rsplit(['/', '\\']).next().unwrap_or(name); let stem = stem.rsplit_once('.').map_or(stem, |s| s.0).trim(); let done = |data: Vec<u8>, kind, title: String, by: String| Some(Tape { data, kind, title: short(if title.is_empty() { stem } else { &title }), by: short(&by) });
    if d.get(..4) == Some(b"RIFF") && d.get(8..12) == Some(b"WAVE") { return done(wave(d)?, "wav", String::new(), String::new()); }
    if d.get(4..8) == Some(b"ftyp") { let mut v = d.to_vec(); let sound = moov(&mut v)?; return if sound { done(v, "m4a", String::new(), String::new()) } else { None }; }
    let (from, title, by) = if d.get(..3) == Some(b"ID3") { let end = 10 + safe(d.get(6..10)?); let (t, b) = said(d.get(10..end.min(d.len()))?, d[3], d[5]); (end + if d[5] & 0x10 != 0 { 10 } else { 0 }, t, b) } else { (0, String::new(), String::new()) };
    let mut to = d.len(); if to >= from + 128 && &d[to - 128..to - 125] == b"TAG" { to -= 128; } let body = d.get(from..to)?;
    // (some programs leave room between the notes and the sound)
    let at = body.iter().position(|b| *b != 0)?; let body = &body[at..]; let sound = body.len() > 4 && body[0] == 0xff && body[1] & 0xe0 == 0xe0 && body[1] & 0x06 != 0; if sound { done(body.to_vec(), "mp3", title, by) } else { None }
}
fn short(t: &str) -> String { t.chars().filter(|c| !c.is_control()).take(110).collect::<String>().trim().to_string() }
fn long(b: &[u8]) -> usize { b.iter().fold(0, |a, b| a << 8 | *b as usize) }
fn safe(b: &[u8]) -> usize { b.iter().fold(0, |a, b| a << 7 | (*b & 0x7f) as usize) }
/// The title and the maker in an MP3's notes.
fn said(mut d: &[u8], v: u8, flags: u8) -> (String, String) {
    let mut out = (String::new(), String::new()); if flags & 0x40 != 0 && v > 2 { let n = if v == 4 { safe(d.get(..4).unwrap_or(&[])) } else { long(d.get(..4).unwrap_or(&[])) + 4 }; d = d.get(n..).unwrap_or(&[]); } let (id, head) = if v == 2 { (3, 6) } else { (4, 10) };
    while d.len() > head && d[0] != 0 { let n = if v == 4 { safe(&d[4..8]) } else { long(&d[id..if v == 2 { 6 } else { 8 }]) }; let Some(body) = d.get(head..head + n) else { break }; match &d[..id] { b"TIT2" | b"TT2" => out.0 = words(body), b"TPE1" | b"TP1" => out.1 = words(body), _ => {} } d = &d[head + n..]; } out
}
fn words(b: &[u8]) -> String {
    let Some((how, b)) = b.split_first() else { return String::new() }; let wide = |b: &[u8], big: bool| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| if big { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) }).collect::<Vec<_>>());
    let t = match how { 1 => match b.get(..2) { Some([0xfe, 0xff]) => wide(&b[2..], true), Some([0xff, 0xfe]) => wide(&b[2..], false), _ => wide(b, false) }, 2 => wide(b, true), 3 => String::from_utf8_lossy(b).into_owned(),
        // (what says it is Latin is often Thai as Windows writes it)
        _ => match std::str::from_utf8(b) { Ok(t) => t.into(), Err(_) if b.iter().filter(|c| **c >= 0x80).all(|c| (0xa1..=0xfb).contains(c)) => b.iter().map(|c| if *c < 0x80 { *c as char } else { char::from_u32(0x0e00 + *c as u32 - 0xa0).unwrap_or(' ') }).collect(), Err(_) => b.iter().map(|c| *c as char).collect() } };
    t.split('\0').next().unwrap_or("").trim().to_string()
}
/// What an M4A says beside the sound is made empty where it stands, so that nothing else in it moves. False: there is a film in it, or no sound.
fn moov(d: &mut [u8]) -> Option<bool> {
    const IN: [&[u8]; 5] = [b"moov", b"trak", b"mdia", b"minf", b"stbl"]; let (mut sound, mut film) = (false, false); let mut todo = vec![(0, d.len())];
    while let Some((mut at, end)) = todo.pop() { while at + 8 <= end {
        let mut head = 8; let mut n = long(&d[at..at + 4]); if n == 1 { n = long(d.get(at + 8..at + 16)?); head = 16; } else if n == 0 { n = end - at; } if n < head || at + n > end { return None; } let kind = [d[at + 4], d[at + 5], d[at + 6], d[at + 7]];
        if &kind == b"hdlr" && n >= head + 12 { match &d[at + head + 8..at + head + 12] { b"soun" => sound = true, b"vide" => film = true, _ => {} } }
        if IN.contains(&&kind[..]) { todo.push((at + head, at + n)); } else if matches!(&kind, b"udta" | b"meta" | b"uuid") { d[at + 4..at + 8].copy_from_slice(b"free"); d[at + head..at + n].fill(0); } at += n;
    } } Some(sound && !film)
}
/// Only what it takes to play it.
fn wave(d: &[u8]) -> Option<Vec<u8>> {
    let mut v = b"RIFF\0\0\0\0WAVE".to_vec(); let mut at = 12; let mut data = false;
    while at + 8 <= d.len() { let n = u32::from_le_bytes(d[at + 4..at + 8].try_into().ok()?) as usize; let to = (at + 8).saturating_add(n).min(d.len()); if matches!(&d[at..at + 4], b"fmt " | b"data" | b"fact") { data |= &d[at..at + 4] == b"data"; v.extend(&d[at..at + 4]); v.extend(((to - at - 8) as u32).to_le_bytes()); v.extend(&d[at + 8..to]); if (to - at) % 2 == 1 { v.push(0); } } at = to + (n & 1); }
    let n = (v.len() - 8) as u32; v[4..8].copy_from_slice(&n.to_le_bytes()); data.then_some(v)
}

#[cfg(test)] mod tests {
    use super::*;
    fn frame(id: &[u8; 4], how: u8, t: &[u8]) -> Vec<u8> { let mut v = id.to_vec(); v.extend(((t.len() + 1) as u32).to_be_bytes()); v.extend([0, 0, how]); v.extend(t); v }
    fn mp3(frames: &[Vec<u8>]) -> Vec<u8> { let b = frames.concat(); let n = b.len(); let mut v = b"ID3\x03\0\0".to_vec(); v.extend([(n >> 21 & 127) as u8, (n >> 14 & 127) as u8, (n >> 7 & 127) as u8, (n & 127) as u8]); v.extend(b); v.extend([0xff, 0xfb, 0x90, 0x64]); v.extend([7; 900]); v }
    #[test] fn a_song_goes_without_the_notes_in_it() {
        let d = mp3(&[frame(b"TIT2", 1, &[0xff, 0xfe, 0x40, 0x0e, 0x1e, 0x0e]), frame(b"TPE1", 0, b"Nun"), frame(b"COMM", 0, b"bought by somebody@example.com"), frame(b"APIC", 0, &[9; 400])]); let t = clean(&d, "x.mp3").expect("a song"); assert_eq!((t.title.as_str(), t.by.as_str(), t.kind), ("เพ", "Nun", "mp3")); assert_eq!(t.data.len(), 904, "the sound and nothing else");
        // Thai as Windows used to write it, and the notes at the end
        let mut d = mp3(&[frame(b"TIT2", 0, &[0xe0, 0xbe, 0xc5, 0xa7])]); d.extend(b"TAG"); d.extend([65; 125]); let t = clean(&d, "x.mp3").expect("a song"); assert_eq!((t.title.as_str(), t.data.len()), ("เพลง", 904));
        assert_eq!(clean(&[&[0xff, 0xfb, 0x90, 0x64][..], &[1; 50]].concat(), "C:\\songs\\a night.mp3").expect("without notes").title, "a night");
    }
    #[test] fn a_bought_one_does_not_say_by_whom() {
        let b = |k: &[u8; 4], c: &[u8]| { let mut v = ((c.len() + 8) as u32).to_be_bytes().to_vec(); v.extend(k); v.extend(c); v }; let hdlr = |k: &[u8; 4]| b(b"hdlr", &[&[0; 8][..], k, &[0; 12]].concat()); let file = |k: &[u8; 4]| [b(b"ftyp", b"M4A \0\0\0\0"), b(b"moov", &[b(b"trak", &b(b"mdia", &hdlr(k))), b(b"udta", b"apID somebody@example.com")].concat()), b(b"mdat", &[5; 90])].concat();
        let d = file(b"soun"); let t = clean(&d, "ours.m4a").expect("a song"); assert_eq!(t.data.len(), d.len(), "nothing in it moved"); assert!(!t.data.windows(8).any(|w| w == b"somebody") && t.title == "ours"); assert!(clean(&file(b"vide"), "film.m4a").is_none());
        let w = [&b"RIFF\x40\0\0\0WAVEfmt \x04\0\0\0abcdLIST\x08\0\0\0somebodydata\x04\0\0\0wxyz"[..]].concat(); let t = clean(&w, "a.wav").expect("a song"); assert!(!t.data.windows(4).any(|w| w == b"LIST") && t.data.ends_with(b"wxyz"));
        for n in 0..d.len() { let _ = clean(&d[..n], "x"); } for n in 0..w.len() { let _ = clean(&w[..n], "x"); } let m = mp3(&[frame(b"TIT2", 0, b"x")]); for n in 0..m.len() { let _ = clean(&m[..n], "x"); } assert!(clean(b"%PDF-1.7 is no song", "x.mp3").is_none());
    }
}
