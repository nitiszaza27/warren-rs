//! What you made and the server does not have: what you only started (a post, a story, something to say under a post or in a chat), and
//! what is on its way or did not get there. None of it is thrown away for you. What was started waits where it is written; what did not
//! get there stays where it would have been, says why, and can be sent again or taken back to be changed.
use super::account::{About, Do, Wish};
use super::net::theirs;
use super::over::{Make, Over};
use super::shelf::Shelf;
use super::write::{coming, LONG, TOLD};
use super::*;
use crate::{data::{Half, Seen}, words};

fn kind(story: bool) -> &'static str { if story { "story" } else { "post" } }
pub(super) fn field(story: bool) -> &'static str { if story { "story" } else { "caption" } }
/// Where what is begun in this window is kept: what is written anew, by where it was begun, and what is changed in a post that is out.
pub(super) fn key_of(m: &Make) -> String { if !m.of.is_empty() { format!("edit {}", m.of) } else if m.crew.is_empty() { kind(m.story).into() } else if m.story { format!("story {}", m.crew) } else { board(&m.crew) } }
pub(super) fn board(crew: &str) -> String { format!("board {crew}") }
fn under(post: &str) -> String { format!("note {post}") }
fn whose(room: &str) -> String { format!("book {room}") }

impl App {
    // ---- what was started
    /// The window to make something in, with what was left in it the last time.
    pub(super) fn making_of(&mut self, story: bool) {
        let h = self.house.half.get(kind(story)).cloned().unwrap_or_default(); self.make_from(Make { story, ..Make::default() }, h);
    }
    /// The same for the board of a crew: what was begun for one is not in the way of what is for everybody.
    pub(super) fn making_for(&mut self, crew: &str) { let h = self.house.half.get(&board(crew)).cloned().unwrap_or_default(); self.make_from(Make { crew: crew.into(), ..Make::default() }, h); }
    /// A story for a crew: neither is what was begun for one in the way of what is for friends.
    pub(super) fn making_tale(&mut self, crew: &str) { let m = Make { story: true, crew: crew.into(), ..Make::default() }; let h = self.house.half.get(&key_of(&m)).cloned().unwrap_or_default(); self.make_from(m, h); }
    /// Puts away what is being written in the window that is open, before it goes.
    pub(super) fn put_by(&mut self) {
        let (key, h) = match &self.over {
            // (a post opened to be changed, and closed as it was, leaves nothing behind)
            Some(Over::Make(m)) => { let t = self.text(field(m.story)); (key_of(m), if !m.of.is_empty() && !self.differs(m, &t) { Half::default() } else { m.half(t) }) }
            Some(Over::Shelf(i, Shelf::Book)) => (whose(&self.house.rooms[*i].id), Half { text: self.text("sign"), ..Half::default() }), _ => return };
        let empty = h.empty(); let had = if empty { self.house.half.remove(&key).is_some() } else { self.house.half.insert(key, h.clone()).as_ref() != Some(&h) }; if had { self.asks.push(Ask::Save); }
        if had && !empty && matches!(self.over, Some(Over::Make(_))) { self.tell("เก็บที่เขียนค้างไว้ให้แล้ว"); }
    }
    /// The conversation under a post, by the number it has here; the first time with what was written there and not sent.
    pub(super) fn under_post(&mut self, id: &str) -> To { let new = !self.house.known.iter().any(|k| k == id); let to = self.house.below(id); if new && let Some(h) = self.house.half.get(&under(id)).cloned() { self.begun_there(to, h); } to }
    fn begun_there(&mut self, to: To, h: Half) { if !h.text.is_empty() { self.drafts.insert(to, h.text); } if !h.photos.is_empty() { self.laid.insert(to, h.photos); } }
    /// The same in a guestbook: what was begun in this one, and never what was meant for another.
    pub(super) fn half_book(&mut self, i: usize) { let t = self.house.half.get(&whose(&self.house.rooms[i].id)).map(|h| h.text.clone()); match t { Some(t) => { self.texts.insert("sign", t); } None => { self.texts.remove("sign"); } } }
    /// It is signed: nothing of it is only begun any more.
    pub(super) fn signed(&mut self, i: usize) { self.texts.remove("sign"); self.house.half.remove(&whose(&self.house.rooms[i].id)); }
    /// Is something half made? Its words, or that there is a photo.
    pub(super) fn half(&self, story: bool) -> Option<String> { self.house.half.get(kind(story)).map(|h| if h.text.trim().is_empty() { self.tr("รูปภาพ").to_string() } else { h.text.trim().replace('\n', " ") }) }
    pub(super) fn talk_key(&self, to: To) -> Option<String> { Some(match to { To::One(i) => format!("talk {}", self.house.rooms.get(i)?.id), To::Many(g) => format!("talk {}", self.house.groups.get(g)?.id), To::Under(_) => under(&self.house.posts[self.house.under(to)?].id) }) }
    /// Everything that was started, for the file: with what is in the fields now.
    pub(super) fn halves(&self) -> HashMap<String, Half> {
        let mut v = self.house.half.clone(); v.retain(|k, _| !k.starts_with("talk ") && k.strip_prefix("note ").is_none_or(|id| self.house.posts.iter().any(|p| p.id == id)) && k.strip_prefix("book ").is_none_or(|id| self.house.find(id).is_some()));
        for id in &self.house.known { v.remove(&under(id)); } for to in self.drafts.keys().chain(self.laid.keys()) { let h = Half { photos: self.laid.get(to).cloned().unwrap_or_default(), text: self.mends.as_ref().filter(|m| m.to == *to).map_or_else(|| self.drafts.get(to).cloned().unwrap_or_default(), |m| m.draft.clone()), ..Half::default() }; if (!h.text.trim().is_empty() || !h.photos.is_empty()) && let Some(k) = self.talk_key(*to) { v.insert(k, h); } }
        let now = match &self.over { Some(Over::Make(m)) => { let t = self.text(field(m.story)); Some((key_of(m), if !m.of.is_empty() && !self.differs(m, &t) { Half::default() } else { m.half(t) })) } Some(Over::Shelf(i, Shelf::Book)) => Some((whose(&self.house.rooms[*i].id), Half { text: self.text("sign"), ..Half::default() })), _ => None };
        if let Some((k, h)) = now { if h.empty() { v.remove(&k); } else { v.insert(k, h); } }
        // (a photo that is still being made ready is nothing a file could bring back)
        for h in v.values_mut() { h.photos.retain(|p| !coming(p)); } v.retain(|_, h| !h.empty()); v
    }
    /// The half-written messages of a house that was just opened.
    pub(super) fn drafts_back(&mut self) {
        let v: Vec<(To, Half)> = self.house.half.iter().filter_map(|(k, h)| { let id = k.strip_prefix("talk ")?; let to = self.house.find(id).map(To::One).or_else(|| self.house.groups.iter().position(|g| g.id == id).map(To::Many))?; Some((to, h.clone())) }).collect(); for (to, h) in v { self.begun_there(to, h); }
    }
    /// A moment after something was typed it is in the file too: an app can be closed at any time.
    pub(super) fn scribbling(&mut self) { if self.scribbled.is_some_and(|t| self.time - t > 1.5) { self.scribbled = None; self.asks.push(Ask::Save); } }

    /// Sends what stands in a conversation's field: the photos that lie in it, and the words with the last of them. (A page has a field
    /// too, where they cannot be seen, and which is in its letters and not in yours: from there it is only the words that go.)
    pub(super) fn send_off(&mut self, to: To, text: &str) {
        if self.mends.as_ref().is_some_and(|m| m.to == to) { return self.mend(text); } self.pick_shut(); let text = text.trim().to_string(); if text == slash::ME.trim() && !matches!(to, To::Under(_)) { self.drafts.insert(to, slash::ME.into()); return self.tell("เขียนต่อว่าทำอะไร เช่น /me โบกมือ"); } if let To::Under(_) = to && !self.may_say_under(to, &text) { return; } if self.slowed(to) > 0 { self.drafts.insert(to, text); return; } let seen = matches!(to, To::Under(_)) || self.pop == Some(to) || self.place.talks(); let mut v = if seen { self.laid.remove(&to).unwrap_or_default() } else { vec![] }; let last = v.pop(); for p in v { self.utter(to, String::new(), Some(p), None); }
        if last.is_some() || !text.is_empty() { self.said_slow(to); let text = if seen { self.as_sent(to, &text) } else { text }; self.utter(to, text, last, None); } self.drafts.remove(&to);
    }

    // ---- what was sent
    pub(super) fn publish(&mut self) {
        let Some(Over::Make(m)) = self.over.clone() else { return }; let key = key_of(&m); let h = m.half(self.text(field(m.story)).trim().into()); if h.empty() { self.write_soon(field(m.story)); return self.tell(if m.story { "เลือกรูปหรือเขียนอะไรก่อน" } else { "เขียนอะไรหรือใส่รูปก่อน" }); }
        let over = if m.story { h.laid().iter().map(|l| l.text.encode_utf16().count() as i64).max().unwrap_or(0) - TOLD as i64 } else { h.text.chars().count() as i64 - LONG as i64 }; if over > 0 { let t = self.tr("ยาวไป {} ตัวอักษร ตัดออกอีกนิด").replace("{}", &over.to_string()); self.notice = Some((t, self.time)); return; }
        // a photo is still being made ready: it goes by itself as soon as that is there
        if h.photos.iter().any(|p| coming(p)) { if let Some(Over::Make(m)) = &mut self.over { m.waits = true; } return self.tell("รอรูปแป๊บเดียว เสร็จแล้วส่งให้เลย"); }
        if !m.of.is_empty() { return self.change(&m, h); }
        // nobody would ever see it: it goes out when there is somebody it can be from
        if !self.net.on() { self.mine.made = Some((m.story, h)); self.ask_join(String::new(), Wish::Make); self.notice = None; return; }
        let (seen, crew) = (h.seen.clone(), m.crew.clone()); let to = if m.story && seen.friends { None } else { seen.crews.first().and_then(|id| self.house.crews.iter().position(|c| c.id == *id)) }; self.put_out(m.story, h); self.texts.remove(field(m.story)); self.raise(Act::Shut); self.house.half.remove(&key); self.notice = None; if m.story && seen.crews.contains(&crew) { return; }
        // and there it hangs: where it was put up is where one looks
        if let Some(c) = to { if self.place != Place::Crew(c) { self.show(Place::Crew(c)); } self.rolls.remove(&Pane::Crew(c)); return; } if self.place != Place::Feed { self.show(Place::Feed); } self.rolls.remove(&Pane::Feed); self.rolls.remove(&Pane::Tray);
    }
    fn put_out(&mut self, story: bool, h: Half) {
        let (id, when, by) = (self.name_it(), self.now(), self.house.rooms[0].id.clone());
        if story { let lays = h.laid(); let told = tale_lay::told(&lays); let s = Story { id, by, photo: h.photos.first().cloned(), text: told[0].clone(), raw: told[1].clone(), lays, look: h.look, when, ago: 0, seen: true, mid: false, apart: !h.seen.friends && !h.seen.crews.is_empty(), crews: h.seen.crews, ..Story::default() }; self.house.stories.push(s.clone()); self.net_story(&s); } else { let hang = self.settled_hang(&h); let t = h.said(); let p = Post { id, by, text: words::plain(&t), raw: words::kept(&t), photos: h.photos, when, crew: h.seen.crews.into_iter().next().unwrap_or_default(), friends: h.seen.friends, hang, ..Post::default() }; self.house.posts.push(p.clone()); self.net_post(&p); }
        self.asks.extend([Ask::Tick, Ask::Save]);
    }
    /// They have joined: what they made before that goes out, and it is said that it does.
    pub(super) fn made_before(&mut self) { let Some((story, h)) = self.mine.made.take() else { return }; self.put_out(story, h); self.tell(if story { "กำลังลงสตอรี่ที่ทำไว้" } else { "กำลังโพสต์ที่ทำไว้" }); }
    /// The name a thing of yours has here. The server's begins to be used when it has it.
    fn own(&self, a: About) -> Option<String> {
        let (by, id) = match a { About::Post(k) => self.house.posts.get(k).map(|p| (&p.by, &p.id)), About::Story(k) => self.house.stories.get(k).map(|s| (&s.by, &s.id)), About::Wall(i, k) => self.book(i).nth(k).map(|n| (&n.by, &n.id)), _ => None }?;
        (self.net.on() && *by == self.house.rooms[0].id && !theirs(id)).then(|| id.clone())
    }
    /// Nobody else sees it yet: None when that is not so, else why it did not get there; "" while it is on its way.
    pub(super) fn unsent(&self, a: About) -> Option<&'static str> { let id = self.own(a)?; if self.net.going(&id) { return Some(""); } let when = match a { About::Post(k) => self.house.posts[k].when, About::Story(k) => self.house.stories[k].when, _ => 0 }; if self.goes_again(&id, when) { return Some(if self.net.broke(&id) { "ฝั่ง Warren ขัดข้องอยู่ จะส่งให้เอง" } else { "รอเน็ต แล้วจะส่งให้เอง" }); } Some(self.net.why(&id).unwrap_or(if self.net.broke(&id) { "ยังไม่ได้ส่ง ฝั่ง Warren ขัดข้องอยู่" } else { "ยังไม่ได้ส่ง เน็ตอาจหลุด" })) }
    /// How much would be gone if this device forgot you now: what waits to go out, and what was only started.
    pub(super) fn left_here(&self) -> usize {
        let me = &self.house.rooms[0].id; let talks = self.house.rooms.iter().map(|r| &r.talk).chain(self.house.groups.iter().map(|g| &g.talk)); let said = talks.flatten().filter(|m| m.me && matches!(m.state, State::Going | State::Failed)).count();
        let posts = &self.house.posts; let mine = |by: &String, id: &str| by == me && !theirs(id); said + posts.iter().filter(|p| mine(&p.by, &p.id)).count() + self.house.stories.iter().filter(|s| mine(&s.by, &s.id)).count() + posts.iter().flat_map(|p| &p.notes).filter(|n| mine(&n.by, &n.id)).count() + (0..self.house.rooms.len()).flat_map(|i| self.book(i)).filter(|n| mine(&n.by, &n.id)).count() + self.halves().len()
    }
    /// All of that, with whom it is for and nothing else of them: for when a login runs out (net.rs). None: nothing waits.
    pub(super) fn still_here(&self) -> Option<House> {
        if self.left_here() == 0 && self.house.taken.is_empty() { return None; } let h = &self.house; let me = &h.rooms[0].id; let half = self.halves(); let mine = |by: &String, id: &str| by == me && !theirs(id); let said = |t: &[Msg]| t.iter().filter(|m| m.me && !m.note && !theirs(&m.id)).cloned().collect::<Vec<_>>();
        let posts: Vec<Post> = h.posts.iter().filter_map(|p| { let mut p = p.clone(); p.notes.retain(|n| mine(&n.by, &n.id)); (mine(&p.by, &p.id) || !p.notes.is_empty() || half.contains_key(&under(&p.id))).then_some(p) }).collect();
        let groups: Vec<Group> = h.groups.iter().filter_map(|g| { let talk = said(&g.talk); (!talk.is_empty() || half.contains_key(&format!("talk {}", g.id))).then(|| Group { talk, ..g.clone() }) }).collect();
        let rooms = h.rooms.iter().enumerate().filter_map(|(i, r)| { if i == 0 { return Some(Room { id: r.id.clone(), book: r.book.iter().filter(|n| mine(&n.by, &n.id)).cloned().collect(), ..Room::default() }); } let (talk, book) = (said(&r.talk), r.book.iter().filter(|n| mine(&n.by, &n.id)).cloned().collect::<Vec<_>>());
            let of = !talk.is_empty() || !book.is_empty() || half.contains_key(&format!("talk {}", r.id)) || half.contains_key(&whose(&r.id)) || posts.iter().any(|p| p.by == r.id) || groups.iter().any(|g| g.who.contains(&r.id));
            of.then(|| Room { id: r.id.clone(), name: r.name.clone(), handle: r.handle.clone(), face: r.face.clone(), bond: r.bond, chat: r.chat.clone(), look: r.look.clone(), talk, book, ..Room::default() }) }).collect();
        Some(House { rooms, groups, posts, stories: h.stories.iter().filter(|s| mine(&s.by, &s.id)).cloned().collect(), half, taken: h.taken.clone(), ..House::default() })
    }
    /// Once more, as it is.
    pub(super) fn send_again(&mut self, a: About) {
        if self.unsent(a).is_none_or(str::is_empty) { return; } let Some(id) = self.own(a) else { return }; self.net.forget_why(&id); self.asks.push(Ask::Tick);
        match a { About::Post(k) => { let p = self.house.posts[k].clone(); self.net_post(&p); } About::Story(k) => { let s = self.house.stories[k].clone(); self.net_story(&s); } About::Wall(i, k) => { let n = self.book(i).nth(k).cloned(); if let Some(n) = n { self.net_sign(i, &n.id, &n.text); self.stale[i] = true; self.web.rev += 1; } } _ => {} }
    }
    /// Back to where it was written, to be changed. What was started there meanwhile stays with it.
    pub(super) fn take_back(&mut self, a: About) {
        if self.unsent(a).is_none_or(str::is_empty) { return; } let Some(id) = self.own(a) else { return }; let why = self.net.why(&id); self.net.forget_why(&id); let both = |a: String, b: String| if b.trim().is_empty() || a == b { a } else if a.trim().is_empty() { b } else { format!("{a}\n{b}") };
        match a {
            // (what was begun there meanwhile is a post of its own: it is put aside, whole)
            About::Post(k) => { let p = self.house.posts.remove(k); /* nobody knows whether it got there after all: then its pictures are that one's */ if why.is_none() { self.forget_ups(&p); } let h = Half { of: String::new(), ..self.undone(&p) }; let m = Make { crew: p.crew, ..Make::default() }; self.over = None; if let Some(o) = self.house.half.remove(&key_of(&m)).filter(|o| !o.empty()) { self.lay_aside(o); } self.make_from(m, h); self.no_keys(); }
            About::Story(k) => { let s = self.house.stories.remove(k); let m = Make { story: true, crew: s.crews.first().filter(|_| s.apart).cloned().unwrap_or_default(), ..Make::default() }; self.over = None; let was = self.house.half.remove(&key_of(&m)).unwrap_or_default(); let mut h = self.story_half(&s); h.photos.extend(was.photos); h.photos.truncate(1); h.lays.extend(was.lays.into_iter().enumerate().filter(|(n, l)| *n != was.pen && l.there()).map(|l| l.1)); self.make_from(m, Half { text: both(h.text, was.text), seen: Seen { friends: !s.apart, all: false, crews: s.crews }, ..h }); }
            About::Wall(i, _) => { let b = &mut self.house.rooms[i].book; let Some(k) = b.iter().position(|n| n.id == id) else { return }; let n = b.remove(k); self.stale[i] = true; self.web.rev += 1; let was = self.text("sign"); self.texts.insert("sign", both(n.text, was)); self.live = "sign"; self.asks.extend([Ask::Focus, Ask::Save]); return; } _ => return }
        if let Some(Over::Make(m)) = &mut self.over { m.why = why; m.left = false; } self.asks.push(Ask::Save);
    }
    /// The server did not take it. When it said why, that is something to change: with nothing else open, the window it was made in opens again with everything in it.
    pub(super) fn not_taken(&mut self, id: &str, status: u32, v: &serde_json::Value) {
        // it got there, and was taken away since
        if status == 410 { self.house.posts.retain(|p| p.id != id); self.house.stories.retain(|s| s.id != id); for r in &mut self.house.rooms { r.book.retain(|n| n.id != id); } self.asks.extend([Ask::Tick, Ask::Save]); return; }
        // too many at once: there is nothing in it to change
        self.net.fault(id, status); let book = self.house.rooms.iter().any(|r| r.book.iter().any(|n| n.id == id)); let soon = status == 429; let why = desk::refusal(v).or(soon.then_some("ส่งบ่อยไปหน่อย รอสักพักแล้วส่งอีกครั้ง")).or((book && status == 403).then_some("สมุดเยี่ยมนี้ปิดอยู่ หรือให้เฉพาะเพื่อนเขียน")).or((matches!(status, 400..=499) && !matches!(status, 401 | 408)).then_some("ส่งแบบนี้ไม่ได้ ลองแก้แล้วส่งใหม่")); if self.quill.was.contains_key(id) { return self.not_changed(id, why.filter(|_| !soon)); } if let Some(t) = why.filter(|_| !soon) { self.net.refuse(id, t); } self.asks.push(Ask::Save);
        let a = self.house.posts.iter().position(|p| p.id == id).map(About::Post).or_else(|| self.house.stories.iter().position(|s| s.id == id).map(About::Story)); if a.is_some() && (why.is_none() || soon) { self.try_later(id); } if why.is_some() && !soon && self.over.is_none() && let Some(a) = a { return self.take_back(a); }
        self.tell(why.unwrap_or(match a { Some(About::Story(_)) => "สตอรี่ยังไม่ได้ส่ง เก็บไว้ให้แล้ว", Some(_) => "โพสต์ยังไม่ได้ส่ง เก็บไว้ให้แล้ว", None if book => "ที่เขียนในสมุดเยี่ยมยังไม่ได้ส่ง เก็บไว้ให้แล้ว", None => "ส่งไม่ได้ ลองอีกครั้ง" }));
    }

    // ---- how it looks
    /// In place of the heart: that it is on its way, or what can be done about it. True when something was drawn.
    pub(super) fn waiting_row(&mut self, pen: &mut Pen, a: About, [x, y, w]: [f32; 3]) -> bool {
        let Some(why) = self.unsent(a) else { return false }; let c = self.tone(); let cy = y + 22.0;
        if why.is_empty() {
            let up = if let About::Post(k) = a { self.house.posts.get(k).and_then(|p| Some((self.climbed(&p.id)?, p.photos.len() == 1 && clip::film(&p.photos[0]).is_some()))) } else { None }; pen.icon([x + 10.0, cy], icons::WAIT, 18.0, c.soft, 1.0);
            let t = match up { Some((_, true)) => self.tr("กำลังส่งคลิป").to_string(), Some(((n, all, _), _)) if all > 1 => self.tr("กำลังส่งรูป {} จาก {}").replacen("{}", &n.to_string(), 1).replacen("{}", &all.to_string(), 1), _ => self.tr("กำลังส่ง").to_string() }; pen.text(x + 28.0, cy - 9.6, &t, None, Look { size: 13.5, bold: true, ..Look::default() }, c.soft, 1.0);
            if let Some(((_, _, part), _)) = up { let r = [x, cy + 15.0, w, 3.0]; pen.flat(r, c.line, 1.5, 0, 0.0, None); pen.flat([x, r[1], (w * part).max(3.0), 3.0], bar::solid(c.ink), 1.5, 0, 0.0, None); } return true; }
        let mut at = x; for (t, main, d) in [("ส่งอีกครั้ง", true, Do::Resend(a)), ("แก้", false, Do::Redo(a))] { let t = self.tr(t); let bw = self.long(pen, t, 13.5, true) + 32.0; self.button(pen, [at, cy - 17.0, bw, 34.0], t, main, true, Act::Desk(d)); at += bw + 8.0; }
        if matches!(a, About::Post(_)) { self.knob(pen, [x + w - 11.0, cy], icons::MORE, 19.0, c.soft, Act::Desk(Do::Open(account::Desk::More(a)))); } true
    }
    /// Why it is not out, as a line of its own `w` wide: how high it is. Drawn when there is somewhere to.
    pub(super) fn waiting_why(&mut self, pen: &mut Pen, a: About, at: Option<[f32; 2]>, w: f32) -> f32 {
        let Some(t) = self.unsent(a).filter(|t| !t.is_empty()) else { return 0.0 }; let t = self.tr(t); let look = Look { size: 13.5, bold: true, max: w, ..Look::default() }; let h = pen.kit.ty.measure(t, None, look).1; if let Some([x, y]) = at { let ink = chats::clear(chats::hex3(bar::RED), self.tone().paper); pen.text(x, y, t, None, look, ink, 1.0); } h + 10.0
    }
}
