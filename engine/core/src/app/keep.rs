//! Your page on its way to the server. Every press is one deed: seen at once, sent in the order it was done, each with a name of
//! its own so that sending it again changes nothing twice (docs/api.md, "The page document"). A server that knows no pages gets
//! the whole page the way it went before (`PATCH /api/me/profile`). If the page was changed somewhere else meanwhile, the server
//! says so with the page as it is there, and what was done here is done to that.
use super::{dress::Dress, net::Want, *};
use serde_json::{Value, json};
use std::{collections::VecDeque, hash::{BuildHasher, Hash, Hasher}};
use warren_page::{Op, Page};

/// What was asked of the server.
#[derive(Clone, Debug)]
pub(super) enum Sent { /// the first deed that is owed
    Deed, /// the page as a server without pages takes it
    Before, /// how the page is there
    Read, /// how it was some versions ago
    Older, /// a photo or a song of this machine, by its name here
    Photo(String), Song(String) }
#[derive(Clone, Debug, PartialEq)]
enum Do { Edit(Vec<Op>), /// the page as it is, in place of the one there
    Put, Undo, Redo }
/// `sent`: word for word what went to the server and was not answered. It goes again just like that. `side`: which of their pages it was done to
/// (app/sides.rs), whatever is worn by the time it gets there; `page`: that page, when all of it is to be put there and another is worn by now.
#[derive(Clone, Debug)]
struct Deed { what: Do, id: String, sent: Option<Value>, side: String, page: Option<Value> }
impl Deed {
    fn json(&self) -> Value { let mut v = json!({ "do": match self.what { Do::Edit(_) => "edit", Do::Put => "put", Do::Undo => "undo", Do::Redo => "redo" }, "id": self.id }); if let Do::Edit(ops) = &self.what { v["ops"] = ops.iter().map(Op::json).collect(); } if let Some(s) = &self.sent { v["sent"] = s.clone(); } if !self.side.is_empty() { v["side"] = json!(self.side); } if let Some(p) = &self.page { v["page"] = p.clone(); } v }
    fn read(v: &Value) -> Option<Deed> { Some(Deed { what: match v["do"].as_str()? { "edit" => Do::Edit(v["ops"].as_array()?.iter().filter_map(|o| Op::read(o).ok()).collect()), "put" => Do::Put, "undo" => Do::Undo, "redo" => Do::Redo, _ => return None }, id: v["id"].as_str()?.into(), sent: v.get("sent").cloned(), side: v["side"].as_str().unwrap_or("").into(), page: v.get("page").cloned() }) }
}
#[derive(Default)]
pub(super) struct Keep { owed: VecDeque<Deed>, /// what was owed when the app was closed was taken up again
    read: bool, /// one at a time
    on_its_way: bool, /// the page's number on the server, and the newest one we heard of
    rev: Option<i64>, heard: i64, /// steps back and forth the server has
    undo: i64, redo: i64, /// a server without pages
    old: bool, /// one of their pages that was made here is on its way there (app/sides.rs)
    making: Option<String>, /// not before this, on the app's clock
    at: f32, told: bool, count: u32 }
/// How long a server without pages waits for hands to be still, and how much can be owed before it goes as one.
const STILL: f32 = 0.7;
const MANY: usize = 40;
/// How many operations one step may be made of (docs/api.md §4: 200).
const AT_ONCE: usize = 190;

/// A page as the server has it: pictures by their plain address.
fn outward(p: &Page) -> Value { let mut v = serde_json::to_value(p).unwrap_or(Value::Null); bare(&mut v); if let Some(o) = v.as_object_mut() { o.remove("starter"); } v }
fn bare(v: &mut Value) { match v { Value::String(t) if t.starts_with("/media/") => { let n = t.find(['?', '#']).unwrap_or(t.len()); t.truncate(n); } Value::Array(l) => l.iter_mut().for_each(bare), Value::Object(m) => m.values_mut().for_each(bare), _ => {} } }
/// The same to look at? How many names were given does not count.
pub(super) fn alike(a: &Page, b: &Page) -> bool { let f = |p: &Page| { let mut v = outward(p); if let Some(o) = v.as_object_mut() { o.remove("named"); o.remove("v"); } v }; f(a) == f(b) }
/// A page from the server: pictures no larger than they are shown.
pub(super) fn inward(v: &Value) -> Option<Page> { if !v.is_object() { return None; } let mut p = Page::read(v, false).0; if p.id.is_empty() { return None; } for u in p.photos.values_mut().chain(p.things.iter_mut().map(|t| &mut t.photo)) { *u = net::media(u, 960, None); } p.ground = net::media(&p.ground, 1920, None); Some(p) }
fn renamed(v: &mut Value, key: &str, url: &str) { match v { Value::String(t) if t == key => *t = url.into(), Value::Array(l) => l.iter_mut().for_each(|v| renamed(v, key, url)), Value::Object(m) => m.values_mut().for_each(|v| renamed(v, key, url)), _ => {} } }
fn photos(p: &Page) -> impl Iterator<Item = &String> { p.photos.values().chain([&p.ground]).chain(p.things.iter().map(|t| &t.photo)).chain(p.song.iter().flat_map(|s| [&s.cover, &s.url])) }

impl Keep {
    pub fn rev(&self) -> Option<i64> { self.rev }
    /// Nothing is owed and nothing is on its way.
    pub fn calm(&self) -> bool { self.owed.is_empty() && !self.on_its_way }
    pub fn unknown(&self) -> bool { self.rev.is_none() && !self.on_its_way && !self.old }
}
impl App {
    /// Do steps back and forth live on the server? Else they are this app's own.
    fn steps_there(&self) -> bool { self.net.on() && !self.web.keep.old }
    /// Is the page here the one the server has, as far as anybody knows?
    pub(super) fn sure_of_page(&self) -> bool { !self.steps_there() || self.web.keep.rev.is_some() }
    pub(super) fn can_undo(&self) -> bool { let d = &self.web.dress; !d.first_step() || d.tries() && self.steps_there() && self.web.keep.calm() && self.web.keep.undo > d.older() }
    pub(super) fn can_redo(&self) -> bool { !self.web.dress.last_step() }
    pub(super) fn ask_older(&mut self, n: i64) { self.call(Want::Page(Sent::Older), "GET", &format!("/api/me/page?back={n}"), None); }
    fn owe(&mut self, what: Do) {
        // (a page the server does not have yet goes there whole, with this done to it: unless it is on its way already)
        if !self.net.on() { return; } let side = self.side_on().to_string(); if self.house.sides.all.iter().any(|s| s.new && s.id == side) && self.web.keep.making.as_ref() != Some(&side) { return; } let mut h = std::hash::RandomState::new().build_hasher(); let now = self.now(); let k = &mut self.web.keep; k.count += 1; (now, k.count, self.time.to_bits(), self.house.rooms[0].id.as_str()).hash(&mut h); let a = h.finish(); (a, k.count).hash(&mut h); let id = format!("{a:016x}{:016x}", h.finish());
        let last = side.clone(); k.owed.push_back(Deed { what, id, sent: None, side, page: None }); self.asks.push(Ask::Save);
        if k.old { k.at = k.at.max(self.time + STILL); }
        // days without a line: it goes as one step, not as a hundred
        if k.owed.len() > MANY && k.owed.iter().skip(1).all(|d| d.sent.is_none() && d.side == last && matches!(d.what, Do::Edit(_))) { let from = usize::from(k.owed[0].sent.is_some() || k.on_its_way); let mut all = vec![]; while k.owed.len() > from { if let Some(Deed { what: Do::Edit(o), .. }) = k.owed.remove(from) { all.extend(o); } } k.owed.push_back(Deed { what: Do::Edit(all), id: format!("{:016x}{a:016x}", h.finish()), sent: None, side: last, page: None }); }
    }
    /// One step: what was done between taking the page in hand and "เสร็จ".
    pub(super) fn keep_ops(&mut self, ops: Vec<Op>) {
        // more than the server takes in one go: then it is the page, and still one step
        if ops.len() > AT_ONCE { self.keep_whole(); } else { self.owe(Do::Edit(ops)); }
    }
    pub(super) fn keep_whole(&mut self) { if !self.net.on() { return; } let side = self.side_on().to_string(); let k = &mut self.web.keep; let first = usize::from(k.on_its_way || k.owed.front().is_some_and(|d| d.sent.is_some())); let mut n = 0; k.owed.retain(|d| { n += 1; n <= first || d.side != side }); self.owe(Do::Put); }
    /// What went there last goes back to what was before it. (What is still here does not go at all.)
    pub(super) fn keep_back(&mut self) { let side = self.side_on().to_string(); let k = &mut self.web.keep; if k.owed.back().is_some_and(|d| d.sent.is_none() && d.side == side && !matches!(d.what, Do::Undo | Do::Redo)) { k.owed.pop_back(); self.asks.push(Ask::Save); } else if self.steps_there() { self.owe(Do::Undo); self.keep_now(); } else { self.keep_whole(); } }
    /// Sends what your page looks like, now.
    pub(super) fn net_dressed(&mut self) { if !self.net.on() { return; } self.keep_whole(); self.keep_now(); }
    /// Hands are done: what is left to send goes now.
    pub(super) fn keep_now(&mut self) { self.web.keep.at = self.time; self.keep_on(); }
    /// For keeping with the house, so that closing the app on a train loses nothing.
    pub(super) fn owed(&self) -> Option<crate::data::Owed> { let k = &self.web.keep; if !k.read { return self.house.owed.clone(); } let deeds: Vec<Value> = k.owed.iter().map(Deed::json).collect(); (!deeds.is_empty()).then_some(crate::data::Owed { deeds, rev: k.rev }) }
    fn take_up(&mut self) { if std::mem::replace(&mut self.web.keep.read, true) { return; } let Some(o) = self.house.owed.take() else { return }; let on = self.side_on().to_string(); let k = &mut self.web.keep; for mut d in o.deeds.iter().rev().filter_map(Deed::read) { if d.side.is_empty() { d.side = on.clone(); } k.owed.push_front(d); } k.rev = k.rev.or(o.rev); }
    pub(super) fn keep_on(&mut self) {
        if !self.net.on() { return; } self.take_up(); let k = &self.web.keep; if k.on_its_way || self.time < k.at { return; } if let Some(n) = self.side_to_make() { return self.make_there(n); } let Some(side) = k.owed.front().map(|d| d.side.clone()) else { return }; let here = side == self.side_on(); let Some(e) = self.side_page(&side) else { if !here { self.web.keep.owed.pop_front(); } return };
        if here && self.web.dress.waits() || (k.old && self.web.dress.busy()) { return; } // (words nobody has written yet are shown to nobody)
        if k.rev.is_none() && !k.old { return self.page_now(); }
        // photos first, so that the page never names one that nobody else can see
        let k = &mut self.web.keep; if k.owed[0].sent.is_none() || k.old {
            let mine = match &k.owed[0].what { Do::Edit(ops) if !k.old => ops.iter().find_map(|o| match o { Op::Hang { photo: Some(p), .. } | Op::Ground { photo: Some(p) } if p.starts_with("my-") => Some(p.clone()), Op::Song { song: Some(s) } if s.url.starts_with("my-") => Some(s.url.clone()), Op::Add { thing: m } | Op::Change { to: m, .. } => m.get("photo").and_then(Value::as_str).filter(|p| p.starts_with("my-")).map(String::from), _ => None }), Do::Undo | Do::Redo if !k.old => None, _ => photos(&e).find(|p| p.starts_with("my-")).cloned() };
            if let Some(key) = mine { k.on_its_way = true; let song = e.song.as_ref().is_some_and(|s| s.url == key) || self.web.keep.owed.iter().any(|d| matches!(&d.what, Do::Edit(o) if o.iter().any(|o| matches!(o, Op::Song { song: Some(s) } if s.url == key)))); return if song { self.put_up(Want::Page(Sent::Song(key.clone())), "song", &key) } else { self.put_up(Want::Page(Sent::Photo(key.clone())), "bg", &key) }; }
        }
        let page = if let Some(p) = &k.owed[0].page { p.clone() } else if e.id.is_empty() { Value::Null } else { outward(&e) }; k.on_its_way = true; let several = self.several(); let k = &mut self.web.keep;
        if k.old { return self.call(Want::Page(Sent::Before), "PATCH", "/api/me/profile", Some(json!({ "theme": { "era": page } }))); }
        let d = &mut k.owed[0]; let (how, path) = match d.what { Do::Edit(_) => ("POST", "/api/me/page/edit"), Do::Put => ("PUT", "/api/me/page"), Do::Undo => ("POST", "/api/me/page/undo"), Do::Redo => ("POST", "/api/me/page/redo") };
        let (what, id, rev, side) = (&d.what, &d.id, k.rev, &d.side); let body = d.sent.get_or_insert_with(|| { let mut v = json!({ "base": rev, "id": id }); if several { v["side"] = json!(side); } match what { Do::Edit(ops) => { v["ops"] = ops.iter().map(Op::json).collect(); bare(&mut v["ops"]); } Do::Put => v["page"] = page, _ => {} } v }).clone(); self.call(Want::Page(Sent::Deed), how, path, Some(body));
    }
    /// Your page was saved by somebody else: another machine of yours, or your AI. While something of ours is on its way, its answer comes first.
    pub(super) fn page_moved(&mut self, rev: i64) { let k = &mut self.web.keep; k.heard = k.heard.max(rev); if k.rev.is_none_or(|r| r < rev) && k.owed.is_empty() { self.page_now(); } }
    /// How the page is there now, and how many steps back there are.
    pub(super) fn page_now(&mut self) { let k = &mut self.web.keep; if k.on_its_way || k.old || !self.net.on() { return; } k.on_its_way = true; self.call(Want::Page(Sent::Read), "GET", "/api/me/page", None); }
    pub(super) fn page_answer(&mut self, sent: Sent, status: u32, v: &Value) {
        let ok = (200..300).contains(&status); let k = &mut self.web.keep; let way = std::mem::replace(&mut k.on_its_way, false); let rev = v["rev"].as_i64(); let side = match sent { Sent::Deed => k.owed.front().map(|d| d.side.clone()), Sent::Read => v["side"].as_str().map(String::from), _ => None }.unwrap_or_else(|| self.side_on().to_string()); let here = side == self.side_on(); let k = &mut self.web.keep; if here && (ok || status == 409) && !matches!(sent, Sent::Older) { if let Some(n) = v["undo"].as_i64() { k.undo = n; } k.redo = v["redo"].as_i64().unwrap_or(0); } const LATER: &str = "บันทึกไว้ในเครื่องนี้ก่อน ยังส่งขึ้นไม่ได้";
        match sent {
            Sent::Photo(key) => if ok { let url = net::media(v["upload"]["url"].as_str().unwrap_or(""), 960, None); self.known_as(&key, &url); } else if matches!(status, 0 | 408 | 429 | 500..) { self.not_kept(LATER, 12.0); } else { self.not_kept("ใส่รูปในห้องไม่ได้ ลองอีกครั้ง", 20.0); },
            Sent::Song(key) => if ok { let url = v["upload"]["url"].as_str().unwrap_or("").to_string(); self.known_as(&key, &url); if self.tune.url == key { self.tune.url = url; } } else if matches!(status, 0 | 408 | 429 | 500..) { self.not_kept(LATER, 12.0); } else { self.song_refused(&key); },
            Sent::Before => if ok { k.told = false; k.owed.clear(); } else { self.not_kept(LATER, 30.0); },
            // (another one is worn there: the clock was quicker, or what was pressed here has not got there yet)
            Sent::Read if ok && !here => { k.rev = rev; let page = inward(&v["page"]).unwrap_or_default(); self.rests_as(&side, Some(page)); self.ask_sides(); }
            Sent::Read if ok => { let (new, first) = (k.rev.is_some_and(|r| Some(r) != rev), k.rev.is_none()); k.rev = rev; let came = v["unreadable"] != true && self.taken_in(&v["page"]); if came && (new || first) { self.card_later(); } if came && new && v["made"]["who"] == "ai" { self.tell("AI ของคุณแต่งห้องให้แล้ว"); } self.hand_back(); }
            Sent::Older => { k.on_its_way = way; if ok { self.older_came(inward(&v["page"])); } else { self.older_stays(); } return; }
            Sent::Read => if matches!(status, 404 | 405) { self.old_server(); } else { k.at = self.time + 8.0; },
            Sent::Deed => { if (200..300).contains(&status) { self.card_later(); } let k = &mut self.web.keep; let done = k.owed.front().cloned();
                // it was refused, and taken back meanwhile: then both are done with
                if matches!(status, 400..=499) && !matches!(status, 404 | 405 | 408 | 409 | 429) && k.owed.get(1).is_some_and(|d| matches!(d.what, Do::Undo)) { k.owed.drain(..2); k.rev = None; return self.page_now(); }
                match status {
                404 if v["error"]["code"] == "no_side" => { k.owed.retain(|d| d.side != side); self.ask_sides(); }
                200..=299 => { (k.rev, k.told) = (rev, false); k.owed.pop_front(); if let Some(Deed { what: Do::Edit(ops), .. }) = done {
                        // somebody else had given a new thing the same name first
                        let names: Vec<(String, String)> = v["done"].as_array().into_iter().flatten().filter_map(|d| { let Op::Add { thing } = ops.get(d["op"].as_u64()? as usize)? else { return None }; Some((thing.get("id")?.as_str()?.to_string(), d["thing"].as_str()?.to_string())) }).filter(|n| n.0 != n.1).collect(); for (a, b) in names { self.now_called(0, &a, &b); }
                        if v["wrong"].as_array().is_some_and(|w| w.iter().any(|w| w["how"].as_str().is_none_or(|h| h == "refused"))) { self.tell("มีบางอย่างที่เอาขึ้นห้องไม่ได้"); }
                    } self.taken_for(&side, &v["page"]); }
                // the page is another one by now: what was done here is done to that. A step back was meant for the one before, so it is asked again by whoever sees it
                409 if rev.is_some() => { k.rev = rev; match done.map(|d| d.what) { Some(Do::Undo | Do::Redo) => { k.owed.pop_front(); self.tell("ห้องเพิ่งเปลี่ยนจากอีกที่หนึ่ง ลองอีกครั้ง"); } _ => self.anew_id() } self.taken_for(&side, &v["page"]); }
                404 | 405 => self.old_server(),
                0 | 408 | 429 | 500.. => self.not_kept(LATER, 12.0),
                // what is there cannot be read: the page here takes its place
                409 if here && matches!(done, Some(Deed { what: Do::Edit(_), .. })) => self.keep_whole_now(),
                // of many things one is refused: each goes by itself, so that only that one stays behind
                400..=499 if matches!(&done, Some(Deed { what: Do::Edit(o), .. }) if o.len() > 1) => { k.owed.pop_front(); let Some(Deed { what: Do::Edit(ops), id, side, .. }) = done else { return }; for (n, o) in ops.into_iter().enumerate().rev() { k.owed.push_front(Deed { what: Do::Edit(vec![o]), id: format!("{:.40}-{n}", id), sent: None, side: side.clone(), page: None }); } }
                // what may not be written: it goes back to whoever wrote it, with the reason
                _ if let Some(why) = desk::refusal(v) => { k.owed.pop_front(); k.rev = None; if here && let Some(Deed { what: Do::Edit(mut ops), .. }) = done && let Some(op) = ops.pop() { self.sent_back(op, why); } self.tell(why); self.page_now(); }
                _ => { k.owed.pop_front(); k.rev = None; self.tell("มีบางอย่างที่เอาขึ้นห้องไม่ได้"); self.page_now(); }
            } }
        }
        self.asks.push(Ask::Save); let k = &self.web.keep; if k.rev.is_some_and(|r| r < k.heard) && k.owed.is_empty() { self.web.keep.heard = 0; self.page_now(); } else { self.keep_on(); }
    }
    fn old_server(&mut self) { let k = &mut self.web.keep; k.old = true; if !k.owed.is_empty() { for d in &mut k.owed { d.sent = None; } k.at = self.time; } }
    /// The first deed goes to another page than it was made for, so it is another request.
    fn anew_id(&mut self) { let k = &mut self.web.keep; if let Some(d) = k.owed.front_mut() { d.sent = None; k.count += 1; let mut h = std::hash::RandomState::new().build_hasher(); (d.id.as_str(), k.count).hash(&mut h); d.id = format!("{:016x}{}", h.finish(), &d.id[..16.min(d.id.len())]); } }
    fn keep_whole_now(&mut self) { let on = self.side_on().to_string(); self.web.keep.owed.retain(|d| d.side != on); self.keep_whole(); }
    // ---- more than one page (app/sides.rs)
    /// Another one is worn from now on: what is owed to this one, whole, is this one as it is now. How many steps back the other has is not known yet.
    pub(super) fn keep_apart(&mut self, side: &str) { let page = self.side_page(side).map_or(Value::Null, |p| if p.id.is_empty() { Value::Null } else { outward(&p) }); let k = &mut self.web.keep; for d in k.owed.iter_mut().filter(|d| d.side == side && d.what == Do::Put && d.page.is_none()) { d.page = Some(page.clone()); } (k.undo, k.redo) = (0, 0); }
    /// One that was made here goes there, its photos first.
    fn make_there(&mut self, n: usize) {
        let id = self.house.sides.all[n].id.clone(); let page = self.side_page(&id).unwrap_or_default(); if let Some(key) = photos(&page).find(|p| p.starts_with("my-")).cloned() { self.web.keep.on_its_way = true; return if page.song.as_ref().is_some_and(|s| s.url == key) { self.put_up(Want::Page(Sent::Song(key.clone())), "song", &key) } else { self.put_up(Want::Page(Sent::Photo(key.clone())), "bg", &key) }; }
        let k = &mut self.web.keep; (k.on_its_way, k.making) = (true, Some(id.clone())); let page = if page.id.is_empty() { Value::Null } else { outward(&page) }; let b = self.side_as_told(n, page); self.call(Want::Sides(sides::Sent::Made(id)), "POST", "/api/me/sides", Some(b));
    }
    /// It is there, or it could not be made: then nothing is owed to it. `again`: it is tried once more, with all that was done to it meanwhile.
    pub(super) fn side_went(&mut self, id: &str, made: bool, again: bool) { let now = self.time; let k = &mut self.web.keep; (k.on_its_way, k.making) = (false, None); if !made { k.owed.retain(|d| d.side != id); if again { k.at = now + 8.0; } } }
    /// It is let go: nothing that was done to it has to get there any more.
    pub(super) fn no_more(&mut self, id: &str) { let k = &mut self.web.keep; let first = usize::from(k.on_its_way); let mut n = 0; k.owed.retain(|d| { n += 1; n <= first || d.side != id }); }
    /// This page, with what is still owed to it done to it. None: it is put there whole, or a step back is on its way: then what is here counts.
    pub(super) fn with_owed(&self, side: &str, mut p: Page) -> Option<Page> { for d in self.web.keep.owed.iter().filter(|d| d.side == side) { let Do::Edit(ops) = &d.what else { return None }; p = warren_page::edit_at_home(&p, ops).doc; } Some(p) }
    fn taken_for(&mut self, side: &str, page: &Value) -> bool { if side == self.side_on() { return self.taken_in(page); } if let Some(p) = self.with_owed(side, inward(page).unwrap_or_default()) { self.rests_as(side, Some(p)); } false }
    /// The page that is worn here as it is there, together with all the others. `steps`: how many there are back and forth, when that is the one that is worn there.
    pub(super) fn page_known(&mut self, rev: i64, steps: Option<&Value>, page: &Value) { let k = &mut self.web.keep; if !k.calm() || k.old { k.heard = k.heard.max(rev); return; } k.rev = Some(rev); if let Some(v) = steps { (k.undo, k.redo) = (v["undo"].as_i64().unwrap_or(0), v["redo"].as_i64().unwrap_or(0)); } self.taken_in(page); }
    /// Your page as a profile from the server has it. What was done here and is not sent yet comes first.
    pub(super) fn page_from_afar(&mut self, p: &Value) {
        self.take_up(); let k = &self.web.keep; if k.on_its_way || !k.owed.is_empty() { return; } if inward(p).is_some() { self.taken_in(p); return; }
        // nothing is saved there, as far as this answer knows: what everybody sees is what somebody has who never chose, and so do they
        if self.worn(0).is_some() || self.web.dress.tries() { self.page_now(); }
    }
    /// The page as the server has it, with what is owed done to it. None saved there: then there is none here. True when it is another one than before.
    fn taken_in(&mut self, page: &Value) -> bool {
        let Some(mut p) = inward(page).or_else(|| (page.is_null() && !self.net.brought).then(Page::default)) else { return false }; let on = self.side_on().to_string(); if self.web.keep.owed.iter().any(|d| d.side == on && !matches!(d.what, Do::Edit(_))) { return false; }
        for n in 0..self.web.keep.owed.len() {
            if self.web.keep.owed[n].side != on { continue; } let Do::Edit(ops) = self.web.keep.owed[n].what.clone() else { continue }; let e = warren_page::edit_at_home(&p, &ops); p = e.doc;
            for d in &e.done { if let (Op::Add { thing }, Some(new)) = (&ops[d.op], &d.thing) && let Some(old) = thing.get("id").and_then(Value::as_str) && old != new { self.now_called(n, old, new); } }
        }
        let was = self.others_see().cloned().or(self.house.rooms[0].era.clone()).unwrap_or_default(); let other = !alike(&p, &was); if other { if matches!(self.undoes(), Some(rest::Back::Page(_))) { self.back = None; /* (that was meant for another page) */ } self.page_came(p); } else if let Some(e) = &mut self.house.rooms[0].era && !self.web.dress.busy() && !self.web.dress.tries() { (e.named, e.v) = (p.named, p.v); } other
    }
    /// What was called `a` is called `b`, from the deed number `n` on, and in the hand.
    fn now_called(&mut self, n: usize, a: &str, b: &str) { for d in self.web.keep.owed.iter_mut().skip(n).filter(|d| d.sent.is_none()) { if let Do::Edit(ops) = &mut d.what { for o in ops { o.rename(a, b); } } } self.web.dress.now_called(a, b); if self.web.edit.as_deref() == Some(&format!("t:{a}")) { self.web.edit = Some(format!("t:{b}")); } }
    /// It is said once, and tried again by itself.
    fn not_kept(&mut self, t: &'static str, wait: f32) { self.web.keep.at = self.time + wait; if !std::mem::replace(&mut self.web.keep.told, true) { self.tell(t); } }
    /// A photo of this machine has an address now, wherever it hangs.
    fn known_as(&mut self, key: &str, url: &str) {
        let swap = |p: &mut Page| for u in p.photos.values_mut().chain(p.things.iter_mut().map(|t| &mut t.photo)).chain(p.song.iter_mut().flat_map(|s| [&mut s.cover, &mut s.url])).chain([&mut p.ground]) { if u == key { *u = url.into(); } }; if let Some(e) = &mut self.house.rooms[0].era { swap(e); } for e in self.house.sides.all.iter_mut().filter_map(|s| s.era.as_mut()) { swap(e); } for p in self.web.keep.owed.iter_mut().filter_map(|d| d.page.as_mut()) { renamed(p, key, url); } self.web.dress.each(swap);
        for o in self.web.keep.owed.iter_mut().filter_map(|d| if let Do::Edit(o) = &mut d.what { Some(o) } else { None }).chain(self.web.dress.steps()).flatten() { match o { Op::Hang { photo: Some(p), .. } | Op::Ground { photo: Some(p) } if p == key => *p = url.into(), Op::Song { song: Some(s) } if s.url == key => s.url = url.into(), Op::Add { thing: m } | Op::Change { to: m, .. } if m.get("photo").and_then(Value::as_str) == Some(key) => { m.insert("photo".into(), url.into()); } _ => {} } } self.web.rev += 1;
    }

    /// The server does not take this file as a song: the page is without one, so that everything else can go.
    fn song_refused(&mut self, key: &str) { for d in &mut self.web.keep.owed { if let Do::Edit(o) = &mut d.what { o.retain(|o| !matches!(o, Op::Song { song: Some(s) } if s.url == key)); } } self.web.keep.owed.retain(|d| !matches!(&d.what, Do::Edit(o) if o.is_empty())); for e in self.house.rooms.first_mut().and_then(|r| r.era.as_mut()).into_iter().chain(self.house.sides.all.iter_mut().filter_map(|s| s.era.as_mut())) { if e.song.as_ref().is_some_and(|s| s.url == key) { e.song = None; } } self.web.rev += 1; self.tell("เพลงนี้เอาขึ้นไม่ได้ ลองไฟล์อื่น"); }

    // ---- softly
    /// Somebody's page was like this a moment ago: it goes to what it is now instead of jumping there.
    pub(super) fn softly(&mut self, i: usize, from: Page) { self.web.glide.insert(i, (from, self.time)); }
    /// Is a page on its way? The clock says when it is there, not whoever draws it: one that changes while nobody looks at it is drawn by nobody, and the window would be painted for ever.
    pub(super) fn glides_on(&mut self) -> bool { let now = self.time; self.web.glide.retain(|_, g| now - g.1 < GLIDE); !self.web.glide.is_empty() }
    /// Their page now, on its way or there, as far as this app can show it, and how much of each thing and part there is to see (1 for those that are not named).
    pub(super) fn gliding(&mut self, i: usize) -> Option<(Page, HashMap<String, f32>)> {
        let to = self.house.rooms[i].era.as_ref()?.shown().into_owned(); let k = self.web.glide.get(&i).map_or(1.0, |g| (self.time - g.1) / GLIDE); if k >= 1.0 { self.web.glide.remove(&i); return Some((to, HashMap::new())); } let k = 1.0 - (1.0 - k.max(0.0)).powi(3); let Some((from, _)) = self.web.glide.get(&i) else { return Some((to, HashMap::new())) }; Some(between(&from.shown(), to, k))
    }
}
/// How long a page takes from one way to be to the next.
pub(super) const GLIDE: f32 = 0.45;
/// `k` of the way from one page to another: what is on both moves, what is new grows in, what is gone fades. The year, the words and the photos are the new ones at once.
fn between(from: &Page, mut to: Page, k: f32) -> (Page, HashMap<String, f32>) {
    let mut seen = HashMap::new(); if from.id != to.id { return (to, seen); } let l = |a: f32, b: f32| a + (b - a) * k; to.hue = l(from.hue, to.hue); let names: std::collections::BTreeSet<String> = from.moved.keys().chain(to.moved.keys()).cloned().collect();
    for n in names { let (a, b) = (from.moved.get(&n).cloned().unwrap_or_default(), to.moved.get(&n).cloned().unwrap_or_default()); if a.off && b.off { continue; } if a.off != b.off { seen.insert(format!("part {n}"), if b.off { 1.0 - k } else { k }); } to.moved.insert(n, warren_page::Moved { x: l(a.x, b.x), y: l(a.y, b.y), s: l(a.s, b.s), r: l(a.r, b.r), off: false, too: false, ..b }); }
    for (n, m) in &mut to.phone { if let Some(a) = from.phone.get(n) { (m.x, m.y, m.s, m.r) = (l(a.x, m.x), l(a.y, m.y), l(a.s, m.s), l(a.r, m.r)); } }
    for t in &mut to.things { match from.thing(&t.id) { Some(a) if a.on == t.on => { (t.x, t.y, t.w, t.r) = (l(a.x, t.x), l(a.y, t.y), l(a.w, t.w), l(a.r, t.r)); } Some(_) => {} None => { seen.insert(t.id.clone(), k); t.w *= 0.6 + 0.4 * k; } } }
    let gone: Vec<_> = from.things.iter().filter(|t| to.thing(&t.id).is_none()).cloned().collect(); for t in gone { seen.insert(t.id.clone(), 1.0 - k); to.things.push(t); } (to, seen)
}
impl Dress { /// every page kept for a step back or forward
    pub fn each(&mut self, mut f: impl FnMut(&mut Page)) { for p in self.pages() { f(p); } } }
