//! What is lifted over everything else, one at a time: a story, a photo and what was said about it, making a new one, the
//! small menus, and the door to your account.
use super::{bar::Slot, tale::Reel, *};

#[derive(Clone, Debug)]
pub(super) enum Over { Story(Reel), Post(String), Make(Make), New, NewChat(Vec<usize>), /// what was said in one conversation, by its words (recall.rs)
    Recall(To), Desk(account::Desk), Peek(u32), /// what somebody has (shelf.rs)
    Shelf(usize, shelf::Shelf), /// your moods (sides.rs)
    Moods, /// both ways into a room with a number (number.rs)
    Number }
pub(super) use super::write::Make;

/// How dark it is behind each of them.
fn dusk(o: &Over) -> f32 { match o { Over::New => 0.0, Over::Story(_) => 0.94, Over::Peek(_) => 0.88, /* (the page behind it is what one chooses) */ Over::Moods => 0.18, _ => 0.55 } }

impl App {
    pub(super) fn lift_up(&mut self, o: Over) { self.put_by(); self.goes_under(&o); if let Over::Shelf(i, shelf::Shelf::Book) = o { self.half_book(i); } self.over = Some(o); self.lift.set(0.0); self.lift.to = 1.0; self.menu = None; self.pick_shut(); self.unmend(); self.live = ""; self.quill.ready = false; self.shelf.open = false; self.toast = None; self.asks.push(Ask::Blur); }
    pub(super) fn raise(&mut self, a: Act) {
        match a {
            Act::HintsAgain => self.hints_again(),
            Act::Quiet(k) => { self.house.quiet = k.min(2); self.asks.push(Ask::Save); }
            Act::Shut if matches!(self.over, Some(Over::Moods)) => { self.mood_named(); self.texts.remove("mood"); self.over = None; self.lift.set(0.0); self.live = ""; self.asks.push(Ask::Blur); }
            Act::Shut if self.web.play.under.is_some() => if let Some(o) = self.web.play.under.take() { self.rolls.remove(&Pane::Over); self.lift_up(o); },
            Act::Shut => { let back = if let Some(Over::Desk(_)) = self.over { self.mine.from.take() } else { None }; if let Some(o) = back { let stood = self.mine.down.take(); if let Over::Post(id) = &*o && !self.wide() { /* (the window became narrow meanwhile: there it is a place, and no sheet) */ let id = id.clone(); self.over = None; self.lift.set(0.0); return self.go_to_post(id); }
                let there = !matches!(*o, Over::Make(_)); self.lift_up(*o); self.rolls.remove(&Pane::Over); if let Some(r) = stood { self.rolls.insert(Pane::Over, r); } if there { self.lift.set(1.0); } return; } self.put_by(); self.over = None; self.shelf.open = false; self.texts.remove("sign"); self.lift.set(0.0); self.live = ""; self.texts.remove("reply"); self.asks.push(Ask::Blur); self.see(); }
            Act::Plus => if matches!(self.over, Some(Over::New)) { self.raise(Act::Shut) } else { self.lift_up(Over::New) },
            /* (whoever has never been here has nothing to sign in with: a name and a birthday are enough to begin) */ Act::Door => self.open_desk(if self.house.been { account::Desk::In } else { account::Desk::Try }),
            Act::SignIn => self.net_sign_in(), Act::SignOut if self.mine.guest => self.desk(account::Do::Open(account::Desk::Out)), Act::SignOut => { self.raise(Act::Shut); self.net_sign_out(); }
            Act::Peek(n) => self.lift_up(Over::Peek(n)),
            Act::NewStory => self.making_of(true), Act::NewPost => self.making_of(false), Act::Afresh => self.from_nothing(),
            Act::Look(k) => if let Some(Over::Make(m)) = &mut self.over { m.look = k as u8; m.photos.clear(); self.asks.push(Ask::Tick); },
            Act::Drop(k) => match &mut self.over { Some(Over::Make(_)) => self.drop_photo(k), Some(o) if !matches!(o, Over::Post(_)) => {} _ => if let Some(to) = self.whom(self.field_now()) && let Some(v) = self.laid.get_mut(&to) && k < v.len() { v.remove(k); if v.is_empty() { self.laid.remove(&to); } self.asks.extend([Ask::Tick, Ask::Save]); } },
            Act::Publish => self.publish(),
            Act::Like(k) => if let Some(p) = self.house.posts.get_mut(k) { p.liked = !p.liked; p.likes = if p.liked { p.likes + 1 } else { p.likes.saturating_sub(1) }; if p.liked { self.pasted = Some((p.id.clone(), self.time)); } let (id, liked) = (p.id.clone(), p.liked); self.asks.extend([Ask::Tick, Ask::Save]); self.net_like(&id, liked); },
            Act::Post(k) => if let Some(id) = self.house.posts.get(k).map(|p| p.id.clone()) { self.go_to_post(id); }, Act::Below(k) => if let Some(id) = self.house.posts.get(k).map(|p| p.id.clone()) { self.go_below(id); }, Act::Before(to) => self.net_older(to), Act::Alone(on) => { self.alone = on; self.live = "note"; self.asks.retain(|a| *a != Ask::Blur); self.asks.push(Ask::Focus); }
            Act::Story(i) => self.begin_ring(i),
            Act::Step(by) => self.step(by), Act::Quick(e) => self.answer_story(chats::QUICK[e].into()),
            Act::Loud => self.loud(),
            Act::Leaf(k) => self.leaf_to(k),
            _ => {}
        }
    }
    /// On a wide window the words can be typed at once; on a phone a keyboard would cover what they are written on.
    pub(super) fn write_in(&mut self, id: &'static str) { if self.wide() { self.write_soon(id); } }

    // ---- painted over everything
    /// What a sheet was opened from, while the sheet is there and that is still to be seen: a story, or a post where that is a sheet itself.
    pub(super) fn under_sheet(&self) -> Option<&Over> {
        let (Some(Over::Desk(_)), Some(o)) = (&self.over, self.mine.from.as_deref()) else { return None };
        match o { Over::Story(r) => self.still_up(r), Over::Post(id) => self.wide() && self.house.posts.iter().any(|p| p.id == *id && self.house.find(&p.by).is_some()), _ => false }.then_some(o)
    }
    /// It stays where it is, under the sheet: it holds still as it was left, nothing in it can be pressed, and it is there again when the sheet is closed.
    pub(super) fn behind_a_sheet(&mut self, pen: &mut Pen) {
        let Some(o) = self.under_sheet().cloned() else { return }; let all = [0.0, 0.0, self.w, self.top + self.h + self.foot]; let kept = [self.hits.len(), self.near.spots.len(), self.near.panes.len(), self.rows.len()];
        // for as long as it is painted it is what lies over everything, and nobody is at it: what the sheet is scrolled to, and what is written in it, are the sheet's
        let sheet = (self.over.replace(o.clone()), self.rolls.remove(&Pane::Over), self.touch.pull.take()); let was = (self.safe, self.keys, self.mouse, self.live, self.lift); if let Some(r) = self.mine.down { self.rolls.insert(Pane::Over, r); }
        (self.safe[0], self.keys, self.mouse, self.live) = (self.roof(), 0.0, [-1.0; 2], "behind"); self.lift.set(1.0); pen.flat(all, [0.02, 0.02, 0.025, dusk(&o)], 0.0, 0, 0.0, None); self.painted(pen, o, all);
        self.mine.down = self.rolls.remove(&Pane::Over); (self.safe, self.keys, self.mouse, self.live, self.lift) = was; (self.over, self.touch.pull) = (sheet.0, sheet.2); if let Some(r) = sheet.1 { self.rolls.insert(Pane::Over, r); }
        self.hits.truncate(kept[0]); self.near.spots.truncate(kept[1]); self.near.panes.truncate(kept[2]); self.rows.truncate(kept[3]); (self.field, self.first) = (None, None);
    }
    pub(super) fn lifted(&mut self, pen: &mut Pen) {
        let Some(o) = self.over.clone() else { return }; let safe = self.safe; self.safe[0] = self.roof(); (self.field, self.first) = (None, None); let t = self.lift.x.clamp(0.0, 1.0); let all = [0.0, 0.0, self.w, self.top + self.h + self.foot];
        pen.flat(all, [0.02, 0.02, 0.025, dusk(&o) * t], 0.0, 0, 0.0, None); self.mark(true, [all[2] / 2.0, all[3] / 2.0], [all[2] / 2.0, all[3] / 2.0], 0.0, Act::Shut);
        self.mark(true, [-50.0, -50.0], [1.0, 1.0], 0.0, Act::Panel); pen.op = t; self.painted(pen, o, all); pen.op = 1.0; self.safe = safe;
    }
    fn painted(&mut self, pen: &mut Pen, o: Over, all: [f32; 4]) {
        match o { Over::Story(r) => { let was = std::mem::replace(&mut self.dark, true); self.story(pen, &r, all); self.dark = was; } Over::Post(id) => self.post_sheet(pen, &id, all), Over::Make(m) => self.making(pen, &m, all), Over::New => self.small_menu(pen), Over::NewChat(v) => self.choosing(pen, &v, all), Over::Recall(to) => self.recall_sheet(pen, to, all), Over::Desk(d) => self.desk_sheet(pen, d, all), Over::Peek(n) => self.peek(pen, n, all), Over::Shelf(i, s) => self.shelf(pen, i, s, all), Over::Moods => self.mood_sheet(pen, all), Over::Number => self.number_sheet(pen, all) }
    }
    /// On a phone, all of the window: what is made there is not a card with the last place looking out around it.
    pub(super) fn whole(&mut self, pen: &mut Pen, all: [f32; 4]) -> [f32; 4] { let c = self.tone(); pen.flat(all, c.paper, 0.0, 0, 0.0, None); self.hot(pen, all, Act::Panel); let y = (self.safe[0] + (1.0 - self.lift.x.min(1.0)) * 24.0).round(); [0.0, y, all[2], all[3] - self.keys.max(self.safe[1] * 0.6) - y] }
    /// A sheet to put something on, in the middle.
    pub(super) fn sheet_of(&mut self, pen: &mut Pen, all: [f32; 4], w: f32, h: f32) -> [f32; 4] {
        let c = self.tone(); let foot = all[3] - self.keys.max(self.safe[1] * 0.6); let top = self.safe[0].max(10.0); let (w, h) = (w.min(all[2] - 20.0), h.min(foot - top - 10.0).round()); let r = [((all[2] - w) / 2.0).round(), ((top + foot - h) / 2.0).max(top).round() + (1.0 - self.lift.x.min(1.0)) * 14.0, w, h];
        self.shade(pen, r, 20.0); pen.flat(r, c.paper, 20.0, 0, 0.0, None); self.hot(pen, r, Act::Panel); r
    }
    pub(super) fn contain(&self, pen: &Pen, p: Pic, [x, y, w, h]: [f32; 4]) -> [f32; 4] { let r = (pen.ratio)(p).max(0.05); let (a, b) = if w / h > r { (h * r, h) } else { (w, w / r) }; [(x + (w - a) / 2.0).round(), (y + (h - b) / 2.0).round(), a.round(), b.round()] }

    /// A knob on a photo.
    pub(super) fn disc(&mut self, pen: &mut Pen, p: [f32; 2], path: &'static str, act: Act) { pen.flat([p[0] - 17.0, p[1] - 17.0, 34.0, 34.0], [0.0, 0.0, 0.0, 0.5], 17.0, 0, 0.0, None); self.knob(pen, p, path, 23.0, WHITE, act); }

    /// What one makes: a story (tale.rs) or a post (writing.rs).
    fn making(&mut self, pen: &mut Pen, m: &Make, all: [f32; 4]) { if m.story { self.tale_sheet(pen, m, all) } else { self.writing(pen, m, all) } }
    /// Takes a photo off again.
    pub(super) fn off(&mut self, pen: &mut Pen, at: [f32; 2], k: usize) { pen.flat([at[0] - 13.0, at[1] - 13.0, 26.0, 26.0], [0.0, 0.0, 0.0, 0.6], 13.0, 0, 0.0, None); pen.icon(at, icons::CLOSE, 16.0, WHITE, 1.0); self.hot(pen, [at[0] - 15.0, at[1] - 15.0, 30.0, 30.0], Act::Drop(k)); }

    /// Something new, under what was pressed for it.
    fn small_menu(&mut self, pen: &mut Pen) {
        let c = self.tone(); let rows = [(icons::NUMBER, "คุยด้วยเลขห้อง", Act::Number(number::Do::Sheet)), (icons::CHAT_LINE, "แชทใหม่", Act::NewChat), (icons::ADD, "ลงสตอรี่", Act::NewStory), (icons::IMAGE, "โพสต์ใหม่", Act::NewPost)]; let (w, h) = (252.0, rows.len() as f32 * 46.0 + 16.0); let x = self.w - w - 44.0f32.min(self.w - w - 8.0); let y = self.top + 6.0 - (1.0 - self.lift.x.min(1.0)) * 8.0;
        self.shade(pen, [x, y, w, h], 16.0); pen.flat([x, y, w, h], c.paper, 16.0, 0, 0.0, None); pen.flat([x, y, w, h], c.line, 16.0, 0, 1.0, None); self.hot(pen, [x, y, w, h], Act::Panel); let mut at = y + 8.0;
        for (path, t, act) in rows { let r = [x + 8.0, at, w - 16.0, 44.0]; self.glow(pen, r, 11.0); pen.icon([x + 30.0, at + 22.0], path, 20.0, c.ink, 1.0); pen.text(x + 54.0, at + 11.5, self.tr(t), None, Look { size: 15.0, ..Look::default() }, c.ink, 1.0); self.hot(pen, r, act); at += 46.0; }
    }

    /// Whom do you want to talk with? One, or several at once.
    fn choosing(&mut self, pen: &mut Pen, picked: &[usize], all: [f32; 4]) {
        // (nobody to choose from: there is nothing to look through, only how the first one comes)
        if self.net.on() && !self.house.rooms.iter().skip(1).any(|r| r.bond == Bond::Friend) { return self.number_sheet(pen, all); } let c = self.tone(); let [x, y, w, h] = self.sheet_of(pen, all, 420.0, 700.0); pen.text(x + 22.0, y + 18.0, self.tr("แชทใหม่"), None, Look { size: 18.0, bold: true, ..Look::default() }, c.ink, 1.0); self.knob(pen, [x + w - 30.0, y + 30.0], icons::CLOSE, 22.0, c.soft, Act::Shut);
        // (somebody who is no friend yet: with a number)
        let up = if h < 380.0 { 0.0 } else { let t = self.tr("คุยด้วยเลขห้อง"); self.desk_on(pen, [x + 8.0, y + 50.0, w - 16.0, 48.0], icons::NUMBER, t, "", Act::Number(number::Do::Sheet), false); 48.0 }; let (y, h) = (y + up, h - up);
        pen.flat([x + 18.0, y + 56.0, w - 36.0, 40.0], c.lift, 20.0, 0, 0.0, None); pen.icon([x + 38.0, y + 76.0], icons::SEARCH, 16.0, c.soft, 1.0); let hint = self.tr("หาเพื่อน"); self.slot(pen, Slot { id: "who", at: [x + 56.0, y + 64.0, w - 100.0, 24.0], hit: [x + 18.0, y + 56.0, w - 36.0, 40.0], hint, size: 14.5, lines: false, secret: false });
        let f = self.text("who").trim().to_lowercase(); let mut who: Vec<usize> = (1..self.house.rooms.len()).filter(|i| { let r = &self.house.rooms[*i]; r.bond == Bond::Friend && (r.name.to_lowercase().contains(&f) || r.handle.to_lowercase().contains(f.trim_start_matches('@'))) }).collect(); who.sort_by_key(|i| -self.said_last(To::One(*i)));
        let r = [x, y + 106.0, w, h - 106.0 - 74.0]; self.hot(pen, r, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, r[1], x + w, r[1] + r[3]]); const ROW: f32 = 67.0; let slid = self.roll(Pane::Over, who.len() as f32 * ROW - r[3]);
        for (n, i) in who.into_iter().enumerate() { let line = self.reason(i); self.plate_of(pen, i, [x + 12.0, r[1] + n as f32 * ROW - slid, w - 24.0, ROW - 5.0], &line, stand::End::Taken(picked.contains(&i)), Act::Choose(i)); }
        pen.clip = clip; let r = [x + 18.0, y + h - 60.0, w - 36.0, 44.0]; let was = pen.op; if picked.is_empty() { pen.op *= 0.35; } let t = if picked.len() > 1 { format!("{} ({})", self.tr("สร้างกลุ่ม"), picked.len() + 1) } else { self.tr("เริ่มคุย").into() }; self.button(pen, r, &t, true, false, Act::Start); pen.op = was; if !picked.is_empty() { self.hot(pen, r, Act::Start); }
    }
}
