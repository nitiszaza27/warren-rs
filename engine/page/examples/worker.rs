//! The calls the Worker makes, as wasm: text in, text out (page.js speaks to it). `room` gives a place to write into,
//! every answer is four bytes of length and then the text, and `done` takes it back.
use warren_page as page;

#[unsafe(no_mangle)] pub extern "C" fn room(n: usize) -> *mut u8 { Box::into_raw(vec![0u8; n].into_boxed_slice()).cast() }
/// # Safety
/// `p` came from `room(n)` and `n` bytes were written there; it is used up.
unsafe fn text(p: *mut u8, n: usize) -> String { let v = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n)) }.into_vec(); String::from_utf8(v).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()) }
fn answer(t: String) -> *mut u8 { let mut v = Vec::with_capacity(t.len() + 4); v.extend_from_slice(&(t.len() as u32).to_le_bytes()); v.extend_from_slice(t.as_bytes()); Box::into_raw(v.into_boxed_slice()).cast() }
/// # Safety
/// `p` is an answer that was not given back yet.
#[unsafe(no_mangle)] pub unsafe extern "C" fn done(p: *mut u8) { unsafe { let n = u32::from_le_bytes([*p, *p.add(1), *p.add(2), *p.add(3)]) as usize + 4; drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n))); } }

/// # Safety
/// as `text`
#[unsafe(no_mangle)] pub unsafe extern "C" fn check(p: *mut u8, n: usize, q: *mut u8, m: usize) -> *mut u8 { let (doc, was) = unsafe { (text(p, n), text(q, m)) }; let (doc, wrong) = page::check(&doc, &was); answer(format!("{{\"doc\":{doc},\"wrong\":{}}}", serde_json::to_string(&wrong).unwrap_or_default())) }
/// # Safety
/// as `text`
#[unsafe(no_mangle)] pub unsafe extern "C" fn edit(p: *mut u8, n: usize, q: *mut u8, m: usize) -> *mut u8 { let (doc, ops) = unsafe { (text(p, n), text(q, m)) }; answer(page::edit_text(&doc, &ops)) }
/// # Safety
/// as `text`
#[unsafe(no_mangle)] pub unsafe extern "C" fn years(p: *mut u8, n: usize) -> *mut u8 { answer(page::years_json(&unsafe { text(p, n) }).to_string()) }
/// # Safety
/// as `text`
#[unsafe(no_mangle)] pub unsafe extern "C" fn tell(p: *mut u8, n: usize) -> *mut u8 { answer(page::tell_text(&unsafe { text(p, n) })) }
/// Where everything on a page is; with a second text, on the phone.
/// # Safety
/// as `text`
#[unsafe(no_mangle)] pub unsafe extern "C" fn places(p: *mut u8, n: usize, q: *mut u8, m: usize) -> *mut u8 { let (doc, phone) = unsafe { (text(p, n), text(q, m)) }; answer(serde_json::to_string(&page::settle::on_page(&doc_of(&doc), !phone.is_empty())).unwrap_or_default()) }
/// The page with every link of its list on it as a thing.
/// # Safety
/// as `text`
#[unsafe(no_mangle)] pub unsafe extern "C" fn whole(p: *mut u8, n: usize) -> *mut u8 { let doc = doc_of(&unsafe { text(p, n) }); answer(page::settle::whole(&doc).json()) }
/// `[place, laid, drawn, way?]`: where a thing is on the page as it is drawn, `[x, y, w, r]`.
/// # Safety
/// as `text`
#[unsafe(no_mangle)] pub unsafe extern "C" fn seat(p: *mut u8, n: usize) -> *mut u8 {
    let v: serde_json::Value = serde_json::from_str(&unsafe { text(p, n) }).unwrap_or_default(); let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32; let four = |v: &serde_json::Value| [f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3])];
    let w = &v[3]; let way = if w.is_object() { page::Way { s: w["s"].as_f64().unwrap_or(1.0) as f32, r: f(&w["r"]), t: [f(&w["t"][0]), f(&w["t"][1])] } } else { page::Way::default() };
    let ([x, y], w, r) = page::settle::seat(&serde_json::from_value(v[0].clone()).unwrap_or_default(), four(&v[1]), four(&v[2]), &way); answer(serde_json::json!([x, y, w, r]).to_string())
}
fn doc_of(t: &str) -> page::Page { page::parse(t).map(|v| page::Page::read(&v.0, true).0).unwrap_or_default() }
