//! The first evening. Nobody is here yet, so what there is to look at is you, in every year there is, and what there is to do
//! is to send your page to somebody. Nothing and nobody is made up. One friend, or one person you may like, and they come first.
use super::{era::{ERAS, TRIED}, suit::{Suit, Year}, *};

const WAITS: &str = "คนใหม่เจอห้องคุณได้แล้ว พอมีคนเปิดเหมือนกัน ห้องของเขาจะมาอยู่ตรงนี้";

impl App {
    /// No friends, nobody who wants to be one, nobody you may like.
    #[cfg(test)] pub(super) fn nobody(&self) -> bool { self.strangers().is_empty() && self.friendless() }
    /// Nobody of your own yet, though there may be somebody to meet.
    pub(super) fn friendless(&self) -> bool { !self.house.rooms.iter().skip(1).any(|r| matches!(r.bond, Bond::Friend | Bond::Asks)) }
    /// The years you do not wear: the ones to begin with (dress/quick.rs) before the rest.
    fn other_years(&self) -> Vec<usize> { let now = self.house.rooms[0].era.as_ref().map_or("", |e| e.id.as_str()); let mut v: Vec<usize> = (0..ERAS.len()).filter(|k| ERAS[*k].0 != now).collect(); v.sort_by_key(|k| !super::dress::quick::EASY.iter().any(|e| e.0 == ERAS[*k].0)); v }
    /// Your page in one of them, in a thin frame of its cloth. Pressed, you wear it.
    fn in_year(&mut self, pen: &mut Pen, k: usize, r: [f32; 4]) {
        let s = Year::of(ERAS[k].0).filter(|_| self.house.quiet != 2).map(|year| Suit { who: 0, year, hue: 0.0 });
        match &s { Some(s) => { let q = self.mount(pen, s, r, [5.0; 3], 0.5); self.window_on(pen, TRIED + k, q, 0.0); } None => { self.window_on(pen, TRIED + k, r, 10.0); self.glow(pen, r, 10.0); } }
        self.hot(pen, r, Act::Year(k));
    }
    /// All of them, small, so many beside each other, with what they are called under them. `short`: only the first row, where a card has no room for more. `y` `None`: only how high that is.
    fn each_year(&mut self, pen: &mut Pen, [x, w]: [f32; 2], y: Option<f32>, cols: usize, short: bool) -> f32 {
        let mut v = self.other_years(); if short { v.truncate(cols); } let gap = if short { 8.0 } else { 12.0 }; let tw = ((w + gap) / cols as f32 - gap).floor(); let th = (tw / 1.5).round(); let row = th + if short { 21.0 } else { 34.0 }; let c = self.tone();
        if let Some(y) = y { for (n, k) in v.iter().copied().enumerate() {
            let r = [x + (n % cols) as f32 * (tw + gap), y + (n / cols) as f32 * row, tw, th]; self.in_year(pen, k, r); let look = Look { size: if short { 11.5 } else { 13.0 }, ..Look::default() }; let t = if short { ERAS[k].0 } else { self.tr(ERAS[k].1) }; /* (narrow: the last two of them, as one wrote it) */ let t = if short && pen.kit.ty.measure(t, None, look).0 > tw { format!("’{}", &t[2..]) } else { self.fit(pen, t, look, tw).to_string() }; pen.text(r[0] + if short { tw / 2.0 } else { 0.0 }, r[1] + th + if short { 4.0 } else { 7.0 }, &t, None, Look { side: if short { Side::Centre } else { Side::Left }, ..look }, c.soft, 1.0);
        } }
        v.len().div_ceil(cols) as f32 * row
    }
    /// What the way in is called: for whoever has been here before, and for whoever has not.
    pub(super) fn door_says(&self) -> &'static str { if self.house.been { "เข้าสู่ระบบ" } else { "เริ่มเลย" } }
    /// What brings somebody here whom you do not know: to let yourself be found, for whoever may and has a page to be found by (the server shows no other); after that, and for
    /// everybody else, a name one knows. It says what it does: one who comes alone knows no name to look for.
    pub(super) fn way_to_meet(&self) -> (&'static str, Act) {
        let (via, found) = self.mine.may_find(); let own = self.house.rooms[0].era.as_ref().is_some_and(|e| !e.id.is_empty() && !e.starter);
        if self.net.on() && own && found == Some(false) && via != Some(false) { ("ให้คนใหม่เจอ", Act::Desk(account::Do::Open(account::Desk::Open))) } else { ("หาด้วยชื่อ", Act::Seek) }
    }
    /// You let yourself be found, and nobody else has yet.
    pub(super) fn waits_to_meet(&self) -> bool { self.net.on() && self.mine.may_find().1 == Some(true) && self.strangers().is_empty() }
    /// The two things there are to do: send your page to somebody, and make it more yours.
    pub(super) fn send_or_dress(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4], send: bool) {
        let half = (w - 10.0) / 2.0; let on = self.net.on(); let (t, act) = if on { ("ส่งห้องของคุณ", Act::Desk(account::Do::Pass(0))) } else { (self.door_says(), Act::Door) }; self.button(pen, [x, y, half, h], self.tr(t), true, true, act);
        let (t, act) = if send { self.way_to_meet() } else { (self.to_dress(), Act::Dress) }; self.button(pen, [x + half + 10.0, y, half, h], self.tr(t), false, true, act);
    }

    // ---- at home: your page as large as a photo, and what lies under it
    /// How high that is, for something so wide.
    pub(super) fn yours_tall(&mut self, pen: &mut Pen, w: f32) -> f32 { 14.0 + 27.0 + 20.0 + 14.0 + 42.0 + 32.0 + 32.0 + self.doors_here(pen, [0.0, w], None, 2) + self.each_year(pen, [0.0, w], None, self.beside_each_other(w), false) }
    fn beside_each_other(&self, w: f32) -> usize { if self.other_years().len() > 4 && w >= hang::LARGE { 3 } else { 2 } }
    pub(super) fn yours(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) {
        let c = self.tone(); let mut at = y + 14.0; self.label(pen, [x, at, w], self.tr("ห้องนี้ของคุณ"), 17.0, true, c.ink); at += 27.0; self.label(pen, [x, at, w], self.tr(if self.mine.posts == Some(true) { "ใครมีลิงก์ก็เปิดได้ โพสต์เห็นเฉพาะเพื่อน" } else { "ใครแวะมาก็เห็นแบบนี้" }), 14.0, false, c.soft); at += 34.0;
        self.send_or_dress(pen, [x, at, w.min(420.0), 42.0], false); at += 74.0; at += self.doors_here(pen, [x, w], Some(at), 2); self.label(pen, [x, at, w], self.tr("คุณในแต่ละปี"), 17.0, true, c.ink); self.each_year(pen, [x, w], Some(at + 32.0), self.beside_each_other(w), false);
        // something moves: your own page, or, once that has gone past, the year in front of you
        let m = [self.w / 2.0, self.top + self.h / 2.0]; let far = |r: &[f32; 4]| (r[0] + r[2] / 2.0 - m[0]).hypot(r[1] + r[3] / 2.0 - m[1]); self.near.main = self.near.panes.iter().filter(|p| p.1[3] > 40.0).min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))).map(|p| p.0);
    }

    // ---- going past pages: there is one, and it is yours
    /// What lies over it. Gives back how high it is.
    pub(super) fn only_you(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let wide = self.wide(); let pad = if wide { 24.0 } else { 18.0 }; let (l, inner) = (x + pad, w - pad * 2.0); let mut at = y + if wide { 24.0 } else { 16.0 };
        self.label(pen, [l, at, inner], self.tr("ตอนนี้มีแค่คุณ"), if wide { 20.0 } else { 17.0 }, true, c.ink); at += if wide { 30.0 } else { 25.0 }; at += pen.text(l, at, self.tr(if self.waits_to_meet() { WAITS } else { "ส่งห้องของคุณให้ใครสักคน พอเป็นเพื่อนกันแล้ว ปัดครั้งหน้าจะเจอห้องของเขา" }), None, Look { size: 13.5, max: inner, lead: 1.42, ..Look::default() }, c.soft, 1.0)[1];
        if wide { self.send_or_dress(pen, [l, at + 16.0, inner, 40.0], true); at += 56.0; }
        // (where somebody is comes before your page in other years)
        if self.h > 520.0 && !self.open_doors(1).0.is_empty() { at += 20.0; at += self.doors_here(pen, [l, inner], Some(at), 1) - 16.0; } else if self.h > if wide { 540.0 } else { 420.0 } { at += if wide { 22.0 } else { 14.0 }; if wide { self.label(pen, [l, at, inner], self.tr("คุณในแต่ละปี"), 13.5, true, c.soft); at += 25.0; } let n = self.other_years().len().min(((inner + 8.0) / 46.0) as usize); at += self.each_year(pen, [l, inner], Some(at), if wide { 3 } else { n }, !wide); }
        if wide { return at + 10.0 - y; } self.send_or_dress(pen, [l, at + 12.0, inner, 40.0], true); at + 12.0 + 40.0 + 16.0 - y
    }

    // ---- among your friends: the places are there, and you are in all of them
    pub(super) fn first_friends(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let wide = self.wide(); let from = y; let mut y = y; pen.text(x, y, self.tr("ชวนคนแรกมาอยู่ตรงนี้"), None, Look { size: 22.0, bold: true, max: w, ..Look::default() }, c.ink, 1.0); y += 36.0;
        y += pen.text(x, y, self.tr(if self.waits_to_meet() { WAITS } else { "ส่งห้องของคุณให้ใครสักคน พอเป็นเพื่อนกันแล้ว ห้องของเขาจะมาอยู่ที่นี่" }), None, Look { size: 14.5, max: w.min(620.0), lead: 1.45, ..Look::default() }, c.soft, 1.0)[1] + 16.0; self.send_or_dress(pen, [x, y, w.min(350.0), 42.0], true); y += 42.0; let (_, mh) = self.called_here(pen, [x, y + 12.0], true); if mh > 0.0 { y += mh + 12.0; } y += if wide { 40.0 } else { 32.0 }; y += self.doors_here(pen, [x, w.min(620.0)], Some(y), 2);
        pen.text(x, y, self.tr("คุณในแต่ละปี"), None, Look { size: 18.0, bold: true, ..Look::default() }, c.ink, 1.0); y += 40.0;
        // the first place is your page as it is, and the others stand like it
        let (cols, cw, gap) = self.columns(w); let row = self.cards(pen, &[0], [x, y, w]); let years = self.other_years();
        for (n, k) in years.iter().copied().enumerate() {
            let n = n + 1; let (cx, cy) = (x + (n % cols) as f32 * (cw + gap), y + (n / cols) as f32 * row); if cy > pen.clip[3] || cy + row < pen.clip[1] { continue; } let t = self.tr(ERAS[k].1); self.window_card(pen, TRIED + k, [cx, cy, cw], [t, ""], stand::End::Word("ใช้", false, Act::Year(k)), Act::Year(k));
        }
        self.near.main = Some(0); y + (years.len() + 1).div_ceil(cols) as f32 * row - from
    }

    // ---- one thing that is asked at the foot of a page, for as long as nobody has answered
    /// Your page is from the app before this one and in no year: that you can put one on is said once on this machine, and nothing changes until you do.
    fn offers(&self) -> bool { self.place == Place::Page(0) && self.net.on() && self.net.homed != 0 && !self.house.offered && !self.several() && !self.dressing() && self.house.rooms[0].era.as_ref().is_none_or(|e| e.id.is_empty()) }
    /// You came by a link to what this page looks like. (In a wide window the button for it is in the bar.)
    fn looks_at(&self) -> Option<usize> { let Some((kept::Way::Look, Some(i))) = self.kept.way else { return None }; (i != 0 && self.place == Place::Page(i) && !self.wide() && self.worn(i).is_some()).then_some(i) }
    pub(super) fn strip_on(&self) -> bool { self.offers() || self.looks_at().is_some() }
    pub(super) fn later(&mut self) { self.asks.push(Ask::Tick); if self.kept.way.take().is_none() && self.offers() { self.house.offered = true; self.asks.push(Ask::Save); self.tell("เปลี่ยนใจเมื่อไหร่ก็กดแต่งห้อง"); } }
    pub(super) fn foot_strip(&mut self, pen: &mut Pen) {
        let (t, line, yes, act) = if let Some(i) = self.looks_at() { ("ชอบหน้าตาห้องนี้ไหม", "ใส่ให้ห้องคุณได้เลย คำกับรูปของคุณยังอยู่", "ใช้หน้าตานี้", Act::Wear(i)) }
            else { if matches!(self.kept.way, Some((kept::Way::Look, Some(i))) if self.place != Place::Page(i)) { self.kept.way = None; } if !self.offers() { return; } ("ลองใส่ปีให้ห้องคุณไหม", if self.house.rooms[0].older { "แบบเดิมยังอยู่ กลับมาใช้เมื่อไหร่ก็ได้" } else { "คำกับรูปของคุณยังอยู่" }, "เลือกปี", Act::Dress) };
        let c = self.tone(); let was = pen.op; pen.op *= (1.0 - self.cover.x.clamp(0.0, 1.0)) * self.strip.x.clamp(0.0, 1.0); if pen.op < 0.01 { pen.op = was; return; } let touch = self.cover.x < 0.5; let w = (self.w - 24.0).min(400.0); let look = Look { size: 14.0, lead: 1.4, max: w - 36.0, ..Look::default() }; let line = self.tr(line); let lh = pen.kit.ty.measure(line, None, look).1.ceil();
        let h = 16.0 + 24.0 + lh + 14.0 + 42.0 + 16.0; let x = ((self.w - w) / 2.0).round(); let y = (self.floor() - h - 14.0 + (1.0 - self.strip.x) * 24.0).round(); self.strip_high = h + 14.0; // (what is on the page ends above it: clear.rs)
        let r = [x, y, w, h];
        self.shade(pen, r, 22.0); pen.flat(r, c.paper, 22.0, 0, 0.0, None); pen.flat(r, c.line, 22.0, 0, 1.0, None); self.mark(touch, [x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0], 0.0, Act::Panel);
        self.label(pen, [x + 18.0, y + 15.0, w - 36.0], self.tr(t), 16.0, true, c.ink); pen.text(x + 18.0, y + 40.0, line, None, look, c.soft, 1.0); let half = (w - 36.0 - 10.0) / 2.0; let by = y + h - 58.0;
        self.button(pen, [x + 18.0, by, half, 42.0], self.tr(yes), true, touch, act); self.button(pen, [x + 28.0 + half, by, half, 42.0], self.tr("ไว้ก่อน"), false, touch, Act::Later); pen.op = was;
    }
}
