//! Talking with nothing but a number. One opens a room and is given six digits, whoever types the same ones is in it with them; nobody has to be
//! a friend first (worker/routes/rooms.ts). What comes of it is a group like any other: how it looks, calls and watching together are all there.
//!
//! A number is good for a day, the room stays. It stands in the room for as long as you are alone in it, under its name, and behind its three dots.
use super::{account::{About, Desk}, icons, more::SITE, net::{Want, s}, over::Over, *};
use serde_json::{Value, json};

/// Somebody came in: what that is among the things that happen in a talk (`Msg.did`).
pub(super) const CAME: u8 = 7;
/// The field one types it in.
pub(super) const FIELD: &str = "room-code";
/// What somebody without a name is told they are called; and where they are about to send the room to a friend, who is told nothing by "Guest 4821" (worker/door/room.ts).
pub(super) const NOW: &str = "ตอนนี้คุณชื่อ {}"; const SEEN: &str = "เพื่อนจะเห็นคุณเป็น {}";
/// How high the way in is: a key, and a field with a key beside it.
const DOOR: f32 = 50.0 + 18.0 + 25.0 + 50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { /// both ways in, on a sheet
    Sheet, Open, Enter, /// of a group: its number to take along, a link to send, a number where it has none, and nobody else in with it
    Copy(usize), Send(usize), Anew(usize), End(usize), /// what the others in it see you as
    Me, /// nobody is signed in, and they look around the house whose people are made up
    Around }
#[derive(Clone, Debug)]
pub(super) enum Letter { In, Set, Ended, /// somebody who was nobody here is a guest
    Guest }
#[derive(Default)]
pub(super) struct Number { busy: bool, wrong: Option<&'static str>, /// the one that was tried last: it is not tried again by itself
    tried: String, /// it is asked whether they are a person, for whoever goes in from outside
    asks: bool }

/// What was typed or pasted as the number it is: "483 920", "๔๘๓๙๒๐" or the whole link (shared/rooms.ts has the same).
pub(super) fn number_in(t: &str) -> Option<String> {
    let t = t.split_once("/r/").map_or(t, |x| x.1); let mut v = String::new();
    for c in t.trim().chars() { match c { '0'..='9' => v.push(c), '๐'..='๙' => v.push((b'0' + (c as u32 - '๐' as u32) as u8) as char), ' ' | '-' | '\u{a0}' => {} _ => return None } }
    (v.len() == 6 && !v.starts_with('0')).then_some(v)
}
/// As it is read out: three and three.
fn spaced(v: &str) -> String { format!("{} {}", v.get(..3).unwrap_or(v), v.get(3..).unwrap_or("")) }

impl App {
    /// The number of a group, while it is good.
    pub(super) fn number_of(&self, g: usize) -> Option<String> { let k = self.house.groups.get(g)?; (k.crew.is_empty() && !k.out && !k.code.is_empty() && k.until > self.now()).then(|| spaced(&k.code)) }
    fn number_mine(&self, g: usize) -> bool { self.house.groups.get(g).is_some_and(|k| k.crew.is_empty() && !k.out && !k.owner.is_empty() && k.owner == self.net.me) }
    /// Nobody but you is in it.
    pub(super) fn nobody_in(&self, to: To) -> Option<usize> { if let To::Many(g) = to { self.house.groups.get(g).filter(|k| k.crew.is_empty() && !k.out && k.who.is_empty()).map(|_| g) } else { None } }

    /// The line under its name where there is little room: the number is there whole, and what else there is to say gives way.
    pub(super) fn number_whole(&self, pen: &mut Pen, to: To, line: &str, w: f32) -> String {
        if let To::Many(g) = to && let Some(v) = self.number_of(g).filter(|v| line.contains(v.as_str())) { for t in [line.to_string(), format!("{} {v}", self.tr("ห้อง"))] { if self.long(pen, &t, 12.5, false) <= w { return t; } } return v; } line.into()
    }
    /// There are two in it, you and who said this: nobody has to be told each time who speaks.
    pub(super) fn only_one(&self, to: To, by: &str) -> bool { matches!(to, To::Many(g) if self.house.groups.get(g).is_some_and(|k| k.crew.is_empty() && k.who.len() == 1 && k.who[0] == by)) }

    pub(super) fn number(&mut self, d: Do) {
        match d {
            Do::Sheet => { self.number_clear(); self.lift_up(Over::Number); self.write_in(FIELD); }
            Do::Open => self.number_go(None),
            Do::Enter => match number_in(&self.text(FIELD)) { Some(v) => self.number_go(Some(v)), None => { self.number.wrong = Some("เลขห้องมี 6 ตัว"); self.live = FIELD; self.asks.push(Ask::Focus); } },
            Do::Me => self.open_desk(Desk::Named), Do::Around => { self.around_in = true; self.asks.push(Ask::Blur); }
            Do::Copy(g) => if let Some(v) = self.number_of(g) { self.sheet_away(); self.asks.push(Ask::Copy { text: v.replace(' ', "") }); self.tell("คัดลอกเลขห้องแล้ว"); },
            Do::Send(g) => if let Some(v) = self.number_of(g) { self.sheet_away(); let text = self.tr("เข้ามาคุยกัน เลขห้อง {}").replace("{}", &v); self.asks.push(Ask::Share { url: format!("{SITE}/r/{}", v.replace(' ', "")), text }); },
            Do::Anew(g) => if let Some(k) = self.house.groups.get(g).filter(|_| !self.number.busy) { let path = format!("/api/channels/{}/code", k.id); self.number.busy = true; self.sheet_away(); self.call(Want::Number(Letter::Set), "POST", &path, None); },
            Do::End(g) => if let Some(k) = self.house.groups.get(g).filter(|_| !self.number.busy) { let path = format!("/api/channels/{}/code", k.id); self.number.busy = true; self.sheet_away(); self.call(Want::Number(Letter::Ended), "DELETE", &path, None); },
        }
        self.asks.push(Ask::Tick);
    }
    fn sheet_away(&mut self) { if self.over.is_some() { self.act(Act::Shut); } }
    fn number_clear(&mut self) { self.texts.remove(FIELD); self.number.wrong = None; self.number.tried.clear(); }
    /// Into the room of this number, or into a new one. Whoever is nobody here yet says what to be called first, and is brought there then.
    fn number_go(&mut self, v: Option<String>) {
        if self.number.busy { return; } self.number.wrong = None;
        if !self.net.on() {
            self.sheet_away(); self.mine_from_here(); let to = format!("/r/{}", v.as_deref().unwrap_or("new"));
            // (from the first page it is one press, and nothing is asked: what they are called can be said in the room)
            if self.out_here() { self.number.tried = v.unwrap_or_default(); (self.number.busy, self.number.asks) = (true, true); self.asks.push(Ask::Human); } else { self.open_desk(Desk::Try); } self.mine.came = Some(to); return;
        }
        self.number.busy = true; match v { Some(v) => { let path = format!("/api/rooms/{v}/me"); self.number.tried = v; self.call(Want::Number(Letter::In), "PUT", &path, None); } None => self.call(Want::Number(Letter::In), "POST", "/api/rooms", None) }
    }
    /// The check that they are a person came back. False: it was not asked for here.
    pub(super) fn number_human(&mut self, token: &str) -> bool {
        if self.mine.asked.is_some() || !std::mem::take(&mut self.number.asks) { return false; } if token.is_empty() { self.number_not("ตรวจไม่ผ่าน ลองอีกครั้ง"); } else { self.call(Want::Number(Letter::Guest), "POST", "/api/auth/guest", Some(json!({ "displayName": "", "human": token }))); } self.asks.push(Ask::Tick); true
    }
    fn number_not(&mut self, t: &'static str) { self.number.busy = false; self.number.tried.clear(); self.mine.came = None; if self.number_here() { self.number.wrong = Some(t); } else { self.tell(t); } }
    /// From outside: `/r/483920`, `/r/new`. Whoever is nobody here yet finds the number filled in, and goes in with a press.
    pub(super) fn number_way(&mut self, v: &str) {
        let v = number_in(v); if !self.net.on() { self.around_in = false; self.act(Act::Shut); self.show(Place::Feed); self.number_clear(); if let Some(v) = v { self.texts.insert(FIELD, spaced(&v)); } return; } if self.net.on() && self.place != Place::Chats { self.act(Act::Tab(Place::Chats)); } let Some(v) = v else { return self.number_go(None) };
        if self.net.on() { self.number(Do::Sheet); self.texts.insert(FIELD, v.clone()); } self.number_go(Some(v));
    }
    /// All six are there: nobody has to press anything more.
    pub(super) fn number_typed(&mut self) {
        self.number.wrong = None; let Some(v) = number_in(&self.text(FIELD)) else { return self.number.tried.clear() }; if v != self.number.tried { self.number_go(Some(v)); }
    }
    pub(super) fn number_answer(&mut self, l: Letter, status: u32, v: &Value) {
        self.number.busy = false; let ok = (200..300).contains(&status); self.asks.push(Ask::Tick);
        if matches!(l, Letter::Guest) { if ok { self.desk_answer(super::account::Letter::In, status, v); } else { self.number_not(match (status, s(&v["error"], "code")) { (0, _) => "ต่อเน็ตไม่ได้ ลองอีกครั้ง", (429, _) => "ลองบ่อยไปหน่อย รอสักครู่แล้วลองใหม่", (_, "human_check") => "ตรวจไม่ผ่าน ลองอีกครั้ง", _ => "ทำไม่สำเร็จ ลองอีกครั้ง" }); } return; }
        if !ok {
            let t = super::desk::refusal(v).unwrap_or(match (status, s(&v["error"], "code")) { (_, "no_room") => "ไม่มีห้องเลขนี้ ดูเลขอีกที หรือขอเลขใหม่จากเพื่อน", (_, "too_many_members") => "ห้องนี้เต็มแล้ว อยู่ได้ 10 คน", (0, _) => "ต่อเน็ตไม่ได้ ลองอีกครั้ง", (429, _) => "ลองบ่อยไปหน่อย รอสักครู่แล้วลองใหม่", _ => "ทำไม่สำเร็จ ลองอีกครั้ง" });
            // (where the number was typed it says so under it; there is not always such a place)
            if status == 0 { self.number.tried.clear(); } if matches!(l, Letter::In) && self.number_here() { self.number.wrong = Some(t); } else { self.tell(t); } return;
        }
        self.house_channels(&v["channel"]); self.asks.push(Ask::Save);
        match l { Letter::In => { self.number_clear(); self.sheet_away(); if let Some(to) = self.where_is(s(&v["channel"], "id")) { self.act(Act::Open(to)); } } Letter::Set | Letter::Guest => {} Letter::Ended => self.tell("ปิดเลขห้องแล้ว") }
    }
    /// Is there a field for it in sight?
    fn number_here(&self) -> bool { match &self.over { Some(Over::Number) => true, Some(Over::NewChat(_)) => self.friendless(), Some(_) => false, None => self.out_here() || self.place == Place::Chats && self.chat.is_none() && !self.house.rooms.iter().skip(1).any(|r| r.bond == Bond::Friend) } }
    pub(super) fn number_name(&self, d: Do) -> String { self.tr(match d { Do::Sheet => "คุยด้วยเลขห้อง", Do::Open => "เปิดห้องคุย", Do::Enter => "เข้าคุย", Do::Me => "ใส่ชื่อ", Do::Around => "ขอดูข้างในก่อน", Do::Copy(_) => "คัดลอกเลขห้อง", Do::Send(_) => "ส่งลิงก์ห้อง", Do::Anew(_) => "ขอเลขห้อง", Do::End(_) => "ปิดเลขห้อง" }).into() }

    // ---- the way in
    /// Two ways in: a room of your own, or the number somebody gave you. `y` `None`: only how high that is.
    pub(super) fn number_door(&mut self, pen: &mut Pen, [x, w]: [f32; 2], y: Option<f32>) -> f32 {
        let high = DOOR + if self.number.wrong.is_some() { 27.0 } else { 0.0 }; let Some(mut at) = y else { return high }; let c = self.tone(); let busy = self.number.busy;
        let t = self.tr(if busy && self.number.tried.is_empty() { "รอแป๊บนึง..." } else { "เปิดห้องคุย" }); self.button(pen, [x, at, w, 50.0], t, true, !busy, Act::Number(Do::Open)); at += 68.0;
        self.label(pen, [x + 2.0, at, w - 4.0], self.tr("หรือใส่เลขที่เพื่อนให้มา"), 14.0, false, c.soft); at += 25.0;
        let t = self.tr(if busy && !self.number.tried.is_empty() { "รอแป๊บนึง..." } else { "เข้าคุย" }); let bw = self.long(pen, t, 14.5, true) + 40.0; let r = [x, at, w - bw - 8.0, 50.0]; self.box_for(pen, FIELD, "เลขห้อง 6 ตัว", false, r);
        if self.number.wrong.is_some() { pen.flat(r, era::hex(bar::RED), 14.0, 0, 1.5, None); } self.button(pen, [x + w - bw, at, bw, 50.0], t, false, !busy, Act::Number(Do::Enter)); at += 50.0;
        if let Some(t) = self.number.wrong { self.label(pen, [x + 2.0, at + 7.0, w - 4.0], self.tr(t), 13.5, false, chats::clear(chats::hex3(bar::RED), c.paper)); } high
    }
    /// The chats of whoever has none yet: the two ways in, and under them how friends come.
    pub(super) fn number_first(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) {
        // (over the keys there is only what is typed in)
        let foot = if self.keys > self.foot { (self.full - self.keys).min(y + h) } else { y + h }; let h = foot - y; let c = self.tone(); let cw = (w - 40.0).min(380.0); let l = (x + (w - cw) / 2.0).round(); let told = self.tr("เปิดห้องแล้วส่งเลขให้ใครก็ได้ พิมพ์เลขเดียวกันก็คุยกันได้เลย ไม่ต้องเป็นเพื่อนกันก่อน"); let look = Look { size: 14.5, lead: 1.42, max: cw, ..Look::default() };
        let head = 40.0; let th = pen.kit.ty.measure(told, None, look).1 + 22.0; let door = self.number_door(pen, [l, cw], None); let more = 30.0 + self.number_others().len() as f32 * 48.0;
        let mut left = h - 24.0 - door; let mut fits = |k: f32| { let ok = left >= k; if ok { left -= k; } ok }; let (a, b, m) = (fits(head), fits(th), fits(more));
        let tall = door + if a { head } else { 0.0 } + if b { th } else { 0.0 } + if m { more } else { 0.0 }; let mut at = (y + ((h - tall) * 0.42).max(12.0)).round();
        if a { pen.text(l, at, self.tr("คุยกันด้วยเลขห้อง"), None, Look { size: 24.0, bold: true, max: cw, ..Look::default() }, c.ink, 1.0); at += head; } if b { pen.text(l, at, told, None, look, c.soft, 1.0); at += th; } at += self.number_door(pen, [l, cw], Some(at));
        if m { self.number_friends(pen, [l, at + 30.0, cw]); }
    }
    /// The other ways to somebody, a line for each: a crew where one can talk at once, your page, a name.
    fn number_others(&self) -> Vec<(&'static str, String, &'static str, Act)> {
        let (crews, mine) = self.open_doors(1); let (t, act) = self.way_to_meet(); let mut v: Vec<_> = crews.into_iter().map(|k| (icons::CREW_LINE, self.crew_name(k), if mine { "แก๊งของคุณ" } else { "เข้าไปคุยได้เลย" }, Act::Crew(crews::Do::To(k)))).collect();
        v.extend([(icons::PASS, self.tr("ส่งห้องของคุณ").to_string(), "", Act::Desk(account::Do::Pass(0))), (if act == Act::Seek { icons::SEARCH } else { icons::WORLD }, self.tr(t).to_string(), "", act)]); v
    }
    fn number_friends(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) { for (n, (sign, t, now, act)) in self.number_others().into_iter().enumerate() { let now = if now.is_empty() { "" } else { self.tr(now) }; self.desk_on(pen, [x - 12.0, y + n as f32 * 48.0, w + 24.0, 48.0], sign, &t, now, act, false); } }
    pub(super) fn number_sheet(&mut self, pen: &mut Pen, all: [f32; 4]) {
        let c = self.tone(); let none = self.friendless() && self.net.on(); let wide = 400.0f32.min(self.w - 20.0); let inner = wide - 48.0; let told = self.tr("เปิดห้องแล้วส่งเลขให้ใครก็ได้ พิมพ์เลขเดียวกันก็คุยกันได้เลย ไม่ต้องเป็นเพื่อนกันก่อน"); let look = Look { size: 14.5, lead: 1.42, max: inner, ..Look::default() }; let th = pen.kit.ty.measure(told, None, look).1 + 18.0; let door = self.number_door(pen, [0.0, inner], None);
        // (a phone on its side, with the keys up, has room for the field and little more)
        let room = all[3] - self.keys.max(self.safe[1] * 0.6) - self.safe[0].max(10.0) - 10.0; let words = room >= 60.0 + th + door + 24.0; let others = if none { self.number_others().len() as f32 * 48.0 + 18.0 } else { 0.0 }; let more = none && room >= 60.0 + th + door + 24.0 + others; let [x, y, w, _] = self.sheet_of(pen, all, wide, 60.0 + if words { th } else { 0.0 } + door + if more { others } else { 0.0 } + 24.0);
        let l = x + 24.0; pen.text(l, y + 19.0, self.tr("คุยด้วยเลขห้อง"), None, Look { size: 19.0, bold: true, max: w - 90.0, ..Look::default() }, c.ink, 1.0); self.knob(pen, [x + w - 30.0, y + 32.0], icons::CLOSE, 22.0, c.soft, Act::Shut); let mut at = y + 58.0;
        if words { pen.text(l, at, told, None, look, c.soft, 1.0); at += th; } at += self.number_door(pen, [l, inner], Some(at)); if more { self.number_friends(pen, [l, at + 18.0, inner]); }
    }

    // ---- in the room
    /// Whoever came in without a name was given one that says nothing (worker/routes/auth.ts, `/auth/guest`).
    pub(super) fn nameless(&self) -> bool { self.mine.guest && self.house.rooms[0].name.split_once(' ').is_some_and(|(a, n)| matches!(a, "แขก" | "Guest") && n.len() == 4 && n.bytes().all(|c| c.is_ascii_digit())) }
    /// What it says, what is pressed, and how long each is. Where the window is too narrow for a sentence the name stands there alone.
    fn number_me_says(&self, pen: &mut Pen, told: &'static str) -> (String, &'static str, f32, f32) {
        let name = self.house.rooms[0].name.clone(); let (go, mut was) = (self.tr("ใส่ชื่อ"), self.tr(told).replace("{}", &name)); let b = self.long(pen, go, 14.0, true); let mut a = self.long(pen, &was, 14.0, false);
        if a + b + 56.0 > self.w - 24.0 { a = self.long(pen, &name, 14.0, false); was = name; } (was, go, a, b)
    }
    /// Their face, and beside it what they are called.
    pub(super) fn number_me_wide(&self, pen: &mut Pen) -> f32 { let (_, _, a, b) = self.number_me_says(pen, NOW); a + 8.0 + b + 48.0 }
    /// What the others see them as: a face, which is another one when it is pressed (faces.rs), and a name with a word to press that changes it. One line around `mid`. False where they have a name.
    pub(super) fn number_me(&mut self, pen: &mut Pen, mid: f32, y: f32, told: &'static str) -> bool {
        if !self.nameless() || !self.net.on() { return false; } let c = self.tone(); let (was, go, a, b) = self.number_me_says(pen, told); let l = (mid - (a + b + 56.0) / 2.0).round(); self.quick_face(pen, [l + 19.0, y + 9.0], 38.0); let l = l + 48.0;
        pen.text(l, y, &was, None, Look { size: 14.0, ..Look::default() }, c.soft, 1.0); pen.text(l + a + 8.0, y, go, None, Look { size: 14.0, bold: true, ..Look::default() }, c.ink, 1.0); self.hot(pen, [l - 4.0, y - 12.0, a + b + 22.0, 44.0], Act::Number(Do::Me)); true
    }
    /// Alone in it: the number, large, and what sends it. False where there is nothing to say of a number.
    pub(super) fn number_waits(&mut self, pen: &mut Pen, to: To, [x, y, w, h]: [f32; 4], room: f32) -> bool {
        let Some(g) = self.nobody_in(to).filter(|g| self.net.on() && self.number_mine(*g)) else { return false }; let c = self.tone(); let mid = x + w / 2.0; let max = (w - 40.0).min(360.0); let centre = Look { side: Side::Centre, max, lead: 1.42, ..Look::default() };
        let Some(v) = self.number_of(g) else {
            let at = y + (h.min(room) * 0.42 - 50.0).max(8.0); pen.text(mid, at, self.tr("เลขห้องหมดอายุแล้ว"), None, Look { size: 17.0, bold: true, ..centre }, c.ink, 1.0); let t = self.tr(if self.number.busy { "รอแป๊บนึง..." } else { "ขอเลขใหม่" }); let bw = self.long(pen, t, 14.5, true) + 44.0; self.button(pen, [(mid - bw / 2.0).round(), at + 40.0, bw, 44.0], t, true, !self.number.busy, Act::Number(Do::Anew(g))); return true;
        };
        let mut z = 64.0f32; while z > 30.0 && self.long(pen, &v, z, true) > max { z -= 4.0; } let told = self.tr("ส่งเลขนี้ให้ใครก็ได้ พิมพ์เลขเดียวกันก็เข้ามาคุยในนี้เลย"); let look = Look { size: 14.5, ..centre }; let th = pen.kit.ty.measure(told, None, look).1; let till = self.hushed_till("เลขนี้ใช้ได้", self.house.groups[g].until);
        let ask = self.bell == yours::Bell::Ask; let more = if ask { 50.0 } else { 0.0 } + if self.nameless() { 50.0 } else { 0.0 }; let all = 24.0 + z * 1.3 + th + 18.0 + 44.0 + 32.0 + more; let free = h.min(room); let (words, end) = (free > all - 32.0 - more, free > all); let tall = if words { all } else { 24.0 + z * 1.3 }; let mut at = (y + ((free - tall) * 0.42).max(6.0)).round();
        let wide = self.long(pen, &v, z, true).max(if words { max - 20.0 } else { 0.0 }).min(max - 20.0); self.laid_under_all(pen, mid, [at, tall], wide);
        pen.text(mid, at, self.tr("เลขห้อง"), None, Look { size: 14.0, ..centre }, c.soft, 1.0); at += 24.0; pen.text(mid, at, &v, None, Look { size: z, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); let dw = self.long(pen, &v, z, true); let r = [mid - dw / 2.0 - 10.0, at, dw + 20.0, z * 1.2]; self.hot(pen, r, Act::Number(Do::Copy(g))); at += z * 1.3; if !words { return true; }
        pen.text(mid, at, told, None, look, c.soft, 1.0); at += th + 18.0; if end && self.number_me(pen, mid, at + 5.0, SEEN) { at += 50.0; } let two = [("ส่งลิงก์ห้อง", Do::Send(g)), ("คัดลอกเลข", Do::Copy(g))].map(|(t, d)| { let t = self.tr(t); (t, d, self.long(pen, t, 14.5, true) + 40.0) }); let mut l = mid - (two[0].2 + two[1].2 + 8.0) / 2.0;
        for (t, d, bw) in two { self.button(pen, [l.round(), at, bw, 44.0], t, matches!(d, Do::Send(_)), true, Act::Number(d)); l += bw + 8.0; } at += 56.0; if end { pen.text(mid, at, &till, None, Look { size: 13.0, ..centre }, c.soft, 1.0); if ask { let t = self.tr("เตือนฉันตอนมีคนเข้ามา"); let tw = self.long(pen, t, 14.0, true); let l = (mid - (tw + 26.0) / 2.0).round(); at += 34.0; pen.icon([l + 9.0, at + 10.0], icons::BELL_LINE, 18.0, c.ink, 1.0); pen.text(l + 26.0, at, t, None, Look { size: 14.0, bold: true, ..Look::default() }, c.ink, 1.0); self.hot(pen, [l - 12.0, at - 10.0, tw + 50.0, 40.0], Act::Bell); } } true
    }
    /// The same beside the talk, for as long as it has one. Gives back how high it is.
    pub(super) fn number_beside(&mut self, pen: &mut Pen, g: usize, [x, y, w]: [f32; 3]) -> f32 {
        let Some(v) = self.number_of(g).filter(|_| self.nobody_in(To::Many(g)).is_none()) else { return 0.0 }; let c = self.tone(); self.label(pen, [x, y, w], self.tr("เลขห้อง"), 14.0, true, c.ink); self.label(pen, [x, y + 22.0, w], &v, 30.0, true, c.ink); let till = self.hushed_till("เลขนี้ใช้ได้", self.house.groups[g].until); self.label(pen, [x, y + 64.0, w], &till, 13.0, false, c.soft);
        let half = (w - 8.0) / 2.0; for (n, (t, d)) in [("ส่งลิงก์", Do::Send(g)), ("คัดลอก", Do::Copy(g))].into_iter().enumerate() { let t = self.tr(t); self.button(pen, [x + n as f32 * (half + 8.0), y + 92.0, half, 38.0], t, n == 0, true, Act::Number(d)); } 92.0 + 38.0 + 26.0
    }
    /// What can be done about it, for the three dots of a group: its sign, what it says, how it stands, what it does, and what it comes to.
    pub(super) fn number_rows(&self, a: About) -> Vec<(&'static str, &'static str, String, Do, &'static str)> {
        let About::Crowd(g) = a else { return vec![] }; if !self.net.on() { return vec![]; }
        let mut all = match self.number_of(g) { Some(v) => vec![(icons::NUMBER, "คัดลอกเลขห้อง", v, Do::Copy(g), ""), (icons::PASS, "ส่งลิงก์ห้อง", String::new(), Do::Send(g), ""), (icons::LOCK, "ปิดเลขห้อง", String::new(), Do::End(g), "คนในห้องคุยต่อได้ แต่ไม่มีใครเข้ามาด้วยเลขนี้ได้อีก")], None if self.number_mine(g) => vec![(icons::NUMBER, "ขอเลขห้อง", String::new(), Do::Anew(g), "ใครมีเลขก็เข้ามาคุยในนี้ได้เลย")], None => vec![] };
        // (whoever has an account has their name in the settings)
        if self.mine.guest && self.house.groups[g].crew.is_empty() { all.push((icons::PENCIL, "ชื่อของคุณ", self.house.rooms[0].name.clone(), Do::Me, "")); } all
    }
}
