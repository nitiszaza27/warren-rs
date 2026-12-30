//! People nobody you know knows: whoever asked to be friends, or wrote, and has no tie with you (docs/api.md §8). They wait here and make
//! no sound and no number anywhere. A sheet of the account's (account.rs), and what is said before one of them is let in.
use super::{account::{About, Desk, Do, Last, Letter}, net::Want, *};

/// What a friend can do that others cannot. It stands there before anybody is let in.
const FRIEND: &str = "ถ้ารับเป็นเพื่อน เขาจะเห็นโพสต์กับสตอรี่ของคุณ ทักและโทรหาคุณได้ และเขียนใต้โพสต์กับในสมุดเยี่ยมได้";

impl App {
    /// Those who wait: who came from your own page first, then the latest.
    pub(super) fn far_ones(&self) -> Vec<usize> { let mut v: Vec<usize> = (1..self.house.rooms.len()).filter(|i| self.house.rooms[*i].far()).collect(); v.sort_by_key(|i| { let r = &self.house.rooms[*i]; (!r.came, -self.last_at(To::One(*i))) }); v }
    /// The groups you were put into where not everybody is your friend, until you say yes.
    fn far_groups(&self) -> Vec<usize> { let mut v: Vec<usize> = (0..self.house.groups.len()).filter(|g| { let g = &self.house.groups[*g]; g.far && !g.out }).collect(); v.sort_by_key(|g| -self.last_at(To::Many(*g))); v }
    fn far_ids(&self) -> Vec<String> { self.far_ones().into_iter().map(|i| self.house.rooms[i].id.clone()).chain(self.far_groups().into_iter().map(|g| self.house.groups[g].id.clone())).collect() }
    /// Somebody waits there whom you have not looked at. A dot says so: no number, no name, no sound.
    pub(super) fn far_new(&self) -> bool { self.net.on() && self.far_ids().iter().any(|i| !self.house.met.contains(i)) }
    /// The same by where it would be looked for: a group one was asked into among the chats, people among the people.
    pub(super) fn far_new_in(&self, p: Place) -> bool { self.net.on() && match p { Place::Chats => self.far_groups().into_iter().map(|g| &self.house.groups[g].id).any(|i| !self.house.met.contains(i)), _ => self.far_ones().into_iter().map(|i| &self.house.rooms[i].id).any(|i| !self.house.met.contains(i)) } }
    pub(super) fn far_met(&mut self) { let all = self.far_ids(); if all != self.house.met { self.house.met = all; self.asks.push(Ask::Save); } }
    pub(super) fn far_any(&self) -> bool { !self.far_ones().is_empty() || !self.far_groups().is_empty() }
    /// How many are in it, and how many of them you know.
    /// Whoever puts somebody into a group is a friend of theirs: that is not "somebody you do not know".
    fn far_title(&self) -> &'static str { if self.far_ones().is_empty() && !self.far_groups().is_empty() { "เพื่อนชวนคุณเข้ากลุ่ม" } else { "คนที่ยังไม่รู้จัก" } }
    fn folk_line(&self, g: usize) -> String { let who = &self.house.groups[g].who; let know = who.iter().filter_map(|w| self.house.find(w)).filter(|i| self.house.rooms[*i].bond == Bond::Friend).count(); format!("{} {}, {} {know}", who.len() + 1, self.tr("คน"), self.tr("เพื่อนของคุณ")) }
    /// What one of them wants, in a line: what they wrote, or that they would like to be friends.
    fn far_line(&self, i: usize) -> String {
        let r = &self.house.rooms[i]; if let Some(m) = r.talk.iter().rev().find(|m| !m.me && !m.note) { return if m.text.is_empty() { self.sent(m).into() } else { m.text.clone() }; }
        self.tr(if r.bond == Bond::Asks { if r.came { "มาจากห้องของคุณ อยากเป็นเพื่อน" } else { "อยากเป็นเพื่อน" } } else { "ทักมา" }).into()
    }
    pub(super) fn far_sheet(&mut self, pen: &mut Pen, all: [f32; 4]) {
        let c = self.tone(); let groups = self.far_groups(); let who = self.far_ones(); let all_of = (groups.len() + who.len()) as f32; let all_no = if who.iter().filter(|i| self.house.rooms[**i].bond == Bond::Asks).count() > 2 { 46.0 } else { 0.0 }; let wide = 420f32.min(all[2] - 20.0); let look = Look { size: 13.5, max: wide - 48.0, ..Look::default() }; let t = self.tr(if who.is_empty() && !groups.is_empty() { "ในกลุ่มมีคนที่คุณไม่รู้จัก เข้าไปดูก่อนได้ ไม่มีใครรู้ว่าคุณเห็นแล้วหรือยัง" } else { "ไม่มีเพื่อนร่วมกันกับคุณ เขาไม่รู้ว่าคุณเห็นแล้วหรือยัง" }); let th = pen.kit.ty.measure(t, None, look).1;
        let [x, y, w, h] = self.sheet_of(pen, all, 420.0, 60.0 + th + 18.0 + (all_of.max(1.0) * 64.0).min(512.0) + 14.0 + all_no); let title = self.tr(self.far_title()); self.top_of(pen, [x, y, w, h], title); pen.text(x + 24.0, y + 56.0, t, None, look, c.soft, 1.0); let top = y + 60.0 + th + 14.0;
        if all_of == 0.0 { pen.text(x + 24.0, top + 14.0, self.tr("ไม่มีใครรออยู่"), None, Look { size: 14.5, ..look }, c.soft, 1.0); return; }
        let body = [x, top, w, y + h - top - 8.0 - all_no]; if all_no > 0.0 { let t = self.tr("ไม่รับคำขอทั้งหมด"); let tw = self.long(pen, t, 14.0, true); let r = [x + (w - tw) / 2.0 - 20.0, y + h - 50.0, tw + 40.0, 44.0]; self.glow(pen, r, 22.0); pen.text(r[0] + 20.0, r[1] + 12.0, t, None, Look { size: 14.0, bold: true, ..Look::default() }, c.soft, 1.0); self.hot(pen, r, Act::Desk(Do::Open(Desk::Sure(super::account::Last::Nobody)))); } self.hot(pen, body, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, body[1], x + w, body[1] + body[3]]); let from = self.hits.len(); let slid = self.roll(Pane::Over, all_of * 64.0 - body[3]); let first = groups.len();
        for (n, g) in groups.into_iter().enumerate() {
            let r = [x + 12.0, body[1] + n as f32 * 64.0 - slid, w - 24.0, 62.0]; self.glow(pen, r, 14.0); self.crowd(pen, To::Many(g), [r[0] + 10.0, r[1] + 9.0], 44.0, c.paper); let (a, b) = (self.title(To::Many(g)), if who.is_empty() { self.folk_line(g) } else { format!("{}, {}", self.tr("เพื่อนชวนคุณเข้ากลุ่ม"), self.folk_line(g)) });
            self.label(pen, [r[0] + 68.0, r[1] + 11.0, r[2] - 100.0], &a, 15.0, true, c.ink); self.label(pen, [r[0] + 68.0, r[1] + 33.0, r[2] - 100.0], &b, 13.0, false, c.soft); pen.icon([r[0] + r[2] - 18.0, r[1] + 31.0], icons::NEXT, 18.0, c.soft, 1.0); self.hot(pen, r, Act::Desk(Do::Enter(g)));
        }
        for (n, i) in who.into_iter().enumerate().map(|(n, i)| (n + first, i)) {
            let r = [x + 12.0, body[1] + n as f32 * 64.0 - slid, w - 24.0, 62.0]; let asks = self.house.rooms[i].bond == Bond::Asks; let act = Act::Desk(if asks { Do::Open(Desk::Let(i)) } else { Do::Hear(i) }); self.glow(pen, r, 14.0); self.portrait(pen, i, [r[0] + 10.0, r[1] + 9.0], 44.0, None);
            // (a request is answered on the next sheet, where it says what a friend may do: here it says that there is an answer to give)
            let t = self.tr("ตอบคำขอ"); let bw = if asks { self.long(pen, t, 13.0, true) + 26.0 } else { 14.0 }; let room = r[2] - 68.0 - bw - 18.0;
            let (a, b) = (self.name(i), self.far_line(i)); self.label(pen, [r[0] + 68.0, r[1] + 11.0, room], &a, 15.0, true, c.ink); self.label(pen, [r[0] + 68.0, r[1] + 33.0, room], &b.replace('\n', " "), 13.0, false, c.soft); if asks { self.button(pen, [r[0] + r[2] - bw - 10.0, r[1] + 14.0, bw, 34.0], t, true, false, act); } else { pen.icon([r[0] + r[2] - 18.0, r[1] + 31.0], icons::NEXT, 18.0, c.soft, 1.0); } self.hot(pen, r, act);
        }
        self.keep_in(from, body); pen.clip = clip;
    }
    /// One of them, before you say yes.
    pub(super) fn let_sheet(&mut self, pen: &mut Pen, i: usize, all: [f32; 4]) {
        if self.house.rooms.get(i).is_none_or(|r| r.bond != Bond::Asks) { return self.act(Act::Shut); } let c = self.tone(); let wide = 380f32.min(all[2] - 20.0); let look = Look { size: 14.0, max: wide - 48.0, ..Look::default() }; let t = self.tr(FRIEND); let th = pen.kit.ty.measure(t, None, look).1;
        let [x, y, w, h] = self.sheet_of(pen, all, 380.0, 60.0 + 74.0 + th + 18.0 + 52.0 * 3.0 + 40.0); let title = self.tr("อยากเป็นเพื่อนกับคุณ"); self.top_of(pen, [x, y, w, h], title); let (l, inner) = (x + 24.0, w - 48.0); let mut at = y + 60.0;
        let r = [x + 14.0, at - 2.0, w - 28.0, 64.0]; self.glow(pen, r, 14.0); self.portrait(pen, i, [l, at + 5.0], 50.0, None); let (a, b) = (self.name(i), format!("@{}{}", self.house.rooms[i].handle, if self.house.rooms[i].came { format!(", {}", self.low("มาจากห้องของคุณ")) } else { String::new() })); self.label(pen, [l + 64.0, at + 10.0, inner - 90.0], &a, 16.0, true, c.ink); self.label(pen, [l + 64.0, at + 33.0, inner - 90.0], &b, 13.0, false, c.soft); pen.icon([x + w - 32.0, at + 30.0], icons::NEXT, 18.0, c.soft, 1.0); self.hot(pen, r, Act::Desk(Do::Look(i))); at += 74.0;
        pen.text(l, at, t, None, look, c.soft, 1.0); at += th + 18.0;
        for (t, main, act) in [("รับเป็นเพื่อน", true, Do::Let(i, true)), ("ดูห้องเขาก่อน", false, Do::Look(i)), ("ไม่รับ", false, Do::Let(i, false))] { let t = self.tr(t); self.button(pen, [l, at, inner, 44.0], t, main, true, Act::Desk(act)); at += 52.0; }
        let t = self.tr("บล็อก"); let tw = self.long(pen, t, 14.0, true); let from = x + (w - tw) / 2.0; pen.text(from, at + 2.0, t, None, Look { size: 14.0, bold: true, ..Look::default() }, chats::hex3(bar::RED), 1.0); self.hot(pen, [from - 20.0, at - 7.0, tw + 40.0, 36.0], Act::Desk(Do::Shun(i)));
    }
    /// What is done with one of them. The sheet with the others stays for as long as somebody is on it.
    pub(super) fn far_do(&mut self, d: Do) {
        match d {
            Do::Let(i, yes) => { self.act(if yes { Act::Accept(i) } else { Act::Refuse(i) }); self.house.rooms[i].asks_far = false; if yes { self.tell("เป็นเพื่อนกันแล้ว"); } self.far_on(); }
            Do::Look(i) => { self.act(Act::Shut); self.act(Act::Visit(i)); }
            Do::Hear(i) => { self.act(Act::Shut); self.act(Act::Open(To::One(i))); }
            Do::Enter(g) => { self.act(Act::Shut); self.act(Act::Open(To::Many(g))); }
            Do::Stay(g) => { let id = self.house.groups[g].id.clone(); self.house.groups[g].far = false; self.web.rev += 1; self.asks.push(Ask::Save); self.call(Want::Desk(Letter::Stayed(id.clone())), "PUT", &format!("/api/me/group-asks/{id}"), None); }
            Do::Shun(i) => { self.block(i); self.far_on(); }
            // gone from here at once, and told to the server one after the other: it may be many
            Do::Nobody => { for i in self.far_ones() { let r = &mut self.house.rooms[i]; if r.bond == Bond::Asks { r.bond = Bond::None; r.asks_far = false; self.net.nobody.push_back(i); } } self.web.rev += 1; self.asks.push(Ask::Save); self.far_on(); }
            _ => {}
        }
    }
    fn far_on(&mut self) { if !self.far_any() { self.act(Act::Shut); } else { self.open_desk(Desk::Far); self.mine_from_here(); } }
    /// The way to them, one quiet line: no number, only that somebody is there.
    pub(super) fn far_row(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let r = [x, y, w, 56.0]; self.glow(pen, r, 14.0); pen.flat([x + 10.0, y + 6.0, 44.0, 44.0], c.lift, 22.0, 0, 0.0, None); pen.icon([x + 32.0, y + 28.0], icons::PEOPLE_LINE, 20.0, c.soft, 1.0);
        let who = self.far_ones(); let names: Vec<String> = self.far_groups().into_iter().map(|g| self.title(To::Many(g))).chain(who.iter().map(|i| self.name(*i))).take(3).collect(); self.label(pen, [x + 68.0, y + 9.0, w - 100.0], self.tr(self.far_title()), 15.0, true, c.ink); self.label(pen, [x + 68.0, y + 30.0, w - 100.0], &names.join(", "), 13.0, false, c.soft); if self.far_new() { self.dot(pen, [x + 49.0, y + 11.0], c.paper); } pen.icon([x + w - 18.0, y + 28.0], icons::NEXT, 18.0, c.soft, 1.0);
        self.hot(pen, r, Act::Desk(Do::Open(Desk::Far))); 56.0
    }
    /// Where one would write, in a conversation somebody else ended. Gives back its top.
    pub(super) fn ended_strip(&mut self, pen: &mut Pen, to: To, [x, floor, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut v: Vec<(&'static str, bool, Do)> = vec![]; if self.mine.telling != Some(to) { v.push(("รายงานข้อความ", true, Do::Point(to))); } if matches!(to, To::Many(_)) && self.house.talk(to).iter().any(|m| m.me && !m.note) { v.push(("ลบที่ฉันส่ง", false, Do::Unsay(to))); } v.push(("เอาออก", false, Do::Away(to)));
        let v: Vec<(&'static str, f32, bool, Do)> = v.into_iter().map(|(t, strong, d)| { let t = self.tr(t); (t, self.long(pen, t, 13.0, true) + 26.0, strong, d) }).collect(); let all = v.iter().map(|k| k.1 + 8.0).sum::<f32>(); let t = self.tr("แชทนี้จบแล้ว"); let tw = self.long(pen, t, 14.5, true); let tall = w < all + tw + 56.0; let h = if tall { 96.0 } else { 60.0 }; let y = floor - h;
        pen.flat([x, y, w, h], c.paper, 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], c.line, 0.0, 0, 0.0, None); self.label(pen, [x + 18.0, y + if tall { 14.0 } else { 20.0 }, w - 36.0], t, 14.5, true, c.soft); let (mut bx, by) = if tall { (x + 14.0, y + 46.0) } else { (x + w - all - 10.0, y + 12.0) };
        for (t, bw, strong, d) in v { self.button(pen, [bx, by, bw, 36.0], t, strong, true, Act::Desk(d)); bx += bw + 8.0; } y
    }
    /// While a message is being chosen to tell us about: what to do, and the way out of it.
    pub(super) fn telling_strip(&mut self, pen: &mut Pen, to: To, [x, y, w]: [f32; 3]) -> f32 {
        if self.mine.telling != Some(to) { return 0.0; } let c = self.tone(); let (t, no) = (self.tr("แตะข้อความที่จะรายงาน"), self.tr("ยกเลิก")); let bw = self.long(pen, no, 13.0, true) + 28.0; pen.flat([x, y, w, 50.0], c.paper, 0.0, 0, 0.0, None); pen.flat([x, y + 49.0, w, 1.0], c.line, 0.0, 0, 0.0, None);
        self.label(pen, [x + 18.0, y + 15.0, w - bw - 48.0], t, 14.5, true, c.ink); self.button(pen, [x + w - bw - 14.0, y + 9.0, bw, 32.0], no, false, true, Act::Desk(Do::Point(to))); 50.0
    }
    /// Groups you left, and a friend who asks you to come back. Gives back how high they are.
    pub(super) fn back_rows(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let w = w.min(560.0); let rows: Vec<(String, usize)> = self.net.back.iter().map(|b| { let who = self.house.find(&b.by).map_or(String::new(), |i| self.name(i)); (if b.name.is_empty() { format!("{who} {}", self.tr("ชวนคุณกลับเข้ากลุ่ม")) } else { format!("{who} {} {}", self.tr("ชวนคุณกลับเข้า"), b.name) }, b.many) }).collect(); let (yes, no) = (self.tr("กลับเข้าไป"), self.tr("ไม่กลับ")); let (yw, nw) = (self.long(pen, yes, 13.0, true) + 28.0, self.long(pen, no, 13.0, true) + 28.0); let narrow = w < 460.0; let high = if narrow { 92.0 } else { 58.0 };
        for (k, (t, many)) in rows.iter().enumerate() {
            let at = y + k as f32 * high; let i = self.house.find(&self.net.back[k].by).unwrap_or(0); self.portrait(pen, i, [x, at + 4.0], 42.0, None); let room = w - 56.0 - if narrow { 0.0 } else { yw + nw + 20.0 }; self.label(pen, [x + 54.0, at + 6.0, room], t, 14.5, true, c.ink); let line = format!("{many} {}", self.tr("คน")); self.label(pen, [x + 54.0, at + 27.0, room], &line, 13.0, false, c.soft);
            let (bx, by) = if narrow { (x + 54.0, at + 50.0) } else { (x + w - yw - nw - 8.0, at + 9.0) }; self.button(pen, [bx, by, yw, 32.0], yes, true, true, Act::Desk(Do::Join(k, true))); self.button(pen, [bx + yw + 8.0, by, nw, 32.0], no, false, true, Act::Desk(Do::Join(k, false)));
        }
        if rows.is_empty() { 0.0 } else { rows.len() as f32 * high + 14.0 }
    }
    /// Above a conversation with somebody who wrote out of nowhere: that you do not know each other, and what can be done about it. How high it is.
    pub(super) fn far_strip(&mut self, pen: &mut Pen, to: To, [x, y, w]: [f32; 3]) -> f32 {
        let (t, more): (&'static str, Vec<(&'static str, bool, Do)>) = match to {
            To::One(i) => { let r = &self.house.rooms[i]; if !(r.talks_far && r.far()) { return 0.0; } ("ยังไม่รู้จักกัน ตอบกลับแล้วเขาถึงจะส่งรูป ลิงก์ หรือโทรหาคุณได้", vec![("บล็อก", false, Do::Shun(i)), ("รายงาน", false, Do::Open(Desk::Tell(About::Room(i))))]) }
            To::Under(_) => return 0.0,
            To::Many(g) => { if !self.house.groups[g].far { return 0.0; } ("มีคนพาคุณเข้ากลุ่มนี้ และในนี้มีคนที่คุณยังไม่รู้จัก ไม่มีใครรู้ว่าคุณยังไม่ได้ตอบ", vec![("อยู่ในกลุ่มนี้", true, Do::Stay(g)), ("คนในกลุ่ม", false, Do::Open(Desk::Folk(g))), ("ออก", false, Do::Open(Desk::Sure(Last::Quit(g))))]) }
        };
        let c = self.tone(); let look = Look { size: 13.0, max: w - 36.0, ..Look::default() }; let t = self.tr(t); let th = pen.kit.ty.measure(t, None, look).1; let h = th + 58.0;
        pen.flat([x, y, w, h], c.paper, 0.0, 0, 0.0, None); pen.flat([x, y + h - 1.0, w, 1.0], c.line, 0.0, 0, 0.0, None); pen.text(x + 18.0, y + 10.0, t, None, look, c.soft, 1.0); let mut at = x + 18.0;
        for (t, main, act) in more { let t = self.tr(t); let bw = self.long(pen, t, 13.0, true) + 28.0; self.button(pen, [at, y + th + 18.0, bw, 30.0], t, main, true, Act::Desk(act)); at += bw + 8.0; }
        h
    }
}
