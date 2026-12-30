//! A crew before there is one. Whoever is in none, or makes a new one, looks at one that is alive: the real front of a crew with its talks, its stories,
//! what hangs on its board and a film three of them are at. What is typed and chosen beside it is done to it at once, its name and its year; and the one
//! that is made then is the one that was looked at, without its people: they were made up, and that stands on it the whole time.
//!
//! It is an app inside this one (`Before::app`) with a house nobody lives in, drawn by the same lines that draw a crew (crews.rs): whatever a crew becomes,
//! this is too. Nothing of it is ever found, counted, kept or sent among what is real. While it is drawn or pressed it has this app's pictures, its
//! clock and the pointer (`lend`); nothing else goes from one to the other, but what is said about it (`before_does`).
use super::{bar::solid, chats::clear, crews::{Do, Form}, era::ERAS, suit::held, *};
use crate::{data::{Mark, Standing, Talk}, say::Lang};
use serde_json::json;

/// The same in Thai and in English. It is what people say, and none of the app's own words (say.rs).
type Both = (&'static str, &'static str);
/// Who is in it: the name of their picture, what they are called, the year they wear, how far they turned its colours.
const FOLK: [(&str, &str, &str, f32); 9] = [("max", "mAx_attack", "2007", -0.6), ("kittie", "xX kittie Xx", "2007", 0.0), ("yuki", "ゆき", "2009", 0.0), ("earn", "pale static", "2014", 0.0), ("fon", "fon", "2011", 0.0), ("jay", "jaydee", "2020", 0.0), ("luna", "luna2k", "2001", 0.0), ("raven", "Raven", "1998", 0.0), ("non", "not sleeping", "2016", 0.0)];
const NAME: Both = ("ดาดฟ้าบ้านแม็ก", "max's rooftop");
const ABOUT: Both = ("ใครขึ้นมาก่อนเปิดไฟ ใครลงคนสุดท้ายปิด", "First one up turns the lights on. Last one down turns them off");
/// What is said in it: who, how many minutes ago, what, and an emoji under it with how many put it there.
type Line = (&'static str, i64, Both, Option<(&'static str, u32)>);
/// Its talks: what each is called, who stands in it, what was said.
const TALKS: [(&str, Both, &[&str], &[Line]); 4] = [
    ("play", ("คุยเล่น", "hanging out"), &["kittie", "yuki", "max"], &[("max", 74, ("ใครเอากุญแจดาดฟ้าไป", "who has the key to the roof"), None), ("kittie", 73, ("อยู่ในรองเท้าเธอ", "it's in your shoe"), None), ("max", 73, ("ทำไมมันไปอยู่ในรองเท้า", "why is it in my shoe"), None), ("kittie", 72, ("จะได้ไม่หาย", "so it doesn't get lost"), Some(("😂", 5))), ("earn", 21, ("มาม่าได้แล้วนะ มีหกถ้วย คนเก้าคน", "noodles are ready. six bowls, nine of us"), None), ("yuki", 20, ("เก็บไว้ให้ด้วย!! ถึงปากซอยแล้ว", "save me one!! i'm at the corner"), None)]),
    ("film", ("หนังคืนนี้", "tonight's film"), &["jay", "non", "fon"], &[("jay", 34, ("เรื่องนี้ไม่มีใครพูดเลยเหรอ", "does nobody talk in this one"), None), ("non", 33, ("ไฟพูดอยู่ ตั้งใจฟัง", "the fire is talking. listen"), Some(("🔥", 4))), ("fon", 12, ("อย่าเพิ่งบอกตอนจบนะ", "don't tell me how it ends"), None)]),
    ("song", ("เพลงวนๆ", "on repeat"), &["raven"], &[("raven", 160, ("แผ่นนี้รอบที่เก้าของวันนี้", "ninth time through this record today"), None), ("fon", 158, ("ข้างหลังดีกว่า พลิกเลย", "side b is better, turn it over"), Some(("🎧", 3)))]),
    ("plan", ("นัดกัน", "plans"), &[], &[("max", 300, ("เสาร์นี้ทุ่มนึง ใครมาบ้าง", "saturday at seven, who's in"), Some(("🙋", 7))), ("luna", 296, ("ถ้าฝนไม่ตก", "if it doesn't rain"), None), ("earn", 295, ("ฝนตกก็มา", "if it does, too"), None)])];
/// What is said while one looks: when that is, in seconds, and then as above. After the last of them nothing goes on by itself.
const LIVE: [(f32, &str, &str, Both); 3] = [(2.2, "play", "kittie", ("แพนด้าบนขอบหน้าต่างของใคร", "whose panda is that on the window sill")), (5.4, "play", "max", ("เขาอยู่มาก่อนเราอีก", "he was here before any of us")), (9.0, "film", "jay", ("โอ๊ย ฟืนหมดแล้ว", "oh no, they're out of wood"))];
/// What hangs on its board: who, minutes ago, what was said, the photos, how many liked it, what was said under it.
type Hung = (&'static str, i64, Both, &'static [&'static str], &'static [&'static str], &'static [(&'static str, i64, Both)]);
const BOARD: [Hung; 5] = [
    ("kittie", 46, ("ใครลืมไว้ มีคนเอาผ้ามาบังแดดให้ด้วย", "somebody left him here. somebody else hung a curtain up for him"), &["era/c_panda.jpg"], &["max", "yuki", "earn", "luna", "fon", "non"], &[("max", 40, ("ไม่ได้ลืม เขาเฝ้าบ้าน", "nobody left him. he's on guard"))]),
    ("luna", 380, ("ไฟดวงซ้ายซ่อมแล้วนะ ห้ามเอาผ้าไปแขวนอีก", "the left light works again. nobody hang laundry on it"), &[], &["max", "raven", "kittie"], &[("kittie", 371, ("ขอโทษแทนถุงเท้า", "sorry on behalf of my socks"))]),
    ("earn", 1460, ("มื้อเย็นตอนตีหนึ่ง", "dinner, one in the morning"), &["era/c_bowl.jpg"], &["yuki", "non", "jay", "kittie"], &[("yuki", 1450, ("ไม่รอกันเลยยย", "you didn't waittt"))]),
    ("yuki", 2900, ("วันนี้สั่งสองถ้วย ไม่แบ่ง", "ordered two today. not sharing"), &["era/parfait.jpg"], &["luna", "kittie", "earn"], &[]),
    ("fon", 4300, ("ใครหูว่าง มาฟังอันนี้หน่อย", "free ears, over here please"), &["era/c_phones.jpg"], &["raven", "jay"], &[("raven", 4290, ("ได้ยินแล้ว เอาอีก", "heard it. again"))])];
/// Its stories: who, minutes ago, the picture, the words, on which ground.
const TOLD: [(&str, i64, &str, Both, u8); 5] = [("max", 210, "era/c_steps.jpg", ("ขึ้นมาเร็ว ลมดี", "come up, there's wind"), 0), ("jay", 150, "scene/rain-window", ("ฝั่งนี้ตกแล้ว", "raining over here"), 0), ("yuki", 96, "era/parfait.jpg", ("ถ้วยที่สอง", "number two"), 0), ("earn", 52, "", ("ใครมีผ้าห่มเหลือ\nขอผืนนึง", "spare blanket,\nanyone"), 5), ("non", 17, "era/lamp.jpg", ("ถึงบ้านแล้ว ใครถึงแล้วบ้าง", "home. who else is"), 0)];
/// Whoever wears no year yet is shown it in this one.
const FIRST: &str = "2001";

pub(super) struct Before { app: Box<App>, /// what can be pressed on it, by the numbers this app's own hits have for it
    acts: Vec<Act>, /// how much of `LIVE` was said; the language it speaks; the name, the words and the year it has on
    said: usize, lang: Lang, wears: (String, String, usize) }

/// Which of ours is one of its panes, and which of its own that is.
const PANES: [Pane; 3] = [Pane::Crew(0), Pane::Doors, Pane::Talk(To::Many(0))];
fn ours(p: Pane) -> Option<Pane> { match p { Pane::Crew(_) => Some(Pane::Before(0)), Pane::Doors => Some(Pane::Before(1)), Pane::Talk(_) => Some(Pane::Before(2)), _ => None } }

/// A talk is called as the server would call it: what goes on in it is shown only then.
fn talk(id: &str) -> String { format!("0190bef0-0000-7000-8000-{:012x}", TALKS.iter().position(|t| t.0 == id).unwrap_or(0) + 1) }

fn house(lang: Lang, me: Room, now: i64) -> House {
    let say = |b: Both| (if lang == Lang::Thai { b.0 } else { b.1 }).to_string(); let at = |ago: i64| now - ago * 60_000; let crew = || "c-before".to_string(); let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut rooms = vec![me]; rooms.extend(FOLK.iter().map(|(id, name, year, hue)| Room { id: id.to_string(), name: name.to_string(), handle: id.to_string(), face: format!("era/c_{id}.jpg"), here: true, bond: Bond::Friend, era: Some(Wear { id: year.to_string(), hue: *hue, ..Wear::default() }), ..Room::default() })); rooms.push(Room { id: crew(), crew: true, ..Room::default() });
    let groups = TALKS.iter().map(|(id, name, _, lines)| Group { id: talk(id), name: say(*name), crew: crew(), look: format!("@{}", crew()), talk: lines.iter().map(|(by, ago, t, mark)| Msg { by: by.to_string(), when: at(*ago), text: say(*t), marks: mark.iter().map(|(e, n)| Mark { e: e.to_string(), n: *n, me: false }).collect(), ..Msg::default() }).collect(), ..Group::default() }).collect();
    let talks = TALKS.iter().map(|(id, _, here, _)| Talk { id: talk(id), mine: true, here: ids(here), ..Talk::default() }).collect(); let me = Standing { can: vec!["post".into()], notify: "mentions".into(), ..Standing::default() };
    let posts = BOARD.iter().map(|(by, ago, t, photos, hearts, notes)| Post { by: by.to_string(), when: at(*ago), text: say(*t), photos: ids(photos), hearts: ids(hearts), likes: hearts.len() as u32, said: notes.len() as u32, notes: notes.iter().map(|(by, ago, t)| Msg { by: by.to_string(), when: at(*ago), text: say(*t), ..Msg::default() }).collect(), crew: crew(), ..Post::default() }).collect();
    let stories = TOLD.iter().map(|(by, ago, photo, t, look)| Story { by: by.to_string(), when: at(*ago), photo: (!photo.is_empty()).then(|| photo.to_string()), text: say(*t), look: *look, crews: vec![crew()], apart: true, ..Story::default() }).collect();
    House { rooms, groups, posts, stories, crews: vec![Crew { id: crew(), join: "invite".into(), owner: "max".into(), many: FOLK.len() as u32, here: 6, faces: ids(&["max", "kittie", "yuki", "earn", "fon"]), talks, me: Some(me), ..Crew::default() }], ..House::default() }
}

#[cfg(test)] impl Before { pub(super) fn beats(&self) -> bool { self.app.beat().is_some() } }
impl App {
    /// Is it what one looks at now? On its own page, or in place of all crews while there are none: not yours, and not anybody's who asked you in.
    pub(super) fn before_on(&self) -> bool { self.cover.to == 1.0 && match self.place { Place::Keep(k, _) => k >= self.house.crews.len(), Place::Crews => self.no_crew_yet(), _ => false } }
    /// A form for a new one, as it begins: in the year one wears, and only for whoever is asked.
    pub(super) fn before_form(&mut self) { let own = self.house.rooms[0].era.as_ref().filter(|e| !e.starter).map(|e| e.id.clone()); let at = |id: &str| ERAS.iter().position(|k| k.0 == id); self.den.form = Form { year: own.and_then(|id| at(&id)).or_else(|| at(FIRST)).unwrap_or(0), join: 2, ..Form::default() }; }
    /// Nobody to talk to: no friend, no chat, and none on its way.
    pub(super) fn no_chat_yet(&self) -> bool { self.net.on() && self.chat.is_none() && self.mine.later.is_none() && !self.net.coming() && !self.far_any() && self.talks().is_empty() && !self.house.rooms.iter().skip(1).any(|r| r.bond == Bond::Friend) }
    fn before_new(&self) -> Before {
        let r = &self.house.rooms[0]; let me = Room { id: "me".into(), name: r.name.clone(), face: r.face.clone(), era: r.era.clone(), handle: r.handle.clone(), ..Room::default() }; let mut a = App::new(house(self.lang, me, self.now())); (a.place, a.under, a.together.can, a.den.shown) = (Place::Crew(0), Place::Crew(0), true, true); a.asks();
        // what they are at together, told the way the server tells it
        let who = |v: &[&str]| v.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>(); let title = if self.lang == Lang::Thai { "กองไฟกลางป่า 3 ชั่วโมง" } else { "Campfire in the woods, 3 hours" };
        a.show_seen(&talk("film"), &json!({ "n": 3, "who": who(&["jay", "non", "fon"]), "title": title, "src": "yt", "art": "scene/campfire" })); a.call_seen(&talk("play"), &json!({ "n": 3, "since": self.now() - 1_260_000, "who": who(&["kittie", "yuki", "max"]) }));
        Before { app: Box::new(a), acts: vec![], said: 0, lang: self.lang, wears: (String::new(), String::new(), usize::MAX) }
    }
    /// It gets this app's pictures, its clock and its pointer. Asked again it gives the pictures back.
    fn lend(&mut self, a: &mut App) {
        use std::mem::swap; swap(&mut self.photos, &mut a.photos); swap(&mut self.asked, &mut a.asked); swap(&mut self.wanted, &mut a.wanted); swap(&mut self.misses, &mut a.misses); swap(&mut self.ratios, &mut a.ratios); swap(&mut self.here, &mut a.here);
        a.clock(self.now(), self.tz); (a.dark, a.still, a.lang, a.stand, a.front, a.mouse, a.house.quiet) = (self.dark, self.still, self.lang, self.stand, self.front, self.mouse, self.house.quiet.min(1)); a.touch.on = self.touch.on; /* (what moves by itself comes to rest with the window it is in, and wakes with it) */ (a.stirred, a.woke) = (a.time - (self.time - self.stirred), a.time - (self.time - self.woke)); a.press = self.press.map(|p| Press { t: a.time - (self.time - p.t), ..p });
    }
    /// What was typed and chosen is on it.
    fn before_wears(&self, b: &mut Before) {
        let name = self.text("crew-name").trim().to_string(); let about = self.text("crew-about").trim().to_string(); let year = self.den.form.year.min(ERAS.len() - 1); if b.wears == (name.clone(), about.clone(), year) { return; } let thai = self.lang == Lang::Thai; let a = &mut b.app; let Some(i) = a.crew_room(0) else { return };
        // until it has a name of its own it is somebody's, with their picture and what they say of it
        let theirs = name.is_empty(); let r = &mut a.house.rooms[i]; r.name = if theirs { if thai { NAME.0 } else { NAME.1 }.into() } else { name.clone() }; r.face = if theirs { "era/c_road.jpg".into() } else { String::new() }; r.era = Some(Wear { id: ERAS[year].0.into(), ..Wear::default() });
        a.house.crews[0].about = if !about.is_empty() || !theirs { about.clone() } else { if thai { ABOUT.0 } else { ABOUT.1 }.into() }; a.stale[i] = true; a.web.rev += 1; b.wears = (name, about, year);
    }
    /// Draws it from the left edge of the window: `w` wide, from `y` to `foot`. What it can be typed in, when it can.
    fn before_shown(&mut self, pen: &mut Pen, [y, w, foot]: [f32; 3]) -> Option<Field> {
        let mut b = match self.den.before.take() { Some(b) if b.lang == self.lang => b, _ => { for n in 0..3 { self.rolls.remove(&Pane::Before(n)); } Box::new(self.before_new()) } }; self.before_wears(&mut b); self.lend(&mut b.app); let a = &mut *b.app; let was = a.wide();
        (a.w, a.top, a.h, a.full, a.foot, a.keys) = (w, y, foot - y, foot, 0.0, 0.0); a.safe = [if a.wide() { 0.0 } else { y - 12.0 }, 0.0]; a.corner = [0.0; 2]; if was != a.wide() { a.chat = None; } a.hits.clear(); a.rows.clear(); a.covers.clear(); a.reel.few.clear(); a.near.spots.clear(); (a.field, a.first) = (None, None); a.live = if self.live == "talk" { "talk" } else { "-" }; a.typing = self.typing && self.live == "talk";
        let panes = PANES.map(|p| if let (Pane::Talk(_), Some(to)) = (p, a.chat) { Pane::Talk(to) } else { p }); for p in panes { let o = ours(p).unwrap_or(p); a.rolls.insert(p, self.rolls.get(&o).copied().unwrap_or_default()); } a.touch.pull = self.touch.pull.and_then(|q| panes.iter().find(|p| ours(**p) == Some(q.k)).map(|p| { let mut q = q; q.k = *p; q }));
        let clip = held(pen, [0.0, y, w, foot - y]); a.crew(pen, 0, None); for p in panes { if let (Some(o), Some(r)) = (ours(p), a.rolls.get(&p)) { self.rolls.insert(o, *r); } }
        // that it is one to look at stands on it wherever one is in it, and over everything of theirs
        let t = self.tr("ตัวอย่าง"); let c = self.tone(); let tw = self.long(pen, t, 13.0, true) + 24.0; let r = if a.wide() { [crews::BESIDE - tw - 12.0, y + 14.0, tw, 28.0] } else if a.chat.is_some() { [w - tw - 54.0, y + post::HEAD / 2.0 - 14.0, tw, 28.0] } else { [w - tw - 12.0, y + 14.0, tw, 28.0] }; pen.flat(r, solid(c.ink), 14.0, 0, 0.0, None); pen.text(r[0] + 12.0, r[1] + 4.6, t, None, Look { size: 13.0, bold: true, ..Look::default() }, [c.paper[0], c.paper[1], c.paper[2]], 1.0); pen.clip = clip;
        let field = a.field.take().or_else(|| a.first.take().map(|f| f.1)).filter(|f| f.id == "talk"); a.field = field.clone(); let hits = std::mem::take(&mut a.hits); self.lend(&mut b.app); self.before_hits(&mut b, hits, [0.0, y, w, foot]); self.den.before = Some(b); field
    }
    /// What can be pressed on it can be pressed here, by its number, as far as it is seen.
    fn before_hits(&mut self, b: &mut Before, hits: Vec<Hit>, [x, y, r, d]: [f32; 4]) {
        for h in hits {
            let act = match h.act { Act::Nothing | Act::Panel => Act::Panel, Act::Pane(p) => match ours(p) { Some(p) => Act::Pane(p), None => continue }, act => { let n = b.acts.iter().position(|a| *a == act).unwrap_or_else(|| { b.acts.push(act); b.acts.len() - 1 }); Act::Crew(Do::Shown(n)) } };
            let q = [(h.c[0] - h.half[0]).max(x), (h.c[1] - h.half[1]).max(y), (h.c[0] + h.half[0]).min(r), (h.c[1] + h.half[1]).min(d)]; if q[2] > q[0] && q[3] > q[1] { self.hits.push(Hit { c: [(q[0] + q[2]) / 2.0, (q[1] + q[3]) / 2.0], half: [(q[2] - q[0]) / 2.0, (q[3] - q[1]) / 2.0], r: h.r, act }); }
        }
    }
    /// Something on it was pressed. Going about in it, saying something in a talk, a heart and a story are real enough; for anything else there has to be a crew,
    /// and that is said where one begins it.
    pub(super) fn before_does(&mut self, n: usize) {
        let Some(mut b) = self.den.before.take() else { return }; let Some(act) = b.acts.get(n).copied() else { self.den.before = Some(b); return }; self.lend(&mut b.app); let a = &mut *b.app; let mut writes = false;
        let done = match act {
            Act::Open(to @ (To::Many(_) | To::One(_))) => { a.chat = Some(to); a.menu = None; *a.house.unread_mut(to) = 0; self.rolls.remove(&Pane::Before(2)); true } Act::Looks | Act::Dye(..) => { a.act(act); true } Act::Back | Act::Crew(Do::To(_)) => { if a.chat.take().is_none() { self.rolls.remove(&Pane::Before(0)); } true }
            Act::Type("talk") | Act::Bar("talk") => { writes = true; true } Act::Reply(..) => { a.act(act); writes = true; true }
            Act::Crew(Do::Tale(..) | Do::All) | Act::Post(_) | Act::Step(_) | Act::Shut | Act::Like(_) | Act::Menu(..) | Act::React(..) | Act::Marked(..) | Act::Burst(..) | Act::Latest(_) | Act::Answered(..) | Act::NoReply | Act::Send => { a.act(act); true } _ => false };
        a.asks(); self.lend(&mut b.app); self.den.before = Some(b); self.asks.push(Ask::Tick); if writes { return self.write_soon("talk"); } if !done { self.before_shuts(); self.tell("นี่เป็นตัวอย่าง ตั้งแก๊งแล้วทำได้จริง"); self.write_in("crew-name"); }
    }
    pub(super) fn before_called(&self, n: usize) -> Option<String> { let b = self.den.before.as_ref()?; b.app.act_name(*b.acts.get(n)?) }
    /// Something was typed in one of its talks: it is said there, and nowhere else.
    pub(super) fn before_typed(&mut self, text: &str, done: bool) -> bool {
        if !self.before_on() || self.live != "talk" { return false; } let Some(mut b) = self.den.before.take() else { return false }; self.lend(&mut b.app); b.app.typed(text, done); b.app.asks(); self.lend(&mut b.app); self.den.before = Some(b); self.asks.push(Ask::Tick); true
    }
    /// The way out of whatever is open in it, first a story, then a talk. False when nothing is.
    pub(super) fn before_shuts(&mut self) -> bool { if !self.before_on() || self.over.is_some() || self.menu.is_some() || self.near.who.is_some() { return false; } let Some(b) = &mut self.den.before else { return false }; let a = &mut b.app; if self.typing && a.over.is_none() { return false; } if a.menu.take().is_some() {} else if a.over.is_some() { a.act(Act::Shut); a.asks(); } else if a.dyeing { a.dyeing = false; } else if a.chat.take().is_none() { return false; } self.asks.push(Ask::Tick); true }
    /// Time goes by in it too, for as long as it is looked at; nobody talks on while a story lies over it. False when nothing moves.
    pub(super) fn before_goes(&mut self, dt: f32) -> bool {
        if self.den.before.is_none() || !self.before_on() { return false; } let Some(mut b) = self.den.before.take() else { return false }; let all = self.still; let a = &mut *b.app; let mut on = a.tick(dt); if a.over.is_none() && !a.typing { while let Some((_, room, by, t)) = LIVE.get(b.said).filter(|l| all || a.time >= l.0) {
            let id = a.name_it(); if let Some(to) = a.where_is(&talk(room)) { let text = if b.lang == Lang::Thai { t.0 } else { t.1 }.to_string(); let when = a.now(); a.hear(to, Msg { id, when, by: by.to_string(), text, ..Msg::default() }); if a.chat == Some(to) { *a.house.unread_mut(to) = 0; } a.toast = None; } b.said += 1; on = true;
        } } a.asks(); on |= a.over.is_some(); self.den.before = Some(b); on
    }
    /// A story of theirs has the window to itself, as anybody's.
    pub(super) fn before_over(&mut self, pen: &mut Pen) {
        if !self.before_on() || self.den.before.as_ref().is_none_or(|b| b.app.over.is_none()) { return; } let Some(mut b) = self.den.before.take() else { return }; self.lend(&mut b.app); let a = &mut *b.app; let was = (a.w, a.top, a.h, a.full, a.foot, a.safe, a.corner);
        (a.w, a.top, a.h, a.full, a.foot, a.safe, a.corner) = (self.w, self.top, self.h, self.full, self.foot, self.safe, self.corner); a.hits.clear(); (a.field, a.first) = (None, None); a.lifted(pen); (a.field, a.first) = (None, None); let hits = std::mem::take(&mut a.hits); (a.w, a.top, a.h, a.full, a.foot, a.safe, a.corner) = was; self.lend(&mut b.app); let all = [0.0, 0.0, self.w, self.full]; self.before_hits(&mut b, hits, all); self.den.before = Some(b); (self.field, self.first) = (None, None);
    }

    // ---- the place: it, and what is done to it
    /// All of what lies between `top` and `foot`: a crew one could have, and beside it (under it, on a phone) what makes it one's own. `alone`: there is no other crew, and here one also finds one.
    pub(super) fn before_place(&mut self, pen: &mut Pen, top: f32, alone: bool) {
        let w = self.w; let c = self.tone(); if alone && self.den.before.is_none() { self.before_form(); } if self.makes_beside() {
            let side = (w - 760.0).min(SIDE); let x = w - side; let looks = alone && !self.text("crew-find").trim().is_empty(); let field = if looks { self.found_page(pen, [0.0, top, x, self.h], false); None } else { self.before_shown(pen, [top, x, top + self.h]) };
            pen.flat([x, top, side, self.h], c.paper, 0.0, 0, 0.0, None); pen.flat([x, top, 1.0, self.h], c.line, 0.0, 0, 0.0, None); self.make_beside(pen, [x, top, side, self.h], alone); if let Some(f) = field { self.offer("talk", f); } return;
        }
        // under it: a sheet of the app's own, as high as what is on it. While its name is typed there is only that, right over the keys; and so it is while a talk is read
        let writes = self.typing && self.live == "talk"; let up = self.keys > self.foot; let base = if up { self.full - self.keys } else { self.full - if self.wide() { 0.0 } else { self.foot } }; let talks = self.den.before.as_ref().is_some_and(|b| b.app.chat.is_some()); let small = up || talks || base - top < 430.0; let wrong = if self.den.wrong.is_some() { 24.0 } else { 0.0 }; let high = if writes { 0.0 } else if self.wide() { 92.0 + wrong } else if small { 78.0 + wrong } else { 176.0 + if alone { 38.0 } else { 0.0 } }; let edge = base - high;
        let field = self.before_shown(pen, [top, w, edge + /* (where one writes stands above the sheet, all of it) */ if writes || talks { 0.0 } else { ROUND }]); if !writes { self.make_under(pen, [0.0, edge, w, high], if up { base } else { self.full }, small, alone); } if let Some(f) = field { self.offer("talk", f); }
    }
    /// Is there room for a column beside it?
    pub(super) fn makes_beside(&self) -> bool { self.wide() && self.w >= ROOMY }
    /// The sheet under it on a phone, and along the foot of a window that is not wide enough for a column.
    fn make_under(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4], end: f32, small: bool, alone: bool) {
        let c = self.tone(); self.shade(pen, [x, y, w, h], ROUND); pen.flat([x, y, w, end - y + ROUND], c.paper, ROUND, 0, 0.0, None); self.mark(true, [x + w / 2.0, (y + end) / 2.0], [w / 2.0, (end - y) / 2.0], 0.0, Act::Panel); let (l, inner) = (x + 14.0, w - 28.0); let mut at = y + 14.0;
        let t = self.tr(if self.den.busy { "รอแป๊บนึง..." } else { "ตั้งแก๊งนี้" }); let bw = self.long(pen, t, 14.5, true) + 36.0; let red = clear(chats::hex3(bar::RED), c.paper); let wrong = self.den.wrong.map(|t| self.tr(t)); if let Some(t) = wrong.filter(|_| small || self.wide()) { self.label(pen, [l + 2.0, at - 2.0, inner - 4.0], t, 14.5, true, red); at += 24.0; } if self.wide() { let nw = (inner * 0.3).min(300.0); self.box_for(pen, "crew-name", "ชื่อแก๊งของคุณ", false, [l, at + 7.0, nw, 50.0]); let fw = if alone { 46.0 } else { 0.0 }; self.years_tray(pen, [l + nw + 18.0, at, inner - nw - bw - 36.0 - fw]); if alone { self.knob(pen, [l + inner - bw - 26.0, at + 32.0], icons::SEARCH, 21.0, c.ink, Act::Crew(Do::Find)); } self.button(pen, [l + inner - bw, at + 8.0, bw, 48.0], t, true, !self.den.busy, Act::Crew(Do::Save)); return; }
        if !small { let t = wrong.unwrap_or(self.tr("ตั้งชื่อ เลือกปี แล้วแก๊งนี้เป็นของคุณ")); self.label(pen, [l + 2.0, at, inner - 4.0], t, 15.5, true, if wrong.is_some() { red } else { c.ink }); at += 32.0; }
        self.box_for(pen, "crew-name", "ชื่อแก๊งของคุณ", false, [l, at, inner - bw - 8.0, 50.0]); self.button(pen, [l + inner - bw, at + 1.0, bw, 48.0], t, true, !self.den.busy, Act::Crew(Do::Save)); at += 62.0; if small { return; } self.years_tray(pen, [l, at, inner]); at += 68.0;
        if alone { /* (it could not be asked whether there are others: that is said here, and asked again from here) */ let why = self.crew_unread(usize::MAX, None); let (t, sign, act) = match why { Some(t) => (self.then(self.tr(t), self.tr("ลองอีกครั้ง")), icons::AGAIN, Act::Crew(Do::Again(usize::MAX, None))), None => (self.tr("หาแก๊ง หรือมีลิงก์ชวน").to_string(), icons::SEARCH, Act::Crew(Do::Find)) }; let t = self.fit(pen, &t, Look { size: 14.0, ..Look::default() }, inner - 60.0); let tw = self.long(pen, &t, 14.0, false); pen.icon([l + 11.0, at + 17.0], sign, 16.0, c.soft, 1.0); pen.text(l + 26.0, at + 7.0, &t, None, Look { size: 14.0, ..Look::default() }, c.soft, 1.0); pen.icon([l + 36.0 + tw, at + 17.0], icons::NEXT, 13.0, c.soft, 1.0); self.hot(pen, [l - 6.0, at - 3.0, tw + 60.0, 42.0], act); }
    }
    /// The years one beside the other, as many as there are: what there is no room for is pulled in from the side.
    fn years_tray(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) {
        let gap = 8.0; let n = ERAS.len() as f32; let cw = ((w - gap * (n - 1.0)) / n).floor().max(54.0); let all = n * (cw + gap) - gap; let end = (all - w).max(0.0); let e = if end > 0.0 { 14.0 } else { 4.0 }; let r = [x - e, y - 4.0, w + e * 2.0, 74.0]; self.hot(pen, r, Act::Pane(Pane::Before(3))); let slid = self.roll(Pane::Before(3), end); let clip = held(pen, r);
        for k in 0..ERAS.len() { let q = [x + k as f32 * (cw + gap) - slid, y, cw, 40.0]; if q[0] < r[0] + r[2] && q[0] + cw > r[0] { self.one_year(pen, 0, k, q, 10.0); } } pen.clip = clip;
    }
    /// The column beside it: the same, with who may come in, and the crews there are.
    fn make_beside(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4], alone: bool) {
        let c = self.tone(); self.hot(pen, [x, y, w, h], Act::Pane(Pane::Keep)); let slid = self.rolled(Pane::Keep); let clip = held(pen, [x, y, w, h]); let (l, inner) = (x + 24.0, w - 48.0); let mut at = y + 26.0 - slid;
        // whoever asked you in, and a door that is open, is real: it stands over what one could make oneself
        if alone && let Some((k, _)) = self.asked_in() { at += self.asked_flag(pen, k, [l, at, inner]) + 26.0; } let open = if alone { self.doors_open() } else { vec![] }; if !open.is_empty() { let t = self.tr("ประตูเปิดอยู่"); self.label(pen, [l, at, inner], t, 18.0, true, c.ink); at = self.flags(pen, &open, [l, at + 34.0, inner]) + 4.0; }
        at += pen.text(l, at, self.tr("ตั้งแก๊งของคุณ"), None, Look { size: 24.0, bold: true, max: inner, ..Look::default() }, c.ink, 1.0)[1] + 4.0; at += pen.text(l, at, self.tr("ตั้งชื่อ เลือกปี แล้วแก๊งนี้เป็นของคุณ"), None, Look { size: 14.5, lead: 1.42, max: inner, ..Look::default() }, c.soft, 1.0)[1] + 16.0;
        self.box_for(pen, "crew-name", "ชื่อแก๊งของคุณ", false, [l, at, inner, 50.0]); at += 64.0; at += self.every_year(pen, None, [l, at, inner]) + 6.0; at += self.how_in(pen, [l, at, inner]) + 4.0; at += self.save_row(pen, [l, at, inner], "ตั้งแก๊งนี้") + 16.0;
        at += pen.text(l + 2.0, at, self.tr("คนและข้อความในตัวอย่างแต่งขึ้น แก๊งของคุณเริ่มที่คุณกับเพื่อน"), None, Look { size: 13.0, lead: 1.42, max: inner - 4.0, ..Look::default() }, c.soft, 1.0)[1] + 20.0;
        if alone { pen.flat([l, at, inner, 1.0], c.line, 0.0, 0, 0.0, None); at += 18.0; self.finder(pen, "crew-find", "หาแก๊ง หรือวางลิงก์ชวน", [l, at, inner]); at += 54.0; if let Some(why) = self.crew_unread(usize::MAX, None) { at += self.not_yet(pen, [l, at - 18.0, inner], Some(why), Act::Crew(Do::Again(usize::MAX, None))); } } self.roll(Pane::Keep, at + slid - y - h + 10.0); pen.clip = clip;
    }
    /// What the shell and the tests want to know: what stands in a talk of it.
    #[cfg(test)] pub(super) fn before_house(&self) -> Option<&House> { self.den.before.as_ref().map(|b| &b.app.house) }
    #[cfg(test)] pub(super) fn before_open(&self) -> bool { self.den.before.as_ref().is_some_and(|b| b.app.over.is_some()) }
    #[cfg(test)] pub(super) fn before_act(&self, f: impl Fn(&Act) -> bool) -> Option<Act> { let b = self.den.before.as_ref()?; b.acts.iter().position(f).map(|n| Act::Crew(Do::Shown(n))) }
}
/// From here on there is room for a column beside it, and for the crew to stand as on a wide window; how wide that is at most; how round the sheet is that lies under it otherwise.
const ROOMY: f32 = 1080.0;
const SIDE: f32 = 344.0;
const ROUND: f32 = 22.0;
