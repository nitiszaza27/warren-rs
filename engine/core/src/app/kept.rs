//! Stories after their day. Who saw one of yours; all of yours there ever were, and putting one up once more; and the albums, which are
//! what a year always had on a page for pictures that were to stay. An album stands at the end of somebody's page, on its cloth, under a
//! name of that year's own, and whoever can open the page can look at it: that is said wherever one is filled.
use super::{account::{self, About, Desk}, bar::{self, Slot}, over::Over, rest::Back, suit::held, tale::Reel, write::{Gone, Make}, *};
use crate::data::{Album, Half, Seen, Story};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { /// who has seen this one of yours
    Saw(usize), /// all of yours, and one of them (by its place there)
    Past, Old(usize), /// the one that is open goes up once more
    Again, /// the story that is open into an album, or out of it; a new album with it in it
    Keep(usize), Into(usize, usize), Fresh(usize), /// yes, everybody may see it there
    Yes(usize, usize), /// somebody's album, from its first
    Album(usize, usize), /// one of yours: what it is called, and away with it
    Named(usize), Call(usize), Away(usize) }

/// What was asked for.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Letter { Saw(String), Past(bool), Albums(usize), /// something was done to an album: as it was before
    Did(Vec<Album>) }

#[derive(Default)]
pub(super) struct Kept { /// by the story's name: whose room, and when
    saw: HashMap<String, Vec<(usize, i64)>>, /// of which it was asked already
    looked: HashSet<String>, /// yours, the newest first; there are no more of them; more of them are on the way
    pub(super) past: Vec<Story>, end: bool, asking: bool, /// when somebody's albums were asked for the last time
    pub(super) asked: HashMap<usize, i64>, /// what a link led to besides somebody's page, and on whose, once that is known
    pub(super) way: Option<(Way, Option<usize>)> }
/// To an album, by its name on the server; to what the page looks like, which can be put on (first.rs).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Way { Album(String), Look }

/// So long what is known of somebody's albums is good enough.
const FRESH: i64 = 60_000;
const DAY: i64 = 86_400_000;
/// The longest name one can have (shared/limits.ts).
const NAME: usize = 32;

impl App {
    // ---- between here and the server
    fn ask_kept(&mut self, l: Letter, how: &str, path: &str, body: Option<Value>) { if self.net.on() { self.call(net::Want::Kept(l), how, path, body); } }
    /// Are there any to be seen at the end of this page now? Not while its owner dresses it, and not in the window of whoever only goes past.
    pub(super) fn albums_there(&self, i: usize) -> bool { !(i == 0 && self.dressing()) && !(self.place == Place::Swipe && self.out.to < 1.0 && self.out.x < 0.01) }
    /// Return was pressed under the name of one.
    pub(super) fn album_enter(&mut self) { match self.over { Some(Over::Desk(Desk::Keep(k))) => self.kept_deed(Do::Fresh(k)), Some(Over::Desk(Desk::Album(a))) => self.kept_deed(Do::Call(a)), _ => self.asks.push(Ask::Blur) } }
    pub(super) fn kept_answer(&mut self, l: Letter, status: u32, v: &Value) {
        let ok = (200..300).contains(&status); self.asks.push(Ask::Tick);
        match l {
            Letter::Saw(id) => if ok { let mut who = vec![]; let all: Vec<(usize, i64)> = net::all(v, "viewers").iter().map(|k| { let i = self.meet(&k["user"]); who.push(i); (i, net::n(k, "viewedAt")) }).filter(|k| k.0 != 0).collect(); if let Some(s) = self.house.stories.iter_mut().find(|s| s.id == id) { s.eyes = all.len() as u32; } self.kept.saw.insert(id, all); self.people_of(who); },
            Letter::Past(more) => { self.kept.asking = false; if !ok { return; } let list = net::all(v, "stories"); if !more { self.kept.past.clear(); } self.kept.end = list.len() < 20; for k in list { let s = self.tale_is(k, 0); if !self.kept.past.iter().any(|o| o.id == s.id) { self.kept.past.push(s); } } }
            Letter::Albums(i) => if ok { let all: Vec<Album> = net::all(v, "highlights").iter().map(|k| self.album_is(k, i)).filter(|a| !a.stories.is_empty() || i == 0).collect(); if self.house.rooms[i].albums != all { self.house.rooms[i].albums = all; self.web.rev += 1; self.asks.push(Ask::Save); } self.wanted(i, true); } else { self.kept.asked.remove(&i); },
            Letter::Did(was) => if ok { self.kept.asked.remove(&0); self.albums_of(0); } else { self.house.rooms[0].albums = was; self.web.rev += 1; self.tell(desk::refusal(v).unwrap_or("ทำไม่สำเร็จ ลองอีกครั้ง")); }
        }
    }
    fn album_is(&self, v: &Value, i: usize) -> Album { Album { id: net::s(v, "id").into(), title: net::s(v, "title").into(), cover: net::media(net::s(v, "coverUrl"), 480, None), stories: net::all(v, "stories").iter().map(|k| self.tale_is(k, i)).collect(), away: v["away"] == true } }
    /// The albums of somebody whose page is opened.
    pub(super) fn albums_of(&mut self, i: usize) { let now = self.now(); if !self.real(i) || self.kept.asked.get(&i).is_some_and(|t| now - t < FRESH) { return; } self.kept.asked.insert(i, now); let id = self.house.rooms[i].id.clone(); /* (whoever came by a link and is not signed in sees them too) */ self.call(net::Want::Kept(Letter::Albums(i)), "GET", &format!("/api/users/{id}/highlights"), None); }
    /// A link led to somebody's page, and this is it.
    pub(super) fn arrived(&mut self, i: usize) { if let Some(w) = &mut self.kept.way { w.1 = Some(i); self.wanted(i, false); if matches!(self.kept.way, Some((Way::Album(_), _))) { self.albums_of(i); } } }
    /// The album it led to, when it is known what stands there. `all`: this is everything there is.
    fn wanted(&mut self, i: usize, all: bool) {
        let Some((Way::Album(id), Some(on))) = &self.kept.way else { return }; if *on != i { return; } let a = self.house.rooms[i].albums.iter().position(|a| a.id == *id && !a.stories.is_empty());
        // (whoever has gone somewhere else meanwhile is left alone)
        if self.place != Place::Page(i) { self.kept.way = None; } else if let Some(a) = a { self.kept.way = None; self.kept_deed(Do::Album(i, a)); } else if all { self.kept.way = None; self.tell("ไม่เจออัลบั้มนี้แล้ว"); }
    }
    fn more_past(&mut self) { if self.kept.asking || self.kept.end { return; } self.kept.asking = true; let last = self.kept.past.last().map(|s| s.id.clone()); let path = last.as_ref().map_or("/api/me/stories/archive".to_string(), |id| format!("/api/me/stories/archive?before={id}")); self.ask_kept(Letter::Past(last.is_some()), "GET", &path, None); }

    pub(super) fn kept_deed(&mut self, d: Do) {
        self.asks.push(Ask::Tick);
        match d {
            Do::Saw(k) => { let Some(id) = self.house.stories.get(k).map(|s| s.id.clone()) else { return }; self.act(Act::Desk(account::Do::Open(Desk::Saw(k)))); if net::theirs(&id) { self.ask_kept(Letter::Saw(id.clone()), "GET", &format!("/api/stories/{id}/viewers"), None); } }
            Do::Past => { if !self.net.on() { self.kept.past = self.house.stories.iter().filter(|s| s.by == self.house.rooms[0].id).cloned().rev().collect(); self.kept.end = true; } else { (self.kept.past, self.kept.end, self.kept.asking) = (vec![], false, false); self.more_past(); self.albums_of(0); } self.act(Act::Desk(account::Do::Open(Desk::Past))); }
            Do::Old(n) => { let ids: Vec<String> = self.kept.past.iter().map(|s| s.id.clone()).collect(); let all = self.kept.past.clone(); let t = self.tr("สตอรี่ที่ผ่านมา").to_string(); self.open_row(all, ids, n, t, None); }
            Do::Again => self.put_again(),
            Do::Keep(k) => { self.texts.remove("album"); self.albums_of(0); self.act(Act::Desk(account::Do::Open(Desk::Keep(k)))); }
            Do::Into(k, a) => if self.only_some_saw(k).is_some() { self.act(Act::Desk(account::Do::Open(Desk::Shown(k, a)))) } else { self.into_album(k, a) },
            Do::Fresh(k) => if self.text("album").trim().is_empty() { self.write_soon("album"); self.tell("ตั้งชื่ออัลบั้มก่อน"); } else if self.only_some_saw(k).is_some() { self.asks.push(Ask::Blur); self.act(Act::Desk(account::Do::Open(Desk::Shown(k, usize::MAX)))) } else { self.new_album(k) },
            Do::Yes(k, a) => { if a == usize::MAX { self.new_album(k) } else { self.into_album(k, a) } self.act(Act::Desk(account::Do::Back)); }
            Do::Album(i, a) => { let Some(al) = self.house.rooms.get(i).and_then(|r| r.albums.get(a)).cloned() else { return }; if al.stories.is_empty() { return self.kept_deed(Do::Named(a)); } let ids = al.stories.iter().map(|s| s.id.clone()).collect(); self.open_row(al.stories, ids, 0, al.title, Some((i, al.id))); }
            Do::Named(a) => { let Some(t) = self.house.rooms[0].albums.get(a).map(|a| a.title.clone()) else { return }; self.texts.insert("album", t); self.act(Act::Desk(account::Do::Open(Desk::Album(a)))); }
            Do::Call(a) => { let t = self.text("album").trim().to_string(); let was = self.house.rooms[0].albums.clone(); let Some(al) = self.house.rooms[0].albums.get_mut(a) else { return }; if t.is_empty() { return; } let id = al.id.clone(); let back = std::mem::take(&mut al.away); if al.title != t || back { al.title.clone_from(&t); self.web.rev += 1; self.ask_kept(Letter::Did(was), "PATCH", &format!("/api/highlights/{id}"), Some(json!({ "title": t }))); } self.act(Act::Desk(account::Do::Back)); self.asks.extend([Ask::Blur, Ask::Save]); }
            Do::Away(a) => { let was = self.house.rooms[0].albums.clone(); if a >= was.len() { return; } let id = self.house.rooms[0].albums.remove(a).id; self.web.rev += 1; self.ask_kept(Letter::Did(was), "DELETE", &format!("/api/highlights/{id}"), None); self.act(Act::Desk(account::Do::Back)); self.asks.extend([Ask::Blur, Ask::Save]); self.tell("ลบอัลบั้มแล้ว สตอรี่ข้างในยังอยู่ในของคุณ"); }
        }
    }
    /// Stories that stand in no row of today's are gone through as one, from number `n` on.
    fn open_row(&mut self, all: Vec<Story>, row: Vec<String>, n: usize, title: String, album: Option<(usize, String)>) {
        let Some(on) = row.get(n).cloned() else { return }; self.clear_told();
        for s in all { if !self.house.stories.iter().any(|o| o.id == s.id) { self.house.stories.push(Story { apart: true, crews: vec![], seen: true, ..s }); } } self.texts.remove("reply"); self.lift_up(Over::Story(Reel::row(row, n, on, title, album)));
    }
    /// The one that is open goes up again: in the window one is made in, with everything where it lay, to be changed or sent as it is.
    fn put_again(&mut self) {
        let Some(k) = self.showing() else { return }; let id = self.house.stories[k].id.clone(); let s = self.kept.past.iter().find(|s| s.id == id).cloned().unwrap_or_else(|| self.house.stories[k].clone()); let crews: Vec<String> = s.crews.iter().filter(|c| self.may_post(c)).cloned().collect(); let seen = Seen { friends: !s.apart || crews.is_empty(), all: false, crews };
        let h = Half { seen, ..self.story_half(&s) }; let m = Make { story: true, ..Make::default() }; let key = made::key_of(&m); let was = self.house.half.remove(&key).filter(|h| !h.empty()); self.over = None; self.make_from(m, h); self.no_keys(); if let Some(was) = was { let t = self.tr("อันที่ทำค้างไว้ถูกแทนที่").into(); self.undo(t, Back::Made(Gone::Half(key, was))); }
    }
    /// Albums are for whom your posts are (docs/api.md §8): friends only, or whoever comes by. As long as that is not known it is the wider one.
    fn albums_for_friends(&self) -> bool { self.net.on() && self.mine.posts == Some(true) }
    /// Who alone saw it when it went up, when that is fewer than will see it in an album, and it is in none yet.
    pub(super) fn only_some_saw(&self, k: usize) -> Option<String> {
        let id = &self.house.stories.get(k)?.id; if self.house.rooms[0].albums.iter().any(|a| !a.away && a.stories.iter().any(|s| s.id == *id)) { return None; }
        // (what is known of it is with all of yours: the one that is open stands apart, whoever it was for)
        let s = self.kept.past.iter().find(|s| s.id == *id).or(self.house.stories.get(k))?; if !s.apart && self.albums_for_friends() { return None; } let names: Vec<String> = s.crews.iter().map(|c| self.house.crews.iter().position(|k| k.id == *c).map_or(self.tr("แก๊งหนึ่ง").into(), |c| self.crew_name(c))).collect(); let names = names.join(", ");
        Some(match (s.apart, names.is_empty()) { (false, true) => self.tr("ตอนลงครั้งแรกมีแค่เพื่อนที่เห็น").into(), (false, false) => self.tr("ตอนลงครั้งแรกมีแค่เพื่อนกับคนใน {} ที่เห็น").replace("{}", &names), (true, false) => self.tr("ตอนลงครั้งแรกมีแค่คนใน {} ที่เห็น").replace("{}", &names), (true, true) => self.tr("ตอนลงครั้งแรกมีแค่บางคนที่เห็น").into() })
    }
    fn into_album(&mut self, k: usize, a: usize) {
        let Some(s) = self.house.stories.get(k).cloned() else { return }; let was = self.house.rooms[0].albums.clone(); let Some(al) = self.house.rooms[0].albums.get_mut(a) else { return }; let id = al.id.clone(); if id.is_empty() { return; }
        match al.stories.iter().position(|o| o.id == s.id) { Some(n) => { if al.stories.len() == 1 { return self.kept_deed(Do::Away(a)); } al.stories.remove(n); } None => { if al.cover.is_empty() { al.cover = cover_of(&s); } al.stories.push(s); al.away = false; } }
        let ids: Vec<String> = al.stories.iter().map(|s| s.id.clone()).collect(); self.web.rev += 1; self.asks.push(Ask::Save); self.ask_kept(Letter::Did(was), "PUT", &format!("/api/highlights/{id}/items"), Some(json!({ "storyIds": ids })));
    }
    fn new_album(&mut self, k: usize) {
        let t = self.text("album").trim().chars().take(NAME).collect::<String>(); if t.is_empty() { return; } let Some(s) = self.house.stories.get(k).cloned() else { return }; let was = self.house.rooms[0].albums.clone(); let id = s.id.clone();
        self.house.rooms[0].albums.push(Album { id: String::new(), title: t.clone(), cover: cover_of(&s), stories: vec![s], away: false }); self.texts.remove("album"); self.web.rev += 1; self.asks.extend([Ask::Blur, Ask::Save]); self.ask_kept(Letter::Did(was), "POST", "/api/highlights", Some(json!({ "title": t, "storyIds": [id] })));
    }

    // ---- the sheets
    /// Who has seen it, the last one first.
    pub(super) fn saw_sheet(&mut self, pen: &mut Pen, k: usize, all: [f32; 4]) {
        let Some(s) = self.house.stories.get(k).cloned() else { return self.act(Act::Shut) }; const ROW: f32 = 60.0; let c = self.tone(); let who = self.kept.saw.get(&s.id).cloned().or((!self.net.on() || !net::theirs(&s.id)).then(Vec::new)); let n = who.as_ref().map_or(0, Vec::len);
        // (for whom it is, and until when, while it is up)
        let up = self.now() - s.when < DAY; let left = (DAY - (self.now() - s.when)) / 3_600_000; let told = if up { self.then(&self.told_whom(!s.apart, &s.crews), &if left > 1 { self.tr("หายไปเองในอีก {} ชั่วโมง").replace("{}", &left.to_string()) } else { self.tr("อีกไม่นานก็หายไปเอง").into() }) } else { String::new() }; let look = Look { size: 13.5, lead: 1.4, max: 340.0f32.min(all[2] - 68.0), ..Look::default() }; let top = 64.0 + if up { pen.kit.ty.measure(&told, None, look).1 + 4.0 } else { 0.0 }; let [x, y, w, h] = self.sheet_of(pen, all, 400.0, top + (n.max(2) as f32 * ROW).min(520.0) + 14.0);
        let t = if n > 0 { self.tr("{} คนเห็นแล้ว").replace("{}", &n.to_string()) } else { self.tr("ใครเห็นแล้วบ้าง").to_string() }; self.top_of(pen, [x, y, w, h], &t); if up { pen.text(x + 24.0, y + 48.0, &told, None, look, c.soft, 1.0); } let body = [x, y + top, w, h - top - 8.0];
        let Some(who) = who else { return self.soon(pen, [x + 20.0, body[1], w - 40.0, ROW - 12.0], false) }; if n == 0 { pen.text(x + w / 2.0, body[1] + 34.0, self.tr("ยังไม่มีใครเปิดดู"), None, Look { size: 14.5, side: Side::Centre, max: w - 60.0, ..Look::default() }, c.soft, 1.0); return; }
        self.hot(pen, body, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, body[1], x + w, body[1] + body[3]]); let from = self.hits.len(); let slid = self.roll(Pane::Over, n as f32 * ROW - body[3]);
        for (n, (i, at)) in who.into_iter().enumerate() { let ry = body[1] - slid + n as f32 * ROW; if ry > body[1] + body[3] || ry + ROW < body[1] { continue; } let line = self.ago(at); self.stand(pen, To::One(i), [x + 12.0, ry, w - 24.0, ROW - 5.0], stand::Stands { line: &line, act: Some(Act::Card(i)), ..stand::Stands::default() }); } self.keep_in(from, body); pen.clip = clip;
    }
    /// All of yours there ever were; over them the albums that stand on your page.
    pub(super) fn past_sheet(&mut self, pen: &mut Pen, all: [f32; 4]) {
        let c = self.tone(); let [x, y, w, h] = self.sheet_of(pen, all, 620.0, 720.0); let t = self.tr("สตอรี่ที่ผ่านมา"); self.top_of(pen, [x, y, w, h], t); let body = [x, y + 62.0, w, h - 62.0]; let pad = 18.0; let gap = 8.0; let cols = ((w - pad * 2.0 + gap) / 128.0).floor().clamp(3.0, 5.0); let tw = ((w - pad * 2.0 - gap * (cols - 1.0)) / cols).floor(); let th = (tw * 16.0 / 9.0).round(); let row = th + 30.0;
        let albums = self.house.rooms[0].albums.clone(); let past = self.kept.past.clone(); let (aw, ah) = (84.0, 112.0); let head = if albums.is_empty() { 0.0 } else { 30.0 + ah + 48.0 }; let n = past.len() + if self.kept.asking && past.is_empty() { cols as usize } else { 0 }; let long = head + if head > 0.0 { 30.0 } else { 0.0 } + (n as f32 / cols).ceil() * row + 26.0;
        self.hot(pen, body, Act::Pane(Pane::Over)); let clip = held(pen, body); let from = self.hits.len(); let slid = self.roll(Pane::Over, long - body[3]); let mut at = body[1] + 10.0 - slid;
        if !albums.is_empty() {
            let t = self.tr("อัลบั้มบนหน้าคุณ"); self.label(pen, [x + pad, at + 2.0, w - pad * 2.0], t, 14.0, true, c.soft); let line = [x, at + 28.0, w, ah + 34.0]; self.hot(pen, line, Act::Pane(Pane::Hands(5))); let across = self.roll(Pane::Hands(5), albums.len() as f32 * (aw + 10.0) + pad * 2.0 - 10.0 - w);
            for (n, a) in albums.iter().enumerate() { let r = [x + pad + n as f32 * (aw + 10.0) - across, at + 30.0, aw, ah]; if r[0] > x + w || r[0] + aw < x { continue; } let op = pen.op; if a.away { pen.op *= 0.4; } self.cover(pen, a, r, 12.0); pen.op = op; self.glow(pen, r, 12.0); self.hot(pen, r, Act::Kept(Do::Album(0, n))); self.label(pen, [r[0] + 2.0, r[1] + ah + 6.0, aw - 22.0], &a.title, 13.0, true, c.ink); self.knob(pen, [r[0] + aw - 9.0, r[1] + ah + 15.0], icons::PENCIL, 14.0, c.soft, Act::Kept(Do::Named(n))); }
            at += head; let t = self.tr("ทั้งหมด"); self.label(pen, [x + pad, at + 2.0, w - pad * 2.0], t, 14.0, true, c.soft); at += 30.0;
        }
        for k in 0..n { let r = [x + pad + (k as f32 % cols) * (tw + gap), at + (k as f32 / cols).floor() * row, tw, th]; if r[1] > body[1] + body[3] || r[1] + row < body[1] { continue; } let Some(s) = past.get(k) else { self.soon(pen, r, false); continue }; self.tale_face(pen, s, r, 12.0, 0.42); self.glow(pen, r, 12.0); self.hot(pen, r, Act::Kept(Do::Old(k))); let t = self.ago(s.when); self.label(pen, [r[0] + 2.0, r[1] + th + 5.0, tw - 4.0], &t, 12.5, false, c.soft); }
        if past.is_empty() && !self.kept.asking { let t = self.tr("ยังไม่มี สตอรี่ที่ลงแล้วจะเก็บไว้ที่นี่ มีแค่คุณที่เห็น"); pen.text(x + w / 2.0, at + 60.0, t, None, Look { size: 14.5, side: Side::Centre, max: w - 80.0, ..Look::default() }, c.soft, 1.0); } if at + (n as f32 / cols).ceil() * row < body[1] + body[3] + 600.0 { self.more_past(); }
        self.keep_in(from, body); pen.clip = clip;
    }
    /// Which albums it is in.
    pub(super) fn keep_sheet(&mut self, pen: &mut Pen, k: usize, all: [f32; 4]) {
        let Some(s) = self.house.stories.get(k).cloned() else { return self.act(Act::Shut) }; const ROW: f32 = 60.0; let c = self.tone(); let albums = self.house.rooms[0].albums.clone(); let tall = albums.len() as f32 * ROW; let [x, y, w, h] = self.sheet_of(pen, all, 380.0, 64.0 + tall.min(360.0) + 74.0); let t = self.tr("ไว้ในอัลบั้ม"); self.top_of(pen, [x, y, w, h], t);
        let body = [x, y + 64.0, w, h - 64.0 - 70.0]; self.hot(pen, body, Act::Pane(Pane::Over)); let clip = held(pen, body); let from = self.hits.len(); let slid = self.roll(Pane::Over, tall - body[3]);
        for (n, a) in albums.iter().enumerate() { let r = [x + 12.0, body[1] + n as f32 * ROW - slid, w - 24.0, ROW - 4.0]; self.glow(pen, r, 12.0); self.cover(pen, a, [r[0] + 8.0, r[1] + 5.0, 36.0, 46.0], 8.0); self.label(pen, [r[0] + 58.0, r[1] + 10.0, r[2] - 110.0], &a.title, 15.0, true, c.ink); let t = self.tr("{} สตอรี่").replace("{}", &a.stories.len().to_string()); self.label(pen, [r[0] + 58.0, r[1] + 30.5, r[2] - 110.0], &t, 12.5, false, c.soft); if a.stories.iter().any(|o| o.id == s.id) { pen.icon([r[0] + r[2] - 24.0, r[1] + 28.0], icons::TICK, 24.0, c.ink, 1.0); } self.hot(pen, r, Act::Kept(Do::Into(k, n))); } self.keep_in(from, body); pen.clip = clip;
        let t = self.tr("สร้าง"); let bw = self.long(pen, t, 14.5, true) + 34.0; let r = [x + 20.0, y + h - 60.0, w - 48.0 - bw, 42.0]; pen.flat(r, c.lift, 21.0, 0, 0.0, None); let hint = self.tr("อัลบั้มใหม่ชื่อ"); self.slot(pen, Slot { id: "album", at: [r[0] + 16.0, r[1] + 9.0, r[2] - 32.0, 24.0], hit: r, hint, size: 15.0, lines: false, secret: false }); self.button(pen, [x + w - 20.0 - bw, r[1], bw, 42.0], t, true, true, Act::Kept(Do::Fresh(k)));
    }
    /// Before it stands where whoever comes by sees it: what it is, who will see it, who did.
    pub(super) fn shown_sheet(&mut self, pen: &mut Pen, k: usize, a: usize, all: [f32; 4]) {
        let (Some(s), Some(some)) = (self.house.stories.get(k).cloned(), self.only_some_saw(k)) else { return self.act(Act::Desk(account::Do::Back)) }; let c = self.tone(); let wide = 380.0f32.min(all[2] - 20.0); let (tx, tw) = (24.0 + 81.0 + 18.0, wide - 24.0 - 81.0 - 18.0 - 22.0);
        let big = Look { size: 18.0, bold: true, lead: 1.4, max: tw, ..Look::default() }; let small = Look { size: 15.0, lead: 1.42, max: tw, ..Look::default() }; let t = self.tr(if self.albums_for_friends() { "เพื่อนของคุณทุกคน\nจะเห็นสตอรี่นี้" } else { "ใครที่เปิดห้องคุณได้\nจะเห็นสตอรี่นี้" }); let th = pen.kit.ty.measure(t, None, big).1; let sh = pen.kit.ty.measure(&some, None, small).1; /* (no word alone in a line of its own) */ let mut even = |t: &str, l: Look, h: f32| { let mut l = l; while l.max > tw * 0.55 && pen.kit.ty.measure(t, None, Look { max: l.max - 10.0, ..l }).1 <= h { l.max -= 10.0; } l }; let (big, small) = (even(t, big, th), even(&some, small, sh)); let mid = (th + 8.0 + sh).max(144.0);
        let [x, y, w, h] = self.sheet_of(pen, all, 380.0, 66.0 + mid + 80.0); let title = self.tr("ใส่ในอัลบั้ม"); self.top_of(pen, [x, y, w, h], title); self.tale_face(pen, &s, [x + 24.0, y + 66.0, 81.0, 144.0], 10.0, 0.4);
        pen.text(x + tx, y + 66.0, t, None, big, c.ink, 1.0); pen.text(x + tx, y + 66.0 + th + 8.0, &some, None, small, c.soft, 1.0);
        let (yes, no) = (self.tr("ใส่เลย"), self.tr("ไม่ใส่")); let by = y + h - 62.0; let yw = self.long(pen, yes, 14.5, true) + 44.0; let nw = self.long(pen, no, 14.5, true) + 36.0; self.button(pen, [x + w - 20.0 - yw, by, yw, 44.0], yes, true, true, Act::Kept(Do::Yes(k, a))); self.button(pen, [x + w - 30.0 - yw - nw, by, nw, 44.0], no, false, true, Act::Desk(account::Do::Back));
    }
    /// One of your albums: its name, and away with it.
    pub(super) fn album_sheet(&mut self, pen: &mut Pen, a: usize, all: [f32; 4]) {
        if self.house.rooms[0].albums.get(a).is_none() { return self.act(Act::Shut); } let c = self.tone(); let away = self.house.rooms[0].albums[a].away; let [x, y, w, h] = self.sheet_of(pen, all, 360.0, if away { 224.0 } else { 186.0 }); let t = self.tr("อัลบั้ม"); self.top_of(pen, [x, y, w, h], t);
        if away { let t = self.tr("คุณซ่อนอัลบั้มนี้ไว้ กดบันทึกแล้วจะขึ้นหน้าคุณ"); self.label(pen, [x + 24.0, y + 184.0, w - 48.0], t, 13.5, false, c.soft); } let r = [x + 20.0, y + 66.0, w - 40.0, 44.0]; pen.flat(r, c.lift, 14.0, 0, 0.0, None); let hint = self.tr("ชื่ออัลบั้ม"); self.slot(pen, Slot { id: "album", at: [r[0] + 16.0, r[1] + 10.0, r[2] - 32.0, 24.0], hit: r, hint, size: 15.0, lines: false, secret: false });
        let t = self.tr("บันทึก"); let bw = self.long(pen, t, 14.5, true) + 34.0; self.button(pen, [x + w - 20.0 - bw, y + 126.0, bw, 42.0], t, true, true, Act::Kept(Do::Call(a))); let t = self.tr("ลบอัลบั้มนี้"); let red = chats::clear(chats::hex3(bar::RED), c.paper); let tw = self.label(pen, [x + 26.0, y + 136.0, w - bw - 60.0], t, 14.5, true, red); self.hot(pen, [x + 14.0, y + 124.0, tw + 24.0, 46.0], Act::Kept(Do::Away(a)));
    }
    /// The picture on its front; of one with nothing but words in it, those.
    fn cover(&mut self, pen: &mut Pen, a: &Album, r: [f32; 4], round: f32) { if !a.cover.is_empty() { let p = self.pic(&a.cover); pen.flat(r, self.tone().lift, round, 0, 0.0, None); pen.art(r, p, None, round, Fix::default(), None, None); } else if let Some(s) = a.stories.first() { self.tale_face(pen, s, r, round, 0.4); } else { pen.flat(r, self.tone().lift, round, 0, 0.0, None); } }

    // ---- on a page
    /// How many covers lie beside each other at the end of page `i`, how wide each is and how high, and the box round all of them: its left edge, its width, its height. None: there is nothing to show.
    fn albums_lie(&self, i: usize) -> Option<(usize, [f32; 2], [f32; 3])> {
        let r = self.house.rooms.get(i)?; let n = r.albums.iter().filter(|a| a.there()).count(); if n == 0 { return None; } let wide = self.w > 700.0; let (pad, gap) = if wide { (24.0, 18.0) } else { (14.0, 12.0) };
        // (it stands in the page, and not under the windows its year has beside it)
        let [l, room] = match self.laid(i) { Some((b, z)) if wide => { let ([l, r], free) = (b.middle(), b.between()); let [l, r] = [if free[0] > 0.0 { l.max(free[0] + 6.0) } else { l }, if free[1] < b.w { r.min(free[1] - 6.0) } else { r }]; let by = b.off(0, self.sight(i), 0.0, &[])[0] * z; [by + l * z, (r - l) * z] } Some((b, z)) => { let [l, r] = b.between(); let [l, r] = [(l * z + 6.0).max(12.0), (r * z - 6.0).min(self.w - 12.0)]; [l, r - l] } _ => [12.0, self.w - 24.0] }; let w = room.min(880.0);
        let cols = if w > 640.0 { 5 } else if w > 480.0 { 4 } else { 3 }; let cw = ((w - pad * 2.0 - gap * (cols - 1) as f32) / cols as f32).floor(); let ch = (cw * 1.32).round(); let w = if n < cols && wide { (pad * 2.0 + n as f32 * (cw + gap) - gap).max(380.0).min(w) } else { w }; Some((cols, [cw, ch], [(l + (room - w) / 2.0).round(), w, 62.0 + n.div_ceil(cols) as f32 * (ch + 40.0) + 6.0]))
    }
    /// How much of a page that takes, under everything else on it.
    pub(super) fn albums_high(&self, i: usize) -> f32 { self.albums_lie(i).map_or(0.0, |l| l.2[2] + 48.0 + self.bars_of(i)[1]) }
    /// The albums, on the page itself: on its cloth, in its frames and its letters, under what that year called them. `y`: where the page ends that its year made.
    pub(super) fn albums_on(&mut self, pen: &mut Pen, i: usize, y: f32) {
        let Some((cols, [cw, ch], [x, w, h])) = self.albums_lie(i) else { return }; let y = (y + 20.0).round(); if y > self.view()[1] || y + h < 0.0 { return; } let s = self.suit(i); let gap = if self.w > 700.0 { 18.0 } else { 12.0 }; let (called, turned) = s.year.albums(); let called = self.tr(called); let albums = self.house.rooms[i].albums.clone();
        // (a page is as it is, whatever the app about it is: a year with a night of its own has none here)
        let night = std::mem::replace(&mut self.dark, false); self.within(Some(&s), |a| {
            a.panel(pen, &s, [x, y, w, h]); a.hot(pen, [x, y, w, h], Act::Pane(Pane::Page)); let at = [x + 30.0, y + 18.0, w - 60.0]; let nw = a.rehearse(pen, |a, pen| a.lettered(pen, &s, called, at, 20.0)[0]).ceil(); a.tab(pen, &s, [x + 18.0, y + 13.0, nw + 24.0, 34.0]); a.lettered(pen, &s, called, at, 20.0);
            let c = a.tone(); let n = albums.iter().filter(|a| a.there()).count().min(cols); let row = n as f32 * (cw + gap) - gap; let left = if turned == 0.0 { x + (w - (cols as f32 * (cw + gap) - gap)).max(28.0) / 2.0 } else { x + (w - row) / 2.0 }; let left = left.min(x + (w - row) / 2.0).max(x + 14.0);
            for (n, (k, al)) in albums.iter().enumerate().filter(|a| a.1.there()).enumerate() {
                let r = [(left + (n % cols) as f32 * (cw + gap)).round(), y + 62.0 + (n / cols) as f32 * (ch + 40.0), cw, ch]; let (from, told) = (pen.items.len(), pen.told()); let see = pen.clip; let rot = if turned == 0.0 { 0.0 } else { turned.to_radians() * [1.0, -0.6, 0.45, -1.0, 0.7][n % 5] }; if rot != 0.0 { pen.clip = NOCLIP; }
                let q = a.frame_of(pen, &s, r); a.cover(pen, al, q, 0.0); if rot != 0.0 { pen.clip = see; let m = [r[0] + cw / 2.0, r[1] + ch / 2.0]; let t = warren_page::Way { s: 1.0, r: rot, t: [0.0; 2] }.at(m); let px = pen.kit.px; pen.carry(from, told, &warren_page::Way { s: 1.0, r: rot, t: [m[0] - t[0], m[1] - t[1]] }, false, px, see); }
                let look = Look { size: 14.0, side: Side::Centre, ..Look::default() }; let t = a.fit(pen, &al.title, look, cw); let face = a.cloth(&s).face; pen.text(r[0] + cw / 2.0, r[1] + ch + 8.0, &t, face, look, c.ink, 1.0); a.glow(pen, r, 0.0); a.hot(pen, [r[0] - 4.0, r[1] - 4.0, cw + 8.0, ch + 36.0], Act::Kept(Do::Album(i, k)));
            }
        }); self.dark = night;
    }
    /// A page without a year is one window high (room.rs): there they lie in a row along its foot, prints as those that are pinned above them. So much of the page is theirs.
    pub(super) fn albums_low(&self, i: usize) -> f32 { let any = self.albums_there(i) && self.house.rooms[i].albums.iter().any(Album::there); if !any { 0.0 } else if self.place == Place::Swipe { 138.0 * self.out.x.clamp(0.0, 1.0) } else { 138.0 } }
    pub(super) fn albums_along(&mut self, pen: &mut Pen, i: usize) {
        if self.albums_low(i) < 1.0 { return; } const W: f32 = 76.0; const H: f32 = 92.0; const GAP: f32 = 16.0; let c = self.clear(); let y = c.foot - 134.0; let all: Vec<(usize, Album)> = self.house.rooms[i].albums.iter().cloned().enumerate().filter(|a| a.1.there()).collect();
        let long = all.len() as f32 * (W + GAP) - GAP; let line = [0.0, y - 6.0, c.right, 138.0]; self.hot(pen, line, Act::Pane(Pane::Hands(6))); let slid = self.roll(Pane::Hands(6), long + 32.0 - c.right); let left = ((c.right - long) / 2.0).max(16.0); let was = pen.op; if self.place == Place::Swipe { pen.op = self.out.x.clamp(0.0, 1.0); }
        let look = Look { size: 13.5, side: Side::Centre, ..Look::default() }; for (n, (k, al)) in all.into_iter().enumerate() {
            let r = [(left + n as f32 * (W + GAP) - slid).round(), y, W, H]; if r[0] > c.right || r[0] + W < 0.0 { continue; } let m = [r[0] + W / 2.0, y + H / 2.0]; let still = if al.cover.is_empty() { al.stories.first().filter(|s| s.lays.is_empty()).and_then(|s| s.photo.clone()).map(|p| clip::place(&p).to_string()) } else { Some(al.cover.clone()) };
            match still { Some(p) => { let p = self.pic(&p); pen.print(m, [W / 2.0, H / 2.0], 0.0, p, crate::page::Stuff::Paper); } None => { pen.flat(r, [0.93, 0.92, 0.9, 1.0], 1.0, 0, 0.0, None); self.cover(pen, &al, [r[0] + 3.0, y + 3.0, W - 6.0, H - 13.0], 0.0); } }
            let t = self.fit(pen, &al.title, look, W + GAP - 4.0); pen.text(m[0], y + H + 9.0, &t, None, look, [1.0; 3], 1.0); self.glow(pen, r, 0.0); self.hot(pen, [r[0] - 6.0, y - 4.0, W + 12.0, H + 34.0], Act::Kept(Do::Album(i, k)));
        } pen.op = was;
    }
    /// Under one of yours that is not of today: what can be done with it.
    pub(super) fn under_old(&mut self, pen: &mut Pen, k: usize, [w, by]: [f32; 2]) {
        let was = self.skin.replace(crews::NIGHT); let all = [("ลงอีกครั้ง", true, Act::Kept(Do::Again)), ("ไว้ในอัลบั้ม", false, Act::Kept(Do::Keep(k)))]; let wide: Vec<f32> = all.iter().map(|(t, ..)| { let t = self.tr(t); self.long(pen, t, 14.5, true) + 36.0 }).collect();
        let mut at = ((w - wide.iter().sum::<f32>() - 10.0) / 2.0).round(); for ((t, main, act), bw) in all.into_iter().zip(wide) { let t = self.tr(t); self.button(pen, [at, by, bw, 42.0], t, main, true, act); at += bw + 10.0; } self.skin = was;
    }

    // ---- for whoever hears it
    pub(super) fn kept_said(&self, d: Do) -> Option<String> {
        let name = |i: usize, a: usize| self.house.rooms.get(i).and_then(|r| r.albums.get(a)).map(|a| a.title.clone()).unwrap_or_default();
        Some(match d { Do::Saw(_) => self.tr("ใครเห็นแล้วบ้าง").into(), Do::Past => self.tr("สตอรี่ที่ผ่านมา").into(), Do::Old(k) => { let s = self.kept.past.get(k)?; format!("{} {} {}", self.tr("สตอรี่"), self.ago(s.when), s.text) } Do::Again => self.tr("ลงอีกครั้ง").into(), Do::Keep(_) => self.tr("ไว้ในอัลบั้ม").into(), Do::Into(_, a) => name(0, a), Do::Fresh(_) => self.tr("สร้าง").into(), Do::Yes(..) => self.tr("ใส่เลย").into(), Do::Album(i, a) => format!("{} {}", self.tr("อัลบั้ม"), name(i, a)), Do::Named(a) => format!("{} {}", self.tr("แก้อัลบั้ม"), name(0, a)), Do::Call(_) => self.tr("บันทึก").into(), Do::Away(_) => self.tr("ลบอัลบั้มนี้").into() })
    }
    pub(super) fn kept_on(&self, d: Do) -> bool { match d { Do::Into(k, a) => self.house.stories.get(k).is_some_and(|s| self.house.rooms[0].albums.get(a).is_some_and(|a| a.stories.iter().any(|o| o.id == s.id))), _ => false } }
    /// How many saw it, at the right end of the row their name is in, `r` = where there is room: with a few faces and in words, or as much of that as fits. Pressed it says who.
    pub(super) fn eyes_on(&mut self, pen: &mut Pen, k: usize, [x, cy, room]: [f32; 3]) {
        let Some((id, n)) = self.house.stories.get(k).map(|s| (s.id.clone(), s.eyes)) else { return }; let who = self.some_who_saw(&id); let said = if n == 0 { self.tr("ยังไม่มีใครเห็น").to_string() } else { self.tr("{} คนเห็นแล้ว").replace("{}", &n.to_string()) }; let few = if n == 0 { "0".to_string() } else { n.to_string() };
        let faces = |k: usize| if k > 0 { k as f32 * 16.0 + 22.0 } else { 34.0 }; let ways = [(who.len(), &said), (0, &said), (who.len(), &few), (0, &few)]; let long: Vec<f32> = ways.iter().map(|(k, t)| (faces(*k) + self.long(pen, t, 14.0, true) + 16.0).ceil()).collect(); let Some(at) = long.iter().position(|w| *w <= room).or((room > 40.0).then_some(3)) else { return }; let (shown, t) = ways[at]; let w = long[at];
        let r = [x + room - w, cy - 19.0, w, 38.0]; let fill = [0.13, 0.13, 0.14, 1.0]; pen.flat(r, fill, 19.0, 0, 0.0, None); self.glow(pen, r, 19.0); if shown == 0 { pen.icon([r[0] + 21.0, cy], icons::EYE, 18.0, [1.0; 3], 0.9); } for (n, i) in who.iter().take(shown).enumerate() { let l = r[0] + 7.0 + n as f32 * 16.0; pen.flat([l - 2.0, cy - 14.0, 28.0, 28.0], fill, 14.0, 0, 0.0, None); self.portrait(pen, *i, [l, cy - 12.0], 24.0, Some(fill)); }
        let l = r[0] + faces(shown); self.label(pen, [l, cy - 10.0, r[0] + w - l - 8.0], t, 14.0, true, [1.0; 3]); self.hot(pen, [r[0] - 2.0, cy - 23.0, w + 4.0, 46.0], Act::Kept(Do::Saw(k)));
    }
    /// What stands under the count of those who saw it: a few of their faces.
    pub(super) fn some_who_saw(&self, id: &str) -> Vec<usize> { self.kept.saw.get(id).map_or(vec![], |v| v.iter().take(3).map(|k| k.0).collect()) }
    /// The one that is looked at is yours: who saw it is asked for once.
    pub(super) fn who_saw(&mut self, id: &str) { if self.net.on() && net::theirs(id) && self.kept.looked.insert(id.into()) { self.ask_kept(Letter::Saw(id.into()), "GET", &format!("/api/stories/{id}/viewers"), None); } }
    pub(super) fn album_open(&self) -> Option<(usize, String)> { self.in_story().and_then(|r| r.album.clone()) }
    /// In whose menu it can be put into an album, and taken up again: yours that got there.
    pub(super) fn can_keep(&self, a: About) -> Option<usize> { if let About::Story(k) = a && self.house.stories.get(k).is_some_and(|s| s.by == self.house.rooms[0].id && (net::theirs(&s.id) || !self.net.on())) { Some(k) } else { None } }
}
fn cover_of(s: &Story) -> String { s.photo.as_deref().map(clip::place).unwrap_or("").to_string() }
