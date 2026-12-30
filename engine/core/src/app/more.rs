//! The three dots. Whatever they stand on they open the same sheet, in the same order: first the thing itself, then whoever it is from,
//! then what is wrong with it. And the sheet that passes something on.
use super::{account::{About, Desk, Do, Last}, stand::{End, Stands}, *};

/// One line of it: its sign, what it says, how it stands now, what it does, and whether something is lost by it.
struct Row { icon: &'static str, t: String, now: String, act: Act, red: bool, /// what it comes to, under it, where that has to be known first
    line: &'static str }
impl Row { /// How high it is, in a sheet as wide as `w`.
    fn high(&self, pen: &mut Pen, a: &App, w: f32) -> f32 { ROW + if self.line.is_empty() { 0.0 } else { pen.kit.ty.measure(a.tr(self.line), None, Row::under(w)).1 } }
    fn under(w: f32) -> Look { Look { size: 12.5, max: w - 86.0, ..Look::default() } } }
pub(super) const SITE: &str = "https://warren.watsocial.net";
const ROW: f32 = 48.0;
/// Between what is about the thing, about the person, and what is wrong.
const PART: f32 = 11.0;

impl App {
    /// What it says, when it is something somebody wrote.
    pub(super) fn wrote_in(&self, a: About) -> Option<&str> { match a { About::Post(k) => self.house.posts.get(k).map(|p| p.text.as_str()), About::Note(p, k) => self.house.posts.get(p).and_then(|p| p.notes.get(k)).map(|n| n.text.as_str()), About::Wall(i, k) => self.book(i).nth(k).map(|n| n.text.as_str()), About::Said(to, k) => self.house.talk(to).get(k).map(|m| m.text.as_str()), _ => None }.filter(|t| !t.trim().is_empty()) }
    /// Where anybody finds it. A post that is not sent yet, or one of the sample house, is nowhere.
    pub(super) fn address_of(&self, a: About) -> Option<String> { match a { About::Room(i) => Some(self.address(i)), About::Post(k) => { let p = self.house.posts.get(k).filter(|p| net::theirs(&p.id))?; let r = &self.house.rooms[self.house.find(&p.by)?]; Some(format!("{SITE}/u/{}/p/{}", net::encode(&r.handle), p.id)) } About::Crew(c) => self.den.link.clone().filter(|l| l.0 == c).map(|l| l.1), _ => None } }
    /// Can it be passed on? What is on its way cannot, and a story is for those it was put up for.
    fn passes(&self, a: About) -> bool { match a { About::Room(_) => true, About::Post(k) => self.house.posts.get(k).is_some_and(|p| !self.net.on() || net::theirs(&p.id)), /* the way in that lies on the table (crews.rs) */ About::Crew(_) => self.address_of(a).is_some(), _ => false } }

    /// Everything there is to do about it, in its three parts.
    fn deeds(&self, a: About, i: usize) -> [Vec<Row>; 3] {
        let row = |icon, t: &'static str, act: Do| Row { icon, t: self.tr(t).into(), now: String::new(), act: Act::Desk(act), red: false, line: "" }; let red = |r: Row| Row { red: true, ..r }; let open = |d| Do::Open(d); let (mut thing, mut them, mut wrong) = (vec![], vec![], vec![]); let r = &self.house.rooms[i];
        // the thing itself
        let post = match a { About::Post(p) | About::Note(p, _) => self.house.posts.get(p), _ => None }; let own = i == 0 && !a.many() || matches!(a, About::Note(..)) && post.is_some_and(|p| p.by == self.house.rooms[0].id);
        let tidy = post.is_some_and(|p| !p.crew.is_empty() && self.house.crews.iter().position(|c| c.id == p.crew).is_some_and(|c| self.crew_may(c, "tidy")));
        if self.passes(a) && !matches!(a, About::Crew(_)) { thing.push(row(icons::PASS, if let About::Room(_) = a { "ส่งห้องนี้ต่อ" } else { "ส่งต่อ" }, open(Desk::On(a)))); }
        if !matches!(a, About::Said(..)) && self.wrote_in(a).is_some() { thing.push(row(icons::COPY, "คัดลอกข้อความ", Do::Text(a))); }
        if let About::Post(p) = a && tidy { thing.push(Row { act: Act::Crew(crews::Do::Pin(p)), ..row(icons::PIN, if self.house.posts[p].pinned { "เอาหมุดออก" } else { "ปักหมุดไว้บนบอร์ด" }, Do::Back) }); }
        if let About::Post(p) = a && i != 0 && self.can_rest() { let off = self.house.posts[p].hidden; thing.push(row(if off { icons::EYE } else { icons::UNSEEN }, if off { "เลิกซ่อนโพสต์นี้" } else { "ซ่อนโพสต์นี้" }, Do::Hide(p, !off))); }
        // a story in a crew: its own may take it from there and leave it where else it is, and whoever looks after the crew may take it out
        if let (About::Story(k), Some(c)) = (a, self.tale_open()) { if i != 0 && self.crew_may(c, "tidy") { thing.push(red(row(icons::TRASH, "เอาสตอรี่นี้ออก", open(Desk::Sure(Last::Delete(a)))))); } else if i == 0 && self.house.stories.get(k).is_some_and(|s| !s.apart || s.crews.len() > 1) { thing.push(Row { act: Act::Crew(crews::Do::Untell(k)), ..row(icons::OUT, "เอาออกจากแก๊งนี้", Do::Back) }); } }
        if let About::Post(p) = a && self.can_edit(p) { thing.push(Row { act: Act::Write(write::Do::Edit(p)), ..row(icons::PENCIL, "แก้โพสต์", Do::Back) }); }
        if let Some(k) = self.can_keep(a) { thing.push(Row { act: Act::Kept(kept::Do::Keep(k)), ..row(icons::IMAGE, "ไว้ในอัลบั้ม", Do::Back) }); if self.album_open().is_none() { thing.push(Row { act: Act::Kept(kept::Do::Past), ..row(icons::YEARS, "สตอรี่ที่ผ่านมา", Do::Back) }); } }
        if own || tidy { thing.push(red(row(icons::TRASH, match a { About::Story(_) => "ลบสตอรี่นี้", About::Note(..) => "ลบความเห็นนี้", _ => "ลบโพสต์นี้" }, open(Desk::Sure(Last::Delete(a)))))); }
        let here = match a { About::Room(i) => Some(To::One(i)), About::Crowd(g) => Some(To::Many(g)), _ => None }; let ended = here.is_some_and(|t| self.has_ended(t)); if let Some(to) = here.filter(|t| !ended && self.net.on() && self.chat_of(*t).is_some()) { thing.push(Row { act: Act::Recall(recall::Do::In(to)), ..row(icons::SEARCH, "ค้นหาในแชทนี้", Do::Back) }); } if here.is_some_and(|t| self.chat == Some(t) && self.house.quiet != 2 && !self.brush_fits(t)) { thing.push(row(icons::BRUSH, "เปลี่ยนหน้าตาแชท", Do::Dye)); } if let About::Crowd(g) = a && !ended { for (sign, t, now, d, line) in self.number_rows(a) { thing.push(Row { act: Act::Number(d), now, line, ..row(sign, t, Do::Back) }); } thing.push(row(icons::PEOPLE_LINE, "คนในกลุ่ม", open(Desk::Folk(g)))); thing.push(row(icons::PENCIL, "ชื่อกับรูปกลุ่ม", open(Desk::Called(g)))); }
        // whoever it is from
        if let Some(to) = here.filter(|t| self.can_nudge(*t)) { them.push(row(icons::NUDGE, if a.many() { "สะกิดทุกคนในกลุ่ม" } else { "สะกิด" }, Do::Nudge(to))); }
        if i != 0 && !a.many() && r.bond != Bond::Blocked && self.can_rest() { them.push(if self.rests(i) { Row { t: format!("{} {}", self.tr("เลิกพักจาก"), self.name(i)), now: self.rest_till(i), ..row(icons::EYE, "", Do::Wake(i)) } } else { Row { t: format!("{} {}", self.tr("พักจาก"), self.name(i)), ..row(icons::WAIT, "", open(Desk::Rest(i))) } }); }
        if let Some(to) = here.filter(|_| !ended) && let Some(on) = self.hushed(to) { them.push(if on { row(icons::BELL, "เปิดเสียงแชทนี้", Do::Hush(to)) } else { row(icons::HUSH, "ปิดเสียงแชทนี้", Do::Hush(to)) }); }
        if let About::Room(i) = a && self.can_take_off(i) { them.push(Row { line: super::listed::ONLY_YOURS, ..row(icons::CLEAR, "เอาออกจากรายการแชท", Do::Off(i)) }); }
        if matches!(a, About::Room(_)) && r.bond == Bond::Friend { them.push(row(icons::PEOPLE_LINE, "เลิกเป็นเพื่อน", open(Desk::Sure(Last::Unfriend(i))))); }
        // what is wrong with it
        if let Some(to) = here && self.house.talk(to).iter().any(|m| !m.me && !m.note && net::theirs(&m.id)) { wrong.push(row(icons::CHAT_LINE, "รายงานข้อความในแชท", Do::Point(to))); }
        if i != 0 || a.many() { wrong.push(row(icons::FLAG, match a { About::Room(_) => "รายงานห้องนี้", About::Said(..) | About::Wall(..) => "รายงานข้อความนี้", About::Post(_) => "รายงานโพสต์นี้", About::Story(_) => "รายงานสตอรี่นี้", About::Note(..) => "รายงานความเห็นนี้", About::Crowd(_) => "รายงานกลุ่มนี้", About::Crew(_) => "รายงานแก๊งนี้" }, open(Desk::Tell(a)))); if let About::Crowd(g) = a { wrong.push(red(row(icons::OUT, "ออกจากกลุ่ม", open(Desk::Sure(Last::Quit(g)))))); } else if !a.many() { wrong.push(red(row(icons::BAN, "บล็อก", open(Desk::Block(i))))); } }
        [thing, them, wrong]
    }
    pub(super) fn more_sheet(&mut self, pen: &mut Pen, a: About, all: [f32; 4]) {
        let c = self.tone(); let Some(i) = self.whose(a) else { return self.act(Act::Shut) }; let parts: Vec<Vec<Row>> = self.deeds(a, i).into_iter().filter(|p| !p.is_empty()).collect();
        let quiet = self.quiets(a).and_then(|(c, i)| self.den.one.clone().filter(|o| o.0 == c && o.1.who == i)).filter(|(c, m)| self.height(*c, m.owner, &m.ranks) > self.my_height(*c));
        let wide = 340f32.min(all[2] - 20.0); let rows = parts.iter().flatten().map(|r| r.high(pen, self, wide)).sum::<f32>() + parts.len().saturating_sub(1) as f32 * PART; let tall = rows + if quiet.is_some() { 98.0 } else { 0.0 }; let [x, y, w, h] = self.sheet_of(pen, all, 340.0, 78.0 + tall);
        // whose, and what of theirs
        let n = if let About::Crowd(g) = a { self.crowd(pen, To::Many(g), [x + 20.0, y + 16.0], 38.0, c.paper); self.title(To::Many(g)) } else { self.portrait(pen, i, [x + 20.0, y + 16.0], 38.0, None); if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) } };
        let line = match self.wrote_in(a) { Some(t) => t.split_whitespace().collect::<Vec<_>>().join(" "), None => match a { About::Post(_) => self.tr("โพสต์").into(), About::Story(_) => self.tr("สตอรี่").into(), About::Room(i) if !self.house.rooms[i].handle.is_empty() => self.known_by(i), _ => String::new() } };
        // the face and the name at the head lead to them, as they do wherever else they stand; of a group, to who is in it
        let leads = match a { About::Crowd(g) if self.net.on() => Some(Do::Open(Desk::Folk(g))), About::Crowd(_) | About::Crew(_) => None, _ if self.house.rooms[i].bond == Bond::Blocked => None, _ => Some(Do::Look(i)) };
        let nw = self.label(pen, [x + 70.0, y + if line.is_empty() { 25.0 } else { 16.0 }, w - 146.0], &n, 16.0, true, c.ink); if let Some(d) = leads { pen.icon([x + 70.0 + nw + 11.0, y + if line.is_empty() { 35.0 } else { 26.0 }], icons::NEXT, 15.0, c.soft, 1.0); self.hot(pen, [x + 10.0, y + 8.0, w - 66.0, 54.0], Act::Desk(d)); }
        if !line.is_empty() { self.label(pen, [x + 70.0, y + 36.5, w - 130.0], &line, 13.0, false, c.soft); } self.knob(pen, [x + w - 30.0, y + 34.0], icons::CLOSE, 22.0, c.soft, Act::Shut);
        // (a phone on its side has no room for all of it: then it scrolls)
        let body = [x, y + 66.0, w, h - 74.0]; self.hot(pen, body, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, body[1], x + w, body[1] + body[3] + 8.0]); let from = self.hits.len(); let slid = self.roll(Pane::Over, tall - body[3]); let mut at = body[1] - slid;
        for (n, p) in parts.into_iter().enumerate() { if n > 0 { pen.flat([x + 22.0, at + (PART - 1.0) / 2.0, w - 44.0, 1.0], c.line, 0.0, 0, 0.0, None); at += PART; } for r in p { let high = r.high(pen, self, w); self.desk_tall(pen, [x + 10.0, at, w - 20.0, high - 2.0], r.icon, &r.t, &r.now, r.act, r.red); if !r.line.is_empty() { pen.text(x + 58.0, at + 35.0, self.tr(r.line), None, Row::under(w), c.soft, 1.0); } at += high; } }
        // in a crew, for whoever keeps the peace there
        if let Some((k, m)) = quiet {
            pen.flat([x + 22.0, at + 5.0, w - 44.0, 1.0], c.line, 0.0, 0, 0.0, None); pen.icon([x + 34.0, at + 29.0], icons::CREW_LINE, 20.0, c.ink, 1.0); let on = m.hushed > self.now(); let t = if on { self.hushed_till("ให้เงียบ", m.hushed) } else { self.tr("ให้เงียบในแก๊งนี้").into() }; self.label(pen, [x + 58.0, at + 18.0, w - 76.0], &t, 15.0, false, c.ink);
            let all = if on { vec![(self.tr("ให้คุยได้แล้ว").to_string(), false, Act::Crew(crews::Do::Hush(k, m.who, 0)))] } else { crews::QUIET[..3].iter().map(|(n, t)| (self.tr(t).to_string(), false, Act::Crew(crews::Do::Hush(k, m.who, *n)))).collect() }; self.chips(pen, [x + 20.0, at + 46.0, w - 40.0], all);
        }
        self.keep_in(from, body); pen.clip = clip;
    }

    /// Who has to be quiet in a crew, and until when.
    pub(super) fn hushed_till(&self, t: &'static str, ms: i64) -> String { format!("{}{}{}", self.tr(t), if self.lang == crate::say::Lang::Thai { "" } else { " " }, when::until(ms, self.now(), self.tz, self.lang)) }

    // ---- passing it on
    /// Something is to be sent to somebody: whoever is here comes first, and other apps are one of the ways. With nobody here there is only that one.
    pub(super) fn pass_on(&mut self, a: About) {
        if let About::Room(0) = a { self.card_now(); } if !matches!(a, About::Room(i) if self.visitor(i)) && !self.receivers(a).is_empty() { return self.act(Act::Desk(Do::Open(Desk::On(a)))); }
        self.act(Act::Desk(Do::Share(a)));
    }
    /// Where something for a crew is said: in its first talk one may write in.
    fn crew_ear(&self, c: usize) -> Option<To> { (0..self.house.crews[c].talks.len()).filter_map(|t| self.talk_of(c, t)).find(|t| self.crew_silent(*t).is_none()) }
    /// To whom: your friends, your groups and your crews, whoever you talked with last first. Not to whoever it is from.
    pub(super) fn receivers(&self, a: About) -> Vec<To> { let from = self.whose(a); let mut v: Vec<To> = (1..self.house.rooms.len()).filter(|i| { let r = &self.house.rooms[*i]; r.bond == Bond::Friend && Some(*i) != from && (!self.net.on() || net::theirs(&r.id)) }).map(To::One).chain(self.talks().into_iter().filter(|t| matches!(t, To::Many(_)))).filter(|t| !self.has_ended(*t)).chain((0..self.house.crews.len()).filter(|c| About::Crew(*c) != a && self.in_crew(&self.house.crews[*c].id)).filter_map(|c| self.crew_ear(c))).collect(); v.sort_by_key(|t| -self.last_at(*t)); v }
    pub(super) fn give(&mut self, a: About, to: To) {
        if self.mine.given.contains(&to) { return; } self.mine.given.push(to); self.asks.push(Ask::Tick);
        match a { About::Post(k) => { let Some(p) = self.house.posts.get(k).cloned() else { return }; self.utter(to, String::new(), None, Some(Card { kind: "post".into(), id: p.id, photo: p.photos.first().cloned(), text: p.text })); } _ => if let Some(t) = self.address_of(a) { self.utter(to, t, None, None); } }
    }
    pub(super) fn pass_sheet(&mut self, pen: &mut Pen, a: About, all: [f32; 4]) {
        if self.whose(a).is_none() || !self.passes(a) { return self.act(Act::Shut); } let c = self.tone(); let mut to = self.receivers(a); to.sort_by_key(|t| self.mine.stood.iter().position(|s| s == t).unwrap_or(usize::MAX)); let link = self.address_of(a).is_some(); let foot = if link { 66.0 } else { 8.0 }; let none = to.is_empty(); let tall = if none { 56.0 } else { to.len() as f32 * 67.0 };
        // (with more of them than there is room for, the last one is half there: so one sees that it goes on)
        let [x, y, w, h] = self.sheet_of(pen, all, 400.0, 64.0 + tall.min(67.0 * 7.5) + foot + 8.0); let t = self.tr(match a { About::Crew(_) => "ส่งให้เพื่อน", About::Room(0) => "ส่งห้องของคุณ", _ => "ส่งต่อ" }); self.top_of(pen, [x, y, w, h], t); let body = [x, y + 64.0, w, h - 72.0 - foot]; self.hot(pen, body, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, body[1], x + w, body[1] + body[3]]); let from = self.hits.len(); let slid = self.roll(Pane::Over, tall - body[3]); let mut at = body[1] - slid;
        if none { pen.text(x + w / 2.0, at + 16.0, self.tr("ยังไม่มีเพื่อน"), None, Look { size: 14.5, side: Side::Centre, ..Look::default() }, c.soft, 1.0); }
        for to in to { let sent = self.mine.given.contains(&to); let give = Act::Desk(Do::Give(a, to));
            // (a crew stands there as itself, and says in which of its talks it will be)
            let crew = self.crew_of(to).and_then(|(c, _)| self.crew_room(c)); let line = if sent { self.tr("ส่งแล้ว").to_string() } else if crew.is_some() { self.title(to) } else { String::new() };
            self.stand(pen, crew.map_or(to, To::One), [x + 12.0, at, w - 24.0, 62.0], Stands { line: &line, end: if sent { End::Taken(true) } else { End::Deed(icons::SEND, false, give) }, act: (!sent).then_some(give), ..Stands::default() }); at += 67.0; }
        self.keep_in(from, body); pen.clip = clip;
        if link { let (half, at) = ((w - 50.0) / 2.0, y + h - foot + 2.0); for (n, (t, act)) in [("คัดลอกลิงก์", Do::Link(a)), ("แอปอื่น", Do::Share(a))].into_iter().enumerate() { let t = self.tr(t); self.button(pen, [x + 20.0 + n as f32 * (half + 10.0), at, half, 46.0], t, false, true, Act::Desk(act)); } }
    }
}
