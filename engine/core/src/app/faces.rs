//! A face without a photo: people drawn in one line, and pictures of ours in one of many looks and colours. Nothing is uploaded and nothing is asked for. Each is an
//! address (`/face/dots-moon-ink`, `/face/ink-3f9a1c-sky`), made by the server when it is first looked at (worker/routes/face.ts), a few KB large; what is kept is that
//! address. What there is to choose from stands in shared/faces.json, for the server and for this. A photo of one's own is there too (face.rs), and can be worn in
//! every one of the looks: seen by `/face/dots-ink/u/…`, and finished by the server when it is chosen.
use super::{account::{self, Desk}, bar::solid, net::{Want, media, s}, suit::held, *};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::OnceLock;

/// One thing there is: how it is called in an address, what it is called, the colour it shows, and of a look whether it brings its own colours.
#[derive(Deserialize)]
pub(super) struct One { pub id: String, en: String, th: String, #[serde(default)] show: String, #[serde(default)] own: bool, #[serde(default)] ink: String, #[serde(default)] best: Vec<String> }
#[derive(Deserialize)]
pub(super) struct All { pub looks: Vec<One>, pub inks: Vec<One>, pub sets: Vec<One>, pub papers: Vec<One>, pub art: Vec<One> }
pub(super) fn all() -> &'static All { static A: OnceLock<All> = OnceLock::new(); A.get_or_init(|| serde_json::from_str(include_str!("../../../../shared/faces.json")).expect("the faces read")) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { /// the sheet; people, pictures, or one's own photo in every look
    Open, Kind(Kind), /// a way of drawing people, and the colour behind them
    Set(usize), Paper(usize), /// a look for the pictures (0: each in the one that suits it), and its colour
    Look(usize), Ink(usize), /// one of those that are shown
    One(usize), /// another one, any; and the one that is chosen is worn
    Shuffle, Use, /// in a room: another one, worn at once
    Quick }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Kind { #[default] Drawn, Pics, Own }
/// What one is choosing.
#[derive(Default)]
pub(super) struct Guise { kind: Kind, /// one's own photo as it was sent up, and what the server made of it last; a colour was pressed for it
    photo: Option<String>, made: String, tinted: bool, set: usize, paper: usize, look: usize, ink: usize, /// the people that are shown change with it
    turn: u32, chosen: Option<String>, /// one is on its way to the server, the next goes when it is there; and what was worn before
    flies: bool, next: Option<String>, was: String }

/// Numbers that look like chance.
fn mixed(a: u32, b: u32) -> u32 { let mut n = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b); n ^= n >> 15; n = n.wrapping_mul(0x2c1b_3c6d); n ^= n >> 12; n = n.wrapping_mul(0x297a_2d39); n ^ (n >> 15) }
/// The address of a face, whatever size it is shown in; nothing where it is no such thing.
pub(super) fn plain_face(key: &str) -> Option<&str> { let k = key.split(['?', '#']).next().unwrap_or(key); k.starts_with("/face/").then_some(k) }
/// What the server calls the photo in an address of its own: "/media/u/<who>/<id>.jpg".
fn upload_id(f: &str) -> Option<&str> { let (_, name) = f.rsplit_once('/')?; Some(name.split('.').next().unwrap_or(name)) }
/// How many people there are to look at before one has to ask for others.
const PEOPLE: usize = 60;

impl App {
    fn said_of(&self, o: &'static One) -> &'static str { if self.tr("ดำ") == "ดำ" { &o.th } else { &o.en } }
    /// How many are shown, and the address of one of them.
    fn faces_many(&self) -> usize { match self.guise.kind { Kind::Pics => all().art.len(), Kind::Drawn => PEOPLE, Kind::Own => all().looks.len() + 1 } }
    fn face_at(&self, n: usize) -> String {
        let (a, g) = (all(), &self.guise);
        if g.kind == Kind::Own { let Some(p) = &g.photo else { return String::new() }; let Some(l) = n.checked_sub(1).and_then(|n| a.looks.get(n)) else { return p.clone() }; let ink = if l.own { "ink" } else if g.tinted { &a.inks[g.ink].id } else if l.ink.is_empty() { "ink" } else { &l.ink }; return format!("/face/{}-{ink}/{}", l.id, p.trim_start_matches("/media/")); }
        if g.kind == Kind::Drawn { return format!("/face/{}-{:06x}-{}", a.sets[g.set].id, mixed(g.turn, n as u32) & 0xff_ffff, a.papers[g.paper].id); }
        let art = &a.art[n.min(a.art.len() - 1)]; let own = |id: &str| a.looks.iter().find(|l| l.id == id).map_or("ink", |l| if l.ink.is_empty() { "ink" } else { &l.ink });
        if g.look == 0 { let l = art.best.first().map_or("dots", |b| b); format!("/face/{l}-{}-{}", art.id, own(l)) } else { let l = &a.looks[g.look - 1]; format!("/face/{}-{}-{}", l.id, art.id, if l.own { "ink" } else { &a.inks[g.ink].id }) }
    }
    /// Any of them all. Of the people only the drawn ones, on a light ground, as whoever comes in gets one (`quickFace`).
    fn any_face(&mut self, pics: bool) -> String {
        self.guise.turn = mixed(self.guise.turn.wrapping_add(1), self.now() as u32); let (a, t) = (all(), self.guise.turn); let of = |n: u32, k: usize| (mixed(t, n) >> 8) as usize % k.max(1);
        if !pics { let light = a.papers.iter().take_while(|p| p.id != "white").count(); return format!("/face/{}-{:06x}-{}", a.sets[of(1, 4)].id, mixed(t, 2) & 0xff_ffff, a.papers[of(3, light)].id); }
        let art = &a.art[of(1, a.art.len())]; let l = &art.best[of(2, art.best.len())]; let l = a.looks.iter().find(|x| x.id == *l).unwrap_or(&a.looks[0]); let ink = if l.own { "ink" } else if of(3, 2) == 0 && !l.ink.is_empty() { &l.ink } else { &a.inks[of(4, a.inks.len())].id }; format!("/face/{}-{}-{ink}", l.id, art.id)
    }
    #[cfg(test)] pub(super) fn chosen_face(&self) -> Option<&str> { self.guise.chosen.as_deref() }
    /// One's own, as it is now.
    fn face_now(&self) -> &str { &self.house.rooms[0].face }

    pub(super) fn faces_do(&mut self, d: Do) {
        self.asks.push(Ask::Tick); let a = all(); match d {
            Do::Open => { self.faces_begin(); self.desk(account::Do::Open(Desk::Faces)); }
            Do::Kind(k) => { self.guise.kind = k; self.guise.tinted = false; self.rolls.remove(&Pane::Over); self.rolls.remove(&Pane::Hands(6)); self.rolls.remove(&Pane::Hands(7)); }
            Do::Set(k) => { self.guise.set = k.min(a.sets.len() - 1); self.rolls.remove(&Pane::Over); }
            Do::Paper(k) => { self.guise.paper = k.min(a.papers.len() - 1); self.recolour(); }
            Do::Look(k) => { self.guise.look = k.min(a.looks.len()); if let Some(l) = k.checked_sub(1).and_then(|k| a.looks.get(k)) { self.guise.ink = a.inks.iter().position(|i| i.id == l.ink).unwrap_or(0); } self.recolour(); }
            Do::Ink(k) => { let was = self.own_at(); self.guise.ink = k.min(a.inks.len() - 1); self.guise.tinted = true; if let Some(n) = was { self.guise.chosen = Some(self.face_at(n)); } else { self.recolour(); } }
            Do::One(n) => if n < self.faces_many() { self.guise.chosen = Some(self.face_at(n)); self.mine.done = None; self.mine.wrong = None; },
            Do::Shuffle => { let f = if self.guise.kind == Kind::Own { self.guise.turn = mixed(self.guise.turn.wrapping_add(1), self.now() as u32); self.face_at(1 + (self.guise.turn >> 8) as usize % a.looks.len()) } else { self.any_face(self.guise.kind == Kind::Pics) }; self.rolls.remove(&Pane::Over); self.guise.chosen = Some(f); (self.mine.done, self.mine.wrong) = (None, None); }
            Do::Use => if let Some(f) = self.guise.chosen.take() { self.wear_face(f); if self.mine.trail.is_empty() { self.act(Act::Shut); self.tell("เปลี่ยนรูปแล้ว"); } else { self.desk(account::Do::Back); } },
            Do::Quick => { let pics = self.guise.turn & 1 == 1; let f = self.any_face(pics); self.wear_face(f); }
        }
    }
    /// Which of one's own looks is chosen.
    fn own_at(&self) -> Option<usize> { if self.guise.kind != Kind::Own { return None; } let f = self.guise.chosen.as_deref()?; (0..self.faces_many()).find(|n| self.face_at(*n) == f) }
    /// The one that is chosen goes along when the look or the colour changes.
    fn recolour(&mut self) {
        let (a, g) = (all(), &self.guise); let Some(was) = g.chosen.clone().or(plain_face(self.face_now()).map(String::from)) else { return }; let v: Vec<&str> = was[6..].split('-').collect(); let [_, of, _] = v[..] else { return };
        if let Some(n) = a.art.iter().position(|x| x.id == of) { if g.kind == Kind::Pics { self.guise.chosen = Some(self.face_at(n)); } } else if g.kind == Kind::Drawn { self.guise.chosen = Some(format!("/face/{}-{of}-{}", v[0], a.papers[g.paper].id)); }
    }
    /// The sheet begins where one's face is.
    fn faces_begin(&mut self) {
        let a = all(); self.guise.chosen = None; self.guise.turn = mixed(self.now() as u32, self.house.rooms[0].handle.bytes().fold(7, |n, b| n * 31 % 65_521 + b as u32)); self.guise.tinted = false; self.own_photo(); if self.guise.photo.is_some() && !self.face_now().starts_with("/face/") { self.guise.kind = Kind::Own; return; } if self.guise.kind == Kind::Own { self.guise.kind = Kind::Drawn; } let Some(f) = plain_face(self.face_now()).map(String::from) else { return }; let v: Vec<&str> = f[6..].split('-').collect(); let [one, of, colour] = v[..] else { return };
        let place = |l: &[One], id: &str| l.iter().position(|x| x.id == id); self.guise.kind = if place(&a.art, of).is_some() { Kind::Pics } else { Kind::Drawn };
        if self.guise.kind == Kind::Pics { self.guise.look = 0; self.guise.ink = place(&a.inks, colour).unwrap_or(0); } else { self.guise.set = place(&a.sets, one).unwrap_or(0); self.guise.paper = place(&a.papers, colour).unwrap_or(0); }
    }

    /// The photo one wears, or wore before it was put into a look.
    fn own_photo(&mut self) { let f = super::clip::place(self.face_now()).split('?').next().unwrap_or("").to_string(); /* (a GIF has no one picture to put a look on) */ if f.starts_with(&format!("/media/u/{}/", self.house.rooms[0].id)) && !f.ends_with(".gif") && !f.ends_with("-worn.webp") && f != self.guise.made { self.guise.photo = Some(f); } }
    /// One's photo is with the server: it is worn already, and here is how else it could look.
    pub(super) fn own_photo_worn(&mut self) { self.own_photo(); self.guise.chosen = None; if matches!(self.over, Some(super::over::Over::Desk(Desk::Faces))) && self.guise.photo.is_some() { self.guise.kind = Kind::Own; self.guise.tinted = false; self.rolls.remove(&Pane::Over); } }

    /// It is one's face from now on: here at once, and with everybody when the server has it. Whoever presses quickly sends the last one, not all of them.
    pub(super) fn wear_face(&mut self, f: String) {
        if !self.guise.flies { self.guise.was = self.face_now().to_string(); } self.face_is(&media(&f, 320, None)); self.asks.push(Ask::Save); if !self.net.on() { return; }
        if self.guise.flies { self.guise.next = Some(f); } else { self.face_goes_up(f); }
    }
    fn face_goes_up(&mut self, f: String) { self.guise.flies = true; let b = if f.starts_with("/media/") { json!({ "avatarUploadId": upload_id(&f) }) } else if let Some((look, _)) = f[6..].split_once("/u/") { json!({ "avatarUploadId": upload_id(&f), "avatarLook": look }) } else { json!({ "avatarKit": f }) }; let b = self.of_side(b); self.call(Want::Faced, "PATCH", "/api/me/profile", Some(b)); }
    /// What one looks like here, by the address of the picture.
    pub(super) fn face_is(&mut self, key: &str) { self.wears(0, key); self.mine.face = None; self.asks.push(Ask::Tick); }
    pub(super) fn faced(&mut self, status: u32, v: &Value) {
        self.guise.flies = false; let next = self.guise.next.take(); let ok = (200..300).contains(&status);
        if let Some(f) = next { if ok { self.guise.was = media(s(&v["profile"], "avatarUrl"), 320, None); } return self.face_goes_up(f); }
        if ok { /* (a photo in a look is a file of its own once the server has made it) */ let at = s(&v["profile"], "avatarUrl"); if at.starts_with("/media/") { if self.guise.photo.as_deref() != Some(at) { self.guise.made = at.into(); } let at = media(at, 320, None); self.face_is(&at); } /* (whoever had none has a page with a place for it now) */ if v["profile"]["theme"].is_object() { self.plain_page(0, &v["profile"]); } self.card_later(); return self.asks.push(Ask::Save); }
        let was = std::mem::take(&mut self.guise.was); self.face_is(&was); self.asks.push(Ask::Save); self.tell(super::desk::refusal(v).unwrap_or(match status { 0 => "ต่อเน็ตไม่ได้ ลองอีกครั้ง", 429 => "ลองบ่อยไปหน่อย รอสักครู่แล้วลองใหม่", _ => "ทำไม่สำเร็จ ลองอีกครั้ง" }));
    }

    // ---- painted
    /// A face by its address, round. What is there in another size already stands under it until this one is.
    fn face_disc(&mut self, pen: &mut Pen, key: &str, r: [f32; 4]) {
        let c = self.tone(); let round = r[2] / 2.0; pen.flat(r, c.lift, round, 0, 0.0, None); let big = r[2] > 84.0; let own = key.starts_with("/media/"); for w in [160, 320].into_iter().skip(usize::from(own)).take(1 + usize::from(big && !own)) { let p = self.pic(&media(key, w, None)); pen.art(r, p, None, round, Fix::default(), None, None); } pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.14], round, 0, 1.0, None);
    }
    /// A row that goes sideways: words to press, one of them on.
    fn face_words(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], pane: Pane, words: Vec<(&'static str, bool, Do)>) {
        let c = self.tone(); let look = Look { size: 13.5, bold: true, ..Look::default() }; let wide: Vec<f32> = words.iter().map(|t| pen.kit.ty.measure(t.0, None, look).0.ceil() + 26.0).collect(); self.hot(pen, [x, y, w, 42.0], Act::Pane(pane));
        let slid = self.roll(pane, wide.iter().sum::<f32>() + (wide.len() - 1) as f32 * 7.0 + 48.0 - w); let mut at = x + 24.0 - slid; let clip = held(pen, [x, y, w, 42.0]);
        for ((t, on, d), tw) in words.into_iter().zip(wide) { let r = [at, y + 4.0, tw, 34.0]; if at < x + w && at + tw > x { pen.flat(r, if on { solid(c.ink) } else { c.lift }, 17.0, 0, 0.0, None); self.glow(pen, r, 17.0); pen.text(at + 13.0, y + 11.5, t, None, look, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, [at - 3.0, y, tw + 6.0, 42.0], Act::Faces(d)); } at += tw + 7.0; }
        pen.clip = clip;
    }
    fn face_dots(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], colours: &'static [One], on: usize, d: fn(usize) -> Do) {
        let c = self.tone(); self.hot(pen, [x, y, w, 44.0], Act::Pane(Pane::Hands(7))); let slid = self.roll(Pane::Hands(7), colours.len() as f32 * 40.0 + 38.0 - w); let clip = held(pen, [x, y, w, 44.0]);
        for (n, o) in colours.iter().enumerate() { let r = [x + 24.0 + n as f32 * 40.0 - slid, y + 7.0, 30.0, 30.0]; if r[0] > x + w || r[0] + 30.0 < x { continue; } if n == on { pen.flat([r[0] - 4.0, r[1] - 4.0, 38.0, 38.0], solid(c.ink), 19.0, 0, 2.0, None); } pen.flat(r, era::hex(u32::from_str_radix(&o.show, 16).unwrap_or(0)), 15.0, 0, 0.0, None); pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.2], 15.0, 0, 1.0, None); self.glow(pen, r, 15.0); self.hot(pen, [r[0] - 5.0, y, 40.0, 44.0], Act::Faces(d(n))); }
        pen.clip = clip;
    }
    pub(super) fn faces_sheet(&mut self, pen: &mut Pen, of: [f32; 4]) {
        let c = self.tone(); let a = all(); let [x, y, w, h] = self.sheet_of(pen, of, 480.0, 740.0); let t = self.tr("รูปโปรไฟล์"); self.top_of(pen, [x, y, w, h], t); let (kind, look) = (self.guise.kind, self.guise.look); let (pics, own) = (kind == Kind::Pics, kind == Kind::Own); let (l, inner) = (x + 24.0, w - 48.0);
        // (on a phone on its side there is hardly room for more than those to choose from)
        let low = h < 460.0; let z = if h < 620.0 { 64.0 } else { 88.0 }; let mut at = y + 62.0; let now = self.guise.chosen.clone().or(plain_face(self.face_now()).map(String::from)).or(self.guise.photo.clone().filter(|p| self.face_now().starts_with(p.as_str())));
        if !low {
            let r = [l, at, z, z]; if let Some(k) = self.mine.face.clone().filter(|_| self.guise.chosen.is_none()) { let p = self.pic(&k); pen.art(r, p, None, z / 2.0, Fix::default(), None, None); } else if let Some(f) = &now { self.face_disc(pen, f, r); } else { self.portrait(pen, 0, [l, at], z, None); }
            let (nx, name, handle) = (l + z + 18.0, self.name(0), format!("@{}", self.house.rooms[0].handle)); self.label(pen, [nx, at + z / 2.0 - 22.0, inner - z - 18.0], &name, 17.0, true, c.ink); self.label(pen, [nx, at + z / 2.0 + 2.0, inner - z - 18.0], &handle, 14.0, false, c.soft); at += z + 14.0;
            // another one, a photo of one's own, or one's own AI draws it (where there is an account it can reach)
            let ways = [(icons::AGAIN, "สุ่ม", Act::Faces(Do::Shuffle)), (icons::IMAGE, "ใส่รูป", Act::Desk(account::Do::Face)), (icons::AI, "ให้ AI วาด", Act::Desk(account::Do::Open(Desk::Set(settings::Set::Ais))))]; let ways: Vec<_> = ways.into_iter().take(if self.net.on() { 3 } else { 2 }).map(|(p, t, act)| { let t = self.tr(t); (p, t, act, self.long(pen, t, 13.5, true)) }).collect();
            // (a small phone has room for the signs, not for the words)
            let gap = 8.0; let spare = inner - ways.iter().map(|b| b.3 + 40.0).sum::<f32>() - gap * (ways.len() - 1) as f32; let bare = spare < 0.0; let mut bx = l; let n = ways.len() as f32;
            for (path, t, act, tw) in ways { let bw = if bare { (inner - gap * (n - 1.0)) / n } else { tw + 40.0 + spare / n }; let r = [bx, at, bw, 38.0]; pen.flat(r, c.lift, 19.0, 0, 0.0, None); self.glow(pen, r, 19.0); let from = if bare { bx + bw / 2.0 - 9.0 } else { bx + (bw - tw - 24.0) / 2.0 }; pen.icon([from + 9.0, at + 19.0], path, 17.0, c.ink, 1.0); if !bare { pen.text(from + 24.0, at + 9.5, t, None, Look { size: 13.5, bold: true, ..Look::default() }, c.ink, 1.0); } self.hot(pen, r, act); bx += bw + gap; }
            at += 50.0;
        }
        // people, pictures, and one's own photo where there is one: parts of one key
        { let ways: Vec<(&'static str, Kind)> = [("ลายเส้น", Kind::Drawn), ("ภาพ", Kind::Pics), ("รูปของคุณ", Kind::Own)].into_iter().take(if self.guise.photo.is_some() { 3 } else { 2 }).collect(); let part = inner / ways.len() as f32; pen.flat([l, at, inner, 40.0], c.lift, 20.0, 0, 0.0, None); for (n, (t, k)) in ways.into_iter().enumerate() { let on = k == kind; let r = [l + n as f32 * part, at, part, 40.0]; if on { pen.flat([r[0] + 3.0, r[1] + 3.0, part - 6.0, 34.0], solid(c.ink), 17.0, 0, 0.0, None); } let look = Look { size: 14.0, bold: true, side: Side::Centre, ..Look::default() }; let t = self.fit(pen, self.tr(t), look, part - 12.0); pen.text(r[0] + part / 2.0, at + 10.0, &t, None, look, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, r, Act::Faces(Do::Kind(k))); } at += 50.0; }
        // (a photo is seen in all of them at once)
        if !own { let words = if pics { std::iter::once((self.tr("แนะนำ"), look == 0, Do::Look(0))).chain(a.looks.iter().enumerate().map(|(n, o)| (self.said_of(o), look == n + 1, Do::Look(n + 1)))).collect() } else { a.sets.iter().enumerate().map(|(n, o)| (self.said_of(o), n == self.guise.set, Do::Set(n))).collect() }; self.face_words(pen, [x, at, w], Pane::Hands(6), words); at += 44.0; }
        if own { let on = if self.guise.tinted { self.guise.ink } else { usize::MAX }; self.face_dots(pen, [x, at, w], &a.inks, on, Do::Ink); at += 48.0; } else if !pics { self.face_dots(pen, [x, at, w], &a.papers, self.guise.paper, Do::Paper); at += 48.0; } else if look > 0 && !a.looks[look - 1].own { self.face_dots(pen, [x, at, w], &a.inks, self.guise.ink, Do::Ink); at += 48.0; }
        let note = self.mine.wrong.or(self.mine.done).or(self.mine.busy.then_some("กำลังส่งรูป...")); let foot = 66.0; let body = [x, at, w, y + h - foot - at]; self.hot(pen, body, Act::Pane(Pane::Over)); let gap = 12.0; let cols = ((inner + gap) / 92.0).floor().clamp(3.0, 6.0); let tw = ((inner - gap * (cols - 1.0)) / cols).floor(); let n = self.faces_many();
        let clip = held(pen, body); let from = self.hits.len(); let slid = self.roll(Pane::Over, (n as f32 / cols).ceil() * (tw + gap) + 14.0 - body[3]);
        for k in 0..n { let r = [l + (k as f32 % cols) * (tw + gap), at + 6.0 + (k as f32 / cols).floor() * (tw + gap) - slid, tw, tw]; if r[1] > body[1] + body[3] || r[1] + tw < body[1] { continue; } let f = self.face_at(k); self.face_disc(pen, &f, r); if now.as_deref() == Some(&f) { pen.flat([r[0] - 4.0, r[1] - 4.0, tw + 8.0, tw + 8.0], solid(c.ink), tw / 2.0 + 4.0, 0, 2.5, None); } self.glow(pen, r, tw / 2.0); self.hot(pen, r, Act::Faces(Do::One(k))); }
        self.keep_in(from, body); pen.clip = clip;
        let r = [l, y + h - foot + 8.0, inner, 46.0]; let on = self.guise.chosen.is_some() && !self.mine.busy; let t = self.tr(match note { Some(t) if !on => t, _ => "ใช้เป็นรูปโปรไฟล์" }); let was = pen.op; if !on { pen.op *= 0.4; } self.button(pen, r, t, true, on, Act::Faces(Do::Use)); pen.op = was;
    }
    /// One's face beside what one is called, in a room one came into without a word: pressed, it is another one. `z` wide, its middle at `at`.
    pub(super) fn quick_face(&mut self, pen: &mut Pen, at: [f32; 2], z: f32) {
        // (a photo of one's own is not thrown away by one press: that opens the sheet)
        let own = self.face_now().starts_with("/media/");
        let c = self.tone(); let r = [at[0] - z / 2.0, at[1] - z / 2.0, z, z]; self.portrait(pen, 0, [r[0], r[1]], z, None); let b = [r[0] + z - 13.0, r[1] + z - 13.0, 18.0, 18.0]; pen.flat([b[0] - 1.5, b[1] - 1.5, 21.0, 21.0], c.paper, 10.5, 0, 0.0, None); pen.flat(b, solid(c.ink), 9.0, 0, 0.0, None); pen.icon([b[0] + 9.0, b[1] + 9.0], if own { icons::PENCIL } else { icons::AGAIN }, 11.0, [c.paper[0], c.paper[1], c.paper[2]], 1.0);
        self.glow(pen, r, z / 2.0); self.hot(pen, [at[0] - 22.0, at[1] - 22.0, 44.0, 44.0], Act::Faces(if own { Do::Open } else { Do::Quick }));
    }
    pub(super) fn faces_name(&self, d: Do) -> Option<String> {
        let a = all(); let of = |t: &'static str, o: &'static One| format!("{} {}", self.tr(t), self.said_of(o));
        Some(match d { Do::Open => self.tr("เลือกรูปโปรไฟล์").into(), Do::Kind(k) => self.tr(match k { Kind::Pics => "ภาพ", Kind::Drawn => "ลายเส้น", Kind::Own => "รูปของคุณ" }).into(), Do::Set(k) => self.said_of(a.sets.get(k)?).into(), Do::Paper(k) => of("พื้นหลังสี", a.papers.get(k)?), Do::Look(0) => self.tr("แนะนำ").into(), Do::Look(k) => self.said_of(a.looks.get(k - 1)?).into(), Do::Ink(k) => of("สี", a.inks.get(k)?),
            Do::One(0) if self.guise.kind == Kind::Own => self.tr("รูปตามเดิม").into(), Do::One(k) if self.guise.kind == Kind::Own => self.said_of(a.looks.get(k - 1)?).into(), Do::One(k) if self.guise.kind == Kind::Pics => self.said_of(a.art.get(k)?).into(), Do::One(k) => format!("{} {}", self.tr("รูปที่"), k + 1), Do::Shuffle => self.tr("สุ่ม").into(), Do::Use => self.tr("ใช้เป็นรูปโปรไฟล์").into(), Do::Quick => self.tr("สุ่มรูปโปรไฟล์ใหม่").into() })
    }
}
