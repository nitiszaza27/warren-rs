//! The way to Warren's server: it carries what the engine asks for and brings back what was said. It understands none of it, but for
//! who is signed in: that stays here (docs/api.md §1), in the system's own safe, and the engine never sees it.
use crate::{Back, Set};
use futures_util::{SinkExt, StreamExt};
use reqwest::{Client, Method, RequestBuilder, Url, header::{AUTHORIZATION, CONTENT_TYPE, COOKIE, HeaderMap, SET_COOKIE}, multipart::{Form, Part}};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex, MutexGuard, OnceLock, atomic::{AtomicU64, Ordering::Relaxed}}, time::{Duration, SystemTime}};
use tokio::{runtime::{Builder, Handle}, sync::{Semaphore, mpsc}};
use tokio_tungstenite::{WebSocketStream, tungstenite::{Message, handshake::{client::generate_key, derive_accept_key}, protocol::{Role, WebSocketConfig}}};
use winit::event_loop::EventLoopProxy;

/// How much the pictures that came once may take up on the disk.
const SHELF: u64 = 256 << 20;
/// The server let this line go because the same person has more than sixteen: opened again by itself, it would push out another.
const CROWDED: &str = "too many lines";

/// Who is signed in: a token (`X-Warren-Session`), or the cookie of a server that does not give those out yet.
#[derive(Clone, Default, PartialEq, Debug)]
struct Pass { token: String, cookie: String }
impl Pass {
    fn read(t: &str) -> Pass { let v: serde_json::Value = serde_json::from_str(t).unwrap_or_default(); let s = |k: &str| v[k].as_str().unwrap_or("").to_string(); Pass { token: s("token"), cookie: s("cookie") } }
    fn show(&self) -> String { serde_json::json!({ "token": self.token, "cookie": self.cookie }).to_string() }
    /// What the answer to a request that went out `with` this says about it; `over`: that the login is no more. True: it is another one now.
    fn hear(&mut self, over: bool, h: &HeaderMap, with: &Pass) -> bool {
        // an old request's answer may come after somebody signed in anew: it says nothing about them
        let was = self.clone(); let new = h.get("x-warren-session").map(|t| t.to_str().unwrap_or("").trim().to_string()); match new { Some(t) if !t.is_empty() => self.token = t, Some(_) if self.token == with.token => self.token.clear(), _ => {} } if over && self == with { *self = Pass::default(); }
        for c in h.get_all(SET_COOKIE).iter().filter_map(|c| c.to_str().ok()) {
            let mut bits = c.split(';').map(str::trim); let Some((name, value)) = bits.next().and_then(|p| p.split_once('=')) else { continue }; let over = value.is_empty() || bits.any(|b| b.eq_ignore_ascii_case("max-age=0"));
            let mut all: Vec<&str> = self.cookie.split("; ").filter(|p| !p.is_empty() && p.split('=').next() != Some(name)).collect(); let new = format!("{name}={value}"); if !over { all.push(&new); } self.cookie = all.join("; ");
        }
        *self != was
    }
}

struct Way { quick: Client, plain: Client, base: Url, pass: Mutex<Pass>, back: EventLoopProxy<Back>, shelf: PathBuf, six: Semaphore, safe: crate::Safe }
#[derive(Clone)]
pub struct Line { way: Arc<Way>, run: Handle, tell: Option<mpsc::UnboundedSender<String>>, now: Arc<AtomicU64> }

impl Way {
    fn url(&self, path: &str) -> Option<Url> { self.base.join(path).ok().filter(|u| matches!(u.scheme(), "http" | "https")) }
    fn ours(&self, u: &Url) -> bool { u.origin() == self.base.origin() }
    /// What every request to our own server carries, and nobody else's gets to see.
    fn sign(&self, r: RequestBuilder, u: &Url) -> (RequestBuilder, Pass) {
        if !self.ours(u) { return (r, Pass::default()); } let r = r.header("X-Warren", "1").header("X-Warren-App", "windows").header("Accept-Language", crate::speaks()); if !(u.path().starts_with("/api/") || u.path() == "/gateway") { return (r, Pass::default()); }
        let p = self.pass().clone(); let r = if p.token.is_empty() { r } else { r.header(AUTHORIZATION, format!("Bearer {}", p.token)) }; (if p.cookie.is_empty() { r } else { r.header(COOKIE, p.cookie.clone()) }, p)
    }
    fn pass(&self) -> MutexGuard<'_, Pass> { self.pass.lock().unwrap_or_else(|e| e.into_inner()) }
    fn hear(&self, over: bool, h: &HeaderMap, with: &Pass) { let mut p = self.pass(); if p.hear(over, h, with) { self.safe.keep(&p.show()); } }
    /// Whoever was signed in is not any more.
    fn forget(&self, with: &Pass) { let mut p = self.pass(); if *p == *with { *p = Pass::default(); self.safe.keep(&p.show()); } }
    async fn say(&self, (r, with): (RequestBuilder, Pass), id: u32) {
        let (status, body) = match r.send().await { Ok(a) => { let (s, h, ours) = (a.status().as_u16(), a.headers().clone(), self.ours(a.url())); let b = a.bytes().await.map(|b| String::from_utf8_lossy(&b).into_owned()); if ours { self.hear(s == 401 && b.as_ref().is_ok_and(|b| over(b)), &h, &with); } b.map_or((0, String::new()), |b| (s, b)) } Err(e) => { crate::note(&format!("no answer: {}", e.without_url())); (0, String::new()) } };
        let _ = self.back.send_event(Back::Answer { id, status: status.into(), body });
    }
    /// The open line, from the first word to the last.
    async fn open(&self, turn: u64, now: &AtomicU64, mut out: mpsc::UnboundedReceiver<String>) -> Result<(), String> {
        let u = self.url("/gateway").ok_or("no address")?; let key = generate_key();
        let (r, with) = self.sign(self.plain.get(u.clone()), &u); let r = r.header("Connection", "Upgrade").header("Upgrade", "websocket").header("Sec-WebSocket-Version", "13").header("Sec-WebSocket-Key", &key).send();
        let r = tokio::time::timeout(Duration::from_secs(20), r).await.map_err(|_| "the open line: nobody answered")?.map_err(|e| e.without_url().to_string())?;
        if r.status().as_u16() == 401 { self.forget(&with); let _ = self.back.send_event(Back::Ended { turn }); return Ok(()); }
        if r.status().as_u16() != 101 || r.headers().get("sec-websocket-accept").is_none_or(|a| a.as_bytes() != derive_accept_key(key.as_bytes()).as_bytes()) { return Err(format!("the open line was refused: {}", r.status())); }
        let far = r.upgrade().await.map_err(|e| e.to_string())?; let set = WebSocketConfig::default().max_message_size(Some(8 << 20)).max_frame_size(Some(8 << 20));
        let (mut to, mut from) = WebSocketStream::from_raw_socket(far, Role::Client, Some(set)).await.split(); if now.load(Relaxed) != turn { return Ok(()); } let _ = self.back.send_event(Back::Socket { turn, on: true });
        let hear = async { while let Some(m) = from.next().await { match m { Ok(Message::Text(t)) => { let _ = self.back.send_event(Back::Heard { turn, text: t.as_str().to_string() }); } Ok(Message::Close(c)) => { match c.map(|c| u16::from(c.code)) { Some(4001 | 4004) => { self.forget(&with); let _ = self.back.send_event(Back::Ended { turn }); } Some(4008) => { let _ = self.back.send_event(Back::Crowded { turn }); return Err(CROWDED.into()); } _ => {} } return Ok(()) } Ok(_) => {} Err(e) => return Err(e.to_string()) } } Ok(()) };
        let say = async { while let Some(t) = out.recv().await { if to.send(Message::text(t)).await.is_err() { return Ok(()); } } let _ = to.close().await; Ok::<(), String>(()) };
        futures_util::future::select(std::pin::pin!(hear), std::pin::pin!(say)).await.factor_first().0
    }
}

/// For what is asked and answered; and for the line that stays open, which must be HTTP/1.1 and may take as long as it likes.
fn clients() -> (Client, Client) {
    let make = || Client::builder().user_agent(concat!("Warren/", env!("CARGO_PKG_VERSION"), " (Windows)")).connect_timeout(Duration::from_secs(12)).tcp_keepalive(Duration::from_secs(30)).pool_max_idle_per_host(6).referer(false);
    // a plain proxy is found by itself; one that a network's own script names has to be asked for, once
    let make = || if crate::sys::scripted() { make().proxy(reqwest::Proxy::custom(|u| { static WAY: OnceLock<Option<Url>> = OnceLock::new(); WAY.get_or_init(|| crate::sys::proxy(u.as_str()).and_then(|p| p.parse().ok())).clone() })) } else { make() };
    let plain = make().http1_only().no_gzip().build().unwrap_or_default(); let quick = make().timeout(Duration::from_secs(30)).build().unwrap_or_default();
    (quick, plain)
}
impl Line {
    pub fn new(set: &Set, back: EventLoopProxy<Back>) -> Line {
        let run = Builder::new_current_thread().enable_io().enable_time().build().expect("a thread for the network"); let hand = run.handle().clone(); std::thread::Builder::new().name("line".into()).spawn(move || run.block_on(std::future::pending::<()>())).expect("a thread for the network");
        let (quick, plain) = clients();
        let shelf = set.home.join("pictures"); let _ = std::fs::create_dir_all(&shelf); let safe = set.safe(); let pass = Mutex::new(Pass::read(&safe.look().unwrap_or_default()));
        Line { way: Arc::new(Way { quick, plain, base: set.base.clone(), pass, back, shelf, six: Semaphore::new(6), safe }), run: hand, tell: None, now: Arc::default() }
    }
    pub fn call(&self, id: u32, method: &str, path: &str, body: Option<String>) {
        let way = self.way.clone(); let (Some(u), Ok(m)) = (way.url(path), Method::from_bytes(method.as_bytes())) else { return }; let (mut r, with) = way.sign(way.quick.request(m, u.clone()), &u); if let Some(b) = body { r = r.header(CONTENT_TYPE, "application/json").body(b); }
        // signed out is signed out, whether the server hears of it or not
        if path == "/api/auth/logout" { way.forget(&with); } self.run.spawn(async move { way.say((r, with), id).await });
    }
    /// A photo that is on this machine.
    /// `name`: what a file is called that goes as it is.
    pub fn upload(&self, id: u32, kind: String, file: PathBuf, name: Option<String>, cut: Option<[f32; 4]>) {
        let way = self.way.clone(); let Some(u) = way.url("/api/uploads") else { return };
        // (what is written in a film beside its pictures the server takes out, as it does for the website: worker/img/clean.ts)
        let film = file.extension().is_some_and(|e| e == "mp4"); if name.is_some() || film {
            self.run.spawn(async move { let Some(d) = tokio::task::spawn_blocking(move || std::fs::read(file).ok()).await.ok().flatten() else { let _ = way.back.send_event(Back::Answer { id, status: 415, body: String::new() }); return }; let p = Part::bytes(d).file_name(name.unwrap_or("clip.mp4".into())); let (r, with) = way.sign(way.quick.post(u.clone()), &u); way.say((r.timeout(Duration::from_secs(180)).multipart(Form::new().text("kind", kind).part("file", p)), with), id).await; }); return;
        }
        self.run.spawn(async move {
            // (a song was made ready when it was chosen: core/src/tape.rs)
            if kind == "song" { let kind_of = file.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default(); let is = match kind_of.as_str() { "mp3" => "audio/mpeg", "wav" => "audio/wav", _ => "audio/mp4" }; let p = tokio::task::spawn_blocking(move || std::fs::read(file)).await.ok().and_then(Result::ok).and_then(|d| Part::bytes(d).file_name(format!("song.{kind_of}")).mime_str(is).ok()); let Some(p) = p else { let _ = way.back.send_event(Back::Answer { id, status: 415, body: String::new() }); return }; let (r, with) = way.sign(way.quick.post(u.clone()), &u); return way.say((r.timeout(Duration::from_secs(240)).multipart(Form::new().text("kind", kind).part("file", p)), with), id).await; }
            // one that moves lies beside its first picture, and a piece is cut of that one. What is not a picture does not go out at all
            let most = most(&kind); let d = tokio::task::spawn_blocking(move || if let Some(c) = cut { crate::pics::piece(&std::fs::read(file).ok()?, c) } else { [file.with_extension("gif"), file].iter().find_map(|f| std::fs::read(f).ok()).and_then(|d| crate::pics::to_send(&d, most)) }).await.ok().flatten();
            let Some((d, is)) = d else { crate::note("a picture that cannot be sent"); let _ = way.back.send_event(Back::Answer { id, status: 415, body: String::new() }); return };
            let Ok(p) = Part::bytes(d).file_name(format!("photo.{is}")).mime_str(&format!("image/{is}")) else { return }; let (r, with) = way.sign(way.quick.post(u.clone()), &u); way.say((r.timeout(Duration::from_secs(120)).multipart(Form::new().text("kind", kind).part("file", p)), with), id).await;
        });
    }
    /// The picture for links to your page, bare, and which page it was painted from.
    pub fn card(&self, id: u32, path: &str, rev: i64, jpeg: Option<Vec<u8>>) {
        let way = self.way.clone(); let (Some(u), Some(d)) = (way.url(path), jpeg) else { let _ = self.way.back.send_event(Back::Answer { id, status: 0, body: String::new() }); return };
        let (r, with) = way.sign(way.quick.put(u.clone()), &u); self.run.spawn(async move { way.say((r.timeout(Duration::from_secs(60)).header(CONTENT_TYPE, "image/jpeg").header("X-Warren-Page", rev.to_string()).body(d), with), id).await });
    }
    /// Something at an address, the way it came the first time if it did: what our server hands out under one name never changes. Its key may end in "#" and how it is shaped, which is not part of where it is.
    pub fn get(&self, key: &str, done: impl FnOnce(Option<Vec<u8>>) + Send + 'static) {
        let way = self.way.clone(); let Some(mut u) = way.url(key.split('#').next().unwrap_or("")) else { return done(None) }; u.set_fragment(None);
        self.run.spawn(async move {
            let at = way.shelf.join(name(u.as_str())); let file = at.clone(); if let Ok(Some(d)) = tokio::task::spawn_blocking(move || from_shelf(&file)).await { return done(Some(d)); }
            let Ok(_turn) = way.six.acquire().await else { return done(None) }; let r = way.sign(way.quick.get(u.clone()), &u).0.timeout(Duration::from_secs(120)).send().await; let Some(r) = r.ok().filter(|r| r.status().is_success()) else { return done(None) };
            let Ok(d) = r.bytes().await else { return done(None) }; let d = d.to_vec(); let copy = d.clone(); drop(tokio::task::spawn_blocking(move || crate::write(&at, &copy))); done(Some(d));
        });
    }
    // ---- the open line
    pub fn socket(&mut self, on: bool) {
        let turn = self.now.fetch_add(1, Relaxed) + 1; self.tell = None; if !on { return; } let (to, out) = mpsc::unbounded_channel(); self.tell = Some(to); let (way, now) = (self.way.clone(), self.now.clone());
        self.run.spawn(async move { match way.open(turn, &now, out).await { Err(e) if e == CROWDED => return, Err(e) => crate::note(&e), Ok(()) => {} } let _ = way.back.send_event(Back::Socket { turn, on: false }); });
    }
    pub fn tell(&self, t: String) { if let Some(o) = &self.tell { let _ = o.send(t); } }
    /// Is this word from the line that is open now, and not from one that was hung up?
    pub fn current(&self, turn: u64) -> bool { self.now.load(Relaxed) == turn }
    /// Whoever was signed in is gone, and with them every picture the server sent; once more a moment later, for those that were on their way.
    pub fn forget(&self) { let d = self.way.shelf.clone(); std::thread::spawn(move || { tidy(&d, 0); std::thread::sleep(Duration::from_secs(4)); tidy(&d, 0); }); }
    /// The oldest pictures go when there are too many.
    pub fn tidy(&self) { let d = self.way.shelf.clone(); std::thread::spawn(move || tidy(&d, SHELF)); }
}

/// How many bytes the server takes of each kind (shared/limits.ts, UPLOAD_LIMITS).
fn most(kind: &str) -> usize { (match kind { "attachment" => 25, "story" => 30, "banner" | "bg" | "post" => 10, _ => 5 }) << 20 }
/// Is this what the server says when a login is over? A wrong password is a 401 too, and says nothing about whoever is signed in.
fn over(body: &str) -> bool { serde_json::from_str::<serde_json::Value>(body).is_ok_and(|v| v["error"]["code"] == "unauthorized") }
/// A file's name for an address.
fn name(u: &str) -> String { let mut h = [0xcbf2_9ce4_8422_2325u64, 0x9ae1_6a3b_2f90_404f]; for b in u.bytes() { h[0] = (h[0] ^ u64::from(b)).wrapping_mul(0x100_0000_01b3); h[1] = (h[1].rotate_left(5) ^ u64::from(b)).wrapping_mul(0x9e37_79b9_7f4a_7c15); } format!("{:016x}{:016x}", h[0], h[1]) }
fn from_shelf(p: &Path) -> Option<Vec<u8>> { let d = std::fs::read(p).ok().filter(|d| !d.is_empty())?; if let Ok(f) = std::fs::File::options().write(true).open(p) { let _ = f.set_modified(SystemTime::now()); } Some(d) }
fn tidy(d: &Path, most: u64) {
    let mut all: Vec<(SystemTime, u64, PathBuf)> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|f| { let m = f.metadata().ok()?; Some((m.modified().ok()?, m.len(), f.path())) }).collect();
    let mut sum: u64 = all.iter().map(|f| f.1).sum(); if sum <= most { return; } all.sort(); for (_, n, p) in all { if sum <= most / 4 * 3 { break; } if std::fs::remove_file(p).is_ok() { sum -= n; } }
}

#[cfg(test)] mod tests {
    use super::*;
    fn heads(h: &[(&'static str, &'static str)]) -> HeaderMap { h.iter().map(|(k, v)| (reqwest::header::HeaderName::from_static(k), v.parse().unwrap())).collect() }
    #[test] fn the_token_is_kept_until_the_server_takes_it_back() {
        let none = Pass::default(); let mut p = none.clone(); assert!(!p.hear(false, &heads(&[("content-type", "x")]), &none)); assert!(p.hear(false, &heads(&[("x-warren-session", "abc")]), &none)); let abc = p.clone(); assert!(!p.hear(false, &heads(&[]), &abc)); assert_eq!(p.token, "abc"); assert_eq!(Pass::read(&p.show()), p);
        assert!(!p.hear(true, &heads(&[("x-warren-session", "")]), &none), "a wrong password, or a late answer: not about this one"); assert!(p.hear(false, &heads(&[("x-warren-session", "new")]), &abc)); assert!(!p.hear(true, &heads(&[("x-warren-session", "")]), &abc)); assert_eq!(p.token, "new"); let new = p.clone(); assert!(!p.hear(false, &heads(&[]), &new)); assert!(p.hear(true, &heads(&[]), &new)); assert_eq!(p, none);
        assert!(over(r#"{"error":{"code":"unauthorized","message":""}}"#)); assert!(!over(r#"{"error":{"code":"invalid_credentials"}}"#)); assert!(!over("<html>"), "somebody else's page, in front of the network");
    }
    #[test] fn todays_server_gives_a_cookie() {
        let mut p = Pass::default(); let w = Pass::default(); p.hear(false, &heads(&[("set-cookie", "s=1; Path=/; HttpOnly"), ("set-cookie", "t=2")]), &w); assert_eq!(p.cookie, "s=1; t=2"); p.hear(false, &heads(&[("set-cookie", "s=3; Max-Age=100")]), &w); assert_eq!(p.cookie, "t=2; s=3"); p.hear(false, &heads(&[("set-cookie", "s=; Max-Age=0; Path=/"), ("set-cookie", "t=9; Max-Age=0")]), &w); assert_eq!(p.cookie, "");
    }
    /// cargo test -p warren-windows -- --ignored    asks the real server whether it is well: the system's own TLS, HTTP/2 for the many small things
    #[test] #[ignore = "asks the real server"] fn the_real_server_is_reached_safely() {
        let run = Builder::new_current_thread().enable_all().build().unwrap(); let (quick, plain) = clients(); let ask = |c: &Client| run.block_on(async { c.get("https://warren.watsocial.net/api/health").send().await }).unwrap(); let (a, b) = (ask(&quick), ask(&plain));
        println!("{} {:?}, {} {:?}", a.status(), a.version(), b.status(), b.version()); assert!(a.status().is_success() && b.status().is_success()); assert_eq!((a.version(), b.version()), (reqwest::Version::HTTP_2, reqwest::Version::HTTP_11));
        assert!(run.block_on(async { quick.get("https://expired.badssl.com/").send().await }).is_err(), "a certificate that ran out is not believed");
    }
    #[test] fn the_shelf_lets_go_of_what_was_seen_longest_ago() {
        let d = std::env::temp_dir().join(crate::random()); std::fs::create_dir_all(&d).unwrap(); for i in 0..8u64 { let p = d.join(name(&format!("/media/{i}"))); std::fs::write(&p, [0u8; 100]).unwrap(); std::fs::File::options().write(true).open(&p).unwrap().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1000 + i)).unwrap(); }
        assert!(from_shelf(&d.join(name("/media/0"))).is_some(), "seen now"); tidy(&d, 400); let left: Vec<bool> = (0..8).map(|i| d.join(name(&format!("/media/{i}"))).exists()).collect(); assert_eq!(left, [true, false, false, false, false, false, true, true]); std::fs::remove_dir_all(d).unwrap();
    }
}
