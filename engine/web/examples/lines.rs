//! Where an app breaks the lines of proof/lines.json, for proof/lines.html to compare a browser with. The typefaces are the ones the
//! browser gets: cargo run -p warren-web --example lines -- build/web/fonts > build/web/lines.app.json
use warren_core::text::{Look, Type};
fn main() {
    let from = std::env::args().nth(1).expect("the folder with the typefaces"); let v: serde_json::Value = serde_json::from_str(include_str!("../proof/lines.json")).expect("reads"); let all = |k: &str| v[k].as_array().expect(k).clone();
    let mut ty = Type::new(); for f in std::fs::read_dir(from).expect("a folder").flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { ty.add(p.file_stem().and_then(|s| s.to_str()).expect("a name"), std::fs::read(&p).expect("reads")); } }
    let mut out = serde_json::Map::new();
    for (lang, texts) in v["said"].as_object().expect("by language") { for (k, t) in texts.as_array().expect("some").iter().enumerate() { for face in all("faces") { for size in all("sizes") { for max in all("widths") {
        let (f, t) = (face.as_str().unwrap_or(""), t.as_str().unwrap_or("")); let look = Look { size: size.as_f64().unwrap_or(16.0) as f32, max: max.as_f64().unwrap_or(300.0) as f32, hard: !f.is_empty(), ..Look::default() };
        out.insert(format!("{lang} {k}|{f}|{size}|{max}"), ty.lines(t, Some(f).filter(|f| !f.is_empty()), look).into());
    } } } } }
    println!("{}", serde_json::Value::Object(out));
}
