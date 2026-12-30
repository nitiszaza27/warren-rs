//! Paints the app off screen, for looking at it and for comparing machines:
//! shots <out folder> <width> <height> <name> [touches…]   where a touch is "x,y" (a tap), "x,y>x,y" (a drag),
//! "wheel:x,y,dy", "hover:x,y", "=words" (typed and sent), "~words" (typed), "say:room,words" (somebody writes to you), "go:room" (their page), "go:/@name" (an address), "shot:name" (a picture of now), "film:name,seconds" (twenty pictures a second, while things move) "press:words" (whatever is called that, as somebody hears it, or "@x y"), "strip:name,words" (the same, or a key, and thirty pictures a second of what moves then: name-000.png and on),
//! or the name of a key. HAND=1 it is used with fingers, SAFE=62x34 a phone keeps that much at its top and foot for itself. HOUSE=<file> paints another house, PX=1 at another density.
//! With LIVE=http://localhost:<port> and WHO=<demo.json> it is signed in there as `me` of that file (an account of the trial server, never of the
//! real one): what the app asks goes out through curl and comes back, without the open line.
use std::fs;
use warren_host::{Host, instance};
fn rgba(p: &str) -> (u32, u32, Vec<u8>) { let i = image::open(p).unwrap_or_else(|e| panic!("{p}: {e}")).to_rgba8(); (i.width(), i.height(), i.into_raw()) }
/// Asks a server on this machine, with the token out of a file nobody else reads: it stands in no list of what runs.
struct Live { base: String, rc: String }
impl Live {
    fn new() -> Option<(Live, String)> {
        let base = std::env::var("LIVE").ok()?; assert!(base.starts_with("http://localhost:"), "only a server on this machine"); let who: serde_json::Value = serde_json::from_str(&fs::read_to_string(std::env::var("WHO").expect("WHO=demo.json")).unwrap()).unwrap(); let me = &who["me"];
        let rc = format!("{}/warren-shots-{}.curl", std::env::temp_dir().display(), std::process::id()); fs::write(&rc, "").unwrap(); #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&rc, fs::Permissions::from_mode(0o600)).unwrap(); }
        fs::write(&rc, format!("header = \"Authorization: Bearer {}\"\nheader = \"X-Warren: 1\"\nheader = \"X-Warren-App: mac\"\nheader = \"Accept-Language: th\"\nheader = \"Accept: application/json, image/jpeg, image/png\"\n", me["token"].as_str().unwrap())).unwrap();
        Some((Live { base, rc }, serde_json::json!({ "rooms": [{ "id": me["id"], "name": me["username"] }] }).to_string()))
    }
    fn ask(&self, method: &str, path: &str, body: Option<&str>) -> (u32, Vec<u8>) {
        let mut c = std::process::Command::new("curl"); c.args(["-s", "-K", &self.rc, "-X", method, "-w", "\n%{http_code}"]).arg(format!("{}{path}", self.base)); if let Some(b) = body { c.args(["-H", "content-type: application/json", "--data-raw", b]); }
        let mut out = c.output().unwrap().stdout; let at = out.iter().rposition(|b| *b == b'\n').unwrap_or(0); let code = String::from_utf8_lossy(&out[at..]).trim().parse().unwrap_or(0); out.truncate(at); (code, out)
    }
}
impl Drop for Live { fn drop(&mut self) { let _ = fs::remove_file(&self.rc); } }
fn main() {
    if let Ok(d) = std::env::var("ROOT") { std::env::set_current_dir(d).unwrap(); } // an iPhone's simulator starts it somewhere else
    let a: Vec<String> = std::env::args().skip(1).collect(); #[cfg(feature = "trial")] if std::env::var("TRIAL").is_ok() { warren_core::app::trial::put(true); }
    let (w, h): (f32, f32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut house: warren_core::data::House = serde_json::from_str(&fs::read_to_string(std::env::var("HOUSE").unwrap_or("house.json".into())).unwrap()).unwrap();
    let live = Live::new().map(|(l, mine)| { house.account = Some(Box::new(serde_json::from_str(&mine).unwrap())); l });
    #[cfg(feature = "trial")] warren_core::app::trial::no_shell();
    let px = std::env::var("PX").ok().and_then(|p| p.parse().ok()).unwrap_or(2.0);
    let mut host = pollster::block_on(Host::new(instance(wgpu::Backends::PRIMARY), None, house, w, h, px)).unwrap();
    for f in fs::read_dir("fonts").unwrap().flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { host.font(p.file_stem().unwrap().to_str().unwrap(), fs::read(&p).unwrap()); } }
    for (i, id) in Host::worlds().iter().enumerate() { let (pw, ph, px) = rgba(&format!("../public/kit/scenes/{id}.jpg")); host.poster(i as u32, pw, ph, &px); }
    let hand = |host: &mut Host| for (i, k) in host.app.wants() { if k.starts_with("emoji:") { continue; } // each system draws its own
        if let Some(l) = live.as_ref().filter(|_| k.starts_with("/media/")) { let (code, b) = l.ask("GET", k.split('#').next().unwrap(), None); match image::load_from_memory(&b) { Ok(p) if code == 200 => { let p = p.to_rgba8(); let (pw, ph) = p.dimensions(); host.photo(i, pw, ph, &p.into_raw()); } _ => println!("no picture {k}: {code}") } continue; }
        if k.starts_with("/media/") { host.app.missed(i); host.app.missed(i); continue; } // (nowhere: a picture that never comes)
        let (pw, ph, mut px) = rgba(&if let Some(f) = k.split(['#', '?']).next().unwrap().strip_prefix("/kit/") { format!("../public/kit/{f}") } else if let Some(f) = k.split('#').next().unwrap().strip_prefix("era/") { format!("eras/art/{f}") } else if let Some(f) = k.strip_prefix("scene/") { format!("../public/kit/scenes/{f}.jpg") } else { format!("../public/kit/pfp/{k}.jpg") });
        for p in px.chunks_exact_mut(4) { let a = p[3] as u16; for c in &mut p[..3] { *c = ((*c as u16 * a + 127) / 255) as u8; } } // see-through pixels carry less colour: what the painter expects
        host.photo(i, pw, ph, &px);
    };
    host.app.clock(if live.is_some() { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64 } else { 1_798_044_480_000 }, 420); host.app.manner(&std::env::var("WARREN_LANG").unwrap_or("th".into()), std::env::var("DARK").map_or(true, |d| d != "0")); hand(&mut host);
    // what the app asks of the server is answered; the rest of it is for whoever looks at the output
    let serve = |host: &mut Host| -> Vec<warren_core::app::Ask> { let mut rest = vec![]; for _ in 0..12 { let mut some = false; for x in host.app.asks() { match (x, &live) { (warren_core::app::Ask::Call { id, method, path, body }, Some(l)) => { let (code, b) = l.ask(&method, &path, body.as_deref()); if code >= 400 || code == 0 { println!("{method} {path}: {code}"); } host.app.answer(id, code, &String::from_utf8_lossy(&b)); some = true; } (x, _) => rest.push(x) } } if !some { break; } host.app.tick(1.0 / 60.0); } rest };
    let settle = |host: &mut Host| { for _ in 0..240 { host.app.tick(1.0 / 60.0); } if live.is_some() { serve(host); for _ in 0..60 { host.app.tick(1.0 / 60.0); } } hand(host); };
    let keep = |host: &mut Host, name: &str| {
        settle(host); for _ in 0..24 { host.pixels(); hand(host); } settle(host); // (one door is painted a frame, and what hangs in it is asked for then)
        let t = std::time::Instant::now(); let (pw, ph, px) = host.pixels(); let ms = t.elapsed();
        fs::create_dir_all(&a[0]).unwrap(); fs::write(format!("{}/{name}.rgba", a[0]), &px).unwrap();
        image::save_buffer(format!("{}/{name}.png", a[0]), &px, pw, ph, image::ColorType::Rgba8).unwrap();
        println!("{name} {pw}x{ph} painted and read back in {ms:?}; asks {:?}; field {:?}", serve(host), host.app.field());
    };
    if std::env::var("HAND").is_ok() { host.app.fingers(true); } if let Some((x, y)) = std::env::var("SAFE").ok().and_then(|s| { let (x, y) = s.split_once('x')?; Some((x.parse().ok()?, y.parse().ok()?)) }) { host.resize(w, h, px, [x, y]); }
    host.pixels(); let said = |host: &mut Host, w: &str| if let Some((x, y)) = w.strip_prefix('@').and_then(|p| p.split_once(' ')) { Some((x.parse().unwrap(), y.parse().unwrap())) } else { host.app.spoken().iter().find(|s| s.words.starts_with(w)).map(|s| (s.at[0] + s.at[2] / 2.0, s.at[1] + s.at[3] / 2.0)) };
    for t in &a[4..] {
        if let Some((n, w)) = t.strip_prefix("strip:").and_then(|r| r.split_once(',')) { fs::create_dir_all(&a[0]).unwrap(); settle(&mut host); for _ in 0..24 { host.pixels(); hand(&mut host); } match said(&mut host, w) { Some((x, y)) => { host.app.down(x, y); host.app.up(); } None => host.app.key(w) } for k in 0..24 { hand(&mut host); let (pw, ph, px) = host.moment(); image::save_buffer(format!("{}/{n}-{k:03}.png", a[0]), &px, pw, ph, image::ColorType::Rgba8).unwrap(); for _ in 0..2 { host.app.tick(1.0 / 60.0); } } settle(&mut host); continue; }
        if let Some(n) = t.strip_prefix("shot:") { keep(&mut host, n); continue; }
        if let Some(n) = t.strip_prefix("time:") { settle(&mut host); let mut v: Vec<f64> = (0..300).map(|_| { let t = std::time::Instant::now(); std::hint::black_box(host.app.frame()); t.elapsed().as_secs_f64() * 1000.0 }).collect(); v.sort_by(f64::total_cmp); println!("TIME {n:<12} {:.2} ms, slowest {:.2}", v[150], v[299]); continue; }
        // how well the clock, the battery and the five are read there, measured on what is painted: 4.5 is good for words, 3 for signs
        if let Some(n) = t.strip_prefix("ink:") {
            settle(&mut host); for _ in 0..24 { host.pixels(); hand(&mut host); } settle(&mut host); let (pw, _, px) = host.pixels(); let k = pw as f32 / w; let safe = std::env::var("SAFE").ok().and_then(|s| s.split_once('x').map(|(a, b)| [a.parse::<f32>().unwrap(), b.parse::<f32>().unwrap()])).unwrap_or([62.0, 34.0]);
            let one = |v: f32| if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }; let shine = |c: [f32; 3]| 0.2126 * one(c[0]) + 0.7152 * one(c[1]) + 0.0722 * one(c[2]); let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
            let mean = |x: f32, y: f32, bw: f32, bh: f32| { let (mut s, mut m) = ([0.0; 3], 0.0); for j in 0..(bh * k) as usize { for i in 0..(bw * k) as usize { let at = (((y * k) as usize + j) * pw as usize + (x * k) as usize + i) * 4; for c in 0..3 { s[c] += px[at + c] as f32 / 255.0; } m += 1.0; } } s.map(|v| v / m) };
            let light = host.app.top_is_dark(); let ink = if light { 1.0 } else { 0.0 }; let clock = [0.07, 0.67].map(|x| ratio(shine(mean(w * x, safe[0] * 0.3, w * 0.26, safe[0] * 0.42)), ink)); let other = [0.07, 0.67].map(|x| ratio(shine(mean(w * x, safe[0] * 0.3, w * 0.26, safe[0] * 0.42)), 1.0 - ink));
            let foot = host.app.foot_ink().map_or(f32::NAN, |words| (0..5).map(|n| { let g = mean(w * (n as f32 + 0.05) / 5.0, h - safe[1] - 48.0, w * 0.04, 40.0); let c: [f32; 3] = std::array::from_fn(|i| g[i] + (words[i] - g[i]) * 0.72); ratio(shine(c), shine(g)) }).fold(f32::MAX, f32::min));
            println!("INK {n:<16} {} {:5.1} {:5.1} (the other {:4.1} {:4.1})  five {foot:4.1}{}", if light { "light" } else { "dark " }, clock[0], clock[1], other[0], other[1], if clock[0].min(clock[1]) + 0.3 < other[0].min(other[1]) { "  WRONG" } else { "" }); continue;
        }
        // a form by its name, and its picture; "form:all": every one
        // these are on your page now ("callers:kittie,raven"); "callers:": the line that says that a friend will see you on theirs
        #[cfg(feature = "trial")] if let Some(w) = t.strip_prefix("callers:") { host.app.callers_shown(w); continue; }
        #[cfg(feature = "trial")] if let Some(n) = t.strip_prefix("form:") { let all: Vec<&str> = if n == "all" { warren_core::app::trial::FORMS.to_vec() } else { vec![n] }; for n in all { host.app.form_shown(n); serve(&mut host); settle(&mut host); host.pixels(); keep(&mut host, n); } continue; }
        // what happened, with one of each kind in it, or with nothing
        #[cfg(feature = "trial")] if t == "long-news" { host.app.news_long(); settle(&mut host); host.pixels(); for _ in 0..3 { let from = std::time::Instant::now(); for _ in 0..20 { host.app.frame(); } eprintln!("600 notes: a frame is laid out in {:.2} ms", from.elapsed().as_secs_f32() * 50.0); } continue; }
        #[cfg(feature = "trial")] if t == "news" || t == "no-news" { host.app.news_shown(t == "news"); settle(&mut host); host.pixels(); continue; }
        if let Some((n, secs)) = t.strip_prefix("film:").and_then(|r| r.split_once(',')) { fs::create_dir_all(&a[0]).unwrap(); for k in 0..(secs.parse::<f32>().unwrap() * 20.0) as u32 { for _ in 0..3 { host.app.tick(1.0 / 60.0); } hand(&mut host); let (pw, ph, px) = host.moment(); image::save_buffer(format!("{}/{n}-{k:03}.png", a[0]), &px, pw, ph, image::ColorType::Rgba8).unwrap(); } continue; }
        let at = |s: &str| { let (x, y) = s.split_once(',').unwrap(); (x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap()) };
        if let Some(r) = t.strip_prefix("wheel:") { let n: Vec<f32> = r.split(',').map(|v| v.parse().unwrap()).collect(); for _ in 0..10 { host.app.wheel(n[0], n[1], 0.0, n[2] / 10.0, 1); } host.app.wheel(n[0], n[1], 0.0, 0.0, 2); }
        else if let Some(r) = t.strip_prefix("hover:") { let (x, y) = at(r); println!("hover {r}: {}", if host.app.points(x, y) { "hand" } else { "arrow" }); }
        else if let Some(w) = t.strip_prefix("press:") { match said(&mut host, w) { Some((x, y)) => { host.app.down(x, y); host.app.up(); } None => println!("nothing here is called {w}") } }
        else if let Some(p) = t.strip_prefix("go:") { if p.starts_with('/') { host.app.go(p); } else { host.app.enter(p); } }
        else if let Some((who, words)) = t.strip_prefix("say:").and_then(|r| r.split_once(',')) { host.app.said(who, words.into(), None); }
        else if let Some((p, q)) = t.split_once('>') { let ((x, y), (u, v)) = (at(p), at(q)); host.app.down(x, y); for k in 1..=12 { let f = k as f32 / 12.0; host.app.moved(x + (u - x) * f, y + (v - y) * f); host.app.tick(1.0 / 60.0); } host.app.up(); }
        else if t.contains(',') { let (x, y) = at(t); host.app.down(x, y); host.app.up(); } else if let Some(w) = t.strip_prefix('=') { host.app.typed(w, true) } else if let Some(w) = t.strip_prefix('~') { host.app.typed(w, false) } else { host.app.key(t); }
        // a field that is asked for is being written in, as with a real shell
        let asked = serve(&mut host); for x in &asked { match x { warren_core::app::Ask::Focus => host.app.is_typing(true), warren_core::app::Ask::Blur => host.app.is_typing(false), _ => {} } } if !asked.is_empty() { println!("{t}: asks {asked:?}"); }
        settle(&mut host); host.pixels();
    }
    keep(&mut host, &a[3]);
}
