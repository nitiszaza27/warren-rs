//! What a year has, read off its boards, for those who do not have them: the page document (engine/page/years.json), the server
//! and the front door (engine/eras/sizes.json). Only the tests run this, and whoever tries a year (suit/trial.rs).
use crate::{board::{self, Board, What as Put}, text::{Look, Type}};
use serde_json::{Value, json};

/// The app's letters, to measure with.
pub fn letters() -> Type { let mut ty = Type::new(); for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../fonts")).expect("fonts").flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { ty.add(p.file_stem().and_then(|s| s.to_str()).unwrap_or(""), std::fs::read(&p).expect("a font")); } } ty }
/// What one year has, made from its board and from what somebody said its places are (`n`, as in engine/page/names.json).
pub fn entry(ty: &mut Type, year: &str, b: &Board, n: &Value) -> Value {
    let what = |kind: &str, id: &str| -> String { n[kind][id].as_str().unwrap_or_else(|| panic!("engine/page/names.json does not say what {year} {kind} \"{id}\" is")).into() };
    let r = |v: f32| v.round() as i32; let on = |b: &board::Board, p: usize| p.checked_sub(1).map(|p| b.parts[p].id.clone()).unwrap_or_default();
    const LINE: &str = "we sat on the steps until the last train had gone and nobody said a word";
    let parts: Vec<Value> = b.parts.iter().map(|p| { let mut o = json!({ "id": p.id, "what": what("parts", &p.id), "at": p.at.map(r) }); if p.g > 0 { o["fixed"] = json!(true); } if p.up > 0 { o["on"] = json!(on(b, p.up)); } o }).collect();
    let words: Vec<Value> = b.words.iter().filter(|w| !w.id.starts_with('@')).map(|w| {
        let mut room = |size: f32| { let l = Look { size, track: w.style.track * size / w.style.s, ..board::look(&w.style) }; let one = ty.measure(LINE, Some(&w.style.f), l).0 / LINE.len() as f32; let lines = if w.style.walk.is_some() { 1.0 } else { ((w.tall.max(w.lead) + 2.0) / (size * w.lead / w.style.s).round()).floor().max(1.0) }; (lines, (w.w / one) * if lines > 1.0 { lines * 0.92 } else { 1.0 }) };
        let (lines, fits) = room(w.style.s); let most = if w.style.walk.is_some() { warren_page::LETTERS as f32 } else { room(board::least(w.style.s)).1.max(fits) };
        let o = json!({ "id": w.id, "what": what("words", &w.id), "part": on(b, w.p), "fits": if w.style.walk.is_some() { most } else { fits } as usize, "most": most as usize, "lines": lines as usize, "now": n["plain"][&w.id].as_str().or(n["plain"][&w.id]["now"].as_str()).unwrap_or(&w.text) }); let mut o = o; if let Some(th) = n["plain"][&w.id]["th"].as_str() { o["ask"] = json!({ "th": th, "en": n["plain"][&w.id]["en"].as_str().expect("in English too") }); } o
    }).collect();
    let mut photos: Vec<Value> = vec![]; for d in &b.draw { if let Put::Art { id: Some(id), .. } = &d.what && d.p > 0 && !photos.iter().any(|p| p["id"] == id.as_str()) { let a = d.at.expect("a photo has a place"); let mut o = json!({ "id": id, "what": what("photos", id), "part": on(b, d.p), "size": [r(a[2]), r(a[3])] }); if let Some(now) = n["plainphotos"][id].as_str() { o["now"] = json!(format!("era/{now}")); } photos.push(o); } }
    json!({ "id": year, "name": n["name"], "look": n["look"], "wide": 1440, "tall": b.h, "ink": n["ink"], "parts": parts, "words": words, "photos": photos })
}
/// One year at both sizes, for whoever has no board: `from` how wide a window has the wide one, the parts (`on`: the one it lies on), and what is not to be covered. Three lines.
pub fn sizes(b: &Board, phone: &Board) -> String {
    let r = |v: f32| v.round() as i32; let page = |b: &Board| { let s = b.size(); let parts: Vec<Value> = s.parts.iter().map(|p| { let mut o = json!({ "id": p.id, "at": p.at.map(r) }); if let Some(k) = p.up.checked_sub(1) { o["on"] = json!(s.parts[k].id); } if p.fixed { o["fixed"] = json!(true); } o }).collect(); let full: Vec<Value> = s.sheet.full.iter().map(|f| { let a = f.at.map(r); json!([f.of, a[0], a[1], a[2], a[3], if f.bad == 1.0 { json!(1) } else { json!((f.bad * 10.0).round() / 10.0) }]) }).collect(); json!({ "all": s.sheet.all.map(r), "edge": s.sheet.edge.map(r), "parts": parts, "full": full }) };
    format!("{{\"from\":{},\n\"wide\":{},\n\"phone\":{}}}", r(b.from), page(b), page(phone))
}
