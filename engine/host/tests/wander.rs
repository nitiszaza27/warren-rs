//! Somebody with a phone in their hand goes wherever there is something to press, and every picture on the way is painted by this machine's own graphics card. The app may show whatever it likes; it may not end.
//! Screens that slide over each other are there only with fingers, so nothing that is tried with a mouse sees them. WANDER=<how many> goes that many ways; WAY=<n> goes one of them, and says each step.
//! LIVE=http://localhost:<port> WHO=<demo.json>: signed in there as `me`. What is asked is answered, what would change something is not let through.
use std::{collections::{BTreeSet, HashMap}, sync::{Arc, Mutex}};
use warren_core::app::Ask;
use warren_host::{Host, instance};

/// A server on this machine, only to read from.
struct Live { base: String, rc: std::path::PathBuf, known: HashMap<String, (u32, String)> }
impl Live {
    fn new() -> Option<(Live, warren_core::data::House)> {
        let base = std::env::var("LIVE").ok()?; assert!(base.starts_with("http://localhost:"), "only a server on this machine"); let who: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(std::env::var("WHO").expect("WHO=demo.json")).expect("it reads")).expect("it is JSON"); let me = &who["me"];
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); let rc = std::env::temp_dir().join(format!("warren-wander-{}-{}.curl", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))); std::fs::write(&rc, "").expect("a file"); #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&rc, std::fs::Permissions::from_mode(0o600)).expect("mine alone"); }
        std::fs::write(&rc, format!("header = \"Authorization: Bearer {}\"\nheader = \"X-Warren: 1\"\nheader = \"X-Warren-App: ios\"\nheader = \"Accept-Language: th\"\n", me["token"].as_str().expect("a token"))).expect("a file");
        let mut house: warren_core::data::House = serde_json::from_str(include_str!("../../house.json")).expect("the sample"); house.account = Some(Box::new(serde_json::from_value(serde_json::json!({ "rooms": [{ "id": me["id"], "name": me["username"] }] })).expect("a house"))); Some((Live { base, rc, known: HashMap::new() }, house))
    }
    fn ask(&mut self, method: &str, path: &str) -> (u32, String) {
        if method != "GET" { return (503, String::new()); } if let Some(k) = self.known.get(path) { return k.clone(); }
        let out = std::process::Command::new("curl").args(["-s", "-K"]).arg(&self.rc).args(["-w", "\n%{http_code}"]).arg(format!("{}{path}", self.base)).output().expect("curl").stdout; let t = String::from_utf8_lossy(&out).into_owned(); let (body, code) = t.rsplit_once('\n').unwrap_or(("", "0")); let k = (code.parse().unwrap_or(0), body.to_string()); self.known.insert(path.into(), k.clone()); k
    }
}
impl Drop for Live { fn drop(&mut self) { let _ = std::fs::remove_file(&self.rc); } }

struct Hand { live: Option<Live>, host: Host, wrong: Arc<Mutex<Vec<String>>>, steps: Vec<String>, keys: bool, dice: u64 }
impl Hand {
    fn new(dice: u64) -> Hand {
        let (live, house) = match Live::new() { Some((l, h)) => (Some(l), h), None => (None, serde_json::from_str(include_str!("../../house.json")).expect("the sample")) };
        let mut host = pollster::block_on(Host::new(instance(wgpu::Backends::all()), None, house, 390.0, 844.0, 1.0)).expect("a card");
        let wrong = Arc::new(Mutex::new(vec![])); let w = wrong.clone(); host.forgive(move |e| w.lock().expect("alone").push(e.to_string()));
        for f in ["inter-400", "inter-700", "thai-400", "thai-700"] { if let Ok(b) = std::fs::read(format!("../fonts/{f}.ttf")) { host.font(f, b); } }
        host.app.clock(1_798_044_480_000, 420); host.app.fingers(true); host.resize(390.0, 844.0, 1.0, [62.0, 34.0]); let mut h = Hand { live, host, wrong, steps: vec![], keys: false, dice: dice.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 }; h.paint(6); h.paint(6); h.paint(6);
        // (nobody is signed in with the sample: the door comes first, and one may look around without going through it)
        if h.host.app.spoken().iter().any(|s| s.words == "ขอดูข้างในก่อน") { h.press("ขอดูข้างในก่อน"); h.steps.clear(); h.paint(20); } h
    }
    fn roll(&mut self, n: usize) -> usize { self.dice ^= self.dice << 13; self.dice ^= self.dice >> 7; self.dice ^= self.dice << 17; (self.dice >> 11) as usize % n.max(1) }
    fn paint(&mut self, n: usize) {
        for _ in 0..n { self.host.app.tick(1.0 / 30.0); self.host.moment(); }
        for a in self.host.app.asks() { match a { Ask::Focus => { self.keys = true; self.host.app.is_typing(true); } Ask::Blur => { self.keys = false; self.host.app.is_typing(false); } Ask::Call { id, method, path, .. } => if let Some(l) = &mut self.live { let (code, body) = l.ask(&method, &path); self.host.app.answer(id, code, &body); } _ => {} } }
        for (i, k) in self.host.app.wants() { if !k.starts_with("scene/") { self.host.photo(i, 8, 6, &[200u8; 8 * 6 * 4]); } } // (what is in a picture does not matter here, that there is one does)
        self.host.app.keyboard(if self.keys { 336.0 } else { 0.0 });
        let w = self.wrong.lock().expect("alone").first().cloned(); assert!(w.is_none(), "after {:?}: {}", self.steps, w.unwrap_or_default());
    }
    fn touch(&mut self, from: [f32; 2], to: [f32; 2]) { self.host.app.down(from[0], from[1]); if from != to { for i in 1..=6 { let f = i as f32 / 6.0; self.host.app.moved(from[0] + (to[0] - from[0]) * f, from[1] + (to[1] - from[1]) * f); self.paint(1); } } self.host.app.up(); self.paint(8); }
    fn press(&mut self, words: &str) { self.paint(4); let s = self.host.app.spoken().into_iter().find(|s| s.words.starts_with(words)).unwrap_or_else(|| panic!("nothing is called {words} after {:?}: {:?}", self.steps, self.host.app.spoken().iter().map(|s| s.words.clone()).collect::<Vec<_>>())); self.steps.push(words.into()); let p = [s.at[0] + s.at[2] / 2.0, s.at[1] + s.at[3] / 2.0]; self.touch(p, p); }
    /// One thing somebody might do here.
    fn step(&mut self) {
        let (what, from, to) = match self.roll(10) {
            0 => ("back from the edge", [2.0, 420.0], [330.0, 430.0]), 1 => ("up", [200.0, 640.0], [205.0, 200.0]), 2 => ("down", [200.0, 260.0], [195.0, 700.0]),
            _ => { let all: Vec<_> = self.host.app.spoken().into_iter().filter(|s| s.kind != "words" && s.at[1] > 0.0 && s.at[1] < 844.0).collect(); if all.is_empty() { return self.paint(4); } let s = &all[self.roll(all.len())]; self.steps.push(format!("{} \u{201c}{}\u{201d}", s.kind, s.words.chars().take(40).collect::<String>())); let p = [s.at[0] + s.at[2] / 2.0, s.at[1] + s.at[3] / 2.0]; return self.touch(p, p); }
        }; self.steps.push(what.into()); self.touch(from, to);
    }
}
/// What the owner did on their iPhone when it closed: from a chat to the person, and back.
#[test] fn from_a_chat_to_whoever_it_is_with() {
    let who: BTreeSet<String> = { let mut h = Hand::new(1); h.press("แชท"); h.paint(20); h.host.app.spoken().into_iter().filter(|s| s.kind == "button" && s.at[3] > 50.0 && (s.words.contains(" · ") || s.words.contains(", "))).map(|s| s.words.split(',').next().unwrap_or_default().to_string()).collect() }; assert!(who.len() > 3, "{who:?}");
    for w in who { let mut h = Hand::new(1); h.press("แชท"); h.paint(20); h.press(&w); h.paint(20); if !h.host.app.spoken().iter().any(|s| s.words.starts_with(&w) && s.kind == "button") { continue; } h.press(&w); h.paint(20); if h.host.app.spoken().iter().any(|s| s.words == "เปิดห้อง") { h.press("เปิดห้อง"); h.paint(20); h.touch([2.0, 420.0], [340.0, 420.0]); h.paint(20); } }
}
#[test] fn wherever_one_goes_the_app_goes_on() {
    let ways: Vec<u64> = match std::env::var("WAY") { Ok(w) => vec![w.parse().expect("a number")], _ => (1..=std::env::var("WANDER").ok().and_then(|n| n.parse().ok()).unwrap_or(6)).collect() };
    for n in ways { println!("way {n}"); let mut h = Hand::new(n); for _ in 0..40 { h.step(); if std::env::var("WAY").is_ok() { println!("  {}", h.steps.last().cloned().unwrap_or_default()); } } }
}
