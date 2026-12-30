//! Paints the app off screen, for looking at it and for comparing machines:
//! shots <out folder> <width> <height> <name> [touches…]   where a touch is "x,y" (a tap), "x,y>x,y" (a drag),
//! "wheel:x,y,dy", "hover:x,y", "=words" (typed and sent), "~words" (typed), "say:room,words" (somebody writes to you), "go:room" (their page), "go:/@name" (an address), "shot:name" (a picture of now), "film:name,seconds" (twenty pictures a second, while things move) or the name of a key. HOUSE=<file> paints another house, PX=1 at another density.
//! With LIVE=http://localhost:<port> and WHO=<demo.json> it is signed in there as `me` of that file (an account of the trial server, never of the
//! real one): what the app asks goes out through curl and comes back, without the open line.
use std::fs;
use warren_host::{Host, instance};
fn rgba(p: &str) -> (u32, u32, Vec<u8>) { let i = image::open(p).unwrap_or_else(|e| panic!("{p}: {e}")).to_rgba8(); (i.width(), i.height(), i.into_raw()) }
/// Asks a server on this machine, with the token out of a file nobody else reads: it stands in no list of what runs.
struct Live { base: String, rc: String }
impl Live {
    fn new() -> Option<(Live, String)> {
        let base = std::env::var("LIVE").ok()?; assert!(base.starts_with("http://localhost:"), "only a server on this machine"); let who: serde_json::Value = serde_json::from_str(&fs::read_to_string(std::env::var("WHO").expect("WHO=demo.json")).unwrap()).unwrap(); let name = std::env::var("AS").unwrap_or("me".into()); let me = if name == "me" { &who["me"] } else { &who["people"][name.as_str()] };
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
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h): (f32, f32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut house: warren_core::data::House = serde_json::from_str(&fs::read_to_string(std::env::var("HOUSE").unwrap_or("house.json".into())).unwrap()).unwrap();
    let live = Live::new().map(|(l, mine)| { house.account = Some(Box::new(serde_json::from_str(&mine).unwrap())); l });
    let px = std::env::var("PX").ok().and_then(|p| p.parse().ok()).unwrap_or(2.0);
    let mut host = pollster::block_on(Host::new(instance(wgpu::Backends::PRIMARY), None, house, w, h, px)).unwrap();
    for f in fs::read_dir("fonts").unwrap().flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { host.font(p.file_stem().unwrap().to_str().unwrap(), fs::read(&p).unwrap()); } }
    for (i, id) in Host::worlds().iter().enumerate() { let (pw, ph, px) = rgba(&format!("../public/kit/scenes/{id}.jpg")); host.poster(i as u32, pw, ph, &px); }
    let hand = |host: &mut Host| for (i, k) in host.app.wants() { if k.starts_with("emoji:") { continue; } // each system draws its own
        if let Some(l) = live.as_ref().filter(|_| k.starts_with("/media/")) { let (code, b) = l.ask("GET", k.split('#').next().unwrap(), None); match image::load_from_memory(&b) { Ok(p) if code == 200 => { let p = p.to_rgba8(); let (pw, ph) = p.dimensions(); host.photo(i, pw, ph, &p.into_raw()); } _ => println!("no picture {k}: {code}") } continue; }
        let (pw, ph, mut px) = rgba(&if let Some(f) = k.strip_prefix("era/") { format!("eras/art/{f}") } else if let Some(f) = k.strip_prefix("scene/") { format!("../public/kit/scenes/{f}.jpg") } else { format!("../public/kit/pfp/{k}.jpg") });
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
    host.pixels(); let mut presses = 0;
    for t in &a[4..] {
        if t == "list" { for s in host.app.spoken() { println!("   {:>8} {:?} {}{}", s.kind, s.at.map(|v| v.round() as i32), s.words.replace('\n', " / "), if s.on { " [on]" } else { "" }); } continue; }
        if let Some(r) = t.strip_prefix("hold:") { let hit = host.app.spoken().into_iter().find(|s| s.words.contains(r)); if let Some(s) = hit { let (x, y) = (s.at[0] + if s.words.starts_with("คุณ") { s.at[2] - 40.0 } else { 90.0 }, s.at[1] + s.at[3] - 18.0); println!("hold {:?} at {x:.0},{y:.0}", s.words); host.app.down(x, y); for _ in 0..50 { host.app.tick(1.0 / 60.0); } host.app.up(); presses += 1; settle(&mut host); host.pixels(); } else { println!("!! nothing to hold: {r}"); } continue; }
        if t == "count" { println!("   -- {presses} presses"); presses = 0; continue; }
        if let Some(r) = t.strip_prefix("wait:") { std::thread::sleep(std::time::Duration::from_millis(r.parse().unwrap())); settle(&mut host); host.pixels(); continue; }
        // pressed by what it is called: exactly, else the first that has the words in it. Scrolled to when it lies further down
        if let Some(r) = t.strip_prefix("press:") {
            let (r, nth) = r.rsplit_once('#').and_then(|(a, n)| n.parse::<usize>().ok().map(|n| (a, n))).unwrap_or((r, 0)); let mut done = false;
            for k in 0..14 { let all = host.app.spoken(); let can: Vec<_> = all.iter().filter(|s| s.kind != "words" && s.kind != "message").collect(); let mut hit: Vec<_> = can.iter().filter(|s| s.words == r).collect(); if hit.is_empty() { hit = can.iter().filter(|s| s.words.contains(r)).collect(); }
                if let Some(s) = hit.get(nth) { let (x, y) = (s.at[0] + s.at[2] / 2.0, s.at[1] + s.at[3] / 2.0); if y > 60.0 && y < h - 30.0 || k > 11 { println!("press {:?} at {x:.0},{y:.0}", s.words); host.app.down(x, y); host.app.up(); presses += 1; done = true; break; } let dy = (h / 2.0 - y).clamp(-h * 0.6, h * 0.6); for _ in 0..10 { host.app.wheel(w * 0.5, h * 0.6, 0.0, dy / 10.0, 1); } host.app.wheel(w * 0.5, h * 0.6, 0.0, 0.0, 2); }
                else { for _ in 0..10 { host.app.wheel(w * 0.5, h * 0.6, 0.0, -h * 0.05, 1); } host.app.wheel(w * 0.5, h * 0.6, 0.0, 0.0, 2); }
                settle(&mut host); host.pixels(); }
            if !done { println!("!! nothing called {r:?} here"); }
            let asked = serve(&mut host); for x in &asked { match x { warren_core::app::Ask::Focus => host.app.is_typing(true), warren_core::app::Ask::Blur => host.app.is_typing(false), warren_core::app::Ask::At { .. } | warren_core::app::Ask::Tick | warren_core::app::Ask::Save => {} x => println!("   asks {x:?}") } }
            settle(&mut host); host.pixels(); continue;
        }
        if let Some(n) = t.strip_prefix("shot:") { keep(&mut host, n); continue; }
        if let Some((n, secs)) = t.strip_prefix("film:").and_then(|r| r.split_once(',')) { fs::create_dir_all(&a[0]).unwrap(); for k in 0..(secs.parse::<f32>().unwrap() * 20.0) as u32 { for _ in 0..3 { host.app.tick(1.0 / 60.0); } hand(&mut host); let (pw, ph, px) = host.moment(); image::save_buffer(format!("{}/{n}-{k:03}.png", a[0]), &px, pw, ph, image::ColorType::Rgba8).unwrap(); } continue; }
        let at = |s: &str| { let (x, y) = s.split_once(',').unwrap(); (x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap()) };
        if let Some(r) = t.strip_prefix("wheel:") { let n: Vec<f32> = r.split(',').map(|v| v.parse().unwrap()).collect(); for _ in 0..10 { host.app.wheel(n[0], n[1], 0.0, n[2] / 10.0, 1); } host.app.wheel(n[0], n[1], 0.0, 0.0, 2); }
        else if let Some(r) = t.strip_prefix("hover:") { let (x, y) = at(r); println!("hover {r}: {}", if host.app.points(x, y) { "hand" } else { "arrow" }); }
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
