//! Stories opened one after another, whoever's they are; and the stories of a crew (docs/api.md §20): everybody's who is in it, gone through
//! as one. In a crew people are often no friends of each other, so for whom a story is is said wherever one is made and under your own,
//! and it is never for more than was chosen.
use super::{account::{self, About}, bar::{solid, Slot}, crews::Do, net::theirs, over::Over, suit::Suit, write::{coming, Make, FOOT, TOLD}, *};
use crate::data::Lay;
use serde_json::Value;

/// Friends' stories: whose, one person after the other (`ring`, `who`), and which of theirs (`n`). A crew's: which crew, and the one that is
/// open by its name, for others are put up while somebody looks; `who` is where it stood. How much of it has gone by; when it was answered.
#[derive(Clone, Debug, Default)]
pub(super) struct Reel { ring: Vec<usize>, who: usize, n: usize, crew: Option<usize>, on: String, pub(super) t: f32, sent: f32, /// how long a film has been waited for
    late: f32, /// stories that are in no row of today's: which, under what name, and whose album that is (kept.rs)
    row: Vec<String>, title: String, pub(super) album: Option<(usize, String)> }
impl Reel {
    /// Is what is gone through known by its names, and not as one person after another?
    fn by_name(&self) -> bool { self.crew.is_some() || !self.row.is_empty() }
    pub(super) fn row(row: Vec<String>, who: usize, on: String, title: String, album: Option<(usize, String)>) -> Reel { Reel { row, who, on, title, album, sent: -9.0, ..Reel::default() } }
}
/// How long one story stands there.
const STAYS: f32 = 6.0;
/// So long a film is waited for, in seconds.
const LATE: f32 = 5.0;
const DAY: i64 = 86_400_000;
/// More than this, and how far along one is is a line and a number.
const BARS: usize = 14;
/// How long it waits before it asks again for what did not come.
const AGAIN: i64 = 8_000;

impl App {
    // ---- which there are
    /// The stories of a crew that are there for you, the oldest first; of nobody one is having a rest from.
    pub(super) fn tales(&self, c: usize) -> Vec<usize> {
        let k = &self.house.crews[c]; if k.me.is_none() { return vec![]; } let now = self.now(); let h = &self.house;
        let mut v: Vec<usize> = (0..h.stories.len()).filter(|n| { let s = &h.stories[*n]; s.crews.contains(&k.id) && now - s.when < DAY && h.find(&s.by).is_some_and(|i| h.rooms[i].bond != Bond::Blocked && !self.rests(i)) }).collect();
        v.sort_by(|a, b| { let (a, b) = (&h.stories[*a], &h.stories[*b]); a.when.cmp(&b.when).then_with(|| a.id.cmp(&b.id)) }); v
    }
    /// How many there are, and how many you have not seen. The server says so with the crew, before they are here.
    pub(super) fn tale_count(&self, c: usize) -> [usize; 2] {
        if self.house.crews[c].me.is_none() { return [0; 2]; } let v = self.tales(c); let mine = [v.len(), v.iter().filter(|k| !self.house.stories[**k].seen).count()]; if !self.net.on() || self.den.told.contains(&c) { return mine; } let t = self.house.crews[c].tales; [mine[0].max(t[0] as usize), mine[1].max(t[1] as usize)]
    }
    /// The crews with something new in them, for the row at home: not those one does not want to hear of.
    pub(super) fn tale_crews(&self) -> Vec<usize> {
        let mut v: Vec<(usize, i64)> = (0..self.house.crews.len()).filter(|c| self.house.crews[*c].me.as_ref().is_some_and(|m| m.notify != "none") && self.tale_count(*c)[1] > 0).filter_map(|c| { let t = self.tales(c); Some((c, self.house.stories[*t.last()?].when)) }).collect(); v.sort_by_key(|c| -c.1); v.into_iter().map(|c| c.0).collect()
    }
    /// May one put something up here just now?
    pub(super) fn may_tell(&self, c: usize) -> bool { self.house.crews.get(c).is_some_and(|c| self.may_post(&c.id)) }
    /// Where an answer to a story goes. In a crew to its first talk that everybody there sees, for it was shown to all of them; to whoever put it
    /// up when there is no such talk and they are a friend.
    fn answers_to(&self, r: &Reel, by: usize) -> Option<To> {
        let Some(c) = r.crew else { return Some(To::One(by)) }; let all = (0..self.house.crews[c].talks.len()).filter(|t| self.house.crews[c].talks[*t].see.is_none()).filter_map(|t| self.talk_of(c, t)).find(|t| self.crew_silent(*t).is_none()); all.or((self.house.rooms[by].bond == Bond::Friend).then_some(To::One(by)))
    }
    /// For whom a story is, and until when: over the window it is made in, and under your own.
    pub(super) fn told_to(&self, friends: bool, crews: &[String]) -> String { self.then(&self.told_whom(friends, crews), self.tr("หายไปเองใน 24 ชั่วโมง")) }
    pub(super) fn told_whom(&self, friends: bool, crews: &[String]) -> String {
        let names: Vec<String> = crews.iter().filter_map(|id| self.house.crews.iter().position(|c| c.id == *id)).map(|c| self.crew_name(c)).collect(); if names.is_empty() { self.tr("เพื่อนเห็น").to_string() } else { self.tr(if friends { "เพื่อนและคนใน {} เห็น" } else { "คนใน {} เห็น" }).replace("{}", &names.join(", ")) }
    }

    // ---- what the server says
    /// A story that is up in a crew: it is found here, or let in. Whose it is comes with it, for not everybody there is known.
    fn tale_in(&mut self, id: &str, v: &Value) -> usize {
        let i = self.meet(&v["by"]); let mut new = self.tale_is(v, i); if new.crews.is_empty() { new.crews.push(id.into()); }
        match self.house.stories.iter_mut().find(|k| k.id == new.id) { Some(o) => { o.seen |= new.seen; if !o.crews.iter().any(|c| c == id) { o.crews.push(id.into()); } } None => { if i != 0 { new.apart = true; } self.house.stories.push(new); } } i
    }
    /// With the crew: how many there are, and the one it begins with.
    pub(super) fn tales_said(&mut self, c: usize, v: &Value) { let id = self.house.crews[c].id.clone(); self.house.crews[c].tales = [net::n(v, "n") as u32, net::n(v, "new") as u32]; if v["first"].is_object() { let i = self.tale_in(&id, &v["first"]); self.people_of(vec![i]); } }
    /// All of them: what is not among them was taken away since.
    pub(super) fn tales_are(&mut self, c: usize, v: &Value) {
        let id = self.house.crews[c].id.clone(); let list = net::all(v, "stories"); let there: HashSet<&str> = list.iter().map(|k| net::s(k, "id")).collect(); let mut who: Vec<usize> = list.iter().map(|k| self.tale_in(&id, k)).collect();
        for s in &mut self.house.stories { if theirs(&s.id) && !there.contains(s.id.as_str()) { s.crews.retain(|k| *k != id); } } self.den.told.insert(c); self.clear_told(); who.sort_unstable(); who.dedup(); who.retain(|i| *i != 0); self.people_of(who); self.web.rev += 1; self.asks.push(Ask::Save);
    }
    pub(super) fn tale_heard(&mut self, c: usize, v: &Value) {
        let me = net::s(v, "userId") == self.house.rooms[0].id; let id = self.house.crews[c].id.clone();
        // (one of your own that is on its way from here: its answer says that it is up)
        if me && self.house.stories.iter().any(|s| s.by == self.house.rooms[0].id && !theirs(&s.id) && s.crews.contains(&id)) { return; }
        let known = self.house.stories.iter().any(|s| s.id == net::s(v, "id") && s.crews.contains(&id)); let i = self.tale_in(&id, v); if !known { let t = &mut self.house.crews[c].tales; t[0] += 1; if !me { t[1] += 1; } } if i != 0 { self.people_of(vec![i]); } self.asks.push(Ask::Save);
    }
    pub(super) fn tale_gone(&mut self, c: usize, story: &str) { let id = self.house.crews[c].id.clone(); if let Some(s) = self.house.stories.iter_mut().find(|s| s.id == story) { s.crews.retain(|k| *k != id); let (seen, t) = (s.seen, &mut self.house.crews[c].tales); t[0] = t[0].saturating_sub(1); if !seen { t[1] = t[1].saturating_sub(1); } self.clear_told(); self.asks.push(Ask::Save); } }
    /// One is not in it any more: neither is what was there for its people alone.
    pub(super) fn no_tales(&mut self, c: usize) { let id = self.house.crews[c].id.clone(); for s in &mut self.house.stories { s.crews.retain(|k| *k != id); } self.house.crews[c].tales = [0; 2]; self.den.told.remove(&c); self.clear_told(); }
    /// What is there for nobody goes, unless something is open: they are known by their number.
    pub(super) fn clear_told(&mut self) { if self.over.is_none() { self.house.stories.retain(|s| !s.apart || !s.crews.is_empty() || !theirs(&s.id)); } }
    /// The crew that is in front of you, or whose stories you go through, has all of them here.
    pub(super) fn tale_tick(&mut self, now: i64) {
        let c = match (&self.over, self.place) { (Some(Over::Story(Reel { crew: Some(c), .. })), _) => *c, (_, Place::Crew(c)) if c < self.house.crews.len() => c, _ => return }; if !self.net.on() || self.house.crews[c].me.is_none() || self.den.told.contains(&c) || self.den.telling.is_some_and(|(k, at)| k == c && now - at < AGAIN) { return; } self.den.telling = Some((c, now)); self.ask_tales(c);
    }

    // ---- going through them
    pub(super) fn begin_ring(&mut self, i: usize) { let mut ring = self.ring(); if !ring.contains(&i) && !self.stories_of(i).is_empty() { ring = vec![i]; /* they do not come by, but somebody went to see them */ } let Some(who) = ring.iter().position(|k| *k == i) else { return }; let n = self.stories_of(i).iter().position(|k| !self.house.stories[*k].seen).unwrap_or(0); self.texts.remove("reply"); self.lift_up(Over::Story(Reel { ring, who, n, sent: -9.0, ..Reel::default() })); self.saw(); }
    /// A crew's, from this one on; without one from the first you have not seen, and when you have seen them all, once more from the beginning.
    pub(super) fn begin_tales(&mut self, c: usize, k: Option<usize>) {
        let v = self.tales(c); let Some(k) = k.filter(|k| v.contains(k)).or_else(|| v.iter().copied().find(|k| !self.house.stories[*k].seen)).or(v.first().copied()) else { return self.show(Place::Crew(c)) }; let who = v.iter().position(|o| *o == k).unwrap_or(0);
        self.texts.remove("reply"); self.lift_up(Over::Story(Reel { crew: Some(c), who, on: self.house.stories[k].id.clone(), sent: -9.0, ..Reel::default() })); self.saw();
    }
    /// What is gone through as one row, and where in it one is. When the one that was open was taken away, whatever stands in its place.
    fn line_of(&self, r: &Reel) -> (Vec<usize>, usize) {
        if !r.row.is_empty() { let v: Vec<usize> = r.row.iter().filter_map(|id| self.house.stories.iter().position(|s| s.id == *id)).collect(); let at = v.iter().position(|k| self.house.stories[*k].id == r.on).unwrap_or(r.who); return (v, at); }
        match r.crew { Some(c) => { let v = self.tales(c); let at = v.iter().position(|k| self.house.stories[*k].id == r.on).unwrap_or(r.who); (v, at) } None => (self.stories_of(r.ring[r.who]), r.n) }
    }
    pub(super) fn showing(&self) -> Option<usize> { let Some(Over::Story(r)) = &self.over else { return None }; let (v, at) = self.line_of(r); v.get(at).copied() }
    /// Is there still something to see where one was? It may have been taken away since, or whoever put it up is nobody one wants to meet now.
    pub(super) fn still_up(&self, r: &Reel) -> bool { let (v, at) = self.line_of(r); v.get(at).and_then(|k| self.house.find(&self.house.stories[*k].by)).is_some_and(|i| i == 0 || self.house.rooms[i].bond != Bond::Blocked && !self.rests(i)) }
    /// The story that one is in now, a sheet lying over it or not.
    pub(super) fn in_story(&self) -> Option<&Reel> { match (&self.over, self.under_sheet()) { (Some(Over::Story(r)), _) | (_, Some(Over::Story(r))) => Some(r), _ => None } }
    /// The story one step back from here, when it was one that led here.
    pub(super) fn story_behind(&self) -> Option<Reel> { let (n, w) = (self.trail.len(), self.trail.last()?); self.mine.left.iter().rev().find(|l| l.0 == n && l.1 == w.place).map(|l| l.2.clone()).filter(|r| self.still_up(r)) }
    /// The next story, or the one before. Past a friend's last comes the next person's first; past everybody's it is over.
    pub(super) fn step(&mut self, by: i32) {
        let Some(Over::Story(r)) = &self.over else { return }; let (v, at) = self.line_of(r); if r.by_name() { return self.stand_at(&v, at as i32 + by); }
        let (mut who, n) = (r.who as i32, at as i32 + by); let mut to = n; if n >= v.len() as i32 { who += 1; to = 0; } else if n < 0 { who -= 1; to = 0; }
        if who < 0 { who = 0; } if who as usize >= r.ring.len() { return self.raise(Act::Shut); }
        if let Some(Over::Story(r)) = &mut self.over { if who as usize != r.who { self.texts.remove("reply"); } (r.who, r.n, r.t, r.late) = (who as usize, to as usize, 0.0, 0.0); } self.saw();
    }
    fn stand_at(&mut self, v: &[usize], to: i32) {
        let to = to.max(0) as usize; let Some(k) = v.get(to) else { return self.raise(Act::Shut) }; let id = self.house.stories[*k].id.clone(); if let Some(Over::Story(r)) = &mut self.over { if r.on != id { self.texts.remove("reply"); } (r.who, r.on, r.t, r.late) = (to, id, 0.0, 0.0); } self.saw();
    }
    /// The next person's stories, or those of the one before.
    pub(super) fn hop(&mut self, by: i32) {
        let Some(Over::Story(r)) = &self.over else { return }; let (v, at) = self.line_of(r); if !r.row.is_empty() { return self.step(by); } if r.crew.is_none() { return self.step(if by > 0 { v.len() as i32 - at as i32 } else { -(at as i32) - 1 }); }
        let of = |n: usize| &self.house.stories[v[n]].by; if at >= v.len() { return self.raise(Act::Shut); }
        let to = if by > 0 { (at + 1..v.len()).find(|n| of(*n) != of(at)).unwrap_or(v.len()) } else { (0..at).rev().find(|n| of(*n) != of(at)).map_or(0, |e| (0..=e).rev().take_while(|n| of(*n) == of(e)).last().unwrap_or(e)) }; self.stand_at(&v, to as i32);
    }
    fn saw(&mut self) { if let Some(k) = self.showing() && !self.house.stories[k].seen { self.house.stories[k].seen = true; let s = &self.house.stories[k]; let (id, crews) = (s.id.clone(), s.crews.clone()); for c in &mut self.house.crews { if crews.contains(&c.id) { c.tales[1] = c.tales[1].saturating_sub(1); } } self.asks.push(Ask::Save); self.net_saw(&id); } }
    /// Time goes by, unless it is held, or something is being written about it.
    pub(super) fn story_on(&mut self, dt: f32) {
        // the one that was open was taken away: what stands in its place is open now, from its beginning
        if let Some(Over::Story(r)) = &self.over && r.by_name() { let (v, at) = self.line_of(r); if v.get(at).is_none_or(|k| self.house.stories[*k].id != r.on) { return self.stand_at(&v, at as i32); } }
        let busy = self.typing || self.press.is_some() || self.near.who.is_some() || !self.front || !self.text("reply").is_empty() || self.showing().is_some_and(|k| self.unsent(About::Story(k)).is_some());
        // a film is there for as long as it is, and its time goes by while it plays; one that does not come is a picture like any other after a while
        let film = self.showing().and_then(|k| clip::film(self.house.stories[k].photo.as_deref()?)).map(|f| f.0).filter(|_| self.house.quiet != 2 && !self.still); let goes = self.reel_goes(); let Some(Over::Story(r)) = &mut self.over else { return }; if busy { return; }
        r.t += match film { Some(secs) if goes => { r.late = 0.0; dt / secs.max(1.0) } Some(_) if r.late < LATE => { r.late += dt; 0.0 } _ => dt / STAYS }; if r.t >= 1.0 { self.step(1); }
    }
    /// An answer to a friend's story is something said to them. In a crew it is said where everybody there talks.
    pub(super) fn answer_story(&mut self, text: String) {
        let (Some(k), Some(Over::Story(r))) = (self.showing(), &self.over) else { return }; let s = self.house.stories[k].clone(); let Some(i) = self.house.find(&s.by).filter(|i| *i != 0) else { return }; let Some(to) = self.answers_to(r, i) else { return }; if text.is_empty() || self.slowed(to) > 0 { return; }
        if to == To::One(i) && self.visitor(i) { let id = self.house.rooms[i].id.clone(); self.ask_join(id, account::Wish::Talk); return; }
        let words = if s.photo.is_none() { s.text.clone() } else { String::new() }; self.said_slow(to); self.utter(to, text, None, Some(Card { kind: "story".into(), id: s.id, photo: s.photo, text: words })); self.texts.remove("reply"); let t = self.time; if let Some(Over::Story(r)) = &mut self.over { r.sent = t; } self.asks.extend([Ask::Blur, Ask::Tick]);
    }
    /// What an answer to a story shows of it: in a crew it comes without a picture, and who may see the story has it, while it is there.
    pub(super) fn tale_card(&self, c: &Card) -> Card { if c.kind != "story" || c.photo.is_some() || !c.text.is_empty() { return c.clone(); } self.house.stories.iter().find(|s| s.id == c.id && self.now() - s.when < DAY && (!s.apart || !s.crews.is_empty())).map_or(c.clone(), |s| Card { photo: s.photo.clone(), text: if s.photo.is_none() { s.text.clone() } else { String::new() }, ..c.clone() }) }

    /// The crew whose stories are open, also under a menu about one of them.
    pub(super) fn tale_open(&self) -> Option<usize> { let of = |o: Option<&Over>| if let Some(Over::Story(r)) = o { r.crew } else { None }; of(self.over.as_ref()).or_else(|| of(self.mine.from.as_deref())) }
    /// Yours goes out of the crew you are looking at, and stays wherever else it is.
    pub(super) fn untell(&mut self, k: usize) { let (Some(c), Some(id)) = (self.tale_open(), self.house.stories.get(k).map(|s| s.id.clone())) else { return }; self.act(Act::Shut); self.tale_gone(c, &id); self.net_untell(c, &id); self.tell("เอาออกจากแก๊งนี้แล้ว"); }

    // ---- making one
    /// The window to make one in, begun at a crew: for its people, and nobody else unless that is chosen.
    pub(super) fn tell_crew(&mut self, c: usize) { let id = self.house.crews[c].id.clone(); self.making_tale(&id); }

    /// The window one is made in. The largest thing there is the story, as it will be seen; what it says and what it stands on is under it, or
    /// beside it where there is room; and at the foot, as for a post, for whom it is.
    pub(super) fn tale_sheet(&mut self, pen: &mut Pen, m: &Make, all: [f32; 4]) {
        let wide = self.wide(); let c = self.tone(); let [x, y, w, h] = if wide { self.sheet_of(pen, all, 760.0, 640.0) } else { self.whole(pen, all) }; let tx = if wide { x + 24.0 } else { self.left().max(20.0) }; let foot = y + h - FOOT;
        let t = self.tr("สตอรี่ใหม่"); let tw = pen.text(tx, y + 9.0, t, None, Look { size: 17.0, bold: true, ..Look::default() }, c.ink, 1.0)[0]; let mut end = x + w - 56.0; if m.left { let t = self.tr("เริ่มใหม่"); let bw = self.long(pen, t, 13.0, true) + 26.0; end -= bw; self.button(pen, [end, y + 16.0, bw, 28.0], t, false, true, Act::Afresh); end -= 12.0; } else if m.photos.is_empty() && self.text("story").trim().is_empty() && m.lays.iter().all(|l| !l.there()) { let t = self.tr("ที่เคยลง"); let bw = self.long(pen, t, 13.0, true) + 26.0; end -= bw; self.button(pen, [end, y + 16.0, bw, 28.0], t, false, true, Act::Kept(kept::Do::Past)); end -= 12.0; }
        let who = self.told_to(m.seen.friends, &m.seen.crews); self.label(pen, [tx, y + 32.0, (end - tx).max(tw)], &who, 12.5, false, c.soft); self.knob(pen, [x + w - 30.0, y + 30.0], icons::CLOSE, 22.0, c.soft, Act::Shut);
        // (a phone on its side, and what is left of it beside the keyboard)
        let low = w > 600.0 && h < 480.0; let wide = wide && !low; let tight = low && h < 240.0; let beside = wide || low; let keys = !beside && self.keys > 120.0; let edge = if wide { 24.0 } else { 20.0 }; let top = y + 56.0; let field = if wide { 150.0 } else if tight { 42.0 } else { 64.0 };
        // (over the shelf there is always room for what one writes, and as much of the story as there is)
        let floor = self.shelf_of(pen, None, "story", None, [x, w], foot, top + if beside { 60.0 } else { field - 12.0 }); let shelf = floor < foot; let room = (floor - 14.0 - top).max(48.0);
        // a photo is what it stands on: then there is no other place to choose
        let (cols, tall) = if wide { (5, 104.0) } else if low { (10, 48.0) } else { (5, 44.0) }; let rows = PLACES.div_ceil(cols) as f32; let grounds = m.photos.is_empty() && !keys && !tight && (!shelf || beside && room >= field + 14.0 + rows * (tall + 8.0)); let under = field + 14.0 + if grounds { rows * (tall + 8.0) + 6.0 } else { 0.0 };
        let ph = if beside { room } else if shelf && room - under < 130.0 { 0.0 } else { (room - under).max(48.0) }; let field = if ph < 1.0 { room } else { field }; let pw = (ph * 9.0 / 16.0).min(w - edge * 2.0).round(); let ph = if ph < 1.0 { ph } else { ph.min((pw * 16.0 / 9.0).round()) }; /* (as high as it will be for everybody: a long phone has a little left) */ let r = [if beside { x + edge } else { x + ((w - pw) / 2.0).round() }, top, pw, ph];
        let first = m.photos.first().cloned(); match &first { _ if ph < 1.0 => self.quill.easel = Default::default(), Some(k) if coming(k) => { let film = self.quill.films.contains(k); self.soon(pen, r, film); } _ => { self.easel(pen, m, r, 14.0); if let Some(k) = &first { let p = self.pic(k); self.reel_sign(pen, p, r, true); } } }
        // (it is taken away at the corner where nothing else lies; whatever was pressed has corners of its own)
        if first.is_some() && ph > 1.0 && m.pick.is_none() { self.off(pen, [r[0] + pw - 20.0, r[1] + 20.0], 0); }
        let (rx, rw, mut at) = if beside { (r[0] + pw + edge, x + w - edge - r[0] - pw - edge, top) } else { (x + edge, w - edge * 2.0, top + if ph < 1.0 { 0.0 } else { ph + 14.0 }) };
        pen.flat([rx, at, rw, field], c.lift, 16.0, 0, 0.0, None); let hint = self.tr("เขียนบนสตอรี่"); self.slot_in(pen, Slot { id: "story", at: [rx + 16.0, at + 10.0, rw - 32.0, field - 18.0], hit: [rx, at, rw, field], hint, size: 15.0, lines: true, secret: false }, &m.hand); at += field + 14.0;
        if grounds { let cw = ((rw - 8.0 * (cols - 1) as f32) / cols as f32).floor(); for k in 0..PLACES { let q = [rx + (k % cols) as f32 * (cw + 8.0), at + (k / cols) as f32 * (tall + 8.0), cw, tall]; if k == m.look as usize { pen.flat([q[0] - 4.0, q[1] - 4.0, cw + 8.0, tall + 8.0], solid(c.ink), 13.0, 0, 2.0, None); } pen.art(q, Pic::Poster(k as u32), None, 10.0, Fix::default(), None, None); self.hot(pen, q, Act::Look(k)); } }
        if let Some(t) = m.why { let look = Look { size: 13.5, bold: true, max: rw, ..Look::default() }; let t = self.tr(t); let th = pen.kit.ty.measure(t, None, look).1; pen.flat([rx - 6.0, floor - th - 18.0, rw + 12.0, th + 14.0], c.paper, 8.0, 0, 0.0, None); pen.text(rx, floor - th - 11.0, t, None, look, chats::clear(chats::hex3(bar::RED), c.paper), 1.0); }
        let t = self.text("story"); let can = first.is_some() || !t.trim().is_empty() || m.lays.iter().any(Lay::there); /* (the marks of how it is written take of the room there is) */ let marks = m.half(t.clone()).said().encode_utf16().count().saturating_sub(t.trim().chars().count()); self.make_foot(pen, m, [x, foot, w], "ลงสตอรี่", can, TOLD.saturating_sub(marks)); let up = self.pick_over(pen, pick::For::Tale, [x, w], foot, y + 50.0);
        // (the system's field is over everything that is painted: it ends where the stickers begin)
        if self.pick.of == Some(pick::For::Tale) { let up = if up < foot { up } else { foot - (foot - y - 66.0).min(420.0) - 8.0 }; self.fields(|f| if f.id == "story" { f.cut(0.0, up); }); }
        self.who_list(pen, m, [x, w], foot, y + 50.0);
    }

    // ---- how it looks
    /// A story opened: in the frame it had, as large as the window lets it, and whoever comes before and after as the cards they were.
    pub(super) fn story(&mut self, pen: &mut Pen, r: &Reel, all: [f32; 4]) {
        let (row, at) = self.line_of(r); let Some(k) = row.get(at).copied() else { return self.act(Act::Shut) }; let s = self.house.stories[k].clone(); let Some(i) = self.house.find(&s.by) else { return self.act(Act::Shut) };
        // a story is nine wide and sixteen high, in every window: what lies on it lies where it was put. Round it is their cloth, and at its foot whose it is
        let wide = self.wide(); let c = self.tone(); let own = self.dressy(i); let [top, side, foot] = match (&own, wide) { (None, _) => [0.0, 0.0, 50.0], (_, true) => [16.0, 16.0, 66.0], _ => [8.0, 8.0, 60.0] }; let bar = 74.0 + self.safe[1] * 0.6;
        let (most, room) = if wide { ((all[3] - bar - 36.0 - self.safe[0]).max(160.0), all[2] - 40.0) } else { (all[3] - bar - self.safe[0] - 6.0, all[2]) }; let ph = (most - top - foot).min((room - side * 2.0) * 16.0 / 9.0).max(60.0).floor(); let (w, h) = ((ph * 9.0 / 16.0).round() + side * 2.0, ph + top + foot);
        let (x, y) = (((all[2] - w) / 2.0).round(), (self.safe[0] + if wide { 26.0 } else { 6.0 } + (most - h) * 0.4).round()); let round = if own.is_none() { 18.0 } else { 0.0 };
        // (under one of yours there is nothing to write: then it stands in the middle)
        let old = !r.row.is_empty() || self.now() - s.when >= DAY; let y = if i == 0 && !old && self.unsent(About::Story(k)).is_none() { y.max(((all[3] - h) / 2.0).round()) } else { y };
        if wide { for by in [-2i32, 2, -1, 1] {
            // beside it: a friend's neighbours are the other friends; in a crew what was put up before and after
            let next = if !r.row.is_empty() { usize::try_from(at as i32 + by).ok().and_then(|n| row.get(n)).map(|k| (i, *k, Act::Step(by))) } else if let Some(c) = r.crew { usize::try_from(at as i32 + by).ok().and_then(|n| row.get(n)).and_then(|k| Some((self.house.find(&self.house.stories[*k].by)?, *k, Act::Crew(Do::Tale(c, *k))))) } else { usize::try_from(r.who as i32 + by).ok().and_then(|p| r.ring.get(p)).and_then(|o| { let s = self.stories_of(*o); let k = s.iter().copied().find(|k| !self.house.stories[*k].seen).or(s.first().copied())?; Some((*o, k, Act::Story(*o))) }) };
            let Some((o, k, act)) = next else { continue }; let (sw, sh) = (188.0, 296.0); let cx = all[2] / 2.0 + by.signum() as f32 * (w / 2.0 + 84.0 + sw / 2.0 + (by.abs() - 1) as f32 * (sw + 40.0)); let q = [(cx - sw / 2.0).round(), (y + (h - sh) / 2.0).round(), sw, sh]; if q[0] + sw < 0.0 || q[0] > all[2] { continue; }
            let n = if o == 0 { self.tr("ของคุณ").into() } else { self.name(o) }; self.piece(pen, o, q, &n, false, |a, pen, r, round| a.story_face(pen, k, r, round, 0.6)); self.hot(pen, q, act);
        } }
        let name = if i == 0 { self.tr("ของคุณ").to_string() } else { self.name(i) }; let t = self.ago(s.when); let q = [x + side, y + top, w - side * 2.0, h - top - foot];
        if let Some(o) = &own { self.mount(pen, o, [x, y, w, h], [top, side, foot], 1.0); /* (where the picture ends is seen, whatever their cloth is) */ pen.flat([q[0] - 2.0, q[1] - 2.0, q[2] + 4.0, q[3] + 4.0], self.edge_of_picture(o), 0.0, 0, 0.0, None); } self.story_face(pen, k, q, round, 1.0); self.hot(pen, [x, y, w * 0.33, h], Act::Step(-1)); self.hot(pen, [x + w * 0.33, y, w * 0.67, h], Act::Step(1));
        // how far along, and what else can be done; dark under it, whatever the photo is
        pen.fade([q[0], q[1], q[2], 76.0], [0.0; 3], [0.5, 0.0], [0.0, 1.0], [0.0, 1.0], round); let many = row.len(); let bars = if many > BARS { 1 } else { many }; let bw = (q[2] - 24.0 - (bars as f32 - 1.0) * 4.0) / bars as f32;
        for b in 0..bars { let bx = q[0] + 12.0 + b as f32 * (bw + 4.0); pen.flat([bx, q[1] + 11.0, bw, 3.0], [1.0, 1.0, 1.0, 0.38], 1.5, 0, 0.0, None); let t = r.t.min(1.0); let f = if many > BARS { (at as f32 + t) / many as f32 } else if b < at { 1.0 } else if b == at { t } else { 0.0 }; if f > 0.02 { pen.flat([bx, q[1] + 11.0, (bw * f).max(3.0), 3.0], [1.0; 4], 1.5, 0, 0.0, None); } }
        // which crew this is the row of; and whose it is, where nothing of theirs is hidden by it
        if let Some(n) = r.crew.map(|c| self.crew_name(c)).or((!r.title.is_empty()).then(|| r.title.clone())).map(|n| { if many > BARS { format!("{}/{many}  {n}", at + 1) } else { n } }) { self.label(pen, [q[0] + 12.0, q[1] + 27.0, q[2] - if wide { 60.0 } else { 100.0 }], &n, 13.5, true, WHITE); }
        let (end, cy) = match &own {
            Some(o) => { let b = foot - 4.0; let r = self.tag(pen, o, &name, &t, [x, y + h - b, w, b]); self.someone(pen, i, r); (r[0] + r[2], y + h - b / 2.0) }
            None => { let cy = y + h - foot / 2.0; let tw = self.long(pen, &t, 13.0, false); let nw = self.long(pen, &name, 15.0, true).min(w - 70.0 - tw); self.portrait(pen, i, [x + 6.0, cy - 17.0], 34.0, None); self.label(pen, [x + 50.0, cy - 11.0, w - 70.0 - tw], &name, 15.0, true, WHITE); self.label(pen, [x + 60.0 + nw, cy - 9.5, tw + 4.0], &t, 13.0, false, WHITE); self.someone(pen, i, [x, cy - 24.0, nw + tw + 68.0, 48.0]); (x + 62.0 + nw + tw, cy) }
        };
        if i == 0 && self.unsent(About::Story(k)).is_none() { let id = s.id.clone(); self.who_saw(&id); let l = end + 10.0; self.eyes_on(pen, k, [l, cy, x + w - side.max(4.0) - l]); }
        let ky = q[1] + 38.0; let mut kx = q[0] + q[2] - 24.0; if wide { self.knob(pen, [all[2] - 36.0, self.safe[0] + 36.0], icons::CLOSE, 24.0, WHITE, Act::Shut); } else { self.knob(pen, [kx, ky], icons::CLOSE, 23.0, WHITE, Act::Shut); kx -= 40.0; } self.knob(pen, [kx, ky], icons::MORE, 22.0, WHITE, Act::Desk(account::Do::Open(account::Desk::More(About::Story(k))))); if let Some(p) = s.photo.as_ref() { let p = self.pic(p); self.reel_sign(pen, p, q, true); }
        let by = y + h + 14.0 - if self.keys > 0.0 { self.keys } else { 0.0 }; if i == 0 { return if old { self.under_old(pen, k, [all[2], by]) } else { self.under_mine(pen, k, [all[2], by]) }; }
        // say something about it
        let Some(to) = self.answers_to(r, i) else { let why = r.crew.map(|c| self.hushed_until(c)).filter(|u| *u > self.now()).map(|u| self.hushed_till("คุณถูกให้เงียบไว้", u)); if let Some(t) = why { pen.text(all[2] / 2.0, by + 11.0, &t, None, Look { size: 13.5, side: Side::Centre, max: all[2] - 24.0, ..Look::default() }, c.soft, 1.0); } return };
        // (one press on a face is for one person. In a talk of a crew everybody would have it before them)
        let quick = if matches!(to, To::Many(_)) { 0 } else if wide || self.w > 520.0 { 6 } else if self.w < 360.0 { 3 } else { 4 }; let ew = 38.0; let (rx, rw) = (if wide { all[2] / 2.0 - 280.0 } else { 10.0 }, if wide { 560.0 } else { all[2] - 20.0 }); let fw = rw - if quick > 0 { quick as f32 * ew + 10.0 } else { 0.0 }; let slow = self.slowed(to);
        let sample = self.pretend(to); let hint = if self.time - r.sent < if sample { 4.0 } else { 1.8 } { self.tr(if sample { "ไม่มีใครได้อ่าน" } else { "ส่งแล้ว" }).to_string() } else if sample { self.tr("นี่คือตัวอย่าง").to_string() } else if slow > 0 { self.tr("ห้องนี้คุยช้าๆ พิมพ์ได้อีกใน {} วิ").replace("{}", &slow.to_string()) } else if let To::Many(_) = to { format!("{} {}", self.tr("ตอบในห้อง"), self.title(to)) } else { format!("{} {}", self.tr("ตอบ"), self.name(i)) }; let hint = self.fit(pen, &hint, Look { size: 14.5, ..Look::default() }, fw - 40.0);
        self.hot(pen, [rx - 10.0, by - 5.0, rw + 20.0, all[3] - by + 5.0], Act::Bar("reply")); pen.flat([rx, by, fw, 44.0], [0.16, 0.16, 0.17, 1.0], 22.0, 0, 0.0, None); self.slot(pen, Slot { id: "reply", at: [rx + 18.0, by + 10.0, fw - 66.0, 24.0], hit: [rx, by, fw - 40.0, 44.0], hint: &hint, size: 14.5, lines: false, secret: false }); if !self.text("reply").trim().is_empty() { self.knob(pen, [rx + fw - 23.0, by + 22.0], icons::SEND, 19.0, WHITE, Act::Enter("reply")); }
        for (e, q) in chats::QUICK.iter().take(quick).enumerate() { let q0 = [rx + fw + 10.0 + e as f32 * ew, by + 3.0, ew, 38.0]; let up = if self.under_mouse(pen, q0) { 4.0 } else { 0.0 }; pen.text(q0[0] + ew / 2.0, by + 6.0 - up, q, None, Look { size: 23.0, side: Side::Centre, ..Look::default() }, WHITE, 1.0); self.hot(pen, q0, Act::Quick(e)); }
    }
    /// Under one of your own there is something only when it did not get there. (For whom it is and until when stands with who saw it.)
    fn under_mine(&mut self, pen: &mut Pen, k: usize, [w, by]: [f32; 2]) {
        let a = About::Story(k); let Some(t) = self.unsent(a) else { return }; let l = w / 2.0 - 150.0; if t.is_empty() { self.waiting_row(pen, a, [w / 2.0 - 40.0, by, 300.0]); } else { let h = self.waiting_why(pen, a, Some([l, by - 2.0]), 300.0); self.waiting_row(pen, a, [l, by + h - 8.0, 300.0]); }
    }
    /// The line between a picture and the cloth it is framed in: the one the frame itself ends in, and where a year has none, the dark of its own paper.
    fn edge_of_picture(&self, o: &Suit) -> [f32; 4] { let (thick, line) = o.year.brim(self, o); if thick > 0.0 { line } else { solid([0.04; 3]) } }

    /// On the front of a crew: its stories, as one thing on what the crew has on its walls. The ones you have not seen are in it from the first on,
    /// and pressed it goes on from there. How high it is with what is under it: nothing, when there are none.
    pub(super) fn tale_strip(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3]) -> f32 {
        let [n, new] = self.tale_count(k); if n == 0 { return 0.0; } let v = self.tales(k); let wide = self.wide(); let c = self.tone(); let (pad, gap) = (12.0, 8.0); let may = self.may_tell(k); let sum = [self.tr("สตอรี่").to_string(), if new > 0 { format!("{} {new}", self.tr("ใหม่")) } else { String::new() }];
        // on a phone they fill the width; in a wide window it is as wide as what is in it
        let (tw, th, fit) = if wide { (96.0, 148.0, (((w - pad * 2.0 + gap) / 104.0).floor() as usize).clamp(3, 9)) } else { let m = n.clamp(2, 4) as f32; (((w - pad * 2.0 - gap * (m - 1.0)) / m).floor(), 132.0, 4) }; let tw = if n == 1 { 96.0 } else { tw }; let shown = n.min(fit); let row = shown as f32 * (tw + gap) - gap; let bw = if wide { (row + pad * 2.0 + if n == 1 { 230.0 } else { 0.0 }).max(300.0).min(w) } else { w }; let under = if n > 1 { 27.0 } else { 0.0 }; let r = [x, y, bw, 44.0 + th + under + pad]; // (whose it is stands under each, and nothing on it)
        match s { Some(s) => self.panel(pen, s, r), None => pen.flat(r, c.lift, 18.0, 0, 0.0, None) } self.hot(pen, r, Act::Crew(Do::Tale(k, usize::MAX))); let ink = s.map_or(c.ink, |s| { let a = self.cloth(s).accent; chats::clear([a[0], a[1], a[2]], c.paper) });
        let hw = self.label(pen, [x + pad + 2.0, y + 12.0, bw - 120.0], &sum[0], 15.0, true, c.ink); if new > 0 { self.label(pen, [x + pad + 12.0 + hw, y + 13.5, 80.0], &sum[1], 13.5, true, ink); }
        if may { let d = [x + bw - 26.0, y + 22.0]; self.plus(pen, d, c.paper); self.hot(pen, [d[0] - 22.0, d[1] - 22.0, 44.0, 44.0], Act::Crew(Do::Tell(k))); }
        // from the first new one on, and no place left empty at the end. What you just put up is there to be seen
        let mine = v.iter().any(|k| self.unsent(About::Story(*k)).is_some()); let first = if new == 0 || mine { n } else { v.iter().position(|k| !self.house.stories[*k].seen).unwrap_or(0) }; let from = first.min(n - shown); let left = n - from - shown;
        for p in 0..shown {
            let q = [x + pad + p as f32 * (tw + gap), y + 44.0, tw, th]; let round = if s.is_some() { 3.0 } else { 10.0 }; let Some(t) = v.get(from + p).copied() else { let i = c.ink; pen.flat(q, [i[0], i[1], i[2], 0.08], round, 0, 0.0, None); continue }; let fresh = !self.house.stories[t].seen; let Some(i) = self.house.find(&self.house.stories[t].by) else { continue };
            if fresh { let e = 2.5; pen.flat([q[0] - e, q[1] - e, q[2] + e * 2.0, q[3] + e * 2.0], [ink[0], ink[1], ink[2], 1.0], round + e, 0, 0.0, None); } self.story_face(pen, t, q, round, 0.42); let state = self.unsent(About::Story(t));
            let name = match state { Some("") => self.tr("กำลังส่ง").into(), Some(_) => self.tr("ยังไม่ได้ส่ง").into(), None if i == 0 => self.tr("ของคุณ").into(), None => self.name(i) };
            if n > 1 { self.portrait(pen, i, [q[0], q[1] + th + 8.0], 19.0, None); self.label(pen, [q[0] + 24.0, q[1] + th + 8.5, tw - 24.0], &name, 12.5, fresh, if fresh { c.ink } else { c.soft }); } let more = left > 0 && p + 1 == shown; if more { /* (words of its own in the middle are not read through the number) */ let s = &self.house.stories[t]; let dusk = if (s.photo.is_none() || s.mid) && !s.text.is_empty() { 0.88 } else { 0.5 }; pen.flat(q, [0.0, 0.0, 0.0, dusk], round, 0, 0.0, None); pen.text(q[0] + tw / 2.0, q[1] + th / 2.0 - 15.0, &format!("+{left}"), None, Look { size: 22.0, bold: true, side: Side::Centre, ..Look::default() }, WHITE, 1.0); }
            self.glow(pen, q, round); self.hot(pen, [q[0], q[1], tw, th + under], Act::Crew(Do::Tale(k, t)));
            // one alone: beside it whose it is, and what it says
            if n == 1 { let l = q[0] + tw + 14.0; let room = x + bw - pad - l; self.portrait(pen, i, [l, q[1] + 6.0], 24.0, None); self.label(pen, [l + 32.0, q[1] + 7.5, room - 32.0], &name, 16.0, true, c.ink); let (when, text) = (self.ago(self.house.stories[t].when), self.house.stories[t].text.clone()); self.label(pen, [l, q[1] + 36.0, room], &when, 13.0, false, c.soft); if !text.is_empty() { let look = Look { size: 14.5, max: room, lead: 1.4, ..Look::default() }; let text = pen.kit.ty.cut(&text, None, look, 3).unwrap_or(text); pen.text(l, q[1] + 60.0, &text, None, look, c.ink, 1.0); } }
        }
        r[3] + if wide { 18.0 } else { 12.0 }
    }
    /// Nothing is up in this crew yet: where one posts something is also where a story begins.
    pub(super) fn two_ways(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let half = ((w - 10.0) / 2.0).floor().min(260.0); let id = self.house.crews[k].id.clone(); let begun = self.house.half.get(&format!("board {id}")).filter(|h| !h.text.trim().is_empty()).map(|h| format!("{}{}", self.tr("ร่าง: "), h.text.replace('\n', " ")));
        for (n, (path, t, act)) in [(icons::IMAGE, begun.unwrap_or(self.tr("ลงบอร์ด").into()), Do::Post(k)), (icons::ADD, self.tr("เพิ่มสตอรี่").into(), Do::Tell(k))].into_iter().enumerate() { let r = [x + n as f32 * (half + 10.0), y, half, 54.0]; self.box_to_press(pen, s, r, 27.0); let look = Look { size: 15.0, bold: true, ..Look::default() }; let t = self.fit(pen, &t, look, half - 58.0); let tw = self.long(pen, &t, 15.0, true); let from = r[0] + (half - tw - 30.0) / 2.0; pen.icon([from + 10.0, y + 27.0], path, 21.0, c.ink, 1.0); pen.text(from + 30.0, y + 16.5, &t, None, look, c.ink, 1.0); self.hot(pen, r, Act::Crew(act)); } 54.0
    }
}
