//! Calling somebody by name in what you write. While the name is being typed whoever it may be is offered above the field, by the name people know
//! them by; what is written is their name in addresses, for that is what the server reads. What calls somebody stands out in what was said
//! (words.rs), and only what does: whom a message calls is the server's to say.
use super::{net::{all, encode, Want}, *};
use crate::words::{self, Call};
use serde_json::Value;

/// Who can be called. (Not their place in the list: that one may be another by the time it is pressed.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Whom { Person(usize), Rank(usize), Everybody, /// one of what begins with "/" (slash.rs), which is offered in the same place
    Slash(usize) }

#[derive(Default)]
pub(super) struct Naming {
    /// the talk it is about; who the server says can be called there; is that all of them; and which beginnings of a name were asked for
    talk: String, there: Vec<usize>, whole: bool, asked: HashSet<String>, due: Option<(i64, String)>,
    /// what is being typed, which of those offered return would take, and whether somebody does not want to be offered any
    word: String, at: usize, shut: bool }

/// So many are offered; so long a name is looked for; a rank more people have than that is called only by whoever may call everybody (shared/crews.ts).
const OFFERED: usize = 5; const LONGEST: usize = 24; const RANK: u32 = 25;
const EVERY: [&str; 2] = ["ทุกคน", "everyone"];

/// How well a name goes with what was typed: 0 begins with it, 1 one of its words does, 2 it is somewhere in it.
fn fit(name: &str, q: &str) -> Option<u8> { let n = name.to_lowercase(); if n.starts_with(q) { Some(0) } else if n.split(|c: char| c.is_whitespace() || matches!(c, '_' | '.' | '-')).any(|w| w.starts_with(q)) { Some(1) } else if n.contains(q) { Some(2) } else { None } }

impl App {
    /// A name begun at the end of what stands in the field: whose conversation, where its @ is, and what there is of it so far.
    fn begun(&self, id: &str) -> Option<(To, usize, String)> {
        let to = self.whom(id).filter(|t| !matches!(t, To::One(_)))?; let t = self.text(id); let at = t.rfind('@')?; if t[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || "_@.".contains(c)) { return None; }
        let q = &t[at + 1..]; if q.chars().count() > LONGEST || q.contains('\n') || q.ends_with(char::is_whitespace) || q.starts_with(char::is_whitespace) { return None; } Some((to, at, q.to_lowercase()))
    }
    /// Everybody known here who would hear it if they were called in that conversation.
    fn callable(&self, to: To) -> Vec<usize> {
        let h = &self.house; let mut v: Vec<usize> = vec![]; let mut add = |i: Option<usize>| if let Some(i) = i && i != 0 && !v.contains(&i) && !h.rooms[i].handle.is_empty() && h.rooms[i].bond != Bond::Blocked { v.push(i); };
        let g = match to { To::One(_) => return v, To::Many(g) => g, /* under a post: whoever made it, whoever said something there, and your friends */ To::Under(_) => { add(self.host(to)); for m in h.talk(to).iter().rev().take(60) { add(h.find(&m.by)); } for i in 1..h.rooms.len() { if h.rooms[i].bond == Bond::Friend { add(Some(i)); } } return v; } };
        match self.crew_of(to) {
            // (in a crew of 2,000 those are whoever spoke lately, whoever is here, and whom the server says)
            Some((c, t)) => { for m in h.talk(to).iter().rev().filter(|m| !m.me && !m.note).take(60) { add(h.find(&m.by)); } for w in &h.crews[c].talks[t].here { add(h.find(w)); } if self.naming.talk == h.groups[g].id { for i in &self.naming.there { add(Some(*i)); } } }
            None => for w in &h.groups[g].who { add(h.find(w)); },
        } v
    }
    /// Who is offered for it, the likeliest first.
    pub(super) fn offered_names(&self, id: &str) -> Vec<Whom> {
        let Some((to, _, q)) = self.begun(id) else { if self.naming.shut && self.naming.word == self.text(id) { return vec![]; } return self.slashes(id).into_iter().map(Whom::Slash).collect() }; if self.naming.shut && self.naming.word == q { return vec![]; }
        let mut v: Vec<(u8, bool, usize, Whom)> = self.callable(to).into_iter().enumerate().filter_map(|(n, i)| { let r = &self.house.rooms[i]; Some((fit(&r.name, &q).into_iter().chain(fit(&r.handle, &q)).min()?, !r.here, n, Whom::Person(i))) }).collect();
        // all of it stands there: there is nothing left to offer
        if v.iter().any(|x| matches!(x.3, Whom::Person(i) if self.house.rooms[i].handle.to_lowercase() == q)) { return vec![]; }
        let mut every = false; if let Some((c, _)) = self.crew_of(to) {
            let loud = self.crew_may(c, "all"); every = loud && (q.is_empty() || EVERY.iter().any(|e| e.starts_with(&q)));
            for (n, r) in self.house.crews[c].ranks.iter().enumerate().filter(|(_, r)| !r.base && r.n > 0 && (loud || r.n <= RANK)) { let name = r.name.to_lowercase(); if name == q { return vec![]; } if let Some(f) = fit(&name, &q) { v.push((f, true, 1000 + n, Whom::Rank(n))); } }
        }
        v.sort_by_key(|x| (x.0, x.1, x.2)); v.truncate(OFFERED - usize::from(every)); v.into_iter().map(|x| x.3).chain(every.then_some(Whom::Everybody)).collect()
    }
    /// Are names being offered? Then the arrows, tab and return are for them (`key`), and not for the field.
    pub fn names_open(&self) -> bool { self.sought_open() || self.recall_open() || self.naming_open() }
    fn naming_open(&self) -> bool { let id = self.field_now(); self.live == id && self.whom(id).is_some_and(|to| self.in_front(to)) && (self.typing || self.time - self.web.since < 0.6) && !self.offered_names(id).is_empty() }
    /// The one that return would take.
    pub(super) fn names_at(&self) -> Option<Whom> { self.offered_names(self.field_now()).get(self.naming.at).copied() }
    pub(super) fn naming_key(&mut self, k: &str) -> bool {
        if matches!(k, "up" | "down") && self.sought_open() { self.sought_key(k); return true; } if matches!(k, "up" | "down") && self.recall_open() { self.recall_key(k); return true; } if !matches!(k, "up" | "down" | "tab" | "return" | "escape") || !self.naming_open() { return false; } let v = self.offered_names(self.field_now()); let at = self.naming.at.min(v.len() - 1);
        let q = self.begun(self.field_now()).map_or_else(|| self.text(self.field_now()), |b| b.2); let at = if self.naming.word == q { at } else { 0 }; self.naming.word = q;
        match k { "up" => self.naming.at = (at + v.len() - 1) % v.len(), "down" => self.naming.at = (at + 1) % v.len(), "escape" => self.naming.shut = true, _ => self.call_in(v[at]) } self.asks.push(Ask::Tick); true
    }
    /// The name goes in where it was begun, and one goes on writing.
    pub(super) fn call_in(&mut self, w: Whom) {
        if let Whom::Slash(k) = w { return self.slash_in(k); } let id = self.field_now(); let Some((to, at, _)) = self.begun(id) else { return }; let name = match w { Whom::Person(i) => self.house.rooms[i].handle.clone(), Whom::Everybody => EVERY[usize::from(self.lang != crate::say::Lang::Thai)].into(), Whom::Rank(n) => match self.crew_of(to).and_then(|(c, _)| self.house.crews[c].ranks.get(n)) { Some(r) => r.name.clone(), None => return }, Whom::Slash(_) => return };
        let t = self.text(id); self.drafts.insert(to, format!("{}@{name} ", &t[..at])); self.scribbled = Some(self.time); self.live = id; self.asks.push(Ask::Focus);
    }
    pub(super) fn naming_tick(&mut self) {
        let id = self.field_now(); let Some((to, _, q)) = self.begun(id) else { if self.live == id && self.text(id).starts_with('/') { let t = self.text(id); if self.naming.word != t { (self.naming.word, self.naming.at, self.naming.shut) = (t, 0, false); } return; } if !self.naming.word.is_empty() || self.naming.shut { (self.naming.word, self.naming.at, self.naming.shut) = (String::new(), 0, false); } return };
        if self.naming.word != q { (self.naming.word, self.naming.at, self.naming.shut) = (q.clone(), 0, false); } let (Some((c, _)), To::Many(g)) = (self.crew_of(to), to) else { return }; if !self.net.on() { return; } let talk = self.house.groups[g].id.clone();
        if self.naming.talk != talk { let n = &mut self.naming; (n.talk, n.whole, n.due) = (talk.clone(), false, None); n.there.clear(); n.asked.clear(); } if self.naming.whole || self.naming.asked.contains(&q) { return; }
        // (every letter is not worth a question: the first one is, and then whenever somebody stops for a moment)
        let now = self.now(); match &self.naming.due { Some((at, w)) if *w == q => if now < *at { return; }, _ => { self.naming.due = Some((now + if self.naming.asked.is_empty() { 0 } else { 180 }, q)); return; } }
        self.naming.due = None; self.naming.asked.insert(q.clone()); let path = format!("/api/crews/{}/people?q={}&room={talk}", self.house.crews[c].id, encode(&q)); self.call(Want::Names { talk, q }, "GET", &path, None);
    }
    pub(super) fn names_are(&mut self, talk: String, q: String, status: u32, v: &Value) {
        if self.naming.talk != talk { return; } if !(200..300).contains(&status) { self.naming.asked.remove(&q); self.naming.due = Some((self.now() + 5_000, q)); return; }
        for p in all(v, "people") { let i = self.meet(&p["user"]); if !self.naming.there.contains(&i) { self.naming.there.push(i); } } if q.is_empty() && v["after"].is_null() { self.naming.whole = true; } self.asks.push(Ask::Tick);
    }

    // ---- what calls somebody
    /// Whom these words call, as far as that can be known before the server has said it.
    pub(super) fn calls_out(&self, to: To, t: &str) -> Vec<String> {
        if !t.contains('@') { return vec![]; } let Some((c, _)) = self.crew_of(to) else { return vec![] }; let loud = self.crew_may(c, "all"); let one = |w: String| Call { word: w, shown: String::new(), you: false };
        let mut v: Vec<Call> = self.callable(to).into_iter().map(|i| one(self.house.rooms[i].handle.to_lowercase())).collect(); for r in &self.house.crews[c].ranks { if if r.base { loud } else { loud || r.n <= RANK } { v.push(one(r.name.to_lowercase())); } } if loud { v.extend(EVERY.map(|e| one(e.into()))); }
        words::called(t, &v).into_iter().map(|x| v[x.1].word.clone()).collect()
    }
    /// What was said, with those it calls by the names they have.
    pub(super) fn called_out(&self, to: To, m: &Msg) -> String { let c = self.calls_in(to, m); let mut t = m.text.clone(); for (r, n) in words::called(&m.text, &c).into_iter().rev() { t.replace_range(r, &format!("@{}", c[n].shown)); } t }
    /// The same for something that was said, with the names people have now.
    pub(super) fn calls_in(&self, to: To, m: &Msg) -> Vec<Call> {
        if !m.text.contains('@') { return vec![]; } let h = &self.house; let named = |i: usize| Call { word: h.rooms[i].handle.to_lowercase(), shown: if h.rooms[i].name.is_empty() { h.rooms[i].handle.clone() } else { h.rooms[i].name.chars().take(40).collect() }, you: i == 0 };
        if let To::Under(_) = to { return std::iter::once(0).chain(self.callable(to)).filter(|i| !h.rooms[*i].handle.is_empty()).map(named).collect(); }
        let To::Many(g) = to else { return vec![] }; let Some((c, _)) = self.crew_of(to) else { return std::iter::once(0).chain(h.groups[g].who.iter().filter_map(|w| h.find(w))).filter(|i| !h.rooms[*i].handle.is_empty()).map(named).collect() };
        let k = &h.crews[c]; let mine = |r: &crate::data::Rank| r.base || k.me.as_ref().is_some_and(|m| m.ranks.contains(&r.id));
        m.calls.iter().map(|w| {
            if let Some(i) = h.rooms.iter().position(|r| !r.crew && !r.handle.is_empty() && r.handle.to_lowercase() == *w) { return named(i); }
            let r = k.ranks.iter().find(|r| r.name.to_lowercase() == *w); Call { word: w.clone(), shown: r.map_or(w.clone(), |r| r.name.clone()), you: !m.me && (EVERY.contains(&w.as_str()) || r.is_some_and(mine)) }
        }).collect()
    }

    // ---- how it looks
    /// Those who are offered, over the composer, whose top is `foot`.
    pub(super) fn names_over(&mut self, pen: &mut Pen, id: &'static str, [x, w]: [f32; 2], foot: f32, roof: f32) {
        if self.live != id || !(self.typing || self.time - self.web.since < 0.6) { return; } let Some((to, q)) = self.begun(id).map(|b| (b.0, b.2)).or_else(|| Some((self.whom(id)?, String::new()))).filter(|b| self.in_front(b.0)) else { return }; let mut v = self.offered_names(id); let c = self.tone(); let crew = self.crew_of(to);
        // whoever may not call everybody hears that here, and not by nobody coming
        let no = v.is_empty() && !self.naming.shut && q.chars().count() > 1 && crew.is_some_and(|(c, _)| !self.crew_may(c, "all")) && EVERY.iter().any(|e| e.starts_with(&q)); if v.is_empty() && !no { return; }
        const ROW: f32 = 48.0; v.truncate((((foot - roof - 30.0) / ROW) as usize).max(1)); let (l, pw) = if self.wide() && id == "talk" { (x + 54.0, (w - 70.0).min(380.0)) } else { (x + 10.0, w - 20.0) }; let ph = if no { 44.0 } else { v.len() as f32 * ROW + 10.0 }; let y = (foot - ph - 8.0).round();
        self.shade(pen, [l, y, pw, ph], 16.0); pen.flat([l, y, pw, ph], c.paper, 16.0, 0, 0.0, None); pen.flat([l, y, pw, ph], c.line, 16.0, 0, 1.0, None); self.hot(pen, [l, y, pw, ph], Act::Panel);
        if no { let t = self.tr("เรียกทุกคนพร้อมกันได้เฉพาะยศที่มีสิทธิ์นี้"); self.label(pen, [l + 16.0, y + 12.0, pw - 32.0], t, 14.0, false, c.soft); return; }
        let at = self.naming.at.min(v.len() - 1); let keys = self.wide();
        for (n, k) in v.into_iter().enumerate() {
            let r = [l + 5.0, y + 5.0 + n as f32 * ROW, pw - 10.0, ROW]; if keys && n == at { pen.flat(r, c.lift, 12.0, 0, 0.0, None); } self.glow(pen, r, 12.0); let tx = r[0] + 52.0; let room = r[2] - 62.0; let mid = [r[0] + 25.0, r[1] + ROW / 2.0];
            let (name, under) = match k {
                Whom::Person(i) => { self.worn_face(pen, i, [mid[0] - 17.0, mid[1] - 17.0], 34.0, Some(c.paper)); (self.name(i), format!("@{}", self.house.rooms[i].handle)) }
                Whom::Rank(n) => { let Some(k) = crew.and_then(|(c, _)| self.house.crews[c].ranks.get(n)).cloned() else { continue }; let ink = crews::colour(&k.colour).map_or(c.ink, |a| chats::clear([a[0], a[1], a[2]], c.paper)); pen.icon(mid, icons::CROWN, 22.0, ink, 1.0); (k.name, format!("{} {}", k.n, self.tr("คน"))) }
                Whom::Slash(k) => { pen.text(mid[0], mid[1] - 13.0, "/", None, Look { size: 20.0, bold: true, side: Side::Centre, ..Look::default() }, c.soft, 1.0); (slash::SLASH[k].0.to_string(), self.slash_says(k)) }
                Whom::Everybody => { pen.icon(mid, icons::PEOPLE_LINE, 22.0, c.ink, 1.0); (format!("@{}", EVERY[usize::from(self.lang != crate::say::Lang::Thai)]), self.tr("เรียกทุกคนที่เห็นห้องนี้").into()) }
            };
            self.label(pen, [tx, r[1] + 5.0, room], &name, 15.0, true, c.ink); self.label(pen, [tx, r[1] + 26.0, room], &under, 12.5, false, c.soft); self.hot(pen, r, Act::Call(k));
        }
    }
}
