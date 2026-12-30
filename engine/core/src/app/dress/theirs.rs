//! What makes a page theirs more than anything stuck on it, each reached by pressing the thing itself: whom it shows as friends, its song, what lies
//! behind all of it, which piece of a photo is seen in its place, and the letters its words are set in. All of it is in the page document
//! (engine/page), so it is tried, undone and sent like the rest, and works in a year nobody here has seen.
use super::*;
use crate::app::behind::{CLOTHS, film};
use warren_page::Fit;

/// How high what stands for a film, a cloth or a photo is, and how wide.
const PIECE: [f32; 2] = [74.0, 92.0];
/// How high the friends are, and how far apart.
const FACE: f32 = 56.0;
const FACES: f32 = 76.0;

impl App {
    // ---- which of it is meant
    /// What pressing this part is for when nothing in it can be written on or hung: its people, or its song.
    pub(in crate::app) fn part_opens(&self, k: usize) -> Option<Tray> {
        let b = self.worn(0)?; if b.parts.get(k)?.id == "song" || b.hits.iter().any(|h| h.p == k + 1 && plays(h)) { return Some(Tray::Song); }
        let on = |n: usize| b.draw.get(n).is_some_and(|d| d.p == k + 1); b.friends.iter().any(|f| f.faces.iter().chain(f.names.iter().map(|n| &n.0)).any(|n| on(*n))).then_some(Tray::Friends)
    }
    /// The same where there is no part under the finger: some years have their friends or their player on the page itself. Nothing at all there: what lies behind it.
    pub(in crate::app) fn bare_pressed(&mut self) {
        if self.dress_less() { return; } let Some(l) = self.lens() else { return }; let p = [self.web.dress.at[0], self.web.dress.at[1] - self.view()[0]];
        let over = |g: usize, r: [f32; 4]| { let r = l.flow.at(g, r, true); l.on(&Stood { id: String::new(), part: None, g, c: mid(r), half: [r[2] / 2.0, r[3] / 2.0], r: 0.0, z: 0, off: false, read: false }).over(p) };
        let song = l.b.hits.iter().any(|h| plays(h) && holds(&h.on, &|c| self.holds(0, c)) && over(h.g, h.at)); let friend = l.b.friends.iter().flat_map(|f| f.faces.iter().chain(f.names.iter().map(|n| &n.0))).filter_map(|n| l.b.draw.get(*n)).any(|d| match (&d.what, d.at) { (_, Some(r)) => over(d.g, r), (Put::Word { x, y, w, style, .. }, None) => over(d.g, [*x, y - style.s, *w, style.s * 1.25]), _ => false });
        let t = if song { Tray::Song } else if friend { Tray::Friends } else { Tray::Ground }; self.dress_act(Do::Open(t)); self.asks.push(Ask::Tick);
    }

    // ---- whom it shows
    /// Whom the page shows now, those they chose, or nobody chosen yet: `None`.
    pub(in crate::app) fn chosen(&self) -> Option<Vec<usize>> { let e = self.house.rooms[0].era.as_ref()?; let ids = e.friends.as_ref().or(Some(&self.house.rooms[0].top).filter(|t| !t.is_empty() && !self.shows_nobody(0)))?; Some(ids.iter().filter_map(|f| self.house.find(f)).filter(|i| *i != 0 && self.house.rooms[*i].bond == Bond::Friend).collect()) }
    /// Everybody who can be shown: the chosen ones as they stand, then the others, whoever was talked with last first.
    fn could_be_shown(&self) -> (usize, Vec<usize>) { let mut v = self.chosen().unwrap_or_default(); let n = v.len(); let mut rest: Vec<usize> = (1..self.house.rooms.len()).filter(|k| self.house.rooms[*k].bond == Bond::Friend && !self.house.rooms[*k].crew && !v.contains(k)).collect(); rest.sort_by_key(|k| -self.last_at(To::One(*k))); v.extend(rest); (n, v) }
    /// One more of them, or one less.
    pub(in crate::app) fn show_friend(&mut self, i: usize) {
        let mut v = self.chosen().unwrap_or_default(); if let Some(n) = v.iter().position(|k| *k == i) { v.remove(n); } else { if v.len() >= warren_page::FRIENDS { return self.tell("ครบ 8 คนแล้ว แตะใครสักคนออกก่อน"); } v.push(i); }
        let list = (!v.is_empty()).then(|| v.iter().map(|k| self.house.rooms[*k].id.clone()).collect()); self.does_to_page(vec![Op::Friends { list }]); self.asks.push(Ask::Tick);
    }
    pub(in crate::app) fn friends_tray(&mut self, pen: &mut Pen, on: bool, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let (n, all) = self.could_be_shown(); let room = self.worn(0).map_or(0, |b| b.friends.len()); let look = Look { size: 13.0, ..Look::default() };
        if all.is_empty() { let t = self.tr("ยังไม่มีเพื่อนให้เลือก"); pen.text(x + w / 2.0, y + h / 2.0 - 10.0, t, None, Look { side: Side::Centre, ..look }, c.soft, 1.0); return; }
        let t = if room > 0 && room < warren_page::FRIENDS && n > room { self.tr("ปีนี้ขึ้น {n} คนแรก").replace("{n}", &room.to_string()) } else { self.tr(if n == 0 && self.net.on() { "ยังไม่ได้เลือก แต่ละคนเห็นแค่เพื่อนที่มีร่วมกับคุณ" } else { "แตะเรียงตามที่อยากให้ขึ้น" }).to_string() }; let t = self.fit(pen, &t, look, w - 100.0); pen.text(x + 16.0, y + 13.0, &t, None, look, c.soft, 1.0); pen.text(x + w - 16.0, y + 13.0, &format!("{n}/{}", warren_page::FRIENDS), None, Look { side: Side::Right, bold: true, ..look }, c.ink, 1.0);
        let mut at = self.kit_row(pen, on, 0, [x, y + 36.0, w, h - 36.0], all.len() as f32 * FACES + 16.0) + 8.0;
        for (k, i) in all.into_iter().enumerate() {
            if at < x + w && at + FACES > x { let f = [at + (FACES - FACE) / 2.0, y + 44.0]; let mine = k < n; if on { self.glow(pen, [at + 2.0, y + 38.0, FACES - 4.0, h - 42.0], 14.0); }
                // (those the year has no room for are chosen all the same: another year has it)
                let op = pen.op; if mine && room > 0 && k >= room { pen.op *= 0.45; } if mine { pen.flat([f[0] - 4.0, f[1] - 4.0, FACE + 8.0, FACE + 8.0], solid(c.ink), FACE / 2.0 + 4.0, 0, 2.5, None); } self.portrait(pen, i, f, FACE, None); pen.op = op;
                if mine { let z = 11.0; let m = [f[0] + FACE - 4.0, f[1] + 5.0]; pen.flat([m[0] - z - 2.0, m[1] - z - 2.0, z * 2.0 + 4.0, z * 2.0 + 4.0], c.paper, z + 2.0, 0, 0.0, None); pen.flat([m[0] - z, m[1] - z, z * 2.0, z * 2.0], solid(c.ink), z, 0, 0.0, None); pen.text(m[0], m[1] - 9.0, &(k + 1).to_string(), None, Look { size: 12.5, bold: true, side: Side::Centre, ..Look::default() }, [c.paper[0], c.paper[1], c.paper[2]], 1.0); }
                let name = self.name(i); let l = Look { size: 13.0, bold: mine, side: Side::Centre, ..Look::default() }; let name = self.fit(pen, &name, l, FACES - 8.0); pen.text(at + FACES / 2.0, f[1] + FACE + 8.0, &name, None, l, if mine { c.ink } else { c.soft }, 1.0); if on { self.hot(pen, [at, y + 36.0, FACES, h - 36.0], Act::Dressing(Do::Friend(i))); }
            } at += FACES;
        }
    }

    // ---- what lies behind it
    /// What can lie there: the year's own first, a photo of theirs, the cloth of this year and the films, then the cloths of the others.
    fn grounds_here(&self) -> Vec<String> {
        let e = self.my_page(); let l = Year::like(&e.id).least(); let own = l.cloth.map(|c| c.0); let years = self.worn(0).and_then(|b| b.ground.a.map(|a| format!("era/{}", b.art[a].0)));
        let mut v = vec![String::new()]; if warren_page::picture(&e.ground, true) && !e.ground.is_empty() && !CLOTHS.iter().any(|c| c.0 == e.ground) && film(&e.ground).is_none() { v.push(e.ground.clone()); }
        // (what the year has there anyway is the first of them)
        v.extend(CLOTHS.iter().filter(|c| Some(c.0.as_str()) == own && Some(&c.0) != years.as_ref()).map(|c| c.0.clone())); v.extend(WORLDS.iter().take(PLACES).map(|w| format!("scene/{}", w.id))); let rest: Vec<String> = CLOTHS.iter().map(|c| c.0.clone()).filter(|c| !v.contains(c) && Some(c) != years.as_ref()).collect(); v.extend(rest); v
    }
    pub(in crate::app) fn ground_on(&self, k: usize) -> bool { self.grounds_here().get(k).is_some_and(|g| *g == self.my_page().ground) }
    pub(in crate::app) fn lay_ground(&mut self, k: usize) { let Some(g) = self.grounds_here().get(k).cloned() else { return }; let was = self.my_page(); if self.does_to_page(vec![Op::Ground { photo: (!g.is_empty()).then_some(g) }]).is_some() { self.softly(0, was); } self.asks.push(Ask::Tick); }
    /// A photo was chosen to lie there.
    pub(in crate::app) fn ground_photo(&mut self, key: &str) { let was = self.my_page(); if self.does_to_page(vec![Op::Ground { photo: Some(key.into()) }]).is_some() { self.softly(0, was); } self.web.dress.tray = Tray::Ground; }
    pub(in crate::app) fn ground_name(&self, k: usize) -> String {
        let g = self.grounds_here().get(k).cloned().unwrap_or_default(); if g.is_empty() { return self.tr("ของปีนี้").into(); } if let Some(n) = film(&g) { return self.tr(WORLDS[n].name).into(); }
        self.tr(match g.as_str() { "era/stars.png" => "ท้องฟ้า", "era/lace98.png" => "ลูกไม้", "era/cells.jpg" => "ฟองน้ำ", "era/zebra2.png" => "ม้าลาย", "era/leopard2.jpg" => "เสือดาว", "era/crystal.jpg" => "กลิตเตอร์", "era/satin.jpg" => "ซาติน", "era/velvet.jpg" => "กำมะหยี่", "era/pool.jpg" => "น้ำใสๆ", "era/v_led.jpg" => "ไฟเส้น", _ if CLOTHS.iter().any(|c| c.0 == g) => "ผ้า", _ => "รูปของคุณ" }).into()
    }
    pub(in crate::app) fn grounds_tray(&mut self, pen: &mut Pen, on: bool, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let e = self.my_page(); let v = self.grounds_here(); let [pw, ph] = PIECE; let step = pw + 10.0; let mut at = self.kit_row(pen, on, 0, [x, y, w, h], (v.len() + 1) as f32 * step + 14.0) + 12.0; let top = y + 14.0; let look = Look { size: 13.0, side: Side::Centre, ..Look::default() };
        let mut k = 0; for n in 0..=v.len() {
            // the second place is for a new photo
            let new = n == 1; let r = [at, top, pw, ph]; if at < x + w && at + step > x {
                let t = if new { pen.flat(r, c.lift, 10.0, 0, 0.0, None); pen.icon([r[0] + pw / 2.0, r[1] + ph / 2.0], icons::IMAGE, 24.0, c.ink, 1.0); if on { self.hot(pen, [at - 5.0, y, step, h], Act::Dressing(Do::Behind)); } self.tr("ใส่รูป").to_string() }
                else { let g = &v[k]; let here = e.ground == *g; self.piece_of(pen, &e, g, r); pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.14], 10.0, 0, 1.0, None); if here { pen.flat([r[0] - 4.0, r[1] - 4.0, pw + 8.0, ph + 8.0], solid(c.ink), 13.0, 0, 2.5, None); } if on { self.hot(pen, [at - 5.0, y, step, h], Act::Dressing(Do::Ground(k))); } self.ground_name(k) };
                let t = self.fit(pen, &t, Look { side: Side::Left, ..look }, step - 2.0); pen.text(at + pw / 2.0, top + ph + 8.0, &t, None, Look { bold: !new && e.ground == v[k], ..look }, if !new && e.ground == v[k] { c.ink } else { c.soft }, 1.0);
            } at += step; if !new { k += 1; }
        }
    }
    /// One of them, small.
    fn piece_of(&mut self, pen: &mut Pen, e: &Page, g: &str, r: [f32; 4]) {
        if let Some((art, z)) = CLOTHS.iter().find(|c| c.0 == g) { let paper = hue(era::hex(Year::like(&e.id).least().paper), e.hue); pen.flat(r, paper, 10.0, 0, 0.0, None); let p = self.pic(art); pen.tile(r, p, [z[0] * 0.42, z[1] * 0.42, 0.0, 0.0], 10.0, false, e.hue, None); return; }
        if let Some(n) = film(g) { return pen.art(r, Pic::Poster(n as u32), None, 10.0, Fix::default(), None, None); } if !g.is_empty() { let p = self.pic(g); return pen.art(r, p, None, 10.0, Fix::default(), None, None); }
        let Some(b) = self.worn(0) else { return }; if let Some(p) = b.ground.c { pen.flat(r, hue(p, e.hue), 10.0, 0, 0.0, None); } if let Some(a) = b.ground.a.map(|a| &b.art[a]) { let z = if b.ground.z[0] > 0.0 { b.ground.z } else { [a.1, a.2] }; let p = self.pic(&format!("era/{}", a.0)); pen.tile(r, p, [z[0] * 0.42, z[1] * 0.42, 0.0, 0.0], 10.0, false, e.hue, None); }
    }

    // ---- a song of their own
    /// A song that somebody chose on this machine. `key`: "my-<name>.<kind>", as it lies there; what it is called, and by whom.
    pub(in crate::app) fn own_song(&mut self, key: &str, title: &str, by: &str) {
        let title = if title.trim().is_empty() { self.tr("เพลงของฉัน").to_string() } else { title.trim().to_string() }; let s = warren_page::Song { title, by: by.trim().to_string(), url: key.into(), ..Default::default() };
        if self.dressing() { if self.has_song(s) { self.tell("ใส่เพลงแล้ว"); } } else { let ops = vec![Op::Song { song: Some(s) }]; self.does_to_page(ops); }
    }

    /// A link to a song is in the field and it has no name yet: whoever made it says what it is called, so that nobody has to.
    pub(in crate::app) fn tune_typed(&mut self) { let url = super::web_address(&self.text("tune")); if self.web.dress.named.as_deref() != Some(&url) && self.text("tunename").trim().is_empty() && play::a_song(&url) { self.name_tune(&url); } }
    pub(in crate::app) fn name_tune(&mut self, url: &str) { if self.net.on() && warren_page::web(url) { self.web.dress.named = Some(url.into()); let path = format!("/api/links?url={}", net::encode(url)); self.call(net::Want::Tune(url.into()), "GET", &path, None); } }
    /// A song by its name: whoever has it on UG COLDTER.
    pub(in crate::app) fn find_tune(&mut self, q: String) { if self.web.dress.songs.as_ref().is_some_and(|s| s.0 == q && s.1.is_none()) { return; } let path = format!("/api/listen/ug?q={}", net::encode(&q)); self.web.dress.songs = Some((q.clone(), None)); self.web.rev += 1; self.call(net::Want::Tunes(q), "GET", &path, None); }
    pub(in crate::app) fn tunes_found(&mut self, q: &str, ok: bool, v: &serde_json::Value) {
        if self.web.dress.songs.as_ref().is_none_or(|s| s.0 != q) { return; } self.web.rev += 1; let t = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or("").trim().chars().take(80).collect::<String>();
        let all: Vec<warren_page::Song> = v["results"].as_array().into_iter().flatten().filter(|v| super::play::a_song(v["link"].as_str().unwrap_or(""))).take(4).map(|v| warren_page::Song { title: t(v, "title"), by: t(v, "by"), url: t(v, "link"), ..Default::default() }).filter(|s| !s.title.is_empty()).collect();
        if all.is_empty() { self.web.dress.songs = None; if self.web.dress.tray == Tray::Song { self.lacks("tune", if ok { "ไม่เจอเพลงชื่อนี้ วางลิงก์จาก YouTube หรือ Spotify แทนได้" } else { "หาเพลงไม่ได้ตอนนี้ วางลิงก์แทนได้" }); } } else { self.web.dress.songs = Some((q.into(), Some(all))); }
    }
    /// How much higher the tray is for them.
    pub(in crate::app) fn tunes_tall(&self) -> f32 { self.web.dress.songs.as_ref().and_then(|s| s.1.as_ref()).map_or(0.0, |v| v.len() as f32 * 44.0 + 6.0) }
    pub(in crate::app) fn tune_named(&mut self, url: &str, v: &serde_json::Value) {
        let Some(title) = v["preview"]["title"].as_str().map(|t| t.trim().chars().take(80).collect::<String>()).filter(|t| !t.is_empty()) else { return }; let by = v["preview"]["author"]["name"].as_str().unwrap_or("").trim().to_string();
        if self.web.dress.tray == Tray::Song && super::web_address(&self.text("tune")) == url { if self.text("tunename").trim().is_empty() { self.texts.insert("tunename", title); self.web.rev += 1; self.asks.push(Ask::Tick); } return; }
        // (it is on the page already, under the name everything has that has none)
        if let Some(s) = self.my_page().song.filter(|s| s.url == url && s.title == self.tr("เพลงของฉัน")) { self.does_to_page(vec![Op::Song { song: Some(warren_page::Song { title, by, ..s }) }]); }
    }

    // ---- a photo in its place
    /// As if this place in this part had been pressed.
    #[cfg(test)] pub(in crate::app) fn as_if_pressed(&mut self, part: &str, i: Inner) { let d = &mut self.web.dress; (d.pick, d.inner, d.tray) = (Some((part.into(), true)), Some(i), Tray::None); }
    /// The photo place that is picked, and whether a photo of theirs hangs there.
    fn photo_picked(&self) -> Option<(String, bool)> { let Some(Inner::Photo(id)) = &self.web.dress.inner else { return None }; let e = self.house.rooms[0].era.as_ref()?; Some((id.clone(), e.photos.contains_key(id) || id == "me" && self.net.on() && !self.house.rooms[0].face.is_empty())) }
    /// What can be done with it, and with the part that is picked.
    pub(in crate::app) fn part_tools(&self) -> Vec<(Do, &'static str)> {
        let Some((id, true)) = &self.web.dress.pick else { return vec![] }; if self.web.edit.is_some() { return vec![]; } let mut v = vec![];
        if let Some((slot, theirs)) = self.photo_picked() { v.push((Do::Corner(Corner::Write), if theirs { "เปลี่ยนรูป" } else { "ใส่รูป" })); if theirs { v.push((Do::Lay, "จัดรูป")); } if self.my_page().photos.contains_key(&slot) { v.push((Do::Bare, "เอารูปออก")); } }
        // (what stays at the foot of a wide window would lie under this row: it has its pencil)
        if let Some(t) = self.all_stood().iter().find(|s| s.part.is_some() && s.id == *id && !(s.g > 0 && self.wide())).and_then(|s| s.part).and_then(|k| self.part_opens(k)) { v.push((Do::Corner(Corner::Write), if t == Tray::Friends { "เลือกเพื่อน" } else if self.my_page().song.is_some() { "เปลี่ยนเพลง" } else { "ใส่เพลง" })); }
        if self.went(id) { v.push((Do::Home, "กลับที่เดิม")); } v
    }
    pub(in crate::app) fn begin_laying(&mut self) { if let Some((id, true)) = self.photo_picked() { self.finish(); self.web.dress.lay = Some(id); self.asks.push(Ask::Tick); } }
    /// The photo of the page is to be one's face too: the piece of it that is seen there.
    pub(in crate::app) fn face_of_page(&mut self, key: &str) { let f = self.fit_of("me"); let p = self.pic(key); let have = self.ratios.get(&p).copied().unwrap_or(1.0); if self.net.on() { self.face_up(key, f.piece(have, 1.0)); } else { self.new_face(key); } }
    pub(in crate::app) fn take_photo_off(&mut self) { if let Some((slot, _)) = self.photo_picked() { self.does_to_page(vec![Op::Hang { slot, photo: None }]); self.asks.push(Ask::Tick); } }
    fn fit_of(&self, slot: &str) -> Fit { self.house.rooms[0].era.as_ref().and_then(|e| e.fit.get(slot).cloned()).unwrap_or_default() }
    /// The place of the photo that is being moved, on the window, and how much wider than high the photo is.
    fn laying(&self) -> Option<(String, Stood, f32)> {
        let slot = self.web.dress.lay.clone()?; let k = self.picked()?.part?; let s = self.inners(k).into_iter().find(|i| i.0 == Inner::Photo(slot.clone()))?.1; let key = self.house.rooms[0].era.as_ref().and_then(|e| e.photos.get(&slot).cloned()).unwrap_or_else(|| self.house.rooms[0].face.clone());
        let n = self.photos.iter().position(|p| *p == key)?; Some((slot, s, self.ratios.get(&Pic::Photo(n as u32)).copied().unwrap_or(1.0)))
    }
    pub(in crate::app) fn lays_photo(&self) -> bool { self.web.dress.lay.is_some() }
    /// The photo goes with the finger. `by`: how far it went since the last time; `k`: how much closer it is than it was.
    pub(in crate::app) fn lay_photo(&mut self, by: [f32; 2], k: f32) {
        let Some((slot, s, have)) = self.laying() else { return }; let was = self.fit_of(&slot); let want = s.half[0] / s.half[1].max(1.0);
        let turn = [by[0] * s.r.cos() + by[1] * s.r.sin(), by[1] * s.r.cos() - by[0] * s.r.sin()]; let f = super::super::face::moved(&was, have, want, [turn[0] / (s.half[0] * 2.0), turn[1] / (s.half[1] * 2.0)], k);
        self.try_out(Op::Fit { slot, x: Some(f.x), y: Some(f.y), s: Some(f.s) });
    }
    /// How close it is, on the line under it.
    pub(in crate::app) fn lay_close(&mut self, at: f32) { let [x, w] = self.web.dress.hue; let k = 1.0 + ((at - x) / w.max(1.0)).clamp(0.0, 1.0) * (warren_page::CLOSER - 1.0); if let Some(slot) = self.web.dress.lay.clone() { let was = self.fit_of(&slot).s; self.lay_photo([0.0; 2], k / was.max(0.01)); } }
    pub(in crate::app) fn laying_tray(&mut self, pen: &mut Pen, on: bool, [x, y, w, _]: [f32; 4]) {
        let c = self.tone(); let Some(slot) = self.web.dress.lay.clone() else { return }; let near = self.fit_of(&slot).s; let t = self.tr("ลากรูปให้เข้าที่"); pen.text(x + 16.0, y + 15.0, t, None, Look { size: 13.5, bold: true, ..Look::default() }, c.ink, 1.0);
        let t = self.tr("ได้แล้ว"); let bw = self.long(pen, t, 13.0, true) + 32.0; self.button(pen, [x + w - bw - 12.0, y + 8.0, bw, 34.0], t, true, on, Act::Dressing(Do::Laid));
        let b = [x + 48.0, y + 68.0, w - 96.0, 4.0]; self.web.dress.hue = [b[0], b[2]]; self.near_line(pen, on, b, near, Act::Dressing(Do::Close));
    }

    // ---- the letters of the year's own words
    /// The words that are picked, when nobody is writing them.
    pub(in crate::app) fn words_picked(&self) -> Option<String> { match (&self.web.dress.inner, &self.web.dress.pick) { (Some(Inner::Words(id)), Some((_, true))) if self.web.edit.is_none() => Some(id.clone()), _ => None } }
    pub(in crate::app) fn set_in(&mut self, k: usize) { let Some(slot) = self.words_picked() else { return }; let face = k.checked_sub(1).and_then(|k| warren_page::faces().get(k)).map(|f| f.id.to_string()); self.does_to_page(vec![Op::Letters { slot, face }]); self.asks.push(Ask::Tick); }
    /// Those words in the year's own letters, and in every other kind.
    pub(in crate::app) fn letters_tray(&mut self, pen: &mut Pen, on: bool, [x, y, w, _]: [f32; 4], slot: &str) {
        let c = self.tone(); let e = self.my_page(); let all = warren_page::faces(); let own = self.worn(0).and_then(|b| b.words.iter().find(|k| k.id == slot)).map_or("", |k| k.style.f.as_str()); let now = e.letters.get(slot).map(String::as_str); let text = sample(self.says(slot).lines().next().unwrap_or("")); let text = if text.trim().is_empty() { "Aa กข".to_string() } else { text };
        let mut v: Vec<usize> = (0..all.len()).filter(|k| all[*k].id != own).collect(); v.sort_by_key(|k| all[*k].year != e.id); let l = Look { size: 21.0, ..Look::default() }; let faces: Vec<(usize, &str)> = std::iter::once((0, own)).chain(v.into_iter().map(|k| (k + 1, all[k].id))).collect();
        let tiles: Vec<(usize, &str, f32)> = faces.into_iter().map(|(k, f)| (k, f, pen.kit.ty.measure(&text, Some(f), l).0.max(26.0) + 24.0)).collect(); let mut at = self.kit_row(pen, on, 0, [x, y, w, 62.0], tiles.iter().map(|t| t.2 + 6.0).sum::<f32>() + 18.0) + 12.0;
        for (k, f, tw) in tiles { let r = [at, y + 9.0, tw, 44.0]; let here = now.unwrap_or(own) == f; if r[0] < x + w && r[0] + tw > x { pen.flat(r, if here { solid(c.ink) } else { c.lift }, 12.0, 0, 0.0, None); let ink = if here { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }; pen.line(at + 12.0, y + 38.0, &text, f, l, solid(ink), [0.0; 2], None, None); if on { self.hot(pen, r, Act::Dressing(Do::Set(k))); } } at += tw + 6.0; }
    }
}
/// Does pressing this play the song of the page?
fn plays(h: &board::Hit) -> bool { h.act.as_deref().is_some_and(|a| a.split(',').any(|a| matches!(a, "play" | "listen"))) }
