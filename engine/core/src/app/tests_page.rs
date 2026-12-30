//! The page document (engine/page) against what is really drawn.
use super::measured::{entry, letters};
use crate::board;
use serde_json::{Value, json};

/// What each year has, made from the boards and from the names somebody gave the parts (engine/page/names.json).
fn written() -> String {
    let names: Value = serde_json::from_str(include_str!("../../../page/names.json")).expect("names.json reads"); let sizes: Value = serde_json::from_str(include_str!("../../../eras/art/sizes.json")).expect("sizes");
    let mut ty = letters(); let years: Vec<Value> = board::all().iter().map(|(y, b)| entry(&mut ty, y, b, &names["years"][*y])).collect();
    let stickers: Vec<Value> = names["stickers"].as_array().expect("stickers").iter().map(|s| { let art = s["art"].as_str().expect("art"); let z = &sizes[art]; let n = |k: usize| z[k].as_f64().unwrap_or_else(|| panic!("{art} is not in eras/art")); let w = s["w"].as_f64().expect("w"); let mut one = json!({ "id": s["id"], "what": s["what"], "years": s["years"], "art": format!("era/{art}"), "size": [w, (w * n(1) / n(0)).round()] }); for k in ["stamp", "moves"] { if !s[k].is_null() { one[k] = s[k].clone(); } } one }).collect();
    // what can lie behind a page: every cloth there is, and the films. A year that brings a new cloth gets a line for it from its name, until somebody writes a better one
    let grounds: Vec<Value> = super::behind::CLOTHS.iter().map(|c| { let of = super::suit::Year::all().find(|y| y.least().cloth.is_some_and(|k| k.0 == c.0) || board::of(y.id()).is_some_and(|b| b.ground.a.is_some_and(|a| format!("era/{}", b.art[a].0) == c.0))); (c.0.clone(), of.map_or(String::new(), |y| format!("the cloth of {}", y.id()))) }).chain(crate::page::WORLDS.iter().take(crate::page::PLACES).map(|w| (format!("scene/{}", w.id), String::new())))
        .map(|(id, or)| { let what = names["grounds"][&id].as_str().map_or(or, String::from); assert!(!what.is_empty(), "{id} has no line in names.json"); json!({ "id": id, "what": what }) }).collect();
    let all = json!({ "grounds": grounds, "years": years, "stickers": stickers, "faces": names["faces"], "letters": names["letters"], "frames": names["frames"] });
    // one year, one sticker… a line: a change can be read
    let mut o = String::from("{"); for (n, (k, v)) in all.as_object().expect("an object").iter().enumerate() { if n > 0 { o.push(','); } o += &format!("\n\"{k}\":["); for (m, x) in v.as_array().expect("a list").iter().enumerate() { if m > 0 { o.push(','); } o += &format!("\n{x}"); } o += "\n]"; } o + "\n}\n"
}
/// `WRITE=1 cargo test -p warren-core what_each_year_has` writes it anew, after a board or a name changed.
#[test] fn what_each_year_has_is_written_down() {
    let new = written(); if std::env::var("WRITE").is_ok() { std::fs::write("../page/years.json", &new).expect("written"); return; }
    assert!(new == include_str!("../../../page/years.json"), "a board, a part's name or a sticker changed: WRITE=1 cargo test -p warren-core what_each_year_has, then engine/page/build.sh");
}

/// Both sizes of each year for the server and the front door, whose `settle.rs` is this one.
fn sizes() -> String {
    let mut o = String::from("{"); for (n, (y, b)) in board::all().iter().enumerate() { let p = board::small(y).expect("a phone's page"); o += &format!("{}\n\"{y}\":{}", if n > 0 { "," } else { "" }, super::measured::sizes(b, p)); } o + "\n}\n"
}
#[test] fn what_each_year_has_on_both_sizes_is_written_down() { let new = sizes(); if std::env::var("WRITE").is_ok() { std::fs::write("../eras/sizes.json", &new).expect("written"); return; } assert!(std::fs::read_to_string("../eras/sizes.json").is_ok_and(|o| o == new), "a board changed: WRITE=1 cargo test -p warren-core what_each_year_has"); }

/// Everything somebody could have put on their desk's page, heaped as badly as it goes, has a place of its own on a phone, and never on their words.
#[test] fn what_was_put_on_a_desk_has_a_place_on_a_phone() {
    use crate::settle::{covers, places, reach, tall}; use warren_page::{Kind, Page, Thing};
    let mut bad = vec![]; for (y, b) in board::all() { let (desk, phone) = (b.size(), board::small(y).expect("a phone's page").size()); let year = warren_page::year(y).expect("a year"); let mut e = Page { id: (*y).into(), ..Page::default() };
        // on the wide page each lies where nothing is: out on the wallpaper, or beside a part
        for (n, p) in year.parts.iter().filter(|p| !p.fixed).enumerate().take(9) { let kind = [Kind::Words, Kind::Link, Kind::Sticker, Kind::Photo][n % 4]; e.things.push(Thing { id: format!("t{}", n + 1), kind, on: p.id.into(), x: p.at[2] / 2.0 + 100.0, y: 0.0, w: [180.0, 120.0, 90.0, 170.0][n % 4], text: if n % 4 < 2 { "mixtapes 4 trade".into() } else { String::new() }, of: if kind == Kind::Sticker { "bow".into() } else { String::new() }, photo: if kind == Kind::Photo { "my-1".into() } else { String::new() }, ..Thing::default() }); }
        e.links.push(warren_page::Link { title: "my insta".into(), url: "https://example.com/a".into(), ..Default::default() });
        let v = places(&e, &desk, Some(&phone), &|_| false); assert_eq!(v.len(), e.things.len() + 1, "{y}: every thing has an answer, a link of the list too"); assert_eq!(v, places(&e, &desk, Some(&phone), &|_| false), "always the same one");
        // (a photo counts as 1.2 times as high as wide since nobody knows its shape: on 2009's phone the ninth thing of a heap would have to go 700 points away to be freer than a third)
        for p in &v { let on = phone.parts.iter().find(|o| o.id == p.on).unwrap_or_else(|| panic!("{y}: there is no {} on a phone", p.on)); let c = [on.at[0] + on.at[2] / 2.0 + p.x, on.at[1] + on.at[3] / 2.0 + p.y]; let t = e.thing(&p.id); let most = if t.is_some_and(|t| t.kind == Kind::Photo) { 0.36 } else { 0.3 }; let kind = match t.map(|t| t.kind) { Some(Kind::Words) => "words", Some(Kind::Sticker) => "sticker", Some(Kind::Photo) => "photo", _ => "link" };
            let h = reach(p.w, tall(kind, t.map_or("my insta", |t| &t.text), 0.9, p.w), p.r).map(|v| v * 0.85); let on_desk = t.and_then(|t| { let o = desk.parts.iter().find(|o| o.id == t.on)?.at; Some(covers(&desk.sheet, [o[0] + o[2] / 2.0 + t.x, o[1] + o[3] / 2.0 + t.y], reach(t.w, tall(kind, &t.text, 0.9, t.w), t.r))) }).unwrap_or_default(); let may = |of: &str| on_desk.iter().find(|o| o.0 == of).map_or(0.0, |o| o.1); let much: f32 = covers(&phone.sheet, c, h).iter().map(|c| (c.1 - may(c.0)).max(0.0)).sum(); if much > most || c[0] - h[0] < -30.0 || c[0] + h[0] > 420.0 { bad.push(format!("{y} {} {kind} at {c:?} {h:?} covers {much:.2} {:?}", p.id, covers(&phone.sheet, c, h))); } }
        // on the desk nobody moves what a hand put there
        for (p, t) in places(&e, &desk, None, &|_| true).iter().zip(&e.things) { let o = year.part(&t.on).expect("a part"); let at = desk.parts.iter().find(|d| d.id == p.on).expect("a part").at; let c = [at[0] + at[2] / 2.0 + p.x, at[1] + at[3] / 2.0 + p.y]; assert!((c[0] - o.at[0] - o.at[2] / 2.0 - t.x).abs() < 1.0 && (p.w - t.w).abs() < 0.5, "{y} {}: {p:?}", t.id); }
    } assert!(bad.is_empty(), "{}", bad.join("\n"));
}
