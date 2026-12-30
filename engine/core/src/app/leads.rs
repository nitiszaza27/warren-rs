//! Where an address in what somebody said leads. One of ours is a place in the app: it opens here and not in a browser, whichever machine this
//! is. The link into a crew brings a card of it, in its own cloth; what it says is what anybody with the link is told of it. The address of a person or of a post
//! brings that. Any other address brings a card of what is there, when there is something to show (a film, a song, a post, a page): the server looks, never the
//! machine of whoever reads it (`/api/links`). What plays there is played on the card, once it is pressed (alone.rs).
use super::{alone::{self, Play, Spot}, bar::solid, net::{all, encode, n, s, upload, Want}, suit::{self, held, Suit}, *};
use crate::{signs, words};
use serde_json::Value;
use std::sync::Arc;

/// What an address of a crew turned out to be. The times are when that was asked.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Lead { Asking, Crew { id: String, many: u32, at: i64 }, /// it leads nowhere any more
    Dead, /// nobody answered: for now it is an address like any other
    Missed(i64), /// what is at an address somewhere else; or nothing that could be shown of it
    Page(Arc<Card>), Bare }
/// What kind of thing is there, and so how its card is laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Of { Film, Song, /// what somebody wrote somewhere, with their face and name
    Said, Page, /// a picture or a clip by itself
    File, /// somebody's page here
    Room }
/// What is known of a place: what it is called, whose, where, pictures of it (each with its shape), and what plays there.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Card { pub of: Of, /// what the server calls the place it is at; nothing: a page like any other, or ours
    pub app: String, pub title: String, pub text: String, /// where it is, and whose
    pub line: String, by: [String; 2], face: String, pics: Vec<(String, f32)>, /// how wide it is for its height, while it plays or stands still
    shape: f32, /// seconds
    pub long: f32, at: i64, /// its picture is worth all of the card
    big: bool, pub play: Option<Play> }
#[derive(Default)]
pub(super) struct Leads { all: HashMap<String, Lead>, want: Vec<String> }

/// As old as a card may be before it is asked for once more, and how long after no answer.
const OLD: i64 = 600_000; const AGAIN: i64 = 20_000;
/// What is an address at our own place, but not one the app has.
const PLACES: [&str; 10] = ["r", "crew", "p", "u", "chat", "swipe", "friends", "crews", "notes", "settings"];

/// The first address in what was said.
pub(super) fn link(t: &str) -> Option<&str> { let from = t.find("https://").or_else(|| t.find("http://"))?; let rest = &t[from..]; Some(rest.split(|c: char| c.is_whitespace() || matches!(c, '"' | '<' | '>')).next()?.trim_end_matches(['.', ',', ')', '!', '?'])).filter(|u| u.len() > 10) }

impl App {
    /// The way to it inside the app, when it is an address of ours that the app has a place for.
    pub(super) fn ours<'a>(&self, url: &'a str) -> Option<&'a str> {
        let path = [play::HOME, self.net.site.as_str()].into_iter().filter(|h| !h.is_empty()).find_map(|h| url.strip_prefix(h).filter(|p| p.starts_with('/')))?; let mut k = path.split(['?', '#']).next()?.split('/').filter(|p| !p.is_empty()); let first = k.next()?;
        (first == "app" || first.starts_with('@') && first.len() > 1 || PLACES.contains(&first)).then_some(path)
    }
    /// The crew it is the way into: a link's own word, or what the crew is called in addresses.
    fn crew_in(&self, text: &str) -> Option<String> { let p = self.ours(link(text)?)?; let p = p.split(['?', '#']).next()?; let mut k = p.strip_prefix("/app/").unwrap_or(p).split('/').filter(|p| !p.is_empty()); (k.next()? == "crew").then(|| k.next()).flatten().map(String::from) }
    /// Whoever is in none may have been asked into one: what was said to them lately is looked through for the last link that leads into one (crewnet.rs asks where it does).
    pub(super) fn leads_look(&self) -> Option<(String, usize)> {
        if self.den.code.is_some() || self.house.crews.iter().any(|c| c.me.is_some() && !c.out) { return None; } let friends = self.house.rooms.iter().enumerate().skip(1).filter(|r| r.1.bond == Bond::Friend);
        friends.flat_map(|(i, r)| r.talk.iter().rev().take(30).filter(|m| !m.me).map(move |m| (i, m))).filter_map(|(i, m)| Some((m.when, self.crew_in(&m.text)?, i))).max_by_key(|m| m.0).map(|m| (m.1, m.2))
    }
    /// A link into a crew was pasted where one is looked for: there it goes.
    pub(super) fn lead_pasted(&mut self, text: &str) -> bool { let Some(code) = self.crew_in(text) else { return false }; self.texts.remove("crew-find"); self.den.finding = false; self.den.seek = 0; self.asks.push(Ask::Blur); self.crew_way(&code, ""); true }
    /// The same written letter by letter: it is gone to when the word an invitation has is all there (worker/routes/crews.ts makes them), or at Enter.
    pub(super) fn lead_typed(&mut self, text: &str) -> bool { self.crew_in(text).is_some_and(|c| c.len() >= 10) && self.lead_pasted(text) }
    /// Somebody's page, or something of theirs, as the server wants to be asked for it: `/@name`, `/u/name/p/<post>`. (Their song and the invitation to be friends are at their page.)
    fn thing_in(&self, text: &str) -> Option<String> {
        let p = self.ours(link(text)?)?.split(['?', '#']).next()?; let k: Vec<&str> = p.strip_prefix("/app/").unwrap_or(p).split('/').filter(|p| !p.is_empty()).collect(); let name = |n: &str| (!n.is_empty() && n.len() <= 32 && n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))).then(|| n.to_lowercase());
        match k[..] { [a, ..] if a.starts_with('@') => Some(format!("/@{}", name(&a[1..])?)), ["u", n] => Some(format!("/@{}", name(n)?)), ["u", n, w @ ("p" | "s"), id] if super::net::theirs(id) => Some(format!("/u/{}/{w}/{id}", name(n)?)), _ => None }
    }
    /// The address of a place that is not ours, when there is one in it.
    fn page_in(&self, text: &str) -> Option<String> { link(text).filter(|u| u.len() <= 2000 && ![play::HOME, self.net.site.as_str()].iter().any(|h| !h.is_empty() && u.strip_prefix(h).is_some_and(|p| p.is_empty() || p.starts_with(['/', '?', '#'])))).map(String::from) }
    fn code_in(&self, text: &str) -> Option<String> { self.crew_in(text).or_else(|| self.thing_in(text)).or_else(|| self.page_in(text)) }
    /// What is to be shown under a message with such an address, and whether the address is all there is to it.
    pub(super) fn lead_of(&mut self, text: &str) -> Option<(Lead, bool)> {
        if !words::leads(text) || !self.net.on() { return None; } let code = self.code_in(text)?; let now = self.now(); let l = self.leads.all.get(&code).cloned();
        if match &l { None => true, Some(Lead::Missed(at)) => now - at > AGAIN, Some(Lead::Crew { at, .. }) => now - at > OLD, _ => false } && !self.leads.want.contains(&code) { self.leads.want.push(code.clone()); self.asks.push(Ask::Tick); }
        let l = l.unwrap_or(Lead::Asking); if matches!(l, Lead::Missed(_) | Lead::Bare) || l == Lead::Asking && !crew(&code) { return None; } let alone = link(text).is_some_and(|u| u.len() == text.trim().len()); Some((l, alone))
    }
    /// What is known by now of what is at the address in these words.
    pub(super) fn card_of(&self, text: &str) -> Option<Arc<Card>> { match self.leads.all.get(&self.code_in(text)?) { Some(Lead::Page(c)) => Some(c.clone()), _ => None } }
    /// A message on one line: an address in it is said by what is there, as soon as that is known, and by whose place it is until then.
    pub(super) fn told_short(&self, text: &str) -> String {
        let t = text.replace('\n', " "); let Some(u) = link(text).map(String::from) else { return t }; let there = self.card_of(text).map(|c| if c.title.is_empty() { c.line.clone() } else { c.title.clone() }).filter(|t| !t.is_empty()).unwrap_or_else(|| host(&u).into()); t.replacen(&u, &there, 1)
    }
    /// A post with an address in it and no photo of its own hangs as what is there: the picture of it, what they said about it as they always say something, and under that, smaller, what it is called and where it is. The address itself goes.
    pub(super) fn hangs_there(&mut self, p: &mut Post) -> Option<There> {
        if !p.photos.is_empty() { return None; } let Some((Lead::Page(c), _)) = self.lead_of(&p.text) else { return None }; let url = link(&p.text)?.to_string(); (p.raw, p.text) = (without(&p.raw, &url).to_string(), without(&p.text, &url).to_string());
        let line = if c.of == Of::Song && !c.by[0].is_empty() { format!("{}, {}", c.line, c.by[0]) } else { c.line.clone() }; let mut title = if c.of == Of::Said && !c.text.is_empty() { format!("{}: {}", c.title, c.text) } else { c.title.clone() }; let pic = c.pics.first().map(|k| k.0.clone());
        // (neither a picture nor a word of their own: then what it is called is all there is to hang)
        if pic.is_none() && p.text.is_empty() { p.raw = as_is(&title); p.text = std::mem::take(&mut title); } Some(There { pic, plays: c.play.is_some(), app: c.app.clone(), title, line })
    }
    /// How much room `there_said` needs in a width.
    pub(super) fn there_high(&self, pen: &mut Pen, t: &There, w: f32) -> f32 { Self::there_title(pen, t, w).map_or(0.0, |(_, h)| h + 3.0) + 18.0 }
    fn there_title(pen: &mut Pen, t: &There, w: f32) -> Option<(String, f32)> { if t.title.is_empty() { return None; } let look = there_look(w); let s = pen.kit.ty.cut(&t.title, None, look, 2).unwrap_or_else(|| t.title.clone()); let h = pen.kit.ty.measure(&s, None, look).1; Some((s, h)) }
    /// What is there, under what somebody said about it: smaller than their own words, and with the mark of whose place it is.
    pub(super) fn there_said(&self, pen: &mut Pen, t: &There, [x, mut y, w]: [f32; 3]) {
        let c = self.tone(); if let Some((s, h)) = Self::there_title(pen, t, w) { pen.text(x, y, &s, None, there_look(w), c.ink, 0.86); y += h + 3.0; }
        let mut at = x; if let Some(m) = signs::of(&t.app) { pen.icon([x + 7.5, y + 9.0], m, 15.0, c.soft, 1.0); at += 20.0; } self.label(pen, [at, y, x + w - at], &t.line, 12.5, false, c.soft);
    }
    /// The answer on that address is here, whatever it was.
    pub(super) fn knows(&self, text: &str) -> bool { self.code_in(text).and_then(|c| self.leads.all.get(&c)).is_some_and(|l| matches!(l, Lead::Missed(_) | Lead::Bare | Lead::Dead)) }
    pub(super) fn leads_tick(&mut self) {
        self.alone_on(); for code in std::mem::take(&mut self.leads.want) { let now = self.now(); match self.leads.all.get_mut(&code) { Some(Lead::Crew { at, .. }) => *at = now, _ => { self.leads.all.insert(code.clone(), Lead::Asking); } } self.call(Want::Lead(code.clone()), "GET", &if away(&code) { format!("/api/links?url={}", encode(&code)) } else if crew(&code) { format!("/api/crew-invites/{}", encode(&code)) } else { format!("/api/refs?path={}", encode(&code)) }, None); }
    }
    pub(super) fn lead_is(&mut self, code: String, status: u32, v: &Value) {
        let at = self.now(); let k = &v["crew"]; let good = (200..300).contains(&status); let l = match status { _ if good && away(&code) => seen_there(&code, &v["preview"]).map_or(Lead::Bare, |c| Lead::Page(Arc::new(c))), _ if good && !crew(&code) => if v["card"].is_null() { Lead::Dead } else { self.seen_here(&code, &v["card"]).map_or(Lead::Bare, |c| Lead::Page(Arc::new(c))) }, _ if !crew(&code) => Lead::Missed(at), _ if good && !s(k, "id").is_empty() => { self.crew_lite(k); Lead::Crew { id: s(k, "id").into(), many: n(k, "members") as u32, at } } 404 | 410 => Lead::Dead, _ if matches!(self.leads.all.get(&code), Some(Lead::Crew { .. })) => return, _ => Lead::Missed(at) };
        self.leads.all.insert(code, l); self.web.rev += 1; self.asks.push(Ask::Tick);
    }
    /// Something of ours: somebody's page is shown as every other app shows it, a picture of the page itself; a post as what was written and hung there, as you may see it.
    fn seen_here(&mut self, code: &str, v: &Value) -> Option<Card> {
        let i = self.meet(&v["user"]); let (name, handle, face) = { let r = &self.house.rooms[i]; (r.name.clone(), format!("@{}", r.handle), r.face.clone()) }; let own = Card { of: Of::Room, app: String::new(), title: name.clone(), text: String::new(), line: handle.clone(), by: [name, handle], face, pics: vec![], shape: OG, long: 0.0, at: 0, big: true, play: None };
        Some(match s(v, "kind") { "page" | "look" => Card { pics: vec![(format!("/og{code}.jpg#{OG:.4}"), OG)], ..own }, "story" if s(v, "state") == "live" => Card { pics: vec![(format!("/og{code}.jpg#{OG:.4}"), OG)], ..own },
            "post" => { let p = &v["post"]; let pics: Vec<(String, f32)> = all(p, "media").iter().take(4).map(|m| (upload(m, 960), ratio(m, 1.0))).filter(|p| !p.0.is_empty()).collect(); let text = words::plain(s(p, "caption")); /* (an address in it is said by where it leads: one card is enough) */ let text = match link(&text).map(String::from) { Some(u) => text.replacen(&u, host(&u), 1), None => text }; Card { of: Of::Said, text, at: n(p, "createdAt"), shape: pics.first().map_or(1.0, |p| p.1).clamp(0.8, 1.91), pics, line: "Warren".into(), big: false, ..own } } _ => return None })
    }
    /// What is on such a card, in words; for any other address, what pressing it does.
    pub(super) fn lead_said(&self, text: &str) -> String {
        match self.code_in(text).and_then(|c| self.leads.all.get(&c)) { Some(Lead::Page(c)) => { let said: String = if c.of == Of::Said { c.text.chars().take(140).collect() } else { String::new() }; let t = [c.title.as_str(), &said, c.line.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", "); format!("{} {t}", self.tr(match c.of { Of::Room => "ห้องของ", Of::Said if c.app.is_empty() => "โพสต์ของ", _ => "เปิดลิงก์" })) } Some(Lead::Crew { id, many, .. }) if let Some(i) = self.house.find(id) => format!("{} {}, {many} {}", self.tr("แก๊ง"), self.name(i), self.tr("คน")), Some(Lead::Dead) => self.tr("ลิงก์นี้ใช้ไม่ได้แล้ว").into(), _ => self.tr("เปิดลิงก์").into() }
    }
    /// How large that is, where there is room for `max`. `s`: what it lies in wears a year; `spot`: whether it is what plays now.
    pub(super) fn lead_box(&self, pen: &mut Pen, l: &Lead, max: f32, s: Option<&Suit>, spot: Spot) -> [f32; 2] { if let Lead::Page(c) = l { return lay(pen, c, max, self.worn_by(s, spot), self.alone_at(spot, c)).size; } [max.min(292.0), if *l == Lead::Dead { 44.0 } else { 104.0 }] }
    fn worn_by(&self, s: Option<&Suit>, spot: Spot) -> Worn { let cl = s.map(|s| self.cloth(s)); Worn { most: if matches!(spot, Spot::Post(_)) && self.wide() { 560.0 } else { 356.0 }, edge: if s.is_some() { 8.0 } else { 0.0 }, face: cl.and_then(|c| c.face), round: cl.map_or(16.0, |c| c.round) } }
    pub(super) fn lead_card(&mut self, pen: &mut Pen, l: &Lead, r: [f32; 4], s: Option<&Suit>, spot: Spot) {
        if let Lead::Page(p) = l { return self.place_card(pen, p, r, s, spot); } let c = self.tone(); let act = spot.out(); let [x, y, w, h] = r; let i = if let Lead::Crew { id, .. } = l { self.house.find(id) } else { None };
        let (Some(i), Lead::Crew { many, .. }) = (i, l) else {
            pen.flat(r, c.lift, 16.0, 0, 0.0, None); if *l == Lead::Dead { pen.icon([x + 23.0, y + h / 2.0], icons::LINK, 17.0, c.soft, 1.0); let t = self.tr("ลิงก์นี้ใช้ไม่ได้แล้ว"); self.label(pen, [x + 42.0, y + 12.0, w - 54.0], t, 14.0, false, c.soft); } return;
        };
        let own = self.dressy(i); let own = own.as_ref(); let clip = held(pen, r); let photo = own.is_some_and(|s| s.year.photograph().is_some()); let e = if own.is_some() { 9.0 } else { 0.0 }; let q = [x + e, y + e + 3.0, w - e * 2.0, h - e * 2.0 - 3.0];
        match own { Some(_) if photo => self.photograph(pen, i, r, [0.3, 0.72]), Some(s) => self.weave(pen, s, r, r, 1.0, 0.0), None => pen.flat(r, c.lift, 16.0, 0, 0.0, None) }
        self.within(own, |a| {
            if photo { a.skin = Some(crews::NIGHT); } let c = a.tone(); if let Some(s) = own.filter(|_| !photo) { a.panel(pen, s, q); }
            let z = if photo { -6.0 } else { 62.0 }; let mid = [q[0] + 10.0 + z / 2.0, q[1] + q[3] / 2.0 - 2.0]; let tx = q[0] + 10.0 + z + 14.0; let room = q[0] + q[2] - 12.0 - tx; let ty = q[1] + q[3] / 2.0 - 26.0; let name = a.name(i);
            match own { Some(_) if photo => { suit::thin(pen, &name, [tx, ty - 4.0, room], 26.0, [1.0; 4]); } Some(s) => { a.stamp(pen, s, mid, z, -0.05); a.titled(pen, s, &name, [tx, ty, room], 20.0, ty + 31.0); } None => { a.portrait(pen, i, [mid[0] - z / 2.0, mid[1] - z / 2.0], z, None); a.label(pen, [tx, ty + 2.0, room], &name, 17.0, true, c.ink); } }
            let t = format!("{}, {many} {}", a.tr("แก๊ง"), a.tr("คน")); a.label(pen, [tx, ty + 31.0, room], &t, 13.0, false, c.soft);
        });
        self.glow(pen, r, if own.is_some() { 0.0 } else { 16.0 }); pen.clip = clip; self.hot(pen, r, act);
    }
    /// A card of what is at an address: its pictures, what it is called and says, and always where it is. In a talk that wears a year it is made of that year's cloth.
    fn place_card(&mut self, pen: &mut Pen, p: &Card, r: [f32; 4], s: Option<&Suit>, spot: Spot) {
        let c = self.tone(); let worn = self.worn_by(s, spot); let on = self.alone_at(spot, p); let q = lay(pen, p, r[2], worn, on); let [x, y, w, h] = r; let out = spot.out(); let can = self.can_play(p); let own = |a: [f32; 4]| [x + a[0], y + a[1], a[2], a[3]]; let clip = held(pen, r); let bare = p.of == Of::File && !on;
        if !bare { match s { Some(s) => self.panel(pen, s, r), None => pen.flat(r, c.lift, worn.round, 0, 0.0, None) } if !on { self.glow(pen, r, worn.round); } } let act = if can && p.of == Of::File { Act::Lone(alone::Do::Play(spot)) } else if let (Of::File, Some(k)) = (p.of, p.pics.first()) { if let Pic::Photo(n) = self.pic(&k.0) { Act::Peek(n) } else { out } } else { out }; self.hot(pen, r, act);
        // ---- the pictures, and on the first of them what plays. (What is round at the top of the card is round on what lies there)
        let full = worn.edge == 0.0 && q.pics.first().is_some_and(|a| a[2] >= w - 1.0); let m = if full { worn.round } else { (worn.round * 0.6).min(10.0) };
        for (k, a) in q.pics.iter().enumerate() {
            let a = own(*a); let Some((key, _)) = p.pics.get(k) else { if on || p.of == Of::File { pen.flat(a, solid([0.09; 3]), if bare { 16.0 } else { m }, if full && !bare { 0b1100 } else { 0 }, 0.0, None); } if !on && p.of == Of::File { let t = format!("{}, {}", p.title, p.line); self.label(pen, [a[0] + 14.0, a[1] + a[3] - 30.0, a[2] - 28.0], &t, 12.5, false, [0.86; 3]); } continue }; let key = key.clone(); let pic = self.pic(&key); let sq = if full && !bare { 0b1100 } else { 0 };
            // (a still that is lower than the player lies in it as the film will: whole, on black)
            let low = (a[2] / p.shape).round(); if !bare && p.of == Of::Film && p.shape > 1.0 && low < a[3] - 1.0 { pen.flat(a, solid([0.0; 3]), m, sq, 0.0, None); let r = [a[0], a[1] + ((a[3] - low) / 2.0).round(), a[2], low]; let uv = pen.crop(pic, r[2], r[3]); pen.art(r, pic, Some([uv[0], (1.0 - uv[3]) / 2.0, uv[2], uv[3]]), 0.0, Fix::default(), None, None); }
            else if bare { self.hang_up(pen, s, a, pic, 16.0); } else { pen.flat(a, c.line, m, sq, 0.0, None); let mut uv = pen.crop(pic, a[2], a[3]); if p.of != Of::Room && p.of != Of::Said { uv[1] = (1.0 - uv[3]) / 2.0; } top_round(pen, a, pic, uv, m, sq > 0); }
            if k == 3 && p.pics.len() > 4 { pen.flat(a, [0.0, 0.0, 0.0, 0.5], m, 0, 0.0, None); }
        }
        if let Some(a) = q.stage.map(own) { let round = if full { worn.round } else { m }; if on { self.alone_lies(pen, a, clip, round, full); } else {
            if p.play.is_some() && p.of != Of::Song { let o = [a[0] + a[2] / 2.0, a[1] + a[3] / 2.0]; pen.flat([o[0] - 25.0, o[1] - 25.0, 50.0, 50.0], [0.0, 0.0, 0.0, 0.6], 25.0, 0, 0.0, None); pen.icon([o[0] + 1.0, o[1]], icons::PLAY, 26.0, WHITE, 1.0); }
            if p.long >= 1.0 && p.of != Of::Song { let t = clock(p.long); let tw = self.long(pen, &t, 12.0, true); let b = [a[0] + a[2] - tw - 18.0, a[1] + a[3] - 28.0, tw + 11.0, 20.0]; pen.flat(b, [0.0, 0.0, 0.0, 0.72], 5.0, 0, 0.0, None); self.label(pen, [b[0] + 5.5, b[1] + 1.5, tw + 4.0], &t, 12.0, true, WHITE); }
            if can && p.of != Of::Song { self.hot(pen, a, Act::Lone(alone::Do::Play(spot))); }
        } }
        // (the cover of a song is as good as its key; beside it is the way there)
        if can && p.of == Of::Song && let Some(a) = q.pics.first().map(|a| own(*a)) { self.hot(pen, a, Act::Lone(alone::Do::Play(spot))); }
        if bare { pen.clip = clip; return; } if p.of == Of::Song && on && q.stage.is_some() { pen.clip = clip; return; }
        // ---- the words
        let look = |size: f32, bold: bool| Look { size, bold, max: q.words[2], ..Look::default() }; let [tx, mut ty, tw] = [x + q.words[0], y + q.words[1], q.words[2]];
        if p.of == Of::Said {
            let face = [tx, ty, 34.0, 34.0]; if p.face.is_empty() { pen.flat(face, c.line, 17.0, 0, 0.0, None); let t: String = p.by[0].chars().take(1).collect(); pen.text(tx + 17.0, ty + 6.0, &t, None, Look { size: 15.0, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); } else { let pic = self.pic(&p.face); pen.flat(face, c.line, 17.0, 0, 0.0, None); pen.art(face, pic, None, 17.0, Fix::default(), None, None); }
            let room = tw - 44.0 - if signs::of(&p.app).is_some() { 26.0 } else { 0.0 }; if p.by[1].is_empty() { self.label(pen, [tx + 44.0, ty + 7.5, room], &p.by[0], 14.5, true, c.ink); } else { self.label(pen, [tx + 44.0, ty - 1.0, room], &p.by[0], 14.5, true, c.ink); self.label(pen, [tx + 44.0, ty + 18.0, room], &p.by[1], 12.5, false, c.soft); }
            if let Some(m) = signs::of(&p.app) { pen.icon([tx + tw - 9.0, ty + 10.0], m, 18.0, c.soft, 1.0); } ty += 43.0;
            if !q.text.is_empty() { pen.text(tx, ty, &q.text, worn.face, look(15.0, false), c.ink, 1.0); } let mut line = p.line.clone(); if p.at > 0 { line = format!("{line}, {}", self.ago(p.at)); } self.label(pen, [tx, y + h - worn.edge - 28.0, tw], &line, 12.5, false, c.soft); pen.clip = clip; return;
        }
        let song = p.of == Of::Song; if song { self.where_it_is(pen, p, [tx, ty, tw]); ty += 24.0; }
        if !q.title.is_empty() { ty += pen.text(tx, ty, &q.title, worn.face, look(q.letter, true), c.ink, 1.0)[1]; } if !q.text.is_empty() { ty += pen.text(tx, ty + 2.0, &q.text, None, look(13.5, false), c.soft, 1.0)[1] + 2.0; }
        if song { if !p.by[0].is_empty() { self.label(pen, [tx, ty + 1.0, tw], &p.by[0], 13.5, false, c.soft); } self.song_keys(pen, p, [x + q.words[0], y + h - worn.edge - 52.0, tw], s, spot, on); pen.clip = clip; return; }
        let key = self.both_key(pen, p, [x + w - worn.edge - 14.0, y + h - worn.edge - 24.0], spot); if q.pics.is_empty() && p.play.is_some() && !on { let o = [x + worn.edge + 34.0, y + h / 2.0]; self.play_key(pen, o, 21.0, s, if can { Act::Lone(alone::Do::Play(spot)) } else { out }, false); }
        self.where_it_is(pen, p, [tx, ty + 2.0, tw - key]); pen.clip = clip;
    }
    /// Where it is, with that place's sign before it.
    fn where_it_is(&mut self, pen: &mut Pen, p: &Card, [x, y, w]: [f32; 3]) { let c = self.tone(); let mut at = x; if let Some(m) = signs::of(&p.app) { pen.icon([x + 7.5, y + 9.0], m, 15.0, c.soft, 1.0); at += 20.0; } self.label(pen, [at, y, x + w - at], &p.line, 12.5, false, c.soft); }
    /// To hear a song: a round key in the colour of what it lies in.
    pub(super) fn play_key(&mut self, pen: &mut Pen, o: [f32; 2], z: f32, s: Option<&Suit>, act: Act, on: bool) { let c = self.tone(); let (fill, ink) = s.map_or((solid(c.ink), [c.paper[0], c.paper[1], c.paper[2]]), |s| { let a = self.cloth(s).accent; (a, bar::on(a)) }); self.round_key(pen, if on { o } else { [o[0], o[1]] }, z, if on { icons::PAUSE } else { icons::PLAY }, fill, ink, act); }
}
/// What a post leads to, where it hangs (`hangs_there`): the name of its picture, whether it plays, and what is said of it.
pub(super) struct There { pub pic: Option<String>, pub plays: bool, app: String, title: String, line: String }
fn there_look(w: f32) -> Look { Look { size: 13.5, lead: 1.36, max: w, ..Look::default() } }
/// A page in any other app is shown with a picture of this shape.
const OG: f32 = 1200.0 / 630.0;
/// What the look it lies in does to a card: how wide the edge of its box is, what is written on it in the year's own letters, how round things are.
#[derive(Clone, Copy)]
struct Worn { /// how wide a card may be: larger where a post has a frame to itself
    most: f32, edge: f32, face: Option<&'static str>, round: f32 }
/// How a card is laid out, from its own corner: the same for finding out how high it is and for painting it. `stage`: where it plays, or would. `words`: where they begin, and how wide they may be.
#[derive(Default)]
struct Laid { size: [f32; 2], pics: Vec<[f32; 4]>, stage: Option<[f32; 4]>, words: [f32; 3], title: String, text: String, /// how large the title is written
    letter: f32 }
/// `on`: it plays now. A film plays where its picture was and a song where its cover was, so nothing moves; only what had no picture grows.
fn lay(pen: &mut Pen, c: &Card, max: f32, worn: Worn, on: bool) -> Laid {
    let e = worn.edge; let full = max.min(worn.most + e * 2.0).round(); let mut cut = |t: &str, face: Option<&'static str>, size: f32, bold: bool, w: f32, lines: usize| -> (String, f32) { if t.is_empty() || lines == 0 { return (String::new(), 0.0); } let l = Look { size, bold, max: w, ..Look::default() }; let t = pen.kit.ty.cut(t, face, l, lines).map_or_else(|| t.to_string(), hung_dots); let h = pen.kit.ty.measure(&t, face, l).1.ceil(); (t, h) };
    let tall = c.play.as_ref().and_then(|p| p.tall); let bare = c.pics.is_empty();
    match c.of {
        Of::File => { let k = c.shape.clamp(0.5, 2.0); let w = 270f32.min(max); let (w, h) = if w / k > 330.0 { (330.0 * k, 330.0) } else { (w, w / k) }; let r = [0.0, 0.0, w.round(), h.round()]; Laid { size: [r[2], r[3]], pics: vec![r], stage: c.play.is_some().then_some(r), ..Laid::default() } }
        Of::Song => {
            // (as high as the place's own player is, which takes the whole card once it plays; only a list of songs grows)
            let h = tall.map_or(134.0, |t| if on { t } else { t.min(175.0) }); let z = if bare { 0.0 } else if full - e * 2.0 < 300.0 { 84.0 } else { (h - 24.0).min(128.0) }; let tx = e + 12.0 + if bare { 2.0 } else { z + 14.0 }; let tw = full - e - 14.0 - tx; let (title, th) = cut(&c.title, worn.face, 16.0, true, tw, 2); let (title, _) = if th > 50.0 || h < 150.0 && th > 30.0 { cut(&c.title, worn.face, 16.0, true, tw, 1) } else { (title, th) };
            Laid { size: [full, h + e * 2.0], pics: if bare { vec![] } else { vec![[e + 12.0, e + (h - z) / 2.0, z, z]] }, stage: tall.map(|_| [e, e, full - e * 2.0, h]), words: [tx, e + 12.0, tw], title, letter: 16.0, ..Laid::default() }
        }
        Of::Said => {
            let w = full; let tw = w - e * 2.0 - 28.0; let (text, th) = cut(&c.text, worn.face, 15.0, false, tw, 8); let mut at = e + 13.0 + 43.0 + if th > 0.0 { th + 10.0 } else { 0.0 }; let mut pics = vec![];
            match c.pics.len() { 0 => {} 1 => { let h = (tw / c.shape).round(); pics.push([e + 14.0, at, tw, h]); at += h + 10.0; } n => { let z = ((tw - 4.0) / 2.0).round(); for k in 0..n.min(4) { let wide = n == 3 && k == 2; pics.push([e + 14.0 + (k % 2) as f32 * (z + 4.0), at + (k / 2) as f32 * (z * 0.8 + 4.0), if wide { tw } else { z }, (z * 0.8).round()]); } at += (z * 0.8).round() * n.div_ceil(2) as f32 + if n > 2 { 4.0 } else { 0.0 } + 10.0; } }
            Laid { size: [w, at + 18.0 + 11.0 + e], stage: c.play.as_ref().and(pics.first().copied()), pics, words: [e + 14.0, e + 13.0, tw], text, ..Laid::default() }
        }
        // no picture: a line or three of words, beside what plays it
        _ if bare && !on || c.of == Of::Page && !c.big => {
            let w = full.min(320.0 + e * 2.0); let key = if bare && c.play.is_some() { 56.0 } else { 0.0 }; let z = if bare { 0.0 } else { 68.0 }; let tx = e + 14.0 + key; let tw = w - e - 14.0 - tx - if z > 0.0 { z + 12.0 } else { 0.0 }; let (title, th) = cut(&c.title, worn.face, 15.0, true, tw, 2); let (text, xh) = cut(&c.text, None, 13.5, false, tw, 2); let h = (11.0 + th + if xh > 0.0 { xh + 2.0 } else { 0.0 } + 2.0 + 18.0 + 11.0).max(z + 24.0).max(if key > 0.0 { 64.0 } else { 0.0 });
            Laid { size: [w, h + e * 2.0], pics: if bare { vec![] } else { vec![[w - e - 12.0 - z, e + 12.0, z, z]] }, words: [tx, e + 11.0, tw], title, text, letter: 15.0, ..Laid::default() }
        }
        _ => {
            // (standing up, as on a telephone; and never lower than a player is allowed to be, so that nothing moves when it plays)
            let up = c.shape < 0.8; let w = if up && c.shape < 0.62 { max.min(worn.most * 0.663 + e * 2.0).round() } else { full }; let iw = w - e * 2.0; let ih = if up { (iw / c.shape).min(520.0) } else if c.play.is_some() { (iw / c.shape).max(200.0) } else { iw / c.shape }.round(); let r = [e, e, iw, ih]; let tw = iw - 28.0; let (title, th) = cut(&c.title, worn.face, 15.0, true, tw, 2); let (text, xh) = if c.of == Of::Page { cut(&c.text, None, 13.5, false, tw, 2) } else { (String::new(), 0.0) };
            Laid { size: [w, e * 2.0 + ih + 9.0 + th + if xh > 0.0 { xh + 2.0 } else { 0.0 } + 2.0 + 18.0 + 11.0], pics: vec![r], stage: c.play.as_ref().map(|_| r), words: [e + 14.0, e + ih + 9.0, tw], title, text, letter: 15.0 }
        }
    }
}
/// A picture whose lower corners are square where the card goes on under it: it is drawn a little longer than it is seen.
fn top_round(pen: &mut Pen, a: [f32; 4], pic: Pic, uv: [f32; 4], m: f32, square: bool) {
    if !square { return pen.art(a, pic, Some(uv), m, Fix::default(), None, None); } let clip = held(pen, a); pen.art([a[0], a[1], a[2], a[3] + m], pic, Some([uv[0], uv[1], uv[2], uv[3] * (a[3] + m) / a[3]]), m, Fix::default(), None, None); pen.clip = clip;
}
/// What was said without the address that stands at its beginning or end: the card says it better. In the middle of a sentence it stays.
pub(super) fn without<'a>(t: &'a str, url: &str) -> &'a str { let u = t.trim(); u.strip_suffix(url).or_else(|| u.strip_prefix(url)).map_or(t, |r| if r.is_empty() || r.starts_with(char::is_whitespace) || r.ends_with(char::is_whitespace) { r.trim() } else { t }) }
/// Words as they are, where a star or a line would mean something.
fn as_is(t: &str) -> String { t.chars().flat_map(|c| "\\*_~`|[]:>#-".contains(c).then_some('\\').into_iter().chain([c])).collect() }
/// Words that were cut at an empty line: the dots stand behind the last word, not alone under it.
pub(super) fn hung_dots(t: String) -> String { match t.strip_suffix('…') { Some(r) if r.ends_with('\n') => format!("{}…", r.trim_end()), _ => t } }
/// 61 seconds: 1:01.
pub(super) fn clock(s: f32) -> String { let s = s.max(0.0) as u32; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }
/// Is it an address, and not a crew's own word?
fn away(code: &str) -> bool { code.contains("://") }
/// Is it a crew's own word, and neither an address nor something of somebody here?
fn crew(code: &str) -> bool { !away(code) && !code.starts_with('/') }
/// How a picture is shaped, as the server says it.
fn ratio(m: &Value, none: f32) -> f32 { let size = |k: &str| m[k].as_f64().unwrap_or(0.0) as f32; if size("width") > 0.0 && size("height") > 0.0 { size("width") / size("height") } else { none } }
/// Whose place it is, as an address says it: what a page calls itself could be anything.
pub(super) fn host(url: &str) -> &str { let h = url.split_once("://").map_or(url, |u| u.1).split(['/', '?', '#']).next().unwrap_or_default(); let h = h.rsplit('@').next().unwrap_or(h); h.strip_prefix("www.").unwrap_or(h) }
/// What the server found there. None: nothing that would make a card.
fn seen_there(url: &str, v: &Value) -> Option<Card> {
    let one = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" "); let hidden = v["sensitive"].as_bool() == Some(true); let app = match s(v, "provider") { "web" | "file" => "", p => p }; let name = one(s(&v["author"], "name")); let handle = s(&v["author"], "handle"); let place = if app.is_empty() { host(url).to_string() } else { one(s(v, "site")) };
    // (a face, a still: only what our own server hands on. Anything else would be asked for by the machine of whoever reads it)
    let safe = |p: &str| if p.starts_with('/') { p.to_string() } else { String::new() }; let still = |m: &Value| safe(if s(m, "kind") == "image" { s(m, "src") } else { s(m, "poster") }); let kind = s(v, "kind"); let film = kind == "video"; let own = v["player"]["aspect"].as_f64().map(|a| a as f32);
    let pics: Vec<(String, f32)> = if hidden { vec![] } else { all(v, "media").iter().map(|m| (still(m), ratio(m, 1.78))).filter(|p| !p.0.is_empty()).map(|(p, k)| (format!("{p}#{k:.4}"), k)).collect() }; let first = &v["media"][0]; let gif = s(first, "kind") == "gif"; let clip = !hidden && (gif || s(first, "kind") == "video");
    let of = match kind { "video" => Of::Film, "audio" => Of::Song, "post" if !name.is_empty() => Of::Said, "media" => Of::File, _ => Of::Page }; let (title, text) = (one(s(v, "title")), if of == Of::Said { s(v, "text").trim().to_string() } else { one(s(v, "text")) }); let title = if title.is_empty() && of != Of::Said { if text.is_empty() { name.clone() } else { text.clone() } } else { title }; if title.is_empty() && text.is_empty() && pics.is_empty() && v["player"].is_null() { return None; } let text = if text == title { String::new() } else { text };
    let play = if hidden { None } else if let Some(id) = v["track"].as_str() { Some(Play { src: "ug", id: id.into(), tall: None }) } else if let Some(src) = v["player"]["src"].as_str() { alone::known(src).then(|| Play { src: "in", id: src.into(), tall: v["player"]["height"].as_f64().map(|h| (h as f32).clamp(80.0, 352.0)) }) } else if clip { Some(safe(s(first, "src"))).filter(|p| !p.is_empty()).map(|id| Play { src: if gif { "gif" } else { "film" }, id, tall: None }) } else { None };
    // a film is as wide as it plays, whatever its still is cut like
    let shape = own.or(pics.first().map(|p| p.1)).unwrap_or(1.78); let shape = match of { Of::Film => shape.clamp(0.5, 1.91), Of::File => shape, _ => shape.clamp(0.8, 1.91) }; let line = if name.is_empty() || name == title || matches!(of, Of::Said | Of::Song) { place.clone() } else { format!("{place}, {name}") }; if of == Of::File && pics.is_empty() && play.is_none() { return None; }
    // (what cannot be read there is called only "Post" by our server: where it is says more)
    let title = if matches!(app, "instagram" | "threads") && title.len() < 6 { place.clone() } else { title }; let line = if title == line { host(url).to_string() } else { line };
    Some(Card { of, title: match (title.is_empty(), of) { (true, Of::Said) => name.clone(), (true, _) => place, _ => title }, app: app.into(), text, line, by: [name, if handle.is_empty() { String::new() } else { format!("@{handle}") }], face: if hidden { String::new() } else { safe(s(&v["author"], "avatar")) }, big: v["large"].as_bool() == Some(true) || film, pics, shape, long: v["durationMs"].as_f64().unwrap_or(0.0) as f32 / 1000.0, at: n(v, "at"), play })
}
