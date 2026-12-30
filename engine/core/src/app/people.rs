//! Friends: who asked, whom you may like, everybody you have, and where you look for somebody else.
use super::{era::ERAS, *};

/// How wide the piece of somebody you do not know is on a phone: more than two of them are seen. And how wide any of them is to its height.
const SMALL: f32 = 164.0;
/// On a phone, how high the plate of whoever asks is, with what is between two.
const PLATE: f32 = 78.0;
pub(super) const SHAPE: f32 = 1.42;

impl App {
    /// People you do not know, with a reason to be shown them.
    pub(super) fn strangers(&self) -> Vec<usize> { (1..self.house.rooms.len()).filter(|i| { let r = &self.house.rooms[*i]; matches!(r.bond, Bond::None | Bond::Asked) && !r.why.is_empty() && !self.rests(*i) }).collect() }
    /// Whoever is being looked for. Without a name: everybody you have, whoever you talked with last first.
    pub(super) fn found(&self) -> Vec<usize> {
        let f = self.text("find").trim().trim_start_matches('@').to_lowercase(); let r = &self.house.rooms;
        let mut v: Vec<usize> = (0..r.len()).filter(|i| if f.is_empty() { *i == 0 || r[*i].bond == Bond::Friend } else { !r[*i].crew && r[*i].bond != Bond::Blocked && (r[*i].name.to_lowercase().contains(&f) || r[*i].handle.to_lowercase().contains(&f)) }).collect();
        v.sort_by_key(|i| if *i == 0 { (if f.is_empty() { 0 } else { 3 }, 0) } else { (if r[*i].bond == Bond::Friend { 1 } else { 2 }, -r[*i].talk.last().map_or(0, |m| m.when)) }); v
    }
    /// How you stand, as the one thing you would do about it.
    /// What "yes" does. Somebody none of your friends knows, as far as can be seen from here, is looked at first: what a friend can see and do is said there.
    pub(super) fn yes(&self, i: usize) -> Act {
        let r = &self.house.rooms[i]; let shared = [swipe::WHY[0], swipe::WHY[1], swipe::WHY[3]].iter().any(|w| { let (a, b) = w.split_once("{}").unwrap_or((w, "")); !r.why.is_empty() && r.why.starts_with(a) && r.why.ends_with(b) }) || self.house.groups.iter().any(|g| !g.out && g.who.contains(&r.id));
        if self.net.on() && !shared { Act::Desk(account::Do::Open(account::Desk::Let(i))) } else { Act::Accept(i) }
    }
    pub(super) fn bonding(&self, i: usize) -> (&'static str, bool, Act) { match self.house.rooms[i].bond { Bond::Friend => ("ทัก", true, Act::Pop(To::One(i))), Bond::None => ("เพิ่มเพื่อน", true, Act::Add(i)), Bond::Asked => ("ส่งคำขอแล้ว", false, Act::Refuse(i)), Bond::Asks => ("รับเป็นเพื่อน", true, self.yes(i)), Bond::Blocked => ("เลิกบล็อก", false, Act::Desk(account::Do::Unblock(i))) } }
    pub(super) fn befriend(&mut self, a: Act) {
        let (i, bond) = match a { Act::Add(i) => (i, Bond::Asked), Act::Accept(i) => (i, Bond::Friend), Act::Refuse(i) => (i, Bond::None), _ => return };
        let was = std::mem::replace(&mut self.house.rooms[i].bond, bond); if was == Bond::Asks && bond == Bond::None { self.house.rooms[i].why.clear(); } self.web.rev += 1; self.asks.extend([Ask::Tick, Ask::Save]); self.net_bond(i, was);
        // (the samples are there to try, but nobody is told that they were asked)
        if let Act::Add(_) = a && !self.net.on() { self.tell("นี่คือตัวอย่าง ไม่มีใครได้รับคำขอ"); } if was == Bond::Asked && bond == Bond::None { self.tell("ถอนคำขอแล้ว"); }
    }
    pub(super) fn seek(&mut self) { self.rolls.remove(&Pane::People); self.net_seek(); self.recall_typed(false); }

    pub(super) fn people(&mut self, pen: &mut Pen) {
        let (w, h, top, c, wide) = (self.w, self.h, self.top, self.tone(), self.wide()); self.hot(pen, [0.0, top, w, h], Act::Pane(Pane::People)); let slid = self.rolled(Pane::People); let (x, room) = self.measure();
        let mut y = (top + if wide { 24.0 } else { 6.0 } - slid).round(); if !wide { self.seeker(pen, [x, y + 17.0, room]); y += 48.0; } let looking = !self.text("find").trim().is_empty(); let title = |pen: &mut Pen, x: f32, y: f32, t: &str, n: usize| { let tw = pen.text(x, y, t, None, Look { size: 18.0, bold: true, ..Look::default() }, c.ink, 1.0)[0]; if n > 0 { pen.text(x + tw + 9.0, y, &n.to_string(), None, Look { size: 18.0, ..Look::default() }, c.soft, 1.0); } };
        if !looking {
            if !self.net.on() { y += self.sample_note(pen, [x, y, room.min(520.0)], false) + 18.0; }
            y += self.back_rows(pen, [x, y, room]);
            let of = |b: Bond| (1..self.house.rooms.len()).filter(|i| { let r = &self.house.rooms[*i]; r.bond == b && (b == Bond::Asks || r.why.is_empty()) && !(b == Bond::Asks && r.asks_far) }).collect::<Vec<usize>>(); let (asks, asked, maybe) = (of(Bond::Asks), of(Bond::Asked), self.strangers()); let (cols, cw, gap) = self.columns(room);
            if !wide { y += self.callers(pen, [&asks, &asked, &maybe], [x, y, room]); } else {
            // side by side when there is room, so that your friends are not pushed off the window by people who are not
            let all = [(Bond::Asks, &asks, "อยากเป็นเพื่อนกับคุณ"), (Bond::Asked, &asked, "รอเขารับเป็นเพื่อน"), (Bond::None, &maybe, "น่าจะถูกใจ")]; let beside = all.iter().map(|a| a.1.len()).sum::<usize>() <= cols; let (mut dx, mut foot) = (0.0, y);
            for (how, who, t) in all { if who.is_empty() { continue; } title(pen, x + dx, y, self.tr(t), if how == Bond::Asks { who.len() } else { 0 }); let end = y + 38.0 + self.cards(pen, who, [x + dx, y + 38.0, room]) - gap + 30.0; foot = foot.max(end); if beside { dx += who.len() as f32 * (cw + gap); } else { y = foot; } }
            y = foot; } if self.far_any() { y += self.far_row(pen, [x - 8.0, y - 8.0, room.min(520.0) + 16.0]) + 18.0; }
            /* (somebody to meet over it or not: while none of them is a friend, how the first one comes stands here) */ if self.friendless() { y += self.first_friends(pen, [x, y, room]); self.roll(Pane::People, y + slid - top - h + 10.0); return; }
        }
        let all = self.found(); let none = if looking { self.sought().iter().all(Vec::is_empty) && self.recall_none() } else { all.is_empty() }; if !looking { title(pen, x, y, self.tr("เพื่อน"), all.len().saturating_sub(1)); y += 40.0; }
        if none { pen.text(w / 2.0, top + h * 0.36, self.tr(if self.recalls(false) { "ไม่เจอคนหรือข้อความนี้" } else { "ไม่เจอใครชื่อนี้" }), None, Look { size: 16.0, side: Side::Centre, ..Look::default() }, c.soft, 1.0); }
        y += if looking { self.sought_list(pen, [x, y, room]) } else { self.cards(pen, &all, [x, y, room]) };
        // whoever did not switch it on is found by their whole name only, and nothing says that they are there
        if looking && self.net.on() { let t = self.tr("ไม่เจอคนที่หา? พิมพ์ชื่อผู้ใช้ให้ครบ"); let at = if none { top + h * 0.36 + 32.0 } else { y + 10.0 }; pen.text(w / 2.0, at, t, None, Look { size: 13.5, side: Side::Centre, max: w - 48.0, ..Look::default() }, c.soft, 1.0); y += 40.0; let (mw, _) = self.called_here(pen, [0.0, at + 30.0], false); self.called_here(pen, [(w - mw) / 2.0, at + 30.0], true); y += 44.0; }
        self.roll(Pane::People, y + slid - top - h + 10.0);
    }
    /// What you are called here, for whoever wants to find you: pressed, it is copied. (width, height)
    pub(super) fn called_here(&mut self, pen: &mut Pen, [x, y]: [f32; 2], live: bool) -> (f32, f32) {
        let me = &self.house.rooms[0].handle; if me.is_empty() || !self.net.on() { return (0.0, 0.0); } let c = self.tone(); let (t, me) = (self.tr("คุณคือ"), format!("@{me}")); let (a, b) = (self.long(pen, t, 13.5, false), self.long(pen, &me, 13.5, true)); let r = [x, y, a + b + 6.0 + 28.0, 34.0]; if !live { return (r[2], r[3]); }
        pen.flat(r, c.lift, 17.0, 0, 0.0, None); self.glow(pen, r, 17.0); self.label(pen, [x + 14.0, y + 8.0, a + 4.0], t, 13.5, false, c.soft); self.label(pen, [x + 20.0 + a, y + 8.0, b + 4.0], &me, 13.5, true, c.ink); self.hot(pen, r, Act::Desk(super::account::Do::Handle)); (r[2], r[3])
    }
    /// How many people fit beside each other, how wide each is, and what is between them.
    pub(super) fn columns(&self, w: f32) -> (usize, f32, f32) { let (least, gap) = if self.wide() { (250.0, 22.0) } else { (150.0, 12.0) }; let cols = ((w + gap) / (least + gap)).floor().max(2.0); (cols as usize, ((w + gap) / cols - gap).floor(), gap) }
    /// The same on a phone, where every one of them is worth no more than a line: who asks on a plate like those of your chats, answered where it lies;
    /// whom you asked, small; whom you may like, going past sideways with their page. Gives back how high it is.
    fn callers(&mut self, pen: &mut Pen, [asks, asked, maybe]: [&[usize]; 3], [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let title = |a: &App, pen: &mut Pen, at: f32, t: &'static str| { pen.text(x, at, a.tr(t), None, Look { size: 16.0, bold: true, ..Look::default() }, c.ink, 1.0); at + 32.0 };
        if !asks.is_empty() { at = title(self, pen, at, "อยากเป็นเพื่อนกับคุณ"); for &i in asks { let line = self.reason(i); self.plate_of(pen, i, [x - 6.0, at, w + 12.0, PLATE - 7.0], &line, self.to_do(i, false), Act::Card(i)); at += PLATE; } at += 12.0; }
        if !asked.is_empty() {
            at = title(self, pen, at, "รอเขารับเป็นเพื่อน"); let (f, step) = (50.0, 72.0); self.hot(pen, [0.0, at, self.w, f + 24.0], Act::Pane(Pane::Meet(Bond::Asked))); let slid = self.roll(Pane::Meet(Bond::Asked), asked.len() as f32 * step - w);
            for (n, &i) in asked.iter().enumerate() { let fx = x - slid + n as f32 * step + (step - f) / 2.0 - 8.0; if fx > self.w || fx + step < 0.0 { continue; } self.worn_face(pen, i, [fx, at], f, Some(c.paper)); let look = Look { size: 12.0, side: Side::Centre, ..Look::default() }; let t = self.name(i); let t = self.fit(pen, &t, look, step - 6.0); pen.text(fx + f / 2.0, at + f + 6.0, &t, None, look, c.soft, 1.0); self.hot(pen, [fx - 11.0, at, step, f + 22.0], Act::Card(i));
                // (it can be taken back)
                let m = [fx + f - 3.0, at + 5.0]; pen.flat([m[0] - 11.0, m[1] - 11.0, 22.0, 22.0], c.paper, 11.0, 0, 0.0, None); pen.icon(m, icons::CLOSE, 14.0, c.ink, 1.0); self.hot(pen, [m[0] - 15.0, m[1] - 15.0, 30.0, 30.0], Act::Refuse(i)); }
            at += f + 42.0;
        }
        if !maybe.is_empty() {
            at = title(self, pen, at, "น่าจะถูกใจ"); let gap = 12.0; let h = Self::card_high(SMALL); self.hot(pen, [0.0, at, self.w, h], Act::Pane(Pane::Meet(Bond::None))); let slid = self.roll(Pane::Meet(Bond::None), maybe.len() as f32 * (SMALL + gap) - gap - w);
            for (n, &i) in maybe.iter().enumerate() { let cx = x - slid + n as f32 * (SMALL + gap); if cx > self.w || cx + SMALL < 0.0 { continue; } let line = self.standing(i); self.page_card(pen, i, [cx, at, SMALL], &line, self.to_do(i, false)); }
            at += h + 20.0;
        }
        at - y
    }
    /// Their name on the server, and how they want to be spoken of.
    pub(super) fn known_by(&self, i: usize) -> String { let r = &self.house.rooms[i]; if r.pronouns.is_empty() { format!("@{}", r.handle) } else { format!("@{}, {}", r.handle, r.pronouns) } }
    /// What stands under somebody: what they are up to or why you are shown them, and once you asked them, that you did.
    pub(super) fn standing(&self, i: usize) -> String { if self.house.rooms[i].bond == Bond::Asked { self.tr("ส่งคำขอแล้ว").into() } else { self.reason(i) } }
    /// Your friends, or whoever was looked for: each one's page, and under it what they are up to. Looked for on a phone, they are a list.
    pub(super) fn cards(&mut self, pen: &mut Pen, who: &[usize], [x, y, w]: [f32; 3]) -> f32 {
        let line = |a: &App, i: usize| if i == 0 { a.house.rooms[0].era.as_ref().and_then(|e| ERAS.iter().find(|k| k.0 == e.id)).map_or(a.tr("ห้องเดิม"), |k| a.tr(k.1)).to_string() } else { a.standing(i) }; let wide = self.wide();
        if !wide && !self.text("find").trim().is_empty() { for (n, &i) in who.iter().enumerate() { let line = if i == 0 { self.tr("ห้องของคุณ").to_string() } else { self.standing(i) }; let r = [x - 6.0, y + n as f32 * PLATE, w + 12.0, PLATE - 7.0]; self.sought_lies(i, r); self.plate_of(pen, i, r, &line, self.to_do(i, false), Act::Card(i)); } return who.len() as f32 * PLATE; }
        let (cols, cw, gap) = self.columns(w); let row = Self::card_high(cw) + if wide { gap } else { 14.0 };
        for (n, &i) in who.iter().enumerate() { let line = line(self, i); let at = [x + (n % cols) as f32 * (cw + gap), y + (n / cols) as f32 * row]; self.sought_lies(i, [at[0], at[1], cw, Self::card_high(cw) - 6.0]); self.page_card(pen, i, [at[0], at[1], cw], &line, self.to_do(i, wide)); }
        who.len().div_ceil(cols) as f32 * row
    }
}
