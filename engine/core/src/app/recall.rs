//! What was said, by its words (docs/api.md §27): below the people, chats and crews that are found in the field at the top, and in one conversation by
//! itself, from its three dots. One list for both: who said it, where, when, and the line with the words in it. Pressed, one is taken there (quoted.rs).
use super::{bar::{Slot, solid}, net::{Want, all, encode, n, s}, over::Over, sought::Found, *};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Do { /// look for something in this conversation
    In(To), /// to that line; of the list for one conversation (`true`), or for all
    To(bool, usize), /// on, in what was said before that
    More(bool) }
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line { id: String, to: To, by: usize, /// what is before the words, the words, what is after them
    parts: [String; 3], when: i64 }
/// The list, for these words.
#[derive(Default)]
pub(super) struct Recall { q: String, lines: Vec<Line>, /// there is more to look through: from here
    more: Option<String>, due: i64, /// which question this is: an answer to one before it is not looked at
    turn: u32, going: bool, wrong: Option<&'static str>, /// this server cannot look for words
    old: bool, /// which of them return would go to; a key chose it, and it has to come into sight
    at: usize, keys: bool, moved: bool }

#[cfg(test)] impl Recall { pub(super) fn is_empty(&self) -> bool { self.lines.is_empty() && self.q.is_empty() } }
/// So few letters are looked for, and so long after the last one was typed (ms).
const LEAST: usize = 2;
const PAUSE: i64 = 350;
const HIGH: f32 = 62.0;

impl App {
    /// The words that are looked for now, one space between them.
    fn recall_word(&self, one: bool) -> String { self.text(if one { "recall" } else { "find" }).split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() }
    /// Can it be looked for here, and is there enough to look for?
    pub(super) fn recalls(&self, one: bool) -> bool { self.net.on() && !self.net.recall[usize::from(one)].old && self.recall_word(one).chars().count() >= LEAST }
    /// What was found, for as long as it has to do with what stands in the field: with another letter it stays until that one is answered.
    fn recall_lines(&self, one: bool) -> &[Line] { let (r, q) = (&self.net.recall[usize::from(one)], self.recall_word(one)); if self.recalls(one) && !r.q.is_empty() && (q.contains(&r.q) || r.q.contains(&q)) { &r.lines } else { &[] } }
    pub(super) fn recall_found(&self) -> Vec<Found> { (0..self.recall_lines(false).len()).map(Found::Line).collect() }
    /// Nothing is there, nothing is coming, and nothing has to be said about that.
    pub(super) fn recall_none(&self) -> bool { let r = &self.net.recall[0]; !self.recalls(false) || self.recall_lines(false).is_empty() && !r.going && r.due == 0 && r.more.is_none() && r.wrong.is_none() }

    pub(super) fn recall_typed(&mut self, one: bool) {
        let (on, q, now) = (self.recalls(one), self.recall_word(one), self.now()); let r = &mut self.net.recall[usize::from(one)]; if on && q == r.q { r.due = 0; return; } (r.at, r.keys, r.moved) = (0, false, false); r.turn += 1; (r.going, r.wrong, r.more) = (false, None, None); r.due = if on { now + PAUSE } else { r.q.clear(); r.lines.clear(); 0 };
    }
    pub(super) fn recall_tick(&mut self, now: i64) { for one in [false, true] { if self.net.recall[usize::from(one)].due > 0 && now >= self.net.recall[usize::from(one)].due { self.recall_ask(one, false); } } }
    fn recall_ask(&mut self, one: bool, more: bool) {
        let q = self.recall_word(one); let within = if one { let Some(Over::Recall(to)) = &self.over else { self.net.recall[1].due = 0; return }; self.chat_of(*to) } else { None }; if one && within.is_none() || !self.recalls(one) { self.net.recall[usize::from(one)].due = 0; return; }
        let r = &mut self.net.recall[usize::from(one)]; let from = if more { r.more.clone() } else { None }; if more && (from.is_none() || r.going) { return; } r.turn += 1; (r.due, r.going, r.wrong) = (0, true, None); if !more { r.q = q.clone(); r.more = None; } let turn = r.turn;
        let path = format!("/api/messages/search?q={}{}{}", encode(&q), within.map_or(String::new(), |c| format!("&in={c}")), from.map_or(String::new(), |c| format!("&cursor={}", encode(&c)))); self.call(Want::Recalled { one, turn, more }, "GET", &path, None);
    }
    pub(super) fn recalled(&mut self, one: bool, turn: u32, more: bool, status: u32, v: &Value) {
        let k = usize::from(one); if self.net.recall[k].turn != turn { return; } self.asks.push(Ask::Tick); let ok = (200..300).contains(&status); let new = if ok { all(v, "results").iter().filter_map(|l| self.recall_line(l)).collect() } else { vec![] };
        let r = &mut self.net.recall[k]; r.going = false; if !ok { r.old = status == 404; r.wrong = Some(match status { 0 => "ต่อเน็ตไม่ได้ ลองอีกครั้ง", 429 => "ลองบ่อยไปหน่อย รอสักครู่แล้วลองใหม่", _ => "ทำไม่สำเร็จ ลองอีกครั้ง" }); if !more { r.lines.clear(); r.q.clear(); } return; }
        if !more { r.lines.clear(); } for l in new { if !r.lines.iter().any(|o| o.id == l.id) { r.lines.push(l); } } r.more = v["cursor"].as_str().map(String::from);
    }
    /// One of the server's lines. None: it is from a talk this machine has not heard of yet.
    fn recall_line(&mut self, v: &Value) -> Option<Line> {
        let id = s(v, "channelId"); let to = match self.where_is(id) { Some(to) => to, None if v["with"].is_object() => { let i = self.meet(&v["with"]); if i == 0 { return None; } /* (a chat that was taken out of the list, on another machine) */ self.unlisted_is(i, id.into(), 0); To::One(i) } None => { if v["crewId"].is_string() { self.net_crews(); } return None; } };
        if let To::Many(g) = to && self.house.groups[g].out { return None; } let by = self.meet(&v["by"]); let p = |k: usize| v["line"][k].as_str().unwrap_or("").to_string(); Some(Line { id: s(v, "id").into(), to, by, parts: [p(0), p(1), p(2)], when: n(v, "createdAt") })
    }

    pub(super) fn recall_deed(&mut self, d: Do) {
        match d {
            Do::In(to) => { if self.over.is_some() { self.mine.from = None; self.act(Act::Shut); } self.texts.remove("recall"); let turn = self.net.recall[1].turn + 1; self.net.recall[1] = Recall { turn, old: self.net.recall[0].old, ..Recall::default() }; self.rolls.remove(&Pane::Over); self.lift_up(Over::Recall(to)); self.write_soon("recall"); }
            Do::More(one) => { self.recall_ask(one, true); self.asks.push(Ask::Tick); }
            // (the words stay in the field at the top: whoever comes back finds what was found)
            Do::To(one, k) => {
                let Some(l) = self.recall_lines(one).get(k).cloned() else { return }; if one { self.act(Act::Shut); } let small = self.pop == Some(l.to) && !self.place.talks(); if !small && !(self.over.is_none() && self.place.talks() && self.chat == Some(l.to)) { self.act(Act::Open(l.to)); }
                self.asks.push(Ask::Tick); self.lead_to(l.to, l.id, if small { Pane::Small(l.to) } else { Pane::Talk(l.to) });
            }
        }
    }
    /// Is there something to choose from in the sheet? Then up and down are for that.
    pub(super) fn recall_open(&self) -> bool { self.live == "recall" && self.typing && matches!(self.over, Some(Over::Recall(_))) && !self.recall_lines(true).is_empty() }
    pub(super) fn recall_key(&mut self, k: &str) { let n = self.recall_lines(true).len(); let r = &mut self.net.recall[1]; r.at = if k == "up" { r.at.saturating_sub(1) } else { (r.at + 1).min(n.saturating_sub(1)) }; (r.keys, r.moved) = (true, true); self.asks.push(Ask::Tick); }
    /// Return: there. Before anything was found it is looked for at once.
    pub(super) fn recall_enter(&mut self) { let r = &self.net.recall[1]; if self.recall_word(true) != r.q { self.recall_ask(true, false); } else if !r.lines.is_empty() { let k = r.at; self.act(Act::Recall(Do::To(true, k))); } }

    // ---- how it looks
    /// Where that was said, when it stands among others.
    fn recall_where(&self, l: &Line) -> String { match (l.to, self.crew_of(l.to)) { (_, Some((c, _))) => format!("{}, {}", self.crew_name(c), self.title(l.to)), (To::One(i), _) if l.by == 0 => self.tr("ถึง {}").replace("{}", &self.name(i)), (To::One(_), _) => self.tr("ถึงคุณ").into(), _ => self.title(l.to) } }
    /// What a row is called where the edge of the list cuts its words off.
    pub(super) fn recall_name(&self, one: bool, k: usize) -> Option<String> { let l = self.recall_lines(one).get(k)?; Some(format!("{}, {}", if l.by == 0 { self.tr("คุณ").to_string() } else { self.name(l.by) }, l.parts.concat())) }
    fn recall_row(&mut self, pen: &mut Pen, one: bool, k: usize, l: &Line, [x, y, w]: [f32; 3]) {
        let r = [x - 8.0, y, w + 16.0, HIGH - 4.0]; if one || self.wide() { self.glow(pen, r, 13.0); } let act = Act::Recall(Do::To(one, k)); self.hot(pen, r, act); if y > pen.clip[3] || y + HIGH < pen.clip[1] { return; } let c = self.tone(); let told = pen.told(); self.portrait(pen, l.by, [x, y + 10.0], 38.0, None);
        let (tx, room) = (x + 50.0, w - 50.0); let who = if l.by == 0 { self.tr("คุณ").to_string() } else { self.name(l.by) }; let (at, small) = (self.ago(l.when), Look { size: 12.5, ..Look::default() }); let aw = pen.kit.ty.measure(&at, None, small).0; pen.text(tx + room - aw, y + 10.0, &at, None, small, c.soft, 1.0);
        let place = if one { String::new() } else { self.recall_where(l) }; let free = room - aw - 14.0; let nw = self.label(pen, [tx, y + 8.0, if place.is_empty() { free } else { free * 0.62 }], &who, 14.5, true, c.ink); if !place.is_empty() && free - nw > 46.0 { self.label(pen, [tx + nw + 8.0, y + 10.0, free - nw - 8.0], &place, 12.5, false, c.soft); }
        // (a space at the end of a line has no width: it is measured with something after it)
        let (look, bold) = (Look { size: 14.0, ..Look::default() }, Look { size: 14.0, bold: true, ..Look::default() }); let long = |pen: &mut Pen, t: &str, look: Look| if t.is_empty() { 0.0 } else { pen.kit.ty.measure(&format!("{t}."), None, look).0 - pen.kit.ty.measure(".", None, look).0 };
        let ty = y + 31.0; let mut at_x = tx; let [a, b, z] = &l.parts; if !a.is_empty() { pen.text(at_x, ty, a, None, look, c.soft, 1.0); at_x += long(pen, a, look); } let left = tx + room - at_x; let b = self.fit(pen, b, bold, left); let bw = long(pen, &b, bold); let wide = pen.kit.ty.measure(b.trim_end(), None, bold).0;
        pen.flat([at_x - 2.0, ty - 1.0, wide + 4.0, 21.0], [c.ink[0], c.ink[1], c.ink[2], 0.13], 5.0, 0, 0.0, None); pen.text(at_x, ty, &b, None, bold, c.ink, 1.0); at_x += bw; let left = tx + room - at_x; if !z.is_empty() && left > 24.0 { let z = self.fit(pen, z, look, left); pen.text(at_x, ty, &z, None, look, c.soft, 1.0); }
        if pen.told() != usize::MAX { let t = [who, place, l.parts.concat(), at].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", "); pen.hear_instead(told, [tx, y + 4.0, room, HIGH - 12.0], &t); }
    }
    /// The lines, how it is going, and the way further back. Gives back how high that is.
    fn recall_rows(&mut self, pen: &mut Pen, one: bool, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let lines = self.recall_lines(one).to_vec(); let mut at = y; for (k, l) in lines.iter().enumerate() { self.recall_row(pen, one, k, l, [x, at, w]); if !one { self.sought_line(k, [x - 8.0, at, w + 16.0, HIGH - 4.0]); } at += HIGH; }
        let r = &self.net.recall[usize::from(one)]; let (going, more, wrong) = (r.going || r.due > 0, r.more.is_some(), r.wrong); let look = Look { size: 13.5, max: w, ..Look::default() };
        let t = if let Some(t) = wrong { Some(t) } else if going { (more || lines.is_empty()).then_some("กำลังหา...") } else if lines.is_empty() { Some(if more { "ยังไม่เจอในข้อความช่วงหลัง" } else { "ไม่เจอคำนี้" }) } else { None };
        if let Some(t) = t.filter(|_| self.recalls(one)) { let t = self.tr(t); let h = pen.text(x, at + 6.0, t, None, look, c.soft, 1.0)[1]; at += h + 14.0; } if more && !going { let t = self.tr("หาย้อนไปอีก"); let bw = self.long(pen, t, 13.0, true) + 30.0; self.button(pen, [x, at + 6.0, bw, 34.0], t, false, true, Act::Recall(Do::More(one))); at += 50.0; } at - y
    }
    /// Below whoever was found: what was said. Nothing when there is nothing to say about it.
    pub(super) fn recall_part(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], first: bool) -> f32 { if self.recall_none() { return 0.0; } let c = self.tone(); let top = if first { 0.0 } else { 14.0 }; pen.text(x, y + top, self.tr("ข้อความในแชท"), None, Look { size: 16.0, bold: true, ..Look::default() }, c.ink, 1.0); top + 32.0 + self.recall_rows(pen, false, [x, y + top + 32.0, w.min(760.0)]) + 6.0 }
    /// In one conversation: the field, and what was found.
    pub(super) fn recall_sheet(&mut self, pen: &mut Pen, to: To, all: [f32; 4]) {
        if self.chat_of(to).is_none() || matches!(to, To::Many(g) if self.house.groups[g].out) { return self.act(Act::Shut); } let c = self.tone(); let [x, y, w, h] = self.sheet_of(pen, all, 500.0, 640.0); let t = self.tr(if self.crew_of(to).is_some() { "ค้นหาในห้องนี้" } else { "ค้นหาในแชทนี้" }); let tw = self.label(pen, [x + 22.0, y + 18.0, w - 80.0], t, 18.0, true, c.ink); let left = w - 80.0 - tw - 10.0; if left > 60.0 { let n = self.title(to); self.label(pen, [x + 32.0 + tw, y + 22.5, left], &n, 13.5, false, c.soft); } self.knob(pen, [x + w - 30.0, y + 30.0], icons::CLOSE, 22.0, c.soft, Act::Shut);
        pen.flat([x + 18.0, y + 56.0, w - 36.0, 40.0], c.lift, 20.0, 0, 0.0, None); pen.icon([x + 38.0, y + 76.0], icons::SEARCH, 16.0, c.soft, 1.0); let hint = self.tr("คำที่จำได้"); self.slot(pen, Slot { id: "recall", at: [x + 56.0, y + 64.0, w - 100.0, 24.0], hit: [x + 18.0, y + 56.0, w - 36.0, 40.0], hint, size: 14.5, lines: false, secret: false });
        let r = [x, y + 106.0, w, h - 106.0]; self.hot(pen, r, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, r[1], x + w, r[1] + r[3]]); let from = self.hits.len(); let slid = self.rolled(Pane::Over); let top = r[1] + 4.0 - slid;
        let tall = if self.recalls(true) { self.recall_rows(pen, true, [x + 24.0, top, w - 48.0]) } else { if !self.recall_word(true).is_empty() { let t = self.tr("พิมพ์อย่างน้อยสองตัว"); pen.text(x + 24.0, top + 6.0, t, None, Look { size: 13.5, ..Look::default() }, c.soft, 1.0); } 0.0 };
        // what return goes to has a line around it, wherever there are keys
        let (at, keys) = (self.net.recall[1].at, self.net.recall[1].keys); if self.recall_open() && (self.wide() || keys) { let y = top + at as f32 * HIGH; pen.flat([x + 13.0, y - 1.0, w - 26.0, HIGH - 2.0], solid(c.ink), 14.0, 0, 2.0, None); if std::mem::take(&mut self.net.recall[1].moved) { let by = if y < r[1] { y - r[1] - 6.0 } else { (y + HIGH + 8.0 - r[1] - r[3]).max(0.0) }; if by != 0.0 { let r = self.rolls.entry(Pane::Over).or_default(); r[0] = (r[0] + by).max(0.0); r[1] = r[1].max(r[0]); self.sought.again = true; } } }
        self.roll(Pane::Over, tall + 16.0 - r[3]); self.keep_in(from, r); pen.clip = clip;
    }
}
