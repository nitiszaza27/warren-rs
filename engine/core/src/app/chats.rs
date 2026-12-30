//! Talking: a list of everybody you talk with, a conversation, and the same conversation in a small window over whatever else
//! you are looking at. A conversation wears the page of whoever it is with, or whatever you chose for it (suit.rs); one that
//! wears nothing has the app's own colours, and only what you say is in the colour of their page.
use super::{alone::Spot, bar::{on, solid, Slot, RED}, era::{hex, hue}, stand::{End, Stands}, suit::{corners, held, Suit, Year, LOOKS}, *};
use crate::words;

/// What a message can be answered with in one press; every other one is behind them (pick.rs).
pub(super) const QUICK: [&str; 6] = ["❤️", "😂", "😮", "😢", "🔥", "👍"];
const GAP: i64 = 5 * 60_000;
/// In a field that nobody reads.
pub(super) const TRY: &str = "นี่คือตัวอย่าง ลองพิมพ์ดู";
/// How the name ends of the line that says a look was chosen.
const DYED: &str = "-look";
/// A name to stand before what somebody said, where both share one line: as many of its words as make a short one, so that what was said is seen too.
fn short(name: &str) -> String {
    const MOST: usize = 12; let long = |t: &str| t.chars().count(); if long(name) <= MOST { return name.into(); } let mut t = String::new();
    for w in name.split_whitespace() { if !t.is_empty() && long(&t) + 1 + long(w) > MOST { break; } if !t.is_empty() { t.push(' '); } t.push_str(w); } if long(&t) > MOST { t = t.chars().take(MOST - 1).collect::<String>() + "…"; } t
}

/// How the place to write lies (`App::writing_lies`).
struct Written { col: [f32; 2], small: bool, look: Look, lead: f32, lines: f32, pad: f32, fw: f32, tw: f32, fh: f32, who: f32, re: f32, tried: f32, tall: f32 }

impl App {
    /// Every conversation, the last one first.
    pub(super) fn talks(&self) -> Vec<To> {
        let mut v: Vec<To> = (1..self.house.rooms.len()).filter(|i| { let r = &self.house.rooms[*i]; r.bond != Bond::Blocked && !r.far() && !r.unlisted && (!r.talk.is_empty() || (r.chat.is_some() && (r.last > 0 || r.bond == Bond::Friend))) }).map(To::One).chain((0..self.house.groups.len()).filter(|g| { let g = &self.house.groups[*g]; !g.out && !g.far && g.crew.is_empty() }).map(To::Many)).collect();
        v.sort_by_key(|t| -self.said_last(*t)); v
    }
    /// When something was last said there. Another look is nothing said: the list stays as it was.
    pub(super) fn said_last(&self, to: To) -> i64 { let known = match to { To::One(i) => self.house.rooms[i].last, To::Many(g) => self.house.groups[g].last, To::Under(_) => 0 }; self.house.talk(to).iter().rev().find(|m| !m.id.ends_with(DYED)).map_or(0, |m| m.when).max(known) }
    pub(super) fn title(&self, to: To) -> String { match to { To::One(i) => self.name(i), To::Under(_) => self.host(to).map_or(String::new(), |i| self.name(i)), To::Many(g) => { let g = &self.house.groups[g]; if !g.name.is_empty() { return g.name.clone(); } if g.who.is_empty() && g.crew.is_empty() { return self.tr("ห้องคุย").into(); } g.who.iter().filter_map(|w| self.house.find(w)).map(|i| self.name(i)).collect::<Vec<_>>().join(", ") } } }
    /// The last thing said, on one line, and when.
    pub(super) fn last(&self, to: To) -> (String, i64) {
        let Some(m) = self.house.talk(to).iter().rev().find(|m| (!m.note || m.did == nudge::DID || m.did == number::CAME) && !self.folded(m)) else { let at = self.said_last(to); if let To::Many(g) = to && let Some(v) = self.number_of(g) { return (format!("{} {v}", self.tr("เลขห้อง")), at); } return (if at > 0 { String::new() } else { self.tr("ยังไม่เคยคุยกัน").into() }, at) };
        if m.did == nudge::DID { return (self.nudge_told(to, m), m.when); } if m.did == number::CAME { return (m.text.clone(), m.when); } if let Some(t) = self.done_by(to, m) { return (t, m.when); }
        let t = if let Some(c) = m.card.as_ref().filter(|_| m.text.is_empty()) { self.tr(if c.kind == "post" { "ส่งโพสต์" } else { "ตอบสตอรี่" }).to_string() } else if m.text.is_empty() { self.sent(m).to_string() } else { self.told_short(&m.text) };
        let who = if m.me { self.tr("คุณ: ").to_string() } else if let (To::Many(_), Some(i)) = (to, self.house.find(&m.by)) { format!("{}: ", short(&self.name(i))) } else { String::new() };
        (format!("{who}{t}"), m.when)
    }
    /// The colour of what you say to somebody: their page's own.
    pub(super) fn accent(&self, to: To) -> [f32; 4] {
        let i = match to { To::One(i) => i, To::Under(_) if let Some(i) = self.host(to) => i, _ => return solid(self.tone().ink) }; let r = &self.house.rooms[i];
        match r.era.as_ref().filter(|e| !e.id.is_empty()) { Some(e) => hue(hex(Year::like(&e.id).says()), e.hue), None => solid(self.own_colour(i)) }
    }

    // ---- what happens to a conversation
    /// Whose place it is that something is said in: whoever made the post.
    pub(super) fn host(&self, to: To) -> Option<usize> { self.house.find(&self.house.posts[self.house.under(to)?].by) }
    /// Something said, for the sheets about it.
    pub(super) fn about_said(&self, to: To, k: usize) -> account::About { match self.house.under(to) { Some(p) => account::About::Note(p, k), None => account::About::Said(to, k) } }
    /// Where the words go that are said now: under the post that is open, in the small window, or in the conversation that is open.
    pub(super) fn field_now(&self) -> &'static str { if matches!(self.over, Some(over::Over::Post(_))) { "note" } else if self.pop.is_some() && !self.place.talks() { "pop" } else if matches!(self.place, Place::Post(_)) { "note" } else { "talk" } }
    /// The conversation that takes what is dropped, pasted or chosen now.
    pub(super) fn taker(&self) -> Option<To> { let id = self.field_now(); if id == "talk" && !self.place.talks() { return None; } self.whom(id).filter(|to| self.in_front(*to) && !self.under_shut(*to)) }
    pub(super) fn field_of(&self, to: To) -> &'static str { if matches!(to, To::Under(_)) { "note" } else if self.pop == Some(to) { "pop" } else { "talk" } }
    /// Does nothing lie over what this is said in? (An open post is lifted over everything where there is room for a sheet.)
    pub(super) fn in_front(&self, to: To) -> bool { match &self.over { None => true, Some(over::Over::Post(_)) => matches!(to, To::Under(_)), _ => false } }
    /// Is this one in front of you?
    pub(super) fn sees(&self, to: To) -> bool { if let To::Under(_) = to { return self.front && self.in_front(to) && self.whom("note") == Some(to); } self.front && self.over.is_none() && (self.pop == Some(to) || (self.place.talks() && self.chat == Some(to)) || (matches!((self.place, to), (Place::Page(a), To::One(b)) if a == b) && self.page_talks(self.cur()))) }
    pub(super) fn read(&mut self, to: To) { self.uncalled(to); if self.house.unread(to) > 0 { *self.house.unread_mut(to) = 0; self.asks.push(Ask::Save); self.net_read(to); } }
    pub(super) fn hear(&mut self, to: To, mut m: Msg) {
        // (what is said under a post rings nobody's phone from here: the bell tells of it)
        if let Some(k) = self.house.under(to) { m.born = self.time; let p = &mut self.house.posts[k]; p.notes.push(m); p.said = (p.said + 1).max(p.notes.len() as u32); return self.asks.extend([Ask::Save, Ask::Tick]); }
        let shut = self.folded(&m); let what = self.sent(&m); m.born = self.time; if !m.note { self.listed(to); } self.end_is(to, &m.id); let (me, text, called) = (m.me || m.note || shut, m.text.clone(), m.called); let crew = self.crew_of(to); let calm = crew.is_some_and(|(c, _)| !called && self.house.crews[c].me.as_ref().is_none_or(|m| m.notify != "all")); self.house.talk_mut(to).push(m); self.writing.remove(&to); self.web.rev += 1; if let To::One(i) = to { self.stale[i] = true; }
        self.asks.push(Ask::Save); if me { return; }
        if self.sees(to) { self.net_read(to); } else if match to { To::One(i) => self.house.rooms[i].talks_far, To::Many(g) => self.house.groups[g].far, To::Under(_) => true } || self.hushed(to) == Some(true) || calm { *self.house.unread_mut(to) += 1; } else { *self.house.unread_mut(to) += 1; if called && let Some((c, t)) = crew { self.house.crews[c].talks[t].named += 1; } if !self.disturbed() { return; } self.toast = Some((to, self.time)); if !self.may_ring(if crew.is_some() { "crews" } else { "messages" }) { return; } let who = match crew { Some((c, _)) => format!("{}, {}", self.crew_name(c), self.title(to)), None => self.title(to) }; let text = if crew.is_some() { self.last(to).0 } else if text.is_empty() { what.into() } else { text }; let path = self.way_to(to); self.asks.push(Ask::Ring { who, text, path }); }
    }
    /// You say something.
    pub(super) fn utter(&mut self, to: To, text: String, photo: Option<String>, card: Option<Card>) {
        let (photo, paper) = match photo.as_deref().and_then(papers::of) { Some(p) => (None, Some(p)), None => (photo, None) };
        let re = self.re.remove(&to).and_then(|id| self.house.talk(to).iter().find(|m| m.id == id).map(|m| Quote { id: id.clone(), who: self.speaker(to, m), text: if m.text.is_empty() { self.sent(m).into() } else { m.text.clone() }, gone: false }));
        let id = self.name_it(); let by = if matches!(to, To::Under(_)) { self.house.rooms[0].id.clone() } else { String::new() }; let m = Msg { id: id.clone(), when: self.now(), me: true, by, text: words::plain(&text), raw: words::kept(&text), photo, paper, re, card, calls: self.calls_out(to, &words::plain(&text)), born: self.time, state: if self.net.on() { State::Going } else { State::Said }, ..Msg::default() };
        self.dyeing = false; if let To::Many(g) = to { self.house.groups[g].far = false; /* whoever writes in it has said yes */ } self.listed(to); self.house.talk_mut(to).push(m); if let Some(k) = self.house.under(to) { let p = &mut self.house.posts[k]; p.said = (p.said + 1).max(p.notes.len() as u32); self.low = true; } for p in [Pane::Talk(to), Pane::Small(to)] { self.rolls.remove(&p); } if let To::One(i) = to { self.rolls.remove(&Pane::Window(i)); self.stale[i] = true; }
        self.seek_no_more(); self.web.rev += 1; self.asks.push(Ask::Save); self.net_say(to, &id);
    }
    pub(super) fn speaker(&self, to: To, m: &Msg) -> String { if m.me { self.tr("คุณ").into() } else if let To::One(i) = to { self.name(i) } else { self.house.find(&m.by).map_or(String::new(), |i| self.name(i)) } }
    /// The message under a finger.
    pub(super) fn said_at(&self, p: [f32; 2]) -> Option<(To, usize)> { self.rows.iter().rev().find(|(to, _, r)| self.in_front(*to) && p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]).map(|r| (r.0, r.1)) }
    /// The mouse's other button.
    pub fn second(&mut self, x: f32, y: f32) { let [x, y] = [x, y].map(|v| self.from_window(v)); if self.hit([x, y]) == Act::Browse(browse::Do::Face) { return self.web_other([x, y]); } if let Some((to, k)) = self.said_at([x, y]) { self.act(Act::Menu(to, k)); } else if !self.dots_at([x, y]) && self.net.on() && matches!(self.hit([x, y]), Act::Tab(_)) { self.act(Act::Set(settings::Set::Keys)); } }

    pub(super) fn chatter(&mut self, a: Act) {
        match a {
            Act::Open(to) => { self.mine.later = None; let place = self.crew_of(to).map_or(Place::Chats, |c| Place::Crew(c.0)); self.walk(ways::Way { place, chat: Some(to) }); self.live = "talk"; self.asks.retain(|a| *a != Ask::Blur); if self.wide() { self.asks.push(Ask::Focus); } self.read(to); self.net_open(to); self.look_in(); }
            Act::Pop(to) if !self.wide() => self.act(Act::Open(to)),
            Act::Pop(to) => { if self.over.is_some() { self.act(Act::Shut); } if self.place == Place::Chats || !self.wide() || self.crew_of(to).is_some() { return self.act(Act::Open(to)); } if self.pop != Some(to) || self.pops.to == 0.0 { self.pops.set(0.0); } self.pop = Some(to); self.pops.to = 1.0; self.toast = None; self.live = "pop"; self.asks.push(Ask::Focus); self.read(to); self.net_open(to); self.look_in(); }
            Act::PopShut => { self.pops.to = 0.0; self.asks.push(Ask::Blur); }
            Act::Attach => self.pick(false),
            Act::Menu(to, k) => { let id = self.house.talk(to).get(k).filter(|m| !m.note).map(|m| m.id.clone()); self.menu = if self.menu.as_ref().map(|m| &m.1) == id.as_ref() { None } else { id.map(|id| (to, id)) }; if self.menu.is_some() { self.know_whose(self.about_said(to, k)); } }
            Act::React(to, k, e) => { self.menu = None; self.mark_with(to, k, QUICK.get(e).map(|e| e.to_string())); }
            Act::Marked(to, k, n) => { let e = self.house.talk(to).get(k).and_then(|m| m.marks.get(n)).map(|m| m.e.clone()); self.mark_with(to, k, e); }
            Act::Burst(to, k) => self.burst_said(to, k), Act::Paper(to, k) => self.paper_deed(to, k, false), Act::Fetch(to, k) => self.paper_deed(to, k, true),
            Act::Answered(to, k) => self.to_answered(to, k),
            Act::Mend(to, k) => { self.menu = None; self.mend_this(to, k); }
            Act::Reply(to, k) => { self.menu = None; if let Some(id) = self.house.talk(to).get(k).map(|m| m.id.clone()) { self.re.insert(to, id); } self.live = self.field_of(to); self.asks.push(Ask::Focus); }
            // opened where the one it wears can be seen
            Act::Looks => self.looks_open(), Act::Looked(p) => { self.texts.remove("dye"); self.part = p; self.rolls.remove(&Pane::Dyes); self.asks.push(Ask::Tick); }
            Act::Dye(to, k) => { self.owning = None; self.dye(to, k); } Act::Own(d) => self.own_deed(d),
            Act::NoReply => if self.unmend() {} else if let Some(to) = self.whom(self.field_now()) { self.re.remove(&to); },
            Act::Unsay(to, k) => { self.menu = None; if k < self.house.talk(to).len() { let m = self.house.talk_mut(to).remove(k); if let Some(p) = self.house.under(to) { let p = &mut self.house.posts[p]; p.said = p.said.saturating_sub(1); } self.unquote(to, &m.id); self.web.rev += 1; self.asks.push(Ask::Save); self.net_unsay(to, &m.id); } }
            // the server said why: sending the same again changes nothing, so the words go back to where they are written
            Act::Again(to, k) if self.house.talk(to).get(k).is_some_and(|m| m.photo.is_none() && m.paper.is_none() && self.why_not(m).is_some()) => { let m = self.house.talk_mut(to).remove(k); if let Some(p) = self.house.under(to) { let p = &mut self.house.posts[p]; p.said = p.said.saturating_sub(1); } let was = self.drafts.get(&to).cloned().unwrap_or_default(); self.drafts.insert(to, if was.trim().is_empty() { m.text } else { format!("{}\n{was}", m.text) }); self.web.rev += 1; self.live = self.field_of(to); self.asks.extend([Ask::Save, Ask::Focus]); }
            Act::Again(to, k) => { let id = self.house.talk_mut(to).get_mut(k).map(|m| { m.state = State::Going; m.id.clone() }); if let Some(id) = id { self.net_say_again(to, &id); } }
            // (an address of ours is a place in here, on every machine)
            Act::Link(to, k) => if let Some(url) = self.house.talk(to).get(k).and_then(|m| leads::link(&m.text)).map(String::from) { if let Some(p) = self.ours(&url) { self.go(p); } else { self.asks.push(Ask::Open { url }); } }, Act::Call(w) => self.call_in(w),
            Act::NewChat => { self.texts.remove("who"); self.lift_up(over::Over::NewChat(vec![])); }
            Act::Choose(i) => if let Some(over::Over::NewChat(v)) = &mut self.over { if let Some(k) = v.iter().position(|x| *x == i) { v.remove(k); } else { v.push(i); } },
            Act::Start => if let Some(over::Over::NewChat(v)) = self.over.take() {
                let to = match v.as_slice() { [] => return, [i] => To::One(*i), many => { let mut who: Vec<String> = many.iter().map(|i| self.house.rooms[*i].id.clone()).collect(); who.sort();
                    let same = self.house.groups.iter().position(|g| { let mut w = g.who.clone(); w.sort(); w == who }); let g = same.unwrap_or_else(|| { let id = self.name_it(); self.house.groups.push(Group { id, who, ..Group::default() }); self.house.groups.len() - 1 }); if same.is_none() { self.net_group(g); } To::Many(g) } };
                self.act(Act::Open(to));
            },
            _ => {}
        }
    }
    /// A conversation is given another look, and says so: once, however many were tried.
    fn dye(&mut self, to: To, k: usize) {
        let Some(look) = LOOKS.get(k).filter(|l| **l != self.look_of(to)) else { return }; let text = format!("{} {}", self.tr("คุณเปลี่ยนธีมแชทเป็น"), self.called(k)); self.wear(to, look.to_string(), text);
    }
    /// It wears that from now on, and `text` says so.
    pub(super) fn wear(&mut self, to: To, look: String, text: String) {
        match to { To::One(i) => self.house.rooms[i].look = look, To::Many(g) => self.house.groups[g].look = look, To::Under(_) => return }
        let id = self.name_it() + DYED; let mut born = self.time; let when = self.now(); let talk = self.house.talk_mut(to);
        if let Some(m) = talk.pop_if(|m| m.note && m.id.ends_with(DYED)) { born = m.born; } talk.push(Msg { id, when, me: true, note: true, text, born, ..Msg::default() });
        if let To::One(i) = to { self.stale[i] = true; } self.web.rev += 1; self.asks.extend([Ask::Save, Ask::Tick]); self.net_look(to);
    }
    /// Puts your emoji under a message, or takes it away again. Pressing one that is there (`None` finds it by its place) does the same.
    pub(super) fn mark_with(&mut self, to: To, k: usize, e: Option<String>) {
        let Some(e) = e.filter(|_| !self.under_shut(to)) else { return }; let Some(m) = self.house.talk_mut(to).get_mut(k) else { return }; let id = m.id.clone();
        let put = match m.marks.iter().position(|x| x.e == e) { Some(i) if m.marks[i].me => { m.marks[i].me = false; m.marks[i].n -= 1; if m.marks[i].n == 0 { m.marks.remove(i); } false } Some(i) => { m.marks[i].me = true; m.marks[i].n += 1; true } None => { m.marks.push(Mark { e: e.clone(), n: 1, me: true }); true } };
        self.asks.extend([Ask::Tick, Ask::Save]); self.net_mark(to, &id, &e, put);
    }

    // ---- the place
    /// How wide the column about the other person is. 0: there is no room for it.
    fn beside_w(&self) -> f32 { if self.w >= 1180.0 && self.chat.is_some() { 312.0 } else { 0.0 } }
    pub(super) fn chats(&mut self, pen: &mut Pen) {
        if self.no_chat_yet() && !self.net.stuck() { let r = [0.0, self.top, self.w, self.floor() - self.top]; return self.number_first(pen, r); }
        let (w, h, top, c) = (self.w, self.h, self.top, self.tone()); let wide = self.wide(); let foot = self.floor();
        let list = if !wide { w } else if w >= 1100.0 { 330.0 } else { 270.0 }; let side = self.beside_w();
        // what somebody came for is on its way, and nothing else is shown in its place
        let none = self.talks().is_empty(); let waits = self.mine.later.is_some() || none && self.net.coming(); let stuck = self.net.stuck(); let news = self.tr(if stuck { "ยังต่อไม่ติด กำลังลองใหม่" } else { "กำลังเปิดแชท" });
        if !wide && self.chat.is_none() { if waits && (none || !stuck) { self.quiet_word(pen, [w / 2.0, top + (foot - top) * 0.42, w - 48.0], news, waits); } else if none { let far = if !self.far_any() { 0.0 } else { self.far_row(pen, [8.0, top + 10.0, w - 16.0]) + 10.0 }; self.whom_to_write(pen, [0.0, top + far, w, foot - top - far]); } else { self.roster(pen, [0.0, top, list, h]); } return; } if wide { self.roster(pen, [0.0, top, list, h]); }
        let x = if wide { pen.flat([list, top, 1.0, h], c.line, 0.0, 0, 0.0, None); list + 1.0 } else { 0.0 };
        let Some(to) = self.chat else { if waits { self.quiet_word(pen, [x + (w - x) / 2.0, top + h * 0.42, w - x - 48.0], news, waits); } else { self.whom_to_write(pen, [x, top, w - x, h]); } return };
        if !wide { return self.talk(pen, to, "talk", [0.0, 0.0, w, foot]); } self.talk(pen, to, "talk", [x, top, w - x - side, foot - top]);
        if side > 0.0 { pen.flat([w - side, top, 1.0, h], c.line, 0.0, 0, 0.0, None); self.beside(pen, to, [w - side + 1.0, top, side - 1.0, h]); }
    }
    /// Nobody is open: whom you can write to, and when there is nobody yet, how somebody comes.
    fn whom_to_write(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let mut v: Vec<usize> = (1..self.house.rooms.len()).filter(|i| self.house.rooms[*i].bond == Bond::Friend).collect(); v.sort_by_key(|i| (!self.house.rooms[*i].here, -self.said_last(To::One(*i)))); v.truncate((((h - 170.0) / 70.0) as usize).clamp(1, 6)); let cw = (w - 40.0).min(400.0); let l = (x + (w - cw) / 2.0).round();
        if v.is_empty() { return self.number_first(pen, [x, y, w, h]); } let tall = 38.0 + v.len() as f32 * 70.0 + 56.0; let mut at = (y + ((h - tall) * 0.42).max(16.0)).round(); pen.text(l, at, self.tr("อยากคุยกับใคร"), None, Look { size: 20.0, bold: true, max: cw, ..Look::default() }, c.ink, 1.0); at += 38.0;
        for i in v { let line = self.reason(i); self.plate_of(pen, i, [l - 6.0, at, cw + 12.0, 64.0], &line, End::Nothing, Act::Open(To::One(i))); at += 70.0; } let mut l = l; for (t, act) in [("แชทใหม่", Act::NewChat), ("คุยด้วยเลขห้อง", Act::Number(number::Do::Sheet))] { let t = self.tr(t); let bw = self.long(pen, t, 14.5, true) + 40.0; self.button(pen, [l, at + 10.0, bw, 40.0], t, false, true, act); l += bw + 8.0; }
    }
    /// A line in the middle of an empty place, under three dots while something is on its way.
    fn quiet_word(&self, pen: &mut Pen, [x, y, w]: [f32; 3], t: &str, waits: bool) {
        let c = self.tone(); if waits { let now = (self.time * 3.0) as usize % 3; for k in 0..3 { pen.flat([x + (k as f32 - 1.0) * 14.0 - 4.0, y - 26.0, 8.0, 8.0], [c.ink[0], c.ink[1], c.ink[2], if k == now { 1.0 } else { 0.35 }], 4.0, 0, 0.0, None); } }
        pen.text(x, y, t, None, Look { size: 15.0, side: Side::Centre, max: w, ..Look::default() }, c.soft, 1.0);
    }
    /// A conversation in what it wears: who it is with, what was said, where you write.
    pub(super) fn talk(&mut self, pen: &mut Pen, to: To, id: &'static str, [x, y, w, h]: [f32; 4]) {
        let s = self.talk_suit(to); let s = s.as_ref(); let clip = pen.clip; let [x, y] = self.shaken(pen, to, s, [x, y, w, h]);
        self.within(s, |a| {
            if a.web_large(to) { a.web_all(pen, to, s, [x, y, w, h]); return; }
            // (a phone on its side with the keyboard up has room for one message: that, and not who it is with)
            let (mut x, mut w) = (x, w); let mut tight = false; let head = if h < 200.0 { 0.0 } else { let (k, film) = a.stoops(to);
                // (while somebody writes over a video on a phone, the head and whoever is here give way to what is said: under the keyboard's own hand, and back with it)
                let head = if film && k >= 1.0 { a.top } else { let head = a.header(pen, to, s, id, [x, y, w]); if film { head + (a.top - head) * k } else { head } }; if film && k > 0.0 { pen.flat([x, y, w, head], [0.0, 0.0, 0.0, k], 0.0, 0, 0.0, None); if k > 0.5 { a.touch.brow = [1.0; 3]; } } tight = k >= 1.0;
                // (where there is room for it, what is watched stands beside what is said and not over it)
                let on = if a.stands_beside(to, w) { let side = (w * 0.32).clamp(360.0, 460.0).round(); a.under_head(pen, to, s, [x, y + head, w - side], h, Some(h - head)); x += w - side; w = side; 0.0 } else { a.under_head(pen, to, s, [x, y + head, w], h, None) }; let head = head + on; let head = if film && tight { head } else { let v = a.voices(pen, to, s, [x, y + head, w], if (on > 100.0 || k > 0.0) && !a.wide() { (h - on).min(429.0) } else { h - on }); head + if film { v * (1.0 - k) } else { v } }; let head = head + a.far_strip(pen, to, [x, y + head, w]); head + a.telling_strip(pen, to, [x, y + head, w]) }; if !a.wide() && a.keys > a.foot && a.in_web(to) && (a.types_in_web(to) || a.live == "site") { /* (what is typed goes to the page: there is nothing else to be read or written here meanwhile) */ let r = [x, y + head, w, a.full - y - head]; match s { Some(s) => a.wall(pen, s, r), None => { let c = a.tone(); pen.flat(r, c.paper, 0.0, 0, 0.0, None) } } a.hot(pen, r, Act::Panel); return; } if a.choosing_for(to) { /* (its ground goes on to the foot of the window: a phone's keyboard has round corners, and what lies behind them is seen) */ let end = if a.wide() || a.keys > 0.0 { y + h } else { a.full }; return a.chooser(pen, to, s, [x, y + head, w, end - y - head], if a.wide() { end } else { a.full }); } let foot = if a.has_ended(to) { a.ended_strip(pen, to, [x, y + h, w]) } else if let Some(t) = a.crew_silent(to) { a.silent_strip(pen, s, &t, [x, y + h, w]) } else { a.composer(pen, to, s, id, [x, w], y + h) }; let top = a.looks(pen, to, [x, w], foot, y + head); let apart = App::picks_apart(w); let top = if apart { top } else { a.picks_in(pen, to, [x, w], top, y + head) }; let top = a.shelf_of(pen, Some(to), id, s, [x, w], top, y + head);
            let r = [x, y + head, w, top - y - head]; /* (as high as three bubbles with a name over each) */ if tight && r[3] < 220.0 && a.house.talk(to).iter().any(|m| !m.note) { a.close_talk(pen, to, s, r); } else { a.thread(pen, to, s, r, id == "pop"); } let col = a.column(s, [x, w]); a.rising_in(pen, to, [x, y + head, w, foot - y - head]); a.names_over(pen, id, col, foot, y + head); if apart { a.picks_in(pen, to, [x, w], foot, y + head); }
        }); pen.clip = clip;
    }
    /// Where words go in a conversation from `x`, `w` wide: between what is loud at its sides, and no wider than is easily read across.
    fn column(&self, s: Option<&Suit>, [x, w]: [f32; 2]) -> [f32; 2] { let Some(s) = s else { return [x, w] }; let room = (w - self.edge(s, w) * 2.0).min(900.0); [x + ((w - room) / 2.0).round(), room] }
    /// Everybody you talk with, each on a plate cut from their own cloth: it lies at the end where nobody reads, and their name is in their letters.
    fn roster(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let clip = pen.clip; let wide = self.wide(); let (from, to) = if wide { (y + 56.0, y + h) } else { (0.0, self.full) }; self.hot(pen, [x, from, w, to - from], Act::Pane(Pane::List));
        let talks = self.talks(); let (first, row) = (if wide { 62.0 } else { 8.0 }, if wide { 68.0 } else { 76.0 }); let note = if self.net.on() || self.den.shown { 0.0 } else { self.rehearse(pen, |a, pen| a.sample_note(pen, [x + 8.0, y, w - 16.0], wide)) + 12.0 }; let (head, first) = (first, first + note); let (many, far) = (talks.len() as f32, self.far_any()); let slid = self.roll(Pane::List, first + many * row + if far { 70.0 } else { 0.0 } + 12.0 - h);
        pen.clip = [x, from, x + w, to]; if note > 0.0 { self.sample_note(pen, [x + 8.0, (y + head - slid).round(), w - 16.0], wide); }
        for (n, talk) in talks.into_iter().enumerate() { let ry = (y + first + n as f32 * row - slid).round(); if ry > to || ry + row < from { continue; } self.name_plate(pen, talk, [x + 8.0, ry + 1.0, w - 16.0, row - if wide { 4.0 } else { 7.0 }]); }
        if far { self.far_row(pen, [x + 8.0, (y + first + many * row - slid + 4.0).round(), w - 16.0]); }
        pen.clip = clip; if wide { pen.text(x + 20.0, y + 14.0, self.tr("แชท"), None, Look { size: 21.0, bold: true, ..Look::default() }, c.ink, 1.0); self.knob(pen, [x + w - 30.0, y + 29.0], icons::PENCIL, 19.0, c.ink, Act::NewChat); }
    }
    /// One conversation in the list.
    pub(super) fn name_plate(&mut self, pen: &mut Pen, to: To, r: [f32; 4]) {
        let c = self.tone(); let open = self.wide() && self.chat == Some(to); let unread = self.house.unread(to); let red = clear(hex3(RED), c.lift); let (mut line, at) = self.last(to); let mut ink = None;
        if let Some(m) = self.house.talk(to).iter().rev().find(|m| !m.note).filter(|m| m.me && m.state == State::Failed) { let what = if m.text.trim().is_empty() { self.tr("รูปภาพ").to_string() } else { m.text.replace('\n', " ") }; (line, ink) = if self.waits(m) { (format!("{}{what}", self.tr("รอส่ง: ")), Some(c.soft)) } else { (format!("{}{what}", self.tr("ยังไม่ได้ส่ง: ")), Some(red)) }; }
        if let Some(d) = self.drafts.get(&to).cloned().filter(|d| !d.trim().is_empty()).or(self.laid.get(&to).map(|_| self.tr("รูปภาพ").to_string())).filter(|_| !open) { line = format!("{}{d}", self.tr("ร่าง: ")); ink = Some(red); } if self.writing.contains_key(&to) { line = self.tr("กำลังพิมพ์...").into(); }
        // the line gives way to the time, never the other way round; a press opens the conversation, and the pointer resting on the face says who it is
        let time = when::list(at, self.now(), self.tz, self.lang); let sign = (self.hushed(to) == Some(true)).then_some((icons::HUSH, c.soft));
        self.stand(pen, to, r, Stands { line: &line, ink, bold: unread > 0, after: &time, sign, end: End::New(unread), act: Some(Act::Open(to)), open, ..Stands::default() });
    }
    /// Who it is with, in their own letters when it wears something, and what can be done with all of it. Gives back how high it is.
    fn header(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, id: &str, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let pop = id == "pop"; let big = !pop && self.wide();
        if let Some((c, t)) = self.crew_of(to) { return self.talk_head(pen, to, s, [c, t], [x, y, w]); }
        if !pop && !big { let (name, line) = (self.title(to), self.whereabouts(to)); let (call, sit, brush) = (self.can_begin(to), self.sit_key(to, false), self.house.quiet != 2 && self.brush_fits(to)); let keys = [self.net.on(), call, sit.is_some(), brush].into_iter().filter(|k| *k).count(); let mut at = self.head_beside(pen, s, &name, &line, Some(to), keys); if self.net.on() { let about = self.about_talk(to); self.knob(pen, at, icons::MORE, 21.0, c.ink, Act::Desk(account::Do::Open(account::Desk::More(about)))); at[0] -= 42.0; } let far = if call && sit.is_some() { 38.0 } else { 42.0 }; at[0] += 42.0 - far; let mut put = |a: &mut App, sign: &'static str, z: f32, on: bool, act: Act| { if on { pen.flat([at[0] - 17.0, at[1] - 17.0, 34.0, 34.0], solid(c.ink), 17.0, 0, 0.0, None); } a.knob(pen, at, sign, z, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, act); at[0] -= far; };
            if brush { let on = self.dyeing; put(self, icons::BRUSH, 20.0, on, Act::Looks); } if let Some((sign, _, act)) = sit { let on = self.sofa_out(to); put(self, sign, 23.0, on, act); } if call { put(self, icons::CALL, 21.0, false, Act::Be(together::Do::In(to))); } return self.top + post::HEAD; }
        let h = if big { 58.0 } else { 51.0 }; if let Some(s) = s { self.head_of(pen, s, [x, y, w, h]); } else { pen.flat([x, y + h - 1.0, w, 1.0], c.line, 0.0, 0, 0.0, None); }
        let (f, fx) = if big { (38.0, x + 18.0) } else { (32.0, x + 12.0) }; let tx = fx + f + if big { 12.0 } else { 9.0 }; let mut kx = x + w - 24.0; let mut todo = vec![];
        if pop { todo.extend([(icons::CLOSE, Act::PopShut), (icons::WIDEN, Act::Open(to))]); } if let To::One(i) = to { if big && self.beside_w() > 0.0 { kx -= 6.0; } else if big { let t = self.tr("เปิดห้อง"); let bw = self.long(pen, t, 13.0, true) + 30.0; self.button(pen, [x + w - bw - 18.0, y + 13.0, bw, 32.0], t, false, true, Act::Card(i)); kx -= bw + 16.0; } else if !self.can_begin(to) { todo.push((icons::DOOR, Act::Card(i))); } self.hot(pen, [x, y, tx - x, h], Act::Card(i)); }
        if self.net.on() { let about = self.about_talk(to); todo.push((icons::MORE, Act::Desk(account::Do::Open(account::Desk::More(about))))); }
        if self.house.quiet != 2 { todo.push((icons::BRUSH, Act::Looks)); } if !big && self.can_begin(to) { todo.push((icons::CALL, Act::Be(together::Do::In(to)))); } for (p, act) in todo { let on = act == Act::Looks && self.dyeing; self.knob(pen, [kx, y + h / 2.0], p, if big { 19.0 } else { 18.0 }, if on || big { c.ink } else { c.soft }, act); if on { pen.flat([kx - 9.0, y + h / 2.0 + 13.0, 18.0, 2.0], solid(c.ink), 1.0, 0, 0.0, None); } kx -= 32.0; }
        if big { let word = w >= 620.0; if let Some((sign, t, act)) = self.sit_key(to, word) { let on = self.sofa_out(to); kx = self.word_key(pen, [kx, y + h / 2.0], sign, word.then_some(t), on, act); } if self.can_begin(to) { kx = self.word_key(pen, [kx, y + h / 2.0], icons::CALL, word.then_some("โทร"), false, Act::Be(together::Do::In(to))); } }
        self.crowd(pen, to, [fx, y + (h - f) / 2.0 - 0.5], f, c.paper); let room = kx + 12.0 - tx; let name = self.title(to); let line = self.whereabouts(to);
        // on a phone the bar has said the name already, in the app's letters
        let ly = if let Some(s) = s { self.titled(pen, s, &name, [tx, y + if big { 5.0 } else { 4.0 }, room], if big { 20.0 } else { 17.0 }, y + if big { 31.5 } else { 25.5 })[1] } else if big || pop { self.label(pen, [tx, y + if big { 9.0 } else { 7.0 }, room], &name, if big { 16.0 } else { 14.5 }, true, c.ink); y + if big { 31.0 } else { 26.0 } } else { y + 16.0 };
        let line = self.number_whole(pen, to, &line, room); self.label(pen, [tx, ly, room], &line, 12.5, false, c.soft); h
    }
    /// The brush has a place in the head of a chat on a phone; where the phone is narrow it stands behind the three dots.
    pub(super) fn brush_fits(&self, to: To) -> bool { self.wide() || self.w >= 390.0 || self.crew_of(to).is_some() || !self.can_begin(to) }
    /// Something to do, in the head of a talk: a sign, with a word where there is room for one. `kx`: the middle of the next knob there. Gives back where the one after it stands.
    pub(super) fn word_key(&mut self, pen: &mut Pen, [kx, cy]: [f32; 2], sign: &'static str, t: Option<&'static str>, on: bool, act: Act) -> f32 {
        let c = self.tone(); let Some(t) = t else { self.knob(pen, [kx, cy], sign, 21.0, c.ink, act); if on { pen.flat([kx - 9.0, cy + 13.0, 18.0, 2.0], solid(c.ink), 1.0, 0, 0.0, None); } return kx - 34.0 };
        let t = self.tr(t); let tw = self.long(pen, t, 13.5, true); let r = [kx + 13.0 - tw - 46.0, cy - 16.0, tw + 46.0, 32.0]; let ink = if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }; pen.flat(r, if on { solid(c.ink) } else { [c.ink[0], c.ink[1], c.ink[2], 0.12] }, 16.0, 0, 0.0, None); self.glow(pen, r, 16.0); pen.icon([r[0] + 19.0, cy], sign, 19.0, ink, 1.0); self.label(pen, [r[0] + 33.0, cy - 9.6, tw + 4.0], t, 13.5, true, ink); self.hot(pen, r, act); kx - tw - 54.0
    }
    /// Under a name: whether they are here, or what they wrote about now.
    pub(super) fn whereabouts(&self, to: To) -> String {
        if let To::Under(_) = to { return String::new(); } if let Some(w) = self.writing.get(&to) { return if matches!(to, To::Many(_)) && !w.0.is_empty() { format!("{} {}", w.0, self.tr("กำลังพิมพ์...")) } else { self.tr("กำลังพิมพ์...").into() }; }
        if self.crew_of(to).is_none() && let Some(n) = self.call_at(to).map(|c| c.n) { return if matches!(to, To::Many(_)) { format!("{} {n} {}", self.tr("กำลังโทรกันอยู่"), self.tr("คน")) } else { self.tr("กำลังโทรกันอยู่").into() }; }
        if let Some((c, t)) = self.crew_of(to) { return self.crew_whereabouts(c, t); }
        match to { To::One(i) => { let r = &self.house.rooms[i]; if !r.line.is_empty() { r.line.clone() } else if r.here { self.tr(if r.busy { "ไม่ว่าง" } else { "อยู่ตอนนี้" }).into() } else if !r.handle.is_empty() { format!("@{}", r.handle) } else { self.tr("ไม่อยู่").into() } } To::Many(g) => { let t = if self.nobody_in(to).is_some() { self.tr("ตอนนี้มีแค่คุณ").to_string() } else { format!("{} {}", self.house.groups[g].who.len() + 1, self.tr("คน")) }; match self.number_of(g) { Some(v) => format!("{} {v}, {}", self.tr("ห้อง"), if self.nobody_in(to).is_some() { self.low("ตอนนี้มีแค่คุณ") } else { t }), None => t } } To::Under(_) => String::new() }
    }
    /// Who it is, next to what they say: the way their page is, whom they are close to, and the photos you sent each other. A group has nobody's colours, but everybody in it their own banner.
    fn beside(&mut self, pen: &mut Pen, to: To, [x, y, w, h]: [f32; 4]) {
        let s = if let To::One(i) = to { Some(self.suit(i)).filter(|_| self.house.quiet != 2) } else { None }; let s = s.as_ref(); let clip = std::mem::replace(&mut pen.clip, [x, y, x + w, y + h]); let (l, inner) = (x + 20.0, w - 40.0);
        let end = self.within(s, |a| {
            let c = a.tone(); pen.flat([x, y, w, h], c.paper, 0.0, 0, 0.0, None); a.hot(pen, [x, y, w, h], Act::Pane(Pane::Side)); let slid = a.rolled(Pane::Side); let mut at = y - slid; let title = |a: &App, pen: &mut Pen, at: f32, t: &'static str| { pen.text(l, at, a.tr(t), None, Look { size: 14.0, bold: true, ..Look::default() }, c.ink, 1.0); };
            match to {
                To::One(i) => {
                    let line = a.whereabouts(to); at += a.crown(pen, i, [x, at, w], &line) + 18.0;
                    a.button(pen, [l, at, inner, 38.0], a.tr("เปิดห้อง"), true, true, Act::Card(i)); at += 46.0; if a.worn(i).is_some() { a.button(pen, [l, at, inner, 38.0], a.tr("ใช้หน้าตานี้"), false, true, Act::Wear(i)); at += 46.0; }
                    let near = a.circle(i); if !near.is_empty() { at += 16.0; title(a, pen, at, "เพื่อนสนิท"); at += 30.0; let f = 44.0; let step = f + (inner - f * 5.0) / 4.0; for (n, k) in near.into_iter().take(5).enumerate() { let r = [l + n as f32 * step, at, f, f]; a.portrait(pen, k, [r[0], at], f, Some(c.paper)); a.glow(pen, r, f / 2.0); a.hot(pen, r, Act::Card(k)); } at += f + 6.0; }
                    // what they hung up lately, the newest first: a chat that has just begun has something to talk about
                    let mut lately: Vec<(usize, String)> = (0..a.house.posts.len()).filter(|k| a.house.posts[*k].by == a.house.rooms[i].id && a.house.posts[*k].crew.is_empty()).filter_map(|k| a.house.posts[k].photos.first().map(|p| (k, p.clone()))).collect(); lately.sort_by_key(|(k, _)| -a.house.posts[*k].when); lately.truncate(4);
                    if !lately.is_empty() { at += 14.0; title(a, pen, at, "โพสต์ล่าสุด"); at += 30.0; let z = ((inner - 10.0) / 2.0).floor(); for (n, (k, p)) in lately.iter().enumerate() { let r = [l + (n % 2) as f32 * (z + 10.0), at + (n / 2) as f32 * (z + 10.0), z, z]; let p = a.pic(p); a.hang_up(pen, s, r, p, 8.0); a.hot(pen, r, Act::Post(*k)); } at += lately.len().div_ceil(2) as f32 * (z + 10.0); }
                }
                To::Many(g) => { let who: Vec<usize> = a.house.groups[g].who.iter().filter_map(|w| a.house.find(w)).filter(|i| a.house.rooms[*i].bond != Bond::Blocked).collect(); at += 20.0; at += a.number_beside(pen, g, [l, at, inner]); if !who.is_empty() { title(a, pen, at, "ในกลุ่มนี้"); at += 30.0; } for i in who { let line = a.whereabouts(To::One(i)); a.plate_of(pen, i, [l - 10.0, at, inner + 20.0, 62.0], &line, End::Nothing, Act::Who(i)); at += 67.0; } }
                To::Under(_) => {}
            }
            let photos: Vec<String> = a.house.talk(to).iter().rev().filter(|m| !a.folded(m)).filter_map(|m| m.photo.clone()).take(30).collect();
            if !photos.is_empty() {
                // in frames they need more room
                let cols = if s.is_some() { 2 } else { 3 }; let gap = if s.is_some() { 10.0 } else { 6.0 }; at += 14.0; title(a, pen, at, "รูปที่ส่งกัน"); at += 30.0; let z = ((inner - gap * (cols - 1) as f32) / cols as f32).floor();
                for (n, k) in photos.iter().enumerate() { let r = [l + (n % cols) as f32 * (z + gap), at + (n / cols) as f32 * (z + gap), z, z]; let p = a.pic(k); a.hang_up(pen, s, r, p, 8.0); if let Pic::Photo(p) = p { a.hot(pen, r, Act::Peek(p)); } }
                at += photos.len().div_ceil(cols) as f32 * (z + gap);
            }
            at + 20.0 + slid - y - h
        });
        self.roll(Pane::Side, end); pen.clip = clip;
    }
    /// A photo the way whoever is worn would put it up; without anybody, with its corners rounded by `round`.
    pub(super) fn hang_up(&mut self, pen: &mut Pen, s: Option<&Suit>, r: [f32; 4], p: Pic, round: f32) { self.hang_part(pen, s, r, p, None, round); }
    /// The same, and of the picture only `u`.
    pub(super) fn hang_part(&mut self, pen: &mut Pen, s: Option<&Suit>, r: [f32; 4], p: Pic, u: Option<[f32; 4]>, round: f32) {
        let (r, round) = if let Some(s) = s { (self.frame_of(pen, s, r), 0.0) } else { (r, round) }; let wait = s.map_or(self.tone().lift, |s| self.cloth(s).tone.lift); pen.flat(r, wait, round, 0, 0.0, None); pen.art(r, p, u, round, Fix::default(), None, None);
    }

    // ---- a conversation, wherever it is shown
    fn thread(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, r: [f32; 4], small: bool) {
        let [x, y, w, h] = r; let pane = if small { Pane::Small(to) } else { Pane::Talk(to) }; let c = self.tone(); if h < 20.0 { return; } let [dx, dy] = self.shaking(to); let still = [x - dx, y - dy, w, h + dy]; if let Some(s) = s { self.wall(pen, s, still); } self.papered = match s { Some(s) => !s.year.bare(), None => self.own_wall(pen, to, still, if small { y + h } else if self.wide() { self.floor() } else { self.full }) };
        self.hot(pen, r, Act::Pane(pane)); let clip = held(pen, r);
        let n = self.house.talk(to).len(); let [cx, cw] = self.column(s, [x, w]); let side = if small { 12.0 } else { 20.0f32.min(cw * 0.04).max(12.0) };
        // (how high they are is known before the first is drawn: what one reads stays where it is)
        let gaps = self.gaps_in(to); let free = if self.writing.contains_key(&to) { 56.0 } else { 14.0 }; let tall = self.hung_back(pane, to, [cw, h, free, 1.0], |a, k| a.row(pen, to, s, k, [cx + side, cw - side * 2.0], post::FAR, small).0 + App::gap_high(&gaps, k)); let slid = self.rolled(pane);
        if self.house.talk(to).iter().all(|m| m.note) { let room = h - free - tall.iter().sum::<f32>(); if !self.number_waits(pen, to, [cx, y, cw, h], room) { self.nobody_yet(pen, to, s, [cx, y, cw, h], room, small); } }
        let mut at = y + h - 14.0 + slid; let mut menu = None;
        if self.writing.contains_key(&to) { let t = (self.time * 2.4) as usize % 3; let r = [cx + side, at - 34.0, 58.0, 34.0]; let ink = if let Some(s) = s { self.bubble(pen, s, r, false, true, true); self.cloth(s).theirs } else { pen.flat(r, c.lift, 17.0, 0, 0.0, None); c.soft }; for k in 0..3 { let d = [r[0] + 19.0 + k as f32 * 10.0, at - 17.0]; pen.flat([d[0] - 3.0, d[1] - 3.0, 6.0, 6.0], [ink[0], ink[1], ink[2], if k == t { 1.0 } else { 0.4 }], 3.0, 0, 0.0, None); } at -= 42.0; }
        for (k, high) in (0..n).rev().zip(&tall) {
            if at < y { break; } if at - high > y + h { at -= high; continue; }
            let (rh, r) = self.row(pen, to, s, k, [cx + side, cw - side * 2.0], at, small); if let Some(r) = r { self.rows.push((to, k, [x, at - rh, w, rh])); if self.menu.as_ref().is_some_and(|m| m.0 == to && self.house.talk(to)[k].id == m.1) { menu = Some((k, r)); } } at -= rh; let g = App::gap_high(&gaps, k); if g > 0.0 { at -= g; self.draw_gap(pen, [cx, at, cw]); }
        }
        let end = if tall.len() == n { free + tall.iter().sum::<f32>() + 14.0 - h } else { slid + 2000.0 }; self.roll(pane, end); self.hung_so(pane, to, [h, free, 1.0], &tall); pen.clip = clip; self.papered = false; if !self.net.gaps.is_empty() { let mut far = free; let mut lie = vec![]; for (k, high) in (0..n).rev().zip(&tall) { far += high; if gaps.contains(&k) { lie.push((k, far)); } } self.fill_gaps(to, &lie, [slid, h]); } self.says_new(pen, pane, [x + w / 2.0, y + h]);
        if let Some((k, r)) = menu { self.strip_of(pen, to, k, r, [x, y, w, h]); }
    }
    /// Nothing was said yet: who it would be with. `room`: how high it may be, above what is told there already (that somebody called). Without room for the picture there is only the name, and without room for that nothing.
    fn nobody_yet(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w, h]: [f32; 4], room: f32, small: bool) {
        let c = self.tone(); let f = if small { 56.0 } else { 84.0 }; let (mid, cy) = (x + w / 2.0, y + (h * 0.36).min(room - 74.0)); if cy < y + 4.0 { return; } let face = cy - f * 1.3 > y + 4.0; let t = self.title(to); let look = Look { size: 17.0, bold: true, side: Side::Centre, max: w - 40.0, ..Look::default() };
        // (a talk of a crew is the crew's: its sticker, and what the talk is called in its letters)
        let whose = match to { To::One(i) => Some(i), _ => self.crew_of(to).and_then(|(c, _)| self.crew_room(c)) };
        let own = s.is_some() && whose.is_some(); if let (Some(s), Some(i)) = (s, whose) {
            // their sticker, and the name in their letters: drawn once to know how wide it is, then where it belongs
            let s = Suit { who: i, ..*s }; if face { self.stamp(pen, &s, [mid, cy - f * 0.62], f * 1.3, -0.05); } let z = if small { 22.0 } else { 30.0 }; let n = pen.items.len(); let nw = self.lettered(pen, &s, &t, [x + 20.0, cy, w - 40.0], z)[0]; pen.items.truncate(n); self.lettered(pen, &s, &t, [(mid - nw / 2.0).round(), cy + 22.0 - z / 2.0, w - 40.0], z);
        }
        // (what one can do together without a word stands here too: whoever would have to speak first says nothing)
        let quiet = !small && self.net_awaits(to).is_none() && self.can_put(to) && !self.house.talk(to).iter().any(|m| m.note);
        let t = match self.net_awaits(to) { None if quiet => "ไม่ต้องทักก่อนก็ได้ เปิดอะไรไว้ด้วยกันสิ", None if self.house.talk(to).iter().any(|m| m.note) => "ยังไม่มีข้อความ พิมพ์ทักได้เลย", None if self.crew_of(to).is_some() => "ยังไม่มีใครพูดอะไร เริ่มก่อนเลย", None => "ยังไม่เคยคุยกัน ทักก่อนเลย", Some(true) => "รอข้อความแป๊บนึง...", Some(false) => "ยังต่อไม่ติด กำลังลองใหม่" };
        let at = cy + if own { 88.0 } else { 78.0 }; let named = !quiet && matches!(to, To::Many(g) if self.house.groups[g].crew.is_empty()) && at + 40.0 < y + room && self.nameless() && self.net.on();
        if !own {
            let name = self.title(to); if self.papered { let mut wide = self.long(pen, &name, 17.0, true).max(self.long(pen, self.tr(t), 14.0, false)); if named { wide = wide.max(self.number_me_wide(pen)); } self.laid_under_all(pen, mid, [cy + 14.0, if named { 82.0 } else { 46.0 }], wide.min(w - 40.0)); }
            if face { self.crowd(pen, to, [mid - f / 2.0, cy - f], f, c.paper); } pen.text(mid, cy + 14.0, &name, None, look, c.ink, 1.0);
        }
        pen.text(mid, cy + if own { 52.0 } else { 42.0 }, self.tr(t), None, Look { size: 14.0, bold: false, ..look }, c.soft, 1.0);
        if named && self.number_me(pen, mid, at, number::NOW) { return; } if !quiet || self.sofa_out(to) || at + 42.0 > y + room { return; }
        let two = [("ฟังด้วยกัน", show::Kind::Listen), ("ดูด้วยกัน", show::Kind::Watch)].map(|(t, k)| { let t = self.tr(t); (t, k, self.long(pen, t, 14.5, true) + 36.0) }); let mut l = mid - (two[0].2 + two[1].2 + 8.0) / 2.0;
        for (t, k, bw) in two { self.button(pen, [l.round(), at, bw, 42.0], t, k == show::Kind::Listen, true, Act::Show(show::Do::Pick(to, k))); l += bw + 8.0; }
    }
    /// One message, its foot at `base`. Gives back how high it is, and where its bubble lies when it can be seen.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn row(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, k: usize, [x, w]: [f32; 2], base: f32, small: bool) -> (f32, Option<[f32; 4]>) {
        let c = self.tone(); let tz = self.tz; let cl = s.map(|s| self.cloth(s)); let font = cl.and_then(|c| c.face); let pad = cl.map_or([13.0, 7.5], |c| c.pad);
        let under = matches!(to, To::Under(_)); let (m, first, last, day, more) = {
            let t = self.house.talk(to); let m = &t[k]; let day = |m: &Msg| when::wall(m.when, tz).day; let same = |o: &Msg| !o.note && !m.note && o.me == m.me && o.by == m.by && (o.when - m.when).abs() < GAP && day(o) == day(m); let prev = k.checked_sub(1).map(|p| &t[p]);
            // (under a post it says beside the name how long ago it was: a day there may be one line)
            (m.clone(), !prev.is_some_and(same), !t.get(k + 1).is_some_and(same), !under && prev.is_none_or(|p| day(p) != day(m)), [prev.is_some_and(|p| same(p) && Self::on_one_plate(p, m)), t.get(k + 1).is_some_and(|n| same(n) && Self::on_one_plate(m, n))])
        };
        let group = !matches!(to, To::One(_)); if group && self.folded(&m) {
            let t = self.house.talk(to); if k > 0 && self.folded(&t[k - 1]) { return (0.0, None); } let look = Look { size: 12.5, max: w * 0.8, side: Side::Centre, ..Look::default() }; let head = if day { 46.0 } else { 0.0 }; let all = head + 32.0;
            if day { self.day_line(pen, m.when, [x, w], base - all); } pen.text(x + w / 2.0, base - 20.0, self.tr("ข้อความจากคนที่บล็อกไว้"), None, look, c.soft, 1.0); return (all, None);
        }
        if m.state == State::Gone {
            let head = if day { 46.0 } else { 0.0 }; let all = head + 32.0; if day { self.day_line(pen, m.when, [x, w], base - all); } let look = Look { size: 12.5, ..Look::default() }; let (a, b) = (self.tr("ข้อความนี้ถูกลบแล้ว"), self.tr("รายงาน")); let bold = Look { bold: true, ..look }; let (aw, bw) = (pen.kit.ty.measure(a, None, look).0, pen.kit.ty.measure(b, None, bold).0); let at = x + (w - aw - bw - 12.0) / 2.0;
            self.laid_under(pen, [at, base - 20.0, aw + bw + 12.0, 18.0]); pen.text(at, base - 20.0, a, None, look, c.soft, 1.0); pen.text(at + aw + 12.0, base - 20.0, b, None, bold, c.ink, 1.0); self.hot(pen, [at + aw + 2.0, base - 30.0, bw + 20.0, 34.0], Act::Desk(account::Do::Open(account::Desk::Tell(self.about_said(to, k))))); return (all, None);
        }
        // the way into a crew is shown as what it leads to; with nothing else said, that is all there is
        let lead = if m.state == State::Failed { None } else { self.lead_of(&m.text) }; let mut m = m; if lead.is_some() && let Some(url) = leads::link(&m.text).map(String::from) { m.text = leads::without(&m.text, &url).to_string(); m.raw = leads::without(&m.raw, &url).to_string(); } let m = m;
        let size = cl.map_or(if small { 14.0 } else { 15.0 }, |c| c.size); let look = Look { size, ..Look::default() };
        let face = if m.me || m.note { 0.0 } else if small { 30.0 } else { 38.0 }; let max = ((w - face) * if small { 0.8 } else { 0.68 }).min(480.0);
        // ---- how high everything is
        let head = if day { 46.0 } else { 0.0 }; let gap = if m.note { 10.0 } else if first { 12.0 } else if more[0] { 0.0 } else { 3.0 }; let name = if group && (!m.me || under) && first && !m.note && !self.only_one(to, &m.by) { 19.0 } else { 0.0 };
        if m.note {
            // what people did together, one after the other with nothing said between, is one line: how often what. Pressed, they stand there one by one. (A call you missed stays by itself while nothing came after it)
            let mut alone = false; if (1..nudge::DID).contains(&m.did) {
                let t = self.house.talk(to); let day = |m: &Msg| when::wall(m.when, tz).day; let on = |o: &Msg| (1..nudge::DID).contains(&o.did) && day(o) == day(&m); let from = k - t[..k].iter().rev().take_while(|o| on(o)).count(); let mut to_k = k + t[k..].iter().take_while(|o| on(o)).count(); if to_k == t.len() && t[to_k - 1].did == 2 { to_k -= 1; } let run = &t[from..to_k]; let each = self.together.each.contains(&t[from].id);
                if run.len() > 1 && k >= to_k { alone = true; } else if run.len() > 1 {
                    if !each && k > from { return (0.0, None); } let what = if each { format!("{} {}", when::hm(m.when, tz), m.text) } else { let many = |of: &[u8], t: &'static str| { let n = run.iter().filter(|o| of.contains(&o.did)).count(); (n > 0).then(|| self.tr(t).replace("{}", &n.to_string())) }; [many(&[1, 2], "โทร {} ครั้ง"), many(&[3], "ดู {} ครั้ง"), many(&[4], "ฟัง {} ครั้ง"), many(&[5], "เปิดเว็บ {} ครั้ง")].into_iter().flatten().collect::<Vec<_>>().join(", ") };
                    let look = Look { size: 12.5, ..look }; let top = head + if each && k > from { 0.0 } else { gap }; let mark = if k == from { 18.0 } else { 0.0 }; let what = self.fit(pen, &what, look, w * 0.9 - mark); let tw = pen.kit.ty.measure(&what, None, look).0.ceil(); let all = top + 24.0;
                    if head > 0.0 { self.day_line(pen, m.when, [x, w], base - all); } let l = x + (w - tw - mark) / 2.0; let cy = base - 12.0; self.laid_under(pen, [l, cy - 9.0, tw + mark, 18.0]); pen.text(l, cy - 8.4, &what, None, look, c.soft, 1.0); if mark > 0.0 { pen.icon([l + tw + 11.0, cy], if each { icons::UP } else { icons::DOWN }, 13.0, c.soft, 1.0); self.hot(pen, [l - 12.0, cy - 17.0, tw + mark + 24.0, 34.0], Act::Be(together::Do::Each(to, from))); } return (all, None);
                }
            }
            // the same thing done again and again is said once
            let t = self.house.talk(to); let again = |a: &Msg, b: &Msg| a.note && b.note && a.text == b.text && when::wall(a.when, tz).day == when::wall(b.when, tz).day; if !alone && k > 0 && again(&t[k - 1], &m) { return (0.0, None); }
            let n = t[k..].iter().take_while(|o| again(o, &m)).count(); let m = Msg { text: if n > 1 { format!("{} ×{n}", m.text) } else { m.text.clone() }, ..m }; let th = pen.kit.ty.measure(&m.text, None, Look { size: 12.5, max: w * 0.8, ..look }).1; let all = head + gap + th + 6.0; if day { self.day_line(pen, m.when, [x, w], base - all); } if self.papered { let tw = pen.kit.ty.measure(&m.text, None, Look { size: 12.5, max: w * 0.8, ..look }).0; self.laid_under(pen, [x + (w - tw) / 2.0, base - th - 3.0, tw, th]); } pen.text(x + w / 2.0, base - th - 3.0, &m.text, None, Look { size: 12.5, max: w * 0.8, side: Side::Centre, ..look }, c.soft, 1.0); return (all, None); }
        let quote = if m.re.is_some() { 24.0 } else { 0.0 };
        let card = m.card.as_ref().map(|k| self.tale_card(k)).map(|k| { let p = k.photo.as_ref().map(|p| self.pic(p)); let story = k.kind != "post"; let gone = k.photo.is_none() && k.text.is_empty(); (p, if gone { [220.0, 52.0] } else if story { [104.0, 168.0] } else { [220.0, 220.0] }, story, k.text.clone()) }); let card_h = card.as_ref().map_or(0.0, |k| k.1[1] + 22.0 + 4.0);
        let photo = m.photo.as_ref().map(|p| { let p = self.pic(p); let r = (pen.ratio)(p).clamp(0.5, 2.0); let pw = 270f32.min(max); let (pw, ph) = if pw / r > 330.0 { (330.0 * r, 330.0) } else { (pw, pw / r) }; (p, pw.round(), ph.round()) }); let photo_h = photo.map(|p| p.2).or(m.paper.as_ref().map(|p| Self::paper_high(pen, p, 270f32.min(max)))).map_or(0.0, |h| h + if m.text.is_empty() { 0.0 } else { 3.0 });
        // (what somebody does is no speech: it stands by itself, without a bubble, on whatever their page is made of)
        let did = self.done_by(to, &m); let m = match &did { Some(t) => Msg { text: t.clone(), raw: String::new(), calls: vec![], ..m }, None => m };
        let calls = self.calls_in(to, &m); let flow = self.said_flow(pen, &m, &calls, font, Look { max: max - pad[0] * 2.0, ..look }, !small);
        let big = crate::text::only_emoji(&m.text).filter(|n| *n <= 3).is_some(); let (tw, th) = if m.text.is_empty() { (0.0, 0.0) } else if big { pen.kit.ty.measure(&m.text, None, Look { size: 40.0, lead: 1.2, ..look }) } else if let Some((f, _)) = &flow { (f.size[0], f.size[1]) } else { pen.kit.ty.measure(&m.text, font, Look { max: max - pad[0] * 2.0, ..look }) };
        let (bw, bh) = if m.text.is_empty() { (0.0, 0.0) } else if big { (tw, th) } else { (tw.ceil() + pad[0] * 2.0, th + pad[1] * 2.0) };
        let marks = if m.marks.is_empty() { 0.0 } else { 21.0 }; let foot = if m.state == State::Failed { 20.0 } else if m.edited { 17.0 } else { 0.0 };
        let lead = lead.map(|l| { let b = self.lead_box(pen, &l.0, w - face, s, Spot::Said(to, k)); (l.0, b, if photo_h + card_h + bh > 0.0 { 4.0 } else { 0.0 }) }); let lead_h = lead.as_ref().map_or(0.0, |l| l.1[1] + l.2);
        let all = head + gap + name + quote + card_h + photo_h + bh + lead_h + marks + foot;
        // something new pushes the rest up instead of appearing
        let ease = if m.born > 0.0 { let a = ((self.time - m.born) / 0.24).clamp(0.0, 1.0); 1.0 - (1.0 - a).powi(3) } else { 1.0 };
        if base < pen.clip[1] || base - all > pen.clip[3] { return (all * ease, None); }
        // ---- and where it goes
        let op = pen.op; pen.op = op * ease * if m.state == State::Going && self.time - m.born > 0.6 { 0.6 } else { 1.0 };
        let mut y = (base - all * ease).round(); if day { self.day_line(pen, m.when, [x, w], y); y += head; } y += gap;
        // (somebody was taken to it: it stands out until they have seen which one it is)
        let lit = self.stands_out(to, &m.id); if lit > 0.0 { let a = cl.map_or_else(|| self.accent(to), |c| c.accent); pen.flat([x - 8.0, y - 5.0, w + 16.0, base - y + 8.0], [a[0], a[1], a[2], 0.26 * lit], 12.0, 0, 0.0, None); }
        let (l, r) = (x + face, x + w); let put = |bw: f32| if m.me { r - bw } else { l };
        if name > 0.0 && let Some(i) = if m.me { Some(0) } else { self.house.find(&m.by) } {
            if self.papered && !m.me { let tw = self.long(pen, &self.name(i), 12.5, true).min(w * 0.6); self.laid_under(pen, [l + 4.0, y, tw, 15.0]); }
            let nw = if m.me { 0.0 } else { let n = self.name(i); let a = self.rank_ink(to, &m.rank).unwrap_or_else(|| self.accent(To::One(i))); self.label(pen, [l + 4.0, y, w * 0.6], &n, 12.5, true, clear([a[0], a[1], a[2]], c.paper)) };
            if under { let t = self.ago(m.when); let (tx, side) = if m.me { (r - 4.0, Side::Right) } else { (l + 11.0 + nw, Side::Left) }; pen.text(tx, y + 0.5, &t, None, Look { size: 12.0, side, ..look }, c.soft, 1.0); } y += name;
        }
        if let Some(q) = &m.re { let look = Look { size: 12.5, ..look }; let t = self.fit(pen, &if q.who.is_empty() { q.text.clone() } else { format!("{}: {}", q.who, q.text) }, look, max - 20.0); let qw = pen.kit.ty.measure(&t, None, look).0 + 18.0; let qx = put(qw); self.laid_under(pen, [qx + 2.0, y + 2.0, qw, 17.0]); self.glow(pen, [qx - 1.0, y - 1.0, qw + 6.0, 23.0], 8.0); let ink = self.quote_ink(to, q); pen.icon([qx + 6.0, y + 11.0], icons::REPLY, 12.0, c.soft, ink); pen.text(qx + 16.0, y + 2.0, &t, None, look, c.soft, ink); self.hot(pen, [qx - 6.0, y - 5.0, qw + 12.0, 28.0], Act::Answered(to, k)); y += quote; }
        let from = y; let mut wide = 0f32;
        if let Some((p, [cw, ch], story, text)) = card {
            let look = Look { size: 12.5, ..look }; let t = self.tr(match (story, m.me) { (true, true) => "คุณตอบสตอรี่", (true, false) => "ตอบสตอรี่ของคุณ", _ => "แชร์โพสต์" }); let lw = pen.kit.ty.measure(t, None, look).0; self.laid_under(pen, [put(lw.max(1.0)), y, lw, 18.0]); pen.text(put(lw.max(1.0)), y, t, None, look, c.soft, 1.0); y += 22.0;
            let r = [put(cw), y, cw, ch]; if let Some(p) = p { self.hang_up(pen, s, r, p, 14.0); } else { let round = cl.map_or(14.0, |c| c.round); pen.flat(r, c.lift, round, 0, 0.0, None); if s.is_some() { pen.flat(r, c.line, round, 0, 1.0, None); } } if text.is_empty() && p.is_none() { let t = self.tr(if story { "สตอรี่นี้หมดเวลาแล้ว" } else { "โพสต์นี้ดูไม่ได้แล้ว" }); pen.text(r[0] + cw / 2.0, y + 17.0, t, None, Look { size: 13.0, side: Side::Centre, ..look }, c.soft, 1.0); } if !text.is_empty() && p.is_none() { pen.text(r[0] + cw / 2.0, y + ch * 0.36, &text, None, Look { size: 13.0, bold: true, max: cw - 16.0, side: Side::Centre, ..look }, c.ink, 1.0); } y += ch + 4.0; wide = wide.max(cw);
        }
        if let Some((p, pw, ph)) = photo { let r = [put(pw), y, pw, ph]; self.hang_up(pen, s, r, p, 16.0); if let Pic::Photo(n) = p { self.hot(pen, r, Act::Peek(n)); } self.reel_sign(pen, p, r, true); y += photo_h; wide = wide.max(pw); }
        if let Some(p) = &m.paper { let pw = 270f32.min(max); let r = [put(pw), y, pw, photo_h - if m.text.is_empty() { 0.0 } else { 3.0 }]; let a = cl.map_or_else(|| self.accent(to), |c| c.accent); self.paper_card(pen, p, r, a, cl.map_or(16.0, |c| c.round.min(16.0)), more, (to, k)); y += photo_h; wide = wide.max(pw); }
        if bh > 0.0 {
            let bx = put(bw); wide = wide.max(bw);
            if big { pen.text(bx, y, &m.text, None, Look { size: 40.0, lead: 1.2, ..look }, c.ink, 1.0); if !matches!(to, To::Under(_)) { self.hot(pen, [bx, y, bw, bh], Act::Burst(to, k)); } } else if did.is_some() { pen.flat([bx, y, bw, bh], c.paper, (bh / 2.0).min(16.0), 0, 0.0, None); pen.flat([bx, y, bw, bh], c.line, (bh / 2.0).min(16.0), 0, 1.0, None); pen.text(bx + pad[0], y + pad[1], &m.text, font, Look { max: max - pad[0] * 2.0, ..look }, c.ink, 1.0); } else if let (Some(s), Some(cl)) = (s, cl) {
                self.bubble(pen, s, [bx, y, bw, bh], m.me, first && photo_h + card_h == 0.0, last); let ink = if m.me { cl.mine } else { cl.theirs }; if let Some(f) = &flow { self.set_words(pen, f, font, [bx + pad[0], y + pad[1]], ink, cl.accent, Some(s.inside([bx, y, bw, bh], m.me, first && photo_h + card_h == 0.0, last)), &m.id); } else { pen.text(bx + pad[0], y + pad[1], &m.text, font, Look { max: max - pad[0] * 2.0, ..look }, ink, 1.0); }
            } else {
                let (fill, ink) = if m.me { let a = self.says_in(to); (a, if self.own_of(to).is_some_and(|o| o.hue.is_some()) { reads(a) } else { on(a) }) } else { (c.lift, c.ink) }; let round = 18f32.min(bh / 2.0); pen.flat([bx, y, bw, bh], fill, round, 0, 0.0, None);
                // the corners where one thing said follows another are tighter
                let e = if m.me { bx + bw - 20.0 } else { bx }; if !first || photo_h + card_h > 0.0 { pen.flat([e, y, 20.0, 20.0], fill, 5.0, 0, 0.0, None); } if !last { pen.flat([e, y + bh - 20.0, 20.0, 20.0], fill, 5.0, 0, 0.0, None); }
                if let Some(f) = &flow { let a = self.accent(to); self.set_words(pen, f, None, [bx + 13.0, y + 7.0], ink, if m.me { solid(ink) } else { a }, Some(hands::Plate { r: [bx, y, bw, bh], round, sq: 0, tight: Some((e, !first || photo_h + card_h > 0.0, !last)) }), &m.id); } else { pen.text(bx + 13.0, y + 7.0, &m.text, None, Look { max: max - 26.0, ..look }, ink, 1.0); }
            }
            if leads::link(&m.text).is_some() { self.hot(pen, [bx, y, bw, bh], Act::Link(to, k)); } if let Some((f, _)) = &flow { let about = self.about_said(to, k); self.veiled(pen, f, &m.id, [bx, y, bw, bh], about); }
            y += bh;
        }
        if let Some((l, [lw, lh], gap)) = lead { let r = [put(lw), y + gap, lw, lh]; self.lead_card(pen, &l, r, s, Spot::Said(to, k)); y += lead_h; wide = wide.max(lw); }
        if face > 0.0 && last { let i = match to { To::One(i) => Some(i), _ => self.house.find(&m.by) }; if let Some(i) = i { let s = face - 8.0; self.portrait(pen, i, [x, y - s], s, None); self.hot(pen, [x, y - s, s, s], Act::Card(i)); } }
        let bubble = [put(wide), from, wide, y - from]; let choose = self.mine.telling == Some(to) && !m.me && !m.note && net::theirs(&m.id); if choose { let r = [bubble[0] - 4.0, bubble[1] - 4.0, bubble[2] + 8.0, bubble[3] + 8.0]; pen.flat(r, solid(hex3(RED)), 18.0, 0, 2.0, None); }
        if marks > 0.0 { let mut mx = if m.me { r - 6.0 - m.marks.iter().map(|k| if k.n > 1 { 42.0 } else { 30.0 }).sum::<f32>() } else { l + 6.0 }; for (n, q) in m.marks.iter().enumerate() { let pw = if q.n > 1 { 39.0 } else { 27.0 }; let r = [mx, y - 5.0, pw, 23.0]; pen.flat([r[0] - 2.0, r[1] - 2.0, r[2] + 4.0, r[3] + 4.0], c.paper, 13.5, 0, 0.0, None); pen.flat(r, c.lift, 11.5, 0, 0.0, None); if q.me { let a = cl.map_or_else(|| self.accent(to), |c| c.accent); pen.flat(r, a, 11.5, 0, 1.4, None); } pen.text(mx + 6.0, y - 3.0, &q.e, None, Look { size: 13.0, ..look }, c.ink, 1.0); if q.n > 1 { pen.text(mx + 24.0, y - 2.0, &q.n.to_string(), None, Look { size: 12.0, bold: true, ..look }, c.ink, 1.0); } self.hot(pen, r, Act::Marked(to, k, n)); mx += pw + 3.0; } y += marks; }
        if m.state == State::Failed { let why = self.why_not(&m); let t = self.tr(if self.waits(&m) { self.waits_for(&m) } else { why.unwrap_or("ส่งไม่ได้ กดเพื่อลองใหม่") }); let look = Look { size: 12.5, ..look }; let tw = pen.kit.ty.measure(t, None, look).0; pen.flat([r - tw - 9.0, y, tw + 18.0, 20.0], c.paper, 10.0, 0, 0.0, None); /* (it has to be read on whatever their page is made of) */ pen.text(r - tw, y + 2.0, t, None, look, clear(hex3(RED), c.paper), 1.0); self.hot(pen, [r - tw - 9.0, y - 4.0, tw + 18.0, 28.0], Act::Again(to, k)); }
        else if m.edited { let (tx, side) = if m.me { (r - 6.0, Side::Right) } else { (l + 6.0, Side::Left) }; if self.papered { let tw = self.long(pen, self.tr("แก้แล้ว"), 11.5, false); self.laid_under(pen, [if m.me { tx - tw } else { tx }, y + 3.0, tw, 13.0]); } pen.text(tx, y + 1.5, self.tr("แก้แล้ว"), None, Look { size: 11.5, side, ..look }, c.soft, 1.0); }
        // under the pointer: when it was said, and what can be done with it
        if self.wide() && self.in_front(to) && self.press.is_none() && !self.picking() && !self.under_shut(to) && self.under_mouse(pen, [x - 12.0, base - all + head, w + 24.0, all - head]) {
            let cy = bubble[1] + bubble[3] / 2.0; let s = if m.me { -1.0 } else { 1.0 }; let mut kx = if m.me { bubble[0] - 20.0 } else { bubble[0] + bubble[2] + 20.0 };
            for (p, act) in [(icons::SMILE, Act::Menu(to, k)), (icons::REPLY, Act::Reply(to, k))] { self.knob(pen, [kx, cy], p, 17.0, c.soft, act); kx += s * 32.0; }
            let look = Look { size: 11.5, side: if m.me { Side::Right } else { Side::Left }, ..look }; if self.papered { self.laid_under(pen, [if m.me { kx + 10.0 - 34.0 } else { kx - 10.0 }, cy - 7.0, 34.0, 15.0]); } pen.text(kx - s * 10.0, cy - 8.0, &when::hm(m.when, tz), None, look, c.soft, 1.0);
        }
        if choose { self.hot(pen, [x - 12.0, base - all + head, w + 24.0, all - head], Act::Desk(account::Do::Open(account::Desk::Tell(account::About::Said(to, k))))); }
        pen.op = op; (all * ease, Some(bubble))
    }
    fn day_line(&self, pen: &mut Pen, ms: i64, [x, w]: [f32; 2], y: f32) { let c = self.tone(); let t = when::day(ms, self.now(), self.tz, self.lang); if self.papered { let tw = self.long(pen, &t, 12.5, true); self.laid_under(pen, [x + (w - tw) / 2.0, y + 18.0, tw, 18.0]); } pen.text(x + w / 2.0, y + 18.0, &t, None, Look { size: 12.5, bold: true, side: Side::Centre, ..Look::default() }, c.soft, 1.0); }
    /// What can be done with one message.
    pub(super) fn strip_of(&mut self, pen: &mut Pen, to: To, k: usize, b: [f32; 4], [x, y, w, h]: [f32; 4]) {
        // (where one may not write one may not answer either: what is left is to copy it, and to tell us)
        let c = self.tone(); let shut = self.under_shut(to); let quick: &[&str] = if shut { &[] } else { &QUICK }; let m = &self.house.talk(to)[k]; let me = m.me; let mut more: Vec<(&str, &str, Act)> = vec![]; if !shut { more.push((icons::REPLY, "ตอบกลับ", Act::Reply(to, k))); } if self.may_mend(to, m) { more.push((icons::PENCIL, "แก้", Act::Mend(to, k))); } if !m.text.is_empty() { more.push((icons::COPY, "คัดลอก", Act::Desk(account::Do::Words(to, k)))); }
        if me || self.may_tidy(to) || self.host(to) == Some(0) { /* (it is asked first: what is gone is gone for everybody) */ more.push((icons::TRASH, "ลบ", Act::Desk(account::Do::Open(account::Desk::Sure(account::Last::Delete(self.about_said(to, k))))))); } if !me { more.push((icons::MORE, "อื่นๆ", Act::Desk(account::Do::Open(account::Desk::More(self.about_said(to, k)))))); }
        // (for a thumb there is no room for all of it in one line: then the emoji stand over the rest, and that says what it does)
        let marks = if shut { 0 } else { quick.len() + 1 }; let two = w < 560.0 && marks > 0; let across = if two { marks.max(more.len()) } else { marks + more.len() } as f32; let s = if two { 44.0f32 } else { 38.0 }.min((w - 36.0) / across); let sw = s * across + if two { 16.0 } else { 24.0 }; let sh = if two { 108.0 } else { 46.0 }; let round = if two { 20.0 } else { 23.0 };
        let sx = (if me { b[0] + b[2] - sw } else { b[0] }).clamp(x + 6.0, (x + w - sw - 6.0).max(x + 6.0)); let sy = if b[1] - sh - 8.0 > y { b[1] - sh - 8.0 } else { (b[1] + b[3] + 8.0).min(y + h - sh - 8.0).max(y + 8.0) }; let r = [sx, sy, sw, sh]; self.shade(pen, r, round); pen.flat(r, c.paper, round, 0, 0.0, None); pen.flat(r, c.line, round, 0, 1.0, None); self.hot(pen, r, Act::Panel);
        let mine: Vec<String> = self.house.talk(to)[k].marks.iter().filter(|m| m.me).map(|m| m.e.clone()).collect(); let step = if two { (sw - 16.0) / marks as f32 } else { s }; let tall = if two { 44.0 } else { 38.0 }; let mut at = sx + 8.0;
        for (e, q) in quick.iter().enumerate() { let r = [at, sy + 4.0, step, tall]; if mine.iter().any(|m| m == q) { pen.flat([at + (step - 38.0) / 2.0, sy + 4.0 + (tall - 38.0) / 2.0, 38.0, 38.0], c.lift, 19.0, 0, 0.0, None); } let up = if self.under_mouse(pen, r) { 4.0 } else { 0.0 }; let z = if two { 27.0 } else { 25.5 }; pen.face(q, [at + (step - z) / 2.0, sy + 4.0 + (tall - z) / 2.0 - up], z); self.hot(pen, r, Act::React(to, k, e)); at += step; }
        if marks > 0 { let r = [at + (step - 30.0) / 2.0, sy + 4.0 + (tall - 30.0) / 2.0, 30.0, 30.0]; pen.flat(r, c.lift, 15.0, 0, 0.0, None); self.knob(pen, [at + step / 2.0, sy + 4.0 + tall / 2.0], icons::ADD, 17.0, c.ink, Act::Pick(pick::Do::Open(pick::For::Mark(to, k), pick::Tab::Emoji))); at += step; }
        if two {
            pen.flat([sx + 14.0, sy + 51.0, sw - 28.0, 1.0], c.line, 0.0, 0, 0.0, None); let step = (sw - 16.0) / more.len() as f32;
            for (n, (p, t, act)) in more.into_iter().enumerate() { let m = sx + 8.0 + (n as f32 + 0.5) * step; let r = [m - step / 2.0, sy + 53.0, step, 54.0]; self.glow(pen, r, 14.0); pen.icon([m, sy + 70.0], p, 19.0, c.ink, 1.0); pen.text(m, sy + 83.0, self.tr(t), None, Look { size: 12.0, side: Side::Centre, ..Look::default() }, c.soft, 1.0); self.hot(pen, r, act); }
        } else { if marks > 0 { pen.flat([at + 3.0, sy + 11.0, 1.0, 24.0], c.line, 0.0, 0, 0.0, None); } at += 8.0; for (p, _, act) in more { self.knob(pen, [at + s / 2.0, sy + 23.0], p, 18.0, c.ink, act); at += s; } }
    }
    /// How it lies for what stands in it now: its column, the size of its letters, their lines, the room at its sides, the field, and how high all of it is.
    fn writing_lies(&self, pen: &mut Pen, to: To, s: Option<&Suit>, id: &'static str, all: [f32; 2]) -> Written {
        let col = self.column(s, all); let w = col[1]; let small = id == "pop" || matches!(self.over, Some(over::Over::Post(_))); let size = if small { 14.5 } else { 15.0 }; let text = self.text(id); let look = Look { size, ..Look::default() }; let worn = self.typed_as(self.hand(Some(to)), &text, look); let lead = worn.line; let pad = if small { 10.0 } else { 16.0f32.min(w * 0.03).max(10.0) }; let fw = w - pad * 2.0 - 38.0 - 44.0; let tw = (fw - 16.0 - 74.0).max(40.0);
        let lines = if text.is_empty() { 1.0 } else { let t = if text.ends_with('\n') { format!("{text}a") } else { text.clone() }; (pen.kit.ty.measure(&t, worn.face, Look { max: tw - 4.0, ..worn.look }).1 / lead).round().clamp(1.0, if small { 4.0 } else { 7.0 }) }; let fh = lines * lead + 19.0;
        // who hears it (under a post), what it answers, the photos that go with it: each a strip above the field
        // (only once somebody writes: until then it is a place to write like any other)
        let who = if self.tellable(to).is_some() && (self.alone || !text.is_empty() || self.typing && self.live == "note") { 38.0 } else { 0.0 }; let mends = self.mends.as_ref().is_some_and(|m| m.to == to); let re = if mends { 40.0 } else if self.re.get(&to).is_some_and(|id| self.house.talk(to).iter().any(|m| m.id == *id)) && !(who > 0.0 && self.alone) { 40.0 } else { 0.0 }; let laid = if self.laid.contains_key(&to) { 74.0 } else { 0.0 };
        // (nobody reads what is written to a sample: said as soon as somebody writes, and not only when it is sent)
        let tried = if self.pretend(to) && (!text.trim().is_empty() || self.house.talk(to).iter().any(|m| m.me && m.born > 0.0)) { 40.0 } else { 0.0 };
        Written { col, small, look, lead, lines, pad, fw, tw, fh, who, re, tried, tall: fh + 22.0 + who + re + laid + tried }
    }
    pub(super) fn composer_tall(&self, pen: &mut Pen, to: To, s: Option<&Suit>, id: &'static str, all: [f32; 2]) -> f32 { self.writing_lies(pen, to, s, id, all).tall }
    /// Is there nobody at the other end? Without an account everybody is a sample, but for whoever a link led to.
    pub(super) fn pretend(&self, to: To) -> bool { !self.net.on() && match to { To::One(i) => !self.visitor(i), To::Many(_) => true, To::Under(_) => self.host(to).is_none_or(|i| !self.visitor(i)) } }
    /// Over the field: that nobody reads it, and the way to people who do.
    fn nobody_reads(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) {
        let c = self.tone(); let b = self.tr("สมัคร"); let bw = self.long(pen, b, 13.0, true) + 26.0; self.button(pen, [x + w - bw, y + 9.0, bw, 30.0], b, true, true, Act::Desk(account::Do::Open(account::Desk::Up))); let room = w - bw - 16.0; let t = self.tr("ไม่มีใครได้อ่าน นี่คือตัวอย่าง"); let t = if pen.kit.ty.measure(t, None, Look { size: 13.5, ..Look::default() }).0 > room { self.tr("ไม่มีใครได้อ่าน") } else { t }; self.label(pen, [x + 4.0, y + 14.0, room], t, 13.5, false, c.ink);
    }
    /// Under a post of a friend: whether everybody hears it, or only they do.
    fn who_hears(&mut self, pen: &mut Pen, i: usize, [x, y, w]: [f32; 3]) {
        let c = self.tone(); let name = self.name(i); let mut at = x; let look = Look { size: 13.0, bold: true, ..Look::default() };
        for (on, path, t) in [(!self.alone, icons::WORLD, self.tr("ทุกคนเห็น").to_string()), (self.alone, icons::LOCK, format!("{} {name}", self.tr("แค่")))] {
            let t = self.fit(pen, &t, look, w * 0.5); let r = [at, y + 9.0, self.long(pen, &t, 13.0, true) + 40.0, 31.0]; if on { pen.flat(r, solid(c.ink), 15.5, 0, 0.0, None); } else { self.glow(pen, r, 15.5); } let ink = if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }; pen.icon([at + 17.0, y + 24.5], path, 16.0, ink, 1.0); pen.text(at + 29.0, y + 15.3, &t, None, look, ink, 1.0); self.hot(pen, [r[0], r[1] - 5.0, r[2], 38.0], Act::Alone(path == icons::LOCK)); at += r[2] + 4.0;
        }
    }
    /// Where you write. Its foot is at `floor`; gives back its top.
    pub(super) fn composer(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, id: &'static str, all: [f32; 2], floor: f32) -> f32 {
        let c = self.tone(); let Written { col: [x, w], small, look, lead, lines, pad, fw, tw, fh, who: hears, re: over, tried, tall } = self.writing_lies(pen, to, s, id, all); let cl = s.map(|s| self.cloth(s)); let size = look.size; let text = self.text(id); let fx = x + pad + 38.0; let laid = self.laid.get(&to).cloned().unwrap_or_default();
        let mends = self.mends.as_ref().filter(|m| m.to == to).map(|m| m.id.clone()); let re = mends.as_ref().or(self.re.get(&to)).filter(|_| over > 0.0).and_then(|id| self.house.talk(to).iter().find(|m| m.id == *id)).map(|m| (self.speaker(to, m), if m.text.is_empty() { self.sent(m).to_string() } else { self.told_short(&m.text) }));
        let top = floor - tall; /* (under a phone's keyboard too: its corners are round) */ let end = if !small && !self.wide() { self.full } else { floor }; let whole = [all[0], top, all[1], end - top]; let field = [fx, floor - fh - 11.0, fw, fh]; self.hot(pen, whole, Act::Bar(id));
        if let Some(s) = s { self.foot_of(pen, s, whole, field); } else { pen.flat([x, top, w, 1.0], c.line, 0.0, 0, 0.0, None); pen.flat(field, c.lift, 20.0, 0, 0.0, None); }
        if tried > 0.0 { self.nobody_reads(pen, [x + pad, top, w - pad * 2.0]); } let whole = top; let top = top + tried;
        if hears > 0.0 && let Some(i) = self.tellable(to) { self.who_hears(pen, i, [x + pad, top, w - pad * 2.0]); } let top = top + hears;
        if let Some((who, t)) = re { pen.icon([x + pad + 15.0, top + 24.0], if mends.is_some() { icons::PENCIL } else { icons::REPLY }, 16.0, c.soft, 1.0); let n = if mends.is_some() { self.tr("แก้ข้อความ").to_string() } else { format!("{} {who}", self.tr("ตอบ")) }; let nw = self.label(pen, [fx + 4.0, top + 14.0, fw * 0.4], &n, 13.0, true, c.ink); self.label(pen, [fx + 14.0 + nw, top + 14.0, fw - nw - 40.0], &t, 13.0, false, c.soft); self.knob(pen, [x + w - pad - 16.0, top + 24.0], icons::CLOSE, 17.0, c.soft, Act::NoReply); }
        if !laid.is_empty() {
            // (all of it can be seen and taken out again, however narrow it is here: it slides, and what came last is in sight)
            let row = [all[0], top + over + 2.0, all[1], 74.0]; let long = fx - all[0] + laid.len() as f32 * 70.0 + pad - all[1]; if long > 0.0 { self.hot(pen, row, Act::Pane(Pane::Laid)); } if laid.len() > self.lain { self.rolls.insert(Pane::Laid, [1e6, 1e6]); } let clip = held(pen, row); let slid = self.roll(Pane::Laid, long);
            for (n, p) in laid.iter().enumerate() {
                let r = [(fx + n as f32 * 70.0 - slid).round(), top + over + 12.0, 60.0, 60.0]; if r[0] + 60.0 < all[0] || r[0] > all[0] + all[1] { continue; }
                if let Some(p) = papers::of(p) { self.paper_tile(pen, &p, r); } else { let film = clip::film(p).is_some(); let p = self.pic(p); pen.art(r, p, None, 10.0, Fix::default(), None, None); if film { pen.flat([r[0] + 4.0, r[1] + 38.0, 18.0, 18.0], [0.0, 0.0, 0.0, 0.5], 9.0, 0, 0.0, None); pen.icon([r[0] + 13.5, r[1] + 47.0], icons::PLAY, 10.0, WHITE, 1.0); } } self.off(pen, [r[0] + 50.0, r[1] + 10.0], n);
            }
            pen.clip = clip;
        } self.lain = laid.len();
        let fy = field[1]; let mid = floor - 11.0 - 20.0; if mends.is_none() { self.knob(pen, [x + pad + 15.0, mid], icons::IMAGE, 21.0, c.ink, Act::Attach); }
        let name = self.title(to); let hint = if let To::Under(_) = to { if hears > 0.0 && self.alone { format!("{} {name}", self.tr("บอก")) } else { self.tr(if self.pretend(to) { TRY } else { "พูดอะไรสักหน่อย" }).into() } } else if self.slowed(to) > 0 { self.tr("ห้องนี้คุยช้าๆ พิมพ์ได้อีกใน {} วิ").replace("{}", &self.slowed(to).to_string()) } else if self.net.on() { format!("{} {name}", self.tr("ส่งข้อความถึง")) } else { self.tr(TRY).into() }; let hint = self.fit(pen, &hint, look, tw);
        let way = self.hand(Some(to)).to_string(); self.slot_in(pen, Slot { id, at: [fx + 16.0, fy + 9.0, tw, lines * lead], hit: [fx, fy, fw - 74.0, fh], hint: &hint, size, lines: true, secret: false }, &way); let under = cl.map_or(c.lift, |c| c.tone.lift); self.aa(pen, Some(to), [fx + fw - 55.0, mid], under); let at = pick::For::Talk(to); self.knob(pen, [fx + fw - 21.0, mid], icons::SMILE, 20.0, if self.pick.of == Some(at) { c.ink } else { c.soft }, Act::Pick(pick::Do::Open(at, pick::Tab::Emoji)));
        let slow = if mends.is_some() { 0 } else { self.slowed(to) }; let can = slow == 0 && (!text.trim().is_empty() || !laid.is_empty()); let s = [x + w - pad - 36.0, mid - 18.0, 36.0, 36.0]; let a = cl.map_or_else(|| self.accent(to), |c| c.accent); if can { pen.flat(s, a, cl.map_or(18.0, |c| c.round.min(18.0)), 0, 0.0, None); } pen.icon([s[0] + 18.0, mid], if mends.is_some() { icons::TICK } else { icons::SEND }, 19.0, if can { on(a) } else { c.soft }, if can { 1.0 } else { 0.6 }); if can { self.hot(pen, s, Act::Send); }
        whole
    }
    /// Every emoji and GIFs (pick.rs), over the place where one writes here: for the words, or as a mark on something that was said.
    pub(super) fn picks_in(&mut self, pen: &mut Pen, to: To, x: [f32; 2], foot: f32, roof: f32) -> f32 { let at = match self.pick.of { Some(f @ pick::For::Mark(t, _)) if t == to => f, _ => pick::For::Talk(to) }; self.pick_over(pen, at, x, foot, roof) }
    /// The small window: talking without leaving what you are looking at.
    /// Where the small window stands: in the corner, and beside a page that is gone past in the column of the card about them, under it or over it.
    pub(super) fn pop_at(&self) -> Option<[f32; 4]> {
        self.pop.filter(|_| !self.place.talks() && self.wide())?; if self.place != Place::Swipe { let (w, h) = (348.0, 500f32.min(self.h - 24.0)); let foot = if let Place::Page(i) = self.place { self.bars_of(i)[1] } else { 0.0 }; return Some([self.w - w - 16.0, self.floor() - h - 14.0 - foot, w, h]); }
        let [roof, foot] = self.bars_of(self.cur()); let room = self.h - roof - foot; let left = room - swipe::GAP * 2.0 - self.touch.card - 14.0; let h = if left >= 330.0 { left } else { room - 24.0 }.min(500.0); Some([self.w - swipe::CARD - 16.0, self.floor() - h - 14.0 - foot, swipe::CARD, h])
    }
    pub(super) fn popup(&mut self, pen: &mut Pen) {
        let Some(to) = self.pop.filter(|_| !self.place.talks() && self.wide()) else { return }; let c = self.tone(); let t = self.pops.x.clamp(0.0, 1.05); if t < 0.01 && self.pops.to == 0.0 { return; }
        let Some([x, y, w, h]) = self.pop_at() else { return }; let y = y + (1.0 - t) * 36.0; let base = std::mem::replace(&mut pen.op, t.min(1.0));
        // what it wears lies in a frame of the app's own: the window stays the same whoever is in it
        let e = if self.talk_suit(to).is_some() { 4.0 } else { 0.0 }; let r = [x + e, y + e, w - e * 2.0, h - e * 2.0];
        self.shade(pen, [x, y, w, h], 18.0); pen.flat([x, y, w, h], c.paper, 18.0, 0, 0.0, None); self.hot(pen, [x, y, w, h], Act::Panel); let clip = std::mem::replace(&mut pen.clip, [r[0], r[1], r[0] + r[2], r[1] + r[3]]);
        self.talk(pen, to, "pop", r); if e > 0.0 { corners(pen, r, 14.0, c.paper); } pen.clip = clip; pen.flat([x, y, w, h], c.line, 18.0, 0, 1.0, None); pen.op = base;
    }
}
pub(super) fn hex3(c: u32) -> [f32; 3] { let h = hex(c); [h[0], h[1], h[2]] }

/// How well one can be read on the other: 1 not at all, 21 black on white. Words need 4.5.
pub(super) fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 { let light = |c: [f32; 3]| { let v = c.map(|v| if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }); 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2] }; let (a, b) = (light(a), light(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
/// Black or white, whichever is read better on it: for what somebody turned the colours of themselves, and nobody has looked at since.
pub(super) fn reads(on: [f32; 4]) -> [f32; 3] { let p = [on[0], on[1], on[2]]; if contrast([0.0; 3], p) >= contrast([1.0; 3], p) { [0.0; 3] } else { [1.0; 3] } }
/// A colour as close to `c` as can still be read on `paper`.
pub(super) fn clear(c: [f32; 3], paper: [f32; 4]) -> [f32; 3] { let (p, to) = ([paper[0], paper[1], paper[2]], on(paper)); (0..=10).map(|k| [0, 1, 2].map(|i| c[i] + (to[i] - c[i]) * k as f32 / 10.0)).find(|c| contrast(*c, p) >= 4.5).unwrap_or(to) }
