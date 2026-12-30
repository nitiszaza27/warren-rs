//! Settings: a list of subjects, and each has a page of its own. On a wide window the list stays beside the subject, on a phone the
//! subject lies on the list and goes back to it. What a subject holds is written once (`subject`): for its page, and for the
//! sheet that lies over something half made (`Desk::Set`). All of it is the app's own, whoever is signed in: rows on cards, a card for
//! what belongs together. Of you there is your own plate, on top.
use super::{account::{Desk, Do, Last, FOUND, VIA}, bar::solid, net::Want, stand::{End, Stands}, *};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Set { List, Account, Logins, Write, Seen, Bell, Blocked, Screen, Style, Keys, Card, Ais, Warren }
impl Set {
    pub(super) fn title(self) -> &'static str { match self { Set::List => "ตั้งค่า", Set::Account => "บัญชี", Set::Logins => "เครื่องที่เข้าระบบไว้", Set::Bell => "การแจ้งเตือน", Set::Screen => "ภาษาและหน้าจอ", Set::Write => "ใครเขียนถึงคุณได้", Set::Seen => "ใครเห็นคุณ", Set::Blocked => "คนที่พักหรือบล็อกไว้", Set::Style => "สไตล์ของคนอื่น", Set::Keys => "ปุ่มเมนูของคุณ", Set::Card => "บัตรสมาชิก", Set::Ais => "AI ที่แต่งห้องให้คุณ", Set::Warren => "เกี่ยวกับ Warren" } }
    /// As it stands in an address.
    pub(super) const NAMES: [(Set, &'static str); 12] = [(Set::Account, "account"), (Set::Logins, "devices"), (Set::Bell, "notifications"), (Set::Screen, "display"), (Set::Write, "write"), (Set::Seen, "seen"), (Set::Blocked, "blocked"), (Set::Style, "style"), (Set::Keys, "keys"), (Set::Card, "card"), (Set::Ais, "ai"), (Set::Warren, "about")];
}
const LOUD: [&str; 3] = ["เต็มที่", "เบาลง", "ปิด"];
/// How high a row is on a page: a finger has to find it.
const ROW: f32 = 50.0;

/// A line of a card: a sign, words, what it is now, what it does, and whether that cannot be taken back.
pub(super) type ToPress = (&'static str, String, String, Act, bool);
impl App {
    /// To a subject. Beside the list it is only another one that is shown, not a step further.
    pub(super) fn set(&mut self, s: Set) {
        if let Place::Settings(_) = self.place && self.wide() { self.place = Place::Settings(s); self.under = self.place; self.rolls.remove(&Pane::Settings); self.set_needs(s); self.asks.push(Ask::Tick); return; }
        // (back from one of them the list lies as it was left)
        let lay = self.rolls.remove(&Pane::Settings); if self.place == Place::Settings(Set::List) { self.mine.list = lay; } self.show(Place::Settings(s));
    }
    /// What has to be known before it can be shown.
    pub(super) fn set_needs(&mut self, s: Set) { if !self.net.on() { return; } self.mine.unread = None; if !self.mine.knows() { self.call(Want::Desk(account::Letter::Mine), "GET", "/api/me", None); } if s == Set::Ais { self.ask_ais(); } if s == Set::Logins { self.ask_logins(); } }
    fn blocked(&self) -> Vec<usize> { (1..self.house.rooms.len()).filter(|i| self.house.rooms[*i].bond == Bond::Blocked).collect() }
    /// What there is to set, and how it is now. (Not for who sees you: a page opens for whoever has its address, so "friends" would promise too much)
    fn subjects(&self) -> Vec<(Set, &'static str, String)> {
        let on = self.net.on(); let k = self.blocked().len() + self.resting().len(); let mut v = vec![]; let who = |all: &[Option<bool>]| { let v: Vec<bool> = all.iter().flatten().copied().collect(); if !self.mine.knows() || v.is_empty() { "" } else if v.iter().all(|f| *f) { "แค่เพื่อน" } else if v.iter().any(|f| *f) { "บางส่วน" } else { "ทุกคน" } };
        if on { v.push((Set::Account, icons::KEY, String::new())); v.push((Set::Logins, icons::LOCK, String::new())); if self.mine.yours.can_hush() || !self.mine.knows() { v.push((Set::Bell, icons::BELL_LINE, String::new())); } v.push((Set::Write, icons::PENCIL, self.tr(who(&self.mine.may_write())).into())); let how = self.mine.yours.stands(); v.push((Set::Seen, icons::EYE, if how == 0 { String::new() } else { self.tr(yours::STANDS[how].1).into() })); }
        if on || k > 0 { v.push((Set::Blocked, icons::BAN, if k > 0 { k.to_string() } else { String::new() })); } v.push((Set::Screen, icons::WORLD, /* (whoever looks for the size of letters finds the word) */ self.tr(["ตัวหนังสือปกติ", "ตัวหนังสือใหญ่", "ตัวหนังสือใหญ่มาก"][self.house.manner.large.min(2) as usize]).into())); v.push((Set::Style, icons::STICKER, self.tr(LOUD[self.house.quiet.min(2) as usize]).into())); if on { v.push((Set::Card, icons::CARD, self.member_now())); v.push((Set::Ais, icons::AI, String::new())); } v.push((Set::Warren, icons::INFO, String::new())); v
    }

    // ---- painted
    pub(super) fn settings(&mut self, pen: &mut Pen, s: Set) {
        let (w, full, wide, c) = (self.w, self.full, self.wide(), self.tone()); let top = if wide { self.top } else { self.top + post::HEAD }; let whole = [0.0, if wide { top } else { 0.0 }, w, full - if wide { top } else { 0.0 }];
        self.hot(pen, whole, Act::Pane(Pane::Settings)); let slid = self.rolled(Pane::Settings);
        let foot = if wide {
            let room = (w - 48.0).min(900.0); let lw = (room * 0.4).min(330.0).round(); let gap = 34.0; let x = ((w - room) / 2.0).round(); let y = top - slid + 26.0; let title = self.tr(Set::List.title()); self.label(pen, [x + 4.0, y, lw], title, 28.0, true, c.ink);
            let s = if s == Set::List { self.subjects()[0].0 } else { s }; let a = self.set_list(pen, Some(s), [x, y + 56.0, lw]); let l = x + lw + gap; let t = self.tr(s.title()); self.label(pen, [l + 4.0, y + 9.0, room - lw - gap], t, 19.0, true, c.ink); let b = self.subject(pen, s, [l, y + 56.0, room - lw - gap]); a.max(b)
        } else { let at = [14.0, top - slid + 14.0, w - 28.0]; if s == Set::List { self.set_list(pen, None, at) } else { self.subject(pen, s, at) } };
        self.roll(Pane::Settings, foot + slid + 24.0 + if wide { 0.0 } else { self.safe[1] } - full); if !wide { let t = self.tr(s.title()); self.head_line(pen, None, t, "", None); }
        // (one chooses among all emoji beside the keys they go on, which stay in sight over it)
        if s == Set::Keys && let Some(k @ pick::For::Key(_)) = self.pick.of { let foot = self.floor(); let (x, room) = if wide { let room = (w - 48.0).min(900.0); (((w - room) / 2.0).round(), room) } else { (0.0, w) }; self.pick_over(pen, k, [x, room], foot, top + if wide { 180.0 } else { 116.0 }); }
    }
    /// What belongs together, on one card as high as that is. Gives back where the next one begins.
    pub(super) fn on_a_card(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], f: &mut dyn FnMut(&mut App, &mut Pen, [f32; 3]) -> f32) -> f32 {
        let at = [x + 2.0, y + 2.0, w - 4.0]; let end = self.rehearse(pen, |a, pen| f(a, pen, at)) + 2.0; if end - y < 8.0 { return y; } pen.flat([x, y, w, end - y], self.tone().lift, 16.0, 0, 0.0, None); f(self, pen, at); end + 12.0
    }
    /// What a page is waiting for: a moment, or why it did not come and the way to ask again. Gives back how high that is.
    pub(super) fn not_yet(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], why: Option<&'static str>, again: Act) -> f32 {
        let c = self.tone(); let mid = x + w / 2.0; let t = self.tr(why.unwrap_or("รอแป๊บนึง...")); let h = pen.text(mid, y + 30.0, t, None, Look { size: 14.5, lead: 1.42, side: Side::Centre, max: w.min(360.0) - 24.0, ..Look::default() }, c.soft, 1.0)[1]; if why.is_none() { return h + 60.0; }
        let t = self.tr("ลองอีกครั้ง"); let bw = self.long(pen, t, 14.5, true) + 44.0; self.button(pen, [mid - bw / 2.0, y + 30.0 + h + 14.0, bw, 44.0], t, false, true, again); h + 104.0
    }
    /// Lines to press, on one card: a sign, words, what it is now, what it does, and whether it cannot be taken back. `further`: there is more behind each.
    pub(super) fn rows(&mut self, pen: &mut Pen, at: [f32; 3], v: &[ToPress], further: bool) -> f32 {
        self.on_a_card(pen, at, &mut |a, pen, [l, y, w]| { let mut at = y; for (n, (icon, t, now, act, red)) in v.iter().enumerate() {
            if n > 0 { a.between(pen, l, at, w); } if further { a.desk_on(pen, [l, at, w, ROW], icon, t, now, act.clone(), *red); } else { a.desk_row(pen, [l, at + 2.0, w], icon, t, now, act.clone(), *red); } at += ROW;
        } at })
    }
    /// Switches that belong together.
    pub(super) fn switches(&mut self, pen: &mut Pen, at: [f32; 3], v: &[(&'static str, &'static str, bool, Act)]) -> f32 {
        self.on_a_card(pen, at, &mut |a, pen, [l, y, w]| { let mut at = y; for (n, (icon, t, on, act)) in v.iter().enumerate() { if n > 0 { a.between(pen, l, at, w); } at += a.switch(pen, [l, at + 2.0, w], icon, t, *on, act.clone()) + ROW - 46.0; } at })
    }
    /// The line between two rows of a card.
    pub(super) fn between(&self, pen: &mut Pen, x: f32, y: f32, w: f32) { pen.flat([x + 48.0, y - 0.5, w - 62.0, 1.0], self.tone().line, 0.0, 0, 0.0, None); }
    /// Who you are, everything there is to set, and the way out. `here`: the one that lies beside it.
    fn set_list(&mut self, pen: &mut Pen, here: Option<Set>, [l, y, w]: [f32; 3]) -> f32 {
        let (on, guest) = (self.net.on(), self.mine.guest); let mut at = y; let open = |d| Act::Desk(Do::Open(d));
        // your own plate: how you stand in everybody else's lists
        let s = if !on { self.tr("ห้องตัวอย่าง ยังไม่ได้เข้าสู่ระบบ").to_string() } else if guest { self.tr("ห้องชั่วคราว").to_string() } else { format!("@{}", self.house.rooms[0].handle) };
        self.stand(pen, To::One(0), [l, at, w, 74.0], Stands { line: &s, end: if on { End::Further } else { End::Nothing }, act: on.then(|| open(Desk::Me)), ..Stands::default() }); at += 86.0;
        if !on { let bw = (w - 10.0) / 2.0; for (k, (t, strong, d)) in [("เข้าสู่ระบบ", true, Desk::In), ("สมัคร", false, Desk::Up)].into_iter().enumerate() { let t = self.tr(t); self.button(pen, [l + k as f32 * (bw + 10.0), at, bw, 46.0], t, strong, true, open(d)); } at += 62.0; }
        if guest && on { let t = self.tr("เก็บห้องนี้ไว้ถาวร"); self.button(pen, [l, at, w, 46.0], t, true, true, open(Desk::Claim)); at += 62.0; }
        if self.mine.notice || (on && self.mine.shut.is_some()) { let t = self.tr(if self.mine.shut.is_some() { "ดูว่าเพราะอะไร ถึงส่งอะไรไม่ได้" } else { "มีเรื่องจาก Warren ให้อ่าน" }); at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { a.desk_row(pen, [l, y, w], icons::INFO, t, "", Act::Desk(Do::Why), true); y + 46.0 }); }
        // (a window with a mouse has them a little closer: all of it is to be seen at once)
        let all = self.subjects(); let row = if self.wide() { 43.0 } else { ROW };
        // what is yours: what you put up and is not to be seen any more, and your card; how you get in; you and everybody else; the app
        for kind in [&[Set::Card][..], &[Set::Account, Set::Logins, Set::Ais], &[Set::Bell, Set::Write, Set::Seen, Set::Blocked], &[Set::Screen, Set::Style, Set::Warren]] {
            let v: Vec<_> = all.iter().filter(|s| kind.contains(&s.0)).collect(); let past = on && kind[0] == Set::Card; let moods = kind[0] == Set::Card && self.may_have_sides(); at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { let c = a.tone(); let mut at = y;
                if moods { let now = if a.several() { a.called_side(a.side_at()) } else { String::new() }; a.desk_on(pen, [l, at, w, row], icons::SMILE, a.tr("อารมณ์"), &now, Act::Mood(sides::Do::Open), false); at += row; }
                if past { if at > y + 1.0 { a.between(pen, l, at, w); } let act = Act::Kept(kept::Do::Past); a.desk_on(pen, [l, at, w, row], icons::YEARS, a.tr("สตอรี่ที่ผ่านมา"), "", act, false); at += row; }
                for (s, icon, now) in &v {
                if at > y + 1.0 { a.between(pen, l, at, w); } if here == Some(*s) { pen.flat([l + 2.0, at + 2.0, w - 4.0, row - 4.0], c.paper, 12.0, 0, 0.0, None); } let t = a.tr(s.title()); a.desk_on(pen, [l, at, w, row], icon, t, now, Act::Set(*s), false); if *s == Set::Style { let nw = a.long(pen, now, 13.5, false); a.a_few(pen, [l + w - 48.0 - nw, at + row / 2.0]); } at += row;
            } at });
        }
        if on { let t = self.tr("ออกจากระบบ"); at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { a.desk_row(pen, [l, y, w], icons::OUT, t, "", open(if guest { Desk::Out } else { Desk::Sure(Last::Out) }), false); y + 46.0 }); } at - 12.0
    }
    /// Three you know, the way they look to you now. `right` is where the last of them ends.
    fn a_few(&mut self, pen: &mut Pen, [right, y]: [f32; 2]) {
        let v: Vec<usize> = (1..self.house.rooms.len()).filter(|i| { let r = &self.house.rooms[*i]; r.bond == Bond::Friend && !r.crew && !r.face.is_empty() && self.worn(*i).is_some() }).take(3).collect(); let z = 24.0; let n = v.len();
        for (k, i) in v.into_iter().enumerate() { let c = [right - z / 2.0 - (n - 1 - k) as f32 * 19.0, y]; match self.dressy(i) { Some(s) => { let was = pen.op; if self.house.quiet == 1 { pen.op *= 0.55; } self.stamp(pen, &s, c, z, [-0.08, 0.07, -0.05][k]); pen.op = was; } None => { pen.flat([c[0] - z / 2.0 - 1.5, c[1] - z / 2.0 - 1.5, z + 3.0, z + 3.0], self.tone().lift, z / 2.0 + 1.5, 0, 0.0, None); self.portrait(pen, i, [c[0] - z / 2.0, c[1] - z / 2.0], z, None); } } }
    }
    /// What there is about one thing. Gives back where it ends.
    pub(super) fn subject(&mut self, pen: &mut Pen, s: Set, [l, y, w]: [f32; 3]) -> f32 {
        let mut at = y; let open = |d| Act::Desk(Do::Open(d)); let c = self.tone();
        // what something means: under its switch, where the words of the switch begin; or by itself
        let say = |a: &App, pen: &mut Pen, [x, y, w]: [f32; 3], t: &'static str| -> f32 { let c = a.tone(); pen.text(x, y, a.tr(t), None, Look { size: 13.5, lead: 1.42, max: w, ..Look::default() }, c.soft, 1.0)[1] };
        if matches!(s, Set::Write | Set::Seen | Set::Bell) && !self.mine.knows() && self.net.on() { let why = self.mine.unread; return at + self.not_yet(pen, [l, at, w], why, Act::Desk(Do::Again(s))); }
        if matches!(s, Set::Write | Set::Seen | Set::Bell | Set::Logins) && !self.net.on() { return at + 6.0 + say(self, pen, [l + 4.0, at + 6.0, w - 8.0], "ยังอ่านการตั้งค่าของคุณไม่ได้ ลองใหม่เมื่อมีเน็ต") + 18.0; }
        // switches that belong together, and what they mean
        type One = (&'static str, &'static str, bool, Do, &'static str);
        let card = |a: &mut App, pen: &mut Pen, at: &mut f32, all: Vec<One>| { *at = a.on_a_card(pen, [l, *at, w], &mut |a, pen, [l, y, w]| { let mut at = y; for (n, (icon, t, on, to, means)) in all.iter().enumerate() { if n > 0 { a.between(pen, l, at, w); } at += a.switch(pen, [l, at + 2.0, w], icon, t, *on, Act::Desk(*to)) + ROW - 46.0; if !means.is_empty() { at += say(a, pen, [l + 48.0, at - 5.0, w - 122.0], means) + 11.0; } } at }); };
        match s {
            Set::List => {}
            Set::Account => {
                if !self.mine.guest { let m = if self.mine.mail().is_empty() { self.tr("ยังไม่ได้ใส่").to_string() } else { self.mine.mail().to_string() }; let (mail, pass) = (self.tr("อีเมล"), self.tr("รหัสผ่าน")); at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { a.desk_row(pen, [l, y + 2.0, w], icons::MAIL, mail, &m, open(Desk::Mail), false); a.between(pen, l, y + ROW, w); a.desk_row(pen, [l, y + ROW + 2.0, w], icons::LOCK, pass, "", open(Desk::Pass), false); y + ROW * 2.0 }); }
                let t = self.tr("โหลดทุกอย่างของคุณ"); at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { a.desk_row(pen, [l, y + 2.0, w], icons::OUT, t, "", Act::Desk(Do::Carry), false); y + 45.0 + say(a, pen, [l + 48.0, y + 45.0, w - 66.0], "รูป โพสต์ และทุกคำที่คุณเขียนในนี้ รวมเป็นไฟล์เดียว") + 12.0 });
                let t = self.tr("ลบบัญชี"); at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { a.desk_row(pen, [l, y, w], icons::TRASH, t, "", open(Desk::Gone), true); y + 46.0 });
            }
            Set::Write => { let [f, under, wall] = self.mine.may_write(); let v = [(icons::CHAT_LINE, "ให้เฉพาะเพื่อนทักได้", f, Do::Friends as fn(bool) -> Do), (icons::IMAGE, "ให้เฉพาะเพื่อนเขียนใต้โพสต์", under, Do::Under), (icons::PENCIL, "ให้เฉพาะเพื่อนเขียนสมุดเยี่ยม", wall, Do::Wall)].into_iter().filter_map(|(i, t, now, to)| now.map(|f| (i, t, f, to(!f), ""))).collect(); card(self, pen, &mut at, v); }
            Set::Seen => {
                // what everybody sees comes first: your page, as it is now
                let [posts, book] = self.mine.may_see(); let pw = (w * 0.32).clamp(96.0, 168.0).round(); let r = [l, at, pw, (pw / 1.5).round()]; self.window_on(pen, 0, r, 10.0); pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.12], 10.0, 0, 1.0, None); self.glow(pen, r, 10.0); self.hot(pen, r, Act::Card(0));
                at += say(self, pen, [l + pw + 14.0, at + 1.0, w - pw - 18.0], "ห้องของคุณ ใครมีลิงก์ก็เปิดได้ ส่วนรูปหรือลิงก์ที่คนอื่นได้ไปก่อนหน้านี้ เรียกคืนไม่ได้ ถ้าไม่อยากให้เห็นอีก ให้ลบโพสต์นั้น").max(r[3]) + 16.0;
                let albums = !self.house.rooms[0].albums.is_empty(); let v: Vec<One> = [(icons::IMAGE, "ให้เฉพาะเพื่อนเห็นโพสต์", posts, Do::Posts as fn(bool) -> Do), (icons::PENCIL, "ให้เฉพาะเพื่อนเห็นสมุดเยี่ยม", book, Do::Book)].into_iter().enumerate().filter_map(|(n, (i, t, now, to))| now.map(|f| (i, t, f, to(!f), if n == 0 && albums { "อัลบั้มสตอรี่ก็ตามข้อนี้ด้วย" } else { "" }))).collect(); if !v.is_empty() { card(self, pen, &mut at, v); }
                at = self.away_page(pen, [l, at, w]);
                at = self.how_you_stand(pen, [l, at, w]);
                let (via, found) = self.mine.may_find(); let mut v: Vec<One> = vec![]; if let Some(f) = via { v.push((icons::CREW_LINE, "ให้เพื่อนของเพื่อนเจอฉัน", f, Do::Via(!f), VIA)); } if let Some(f) = found.filter(|_| via != Some(false)) { v.push((icons::LOOK_LINE, "ให้คนใหม่เจอห้องคุณ", f, Do::Found(!f), FOUND)); } if !v.is_empty() { card(self, pen, &mut at, v); }
            }
            Set::Blocked => { let (who, some) = (self.blocked(), !self.resting().is_empty()); if who.is_empty() && !some { at += 18.0 + say(self, pen, [l + 4.0, at + 6.0, w - 8.0], "ไม่มีใครเลย"); }
                // whom one is having a rest from is still a friend, and stands there as one; whoever is blocked brings nothing along
                if some { for t in ["พักไว้"].into_iter().chain((!who.is_empty()).then_some("บล็อกไว้")) { let t0 = self.tr(t); pen.text(l + 4.0, at + 2.0, t0, None, Look { size: 13.5, bold: true, ..Look::default() }, c.soft, 1.0); at += 30.0; if t == "พักไว้" { at = self.rest_list(pen, [l, at, w]) + 12.0; } } }
                if !who.is_empty() { at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { let c = a.tone(); let mut at = y; for (n, i) in who.iter().copied().enumerate() {
                    if n > 0 { pen.flat([l + 64.0, at - 0.5, w - 78.0, 1.0], c.line, 0.0, 0, 0.0, None); } a.portrait(pen, i, [l + 10.0, at + 8.0], 42.0, None); let (one, two) = (a.name(i), format!("@{}", a.house.rooms[i].handle)); let t = a.tr("เลิกบล็อก"); let tw = a.long(pen, t, 13.0, true) + 30.0; a.label(pen, [l + 64.0, at + 10.0, w - 86.0 - tw], &one, 15.0, true, c.ink); a.label(pen, [l + 64.0, at + 31.0, w - 86.0 - tw], &two, 13.0, false, c.soft);
                    let b = [l + w - tw - 10.0, at + 13.0, tw, 32.0]; pen.flat(b, c.paper, 16.0, 0, 0.0, None); a.glow(pen, b, 16.0); pen.text(b[0] + tw / 2.0, b[1] + 6.8, t, None, Look { size: 13.0, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); a.hot(pen, b, Act::Desk(Do::Unblock(i))); at += 58.0; } at }); } }
            Set::Keys => at = self.keys_page(pen, [l, at, w]), Set::Card => at = self.member_page(pen, [l, at, w]),
            Set::Style => { at += 14.0 + say(self, pen, [l + 4.0, at, w - 8.0], "ห้อง โพสต์ และแชทแต่งมาแค่ไหนตอนที่คุณดู คนอื่นยังเห็นห้องของคุณเหมือนเดิม"); at += self.three_ways(pen, [l, at, w]) + 12.0; }
            Set::Bell => at = self.bell_page(pen, [l, at, w]) + 12.0, Set::Logins => at = self.logins_page(pen, [l, at, w]) + 12.0, Set::Screen => { at = self.screen_page(pen, [l, at, w]); if self.net.on() { let (t, u) = (self.tr("ดูคำแนะอีกครั้ง").to_string(), self.tr("ปุ่มเมนูของคุณ").to_string()); at = self.rows(pen, [l, at, w], &[(icons::SMILE, u, String::new(), Act::Set(Set::Keys), false)], true); at = self.rows(pen, [l, at, w], &[(icons::INFO, t, String::new(), Act::HintsAgain, false)], false); } }
            Set::Ais => at = self.ais(pen, [l, at, w]) + 12.0,
            Set::Warren => {
                let z = 46.0; pen.flat([l, at, z, z], solid(c.ink), 13.0, 0, 0.0, None); pen.icon([l + z / 2.0, at + z / 2.0], icons::MARK, 28.0, [c.paper[0], c.paper[1], c.paper[2]], 1.0); self.label(pen, [l + z + 14.0, at + 11.0, w - z - 14.0], "Warren", 20.0, true, c.ink); at += z + 16.0;
                let all = [("กติกาอยู่ร่วมกัน", "/rules"), ("ความปลอดภัย", "/safety"), ("ความเป็นส่วนตัว", "/privacy"), ("ข้อตกลง", "/terms"), ("แบบอักษรและสิทธิ์ใช้งาน", "/licences")]; at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { let c = a.tone(); let mut at = y; for (n, (t, to)) in all.into_iter().enumerate() { if n > 0 { pen.flat([l + 14.0, at - 0.5, w - 28.0, 1.0], c.line, 0.0, 0, 0.0, None); } let r = [l + 2.0, at + 2.0, w - 4.0, ROW - 4.0]; a.glow(pen, r, 12.0); let t = a.tr(t); a.label(pen, [l + 14.0, at + 14.0, w - 54.0], t, 15.0, false, c.ink); pen.icon([l + w - 20.0, at + 25.0], icons::WIDEN, 15.0, c.soft, 1.0); a.hot(pen, r, Act::Desk(Do::Read(to))); at += ROW; } at });
                at = self.rows(pen, [l, at, w], &[(icons::PENCIL, self.tr("เขียนถึง Warren").into(), account::CONTACT.into(), Act::Desk(Do::Write), false)], false);
            }
        }
        at - 12.0
    }
    /// How much of everybody else's style there is to be: one photo of somebody you know, the three ways it can hang here. Gives back how high they are.
    fn three_ways(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let known = |a: &App, i: usize| a.house.rooms[i].bond == Bond::Friend && !a.house.rooms[i].crew && a.worn(i).is_some(); let one = self.house.posts.iter().find_map(|p| { let i = self.house.find(&p.by)?; (known(self, i) && !p.photos.is_empty()).then(|| (i, p.photos[0].clone())) }); let (i, photo) = one.unwrap_or((0, String::new()));
        let gap = 10.0; let cw = ((w - gap * 2.0) / 3.0).floor(); let ph = (cw * 1.18).min(220.0).round(); let name = self.name(i); let was = self.house.quiet;
        for (k, t) in LOUD.into_iter().enumerate() {
            let r = [x + k as f32 * (cw + gap), y, cw, ph]; let on = was as usize == k; self.house.quiet = k as u8; let p = photo.clone(); self.piece(pen, i, r, &name, true, |a, pen, r, round| if p.is_empty() { a.window_on(pen, i, r, round) } else { let p = a.pic(&p); let u = pen.crop(p, r[2], r[3]); pen.art(r, p, Some(u), round, Fix::default(), None, None); }); self.house.quiet = was;
            // which one it is
            let t = self.tr(t); let m = [r[0] + cw / 2.0, y + ph + 25.0]; let tw = self.long(pen, t, 14.0, true) + 26.0; if on { pen.flat([m[0] - tw / 2.0, m[1] - 15.0, tw, 30.0], solid(c.ink), 15.0, 0, 0.0, None); } pen.text(m[0], m[1] - 10.0, t, None, Look { size: 14.0, bold: true, side: Side::Centre, ..Look::default() }, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, [r[0], y, cw, ph + 44.0], Act::Quiet(k as u8));
        }
        ph + 44.0
    }
    /// One subject over whatever is being made or done: as high as it is, and it scrolls where there is no room for that.
    pub(super) fn set_sheet(&mut self, pen: &mut Pen, s: Set, all: [f32; 4]) {
        let wide = 440f32.min(all[2] - 20.0); let tall = self.rehearse(pen, |a, pen| a.subject(pen, s, [0.0, 0.0, wide - 24.0])); let [x, y, w, h] = self.sheet_of(pen, all, 440.0, tall + 86.0); let t = self.tr(s.title()); self.top_of(pen, [x, y, w, h], t);
        let body = [x, y + 62.0, w, h - 74.0]; self.hot(pen, body, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, body[1], x + w, body[1] + body[3]]); let from = self.hits.len(); let slid = self.roll(Pane::Over, tall + 8.0 - body[3]); self.subject(pen, s, [x + 12.0, body[1] + 8.0 - slid, w - 24.0]); self.keep_in(from, body); pen.clip = clip;
    }
}
