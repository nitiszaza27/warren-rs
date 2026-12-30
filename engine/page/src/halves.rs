//! Half a letter. An emoji is two halves to JavaScript, and a text cut between them ("😀".slice(0, 1)) is written down as
//! "\\ud83d": JSON to a browser and to nobody else. Pages of rounds 43 and 44 can hold one. It is taken out, and where it was is told.
use serde_json::Value;

/// No letter of any language, so it can stand for the half until the text is read.
const MARK: char = '\u{fdd0}';

/// JSON as a browser writes it, and where halves were taken out of it: "words.title".
pub fn parse(text: &str) -> Result<(Value, Vec<String>), ()> {
    if let Ok(v) = serde_json::from_str(text) { return Ok((v, vec![])); }
    let b = text.as_bytes(); let unit = |i: usize| (b.get(i) == Some(&b'\\') && b.get(i + 1) == Some(&b'u')).then(|| text.get(i + 2..i + 6)).flatten().filter(|h| h.bytes().all(|c| c.is_ascii_hexdigit())).and_then(|h| u16::from_str_radix(h, 16).ok());
    let (mut o, mut from, mut i) = (String::new(), 0, 0);
    while i < b.len() {
        if b[i] != b'\\' { i += 1; continue; }
        match unit(i) { Some(0xd800..=0xdbff) if matches!(unit(i + 6), Some(0xdc00..=0xdfff)) => i += 12, Some(0xd800..=0xdfff) => { o.push_str(&text[from..i]); o.push(MARK); i += 6; from = i; } _ => i += 2 }
    }
    if from == 0 { return Err(()); } o.push_str(&text[from..]); let mut v = serde_json::from_str(&o).map_err(|_| ())?; let mut at = vec![]; out(&mut v, "", &mut at); Ok((v, at))
}
fn out(v: &mut Value, here: &str, at: &mut Vec<String>) {
    let mut told = |p: &str| if at.len() < 100 { at.push(p.to_string()); };
    match v {
        Value::String(t) if t.contains(MARK) => { t.retain(|c| c != MARK); told(here); }
        Value::Array(l) => for (n, x) in l.iter_mut().enumerate() { out(x, &if here.is_empty() { n.to_string() } else { format!("{here}.{n}") }, at); },
        Value::Object(m) => {
            let halves: Vec<String> = m.keys().filter(|k| k.contains(MARK)).cloned().collect(); for k in halves { if let Some(x) = m.remove(&k) { let k = k.replace(MARK, ""); told(&if here.is_empty() { k.clone() } else { format!("{here}.{k}") }); m.entry(k).or_insert(x); } }
            for (k, x) in m.iter_mut() { out(x, &if here.is_empty() { k.clone() } else { format!("{here}.{k}") }, at); }
        }
        _ => {}
    }
}
