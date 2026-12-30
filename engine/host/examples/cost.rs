//! What a frame of the feed costs while it is scrolled: cost [width] [height] [points a frame]
//! And of every other place: cost places [width] [height] [part of a name…], one line each: "chat weirdcore", "page 2007", "tray", "swipe", "feed", "film".
//! For each: what it costs to come there for the first time (the worst frame, and what was handed over for it), while somebody scrolls, and when nobody
//! does anything any more: how many frames are laid out and painted in the first minute and in the one after, by a shell that sleeps as the iPhone's does.
//! HOUSE=<file>, DARK=0, PX=1 as in shots.rs. SHOTS=<folder> keeps a picture of each, as it stands. Nobody else should be building while this runs.
use std::{collections::HashMap, fs, time::Instant};
use warren_paint::STILL;
use warren_host::{Host, instance};
fn rgba(p: &str) -> (u32, u32, Vec<u8>) { let i = image::open(p).unwrap_or_else(|e| panic!("{p}: {e}")).to_rgba8(); (i.width(), i.height(), i.into_raw()) }
fn hand(host: &mut Host) {
    for (i, k) in host.app.wants() { if k.starts_with("emoji:") { continue; }
        let (w, h, mut px) = rgba(&if let Some(f) = k.strip_prefix("era/") { format!("eras/art/{f}") } else if let Some(f) = k.strip_prefix("scene/") { format!("../public/kit/scenes/{f}.jpg") } else { format!("../public/kit/pfp/{k}.jpg") });
        for p in px.chunks_exact_mut(4) { let a = p[3] as u16; for c in &mut p[..3] { *c = ((*c as u16 * a + 127) / 255) as u8; } } host.photo(i, w, h, &px); }
}
/// What this thread has done, in ms of a core at 4 GHz: whatever else the machine does meanwhile, and however fast it runs just now, does not count.
#[cfg(target_os = "macos")] fn done() -> f64 { #[repr(C)] #[derive(Default)] struct Cpi([u64; 2]); unsafe extern "C" { fn thread_selfcounts(kind: u32, to: *mut Cpi, size: usize) -> i32; } let mut c = Cpi::default(); unsafe { thread_selfcounts(1, &mut c, 16) }; c.0[1] as f64 / 4e6 }
#[cfg(not(target_os = "macos"))] fn done() -> f64 { static T: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now); T.elapsed().as_secs_f64() * 1000.0 }
struct Work(f64); impl Work { fn now() -> Work { Work(done()) } }
fn ms(t: Work) -> f32 { (done() - t.0) as f32 }
/// A house in which that somebody and you have said a lot, in this look.
fn talked(look: Option<&str>) -> warren_core::data::House {
    let mut h: warren_core::data::House = serde_json::from_str(&fs::read_to_string(std::env::var("HOUSE").unwrap_or("house.json".into())).unwrap()).unwrap();
    let r = h.rooms.iter_mut().find(|r| r.id == "kittie").unwrap(); if let Some(l) = look { r.look = l.into(); } let first = r.talk.clone(); let mut all = vec![];
    for n in 0..14 { for m in &first { let mut m = m.clone(); m.id = format!("{}-{n}", m.id); if !m.text.is_empty() { m.text = format!("{} {n}", m.text); } all.push(m); } } all.extend(first); r.talk = all; h
}
fn host(house: warren_core::data::House, w: f32, h: f32, px: f32) -> Host {
    let mut host = pollster::block_on(Host::new(instance(wgpu::Backends::PRIMARY), None, house, w, h, px)).unwrap(); if w < 760.0 { host.app.fingers(true); host.resize(w, h, px, [62.0, 34.0]); }
    for f in fs::read_dir("fonts").unwrap().flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { host.font(p.file_stem().unwrap().to_str().unwrap(), fs::read(&p).unwrap()); } }
    host.app.clock(1_798_044_480_000, 420); host.app.manner("th", std::env::var("DARK").map_or(true, |d| d != "0")); host
}
/// One frame as `Host::frame` makes it, each part of it by itself: laid out, handed to the card, painted by the card (all in ms).
#[derive(Default, Clone, Copy)] struct One { lay: f32, give: f32, items: f32, layers: f32, seen: f32 }
impl One { fn all(&self) -> f32 { self.lay + self.give } }
struct Win { view: wgpu::TextureView, size: [f32; 2], px: f32, deep: bool }
impl Win {
    fn new(host: &Host, w: f32, h: f32, px: f32) -> Win { let size = wgpu::Extent3d { width: (w * px) as u32, height: (h * px) as u32, depth_or_array_layers: 1 }; let t = host.painter.device.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: STILL, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[], texture_binding_view_dimension: None }); Win { view: t.create_view(&Default::default()), size: [w, h], px, deep: false } }
    fn one(&self, host: &mut Host, dt: f32) -> One {
        let [w, h] = self.size; host.painter.work = [0.0; 2]; let t = Work::now(); host.app.tick(dt); let doors = { if host.app.kit().full { host.app.kit().clear(); } let p = &host.painter; host.app.stills(|w| p.has_film(w as u32)) }; let mut lay = ms(t);
        let t = Work::now(); let puts = std::mem::take(&mut host.app.kit().puts); host.painter.put(puts); for (id, s) in doors { let px = if s.film == warren_core::app::DARK { 1.0 } else { 1.5 }; host.painter.still(id, s.size, px, s); } let mut give = ms(t);
        let t = Work::now(); let mut scenes = host.app.frame(); if host.app.kit().full { println!("   (a sheet is full)"); scenes = host.app.frame(); } lay += ms(t);
        let t = Work::now(); let puts = std::mem::take(&mut host.app.kit().puts); host.painter.put(puts); for (room, px, s) in host.app.boards() { host.painter.board(warren_core::pen::Pic::Board(room), s.size, px, s); }
        let (win, px) = host.app.laid_out(self.size, self.px); host.painter.draw(&self.view, STILL, win, px, 0.0, &scenes); give += ms(t); if self.deep { return One::default(); } let _ = host.painter.device.poll(wgpu::PollType::wait_indefinitely());
        let mut sum = 0.0; for s in &scenes { for i in &s.items { let q = i.quad; let (x, y, a, b) = (q.a[1] + s.at[0], q.a[2] + s.at[1], q.b[0], q.b[1]); let r = |lo: f32, hi: f32, a: f32, b: f32| (hi.min(b) - lo.max(a)).max(0.0); sum += if q.a[0] < 0.5 { w * h } else { r(x - a, x + a, 0.0, w) * r(y - b, y + b, 0.0, h) }; } }
        One { lay, give, items: host.painter.work[0], layers: sum / (w * h), seen: host.painter.work[1] }
    }
}
/// Pictures are read on another thread in the app; what counts here is handing them over, which nothing else can happen beside.
#[derive(Default)] struct Hands { many: usize, bytes: f32, all: f32, worst: f32, which: String }
fn place(k: &str) -> String { if let Some(f) = k.split(['#', '?']).next().unwrap().strip_prefix("/kit/") { format!("../public/kit/{f}") } else if let Some(f) = k.strip_prefix("era/") { format!("eras/art/{f}") } else if let Some(f) = k.strip_prefix("scene/") { format!("../public/kit/scenes/{f}.jpg") } else { format!("../public/kit/pfp/{k}.jpg") } }
fn give(host: &mut Host, h: &mut Hands) {
    for (i, k) in host.app.wants() { if k.starts_with("emoji:") || k.starts_with("/media/") { continue; }
        let (w, hh, mut px) = rgba(&place(&k));
        for p in px.chunks_exact_mut(4) { let a = p[3] as u16; for c in &mut p[..3] { *c = ((*c as u16 * a + 127) / 255) as u8; } }
        let t = Work::now(); host.photo(i, w, hh, &px); let t = ms(t); h.many += 1; h.bytes += (w * hh * 4) as f32 / 1e6; h.all += t; if t > h.worst { h.worst = t; h.which = format!("{k} {w}x{hh}"); } }
}
fn press(host: &mut Host, words: &str) -> bool { host.app.frame(); let all = host.app.spoken(); let Some(s) = all.iter().find(|s| s.kind != "words" && s.kind != "message" && s.words.contains(words)) else { println!("!! nothing here is called {words}"); return false }; let (x, y) = (s.at[0] + s.at[2] / 2.0, s.at[1] + s.at[3] / 2.0); host.app.down(x, y); host.app.up(); true }
fn places(a: &[String]) {
    let n: Vec<f32> = a.iter().filter_map(|v| v.parse().ok()).collect(); let (w, h) = (n.first().copied().unwrap_or(402.0), n.get(1).copied().unwrap_or(874.0)); let px = std::env::var("PX").ok().and_then(|p| p.parse().ok()).unwrap_or(if w < 760.0 { 3.0 } else { 2.0 }); let only: Vec<&String> = a.iter().filter(|v| v.parse::<f32>().is_err()).collect();
    let looks = ["plain", "weirdcore", "dreamcore", "coquette", "sunmoon", "lovelock", "bff", "cabincore", "lofi", "forestcore", "wintercore", "cybercore", "webcore", "vaporwave", "1998", "2001", "2004", "2007", "2008", "2009", "2011", "2014", "2016", "2020"];
    let years = [("1998", "raven"), ("2001", "luna"), ("2004", "vesper"), ("2007", "kittie"), ("2008", "oat"), ("2009", "yuki"), ("2011", "fon"), ("2014", "earn"), ("2016", "non"), ("2020", "vin"), ("film", "base")];
    let mut all: Vec<(String, String)> = vec![("feed".into(), String::new()), ("swipe".into(), String::new()), ("tray".into(), "weirdcore".into())]; all.extend(looks.iter().map(|l| (format!("chat {l}"), l.to_string()))); all.extend(years.iter().map(|y| (format!("page {}", y.0), y.1.to_string())));
    println!("{w}x{h} at {px}. ms: coming there, its worst frame (laid out + handed over), pictures handed over (all, the worst); scrolled: laid out / handed over, one in twenty, worst; the graphics card; things, times covered (of that cut away); MB of pictures; at rest: laid out, painted in the 1st minute, in the 2nd");
    for (name, what) in all { if !only.is_empty() && !only.iter().any(|o| name.contains(o.as_str())) { continue; }
        let mut host = host(talked(name.starts_with("chat").then_some(what.as_str()).or(name.eq("tray").then_some("weirdcore"))), w, h, px); let mut win = Win::new(&host, w, h, px); let mut hands = Hands::default(); let dt = 1.0 / 120.0;
        for k in 0..150 { win.one(&mut host, dt); if k % 10 == 0 { give(&mut host, &mut hands); } }
        let before = if name == "tray" { host.app.key("4"); for _ in 0..60 { win.one(&mut host, dt); } press(&mut host, "xX kittie Xx"); for k in 0..120 { win.one(&mut host, dt); if k % 10 == 0 { give(&mut host, &mut hands); } } 0 } else if name.starts_with("chat") { host.app.key("4"); for k in 0..60 { win.one(&mut host, dt); if k % 10 == 0 { give(&mut host, &mut hands); } } 0 } else { 0 }; let _ = before;
        // coming there
        hands = Hands::default(); match name.split(' ').next().unwrap() { "feed" => {} "swipe" => host.app.key("2"), "tray" => { press(&mut host, "ธีมแชท"); } "chat" => { press(&mut host, "xX kittie Xx"); } _ => host.app.enter(&what) }
        let mut come: Vec<One> = vec![]; for k in 0..120 { come.push(win.one(&mut host, dt)); if k % 4 == 0 { give(&mut host, &mut hands); } } let worst = come.iter().copied().max_by(|a, b| a.all().total_cmp(&b.all())).unwrap();
        if std::env::var("BIG").is_ok() { for s in host.app.frame() { println!("  scene film {:x} at {:?} size {:?} cut {:?}", s.film, s.at, s.size, s.cut); for i in &s.items { let q = i.quad; let c = q.clip; let r = |lo: f32, hi: f32, a: f32, b: f32| (hi.min(b) - lo.max(a)).max(0.0); let area = r((q.a[1] - q.b[0]).max(c[0]), (q.a[1] + q.b[0]).min(c[2]), 0.0, w) * r((q.a[2] - q.b[1]).max(c[1]), (q.a[2] + q.b[1]).min(c[3]), 0.0, h) / (w * h); if area > 0.02 { println!("    kind {:2} covers {area:.2} at {:?} half {:?} r {} op {} rot {} tint {:?} m {:?} {:?}", q.a[0], &q.a[1..3], &q.b[..2], q.b[2], q.b[3], q.a[3], q.tint, q.m, i.pic); } } } }
        // moving about in it: once for the letters and pictures, once for the numbers
        let mut go: Vec<One> = vec![]; let kind = name.split(' ').next().unwrap().to_string(); let push = |host: &mut Host, k: usize| { let up = if k < 180 { 1.0 } else { -1.0 }; match kind.as_str() { "tray" => host.app.wheel(w * 0.5, h * 0.62, -14.0 * up, 0.0, 1), "swipe" => if k % 60 == 0 { host.app.key(if k < 180 { "down" } else { "up" }) }, "chat" => host.app.wheel(w * 0.6, h * 0.5, 0.0, 14.0 * up, 1), _ => host.app.wheel(w * 0.4, h * 0.5, 0.0, -14.0 * up, 1) } };
        for round in 0..2 { for k in 0..360 { push(&mut host, k); let o = win.one(&mut host, dt); if round == 1 { go.push(o); } else if k % 6 == 0 { give(&mut host, &mut hands); } } }
        // (one picture by itself is painted by a card that is half asleep: ten after each other, that is what one costs)
        win.deep = true; let mut card: Vec<f32> = vec![]; for ten in 0..36 { let t = Instant::now(); for k in 0..10 { push(&mut host, ten * 10 + k); win.one(&mut host, dt); } let _ = host.painter.device.poll(wgpu::PollType::wait_indefinitely()); card.push(t.elapsed().as_secs_f32() * 100.0); } card.sort_by(f32::total_cmp); host.app.wheel(w * 0.5, h * 0.5, 0.0, 0.0, 2);
                win.deep = false; let mid = |f: &dyn Fn(&One) -> f32, at: f32| { let mut v: Vec<f32> = go.iter().map(f).filter(|v| *v > 0.0).collect(); v.sort_by(f32::total_cmp); v[((v.len() - 1) as f32 * at) as usize] }; let mb = host.painter.weigh.values().sum::<u64>() as f32 / 1e6;
        if let Ok(d) = std::env::var("SHOTS") { for _ in 0..40 { host.pixels(); give(&mut host, &mut hands); } let (pw, ph, px) = host.pixels(); fs::create_dir_all(&d).unwrap(); image::save_buffer(format!("{d}/{}.png", name.replace(' ', "-")), &px, pw, ph, image::ColorType::Rgba8).unwrap(); }
        // nobody does anything any more: 30 a second until it has been quiet for a moment, then a look now and then (Room.swift)
        let mut rest = [[0u32; 2]; 2]; let mut at = 0.0f32; let mut napped = 0.0; let mut sleeps = false; while at < 120.0 { let dt = if !sleeps { 1.0 / 30.0 } else if napped < 3.0 { 0.25 } else { 1.0 }; if sleeps { host.idle(dt); napped += dt; } let moving = host.frame(if sleeps { 0.0 } else { dt }); at += dt; give(&mut host, &mut Hands::default()); let m = (at / 60.0).min(1.0) as usize; rest[m][0] += 1; if host.quiet() == 0.0 { rest[m][1] += 1; } if sleeps && (moving || host.quiet() < 0.1) { sleeps = false; } else if !sleeps && !moving && host.quiet() > 0.4 { sleeps = true; napped = 0.0; } }
        println!("{name:<16} come {:5.1} ({:4.1} + {:4.1}) pictures {:2}: {:5.1}, {:4.1} {:<34} | go {:.2} / {:.2}, 95% {:.2}, worst {:5.2}, card {:.2}, worst {:.2} | {:3.0} things, {:.1} covered ({:.2} painted) | {mb:5.0} MB | rest {:4} {:4}, {:4} {:4}", worst.all(), worst.lay, worst.give, hands.many, hands.all, hands.worst, hands.which, mid(&|o| o.lay, 0.5), mid(&|o| o.give, 0.5), mid(&|o| o.all(), 0.95), mid(&|o| o.all(), 1.0), card[card.len() / 2], card[card.len() - 1], mid(&|o| o.items, 0.5), mid(&|o| o.layers, 0.5), mid(&|o| o.seen, 0.5), rest[0][0], rest[0][1], rest[1][0], rest[1][1]);
    }
}
/// Ten talks and ten pages after each other as somebody goes through them, a few seconds each: how much the pictures take up meanwhile, and all of the program, in MB. Then which
/// pictures were painted from more than twice the points they are shown with each way (or from less than half of them): cost walk [w] [h]
fn walk(a: &[String]) {
    use warren_core::pen::Pic; let n: Vec<f32> = a.iter().filter_map(|v| v.parse().ok()).collect(); let (w, h) = (n.first().copied().unwrap_or(402.0), n.get(1).copied().unwrap_or(874.0)); let px = std::env::var("PX").ok().and_then(|p| p.parse().ok()).unwrap_or(if w < 760.0 { 3.0 } else { 2.0 });
    let mut host = host(talked(None), w, h, px); if w < 760.0 { host.room(96 << 20); } let mut names: HashMap<u32, (String, u32, u32)> = HashMap::new(); let mut shown: HashMap<Pic, f32> = HashMap::new(); let mut most = 0.0f32;
    let ids: Vec<String> = host.app.house.rooms.iter().skip(1).take(10).map(|r| r.id.clone()).collect(); let rss = || { let o = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().unwrap(); String::from_utf8_lossy(&o.stdout).trim().parse::<f32>().unwrap_or(0.0) / 1000.0 };
    let mut there = |host: &mut Host, name: &str| {
        let mut long = 0.0f32; for k in 0..240 { for (i, key) in host.app.wants() { if key.starts_with("emoji:") || key.starts_with("/media/") { continue; } let (w, hh, px) = rgba(&place(&key)); host.photo(i, w, hh, &px); names.insert(i, (key, w, hh)); }
            if (60..200).contains(&k) { host.app.wheel(w * 0.5, h * 0.5, 0.0, -14.0, 1); } if k == 200 { host.app.wheel(w * 0.5, h * 0.5, 0.0, 0.0, 2); }
            if k % 10 != 5 { let (t, turn) = (Work::now(), host.app.kit().turn); host.frame(1.0 / 60.0); let t = ms(t); if host.app.kit().turn != turn { println!("   (a sheet was full: {t:.1} ms)"); } if k > 0 { long = long.max(t); } continue; }
            // (what a page was painted with is only known in the moment it is)
            host.app.tick(1.0 / 60.0); let scenes = host.app.frame(); let boards = host.app.boards(); let (_, px) = host.app.laid_out([w, h], px); for (i, px) in scenes.iter().flat_map(|s| &s.items).map(|i| (i, px)).chain(boards.iter().flat_map(|(_, px, s)| s.items.iter().map(|i| (i, *px)))) { let Pic::Photo(n) = i.pic else { continue }; let (Some((_, tw, _)), q) = (names.get(&n), &i.quad) else { continue }; let tw = *tw as f32;
                let k = match q.a[0] as i32 { 8 => tw * q.rect[2].abs() / q.m[2], 2 | 13 => tw * q.rect[2].abs() / (2.0 * q.b[0] * px), 12 => tw / (q.rect[0] * px), _ => continue }; let s = shown.entry(i.pic).or_insert(k); *s = s.min(k); } }
        let mb = host.painter.weigh.values().sum::<u64>() as f32 / 1e6; most = most.max(mb); println!("{name:<22} {mb:5.0} MB of pictures, {:5.0} all of it, longest frame {long:.1} ms", rss());
    };
    there(&mut host, "feed"); for (id, look) in ids.iter().zip(["weirdcore", "dreamcore", "coquette", "lofi", "webcore", "1998", "2001", "2007", "2008", "2020"]) { let i = host.app.house.rooms.iter().position(|r| r.id == *id).unwrap(); host.app.house.rooms[i].look = look.into(); let name = host.app.house.rooms[i].name.clone(); host.app.key("4"); for _ in 0..30 { host.frame(1.0 / 60.0); } if press(&mut host, &name) { there(&mut host, &format!("chat {look}")); } } for id in &ids { host.app.enter(id); let at = host.app.at(); there(&mut host, &at); }
    host.app.key("1"); there(&mut host, "feed"); println!("the most {most:.0} MB"); let mut all: Vec<(f32, f32, String)> = shown.iter().filter_map(|(p, k)| { let Pic::Photo(n) = p else { return None }; let (name, w, h) = names.get(n)?; Some((*k, (*w * *h) as f32 * 16.0 / 3.0 / 1e6, format!("{name} {w}x{h}"))) }).collect(); all.sort_by(|a, b| (b.1 * (1.0 - 1.0 / b.0.max(1.0).powi(2))).total_cmp(&(a.1 * (1.0 - 1.0 / a.0.max(1.0).powi(2)))));
    let (sum, need) = all.iter().fold((0.0, 0.0), |s, a| (s.0 + a.1, s.1 + a.1 / a.0.max(1.0).powi(2))); println!("{} pictures {sum:.0} MB, as large as they are shown {need:.0} MB", all.len()); for a in all.iter().filter(|a| a.0 > 2.0).take(25) { println!("  {:4.1} times too fine, {:4.1} MB  {}", a.0, a.1, a.2); } for a in all.iter().filter(|a| a.0 < 0.5) { println!("  {:4.1} times enlarged  {}", 1.0 / a.0, a.2); }
}
/// What one layer of each kind of thing costs over a whole phone, by itself: cost kinds
fn kinds() {
    use warren_core::pen::{Item, Pic, Quad, Scene}; let (w, h, px) = (402.0f32, 874.0f32, 3.0f32); let mut host = host(talked(None), w, h, px); let win = Win::new(&host, w, h, px); host.app.frame(); for _ in 0..40 { win.one(&mut host, 0.01); give(&mut host, &mut Hands::default()); }
    let some: Vec<u8> = (0..1400 * 1400).flat_map(|i: u32| [(i % 251) as u8, (i / 1400 % 256) as u8, 90, 255]).collect(); let pic = Pic::Photo(1 << 20); host.painter.picture(pic, 1400, 1400, &some);
    let all = [("none", 9.0, 0.0), ("flat", 11.0, 0.0), ("flat, ring", 11.0, 2.0), ("flat, shadow", 11.0, -30.0), ("tile, same size", 12.0, 0.0), ("tile, soft", 12.0, 2.0), ("art", 13.0, 1.0), ("ramp", 14.0, 0.0), ("letters", 16.0, 0.0), ("ink", 3.0, 0.0), ("board", 17.0, 1.0), ("fade", 18.0, 0.0), ("frost", 19.0, 1.0), ("veil", 9.0, 1.0), ("glass", 1.0, 3.2), ("picture", 8.0, 1.0)];
    for (name, kind, m) in all {
        let q = Quad { a: [kind, w / 2.0, h / 2.0, 0.0], b: [w / 2.0, h / 2.0, 0.0, 0.9], tint: [0.4, 0.5, 0.6, 0.5], m: match kind as i32 { 11 if m < 0.0 => [0.0, 0.0, 30.0, 0.0], 13 => [1.0, 1.0, 1.0, 0.0], 14 => [0.0, 0.3, 0.6, 1.0], 18 => [0.0, 1.0, 0.0, 0.0], 1 => [m, 13.0, 0.0, 1.0], 8 => [1.0, 1.0, w * px, 1.0], _ => [m, 0.0, 1.0, 0.0] }, rect: match kind as i32 { 12 => [900.0, 900.0, 0.0, 0.0], 18 => [0.0, 1.0, 0.0, 1.0], _ => [0.0, 0.0, 1.0, 1.0] }, clip: [-1e5, -1e5, 1e5, 1e5] };
        let time = |n: usize| { let items: Vec<Item> = (0..n).map(|_| Item { quad: q, pic: if matches!(kind as i32, 8 | 12 | 13 | 17) { pic } else { Pic::None } }).collect(); vec![Scene { film: warren_core::app::DARK, at: [0.0; 2], size: [w, h], grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items }] };
        let mut v = [0.0f32; 2]; for (k, n) in [(0, 1), (1, 21)] { let s = time(n); let mut t: Vec<f32> = (0..9).map(|_| { let t = Instant::now(); for _ in 0..6 { host.painter.draw(&win.view, STILL, [w, h], px, 0.0, &s); } let _ = host.painter.device.poll(wgpu::PollType::wait_indefinitely()); t.elapsed().as_secs_f32() * 1000.0 / 6.0 }).collect(); t.sort_by(f32::total_cmp); v[k] = t[2]; } println!("{name:<16} {:.3} ms a layer (one alone {:.3})", (v[1] - v[0]) / 20.0, v[0]);
    }
}
/// Two folders of such pictures: how many pixels differ at all, by more than 3 of 255 (which no eye sees), how much at most, and where: cost same <folder> <folder>
fn same(a: &str, b: &str) {
    let mut all: Vec<String> = fs::read_dir(a).unwrap().flatten().map(|f| f.file_name().into_string().unwrap()).filter(|f| f.ends_with(".png")).collect(); all.sort();
    for f in all { let (Ok(x), Ok(y)) = (image::open(format!("{a}/{f}")), image::open(format!("{b}/{f}"))) else { println!("{f}: not in both"); continue }; let (x, y) = (x.to_rgba8(), y.to_rgba8()); if x.dimensions() != y.dimensions() { println!("{f}: another size"); continue }
        let (mut any, mut more, mut worst, mut at) = (0, 0, 0, (0, 0)); for (p, q) in x.enumerate_pixels().zip(y.pixels()).map(|((i, j, p), q)| ((i, j, p), q)) { let d = (0..3).map(|c| p.2[c].abs_diff(q[c])).max().unwrap(); if d > 0 { any += 1; } if d > 3 { more += 1; if more < 6 { println!("   {:?}: {:?} and {:?}", (p.0, p.1), &p.2.0[..3], &q.0[..3]); } } if d > worst { worst = d; at = (p.0, p.1); } }
        println!("{f:<24} {any:>8} differ, {more:>7} by more than 3, worst {worst:>3} at {at:?}"); }
}
/// The same pages opened again and again as if for the first time, for a profiler to look at: cost open <who> <times>
fn open(a: &[String]) {
    let mut host = host(talked(None), 402.0, 874.0, 3.0); let win = Win::new(&host, 402.0, 874.0, 3.0); for _ in 0..60 { win.one(&mut host, 0.01); give(&mut host, &mut Hands::default()); } let times = a.get(1).and_then(|t| t.parse().ok()).unwrap_or(20); let mut v = vec![];
    for _ in 0..times { host.app.key("1"); for _ in 0..80 { host.app.tick(0.02); } host.app.frame(); host.app.kit().clear(); host.app.kit().ty.forget(); host.app.enter(&a[0]); let mut worst = 0.0f32; for _ in 0..60 { let o = win.one(&mut host, 0.01); worst = worst.max(o.lay); } give(&mut host, &mut Hands::default()); v.push(worst); }
    v.sort_by(f32::total_cmp); println!("{}: laid out in {:.1} ms, the first time {:.1}", a[0], v[v.len() / 2], v[v.len() - 1]);
}
/// Somebody looks at a list for a moment and presses a name in it, the way it really goes: the longest frame while they look, while the finger is down, and as it opens. `cost press [w] [h] [ms they look]`
fn pressed(a: &[String]) {
    let n: Vec<f32> = a.iter().filter_map(|v| v.parse().ok()).collect(); let (w, h) = (n.first().copied().unwrap_or(402.0), n.get(1).copied().unwrap_or(874.0)); let look = n.get(2).copied().unwrap_or(1000.0); let px = if w < 760.0 { 3.0 } else { 2.0 };
    println!("{w}x{h}, looked at for {look} ms. ms laid out, the longest frame: while they look, finger down, opening");
    for who in ["raven", "luna", "vesper", "kittie", "oat", "yuki", "fon", "earn", "non", "vin"] {
        let mut host = host(talked(None), w, h, px); let win = Win::new(&host, w, h, px); let name = host.app.house.rooms.iter().find(|r| r.id == who).unwrap().name.clone(); let mut worst = [0.0f32; 3]; let mut place = String::new();
        for _ in 0..40 { win.one(&mut host, 0.01); give(&mut host, &mut Hands::default()); } let mut found = None;
        for key in ["5", "4", "3", "1"] { host.app.key(key); for _ in 0..12 { win.one(&mut host, 0.01); } if let Some(s) = host.app.spoken().into_iter().find(|s| s.words.contains(&name) && s.at[1] > 60.0 && s.at[1] + s.at[3] < h - 90.0) { place = host.app.at(); found = Some([s.at[0] + s.at[2] * 0.5, s.at[1] + s.at[3] / 2.0]); break; } }
        let Some([x, y]) = found else { println!("{who:<8} is on no list here"); continue };
        for _ in 0..(look / 8.0) as usize { worst[0] = worst[0].max(win.one(&mut host, 1.0 / 120.0).lay); } host.app.down(x, y); for _ in 0..10 { worst[1] = worst[1].max(win.one(&mut host, 1.0 / 120.0).lay); } host.app.up(); for _ in 0..80 { worst[2] = worst[2].max(win.one(&mut host, 1.0 / 120.0).lay); }
        println!("{who:<8} {:5.1} {:5.1} {:5.1}   {place} > {}", worst[0], worst[1], worst[2], host.app.at());
    }
}
fn main() {
    { let a: Vec<String> = std::env::args().skip(1).collect(); if a.first().is_some_and(|a| a == "press") { return pressed(&a[1..]); } }
    { let a: Vec<String> = std::env::args().skip(1).collect(); if a.first().is_some_and(|a| a == "places") { return places(&a[1..]); } if a.first().is_some_and(|a| a == "open") { return open(&a[1..]); } if a.first().is_some_and(|a| a == "kinds") { return kinds(); } if a.first().is_some_and(|a| a == "walk") { return walk(&a[1..]); } if a.first().is_some_and(|a| a == "same") { return same(&a[1], &a[2]); } }
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let (w, h, step) = (a.first().copied().unwrap_or(1470.0), a.get(1).copied().unwrap_or(849.0), a.get(2).copied().unwrap_or(24.0));
    let house = serde_json::from_str(&fs::read_to_string(std::env::var("HOUSE").unwrap_or("house.json".into())).unwrap()).unwrap(); let px = std::env::var("PX").ok().and_then(|p| p.parse().ok()).unwrap_or(2.0);
    let mut host = pollster::block_on(Host::new(instance(wgpu::Backends::PRIMARY), None, house, w, h, px)).unwrap();
    for f in fs::read_dir("fonts").unwrap().flatten() { let p = f.path(); if p.extension().is_some_and(|e| e == "ttf") { host.font(p.file_stem().unwrap().to_str().unwrap(), fs::read(&p).unwrap()); } }
    for (i, id) in Host::worlds().iter().enumerate() { let (pw, ph, px) = rgba(&format!("../public/kit/scenes/{id}.jpg")); host.poster(i as u32, pw, ph, &px); }
    host.app.clock(1_798_044_480_000, 420); host.app.manner("th", std::env::var("DARK").map_or(true, |d| d != "0"));
    let size = wgpu::Extent3d { width: (w * px) as u32, height: (h * px) as u32, depth_or_array_layers: 1 };
    let t = host.painter.device.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: STILL, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[], texture_binding_view_dimension: None }); let view = t.create_view(&Default::default());
    // the first way down is for the letters and the pictures; what counts is the second
    let (mut cpu, mut gpu, mut items, mut layers): (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) = Default::default();
    for round in 0..3 {
        host.app.key("1"); for _ in 0..30 { host.app.tick(1.0 / 60.0); } host.pixels(); hand(&mut host); host.pixels();
        let many = (9000.0 / step) as usize;
        for n in 0..many {
            host.app.wheel(w * 0.35, h * 0.6, 0.0, -step, 1); if round == 0 && n % 8 == 0 { host.pixels(); hand(&mut host); }
            let c = Instant::now(); host.app.tick(1.0 / 120.0); let scenes = host.app.frame(); let c = c.elapsed().as_secs_f32() * 1000.0;
            let puts = std::mem::take(&mut host.app.kit().puts); host.painter.put(puts);
            let g = Instant::now(); host.painter.draw(&view, STILL, [w, h], px, 0.0, &scenes); let _ = host.painter.device.poll(wgpu::PollType::wait_indefinitely()); let g = g.elapsed().as_secs_f32() * 1000.0;
            if round == 2 { cpu.push(c); gpu.push(g); let all = scenes.iter().flat_map(|s| &s.items); let mut k = 0.0; let mut sum = 0.0;
                for i in all { let q = i.quad; let (x, y, a, b) = (q.a[1], q.a[2], q.b[0], q.b[1]); let c = q.clip; let r = |lo: f32, hi: f32, a: f32, b: f32| (hi.min(b) - lo.max(a)).max(0.0); let _ = c; sum += r(x - a, x + a, 0.0, w) * r(y - b, y + b, 0.0, h); k += 1.0; } items.push(k); layers.push(sum / (w * h)); }
        }
    }
    let say = |name: &str, v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); let n = v.len(); println!("{name}: middle {:.2}, one in twenty over {:.2}, worst {:.2}", v[n / 2], v[n * 95 / 100], v[n - 1]); };
    println!("{w}x{h} at {px}, {step} points a frame"); say("app, ms", &mut cpu); say("graphics card, ms", &mut gpu); say("things painted", &mut items); say("times the window is covered", &mut layers);
}
