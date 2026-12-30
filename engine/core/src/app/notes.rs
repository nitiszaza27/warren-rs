//! What happened to you. None of it is kept here: the server reads it anew every time (docs/api.md §15), so what was taken back
//! is gone from it too. The page is the app's own, whoever is signed in. What is loud on it are pieces of whoever did something: their
//! sticker on all of it, and on what is new their cloth, their name on its label and what they said in their bubble.
use super::{net::{Want, all, media, n, plain, s}, suit::Suit, *};
use serde_json::{Value, json};

/// One thing that happened, and everybody who did it: all hearts on one post are one.
#[derive(Clone, Default)]
pub(super) struct Bit { pub id: String, pub kind: String, who: Vec<usize>, n: u32, at: i64, pub new: bool, text: String, /// the post it is about: which, its first picture, what it says
    post: Option<(String, String, String)>, /// (which, what it is called); a talk there: (which, what it is called)
    crew: Option<(String, String)>, room: Option<(String, String)>, rank: String }
#[derive(Default)]
pub(super) struct News { pub list: Vec<Bit>, /// how many you have not looked at: the server counts
    pub new: u32, /// it is on its way; there is nothing older; what is here may not be all there is, and when it is asked for again
    asked: bool, end: bool, stale: bool, again: i64, came: bool, /// you were told that you have seen it
    seen: bool, /// a post that is on its way, to be opened
    going: Option<String> }
/// How long it waits after there was no answer.
const AGAIN: i64 = 8_000;

impl App {
    pub(super) fn news_n(&self) -> u32 { if self.net.on() { self.news.new } else { 0 } }

    // ---- what the server says
    fn bit(&mut self, v: &Value) -> Bit {
        let who = all(v, "who").iter().map(|u| self.meet(u)).collect(); let two = |k: &str| v[k].is_object().then(|| (s(&v[k], "id").to_string(), plain(s(&v[k], "name"))));
        Bit { id: s(v, "id").into(), kind: s(v, "kind").into(), who, n: n(v, "n").max(0) as u32, at: n(v, "at"), new: v["new"] == true, text: plain(s(v, "text")), post: v["post"].is_object().then(|| { let p = &v["post"]; (s(p, "id").into(), media(s(p, "still"), 160, None), plain(s(p, "text"))) }), crew: two("crew").or_else(|| two_of(&v["post"]["crew"])), room: two("room"), rank: plain(s(&v["rank"], "name")) }
    }
    /// The first screen says how many there are. What they are is asked for when somebody looks.
    pub(super) fn news_are(&mut self, d: &Value) { if d.is_object() { self.news.new = n(d, "new").max(0) as u32; self.news.stale = true; self.news.again = 0; } }
    /// Something happened just now, or more of something that already stood there: then it goes on top.
    pub(super) fn news(&mut self, d: &Value) {
        let b = self.bit(&d["note"]); if b.id.is_empty() { return; } self.people_of(b.who.clone()); self.asks.push(Ask::Tick); self.news.new = n(d, "new").max(0) as u32; self.news.seen = false; if self.news.came { self.news.list.retain(|o| o.id != b.id); self.news.list.insert(0, b); }
    }
    pub(super) fn news_seen(&mut self, d: &Value) { self.asks.push(Ask::Tick); self.news.new = n(d, "new").max(0) as u32; if !self.at_news() { let at = n(d, "at"); for b in &mut self.news.list { b.new &= b.at > at; } } }
    pub(super) fn news_came(&mut self, older: bool, ok: bool, v: &Value) {
        self.news.asked = false; self.asks.push(Ask::Tick); if !ok { self.news.again = self.now() + AGAIN; return; } let list: Vec<Bit> = all(v, "notes").iter().map(|b| self.bit(b)).collect(); self.people_of(list.iter().flat_map(|b| b.who.clone()).collect::<HashSet<_>>().into_iter().collect());
        if older { self.news.end = list.is_empty(); for b in list { if !self.news.list.iter().any(|o| o.id == b.id) { self.news.list.push(b); } } return; }
        // (what was new when they came here stays so until they leave)
        let fresh: HashSet<String> = if self.news.seen { self.news.list.iter().filter(|b| b.new).map(|b| b.id.clone()).collect() } else { HashSet::new() }; self.news.list = list; for b in &mut self.news.list { b.new |= fresh.contains(&b.id); } (self.news.new, self.news.stale, self.news.came, self.news.end) = (n(v, "new").max(0) as u32, false, true, self.news.list.is_empty());
    }
    /// One of every kind, by the people of the sample house, half of them new: for the tests and for looking at it (nobody is signed in there).
    #[cfg(any(test, feature = "trial"))] pub fn news_here(&mut self) {
        let post = |k: usize| { let p = &self.house.posts[k]; Some((p.id.clone(), p.photos.first().cloned().unwrap_or_default(), p.text.clone())) }; let crew = self.house.crews.first().map(|c| c.id.clone()).map(|id| { let name = self.house.find(&id).map_or(String::new(), |i| self.name(i)); (id, name) }); let still = self.house.posts.iter().position(|p| !p.photos.is_empty()).unwrap_or(0); let words = self.house.posts.iter().position(|p| p.photos.is_empty()).unwrap_or(0); let now = self.now();
        let all = [("like", vec![1, 3, 4], "", post(still)), ("comment", vec![2], suit::trial::SAID[0], post(still)), ("asks", vec![4], "", None), ("wall", vec![5], suit::trial::SAID[1], None), ("reply", vec![1], suit::trial::SAID[2], post(words)), ("friend", vec![3], "", None), ("named", vec![2], suit::trial::SAID[3], post(words)), ("top", vec![5], "", None), ("crew_ask", vec![4], "", None), ("crew_in", vec![1], "", None), ("crew_rank", vec![2], "", None), ("crew_post", vec![3], suit::trial::SAID[4], None)];
        self.news.list = all.into_iter().enumerate().map(|(n, (kind, who, text, post))| Bit { id: format!("n{n}"), kind: kind.into(), n: who.len() as u32, who, at: now - 60_000 * (1 + 7 * n as i64 * n as i64), new: n < 5, text: text.into(), post, crew: crew.clone().filter(|_| kind.starts_with("crew")), room: None, rank: suit::trial::SAID[5].into() }).collect(); (self.news.came, self.news.end) = (true, true); if let Some(r) = self.house.rooms.get_mut(4) { r.bond = Bond::Asks; }
    }
    /// The same over and over, for `n` of them over some weeks: what a long page of them is like.
    #[cfg(any(test, feature = "trial"))] pub fn news_many(&mut self, n: usize) {
        self.news_here(); let first = self.news.list.clone(); let from = first.last().map_or(0, |b| b.at); self.news.list.extend((0..n.saturating_sub(first.len())).map(|k| { let b = &first[k % first.len()]; Bit { id: format!("m{k}"), at: from - 3_600_000 * (1 + k as i64) * 2, new: false, ..b.clone() } }));
    }
    /// Without what is about a post of yours: that has your paper round it.
    #[cfg(test)] pub(super) fn news_only_theirs(&mut self) { self.news.list.retain(|b| b.post.is_none()); }
    #[cfg(feature = "trial")] pub fn news_long(&mut self) { self.news_many(600); self.show(Place::Notes); }
    /// And goes there; or there when nothing ever happened.
    #[cfg(feature = "trial")] pub fn news_shown(&mut self, some: bool) { if some { self.news_here(); } else { self.news.list.clear(); (self.news.came, self.news.end) = (true, true); } self.show(Place::Notes); }
    fn ask_news(&mut self, older: bool) {
        if self.news.asked || self.now() < self.news.again { return; } self.news.asked = true; let before = if older { self.news.list.last().map_or(String::new(), |b| format!("?before={}", b.at)) } else { String::new() }; self.call(Want::News { older }, "GET", &format!("/api/notes{before}"), None);
    }
    /// Something no longer belongs in it, or does again; its number changes with it.
    pub(super) fn news_again(&mut self) { if !self.net.on() { return; } self.news.stale = true; (self.news.again, self.news.asked) = (0, false); self.ask_news(false); }
    /// Are they looking at it, or at something that was opened from it?
    fn at_news(&self) -> bool { self.place == Place::Notes || self.trail.iter().any(|w| w.place == Place::Notes) }
    pub(super) fn news_on(&mut self) { if self.news.seen && !self.at_news() { self.news.seen = false; for b in &mut self.news.list { b.new = false; } self.rolls.remove(&Pane::Notes); } if self.place != Place::Notes { self.news.going = None; } else if self.net.on() && !self.net.coming() { if !self.news.came || self.news.stale { self.ask_news(false); } self.tell_seen(); } }

    // ---- where one leads
    pub(super) fn to_note(&mut self, k: usize) {
        let Some(b) = self.news.list.get(k).cloned() else { return }; let who = b.who.first().copied();
        match b.kind.as_str() {
            "friend" | "top" => if let Some(i) = who { self.show(Place::Page(i)); }, "asks" => self.act(Act::Tab(Place::People)),
            // (the page of who waits at the door, when it is yours to open)
            "crew_ask" if let Some(c) = b.crew.as_ref().and_then(|k| self.house.crews.iter().position(|c| c.id == k.0 && c.me.is_some())) => self.act(Act::Crew(crews::Do::Part(c, crews::Part::Asks))),
            // (they are played at once: what one came for is what is new)
            "crew_story" if let Some(c) = b.crew.as_ref().and_then(|k| self.house.crews.iter().position(|c| c.id == k.0 && c.me.is_some())) => { self.show(Place::Crew(c)); self.begin_tales(c, None); }
            "wall" => { self.show(Place::Page(0)); self.lift_up(over::Over::Shelf(0, shelf::Shelf::Book)); }
            _ => if let Some((c, _)) = b.crew.filter(|_| b.room.is_some() || b.post.is_none()) { self.to_crew(&c, b.room.as_ref().map(|r| r.0.as_str())); } else if let Some((id, ..)) = b.post { self.to_post(id); }
        }
    }
    /// A post, whether it is here or not: then it is asked for, and opened when it comes.
    pub(super) fn to_post(&mut self, id: String) { if self.house.posts.iter().any(|p| p.id == id) { return self.go_to_post(id); } if self.net.on() && net::theirs(&id) { self.news.going = Some(id.clone()); self.call(Want::One(id.clone()), "GET", &format!("/api/posts/{id}"), None); } else { self.tell(GONE); } }
    pub(super) fn one_came(&mut self, id: &str, ok: bool, v: &Value) { if ok { self.post_in(&v["post"]); } if self.news.going.as_deref() != Some(id) { return; } self.news.going = None; if ok { self.go_to_post(id.into()); } else { self.tell(if v["error"].is_object() { GONE } else { "ต่อเน็ตไม่ได้ ลองอีกครั้ง" }); } }
    /// A crew, and a talk in it.
    fn to_crew(&mut self, id: &str, room: Option<&str>) { self.crew_way(id, room.unwrap_or("")); }

    // ---- how it looks
    /// What they did, in a line.
    pub(super) fn deed_of(&self, b: &Bit) -> String {
        let crew = b.crew.as_ref().map_or("", |c| c.1.as_str());
        match b.kind.as_str() {
            "like" => self.tr("ให้หัวใจโพสต์ของคุณ").into(), "comment" => self.tr("พูดใต้โพสต์ของคุณ").into(), "reply" => self.tr("พูดต่อใต้โพสต์ที่คุณพูดไว้").into(),
            "named" => match &b.room { Some((_, r)) => format!("{} {r}", self.tr("เรียกคุณใน")), None => self.tr("พูดถึงคุณ").into() },
            "friend" => self.tr("เป็นเพื่อนกับคุณแล้ว").into(), "asks" => self.tr("อยากเป็นเพื่อนกับคุณ").into(), "wall" => self.tr("เขียนสมุดเยี่ยมของคุณ").into(), "top" => self.tr("เอาคุณขึ้น Top 8").into(),
            "crew_ask" => format!("{} {crew}", self.tr("ขอเข้าแก๊ง")), "crew_in" => format!("{} {crew}", self.tr("รับคุณเข้าแก๊ง")), "crew_rank" => self.tr("ให้ยศคุณเป็น {} ใน {}").replacen("{}", &b.rank, 1).replacen("{}", crew, 1), "crew_post" => format!("{} {crew}", self.tr("ลงบอร์ดของ")), "crew_story" => format!("{} {crew}", self.tr("ลงสตอรี่ใน")), _ => String::new()
        }
    }
    /// The first of them, and who else.
    fn doers(&self, b: &Bit) -> (String, String) {
        let one = b.who.first().map_or(self.tr("มีคน").to_string(), |i| self.name(*i));
        let rest = match (b.n, b.who.get(1)) { (0 | 1, _) => String::new(), (2, Some(o)) => format!("{} {}", self.tr("กับ"), self.name(*o)), (n, _) => self.tr("กับอีก {} คน").replace("{}", &if n >= 99 { "99+".into() } else { (n - 1).to_string() }) }; (one, rest)
    }
    pub(super) fn notes(&mut self, pen: &mut Pen) {
        let (w, full, wide, c) = (self.w, self.full, self.wide(), self.tone()); let top = if wide { self.top } else { self.top + post::HEAD }; let whole = [0.0, if wide { top } else { 0.0 }, w, full - if wide { top } else { 0.0 }];
        self.hot(pen, whole, Act::Pane(Pane::Notes)); let title = self.tr("เกิดอะไรขึ้น"); let room = (w - 24.0).min(620.0); let x = ((w - room) / 2.0).round(); let slid = self.rolled(Pane::Notes); let mut y = top - slid + if wide { 26.0 } else { 14.0 };
        if wide { self.label(pen, [x + 4.0, y, room], title, 28.0, true, c.ink); y += 56.0; }
        if self.net.on() { let high = self.bell_line(pen, [x, y, room], "บอกฉันแม้ไม่ได้เปิด Warren อยู่"); if high > 0.0 { y += high + 14.0; } }
        if self.news.list.is_empty() { self.no_news(pen, [x, y, room]); }
        let list = self.news.list.clone(); let fresh = list.iter().filter(|b| b.new).count(); let (new, old) = list.split_at(list.iter().position(|b| !b.new).unwrap_or(list.len()));
        // (the newest is always on top)
        for (k, b) in new.iter().enumerate() { y += self.new_bit(pen, k, b, [x, y, room]) + 10.0; }
        // what was seen, by when it was
        let day = |a: &App, ms: i64| (when::wall(a.now(), a.tz).day - when::wall(ms, a.tz).day).max(0); let of = |a: &App, b: &Bit| match day(a, b.at) { 0 => 0, 1 => 1, 2..=6 => 2, _ => 3 }; let mut last = usize::MAX; if fresh > 0 { y += 10.0; }
        for (k, b) in old.iter().enumerate() {
            let g = of(self, b); if g != last { if last != usize::MAX { y += 12.0; } let t = self.tr(match g { 0 if fresh > 0 => "ก่อนหน้านี้", 0 => "วันนี้", 1 => "เมื่อวาน", 2 => "สัปดาห์นี้", _ => "นานกว่านั้น" }); pen.text(x + 4.0, y + 4.0, t, None, Look { size: 13.5, bold: true, ..Look::default() }, c.soft, 1.0); y += 32.0; last = g; }
            y += self.old_bit(pen, new.len() + k, b, [x, y, room]) + 4.0;
        }
        let end = y + slid + 24.0 + if wide { 0.0 } else { self.safe[1] } - full; self.roll(Pane::Notes, end); if !self.news.end && self.news.came && !self.news.list.is_empty() && slid > end - 500.0 { self.ask_news(true); }
        if !wide { self.head_line(pen, None, title, "", None); }
    }
    /// Nothing happened yet: then it is up to you, and it begins with your page. Or it has not come.
    fn no_news(&mut self, pen: &mut Pen, [x, _, w]: [f32; 3]) {
        let c = self.tone(); let t = self.tr(if self.news.came { "ยังไม่มีอะไร พอมีใครให้หัวใจ พูดถึงคุณ หรืออยากเป็นเพื่อน จะมาอยู่ตรงนี้" } else if self.now() < self.news.again { "ต่อเน็ตไม่ได้ จะลองให้ใหม่เอง" } else { "รอแป๊บนึง..." }); let mid = x + w / 2.0; let mut y = (self.full * 0.3).round();
        if self.news.came { let z = 104.0; match self.dressy(0) { Some(s) => self.stamp(pen, &s, [mid, y], z, -0.06), None => self.portrait(pen, 0, [mid - z / 2.0, y - z / 2.0], z, None) } } y += 78.0;
        y += pen.text(mid, y, t, None, Look { size: 15.0, lead: 1.45, side: Side::Centre, max: w.min(360.0) - 30.0, ..Look::default() }, c.soft, 1.0)[1] + 22.0; if self.news.came { let bw = w.min(360.0); self.send_or_dress(pen, [mid - bw / 2.0, y, bw, 44.0], true); }
    }
    /// What is on the screen has been seen, and the number goes.
    fn tell_seen(&mut self) { if !self.front || self.place != Place::Notes || !self.news.came || self.news.stale { return; } self.news.seen |= self.news.list.iter().any(|b| b.new); if self.news.new > 0 && let Some(at) = self.news.list.first().map(|b| b.at) { self.news.new = 0; self.call(Want::Quiet, "POST", "/api/notes/seen", Some(json!({ "at": at }))); } }
    /// What was written, or the post it is about when nothing was and there is no picture of it: as it stands in two lines, and how wide and high that is.
    fn said_in(&self, pen: &mut Pen, b: &Bit, look: Look) -> (String, [f32; 2]) {
        let still = b.post.as_ref().is_some_and(|p| !p.1.is_empty()); let said = if b.text.is_empty() { b.post.as_ref().filter(|_| !still).map_or("", |p| p.2.as_str()) } else { b.text.as_str() }.replace('\n', " "); if said.trim().is_empty() { return (String::new(), [0.0; 2]); }
        let said = pen.kit.ty.cut(&said, None, look, 2).unwrap_or(said); let (w, h) = pen.kit.ty.measure(&said, None, look); (said, [w, h])
    }
    /// Whose post it is about: its picture is on their paper.
    fn made_by(&self, b: &Bit) -> usize { let id = b.post.as_ref().map_or("", |p| p.0.as_str()); self.house.posts.iter().find(|p| p.id == id).and_then(|p| self.house.find(&p.by)).unwrap_or(if matches!(b.kind.as_str(), "like" | "comment") { 0 } else { b.who.first().copied().unwrap_or(0) }) }
    /// Somebody who still waits for an answer.
    fn asks_you(&self, b: &Bit) -> Option<usize> { b.who.first().copied().filter(|i| b.kind == "asks" && b.n == 1 && self.house.rooms[*i].bond == Bond::Asks) }
    /// Whoever did it, each as their own sticker, the first of them on top. `z`: how large one is, `c`: its middle.
    fn stickers_of(&mut self, pen: &mut Pen, b: &Bit, c: [f32; 2], z: f32) {
        let many = b.who.len().min(3); for (n, i) in b.who.iter().take(3).enumerate().rev() {
            let (z, at) = if many == 1 { (z, c) } else { let (d, k) = ([[-0.14, -0.14], [0.22, 0.18], [-0.2, 0.3]][n], [0.76, 0.6, 0.48][n]); (z * k, [c[0] + d[0] * z, c[1] + d[1] * z]) };
            match self.dressy(*i) { Some(s) => self.stamp(pen, &s, at, z, [-0.06, 0.09, -0.12][n]), None => self.portrait(pen, *i, [at[0] - z / 2.0, at[1] - z / 2.0], z, None) } if n == 0 { self.someone(pen, *i, [at[0] - z / 2.0, at[1] - z / 2.0, z, z]); }
        }
    }
    /// The picture of the post it is about, `z` across.
    fn still_of(&mut self, pen: &mut Pen, b: &Bit, c: [f32; 2], z: f32) {
        let Some(p) = b.post.as_ref().map(|p| p.1.clone()).filter(|p| !p.is_empty()) else { return }; let p = self.pic(&p); let by = self.made_by(b);
        match self.dressy(by) { Some(s) => self.turned_print(pen, &s, p, c, [z / 2.0; 2], 0.05), None => pen.art([c[0] - z / 2.0, c[1] - z / 2.0, z, z], p, None, 9.0, Fix::default(), None, None) }
    }
    /// Yes and no to somebody who wants to be a friend.
    fn answer_them(&mut self, pen: &mut Pen, i: usize, [l, y, w]: [f32; 3]) { let bw = ((w - 8.0) / 2.0).min(150.0); let (yes, no) = (self.tr("รับ"), self.tr("ไม่รับ")); let act = self.yes(i); self.button(pen, [l, y, bw, 36.0], yes, true, true, act); let r = [l + bw + 8.0, y, bw, 36.0]; pen.flat([r[0] - 1.0, r[1] - 1.0, bw + 2.0, 38.0], self.tone().line, 19.0, 0, 0.0, None); self.button(pen, r, no, false, true, Act::Refuse(i)); }
    /// One you have not seen: it lies on a plate of whoever did it. Gives back how high it is.
    fn new_bit(&mut self, pen: &mut Pen, k: usize, b: &Bit, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let still = b.post.as_ref().is_some_and(|p| !p.1.is_empty()); let tight = w < 340.0; let (z, l) = if tight { (54.0, x + 74.0) } else { (64.0, x + 86.0) }; let pz = if tight { 48.0 } else { 62.0 }; let end = x + w - if still { pz + 28.0 } else { 16.0 }; let own = b.who.first().and_then(|i| self.style_of(*i));
        // what they said is said the way they say it in a conversation
        let cl = own.as_ref().map(|s| self.cloth(s)); let pad = cl.as_ref().map_or([12.0, 8.0], |c| c.pad); let look = Look { size: 14.0, lead: 1.36, max: end - l - pad[0] * 2.0, ..Look::default() }; let (said, [sw, sh]) = self.said_in(pen, b, look); let bh = if said.is_empty() { 0.0 } else { sh + pad[1] * 2.0 + 8.0 }; let ask = self.asks_you(b);
        let (one, rest) = self.doers(b); let free = (if still { end } else { x + w * if tight { 0.78 } else { 0.72 } }) - l; let rw = if rest.is_empty() { 0.0 } else { self.long(pen, &rest, 14.0, true) + 8.0 }; let two = rw > 0.0 && rw > free * 0.5; let deed = self.deed_of(b); let deed = if two { format!("{rest} {deed}") } else { deed }; let far = free.min(end - l); let deed = self.in_lines(pen, &deed, b.at, far); let dh = if deed.1.is_some() { SECOND } else { 0.0 };
        let h = (70.0 + dh + bh + if ask.is_some() { 48.0 } else { 0.0 }).max(if still { 94.0 } else { 84.0 }).round(); if y > pen.clip[3] || y + h < pen.clip[1] { return h; } let r = [x, y, w, h];
        pen.flat(r, c.lift, 13.0, 0, 0.0, None); let cloths: Vec<Suit> = b.who.iter().take(3).filter_map(|i| self.style_of(*i)).collect(); self.banner(pen, &cloths, r, c.lift, 13.0); self.glow(pen, r, 13.0); self.hot(pen, r, Act::Note(k)); self.stickers_of(pen, b, [x + z / 2.0 + 10.0, y + z / 2.0 + 11.0], z);
        // (a name keeps clear of the cloth, as on every plate)
        let top = y + if said.is_empty() && ask.is_none() { (h - 44.0 - dh) / 2.0 - 3.0 } else { 13.0 }; let nw = self.plate_name(pen, own.as_ref(), &one, [l, top, if two { free } else { free - rw }]); if rw > 0.0 && !two { self.label(pen, [l + nw + 8.0, top + 1.5, rw], &rest, 14.0, true, c.ink); }
        let at = top + 27.0; self.dated(pen, [l, at, far], &deed, b.at, c.ink); let mut at = at + 26.0 + dh; if !said.is_empty() { let q = [l - 2.0, at, sw + pad[0] * 2.0, sh + pad[1] * 2.0]; let (ink, dy) = match (&own, &cl) { (Some(s), Some(cl)) => { self.bubble(pen, s, q, false, true, true); (cl.theirs, 0.0) } _ => { pen.flat(q, c.paper, 14.0, 0, 0.0, None); (c.ink, 0.0) } }; pen.text(q[0] + pad[0], at + pad[1] + dy, &said, None, look, ink, 1.0); at += bh; }
        if let Some(i) = ask { self.answer_them(pen, i, [l, at + 2.0, end - l]); } self.still_of(pen, b, [x + w - pz / 2.0 - 17.0, y + h / 2.0], pz); h
    }
    /// What they did, on one line with when that was, or on two when that is too long.
    fn in_lines(&self, pen: &mut Pen, t: &str, ms: i64, w: f32) -> (String, Option<String>) {
        let look = Look { size: 14.0, ..Look::default() }; let ww = self.long(pen, &format!("  {}", self.ago(ms)), 12.5, false); if pen.kit.ty.measure(t, None, look).0 + ww <= w { return (t.into(), None); }
        // (what fits by itself, and not with the time behind it, gives a word to the second line)
        let mut v = pen.kit.ty.lines(t, None, Look { max: w, ..look }); if v.len() < 2 { v = pen.kit.ty.lines(t, None, Look { max: (w - ww).max(60.0), ..look }); } match v.split_first() { Some((a, rest)) if !rest.is_empty() => (a.trim_end().into(), Some(rest.concat().trim().into())), _ => (t.into(), None) }
    }
    /// The same, written: when it was is never cut.
    fn dated(&self, pen: &mut Pen, [x, y, w]: [f32; 3], (one, two): &(String, Option<String>), ms: i64, ink: [f32; 3]) {
        let y = if two.is_some() { self.label(pen, [x, y, w + 4.0], one, 14.0, false, ink); y + SECOND } else { y }; let when = format!("  {}", self.ago(ms)); let late = Look { size: 12.5, ..Look::default() }; let ww = pen.kit.ty.measure(&when, None, late).0; let tw = self.label(pen, [x, y, w - ww], two.as_ref().unwrap_or(one), 14.0, false, ink); pen.text(x + tw, y + 1.0, &when, None, late, self.tone().soft, 1.0);
    }
    /// One you have seen: a line of the app's own, with their sticker.
    fn old_bit(&mut self, pen: &mut Pen, k: usize, b: &Bit, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let still = b.post.as_ref().is_some_and(|p| !p.1.is_empty()); let l = x + 74.0; let end = x + w - if still { 78.0 } else { 12.0 }; let look = Look { size: 14.0, lead: 1.36, max: end - l, ..Look::default() }; let (said, [_, sh]) = self.said_in(pen, b, look); let ask = self.asks_you(b); let deed = self.deed_of(b); let deed = self.in_lines(pen, &deed, b.at, end - l); let dh = if deed.1.is_some() { SECOND } else { 0.0 };
        let h = (60.0 + dh + if said.is_empty() { 0.0 } else { sh + 4.0 } + if ask.is_some() { 48.0 } else { 0.0 }).max(72.0).round(); if y > pen.clip[3] || y + h < pen.clip[1] { return h; } let r = [x, y, w, h]; self.glow(pen, r, 13.0); self.hot(pen, r, Act::Note(k)); self.stickers_of(pen, b, [x + 34.0, y + 36.0], 52.0);
        let (one, rest) = self.doers(b); let rw = if rest.is_empty() { 0.0 } else { self.long(pen, &rest, 15.0, true).min((end - l) * 0.5) + 6.0 }; let mut at = y + if said.is_empty() && ask.is_none() { (h - 42.0 - dh) / 2.0 } else { 10.0 }; let nw = self.label(pen, [l, at, (end - l - rw).max(40.0)], &one, 15.0, true, c.ink); if rw > 0.0 { self.label(pen, [l + nw + 6.0, at, rw], &rest, 15.0, true, c.ink); } at += 22.0;
        self.dated(pen, [l, at, end - l], &deed, b.at, c.ink); at += 21.0 + dh; if !said.is_empty() { pen.text(l, at + 1.0, &said, None, look, c.soft, 1.0); at += sh + 4.0; } if let Some(i) = ask { self.answer_them(pen, i, [l, at + 4.0, end - l]); }
        self.still_of(pen, b, [x + w - 40.0, y + 36.0], 50.0); h
    }
}
/// How much lower a second line is.
const SECOND: f32 = 19.0;
const GONE: &str = "โพสต์นี้ดูไม่ได้แล้ว";
fn two_of(v: &Value) -> Option<(String, String)> { v.is_object().then(|| (s(v, "id").to_string(), plain(s(v, "name")))) }
