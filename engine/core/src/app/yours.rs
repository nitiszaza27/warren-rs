//! Settings that are about whoever uses Warren more than about who may do what: how it looks to them (own.rs keeps that), what they are told of, where they are
//! signed in, and everything of theirs to take along (docs/api.md §23).
use super::{account::{Do, Letter}, bar::solid, net::Want, *};
use serde_json::{Value, json};

/// What one can choose not to be told of, as the server calls it (shared/hush.ts), and in words. The first three ring; the others are lines in the bell.
pub(super) const TOLD: [(&str, &str, &str); 6] = [("messages", icons::CHAT_LINE, "ข้อความ"), ("calls", icons::BELL_LINE, "สายเข้า"), ("crews", icons::CREW_LINE, "เรื่องในแก๊ง"), ("hearts", icons::HEART_LINE, "ใครกดใจ"), ("comments", icons::TALK, "ใครเขียนถึงหรือเรียกชื่อ"), ("friends", icons::PEOPLE_LINE, "เพื่อนใหม่ และใครให้คุณขึ้นห้องเขา")];
/// How one stands with everybody: here, not to be disturbed, not seen.
pub(super) const STANDS: [(&str, &str, &str); 3] = [("online", "อยู่", ""), ("dnd", "ไม่ว่าง", "ไม่มีอะไรเด้งหรือมีเสียง จนกว่าจะเปลี่ยนกลับ ข้อความยังรออยู่ในแชท"), ("invisible", "ซ่อน", "ไม่มีใครเห็นว่าคุณอยู่ คุยและดูได้ตามปกติ")];

/// Said once, before a friend sees it for the first time (`seen_on`), and what is beside it.
pub(super) const ROAMS: &str = "เขาจะเห็นว่าคุณอยู่ที่นี่";
pub(super) const ROAM_NOT: &str = "ไม่ให้เห็น";

/// Somewhere this account is signed in.
#[derive(Clone, Debug)]
pub(super) struct Login { id: String, via: String, at: i64, here: bool }
/// What one could put away on one's page in the app before this one, as the server calls it (worker/put-away.ts), and in words.
pub(super) const HID: [(&str, &str, &str); 6] = [("about", icons::PENCIL, "เรื่องของคุณ"), ("song", icons::MUSIC, "เพลง"), ("top8", icons::PEOPLE_LINE, "เพื่อนที่โชว์"), ("posts", icons::IMAGE, "โพสต์ที่ลงไว้"), ("albums", icons::YEARS, "อัลบั้มสตอรี่"), ("wall", icons::TALK, "สมุดเยี่ยม")];
/// One of them that is away, or was when the app was opened: which, what is in it (words), from before when (posts, albums), and whether it is back.
#[derive(Clone, Debug)]
struct Hid { k: usize, what: String, at: i64, back: bool }
#[derive(Default)]
pub(super) struct Yours { hush: Option<Vec<String>>, stands: usize, /// friends see it while one is on their page. Nothing: a server from before that
    roams: Option<bool>, logins: Option<Vec<Login>>, hid: Vec<Hid> }

impl Yours {
    pub fn are(&mut self, s: &Value) { self.hush = s["hush"].as_array().map(|v| v.iter().filter_map(|h| h.as_str().map(String::from)).collect()); self.stands = STANDS.iter().position(|w| Some(w.0) == s["status"].as_str()).unwrap_or(0); self.roams = s["seenVisiting"].as_bool(); }
    pub fn stands(&self) -> usize { self.stands }
    /// Is it seen on a friend's page that one is there? Nobody who is hidden or busy is.
    pub fn seen_there(&self) -> bool { self.stands == 0 && self.roams != Some(false) }
    pub fn may_hide_there(&self) -> bool { self.roams.is_some() }
    /// Is this one of those that were put away on one's page there again?
    pub fn is_back(&self, k: usize) -> bool { self.hid.iter().any(|h| h.k == k && h.back) }
    /// Does the server know what one does not want to hear of at all?
    pub fn can_hush(&self) -> bool { self.hush.is_some() }
}
/// Whether a device may tell of what comes in while nobody looks: there is no such question here, it was not asked yet, yes, no.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bell { #[default] None, Ask, Yes, No }
impl From<u8> for Bell { fn from(k: u8) -> Bell { [Bell::None, Bell::Ask, Bell::Yes, Bell::No].get(usize::from(k)).copied().unwrap_or_default() } }

impl App {
    /// Nobody said "not now".
    pub(super) fn disturbed(&self) -> bool { self.mine.yours.stands != 1 }
    /// May this machine ring for it? (A phone that sleeps is asked about by the server, in the same words.)
    pub(super) fn may_ring(&self, what: &str) -> bool { self.disturbed() && !self.mine.yours.hush.iter().flatten().any(|h| h == what) }
    pub(super) fn hears_of(&self, k: usize) -> bool { TOLD.get(k).is_some_and(|t| !self.mine.yours.hush.iter().flatten().any(|h| h == t.0)) }
    pub(super) fn stand_as(&mut self, k: usize) { let k = k.min(2); self.mine.yours.stands = k; self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "status": STANDS[k].0 }))); }
    pub(super) fn roam(&mut self, on: bool) { self.mine.yours.roams = Some(on); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "seenVisiting": on }))); }
    /// Whose page the server is told you are on. Before that is said for the first time you are told that a friend will see it, with a way to not let them;
    /// until that line is gone nobody is told anything. Whoever went to do something else for a minute, or has not touched anything for five, is not there any more.
    pub(super) fn seen_on(&mut self, now: i64) -> String {
        let Place::Page(i) = self.place else { return String::new() }; let r = &self.house.rooms[i]; if i == 0 || r.crew || !self.mine.knows() { return String::new(); }
        let gone = !self.front && now - self.net.behind > 60_000 || self.time - self.stirred > 300.0; if gone { return String::new(); }
        if r.bond == Bond::Friend && self.mine.yours.seen_there() {
            if !self.house.roamed && self.front && self.over.is_none() && self.notice.is_none() { self.house.roamed = true; self.asks.push(Ask::Save); let t = self.tr(ROAMS).to_string(); if self.mine.yours.may_hide_there() { self.undo(t, rest::Back::Roam); } else { self.notice = Some((t, self.time)); } }
            if !self.house.roamed || self.notice.as_ref().is_some_and(|n| n.0 == self.tr(ROAMS)) { return String::new(); }
        } self.house.rooms[i].id.clone()
    }
    pub(super) fn tell_me(&mut self, k: usize) { let Some(v) = &mut self.mine.yours.hush else { return }; let what = TOLD[k.min(5)].0; if let Some(n) = v.iter().position(|h| h == what) { v.remove(n); } else { v.push(what.into()); } let v = v.clone(); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "hush": v }))); }

    pub(super) fn ask_logins(&mut self) { if self.net.on() { self.call(Want::Desk(Letter::Logins), "GET", "/api/me/logins", None); } }
    pub(super) fn logins_are(&mut self, v: &Value) { self.mine.yours.logins = v["logins"].as_array().map(|l| l.iter().filter_map(|s| Some(Login { id: s["id"].as_str()?.into(), via: s["via"].as_str().unwrap_or("").into(), at: s["at"].as_i64()?, here: s["here"] == true })).collect()); }
    /// That machine is signed out, or (`None`) all but this one.
    pub(super) fn leave_there(&mut self, k: Option<usize>) {
        let Some(v) = &mut self.mine.yours.logins else { return }; let path = match k { Some(k) if v.get(k).is_some_and(|l| !l.here) => format!("/api/me/logins/{}", v.remove(k).id), None => { v.retain(|l| l.here); "/api/me/logins".into() } _ => return };
        self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::There), "DELETE", &path, None);
    }
    /// Everything of theirs: a browser can keep a file on any machine, so it is asked for an address and that is opened.
    pub(super) fn take_along(&mut self) { if self.mine.busy() { return; } self.mine.wait(); let lang = if self.lang == crate::say::Lang::Thai { "th" } else { "en" }; self.tell("กำลังเตรียมไฟล์"); self.call(Want::Desk(Letter::Carry), "POST", "/api/me/carry", Some(json!({ "lang": lang }))); }

    /// Your own page came from the server: what of it is away. What was brought back meanwhile stays in the list, so that it can be put away again.
    pub(super) fn had_away(&mut self, p: &Value) {
        let was = std::mem::take(&mut self.mine.yours.hid); let words = |ks: &[&str]| ks.iter().filter_map(|k| p[*k].as_str()).map(super::net::plain).find(|t| !t.trim().is_empty()).unwrap_or_default();
        self.mine.yours.hid = HID.iter().enumerate().filter_map(|(k, h)| { let a = &p["away"][h.0]; let had = was.iter().find(|w| w.k == k); if a.is_null() { return had.cloned().map(|w| Hid { back: true, ..w }); }
            // (many a ready-made look there left out what its wearer had nothing for: that is not listed)
            let some = |k: &str| match &p[k] { Value::String(t) => !t.trim().is_empty(), Value::Array(a) => !a.is_empty(), Value::Object(o) => !o.is_empty(), _ => false }; if !match k { 0 => ["bio", "meet", "interests", "customHtml"].iter().any(|k| some(k)), 1 => some("songTitle") || some("songUrl"), _ => true } { return None; }
            Some(Hid { k, what: match k { 0 => words(&["bio", "meet"]), 1 => words(&["songTitle"]), _ => String::new() }.split_whitespace().collect::<Vec<_>>().join(" "), at: a.as_i64().unwrap_or(0), back: false }) }).collect();
    }
    /// It is on your page again, or away.
    pub(super) fn bring_back(&mut self, k: usize, on: bool) { let Some(h) = self.mine.yours.hid.iter_mut().find(|h| h.k == k) else { return }; h.back = on; self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Back(k, on)), "PATCH", "/api/me/away", Some(json!({ HID[k].0: !on }))); }
    pub(super) fn brought_back(&mut self, k: usize, on: bool, v: Option<&Value>) {
        match v { Some(v) => { self.dress_up(v); self.kept.asked.remove(&0); self.albums_of(0); self.card_later(); self.asks.push(Ask::Save); } None => { if let Some(h) = self.mine.yours.hid.iter_mut().find(|h| h.k == k) { h.back = !on; } self.tell("บันทึกไม่ได้ ลองอีกครั้ง"); } } self.asks.push(Ask::Tick);
    }

    // ---- painted
    /// What was put away on your page in the app before this one: what it is, and a switch that brings it back.
    pub(super) fn away_page(&mut self, pen: &mut Pen, [l, y, w]: [f32; 3]) -> f32 {
        let hid = self.mine.yours.hid.clone(); let lines: Vec<String> = hid.iter().map(|h| match h.k { 2 => self.house.rooms[0].top.iter().filter_map(|f| self.house.find(f)).filter(|i| *i != 0).map(|i| self.name(i)).collect::<Vec<_>>().join(", "),
            3 | 4 if h.at > self.now() => self.tr("ทั้งหมดที่มี").to_string(), 3 | 4 => format!("{} {}", self.tr("ที่มีมาจนถึง"), when::dated(h.at, self.now(), self.tz, self.lang)), _ => h.what.clone() }).collect();
        // (nobody they showed is still here: nothing to bring back)
        let (hid, lines): (Vec<Hid>, Vec<String>) = hid.into_iter().zip(lines).filter(|(h, line)| h.k != 2 || !line.is_empty()).unzip(); if hid.is_empty() { return y; }
        let c = self.tone(); let t = self.tr("ที่ปิดไว้ใน Warren เดิม"); self.label(pen, [l + 4.0, y + 8.0, w - 8.0], t, 13.5, true, c.soft);
        let mut at = self.on_a_card(pen, [l, y + 36.0, w], &mut |a, pen, [l, y, w]| { let c = a.tone(); let mut at = y; for (n, (h, line)) in hid.iter().zip(&lines).enumerate() { if n > 0 { a.between(pen, l, at, w); } at += a.switch(pen, [l, at + 2.0, w], HID[h.k].1, HID[h.k].2, h.back, Act::Desk(Do::Shown(h.k, !h.back))) + 4.0; if !line.is_empty() { a.label(pen, [l + 48.0, at - 7.0, w - 122.0], line, 13.5, false, c.soft); at += 20.0; } } at }) - 2.0;
        at += self.means(pen, [l + 4.0, at, w - 8.0], "เปิดอันไหน อันนั้นกลับขึ้นห้องคุณ") + 14.0; at
    }
    /// One thing with a few ways to be: its name, and the ways beside it, or under it where there is no room. Gives back where it ends.
    fn ways_to_be(&mut self, pen: &mut Pen, [l, y, w]: [f32; 3], icon: &'static str, t: &'static str, ways: &[(&'static str, bool, Act)]) -> f32 {
        let c = self.tone(); let t = self.tr(t); let all: Vec<(&str, f32)> = ways.iter().map(|o| { let t = self.tr(o.0); (t, self.long(pen, t, 14.0, true) + 24.0) }).collect(); let need: f32 = all.iter().map(|a| a.1).sum::<f32>() + 8.0; let beside = 48.0 + self.long(pen, t, 15.0, false) + 20.0 + need <= w - 8.0;
        pen.icon([l + 24.0, y + 25.0], icon, 20.0, c.ink, 1.0); self.label(pen, [l + 48.0, y + 14.0, w - 62.0], t, 15.0, false, c.ink);
        // (under it they share the whole width: each is as easy to hit as the others)
        let (x, at, room) = if beside { (l + w - need - 8.0, y + 5.0, need) } else { (l + 12.0, y + 46.0, w - 24.0) }; pen.flat([x, at, room, 40.0], [c.ink[0], c.ink[1], c.ink[2], 0.07], 13.0, 0, 0.0, None); let more = (room - need) / all.len() as f32; let mut px = x + 4.0;
        for ((t, tw), (_, on, act)) in all.into_iter().zip(ways) { let r = [px, at + 4.0, tw + more, 32.0]; if *on { pen.flat(r, solid(c.ink), 10.0, 0, 0.0, None); } else { self.glow(pen, r, 10.0); } let look = Look { size: 14.0, bold: true, side: Side::Centre, ..Look::default() }; let t = self.fit(pen, t, Look { side: Side::Left, ..look }, r[2] - 6.0); pen.text(r[0] + r[2] / 2.0, r[1] + 6.2, &t, None, look, if *on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, [r[0], y.max(at - 6.0), r[2], 50.0], act.clone()); px += r[2]; }
        if beside { y + 50.0 } else { y + 96.0 }
    }
    /// The language, light or dark, how large, what moves.
    pub(super) fn screen_page(&mut self, pen: &mut Pen, at: [f32; 3]) -> f32 {
        let m = self.house.manner; let suit = |s| Act::Suit(s); use manner::Set as S; let still = m.still; self.on_a_card(pen, at, &mut |a, pen, [l, y, w]| {
            let mut at = a.ways_to_be(pen, [l, y, w], icons::WORLD, "ภาษา", &[("ตามเครื่อง", m.lang == 0, suit(S::Lang(0))), ("ไทย", m.lang == 1, suit(S::Lang(1))), ("English", m.lang == 2, suit(S::Lang(2)))]); a.between(pen, l, at, w);
            at = a.ways_to_be(pen, [l, at, w], icons::EYE, "หน้าจอ", &[("ตามเครื่อง", m.dark == 0, suit(S::Dark(0))), ("สว่าง", m.dark == 1, suit(S::Dark(1))), ("มืด", m.dark == 2, suit(S::Dark(2)))]); a.between(pen, l, at, w);
            at = a.ways_to_be(pen, [l, at, w], icons::FONT, "ขนาดตัวหนังสือ", &[("ปกติ", m.large == 0, suit(S::Large(0))), ("ใหญ่", m.large == 1, suit(S::Large(1))), ("ใหญ่มาก", m.large == 2, suit(S::Large(2)))]); a.between(pen, l, at, w);
            at += a.switch(pen, [l, at + 2.0, w], icons::WAIT, "ให้ขยับน้อยลง", still, suit(S::Still(!still))) - 1.0; at += a.means(pen, [l + 48.0, at, w - 122.0], "ภาพเคลื่อนไหวที่มีไว้สวยอย่างเดียวจะอยู่นิ่ง") + 12.0; at
        })
    }
    fn means(&self, pen: &mut Pen, [x, y, w]: [f32; 3], t: &'static str) -> f32 { let c = self.tone(); pen.text(x, y, self.tr(t), None, Look { size: 13.5, lead: 1.42, max: w, ..Look::default() }, c.soft, 1.0)[1] }
    /// How you stand with everybody, and what that means.
    pub(super) fn how_you_stand(&mut self, pen: &mut Pen, at: [f32; 3]) -> f32 {
        let (now, roams) = (self.mine.yours.stands, self.mine.yours.roams); self.on_a_card(pen, at, &mut |a, pen, [l, y, w]| { let v: Vec<_> = STANDS.iter().enumerate().map(|(k, s)| (s.1, k == now, Act::Desk(Do::Stand(k)))).collect(); let mut at = a.ways_to_be(pen, [l, y, w], icons::PEOPLE_LINE, "คนอื่นเห็นว่าคุณ", &v); if !STANDS[now].2.is_empty() { at += a.means(pen, [l + 14.0, at + 2.0, w - 28.0], STANDS[now].2) + 14.0; }
            // (only whoever is seen at all can be seen there)
            if now == 0 && let Some(on) = roams { a.between(pen, l, at, w); at += a.switch(pen, [l, at + 2.0, w], icons::EYE, "ให้เพื่อนเห็นตอนอยู่ในห้องเขา", on, Act::Desk(Do::Roam(!on))) - 1.0; at += a.means(pen, [l + 48.0, at, w - 122.0], "ชื่อคุณขึ้นในห้องเขาตอนที่คุณเปิดดูอยู่ เจ้าของห้องเห็นคนเดียว และหายไปเมื่อคุณออกมา") + 12.0; } at })
    }
    /// The shell says whether this device may tell of anything.
    pub fn may_notify(&mut self, may: Bell) { if self.bell != may { self.bell = may; self.web.rev += 1; self.stir(); } }
    /// Nobody is ever asked for it out of nothing: only somebody who pressed a line that says what it is for.
    pub(super) fn bell_on(&mut self) { self.asks.extend(match self.bell { Bell::Ask => [Ask::Notify, Ask::Tick], Bell::No => [Ask::Allow { what: "bell" }, Ask::Tick], _ => return }); }
    /// That line. Gives back how high it is: nothing where there is nothing to turn on.
    pub(super) fn bell_line(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], t: &'static str) -> f32 {
        if self.bell != Bell::Ask { return 0.0; } let t = self.tr(t); self.on_a_card(pen, [x, y, w], &mut |a, pen, [l, y, w]| { a.desk_on(pen, [l, y, w, 48.0], icons::BELL_LINE, t, "", Act::Bell, false); y + 48.0 }) - y
    }
    /// What one is told of.
    pub(super) fn bell_page(&mut self, pen: &mut Pen, [l, y, w]: [f32; 3]) -> f32 {
        let mut at = y; if self.bell == Bell::Ask { at += self.bell_line(pen, [l, at, w], "ให้เครื่องนี้แจ้งเตือน") + 18.0; } else if self.bell == Bell::No { at = self.rows(pen, [l, at, w], &[(icons::BELL_LINE, self.tr("เปิดในการตั้งค่าของเครื่อง").to_string(), String::new(), Act::Bell, true)], true) - 2.0; at += self.means(pen, [l + 4.0, at, w - 8.0], "ตอนนี้เครื่องนี้ไม่ให้ Warren แจ้งเตือน") + 24.0; }
        let off = self.mine.yours.hush.clone().unwrap_or_default(); let c = self.tone();
        for (from, to, head, foot) in [(0, 3, "เด้งขึ้นมาตอนที่ไม่ได้เปิด Warren อยู่", "ปิดแล้วทุกอย่างยังอยู่ที่เดิม แค่ไม่เด้งและไม่มีเสียง ถ้าอยากเงียบแค่แชทเดียว ปิดเสียงได้ในแชทนั้น"), (3, 6, "ขึ้นในกระดิ่ง", "คำขอเป็นเพื่อนขึ้นเสมอ เพราะรอคำตอบจากคุณ")] {
            let t = self.tr(head); self.label(pen, [l + 4.0, at + 2.0, w - 8.0], t, 13.5, true, c.soft); at += 30.0;
            let v: Vec<_> = (from..to).map(|k| (TOLD[k].1, TOLD[k].2, !off.iter().any(|h| h == TOLD[k].0), Act::Desk(Do::Told(k)))).collect(); at = self.switches(pen, [l, at, w], &v) - 2.0; at += self.means(pen, [l + 4.0, at, w - 8.0], foot) + 24.0;
        }
        let t = self.tr("ในแชท"); self.label(pen, [l + 4.0, at + 2.0, w - 8.0], t, 13.5, true, c.soft); at += 30.0; let on = !self.nudges.off; at = self.switches(pen, [l, at, w], &[(icons::NUDGE, "แชทสั่นตอนมีคนสะกิด", on, Act::Desk(Do::Shakes(!on)))]) - 2.0; at += self.means(pen, [l + 4.0, at, w - 8.0], "ปิดแล้วเห็นแค่ข้อความว่าใครสะกิด") + 24.0;
        at - 12.0
    }
    /// Where one is signed in.
    pub(super) fn logins_page(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let Some(list) = self.mine.yours.logins.clone() else { let why = self.mine.unread; return y + self.not_yet(pen, [x, y, w], why, Act::Desk(Do::Again(settings::Set::Logins))); };
        let mut at = self.on_a_card(pen, [x, y, w], &mut |a, pen, [l, y, w]| { let c = a.tone(); let mut at = y; for (k, o) in list.iter().enumerate() {
            if k > 0 { pen.flat([l + 14.0, at - 0.5, w - 28.0, 1.0], c.line, 0.0, 0, 0.0, None); } let t = a.tr("ให้ออก"); let tw = if o.here { 0.0 } else { a.long(pen, t, 13.0, true) + 30.0 }; let lw = w - 36.0 - tw; let name = match o.via.as_str() { "" if o.here => a.tr("เครื่องนี้"), "ios" => a.tr("Warren บน iPhone"), "mac" => a.tr("Warren บน Mac"), "windows" => a.tr("Warren บน Windows"), "other" => a.tr("แอปที่คนอื่นทำ"), "web" => a.tr("เบราว์เซอร์"), "" => a.tr("เครื่องหนึ่ง"), v => v }.to_string();
            let when = if o.here { a.tr(if o.via.is_empty() { "ใช้อยู่ตอนนี้" } else { "เครื่องนี้" }).to_string() } else { format!("{} {}", a.tr("ใช้ครั้งล่าสุด"), a.ago(o.at)) }; a.label(pen, [l + 14.0, at + 10.0, lw], &name, 15.0, true, c.ink); a.label(pen, [l + 14.0, at + 32.0, lw], &when, 13.0, false, c.soft);
            if !o.here { let b = [l + w - tw - 10.0, at + 14.0, tw, 32.0]; pen.flat(b, c.paper, 16.0, 0, 0.0, None); a.glow(pen, b, 16.0); pen.text(b[0] + tw / 2.0, b[1] + 6.8, t, None, Look { size: 13.0, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); a.hot(pen, [b[0] - 6.0, at + 6.0, tw + 12.0, 48.0], Act::Desk(Do::There(Some(k)))); } at += 60.0;
        } at });
        if list.len() > 2 { let t = self.tr("ให้ออกทุกเครื่อง ยกเว้นเครื่องนี้"); self.button(pen, [x, at, w, 46.0], t, false, true, Act::Desk(Do::There(None))); at += 58.0; }
        at += self.means(pen, [x + 4.0, at, w - 8.0], "ถ้ามีเครื่องที่ไม่ใช่ของคุณ ให้ออกแล้วเปลี่ยนรหัสผ่านด้วย"); at + 12.0
    }
}
