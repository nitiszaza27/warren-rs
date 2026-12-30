//! Crews: places many people have together. One screen and no maze: a crew is a front in its own cloth that you scroll. Its talks are doors
//! on it, with whoever stands in them; under them hangs its board, where people put things up. Nobody has to choose a channel to say
//! something. Whatever is changed about a crew has a page of its own, and is there only for those who may (crewnet.rs asks the server).
use super::{bar::{solid, Slot, RED}, before, fresh, chats::{clear, hex3}, era::{hex, ERAS}, post::HEAD, settings::ToPress, stand::{End, Stands}, suit::{held, Suit, Year}, *};

/// What can be looked at or changed about a crew by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part { Make, Menu, Front, People, Person(usize), Asks, Bans, Ranks, /// one rank, by its place; past the last one: a new one. The same for a talk
    Rank(usize), Talk(usize), Invite, Log, /// what is asked of everybody in it
    Rules }
/// What is asked about once more before it is done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Risk { Leave(usize), End(usize), Hand(usize, usize), Out(usize, usize, bool), Drop(usize, Part), /// a link, by its place in the list
    Unlink(usize, usize) }
impl Risk {
    fn deed(self) -> Do { match self { Risk::Leave(c) => Do::Leave(c), Risk::End(c) => Do::End(c), Risk::Hand(c, i) => Do::Hand(c, i), Risk::Out(c, i, b) => Do::Out(c, i, b), Risk::Drop(c, p) => Do::Drop(c, p), Risk::Unlink(c, n) => Do::Unlink(c, n) } }
}
impl Part {
    /// Something is written on it that is lost when nobody saves it.
    fn writes(self) -> bool { matches!(self, Part::Front | Part::Rank(_) | Part::Talk(_)) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do { New, To(usize), Part(usize, Part), Join(usize), Leave(usize), End(usize), Hand(usize, usize), Notify(usize, u8), Give(usize, usize, usize), Hush(usize, usize, u32), Out(usize, usize, bool), Let(usize, usize, bool), Unban(usize, usize), Up(usize, Part), Drop(usize, Part), Mute(usize, usize), Pin(usize), /// on its board
    Post(usize), /// its stories, from this one on (MAX: from the first new one); put one up
    Tale(usize, usize), Tell(usize), /// out of its stories, and not of anywhere else it is
    Untell(usize), Share, Copy, Face, /// all of its talks, and not only the first few
    All, More(usize), Sure(Risk), Calm, /// what a form is filled with
    Year(usize), How(usize), Listed, Can(usize), Colour(usize), /// everybody, or only some: who sees a talk (false), who writes in it (true)
    Every(bool), Who(bool, usize), Slow(u32), Save, /// a link that ends after so many days, or so many people (0: never)
    Days(u32), Uses(u32), Unlink(usize, usize), /// what a page could not be told is asked for once more (`App::crew_unread`)
    Again(usize, Option<Part>), /// something on the crew that is only looked at, by its number (before.rs); looks for one that is there, and is done looking
    Shown(usize), Find, Found, /// a new one, called what was looked for
    Called, /// a friend is asked into it, with one press (fresh.rs)
    Ask(usize, usize) }

/// How one comes in, whom one hears, what a rank may do: as the server calls it, and in words.
pub(super) const JOIN: [(&str, &str, &str); 3] = [("open", "เปิด", "ใครเจอก็เข้าได้เลย"), ("ask", "ขอเข้า", "คนในแก๊งกดรับก่อน"), ("invite", "ชวนเท่านั้น", "เข้าได้ด้วยลิงก์จากคนในแก๊ง")];
/// for how long somebody can be made quiet, in minutes
pub(super) const QUIET: [(u32, &str); 4] = [(10, "10 นาที"), (60, "1 ชั่วโมง"), (1440, "1 วัน"), (10080, "7 วัน")];
pub(super) const HEARD: [(&str, &str); 3] = [("all", "ทุกข้อความ"), ("mentions", "ตอนมีคนเรียก"), ("none", "ปิด")];
pub(super) const CAN: [(&str, &str); 8] = [("post", "ลงบอร์ด"), ("invite", "ชวนคนเข้า"), ("rooms", "เปิดและแก้ห้องคุย"), ("tidy", "ลบของคนอื่น และปักหมุด"), ("keep", "รับคน ให้เงียบ เอาออก แบน"), ("dress", "แต่งหน้าแก๊ง ชื่อ และรูป"), ("ranks", "ให้ยศ และแก้ยศ"), ("all", "เรียกทุกคนด้วย @ทุกคน")];
pub(super) const COLOURS: [&str; 8] = ["#e5193f", "#ff7a1a", "#e0b000", "#1fa85c", "#14a3b8", "#3b6cf6", "#8a3ffc", "#ff3d9a"];
const SLOW: [(u32, &str); 4] = [(0, "ไม่ต้องรอ"), (10, "10 วิ"), (60, "1 นาที"), (600, "10 นาที")];
/// How many of one's own are few, and seen with their talks.
pub(super) const FEW: usize = 3;
/// How many talks stand on a crew's front before the rest is asked for.
const DOORS: usize = 5;
/// How high one of its people is in a list, with what is between two.
const ROW: f32 = 67.0;
/// How wide the column with the talks is where there is room for one beside what is open.
pub(super) const BESIDE: f32 = 304.0;

#[derive(Clone, Debug)]
pub(super) struct Member { pub who: usize, pub ranks: Vec<String>, pub owner: bool, pub hushed: i64, pub here: bool }
/// A link into a crew, and what is left of it.
#[derive(Clone, Debug)]
pub(super) struct Entry { pub code: String, pub by: usize, pub until: i64, pub uses: Option<u32>, pub used: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Form { pub year: usize, pub join: usize, pub listed: bool, pub can: Vec<String>, pub colour: Option<String>, pub see: Option<Vec<String>>, pub say: Option<Vec<String>>, pub slow: u32 }
/// What is known about crews besides themselves, and only while the app runs.
#[derive(Default)]
pub(super) struct Den {
    /// the server said which are yours; those that can be found; the first screen of them was asked for
    pub known: bool, pub found: Option<Vec<usize>>, pub looked: bool, /// and once for whoever has nobody here yet
    pub greeted: bool, pub seek: i64, pub form: Form, pub busy: bool, pub wrong: Option<&'static str>, pub sure: Option<Risk>, pub left: bool,
    /// who is in the crew that is open, as far as they were asked for, and where to go on
    pub of: Option<usize>, pub people: Vec<Member>, pub after: Option<String>, pub waiting: Option<Vec<usize>>, pub banned: Option<Vec<usize>>, /// who did what to whom, and when
    pub log: Option<Vec<(String, String, String, i64)>>, /// the link to come in by; the code somebody came with
    pub link: Option<(usize, String)>, pub code: Option<(usize, String)>, /// all that lead in, and what the next one is to be: days, people
    pub links: Option<Vec<Entry>>, pub kind: (u32, u32), /// the page something is written on, how it was when it was opened; and what was left on one without saving it
    pub open: Option<(usize, Part, Form, Vec<String>)>, pub kept: Option<(usize, Part, Form, Vec<String>)>, /// boards that were read, and those there is no more of
    pub seen: HashSet<usize>, pub end: HashSet<usize>, pub reading: bool, pub all: bool, /// when one said something last in a slow talk
    pub spoke: HashMap<To, i64>, /// the crews whose stories are all here; the one whose are asked for, since when
    pub told: HashSet<usize>, pub telling: Option<(usize, i64)>, /// whoever wrote what a menu is open about, as they stand in that crew
    pub one: Option<(usize, Member)>, /// what could not be read, and why; whose pages `waiting`, `banned`, `log` and `links` are about; was it said who is in the crew that is open
    pub missed: Vec<(usize, Option<Part>, &'static str)>, pub near: Option<usize>, pub met: bool, /// the crew one looks at before there is one (before.rs); this app is that crew; one looks for others instead, on a phone
    pub before: Option<Box<before::Before>>, pub shown: bool, pub finding: bool, /// those anybody can see, whatever is looked for meanwhile
    pub doors: Option<Vec<usize>>, /// the friends who were asked into one from its first page, and those whose link is still on its way
    pub asked: Vec<(usize, usize)>, pub owed: Vec<(usize, usize)>, /// who sent the link that `code` is from; how much there was to read in the chats when they were looked through for one, and the last that was found
    pub asker: Option<usize>, pub sought: usize, pub led: String }

impl App {
    // ---- what is known
    /// The room that has its name, its picture and its cloth.
    pub(super) fn crew_room(&self, c: usize) -> Option<usize> { self.house.find(&self.house.crews.get(c)?.id) }
    pub(super) fn crew_name(&self, c: usize) -> String { self.crew_room(c).map_or(String::new(), |i| self.name(i)) }
    /// Which crew this talk belongs to, and which of its talks it is.
    pub(super) fn crew_of(&self, to: To) -> Option<(usize, usize)> { let To::Many(g) = to else { return None }; let g = self.house.groups.get(g).filter(|g| !g.crew.is_empty())?; let c = self.house.crews.iter().position(|c| c.id == g.crew)?; Some((c, self.house.crews[c].talks.iter().position(|t| t.id == g.id)?)) }
    pub(super) fn in_crew(&self, id: &str) -> bool { self.house.crews.iter().any(|c| c.id == id && c.me.is_some() && !c.out) }
    pub(super) fn crew_may(&self, c: usize, what: &str) -> bool { self.house.crews.get(c).and_then(|c| c.me.as_ref()).is_some_and(|m| m.owner || m.can.iter().any(|k| k == what)) }
    pub(super) fn may_tidy(&self, to: To) -> bool { self.crew_of(to).is_some_and(|(c, _)| self.crew_may(c, "tidy")) }
    /// Yours, the liveliest first.
    fn my_crews(&self) -> Vec<usize> { let mut v: Vec<usize> = (0..self.house.crews.len()).filter(|c| { let c = &self.house.crews[*c]; c.me.is_some() && !c.out }).collect(); v.sort_by_key(|c| { let k = &self.house.crews[*c]; (k.talks.iter().all(|t| t.named == 0), -self.crew_last(*c).max(k.last)) }); v }
    pub(super) fn talk_of(&self, c: usize, t: usize) -> Option<To> { let id = &self.house.crews.get(c)?.talks.get(t)?.id; self.house.groups.iter().position(|g| g.id == *id).map(To::Many) }
    fn crew_last(&self, c: usize) -> i64 { (0..self.house.crews[c].talks.len()).filter_map(|t| self.talk_of(c, t)).map(|t| self.last_at(t)).max().unwrap_or(0) }
    /// The last thing said in a talk, whether or not it was ever opened here.
    fn talk_line(&self, c: usize, t: usize) -> (String, i64) { let k = &self.house.crews[c].talks[t]; match self.talk_of(c, t) { Some(to) if self.house.talk(to).last().is_some_and(|m| m.when >= k.at) => self.last(to), _ => (k.line.clone(), k.at) } }
    fn unread_in(&self, c: usize, t: usize) -> bool { self.talk_of(c, t).is_some_and(|to| self.house.unread(to) > 0 && self.hushed(to) != Some(true)) }
    /// How often you were called and have not looked, and who waits to be let in.
    pub(super) fn crews_heard(&self) -> u32 { self.house.crews.iter().filter(|c| c.me.is_some() && !c.out).map(|c| c.talks.iter().map(|t| t.named).sum::<u32>() + c.asks).sum() }
    pub(super) fn crews_stir(&self) -> bool { self.my_crews().into_iter().any(|c| self.house.crews[c].me.as_ref().is_some_and(|m| m.notify != "none") && (0..self.house.crews[c].talks.len()).any(|t| self.unread_in(c, t))) }
    pub(super) fn uncalled(&mut self, to: To) { if let Some((c, t)) = self.crew_of(to) { self.house.crews[c].talks[t].named = 0; } }
    pub(super) fn crew_at(&self, c: usize) -> String { let h = self.crew_room(c).map_or(String::new(), |i| self.house.rooms[i].handle.clone()); match self.chat.and_then(|t| self.crew_of(t)).filter(|t| t.0 == c && self.place == Place::Crew(c)) { Some((_, t)) => format!("/app/crew/{h}/{}", self.house.crews[c].talks[t].id), None => format!("/app/crew/{h}") } }
    /// Where the server is told that you are: the talk that is open, or the front of a crew.
    pub(super) fn stands_in(&self) -> String { match self.place { Place::Crew(c) => self.chat.and_then(|t| self.crew_of(t)).map_or(self.house.crews[c].id.clone(), |(c, t)| self.house.crews[c].talks[t].id.clone()), Place::Keep(c, _) if c < self.house.crews.len() => self.house.crews[c].id.clone(), _ => String::new() } }
    pub(super) fn rank_ink(&self, to: To, rank: &str) -> Option<[f32; 4]> { let (c, _) = self.crew_of(to)?; colour(&self.house.crews[c].ranks.iter().find(|r| r.id == rank)?.colour) }
    pub(super) fn crew_whereabouts(&self, c: usize, t: usize) -> String { let n = self.house.crews[c].talks[t].here.len(); let name = self.crew_name(c); if n > 1 { format!("{name}, {}", self.tr("{} คนอยู่ในนี้").replace("{}", &if n > 2 { format!("{n}+") } else { n.to_string() })) } else { name } }
    pub(super) fn hushed_until(&self, c: usize) -> i64 { self.house.crews[c].me.as_ref().map_or(0, |m| m.hushed).max(0) }
    /// Why nothing can be said under this post, when it hangs on the board of a crew that you are not in, or in which you are to be quiet.
    pub(super) fn board_shut(&self, k: usize) -> Option<String> { let id = &self.house.posts.get(k)?.crew; let c = self.house.crews.iter().position(|c| !id.is_empty() && c.id == *id)?; let until = self.hushed_until(c); if self.house.crews[c].me.is_none() { Some(self.tr("เข้าแก๊งก่อน ถึงจะคุยได้").into()) } else if until > self.now() { Some(self.hushed_till("คุณถูกให้เงียบไว้", until)) } else { None } }
    /// Why nothing can be written there, when it cannot.
    pub(super) fn crew_silent(&self, to: To) -> Option<String> {
        let (c, t) = self.crew_of(to)?; let k = &self.house.crews[c]; let until = self.hushed_until(c); if k.me.is_none() { return Some(self.tr("เข้าแก๊งก่อน ถึงจะคุยได้").into()); }
        if until > self.now() { return Some(self.hushed_till("คุณถูกให้เงียบไว้", until)); } if k.talks[t].mine { return None; }
        let who: Vec<&str> = k.talks[t].say.iter().flatten().filter_map(|id| k.ranks.iter().find(|r| r.id == *id)).map(|r| r.name.as_str()).collect(); Some(if who.is_empty() { self.tr("ห้องนี้มีไว้อ่าน").into() } else { format!("{} {}", self.tr("ห้องนี้เขียนได้เฉพาะ"), who.join(", ")) })
    }
    /// Seconds until one may write there again.
    pub(super) fn slowed(&self, to: To) -> u32 { let Some((c, t)) = self.crew_of(to) else { return 0 }; let slow = self.house.crews[c].talks[t].slow; if slow == 0 || self.crew_may(c, "rooms") || self.crew_may(c, "tidy") { return 0; } self.den.spoke.get(&to).map_or(0, |at| (slow as i64 - (self.now() - at) / 1000).clamp(0, slow as i64) as u32) }
    pub(super) fn said_slow(&mut self, to: To) { if self.crew_of(to).is_some_and(|(c, t)| self.house.crews[c].talks[t].slow > 0) { let now = self.now(); self.den.spoke.insert(to, now); } }
    /// How high somebody stands: the lower the number the higher. The owner over everybody.
    pub(super) fn height(&self, c: usize, owner: bool, ranks: &[String]) -> i32 { if owner { -1 } else { let r = &self.house.crews[c].ranks; r.iter().position(|r| !r.base && ranks.contains(&r.id)).unwrap_or(r.len()) as i32 } }
    pub(super) fn my_height(&self, c: usize) -> i32 { self.house.crews[c].me.as_ref().map_or(i32::MAX, |m| self.height(c, m.owner, &m.ranks)) }

    /// What a press about a crew is called, where only a picture or a colour is on it.
    pub(super) fn crew_deed(&self, d: Do) -> Option<String> {
        let with = |t: &'static str, n: String| Some(format!("{} {n}", self.tr(t)));
        match d {
            Do::New => Some(self.tr("ตั้งแก๊งใหม่").into()), Do::Shown(n) => self.before_called(n), Do::Found => Some(self.tr("ปิดค้นหา").into()), Do::To(c) => with("เปิดแก๊ง", self.crew_name(c)), Do::Join(c) => with("เข้าแก๊ง", self.crew_name(c)), Do::Post(_) => Some(self.tr("ลงอะไรให้แก๊งดู").into()), Do::Tale(c, k) => match self.house.stories.get(k).and_then(|s| self.house.find(&s.by)) { Some(i) => with("สตอรี่ของ", if i == 0 { self.tr("คุณ").into() } else { self.name(i) }), None => with("สตอรี่ในแก๊ง", self.crew_name(c)) }, Do::Tell(_) => Some(self.tr("เพิ่มสตอรี่").into()), Do::Part(c, p) => Some(self.part_name(c, p)),
            Do::Hush(_, _, m) if m > 0 => QUIET.iter().find(|q| q.0 == m).map(|q| format!("{} {}", self.tr("ให้เงียบ"), self.tr(q.1))), Do::Year(k) => with("หน้าตา", ERAS[k].0.into()), Do::Colour(k) => with("สีที่", (k + 1).to_string()), Do::Can(k) => Some(self.tr(CAN[k].1).into()), Do::Listed => Some(self.tr("ให้คนอื่นหาเจอ").into()), Do::Mute(..) => Some(self.tr("ปิดเสียงห้องนี้").into()), Do::Share => Some(self.tr("ส่งให้เพื่อน").into()), Do::Copy => Some(self.tr("คัดลอก").into()), Do::Face => Some(self.tr("เปลี่ยนรูป").into()), _ => None,
        }
    }

    // ---- doing things
    pub(super) fn crew_do(&mut self, d: Do) {
        self.den.wrong = None; if !matches!(d, Do::Sure(_)) { self.den.sure = None; }
        // the sample's crews are nobody's: whoever wants to be in one is asked who they are
        if !self.net.on() && !matches!(d, Do::To(_) | Do::Tale(..) | Do::All | Do::New | Do::Shown(_) | Do::Called | Do::Find | Do::Found | Do::Year(_) | Do::How(_) | Do::Listed | Do::Part(_, Part::Menu | Part::People | Part::Rules)) { return self.open_desk(account::Desk::Up); }
        match d {
            // (where one is looked at already, all there is left to do is to call it something)
            Do::New => { if !self.before_on() { self.before_form(); self.show(Place::Keep(usize::MAX, Part::Make)); } self.write_in("crew-name"); }
            Do::Ask(c, i) => self.ask_into(c, i), Do::Called => { let t = self.text("crew-find").trim().to_string(); self.act(Act::Crew(Do::Found)); self.act(Act::Crew(Do::New)); self.texts.insert("crew-name", t); }
            Do::Shown(n) => self.before_does(n), Do::Find => { self.den.finding = true; self.write_soon("crew-find"); } Do::Found => { self.den.finding = false; self.texts.remove("crew-find"); self.asks.extend([Ask::Blur, Ask::Tick]); self.crew_seek(); }
            Do::To(c) => self.show(Place::Crew(c)), Do::Part(c, p) => { self.leave_form(); self.fill(c, p); self.show(Place::Keep(c, p)); self.net_part(c, p); }
            Do::Again(c, p) => self.crew_again(c, p),
            Do::Days(n) => { self.den.kind.0 = n; self.ask_way_in(); } Do::Uses(n) => { self.den.kind.1 = n; self.ask_way_in(); } Do::Unlink(..) => { self.asks.push(Ask::Tick); self.net_crew_do(d); }
            Do::Save => { let (c, p) = match self.place { Place::Keep(c, p) => (c, p), Place::Crews => (usize::MAX, Part::Make), _ => return }; let id = match p { Part::Make | Part::Front => "crew-name", Part::Rank(_) => "rank-name", _ => "talk-name" }; if self.text(id).trim().is_empty() { self.den.wrong = Some("ตั้งชื่อก่อน"); self.live = id; self.asks.push(Ask::Focus); return; } if self.den.busy { return; } self.den.busy = true; self.asks.extend([Ask::Blur, Ask::Tick]); self.net_crew_save(c, p); }
            Do::Sure(r) => { self.den.sure = Some(r); self.asks.push(Ask::Tick); } Do::Calm => {} Do::All => self.den.all = !self.den.all, Do::More(c) => self.net_people(c, true),
            Do::Notify(c, k) => { if let Some(m) = &mut self.house.crews[c].me { m.notify = HEARD[k as usize].0.into(); } self.asks.push(Ask::Tick); self.net_crew_do(d); }
            Do::Give(c, i, k) => { let Some(id) = self.house.crews[c].ranks.get(k).map(|r| r.id.clone()) else { return }; if let Some(p) = self.den.people.iter_mut().find(|p| p.who == i) { if let Some(n) = p.ranks.iter().position(|r| *r == id) { p.ranks.remove(n); } else { p.ranks.push(id); } } self.asks.push(Ask::Tick); self.net_crew_do(d); }
            Do::Pin(k) => { if let Some(p) = self.house.posts.get_mut(k) { p.pinned = !p.pinned; } self.over = None; self.asks.push(Ask::Tick); self.net_crew_do(d); }
            Do::Tale(c, k) => self.begin_tales(c, (k != usize::MAX).then_some(k)), Do::Tell(c) => self.tell_crew(c), Do::Untell(k) => self.untell(k),
            Do::Post(c) => { let id = self.house.crews[c].id.clone(); self.making_for(&id); } Do::Face => self.asks.push(Ask::Pick { most: 1, from: "any", files: false }),
            Do::Share => if let Some((c, _)) = self.den.link { self.pass_on(super::account::About::Crew(c)); }, Do::Copy => if let Some((_, url)) = self.den.link.clone() { self.asks.push(Ask::Copy { text: url }); self.tell("คัดลอกแล้ว"); },
            Do::Year(k) => self.den.form.year = k, Do::How(k) => { self.den.form.join = k; if k == 2 { self.den.form.listed = false; } } Do::Listed => self.den.form.listed = !self.den.form.listed, Do::Slow(s) => self.den.form.slow = s,
            Do::Can(k) => { let f = &mut self.den.form.can; let id = CAN[k].0; if let Some(n) = f.iter().position(|x| x == id) { f.remove(n); } else { f.push(id.into()); } }
            Do::Colour(k) => { let c = Some(COLOURS[k].to_string()); self.den.form.colour = if self.den.form.colour == c { None } else { c }; }
            Do::Every(say) => { let f = if say { &mut self.den.form.say } else { &mut self.den.form.see }; *f = if f.is_some() { None } else { Some(vec![]) }; }
            Do::Who(say, k) => { let Place::Keep(c, _) = self.place else { return }; let Some(id) = self.house.crews[c].ranks.get(k).map(|r| r.id.clone()) else { return }; let f = if say { &mut self.den.form.say } else { &mut self.den.form.see }; let v = f.get_or_insert_with(Vec::new); if let Some(n) = v.iter().position(|x| *x == id) { v.remove(n); } else { v.push(id); } }
            Do::Join(_) | Do::Leave(_) | Do::End(_) | Do::Hand(..) | Do::Hush(..) | Do::Out(..) | Do::Let(..) | Do::Unban(..) | Do::Up(..) | Do::Drop(..) | Do::Mute(..) => { self.asks.push(Ask::Tick); if let Do::Unban(_, i) = d && let Some(b) = &mut self.den.banned { b.retain(|k| *k != i); } self.net_crew_do(d); }
        }
    }
    /// A form starts with what is so now.
    fn fill(&mut self, c: usize, p: Part) {
        let Some(k) = self.house.crews.get(c).cloned() else { return }; let mut f = Form::default();
        match p {
            Part::Front => { let i = self.crew_room(c); f.year = i.and_then(|i| self.house.rooms[i].era.as_ref()).and_then(|e| ERAS.iter().position(|y| y.0 == e.id)).unwrap_or(0); f.join = JOIN.iter().position(|j| j.0 == k.join).unwrap_or(2); f.listed = k.listed; let name = self.crew_name(c); for (id, t) in [("crew-name", name), ("crew-about", k.about.clone()), ("crew-rules", k.rules.join("\n")), ("crew-handle", self.crew_room(c).map_or(String::new(), |i| self.house.rooms[i].handle.clone()))] { self.texts.insert(id, t); } }
            Part::Rank(n) => { let r = k.ranks.get(n).cloned().unwrap_or_default(); f.can = r.can; f.colour = Some(r.colour).filter(|c| !c.is_empty()); self.texts.insert("rank-name", r.name); }
            Part::Talk(n) => { let t = k.talks.get(n).cloned().unwrap_or_default(); (f.see, f.say, f.slow) = (t.see, t.say, t.slow); let name = self.talk_of(c, n).map_or(String::new(), |t| self.title(t)); self.texts.insert("talk-name", name); }
            Part::People => { self.texts.remove("crew-who"); } Part::Invite => self.den.kind = (0, 0), _ => return }
        self.den.form = f; if !p.writes() { return; } let was = self.written_on(p); self.den.open = Some((c, p, self.den.form.clone(), was));
        // what was left here without saving it is there again
        if self.den.kept.as_ref().is_some_and(|k| k.0 == c && k.1 == p) && let Some((_, _, f, t)) = self.den.kept.take() { self.den.form = f; for (id, t) in fields(p).iter().zip(t) { self.texts.insert(id, t); } }
    }
    fn written_on(&self, p: Part) -> Vec<String> { fields(p).iter().map(|f| self.text(f).to_string()).collect() }
    /// One went away from a page something was written on. It is not saved behind anybody's back, and not thrown away either.
    pub(super) fn leave_form(&mut self) {
        let Some((c, p, f, t)) = self.den.open.take() else { return }; let now = self.written_on(p); if self.den.busy || f == self.den.form && t == now { return; }
        self.den.kept = Some((c, p, self.den.form.clone(), now)); self.tell("ยังไม่ได้บันทึก เปิดหน้านี้อีกทีจะยังอยู่");
    }
    /// Pages, questions and what was kept name a rank or a talk by its place in the list. The list is another one now: each is followed to where
    /// it went, and one that is gone takes its page along.
    pub(super) fn follow(&mut self, c: usize, ranks: &[String], talks: &[String]) {
        let (r, t): (Vec<String>, Vec<String>) = { let k = &self.house.crews[c]; (k.ranks.iter().map(|r| r.id.clone()).collect(), k.talks.iter().map(|t| t.id.clone()).collect()) }; if r == ranks && t == talks { return; }
        let to = |p: Part| match p { Part::Rank(n) if n < ranks.len() => r.iter().position(|x| *x == ranks[n]).map(Part::Rank), Part::Talk(n) if n < talks.len() => t.iter().position(|x| *x == talks[n]).map(Part::Talk), p => Some(p) }; let mine = |p: Place| if let Place::Keep(k, q) = p && k == c { Some(q) } else { None };
        match self.den.sure { Some(Risk::Drop(k, p)) if k == c => self.den.sure = to(p).map(|p| Risk::Drop(c, p)), _ => {} }
        for f in [&mut self.den.open, &mut self.den.kept] { if let Some(o) = f.as_mut().filter(|o| o.0 == c) { match to(o.1) { Some(p) => o.1 = p, None => *f = None } } }
        self.forget_ways(|w| mine(w.place).is_some_and(|p| to(p).is_none())); let go = |p: &mut Place| if let Some(q) = mine(*p).and_then(to) { *p = Place::Keep(c, q); }; go(&mut self.place); go(&mut self.under); for w in &mut self.trail { go(&mut w.place); }
    }

    // ---- the place
    /// All of yours, and others one could walk into.
    pub(super) fn crews(&mut self, pen: &mut Pen) {
        if self.no_crew_yet() { return if (self.den.finding || !self.text("crew-find").trim().is_empty()) && !self.makes_beside() { self.found_page(pen, [0.0, self.top, self.w, self.h], true) } else { self.before_place(pen, self.top, true) }; }
        let (w, h, top, c, wide) = (self.w, self.h, self.top, self.tone(), self.wide()); self.hot(pen, [0.0, top, w, h], Act::Pane(Pane::Crews)); let slid = self.rolled(Pane::Crews); let (x, room) = self.measure(); let room = room.min(1160.0); let x = if wide { ((w - room) / 2.0).round() } else { x };
        let mut y = (top + if wide { 26.0 } else { 6.0 } - slid).round(); let mine = self.my_crews(); let looking = !self.text("crew-find").trim().is_empty(); let gap = if wide { 22.0 } else { 14.0 };
        if wide { pen.text(x, y, self.tr("แก๊ง"), None, Look { size: 24.0, bold: true, ..Look::default() }, c.ink, 1.0); let t = self.tr("ตั้งแก๊งใหม่"); let bw = self.long(pen, t, 14.5, true) + 40.0; self.button(pen, [x + room - bw, y - 4.0, bw, 40.0], t, true, true, Act::Crew(Do::New)); y += 56.0; }
        if !self.net.on() { y += self.sample_note(pen, [x, y, room.min(520.0)], false) + 16.0; }
        // it is not known yet whether there are any: the shape of what may come, and nothing said about it
        if self.crews_wait() { for n in 0..3 { let q = [x, y + n as f32 * (FLAG + gap), room.min(560.0), FLAG]; pen.flat(q, [c.lift[0], c.lift[1], c.lift[2], c.lift[3] * (1.0 - n as f32 * 0.3)], 16.0, 0, 0.0, None); } return; }
        // whoever was asked in sees that before anything else
        if !looking && let Some((k, _)) = self.asked_in() { y += self.asked_flag(pen, k, [x, y, room.min(560.0)]) + 26.0; }
        // a few are seen with their talks, any of which is one press away; many, each by its cloth
        if !looking && !mine.is_empty() { if mine.len() <= FEW { for k in &mine { y += self.front_card(pen, *k, [x, y, room]) + gap; } } else { y = self.flags(pen, &mine, [x, y, room]); } y += 12.0; }
        if self.net.on() { self.finder(pen, "crew-find", "หาแก๊ง หรือวางลิงก์ชวน", [x, y, room.min(480.0)]); y += 56.0; }
        y = self.found_list(pen, [x, y, room]);
        // none of one's own, with others there to see: how one begins stands after them
        if !looking && mine.is_empty() { let t = self.tr("หรือตั้งของตัวเอง"); y += 12.0; self.label(pen, [x, y, room], t, 18.0, true, c.ink); y += 36.0; let t = self.tr("ตั้งแก๊งใหม่"); let bw = self.long(pen, t, 14.5, true) + 44.0; self.button(pen, [x, y, bw, 46.0], t, true, true, Act::Crew(Do::New)); y += 62.0; }
        self.roll(Pane::Crews, y + slid - top - h + 14.0);
    }
    /// Is it still to be heard which are yours, and which doors are open?
    fn crews_wait(&self) -> bool { self.net.on() && self.text("crew-find").trim().is_empty() && self.my_crews().is_empty() && self.asked_in().is_none() && self.crew_unread(usize::MAX, None).is_none() && (self.net.coming() || self.den.doors.is_none()) }
    /// None of yours: then one is looked at that could be (before.rs). Whoever asked you in and whatever door is open is real and comes first: beside it where there is room for that, else in its place.
    pub(super) fn no_crew_yet(&self) -> bool { if !self.net.on() || !self.my_crews().is_empty() || self.crews_wait() { return false; } let n = self.doors_open().len() + usize::from(self.asked_in().is_some()); n == 0 || n <= 2 && self.makes_beside() }
    /// The crew somebody asked you into, and who that was. Gives back how high it is.
    pub(super) fn asked_flag(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 { let c = self.tone(); let t = match self.den.asker { Some(i) => self.tr("{} ชวนคุณเข้าแก๊งนี้").replace("{}", &self.name(i)), None => self.tr("มีคนชวนคุณเข้าแก๊งนี้").into() }; self.label(pen, [x, y, w], &t, 18.0, true, c.ink); self.flag(pen, k, [x, y + 34.0, w, FLAG], true); 34.0 + FLAG }
    /// Those anybody can see, but for the one you were asked into.
    pub(super) fn doors_open(&self) -> Vec<usize> { if self.net.on() { self.den.doors.clone().unwrap_or_default() } else { (0..self.house.crews.len()).collect() }.into_iter().filter(|k| { let c = &self.house.crews[*k]; !c.out && c.me.is_none() && self.den.code.as_ref().is_none_or(|a| a.0 != *k) }).collect() }
    /// The crew somebody asked you into, and the word that lets you in: the link you came by, or one that lies in a chat of yours.
    pub(super) fn asked_in(&self) -> Option<(usize, String)> { let free = |k: usize| self.house.crews.get(k).is_some_and(|c| c.me.is_none() && !c.out && !c.asked); self.den.code.clone().filter(|c| free(c.0)) }
    /// One cloth beside the other, as many as there is room for. Gives back where they end.
    pub(super) fn flags(&mut self, pen: &mut Pen, v: &[usize], [x, y, room]: [f32; 3]) -> f32 {
        let gap = if self.wide() { 22.0 } else { 14.0 }; let cols = if room >= 1000.0 { 3 } else if room >= 640.0 { 2 } else { 1 }; let cw = ((room - gap * (cols - 1) as f32) / cols as f32).floor();
        for (n, k) in v.iter().enumerate() { let q = [x + (n % cols) as f32 * (cw + gap), y + (n / cols) as f32 * (FLAG + gap), cw, FLAG]; if q[1] < pen.clip[3] && q[1] + FLAG > pen.clip[1] { self.flag(pen, *k, q, true); } } y + v.len().div_ceil(cols) as f32 * (FLAG + gap)
    }
    /// Others: by what they are called, or those anybody can see. And when there are none, why. Gives back where they end.
    fn found_list(&mut self, pen: &mut Pen, [x, y, room]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut y = y; let looking = !self.text("crew-find").trim().is_empty(); let found: Vec<usize> = if looking { self.den.found.iter().flatten().copied().filter(|k| !self.house.crews[*k].out).collect() } else { self.doors_open() };
        if !looking && !found.is_empty() { pen.text(x, y, self.tr("ประตูเปิดอยู่"), None, Look { size: 18.0, bold: true, ..Look::default() }, c.ink, 1.0); y += 36.0; }
        let why = self.crew_unread(usize::MAX, None); if self.net.on() && (why.is_some() || looking && (self.den.found.is_none() || found.is_empty() && self.den.seek > 0)) { y += self.not_yet(pen, [x, y, room], why, Act::Crew(Do::Again(usize::MAX, None))); }
        else if looking && found.is_empty() { let q = self.text("crew-find").trim().to_string(); let look = Look { size: 18.0, bold: true, max: room.min(520.0), ..Look::default() }; let t = self.tr("ไม่เจอแก๊งชื่อ “{}”").replace("{}", &q); let t = pen.kit.ty.cut(&t, None, look, 2).unwrap_or(t); y += 8.0; y += pen.text(x, y, &t, None, look, c.ink, 1.0)[1] + 6.0; y += pen.text(x, y, self.tr("บางแก๊งไม่ขึ้นในค้นหา ขอลิงก์จากคนข้างในแล้ววางตรงนี้ได้เลย"), None, Look { size: 14.5, lead: 1.42, max: room.min(520.0), ..Look::default() }, c.soft, 1.0)[1] + 16.0;
            // what was looked for may as well be begun
            let look = Look { size: 14.5, bold: true, ..Look::default() }; let t = self.tr("ตั้งแก๊งชื่อ “{}”").replace("{}", &q); let t = self.fit(pen, &t, look, room - 44.0); let bw = self.long(pen, &t, 14.5, true) + 44.0; self.button(pen, [x, y, bw, 46.0], &t, true, true, Act::Crew(Do::Called)); y += 62.0; }
        self.flags(pen, &found, [x, y, room])
    }
    /// Looking for one, with the whole of the place for what is found. `field`: what is looked for is written here too, and not beside it.
    pub(super) fn found_page(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4], field: bool) {
        let c = self.tone(); pen.flat([x, y, w, h], c.paper, 0.0, 0, 0.0, None); self.hot(pen, [x, y, w, h], Act::Pane(Pane::Crews)); let slid = self.rolled(Pane::Crews); let clip = held(pen, [x, y, w, h]); let e = if self.wide() { 32.0 } else { 14.0 }; let (l, room) = (x + e, (w - e * 2.0).min(1160.0)); let mut at = y + if self.wide() { 28.0 } else { 6.0 } - slid;
        if field { self.finder(pen, "crew-find", "หาแก๊ง หรือวางลิงก์ชวน", [l, at, room.min(520.0) - 48.0]); self.knob(pen, [l + room.min(520.0) - 20.0, at + 20.0], icons::CLOSE, 19.0, c.ink, Act::Crew(Do::Found)); at += 60.0; }
        if self.text("crew-find").trim().is_empty() && self.crew_unread(usize::MAX, None).is_none() { at += pen.text(l, at, self.tr("พิมพ์ชื่อแก๊ง หรือวางลิงก์ที่เพื่อนส่งให้"), None, Look { size: 14.5, max: room, ..Look::default() }, c.soft, 1.0)[1]; } else { at = self.found_list(pen, [l, at, room]); }
        self.roll(Pane::Crews, at + slid - y - h + 14.0); pen.clip = clip;
    }
    /// One of yours as it stands when there are few: its cloth, on it the talks talked in last, each a door, and what hung on its board last.
    fn front_card(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 {
        let Some(i) = self.crew_room(k) else { return 0.0 }; let s = self.dressy(i); let s = s.as_ref(); let side = w >= 720.0; let mut v: Vec<usize> = (0..self.house.crews[k].talks.len()).filter(|t| self.talk_of(k, *t).is_some()).collect(); v.sort_by_key(|t| std::cmp::Reverse(self.talk_line(k, *t).1)); v.truncate(if side { 3 } else { 2 }); let row = 58.0; let rows = v.len() as f32 * row + 8.0;
        let e = if s.is_some() { 11.0 } else { 0.0 }; let gap = if s.is_some() { 0.0 } else { 14.0 }; let up = if v.is_empty() { FLAG } else if side { FLAG.max(rows + e * 2.0) } else { FLAG + gap + rows + e }; let hung = self.lately_hung(pen, k, s, [x + e, w - e * 2.0], None); let h = if hung > 0.0 { up + if s.is_some() { 4.0 } else { gap } + hung + e } else { up }; let r = [x, y, w, h]; if y > pen.clip[3] || y + h < pen.clip[1] { return h; } let clip = held(pen, r);
        // (where a place is one photograph, its name is written on that, and the talks lie under it or beside it)
        let photo = s.is_some_and(|s| s.year.photograph().is_some()); match s { Some(_) if photo => pen.flat(r, [0.09, 0.09, 0.1, 1.0], 0.0, 0, 0.0, None), Some(s) => self.weave(pen, s, r, r, 1.0, 0.0), None => {} }
        let fw = if v.is_empty() || !side { w } else { (w * 0.46).round() }; self.flag(pen, k, [x, y, fw, if side { up } else { FLAG }], photo || s.is_none());
        if !v.is_empty() { let q = if side { [x + fw + gap, y + e + if e > 0.0 { 6.0 } else { 0.0 }, w - fw - gap - e, up - e * 2.0 - if e > 0.0 { 6.0 } else { 0.0 }] } else { [x + e, y + FLAG + gap, w - e * 2.0, rows] };
            self.within(s, |a| { if photo { a.skin = Some(NIGHT); } let c = a.tone(); match s { Some(_) if photo => {} Some(s) => a.panel(pen, s, q), None => pen.flat(q, c.lift, 16.0, 0, 0.0, None) } let from = q[1] + ((q[3] - v.len() as f32 * row) / 2.0).max(4.0); for (n, t) in v.iter().enumerate() { a.one_door(pen, k, s.filter(|_| !photo), *t, [q[0], from + n as f32 * row, q[2], row], false); } }); }
        if hung > 0.0 { self.within(s, |a| { if photo { a.skin = Some(NIGHT); } a.lately_hung(pen, k, s, [x + e, w - e * 2.0], Some(y + h - e - hung)); }); } pen.clip = clip; h
    }
    /// For whoever has nobody here yet: the crews they are in, else those anybody may walk into, where somebody is now before the others. (And whether they are yours.)
    pub(super) fn open_doors(&self, n: usize) -> (Vec<usize>, bool) {
        if !self.net.on() || !self.friendless() { return (vec![], false); } let mut v = self.my_crews(); if !v.is_empty() { v.truncate(n); return (v, true); }
        v = self.den.doors.iter().flatten().copied().filter(|k| self.house.crews.get(*k).is_some_and(|k| !k.out && !k.asked && k.me.is_none() && k.join == "open")).collect(); v.sort_by_key(|k| { let k = &self.house.crews[*k]; std::cmp::Reverse((k.here > 0, k.many)) }); v.truncate(n); (v, false)
    }
    /// They stand where there would be people. `y` `None`: only how high that is, and nothing at all where there is none.
    pub(super) fn doors_here(&mut self, pen: &mut Pen, [x, w]: [f32; 2], y: Option<f32>, n: usize) -> f32 {
        let (v, mine) = self.open_doors(n); if v.is_empty() { return 0.0; } let c = self.tone(); let h = 32.0 + v.len() as f32 * (FLAG + 12.0) + 16.0; let Some(y) = y else { return h };
        self.label(pen, [x, y, w], self.tr(if mine { "แก๊งของคุณ" } else { "เข้าไปคุยได้เลย" }), 17.0, true, c.ink); for (n, k) in v.into_iter().enumerate() { let r = [x, y + 32.0 + n as f32 * (FLAG + 12.0), w, FLAG]; if r[1] < pen.clip[3] && r[1] + FLAG > pen.clip[1] { self.flag(pen, k, r, true); } } h
    }
    /// A crew as it is seen from outside: its cloth, its sticker, its name in its letters, who is there and what was said last. Pressed, it opens.
    /// `cloth`: is that still to be laid under it?
    fn flag(&mut self, pen: &mut Pen, k: usize, r: [f32; 4], cloth: bool) {
        let Some(i) = self.crew_room(k) else { return }; let s = self.dressy(i); let s = s.as_ref(); let [x, y, w, h] = r; let clip = held(pen, r); let e = if s.is_some() { 11.0 } else { 0.0 }; let q = [x + e, y + e + 6.0, w - e * 2.0, h - e * 2.0 - 6.0];
        // in some years a place was one photograph, and its name written on it
        let photo = s.is_some_and(|s| s.year.photograph().is_some());
        if cloth { match s { Some(_) if photo => self.photograph(pen, i, r, [0.3, 0.72]), Some(s) => self.weave(pen, s, r, r, 1.0, 0.0), None => { let c = self.tone(); pen.flat(r, c.lift, 16.0, 0, 0.0, None); } } }
        self.within(s, |a| {
            if photo { a.skin = Some(NIGHT); } let c = a.tone(); if let Some(s) = s.filter(|_| !photo) { a.panel(pen, s, q); } let z = if photo { -8.0 } else { 88.0 }; let l = q[0] + 12.0; let mid = [l + z / 2.0, q[1] + q[3] / 2.0 - 5.0]; let tx = l + z + 14.0; let kr = &a.house.crews[k]; let (many, here, joined, asked, join) = (kr.many, kr.here, kr.me.is_some(), kr.asked, kr.join.clone()); let named: u32 = kr.talks.iter().map(|t| t.named).sum::<u32>() + kr.asks; let end = q[0] + q[2] - 14.0;
            match s { Some(_) if photo => {} Some(s) => a.stamp(pen, s, mid, z, -0.05), None => a.portrait(pen, i, [mid[0] - z / 2.0, mid[1] - z / 2.0], z, None) }
            let name = a.name(i); let room = end - tx - if named > 0 { 30.0 } else { 0.0 }; match s { Some(_) if photo => { suit::thin(pen, &name, [tx, q[1] + 6.0, room], 30.0, [1.0; 4]); }, Some(s) => { a.titled(pen, s, &name, [tx, q[1] + 11.0, room], 24.0, q[1] + 45.0); } None => { a.label(pen, [tx, q[1] + 11.0, room], &name, 20.0, true, c.ink); } } if named > 0 { a.count(pen, [end - 8.0, q[1] + 26.0], named, c.paper); }
            let mut line = format!("{many} {}", a.tr("คน")); if here > 0 { line = format!("{line}, {here} {}", a.tr("อยู่ตอนนี้").to_lowercase()); pen.dot([tx + 4.0, q[1] + 55.0], 4.0, [0.12, 0.75, 0.36], 1.0); } let new = a.tale_count(k)[1]; if new > 0 && a.tale_crews().contains(&k) { line = format!("{line}, {}", a.tr("{} สตอรี่ใหม่").replace("{}", &new.to_string())); } let dx = if here > 0 { 14.0 } else { 0.0 }; a.label(pen, [tx + dx, q[1] + 45.0, end - tx - dx], &line, 13.0, false, c.soft); let ly = q[1] + q[3] - 38.0;
            if joined {
                // what was said last, wherever that was
                let last = (0..a.house.crews[k].talks.len()).map(|t| (a.talk_line(k, t), t)).max_by_key(|x| x.0.1); if let Some((t, sign)) = a.heard_in(k) { let ink = s.map_or(c.ink, |s| { let q = a.cloth(s).accent; clear([q[0], q[1], q[2]], c.paper) }); pen.icon([tx + 8.0, ly + 16.0], sign, 16.0, if photo { c.ink } else { ink }, 1.0); a.label(pen, [tx + 21.0, ly + 6.0, end - tx - 21.0], &t, 14.0, true, c.ink); } else if let Some(((t, _), n)) = last.filter(|x| !x.0.0.is_empty()) { let new = a.unread_in(k, n); let room = end - tx - if new { 16.0 } else { 0.0 }; a.label(pen, [tx, ly + 6.0, room], &t, 14.0, new, c.ink); if new { pen.dot([end - 5.0, ly + 16.0], 4.5, hex3(RED), 1.0); } } else { let t = a.house.crews[k].about.clone(); a.label(pen, [tx, ly + 6.0, end - tx], &t, 14.0, false, c.soft); }
            } else { let about = a.house.crews[k].about.clone(); let t = a.tr(if asked { "รอคนรับ" } else if join == "open" || a.den.code.as_ref().is_some_and(|c| c.0 == k) { "เข้าเลย" } else { "ขอเข้า" }); let bw = a.long(pen, t, 13.5, true) + 28.0; a.label(pen, [tx, ly + 6.0, end - tx - bw - 10.0], &about, 13.5, false, c.ink); a.glow(pen, r, if s.is_some() { 0.0 } else { 16.0 }); a.hot(pen, r, Act::Crew(Do::To(k))); let b = [end - bw, ly, bw, 32.0]; if !asked { let read = !a.house.crews[k].rules.is_empty(); a.button(pen, b, t, true, true, Act::Crew(if read { Do::To(k) } else { Do::Join(k) })); } else { a.label(pen, [end - bw + 14.0, ly + 7.0, bw], t, 13.5, true, c.soft); } return; }
            a.glow(pen, r, if s.is_some() { 0.0 } else { 16.0 }); a.hot(pen, r, Act::Crew(Do::To(k)));
        });
        pen.clip = clip;
    }
    /// Its picture from edge to edge, darker towards the foot (`dim`: at the top, and there), so that white can be read on it.
    pub(super) fn photograph(&mut self, pen: &mut Pen, i: usize, r: [f32; 4], dim: [f32; 2]) { let key = self.house.rooms[i].face.clone(); let p = self.pic(if key.is_empty() { "era/t_pine.jpg" } else { &key }); pen.flat(r, [0.09, 0.09, 0.1, 1.0], 0.0, 0, 0.0, None); let u = pen.crop(p, r[2], r[3]); pen.art(r, p, Some(u), 0.0, Fix::default(), None, None); pen.fade(r, [0.0; 3], dim, [0.0, 1.0], [0.0, 1.0], 0.0); }
    /// Somewhere to say which one, or whom, is looked for.
    pub(super) fn finder(&mut self, pen: &mut Pen, id: &'static str, hint: &'static str, [x, y, w]: [f32; 3]) { let c = self.tone(); pen.flat([x, y, w, 40.0], c.lift, 20.0, 0, 0.0, None); pen.icon([x + 21.0, y + 20.0], icons::SEARCH, 16.0, c.soft, 1.0); let hint = self.tr(hint); self.slot(pen, Slot { id, at: [x + 40.0, y + 8.0, w - 56.0, 24.0], hit: [x, y, w, 40.0], hint, size: 15.0, lines: false, secret: false }); }

    /// One crew: its front, or one of its talks, or something about it. Where there is room its talks stay beside whatever is open.
    pub(super) fn crew(&mut self, pen: &mut Pen, k: usize, p: Option<Part>) {
        let (w, h, top, full) = (self.w, self.h, self.top, self.full); let foot = self.floor(); let made = k < self.house.crews.len(); let s = self.crew_room(k).and_then(|i| self.dressy(i)); let s = s.as_ref();
        if !self.wide() {
            if let Some(to) = self.chat.filter(|_| p.is_none()) { return self.talk(pen, to, "talk", [0.0, 0.0, w, foot]); }
            if !made { self.before_place(pen, top + HEAD, false); let t = self.part_name(k, Part::Make); self.head_line(pen, None, &t, "", None); return; }
            if let Some(p) = p { let t = self.part_name(k, p); let name = if made { self.crew_name(k) } else { String::new() }; self.keep(pen, k, p, [0.0, top + HEAD, w, foot - top - HEAD]); self.head_line(pen, None, &t, &name, None); return; }
            return self.within(s, |a| a.whole_crew(pen, k, s, [0.0, 0.0, w, full]));
        }
        if !made { return self.before_place(pen, top, false); }
        // beside: which crew it is, its board, its talks
        self.within(s, |a| { let c = a.tone(); let r = [0.0, top, BESIDE, h]; match s { Some(s) => a.paper(pen, s, r), None => pen.flat(r, c.paper, 0.0, 0, 0.0, None) } a.hot(pen, r, Act::Pane(Pane::Doors)); let clip = held(pen, r); let slid = a.rolled(Pane::Doors); let mut y = top + 12.0 - slid; y += a.hero(pen, k, s, [10.0, y, BESIDE - 20.0], true) + 10.0; y += a.together(pen, k, s, [10.0, y, BESIDE - 20.0], true); y += a.doors(pen, k, s, [10.0, y, BESIDE - 20.0], true) + 10.0; if a.house.crews[k].me.is_none() { let t = a.tr("รายงานแก๊งนี้"); let q = [10.0, y, BESIDE - 20.0, 48.0]; match s { Some(s) => a.panel(pen, s, q), None => pen.flat(q, c.lift, 18.0, 0, 0.0, None) } a.desk_row(pen, [10.0, y, BESIDE - 20.0], icons::FLAG, t, "", tell(k), false); y += 58.0; } a.roll(Pane::Doors, y + slid - top - h + 6.0); pen.clip = clip; });
        let c = self.tone(); pen.flat([BESIDE, top, 1.0, h], c.line, 0.0, 0, 0.0, None); let x = BESIDE + 1.0; let q = [x, top, w - x, h];
        match (self.chat.filter(|_| p.is_none()), p) {
            (Some(to), _) => self.talk(pen, to, "talk", [x, top, w - x, foot - top]), (_, Some(p)) => self.keep(pen, k, p, q),
            _ => self.within(s, |a| { if let Some(s) = s { a.paper(pen, s, q); } a.hot(pen, q, Act::Pane(Pane::Crew(k))); let clip = held(pen, [x, top, w - x, h]); let slid = a.rolled(Pane::Crew(k)); /* (on the sheet between what a year has at its two sides, and never over its edge) */ let edge = s.map_or(0.0, |s| a.edge(s, q[2])); let room = (w - x - (edge * 2.0 + 28.0).max(48.0)).min(hang::COLUMN); let l = (x + (w - x - room) / 2.0).round(); let y = a.board(pen, k, s, [l, top + 22.0 - slid, room]); a.roll(Pane::Crew(k), y + slid - top - h + 20.0); pen.clip = clip; })
        }
    }
    /// A phone's window full of a crew: who they are, the doors, the board.
    fn whole_crew(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, r: [f32; 4]) {
        let (w, full, c) = (r[2], r[3], self.tone()); let photo = s.is_some_and(|s| s.year.photograph().is_some()) && self.rolled(Pane::Crew(k)) < 330.0; self.touch.brow = if photo { [1.0; 3] } else { c.ink }; match s { Some(s) => self.paper(pen, s, r), None => pen.flat(r, c.paper, 0.0, 0, 0.0, None) } self.hot(pen, r, Act::Pane(Pane::Crew(k))); let slid = self.rolled(Pane::Crew(k)); let mut y = (self.roof_of_page() + 4.0 - slid).round();
        // (a window that is a little wider than a phone has the year's photograph at its two sides: everything lies on the sheet between them)
        let e = s.map_or(0.0, |s| self.edge(s, w)); let (l, room) = (e + 10.0, w - e * 2.0 - 20.0);
        // From top to bottom: who they are, who is together right now, their stories, the talks, the board.
        y += self.hero(pen, k, s, [l, y, room], false) + 12.0;
        y += self.together(pen, k, s, [l, y, room], false);
        y += self.tale_strip(pen, k, s, [l, y, room]);
        y += self.doors(pen, k, s, [l, y, room], false) + 22.0; y = self.board(pen, k, s, [e, y, w - e * 2.0]); self.roll(Pane::Crew(k), y + slid - full + self.safe[1] + 20.0);
    }
    /// Over it on a phone: the way back, and all there is to do. When its name has gone by, that too.
    pub(super) fn crew_head(&mut self, pen: &mut Pen, k: usize) {
        let s = self.crew_room(k).and_then(|i| self.dressy(i)); let s = s.as_ref(); let past = self.rolled(Pane::Crew(k)) > 118.0; let act = Act::Crew(Do::Part(k, Part::Menu)); let inn = self.house.crews[k].me.is_some();
        self.within(s, |a| { let c = a.tone(); if past { let (n, t) = (a.crew_name(k), a.how_many(k)); let at = a.head_line(pen, s, &n, &t, None); if inn { a.knob(pen, at, icons::MORE, 21.0, c.ink, act); } else { a.knob(pen, at, icons::FLAG, 19.0, c.ink, tell(k)); } return; } let y = a.safe[0] + bar::TOP / 2.0 + 2.0; let r = a.w - a.corner[1] - 14.0; a.bead(pen, [a.left() + 17.0, y], icons::LEFT, 19.0, &c, Act::Back); if !inn { a.bead(pen, [r - 19.0, y], icons::FLAG, 18.0, &c, tell(k)); } if inn { a.bead(pen, [r - 19.0, y], icons::MORE, 19.0, &c, act); if a.crew_may(k, "invite") { a.bead(pen, [r - 65.0, y], icons::INVITE, 19.0, &c, Act::Crew(Do::Part(k, Part::Invite))); } } });
    }
    fn how_many(&self, k: usize) -> String { let c = &self.house.crews[k]; let t = format!("{} {}", c.many, self.tr("คน")); if c.here > 0 { format!("{t}, {} {}", c.here, self.tr("อยู่ตอนนี้").to_lowercase() /* (in the middle of a line, in English too) */) } else { t } }
    /// Who they are: the sticker, the name as large as it fits, what they say of themselves and who is there.
    fn hero(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3], small: bool) -> f32 {
        let Some(i) = self.crew_room(k) else { return 0.0 }; if !small && s.is_some_and(|s| s.year.photograph().is_some()) { return self.photo_hero(pen, k, s, i, [x, y, w]); } let c = self.tone(); let z = if small { 74.0 } else { 124.0 }; let up = z * 0.62; let pad = if small { 14.0 } else { 18.0 }; let kr = self.house.crews[k].clone(); let name = self.name(i); let size = if small { 22.0 } else { 34.0 }; let inner = w - pad * 2.0;
        let look = Look { size: if small { 13.5 } else { 15.0 }, max: inner, lead: 1.44, ..Look::default() }; let about = if small { pen.kit.ty.cut(&kr.about, None, look, 3).unwrap_or(kr.about.clone()) } else { kr.about.clone() }; let ah = if about.is_empty() { 0.0 } else { pen.kit.ty.measure(&about, None, look).1 + 12.0 };
        let faces: Vec<usize> = kr.faces.iter().filter_map(|f| self.house.find(f)).take(5).collect(); let join = kr.me.is_none(); let rules = if join && !small { kr.rules.clone() } else { vec![] }; let rl = Look { max: inner - 26.0, ..look }; let rh: Vec<f32> = rules.iter().map(|r| pen.kit.ty.measure(r, None, rl).1 + 8.0).collect(); let rsum = if rules.is_empty() { 0.0 } else { rh.iter().sum::<f32>() + 34.0 }; let bh = if join { 60.0 } else { 0.0 };
        let from = y + up; let ph = z - up + 8.0 + size * 1.5 + 26.0 + ah + rsum + bh + pad; let p = [x, from, w, ph]; match s { Some(s) => self.panel(pen, s, p), None => pen.flat(p, c.lift, 18.0, 0, 0.0, None) }
        let m = [x + pad + z / 2.0, y + z / 2.0 + 2.0]; match s { Some(s) => self.stamp(pen, s, m, z, -0.05), None => self.portrait(pen, i, [m[0] - z / 2.0, m[1] - z / 2.0], z, None) }
        // whoever is there, beside the sticker: that is who it is about
        let f = if small { 24.0 } else { 34.0 }; let step = f * 0.8; let mut fx = x + w - pad - f; for (n, q) in faces.iter().enumerate().rev() { let _ = n; let cy = from + (z - up) / 2.0 + 6.0; match self.dressy(*q) { Some(o) if !small => self.stamp(pen, &o, [fx + f / 2.0, cy], f * 1.12, [-0.08, 0.06, -0.03, 0.09, -0.06][n % 5]), _ => self.portrait(pen, *q, [fx, cy - f / 2.0], f, None) } fx -= step; } if !faces.is_empty() && !join { let r = [fx, from, x + w - fx, z - up + 10.0]; self.hot(pen, r, Act::Crew(Do::Part(k, Part::People))); }
        let mut at = from + z - up + 8.0; match s { Some(s) => { self.titled(pen, s, &name, [x + pad, at, inner], size, at + size * 1.5); } None => { self.label(pen, [x + pad, at, inner], &name, size, true, c.ink); } } at += size * 1.5;
        let t = self.how_many(k); let dx = if kr.here > 0 { pen.dot([x + pad + 5.0, at + 9.5], 4.5, [0.12, 0.75, 0.36], 1.0); 16.0 } else { 0.0 }; let tw = self.label(pen, [x + pad + dx, at, inner - dx], &t, 13.5, true, c.soft); if !join { self.hot(pen, [x + pad, at - 8.0, tw + dx + 8.0, 34.0], Act::Crew(Do::Part(k, Part::People))); } at += 26.0;
        if ah > 0.0 { pen.text(x + pad, at, &about, None, look, c.ink, 1.0); at += ah; }
        if rsum > 0.0 { pen.text(x + pad, at + 4.0, self.tr("กติกาของแก๊ง"), None, Look { size: 13.5, bold: true, ..Look::default() }, c.soft, 1.0); at += 30.0; for (n, r) in rules.iter().enumerate() { pen.text(x + pad, at, &format!("{}", n + 1), None, Look { bold: true, ..rl }, c.soft, 1.0); pen.text(x + pad + 26.0, at, r, None, rl, c.ink, 1.0); at += rh[n]; } at += 4.0; }
        if join { self.way_in(pen, k, [x + pad, at + 6.0, inner]); }
        up + ph
    }
    /// The same where a place is one photograph: it goes up to the edge of the glass, and everything about them written on it or under it.
    fn photo_hero(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, i: usize, [x, y, w]: [f32; 3]) -> f32 {
        let kr = self.house.crews[k].clone(); let from = y - self.roof_of_page() - 4.0; let r = [x - 10.0, from, w + 20.0, 392.0]; let foot = from + r[3]; let up = from.max(0.0); self.photograph(pen, i, [r[0], from - up, r[2], r[3] + up], [0.12, 0.78]); let (l, inner) = (x + 10.0, w - 20.0); let name = self.name(i); let join = kr.me.is_none(); let people = Act::Crew(Do::Part(k, Part::People));
        let faces: Vec<usize> = kr.faces.iter().filter_map(|f| self.house.find(f)).take(5).collect(); let _ = s; suit::thin(pen, &name, [l, foot - 104.0, inner], 44.0, [1.0; 4]);
        let t = self.how_many(k); let dx = if kr.here > 0 { pen.dot([l + 5.0, foot - 28.5], 4.5, [0.2, 0.85, 0.45], 1.0); 16.0 } else { 0.0 }; self.label(pen, [l + dx, foot - 38.0, inner], &t, 14.0, true, WHITE); let mut fx = x + w - 10.0 - 32.0; for q in faces.iter().rev() { pen.flat([fx - 1.5, foot - 45.5, 35.0, 35.0], [0.08, 0.08, 0.09, 1.0], 17.5, 0, 0.0, None); self.portrait(pen, *q, [fx, foot - 44.0], 32.0, None); fx -= 24.0; } if !join { self.hot(pen, [r[0], foot - 52.0, r[2], 52.0], people); }
        let c = self.tone(); let look = Look { size: 16.0, max: inner, lead: 1.46, ..Look::default() }; let mut at = foot + 16.0; if !kr.about.is_empty() { at += pen.text(l, at, &kr.about, None, look, c.ink, 1.0)[1] + 12.0; }
        if join { for (n, r) in kr.rules.iter().enumerate() { let rl = Look { size: 15.0, max: inner - 26.0, ..look }; pen.text(l, at, &format!("{}", n + 1), None, Look { bold: true, ..rl }, c.soft, 1.0); at += pen.text(l + 26.0, at, r, None, rl, c.ink, 1.0)[1] + 8.0; } self.way_in(pen, k, [l, at + 6.0, inner]); at += 62.0; } at - y
    }
    /// The button to come in by, or what became of having asked.
    fn way_in(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) { let kr = &self.house.crews[k]; let (t, on) = if kr.asked { ("ขอเข้าแล้ว รอคนรับ", false) } else if kr.join == "ask" && self.den.code.as_ref().is_none_or(|c| c.0 != k) { ("ขอเข้าแก๊งนี้", true) } else { ("เข้าแก๊ง", true) }; let t = self.tr(t); let r = [x, y, w, 46.0]; self.button(pen, r, t, on, on, Act::Crew(Do::Join(k))); if !on { self.hot(pen, r, Act::Crew(Do::Leave(k))); } }
    /// The talks, each a door: what was said last behind it, and who stands in it.
    fn doors(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3], small: bool) -> f32 {
        let c = self.tone(); let n = self.house.crews[k].talks.len(); if self.house.crews[k].me.is_none() { return 0.0; } let rooms = self.crew_may(k, "rooms"); let row = if small { 50.0 } else { 58.0 }; let cut = !small && !self.den.all && n > DOORS + 1; let shown = if cut { DOORS } else { n }; let head = if small { row } else { 0.0 }; let more = if cut || rooms { 44.0 } else { 0.0 }; let h = head + shown as f32 * row + more + 8.0;
        let waits = if self.crew_may(k, "keep") { self.house.crews[k].asks } else { 0 }; let y = if waits > 0 { let r = [x, y, w, 50.0]; self.box_to_press(pen, s, r, 18.0); pen.icon([x + 26.0, y + 25.0], icons::DOOR, 20.0, c.ink, 1.0); let t = self.tr("{} คนขอเข้าแก๊ง").replace("{}", &waits.to_string()); self.label(pen, [x + 48.0, y + 14.5, w - 90.0], &t, 15.0, true, c.ink); self.count(pen, [x + w - 22.0, y + 25.0], waits, c.paper); self.hot(pen, r, Act::Crew(Do::Part(k, Part::Asks))); y + 60.0 } else { y };
        let alone = self.house.crews[k].many <= 1 && self.crew_may(k, "invite"); let y = if alone { let t = self.tr("ชวนคนเข้า"); self.button(pen, [x, y, w, 48.0], t, true, true, Act::Crew(Do::Part(k, Part::Invite))); y + 60.0 } else { y };
        match s { Some(s) => self.panel(pen, s, [x, y, w, h]), None => pen.flat([x, y, w, h], c.lift, 18.0, 0, 0.0, None) } let mut at = y + 4.0; let ink = s.map_or(c.ink, |s| { let a = self.cloth(s).accent; clear([a[0], a[1], a[2]], c.paper) });
        let inner = |r: [f32; 4]| [r[0] + 4.0, r[1] + 2.0, r[2] - 8.0, r[3] - 4.0]; let chosen = |a: &App, pen: &mut Pen, r: [f32; 4]| { let i = a.tone().ink; pen.flat(inner(r), [i[0], i[1], i[2], 0.12], 8.0, 0, 0.0, None); };
        // on a wide window the board is one of the things to choose beside the talks
        if small { let r = [x, at, w, row]; if self.place == Place::Crew(k) && self.chat.is_none() { chosen(self, pen, r); } self.glow(pen, inner(r), 8.0); pen.icon([x + 26.0, at + row / 2.0], icons::PIN, 19.0, ink, 1.0); let t = self.tr("บอร์ด"); self.label(pen, [x + 48.0, at + row / 2.0 - 10.5, w - 60.0], t, 15.0, true, c.ink); self.hot(pen, r, Act::Crew(Do::To(k))); at += row; }
        for t in 0..shown {
            self.one_door(pen, k, s, t, [x, at, w, row], small); at += row;
        }
        if more > 0.0 { let mut l = x + 14.0; if cut { let t = self.tr("อีก {} ห้อง").replace("{}", &(n - shown).to_string()); let tw = self.label(pen, [l, at + 11.0, w * 0.5], &t, 14.0, true, c.ink); self.hot(pen, [l - 6.0, at, tw + 16.0, 42.0], Act::Crew(Do::All)); l += tw + 26.0; } if rooms { pen.icon([l + 12.0, at + 21.0], icons::ADD, 17.0, c.soft, 1.0); let t = self.tr("เปิดห้องคุยใหม่"); let tw = self.label(pen, [l + 34.0, at + 11.0, w - 60.0], t, 14.0, false, c.soft); let _ = tw; self.hot(pen, [l - 6.0, at, x + w - l, 42.0], Act::Crew(Do::Part(k, Part::Talk(usize::MAX)))); } }
        let mut tall = h + if alone { 60.0 } else { 0.0 } + if waits > 0 { 60.0 } else { 0.0 };
        // where there is no bar over it to hold them, the rest is to be done from here
        if small { let mut all = vec![]; if self.crew_may(k, "invite") && !alone { all.push((icons::INVITE, "ชวนคนเข้า", Part::Invite)); } all.push((icons::PEOPLE_LINE, "คนในแก๊ง", Part::People)); all.push((icons::MORE, "เรื่องของแก๊ง", Part::Menu)); let q = [x, y + h + 10.0, w, all.len() as f32 * 46.0 + 8.0]; match s { Some(s) => self.panel(pen, s, q), None => pen.flat(q, c.lift, 18.0, 0, 0.0, None) } let mut at = q[1] + 4.0; for (path, t, p) in all { let r = [x, at, w, 46.0]; if self.place == Place::Keep(k, p) { chosen(self, pen, r); } self.glow(pen, inner(r), 8.0); pen.icon([x + 26.0, at + 23.0], path, 19.0, ink, 1.0); let t = self.tr(t); self.label(pen, [x + 48.0, at + 12.5, w - 60.0], t, 15.0, false, c.ink); self.hot(pen, r, Act::Crew(Do::Part(k, p))); at += 46.0; } tall += q[3] + 10.0; }
        tall
    }
    /// One of them: what is there, who stands in it, what was said last.
    fn one_door(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, t: usize, r: [f32; 4], small: bool) {
        let Some(to) = self.talk_of(k, t) else { return }; let [x, at, w, row] = r; let c = self.tone(); let ink = s.map_or(c.ink, |s| { let a = self.cloth(s).accent; clear([a[0], a[1], a[2]], c.paper) }); let inner = |r: [f32; 4]| [r[0] + 4.0, r[1] + 2.0, r[2] - 8.0, r[3] - 4.0]; if self.wide() && self.chat == Some(to) && self.place == Place::Crew(k) { pen.flat(inner(r), [c.ink[0], c.ink[1], c.ink[2], 0.12], 8.0, 0, 0.0, None); } self.glow(pen, inner(r), 8.0); let d = self.house.crews[k].talks[t].clone(); let (line, _) = self.talk_line(k, t); let new = self.unread_in(k, t); let path = if self.call_at(to).is_some() { icons::MIC } else if let Some(p) = self.on_sign(to) { p } else { sign(&d) };
        pen.icon([x + 26.0, at + row / 2.0], path, 21.0, ink, 1.0); let mut end = x + w - 14.0; if d.named > 0 { self.count(pen, [end - 8.0, at + row / 2.0], d.named, c.paper); end -= 28.0; } else if new { pen.dot([end - 5.0, at + row / 2.0], 4.5, hex3(RED), 1.0); end -= 18.0; }
        let here: Vec<usize> = d.here.iter().filter_map(|h| self.house.find(h)).take(3).collect(); for q in here.iter().rev() { let z = 24.0; end -= z * 0.72; pen.flat([end - z * 0.28 - 1.5, at + row / 2.0 - z / 2.0 - 1.5, z + 3.0, z + 3.0], c.paper, z, 0, 0.0, None); self.portrait(pen, *q, [end - z * 0.28, at + row / 2.0 - z / 2.0], z, None); } if !here.is_empty() { end -= 14.0; }
        let room = end - x - 48.0; let name = self.title(to); let quiet = self.hushed(to) == Some(true); let one = line.is_empty() || small && !new; let ty = if one { at + row / 2.0 - 10.5 } else { at + row / 2.0 - 21.0 }; let nw = self.label(pen, [x + 48.0, ty, room - if quiet { 20.0 } else { 0.0 }], &name, 15.0, new || !small, if quiet { c.soft } else { c.ink }); if quiet { pen.icon([x + 58.0 + nw, ty + 10.0], icons::HUSH, 14.0, c.soft, 1.0); } if !one { self.label(pen, [x + 48.0, ty + 22.0, room], &line, 13.0, false, if new { c.ink } else { c.soft }); }
        self.hot(pen, r, Act::Open(to));
    }
    /// The board: a place to put something up, what is pinned, and then everything, the newest first. Gives back where it ends.
    fn board(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let wide = self.wide(); let id = self.house.crews[k].id.clone(); let (l, room) = if wide { (x, w) } else { (x + 10.0, w - 20.0) }; let mut at = y; let inn = self.house.crews[k].me.is_some();
        let mut v: Vec<usize> = (0..self.house.posts.len()).filter(|p| self.house.posts[*p].crew == id && self.house.find(&self.house.posts[*p].by).is_some_and(|i| self.house.rooms[i].bond != Bond::Blocked)).collect(); v.sort_by_key(|p| { let p = &self.house.posts[*p]; (!p.pinned, -p.when) });
        // its stories: in a wide window the board begins with them, on a phone they stand above the talks
        if wide { let own = self.crew_room(k).and_then(|i| self.dressy(i)); let own = own.as_ref(); at += self.within(own, |a| a.tale_strip(pen, k, own, [l, at, room])); }
        if v.is_empty() && inn && self.may_tell(k) && self.crew_may(k, "post") && self.crew_unread(k, None).is_none() && (!self.net.on() || self.den.seen.contains(&k)) { at = self.bare_board(pen, k, s, [l, at, room]); return at + self.ask_friends(pen, k, s, [l, at, room], fresh::FRIENDS); }
        if inn && self.may_tell(k) && self.tale_count(k)[0] == 0 { at += self.two_ways(pen, k, s, [l, at, room]) + 18.0; }
        else if inn && self.may_tell(k) { let r = [l, at, room, 54.0]; self.box_to_press(pen, s, r, 27.0); let on = c.paper; self.worn_face(pen, 0, [l + 11.0, at + 10.0], 34.0, Some(on)); let t = self.house.half.get(&format!("board {id}")).filter(|h| !h.text.trim().is_empty()).map_or(self.tr("ลงอะไรให้แก๊งดู").to_string(), |h| format!("{}{}", self.tr("ร่าง: "), h.text.replace('\n', " "))); self.label(pen, [l + 58.0, at + 16.5, r[2] - 110.0], &t, 15.0, false, c.soft); pen.icon([l + r[2] - 29.0, at + 27.0], icons::IMAGE, 21.0, c.ink, 1.0); self.hot(pen, r, Act::Crew(Do::Post(k))); self.hot(pen, [l + r[2] - 58.0, at, 58.0, 54.0], Act::Write(write::Do::Board(k))); at += 54.0 + 18.0; }
        else if inn && self.hushed_until(k) > self.now() { let t = self.hushed_till("คุณถูกให้เงียบไว้", self.hushed_until(k)); self.on_wall(pen, s, &t, [l, at, room]); at += 44.0; }
        else if inn && !self.crew_may(k, "post") { let t = self.tr("บอร์ดนี้ลงได้เฉพาะบางยศ"); self.on_wall(pen, s, t, [l, at, room]); at += 44.0; }
        let why = self.crew_unread(k, None); let again = Act::Crew(Do::Again(k, None)); if v.is_empty() && let Some(t) = why { let t = self.tr(t); self.on_wall(pen, s, t, [l, at + 8.0, room]); let t = self.tr("ลองอีกครั้ง"); let bw = self.long(pen, t, 14.5, true) + 44.0; self.button(pen, [l + (room - bw) / 2.0, at + 62.0, bw, 44.0], t, false, true, again); return at + 122.0; }
        if v.is_empty() { let t = if self.net.on() && !self.den.seen.contains(&k) { "กำลังเปิดบอร์ด" } else if !inn { "บอร์ดนี้เปิดให้เฉพาะคนในแก๊ง" } else { "บอร์ดยังว่าง ลงอันแรกเลย" }; let t = self.tr(t); self.on_wall(pen, s, t, [l, at + 8.0, room]); return at + 70.0; }
        at += self.ask_friends(pen, k, s, [l, at, room], fresh::FRIENDS);
        // each in the cloth of whoever put it up, and nobody else's
        let skin = self.skin.take(); for p in v { at += self.one_stop(pen, p, [x, at, w]) + if wide { 40.0 } else { 22.0 }; } self.skin = skin;
        if why.is_some() { at += self.not_yet(pen, [l, at, room], why, again); }
        else if self.net.on() && at < pen.clip[3].min(self.full) + 700.0 && !self.den.reading && self.den.seen.contains(&k) && !self.den.end.contains(&k) { self.net_board(k, true); } at
    }
    /// A few words on whatever the crew has on its walls: on a label of theirs, so that they can be read.
    fn on_wall(&mut self, pen: &mut Pen, s: Option<&Suit>, t: &str, [x, y, w]: [f32; 3]) { let c = self.tone(); let t = self.fit(pen, t, Look { size: 14.0, ..Look::default() }, w - 32.0); let tw = self.long(pen, &t, 14.0, false); let r = [x + (w - tw - 32.0) / 2.0, y, tw + 32.0, 34.0]; if let Some(s) = s { self.tab(pen, s, r); } pen.text(r[0] + 16.0, y + 7.2, &t, None, Look { size: 14.0, ..Look::default() }, c.soft, 1.0); }
    /// On a post that hangs on a board: that it is pinned; and where it comes by among everybody's, which crew it is from.
    pub(super) fn crew_sign(&self, k: usize) -> Option<super::hang::Sign> {
        let p = &self.house.posts[k]; if p.crew.is_empty() { return None; } let c = self.house.crews.iter().position(|c| c.id == p.crew)?; let there = matches!(self.place, Place::Crew(k) if k == c); if there && !p.pinned { return None; }
        Some(if there { super::hang::Sign { icon: icons::PIN, t: self.tr("ปักหมุด").into(), act: None } } else { super::hang::Sign { icon: icons::CREW, t: self.crew_name(c), act: Some(Act::Crew(Do::To(c))) } })
    }

    // ---- one of its talks
    pub(super) fn talk_head(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [k, t]: [usize; 2], [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let (name, line) = (self.title(to), self.whereabouts(to)); let act = Act::Crew(Do::Part(k, Part::Talk(t))); let paints = self.house.quiet != 2 && self.crew_may(k, "rooms"); let on = self.dyeing;
        if !self.wide() { let sit = self.sit_key(to, false); let mut at = self.head_beside(pen, s, &name, &line, Some(to), 1 + usize::from(paints) + usize::from(sit.is_some())); self.knob(pen, at, icons::MORE, 21.0, c.ink, act); if paints { at[0] -= 42.0; if on { pen.flat([at[0] - 17.0, at[1] - 17.0, 34.0, 34.0], solid(c.ink), 17.0, 0, 0.0, None); } self.knob(pen, at, icons::BRUSH, 20.0, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, Act::Looks); } if let Some((sign, _, act)) = sit { at[0] -= 42.0; let out = self.sofa_out(to); if out { pen.flat([at[0] - 17.0, at[1] - 17.0, 34.0, 34.0], solid(c.ink), 17.0, 0, 0.0, None); } self.knob(pen, at, sign, 23.0, if out { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, act); } return self.top + HEAD; }
        let h = 58.0; match s { Some(s) => self.head_of(pen, s, [x, y, w, h]), None => pen.flat([x, y + h - 1.0, w, 1.0], c.line, 0.0, 0, 0.0, None) } let mut end = x + w - 28.0; self.knob(pen, [end, y + h / 2.0], icons::MORE, 19.0, c.ink, act); end -= 34.0; if paints { self.knob(pen, [end, y + h / 2.0], icons::BRUSH, 19.0, c.ink, Act::Looks); if on { pen.flat([end - 9.0, y + h / 2.0 + 13.0, 18.0, 2.0], solid(c.ink), 1.0, 0, 0.0, None); } end -= 34.0; } let word = w >= 520.0; if let Some((sign, t, act)) = self.sit_key(to, word) { let on = self.sofa_out(to); end = self.word_key(pen, [end, y + h / 2.0], sign, word.then_some(t), on, act);
            // (talking is what most came for: where there is room its own key stands there, and is not looked for behind the sofa)
            if sign == icons::SOFA && w >= 660.0 && self.can_begin(to) { end = self.word_key(pen, [end, y + h / 2.0], icons::MIC, Some("คุยเสียง"), false, Act::Be(together::Do::In(to))); } }
        let room = end - x - 20.0; let ly = match s { Some(s) => self.titled(pen, s, &name, [x + 20.0, y + 5.0, room], 20.0, y + 31.5)[1], None => { self.label(pen, [x + 20.0, y + 9.0, room], &name, 16.0, true, c.ink); y + 31.0 } }; self.label(pen, [x + 20.0, ly, room], &line, 12.5, false, c.soft); h
    }
    /// In place of where one writes: why not. Gives back its top.
    pub(super) fn silent_strip(&mut self, pen: &mut Pen, s: Option<&Suit>, t: &str, [x, foot, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let look = Look { size: 14.0, max: w - 48.0, side: Side::Centre, ..Look::default() }; let th = pen.kit.ty.measure(t, None, look).1; let top = foot - th - 30.0; let end = if self.wide() { foot } else { self.full }; let r = [x, top, w, end - top]; self.hot(pen, r, Act::Panel); match s { Some(s) => self.foot_of(pen, s, r, [x + 16.0, top + 8.0, w - 32.0, th + 14.0]), None => pen.flat([x, top, w, 1.0], c.line, 0.0, 0, 0.0, None) } pen.text(x + w / 2.0, top + 15.0, t, None, look, c.soft, 1.0); top
    }

    // ---- what is changed about it, each on a page of its own
    fn part_name(&self, k: usize, p: Part) -> String {
        self.tr(match p { Part::Make => "ตั้งแก๊งใหม่", Part::Menu => "เรื่องของแก๊ง", Part::Front => "หน้าแก๊ง", Part::People => "คนในแก๊ง", Part::Person(i) => return self.name(i), Part::Asks => "คนขอเข้าแก๊ง", Part::Bans => "คนที่แบนไว้", Part::Ranks => "ยศ", Part::Rank(n) if n >= self.house.crews.get(k).map_or(0, |c| c.ranks.len()) => "ยศใหม่", Part::Rank(n) => return self.house.crews[k].ranks[n].name.clone(), Part::Talk(n) => match self.talk_of(k, n) { Some(t) => return self.title(t), None => "ห้องคุยใหม่" }, Part::Invite => "ชวนคนเข้า", Part::Log => "ใครทำอะไรไว้", Part::Rules => "กติกาของแก๊ง" }).into()
    }
    fn keep(&mut self, pen: &mut Pen, k: usize, p: Part, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let wide = self.wide(); if !wide { pen.flat([0.0, 0.0, w, self.full], c.paper, 0.0, 0, 0.0, None); } self.hot(pen, [x, y, w, h], Act::Pane(Pane::Keep)); let slid = self.rolled(Pane::Keep); let clip = held(pen, [x, y, w, if wide { h } else { self.full - y }]);
        let room = (w - 32.0).min(560.0); let l = (x + (w - room) / 2.0).round(); let mut at = y + 16.0 - slid; if wide { let t = self.part_name(k, p); let back = self.can_back() && k < self.house.crews.len(); if back { self.knob(pen, [l + 6.0, at + 18.0], icons::LEFT, 20.0, c.ink, Act::Back); } self.label(pen, [l + if back { 32.0 } else { 0.0 }, at + 4.0, room - 32.0], &t, 22.0, true, c.ink); at += 54.0; }
        let end = match p {
            Part::Make => at, Part::Menu => self.menu_page(pen, k, [l, at, room]), Part::Front => self.front_page(pen, k, [l, at, room]), Part::People => self.people_page(pen, k, [l, at, room]), Part::Person(i) => self.person_page(pen, k, i, [l, at, room]), Part::Asks => self.asks_page(pen, k, [l, at, room], true), Part::Bans => self.asks_page(pen, k, [l, at, room], false),
            Part::Ranks => self.ranks_page(pen, k, [l, at, room]), Part::Rank(n) => self.rank_page(pen, k, n, [l, at, room]), Part::Talk(n) => self.talk_page(pen, k, n, [l, at, room]), Part::Invite => self.invite_page(pen, k, [l, at, room]), Part::Log => self.log_page(pen, k, [l, at, room]), Part::Rules => self.rules_page(pen, k, [l, at, room]) };
        self.roll(Pane::Keep, end + slid - y - h + 24.0); pen.clip = clip;
    }
    pub(super) fn over_line(&self, pen: &mut Pen, x: f32, at: &mut f32, t: &'static str) { let c = self.tone(); pen.text(x + 2.0, *at + 6.0, self.tr(t), None, Look { size: 13.5, bold: true, ..Look::default() }, c.soft, 1.0); *at += 34.0; }
    fn small_line(&self, pen: &mut Pen, [x, y, w]: [f32; 3], t: &str) -> f32 { let c = self.tone(); pen.text(x, y, t, None, Look { size: 13.0, max: w, lead: 1.42, ..Look::default() }, c.soft, 1.0)[1] }
    /// Things to choose from, one after another, on as many lines as they need.
    pub(super) fn chips(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], all: Vec<(String, bool, Act)>) -> f32 {
        let c = self.tone(); let (mut cx, mut cy) = (x, y); for (t, on, act) in all { let tw = self.long(pen, &t, 14.0, true) + 30.0; if cx > x && cx + tw > x + w { cx = x; cy += 44.0; } let r = [cx, cy, tw, 38.0]; pen.flat(r, if on { solid(c.ink) } else { c.lift }, 19.0, 0, 0.0, None); self.glow(pen, r, 19.0); pen.text(cx + 15.0, cy + 9.0, &t, None, Look { size: 14.0, bold: true, ..Look::default() }, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, r, act); cx += tw + 7.0; } cy + 38.0 - y
    }
    /// A field with more than one line in it, as high as what is in it.
    fn lines_box(&mut self, pen: &mut Pen, id: &'static str, hint: &'static str, [x, y, w]: [f32; 3], least: f32) -> f32 {
        let c = self.tone(); let t = self.text(id); let look = Look { size: 15.0, lead: 1.48, max: w - 34.0, ..Look::default() }; let th = if t.is_empty() { 0.0 } else { pen.kit.ty.measure(&if t.ends_with('\n') { format!("{t}a") } else { t }, None, look).1 }; let h = th.max(least * 22.2) + 24.0; pen.flat([x, y, w, h], c.lift, 14.0, 0, 0.0, None); if self.live == id && self.typing { pen.flat([x, y, w, h], solid(c.ink), 14.0, 0, 1.5, None); } let hint = self.tr(hint); self.slot(pen, Slot { id, at: [x + 16.0, y + 12.0, w - 32.0, h - 24.0], hit: [x, y, w, h], hint, size: 15.0, lines: true, secret: false }); h
    }
    /// The one button of a form, and over it what was wrong the last time.
    pub(super) fn save_row(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], t: &'static str) -> f32 {
        let mut at = y; if let Some(t) = self.den.wrong { let t = self.tr(t); let c = self.tone(); at += pen.text(x + 2.0, at, t, None, Look { size: 13.5, bold: true, max: w, ..Look::default() }, clear(hex3(RED), c.paper), 1.0)[1] + 10.0; } let busy = self.den.busy; let t = self.tr(if busy { "รอแป๊บนึง..." } else { t }); self.button(pen, [x, at, w, 48.0], t, true, !busy, Act::Crew(Do::Save)); at + 48.0 - y
    }
    /// What cannot be taken back: lines to press on one card, and where one was, the question whether it is meant.
    fn risks(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], all: &[(&'static str, &'static str, &'static str, Risk)]) -> f32 {
        let mut at = y; let mut v: Vec<ToPress> = vec![]; for &(path, t, sure, r) in all { if self.den.sure == Some(r) { at = self.rows(pen, [x, at, w], &std::mem::take(&mut v), false); at += self.risk(pen, [x, at, w], t, sure, r) + 4.0; } else { v.push((path, self.tr(t).into(), String::new(), Act::Crew(Do::Sure(r)), true)); } } self.rows(pen, [x, at, w], &v, false) - y
    }
    fn risk(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], t: &'static str, sure: &'static str, r: Risk) -> f32 {
        let c = self.tone(); let t = self.tr(t);
        let q = self.tr(sure); let look = Look { size: 14.0, max: w - 32.0, ..Look::default() }; let qh = pen.kit.ty.measure(q, None, look).1; let h = qh + 74.0; pen.flat([x, y, w, h], c.lift, 16.0, 0, 0.0, None); pen.text(x + 16.0, y + 13.0, q, None, look, c.ink, 1.0); let half = (w - 40.0) / 2.0; let by = y + qh + 24.0; let b = [x + 16.0, by, half, 38.0]; pen.flat(b, hex(RED), 19.0, 0, 0.0, None); self.glow(pen, b, 19.0); let bold = Look { size: 14.5, bold: true, side: Side::Centre, ..Look::default() }; let t = self.fit(pen, t, Look { side: Side::Left, ..bold }, half - 16.0); pen.text(b[0] + half / 2.0, by + 8.7, &t, None, bold, WHITE, 1.0); self.hot(pen, b, Act::Crew(r.deed())); let t = self.tr("ไม่ใช่ตอนนี้"); self.button(pen, [x + 24.0 + half, by, half, 38.0], t, false, true, Act::Crew(Do::Calm)); h + 8.0
    }
    /// The years to choose from, each a piece of its own cloth: beside each other while a thumb (or a pointer) can tell them apart, then in more rows.
    pub(super) fn every_year(&mut self, pen: &mut Pen, i: Option<usize>, [x, y, w]: [f32; 3]) -> f32 {
        let gap = 8.0; let (mut rows, mut cols) = (1, ERAS.len()); let wide = |n: usize| ((w - gap * (n as f32 - 1.0)) / n as f32).floor(); let least = if self.touch.on || !self.wide() { 44.0 } else { 34.0 }; while wide(cols) < least && cols > 2 { rows += 1; cols = ERAS.len().div_ceil(rows); } let cw = wide(cols); let high = cw * 1.16 + 32.0;
        for n in 0..ERAS.len() { self.one_year(pen, i.unwrap_or(0), n, [x + (n % cols) as f32 * (cw + gap), y + (n / cols) as f32 * high, cw, cw * 1.16], 12.0); } high * rows as f32
    }
    /// One of them, with its number under it.
    pub(super) fn one_year(&mut self, pen: &mut Pen, who: usize, n: usize, r: [f32; 4], round: f32) {
        let Some(year) = Year::of(ERAS[n].0) else { return }; let c = self.tone(); let s = Suit { who, year, hue: 0.0 }; let clip = held(pen, r); if let Some(p) = year.photograph() { let p = self.pic(p); let u = pen.crop(p, r[2], r[3]); pen.art(r, p, Some(u), 0.0, Fix::default(), None, None); } else { self.weave(pen, &s, r, r, 0.8, 0.0); } suit::corners(pen, r, round, c.paper); pen.clip = clip; let on = self.den.form.year == n;
        if on { pen.flat([r[0] - 3.0, r[1] - 3.0, r[2] + 6.0, r[3] + 6.0], solid(c.ink), round + 3.0, 0, 2.5, None); } else { self.glow(pen, r, round); } pen.text(r[0] + r[2] / 2.0, r[1] + r[3] + 6.0, ERAS[n].0, None, Look { size: 13.0, bold: on, side: Side::Centre, ..Look::default() }, if on { c.ink } else { c.soft }, 1.0); self.hot(pen, [r[0], r[1], r[2], r[3] + 28.0], Act::Crew(Do::Year(n)));
    }
    pub(super) fn how_in(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let mut at = y; self.over_line(pen, x, &mut at, "เข้าแก๊งยังไง"); let f = self.den.form.clone(); let all = JOIN.iter().enumerate().map(|(n, j)| (self.tr(j.1).to_string(), f.join == n, Act::Crew(Do::How(n)))).collect(); at += self.chips(pen, [x, at, w], all) + 9.0; let t = self.tr(JOIN[f.join].2); at += self.small_line(pen, [x + 2.0, at, w], t) + 12.0;
        if f.join != 2 { at = self.switches(pen, [x, at, w], &[(icons::SEARCH, "ให้คนอื่นหาเจอ", f.listed, Act::Crew(Do::Listed))]); } at - y
    }
    fn front_page(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let i = self.crew_room(k); if let Some(i) = i { let z = 92.0; match self.dressy(i) { Some(s) => self.stamp(pen, &s, [x + z / 2.0 + 4.0, at + z / 2.0], z, -0.04), None => self.portrait(pen, i, [x, at], z, None) } let t = self.tr("เปลี่ยนรูป"); let bw = self.long(pen, t, 14.5, true) + 36.0; self.button(pen, [x + z + 22.0, at + 26.0, bw, 40.0], t, false, true, Act::Crew(Do::Face)); at += z + 16.0; } let _ = c;
        self.box_for(pen, "crew-name", "ชื่อแก๊ง", false, [x, at, w, 50.0]); at += 60.0; at += self.lines_box(pen, "crew-about", "แก๊งนี้เกี่ยวกับอะไร", [x, at, w], 2.0) + 18.0; self.over_line(pen, x, &mut at, "หน้าตา"); at += self.every_year(pen, i, [x, at, w]) + 14.0; self.over_line(pen, x, &mut at, "กติกาของแก๊ง"); at += self.lines_box(pen, "crew-rules", "ข้อละบรรทัด ไม่ใส่ก็ได้", [x, at, w], 3.0) + 18.0; self.over_line(pen, x, &mut at, "ที่อยู่ของแก๊ง"); self.box_for(pen, "crew-handle", "ตัวอักษรอังกฤษ ตัวเลข หรือ _", false, [x, at, w, 50.0]); at += 68.0; if self.crew_may(k, "keep") { at += self.how_in(pen, [x, at, w]) + 10.0; } at += self.save_row(pen, [x, at, w], "บันทึก"); at
    }
    /// Everything there is to do with a crew, in one list: what you may not is not in it.
    fn menu_page(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 {
        let mut at = y; let kr = self.house.crews[k].clone(); let Some(me) = kr.me.clone() else { return at }; let may = |a: &App, t: &str| a.crew_may(k, t); let row = |a: &App, path, t: &'static str, n: &str, p: Part| -> ToPress { (path, a.tr(t).into(), n.into(), Act::Crew(Do::Part(k, p)), false) };
        self.over_line(pen, x, &mut at, "ให้เตือนเมื่อไหร่"); let all = HEARD.iter().enumerate().map(|(n, h)| (self.tr(h.1).to_string(), me.notify == h.0, Act::Crew(Do::Notify(k, n as u8)))).collect(); at += self.chips(pen, [x, at, w], all) + 20.0;
        // everybody in it; what it is like; its talks; what is over
        let mut v = vec![]; if may(self, "invite") { v.push(row(self, icons::INVITE, "ชวนคนเข้า", "", Part::Invite)); } v.push(row(self, icons::PEOPLE_LINE, "คนในแก๊ง", &kr.many.to_string(), Part::People)); if may(self, "keep") { let n = if kr.asks > 0 { kr.asks.to_string() } else { String::new() }; v.push(row(self, icons::DOOR, "คนขอเข้าแก๊ง", &n, Part::Asks)); } if may(self, "ranks") { v.push(row(self, icons::CROWN, "ยศ", &kr.ranks.len().to_string(), Part::Ranks)); } at = self.rows(pen, [x, at, w], &v, true);
        let mut v = vec![]; if may(self, "dress") { v.push(row(self, icons::BRUSH, "หน้าแก๊ง", "", Part::Front)); } if !kr.rules.is_empty() { v.push(row(self, icons::INFO, "กติกาของแก๊ง", "", Part::Rules)); } at = self.rows(pen, [x, at, w], &v, true);
        if may(self, "rooms") { at += 6.0; self.over_line(pen, x, &mut at, "ห้องคุย"); let mut v: Vec<ToPress> = kr.talks.iter().enumerate().map(|(n, t)| (sign(t), self.talk_of(k, n).map_or(String::new(), |t| self.title(t)), String::new(), Act::Crew(Do::Part(k, Part::Talk(n))), false)).collect(); v.push(row(self, icons::ADD, "เปิดห้องคุยใหม่", "", Part::Talk(usize::MAX))); at = self.rows(pen, [x, at, w], &v, true) + 8.0; }
        let mut v = vec![]; if ["keep", "tidy", "rooms", "ranks"].iter().any(|t| may(self, t)) { v.push(row(self, icons::EYE, "ใครทำอะไรไว้", "", Part::Log)); } if may(self, "keep") { v.push(row(self, icons::BAN, "คนที่แบนไว้", "", Part::Bans)); } at = self.rows(pen, [x, at, w], &v, true);
        if me.owner { at += self.risks(pen, [x, at, w], &[(icons::TRASH, "เลิกแก๊ง", "ทุกห้องคุย บอร์ด และทุกอย่างที่คนลงไว้จะหายไปเลย เอากลับมาไม่ได้", Risk::End(k))]); let t = self.tr("จะออกเองต้องยกแก๊งให้คนอื่นก่อน กดที่ชื่อเขาในหน้าคนในแก๊ง"); at += self.small_line(pen, [x + 4.0, at - 2.0, w - 8.0], t) + 10.0; }
        else { let t = self.tr("รายงานแก๊งนี้").to_string(); at = self.rows(pen, [x, at, w], &[(icons::FLAG, t, String::new(), tell(k), false)], false); at += self.risks(pen, [x, at, w], &[(icons::OUT, "ออกจากแก๊ง", "จะไม่เห็นห้องคุยและบอร์ดของแก๊งนี้อีก จนกว่าจะเข้ามาใหม่", Risk::Leave(k))]); } at
    }
    fn people_page(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let kr = self.house.crews[k].clone(); if self.net.on() { self.finder(pen, "crew-who", "หาใครในแก๊ง", [x, at, w]); at += 54.0; } let all: Vec<Member> = if self.den.of == Some(k) { self.den.people.clone() } else { kr.faces.iter().filter_map(|f| self.house.find(f)).map(|who| Member { who, ranks: vec![], owner: self.house.rooms[who].id == kr.owner, hushed: 0, here: self.house.rooms[who].here }).collect() };
        if self.net.on() && all.is_empty() && self.den.of == Some(k) { if self.den.met { let t = self.tr("ไม่เจอใครชื่อนี้"); pen.text(x + w / 2.0, at + 30.0, t, None, Look { size: 14.5, side: Side::Centre, ..Look::default() }, c.soft, 1.0); return at + 80.0; } let why = self.crew_unread(k, Some(Part::People)); return at + self.not_yet(pen, [x, at, w], why, Act::Crew(Do::Again(k, Some(Part::People)))); }
        // you, whoever else is here, then the rest; in each the higher rank first. You are here whenever you read this: that is no news, and nobody is counted who is you
        let mut all = all; all.sort_by_key(|m| (m.who != 0, !m.here, self.height(k, m.owner, &m.ranks))); let me = all.iter().filter(|m| m.who == 0).count(); let here = all.iter().filter(|m| m.here && m.who != 0).count(); let mine = self.my_height(k); let runs = self.crew_may(k, "keep") || self.crew_may(k, "ranks");
        for (n, m) in all.iter().enumerate() {
            if n == me && here > 0 { if me > 0 { at += 10.0; } let t = format!("{} {here}", self.tr("อยู่ตอนนี้")); pen.text(x + 2.0, at + 2.0, &t, None, Look { size: 13.5, bold: true, ..Look::default() }, c.soft, 1.0); at += 28.0; } if here > 0 && n == me + here { at += 10.0; self.over_line(pen, x, &mut at, "ไม่อยู่"); }
            if at > pen.clip[3] || at + ROW < pen.clip[1] { at += ROW; continue; } let below = runs && m.who != 0 && self.height(k, m.owner, &m.ranks) > mine; let more = below || runs && m.who != 0 && kr.me.as_ref().is_some_and(|m| m.owner);
            // what they are here: their ranks in the colour of the highest, and the crown of whoever it belongs to
            let ink = kr.ranks.iter().find(|r| !r.base && m.ranks.contains(&r.id)).and_then(|r| colour(&r.colour)).map(|a| clear([a[0], a[1], a[2]], c.lift)); let v: Vec<&str> = kr.ranks.iter().filter(|r| !r.base && m.ranks.contains(&r.id)).map(|r| r.name.as_str()).collect(); let quiet = m.hushed > self.now(); let mut line = if quiet { self.hushed_till("ให้เงียบ", m.hushed) } else if v.is_empty() { format!("@{}", self.house.rooms[m.who].handle) } else { v.join(", ") }; if m.owner && v.is_empty() && !quiet { line = self.tr("เจ้าของแก๊ง").into(); }
            let r = [x - 8.0, at, w + 16.0, ROW - 5.0]; if m.owner && (quiet || !v.is_empty()) { let t = self.tr("เจ้าของแก๊ง"); pen.hear([r[0] + r[2] / 2.0, at, 18.0, 20.0], t); } let name = (m.who == 0).then(|| self.tr("คุณ"));
            self.stand(pen, To::One(m.who), r, Stands { name, sign: m.owner.then_some((icons::CROWN, clear([0.85, 0.62, 0.1], c.lift))), line: &line, ink: ink.filter(|_| !quiet && !v.is_empty()), end: if more { End::Further } else { End::Nothing }, act: if more { Some(Act::Crew(Do::Part(k, Part::Person(m.who)))) } else { (m.who != 0).then_some(Act::Who(m.who)) }, ..Stands::default() }); at += ROW;
        }
        if self.den.after.is_some() && self.den.of == Some(k) { let t = self.tr("ดูต่อ"); self.button(pen, [x + w / 2.0 - 60.0, at + 8.0, 120.0, 40.0], t, false, true, Act::Crew(Do::More(k))); at += 56.0; } at
    }
    fn person_page(&mut self, pen: &mut Pen, k: usize, i: usize, [x, y, w]: [f32; 3]) -> f32 {
        let mut at = y; let Some(m) = self.den.people.iter().find(|m| m.who == i).cloned() else { if self.den.met && self.den.of == Some(k) { let t = self.tr("ไม่เจอใครชื่อนี้"); let c = self.tone(); pen.text(x + w / 2.0, at + 30.0, t, None, Look { size: 14.5, side: Side::Centre, ..Look::default() }, c.soft, 1.0); return at + 80.0; } let why = self.crew_unread(k, Some(Part::People)); return at + self.not_yet(pen, [x, at, w], why, Act::Crew(Do::Again(k, Some(Part::People)))) }; let kr = self.house.crews[k].clone(); let mine = self.my_height(k); let owner = kr.me.as_ref().is_some_and(|m| m.owner); let h = format!("@{}", self.house.rooms[i].handle); self.plate_of(pen, i, [x, at, w, 68.0], &h, End::Nothing, Act::Card(i)); at += 88.0;
        if self.crew_may(k, "ranks") { let mut all = vec![]; for (n, r) in kr.ranks.iter().enumerate() { if !r.base && (n as i32) > mine && (owner || r.can.iter().all(|t| self.crew_may(k, t))) { all.push((r.name.clone(), m.ranks.contains(&r.id), Act::Crew(Do::Give(k, i, n)))); } } if !all.is_empty() { self.over_line(pen, x, &mut at, "ยศ"); at += self.chips(pen, [x, at, w], all) + 20.0; } }
        if self.crew_may(k, "keep") { self.over_line(pen, x, &mut at, "ให้เงียบ"); let quiet = m.hushed > self.now(); let mut all: Vec<(String, bool, Act)> = QUIET.into_iter().map(|(n, t)| (self.tr(t).to_string(), false, Act::Crew(Do::Hush(k, i, n)))).collect(); if quiet { all.insert(0, (self.tr("ให้คุยได้แล้ว").to_string(), true, Act::Crew(Do::Hush(k, i, 0)))); } at += self.chips(pen, [x, at, w], all) + 8.0; let t = if quiet { self.hushed_till("ให้เงียบ", m.hushed) } else { self.tr("ยังอ่านได้ แต่เขียนอะไรในแก๊งไม่ได้").into() }; at += self.small_line(pen, [x + 2.0, at, w], &t) + 20.0;
        }
        let mut v = vec![]; if self.crew_may(k, "keep") { v.push((icons::OUT, "เอาออกจากแก๊ง", "เขาเข้ามาใหม่ได้ ถ้าแก๊งเปิดอยู่หรือมีคนชวน", Risk::Out(k, i, false))); v.push((icons::BAN, "แบน", "เอาออก เข้ามาอีกไม่ได้ และลบที่เขาเขียนในวันนี้ทั้งหมด", Risk::Out(k, i, true))); } if owner { v.push((icons::CROWN, "ยกแก๊งให้คนนี้", "แก๊งจะเป็นของเขา คุณยังอยู่ในแก๊ง แต่เอาคืนเองไม่ได้", Risk::Hand(k, i))); } at += self.risks(pen, [x, at, w], &v); at
    }
    /// Who asks to come in (`asks`), or who is not let in any more.
    fn asks_page(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3], asks: bool) -> f32 {
        let c = self.tone(); let mut at = y; let all = if asks { self.den.waiting.clone() } else { self.den.banned.clone() }; let p = if asks { Part::Asks } else { Part::Bans }; let Some(all) = all.filter(|_| self.den.near.is_none_or(|n| n == k)) else { let why = self.crew_unread(k, Some(p)); return at + self.not_yet(pen, [x, at, w], why, Act::Crew(Do::Again(k, Some(p)))) }; if all.is_empty() { let t = self.tr(if asks { "ตอนนี้ไม่มีใครรออยู่" } else { "ไม่มีใครเลย" }); pen.text(x + w / 2.0, at + 30.0, t, None, Look { size: 14.5, side: Side::Centre, ..Look::default() }, c.soft, 1.0); return at + 80.0; }
        // whoever asks brings what is theirs, and is answered where they lie; whoever was put out brings nothing
        for i in all {
            let line = format!("@{}", self.house.rooms[i].handle); if asks { self.plate_of(pen, i, [x - 8.0, at, w + 16.0, ROW - 5.0], &line, End::Answer(Act::Crew(Do::Let(k, i, false)), Act::Crew(Do::Let(k, i, true))), Act::Who(i)); at += ROW; continue; }
            self.portrait(pen, i, [x, at + 6.0], 44.0, None); let no = self.tr("เลิกแบน"); let nw = self.long(pen, no, 13.0, true) + 28.0; let a = self.name(i); let room = w - 58.0 - nw - 20.0; self.label(pen, [x + 58.0, at + 8.0, room], &a, 15.5, true, c.ink); self.label(pen, [x + 58.0, at + 30.0, room], &line, 13.0, false, c.soft); self.someone(pen, i, [x, at, 58.0 + room, 56.0]); self.button(pen, [x + w - nw, at + 11.0, nw, 34.0], no, false, true, Act::Crew(Do::Unban(k, i))); at += 60.0;
        } at
    }
    fn ranks_page(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let kr = self.house.crews[k].clone(); let mine = self.my_height(k); let t = self.tr("ยศที่อยู่สูงกว่าดูแลคนที่อยู่ต่ำกว่าได้ ทุกคนมียศล่างสุดเสมอ"); at += self.small_line(pen, [x + 2.0, at, w], t) + 16.0;
        for (n, r) in kr.ranks.iter().enumerate() { let can = (n as i32) > mine; let q = [x, at, w, 62.0]; pen.flat(q, c.lift, 16.0, 0, 0.0, None); let ink = colour(&r.colour).unwrap_or(solid(c.soft)); pen.flat([x + 16.0, at + 21.0, 20.0, 20.0], ink, 10.0, 0, 0.0, None); let nn = if r.base { self.tr("ทุกคน").to_string() } else { format!("{} {}", r.n, self.tr("คน")) }; self.label(pen, [x + 50.0, at + 10.0, w - 100.0], &r.name, 15.5, true, c.ink); let what: Vec<&str> = CAN.iter().filter(|t| r.can.iter().any(|k| k == t.0)).map(|t| self.tr(t.1)).collect(); let line = format!("{nn}, {}", if what.is_empty() { self.low("อ่านและคุย") } else { what.join(", ") }); self.label(pen, [x + 50.0, at + 33.0, w - 90.0], &line, 13.0, false, c.soft); if can { self.glow(pen, q, 16.0); pen.icon([x + w - 22.0, at + 31.0], icons::NEXT, 17.0, c.soft, 1.0); self.hot(pen, q, Act::Crew(Do::Part(k, Part::Rank(n)))); } else { pen.icon([x + w - 22.0, at + 31.0], icons::LOCK, 16.0, c.soft, 0.7); } at += 70.0; }
        let t = self.tr("ยศใหม่"); self.button(pen, [x, at + 4.0, w, 46.0], t, false, true, Act::Crew(Do::Part(k, Part::Rank(usize::MAX)))); at + 54.0
    }
    fn rank_page(&mut self, pen: &mut Pen, k: usize, n: usize, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let kr = self.house.crews[k].clone(); let old = kr.ranks.get(n); let f = self.den.form.clone(); self.box_for(pen, "rank-name", "ชื่อยศ", false, [x, at, w, 50.0]); at += 64.0; let z = 34.0; let own = f.colour.clone().filter(|c| !COLOURS.contains(&c.as_str())); let from = own.is_some() as usize; let step = ((w - z) / (7 + from) as f32).min(48.0); if let Some(c0) = own.as_deref().and_then(colour) { pen.flat([x - 4.0, at - 4.0, z + 8.0, z + 8.0], solid(c.ink), z / 2.0 + 4.0, 0, 2.5, None); pen.flat([x, at, z, z], c0, z / 2.0, 0, 0.0, None); }
        for (n, h) in COLOURS.iter().enumerate() { let x = x + from as f32 * step; let r = [x + n as f32 * step, at, z, z]; let on = f.colour.as_deref() == Some(h); if on { pen.flat([r[0] - 4.0, at - 4.0, z + 8.0, z + 8.0], solid(c.ink), z / 2.0 + 4.0, 0, 2.5, None); } pen.flat(r, colour(h).unwrap_or(c.line), z / 2.0, 0, 0.0, None); self.hot(pen, [r[0] - 4.0, at - 5.0, step, z + 10.0], Act::Crew(Do::Colour(n))); } at += z + 20.0;
        self.over_line(pen, x, &mut at, "ทำอะไรได้"); let v: Vec<_> = CAN.iter().enumerate().filter(|(_, (id, _))| self.crew_may(k, id)).map(|(n, (id, t))| ([icons::PIN, icons::INVITE, icons::CHAT_LINE, icons::TRASH, icons::DOOR, icons::BRUSH, icons::CROWN, icons::AT][n], *t, f.can.iter().any(|c| c == id), Act::Crew(Do::Can(n)))).collect(); at = self.switches(pen, [x, at, w], &v) + 6.0; at += self.save_row(pen, [x, at, w], if old.is_some() { "บันทึก" } else { "เพิ่มยศ" }) + 14.0;
        if let Some(r) = old && !r.base { if n as i32 > self.my_height(k) + 1 { let t = self.tr("เลื่อนขึ้นหนึ่งขั้น").to_string(); at = self.rows(pen, [x, at, w], &[(icons::UP, t, String::new(), Act::Crew(Do::Up(k, Part::Rank(n))), false)], false); } at += self.risks(pen, [x, at, w], &[(icons::TRASH, "ลบยศนี้", "คนที่มียศนี้ยังอยู่ในแก๊ง แต่ทำสิ่งที่ยศนี้ให้ทำไม่ได้อีก", Risk::Drop(k, Part::Rank(n)))]); } at
    }
    /// One talk: whether it calls you, and for whoever may, what it is called and who is in it.
    fn talk_page(&mut self, pen: &mut Pen, k: usize, n: usize, [x, y, w]: [f32; 3]) -> f32 {
        let mut at = y; let kr = self.house.crews[k].clone(); let old = kr.talks.get(n).is_some(); let to = self.talk_of(k, n); if let Some(to) = to { if self.net.on() && kr.me.is_some() { let t = self.tr("ค้นหาในห้องนี้").to_string(); at = self.rows(pen, [x, at, w], &[(icons::SEARCH, t, String::new(), Act::Recall(recall::Do::In(to)), false)], false) + 4.0; } let on = self.hushed(to) == Some(true); at = self.switches(pen, [x, at, w], &[(icons::HUSH, "ปิดเสียงห้องนี้", on, Act::Crew(Do::Mute(k, n)))]) + 4.0; } if !self.crew_may(k, "rooms") { return at; } let f = self.den.form.clone();
        self.box_for(pen, "talk-name", "ชื่อห้อง", false, [x, at, w, 50.0]); at += 66.0;
        for (say, title, v) in [(false, "ใครเห็นห้องนี้", &f.see), (true, "ใครเขียนได้", &f.say)] { self.over_line(pen, x, &mut at, title); let mut all = vec![(self.tr("ทุกคน").to_string(), v.is_none(), Act::Crew(Do::Every(say)))]; for (n, r) in kr.ranks.iter().enumerate() { if !r.base { all.push((r.name.clone(), v.as_ref().is_some_and(|v| v.contains(&r.id)), Act::Crew(Do::Who(say, n)))); } } at += self.chips(pen, [x, at, w], all) + 9.0; if v.as_ref().is_some_and(|v| v.is_empty()) { let t = self.tr("เลือกยศ ถ้าไม่เลือกจะมีแค่คนที่ดูแลห้องคุย"); at += self.small_line(pen, [x + 2.0, at, w], t); } at += 14.0; }
        self.over_line(pen, x, &mut at, "พิมพ์ต่อกันต้องรอ"); let all = SLOW.iter().map(|(s, t)| (self.tr(t).to_string(), f.slow == *s, Act::Crew(Do::Slow(*s)))).collect(); at += self.chips(pen, [x, at, w], all) + 24.0; at += self.save_row(pen, [x, at, w], if old { "บันทึก" } else { "เปิดห้อง" }) + 14.0;
        if old { if n > 0 { let t = self.tr("เลื่อนขึ้นหนึ่งขั้น").to_string(); at = self.rows(pen, [x, at, w], &[(icons::UP, t, String::new(), Act::Crew(Do::Up(k, Part::Talk(n))), false)], false); } at += self.risks(pen, [x, at, w], &[(icons::TRASH, "ลบห้องนี้", "ทุกอย่างที่คุยกันในห้องนี้จะหายไป เอากลับมาไม่ได้", Risk::Drop(k, Part::Talk(n)))]); } at
    }
    /// The way in for friends. One that never ends is there at once; whoever wants one that does says so. Under it all that lead in now.
    fn invite_page(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let url = self.den.link.clone().filter(|l| l.0 == k).map(|l| l.1); let t = self.tr(if self.house.crews[k].join == "ask" { "ปกติแก๊งนี้ต้องรอคนรับ แต่ใครได้ลิงก์นี้เข้าได้เลย" } else { "ใครได้ลิงก์นี้ก็เข้าแก๊งได้เลย ไม่ต้องรอใครรับ" }); at += self.small_line(pen, [x + 2.0, at, w], t) + 16.0;
        let why = self.crew_unread(k, Some(Part::Invite)).filter(|_| url.is_none()); if why.is_some() { at += self.not_yet(pen, [x, at - 22.0, w], why, Act::Crew(Do::Again(k, Some(Part::Invite)))) + 6.0; }
        else { pen.flat([x, at, w, 54.0], c.lift, 16.0, 0, 0.0, None); let t = url.clone().map_or(self.tr("รอแป๊บนึง...").to_string(), |u| u.split("://").last().unwrap_or("").to_string()); self.label(pen, [x + 18.0, at + 16.0, w - 36.0], &t, 15.5, true, if url.is_some() { c.ink } else { c.soft }); at += 68.0; let half = (w - 10.0) / 2.0; let (a, b) = (self.tr("ส่งให้เพื่อน"), self.tr("คัดลอก")); self.button(pen, [x, at, half, 48.0], a, true, url.is_some(), Act::Crew(Do::Share)); self.button(pen, [x + half + 10.0, at, half, 48.0], b, false, url.is_some(), Act::Crew(Do::Copy)); at += 72.0; }
        let (days, uses) = self.den.kind; self.over_line(pen, x, &mut at, "ลิงก์ใช้ได้นานแค่ไหน"); let all = [(0, "ตลอด"), (1, "1 วัน"), (7, "7 วัน")].into_iter().map(|(n, t)| (self.tr(t).to_string(), days == n, Act::Crew(Do::Days(n)))).collect(); at += self.chips(pen, [x, at, w], all) + 16.0;
        self.over_line(pen, x, &mut at, "เข้าได้กี่คน"); let all = [(0, "ไม่จำกัด"), (1, "คนเดียว"), (10, "10 คน")].into_iter().map(|(n, t)| (self.tr(t).to_string(), uses == n, Act::Crew(Do::Uses(n)))).collect(); at += self.chips(pen, [x, at, w], all) + 24.0;
        let Some(all) = self.den.links.clone().filter(|l| !l.is_empty()) else { return at }; self.over_line(pen, x, &mut at, "ลิงก์ที่ใช้ได้อยู่");
        for (n, l) in all.iter().enumerate() {
            let who = if l.by == 0 { self.tr("คุณ").to_string() } else { self.name(l.by) }; let mut v = vec![who]; if l.used > 0 { v.push(self.tr("เข้ามาแล้ว {} คน").replace("{}", &l.used.to_string())); } if let Some(u) = l.uses { v.push(self.tr("เหลืออีก {} คน").replace("{}", &u.to_string())); } if l.until > 0 { v.push(when::until(l.until, self.now(), self.tz, self.lang)); }
            let r = Risk::Unlink(k, n); if self.den.sure == Some(r) { at += self.risk(pen, [x, at, w], "ปิดลิงก์นี้", "ใครกดลิงก์นี้จะเข้าไม่ได้อีก คนที่เข้ามาแล้วยังอยู่", r); continue; }
            pen.flat([x, at, w, 60.0], c.lift, 16.0, 0, 0.0, None); self.label(pen, [x + 16.0, at + 9.0, w - 76.0], &l.code, 15.0, true, c.ink); self.label(pen, [x + 16.0, at + 31.0, w - 76.0], &v.join(", "), 13.0, false, c.soft); self.knob(pen, [x + w - 28.0, at + 30.0], icons::TRASH, 18.0, c.soft, Act::Crew(Do::Sure(r))); at += 68.0;
        } at
    }
    /// What everybody was asked to read before they came in is there to be read again.
    fn rules_page(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 { let c = self.tone(); let mut at = y; for (n, r) in self.house.crews[k].rules.clone().iter().enumerate() { let look = Look { size: 16.0, max: w - 34.0, lead: 1.46, ..Look::default() }; pen.text(x + 2.0, at, &format!("{}", n + 1), None, Look { bold: true, ..look }, c.soft, 1.0); at += pen.text(x + 32.0, at, r, None, look, c.ink, 1.0)[1] + 16.0; } at }
    fn log_page(&mut self, pen: &mut Pen, k: usize, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let Some(all) = self.den.log.clone().filter(|_| self.den.near.is_none_or(|n| n == k)) else { let why = self.crew_unread(k, Some(Part::Log)); return at + self.not_yet(pen, [x, at, w], why, Act::Crew(Do::Again(k, Some(Part::Log)))) }; for (by, what, whom, when) in all { let did = self.tr(match what.as_str() { "let_in" => "รับเข้าแก๊ง", "turned_down" => "ไม่รับ", "put_out" | "out" => "เอาออก", "banned" | "ban" => "แบน", "ban_lifted" => "เลิกแบน", "hushed" => "เปลี่ยนเวลาให้เงียบ", "ranks_given" => "เปลี่ยนยศของ", "rank_new" => "เพิ่มยศ", "rank" | "ranks_order" => "แก้ยศ", "rank_gone" => "ลบยศ", "room_new" => "เปิดห้องคุย", "room" | "rooms_order" => "แก้ห้องคุย", "room_gone" => "ลบห้องคุย", "invite_new" => "ทำลิงก์ชวน", "invite_gone" => "ยกเลิกลิงก์ชวน", "handed" => "ยกแก๊งให้", "page" | "crew" => "แก้หน้าแก๊ง", "pinned" => "ปักหมุด", "unpinned" => "เอาหมุดออก", "tidied" | "message_gone" | "post_gone" | "comment_gone" => "ลบของ", _ => "เปลี่ยนบางอย่าง" }); let t = format!("{by} {did} {whom}"); let look = Look { size: 14.5, max: w - 90.0, ..Look::default() }; let th = pen.text(x + 2.0, at, t.trim(), None, look, c.ink, 1.0)[1]; let t = self.ago(when); pen.text(x + w, at + 1.0, &t, None, Look { size: 12.5, side: Side::Right, ..Look::default() }, c.soft, 1.0); at += th + 13.0; } at
    }
}
/// What is read on a photograph, whatever hour it is.
pub(super) const NIGHT: bar::Tone = bar::Tone { paper: [0.08, 0.08, 0.09, 1.0], ink: WHITE, soft: [0.86, 0.86, 0.88], line: [1.0, 1.0, 1.0, 0.3], lift: [1.0, 1.0, 1.0, 0.16] };
/// Tells Warren about it. Nobody in it hears of that.
fn tell(k: usize) -> Act { Act::Desk(account::Do::Open(account::Desk::Tell(account::About::Crew(k)))) }
/// What stands before a talk is what one can do there, and nothing that sounds unless there is something to hear: only some see it, one can only read
/// it, or it is a talk like any other. (While people speak in it, it is their microphone.)
pub(super) fn sign(t: &crate::data::Talk) -> &'static str { if t.see.is_some() { icons::LOCK } else if t.say.is_some() && !t.mine { icons::EYE } else { icons::CHAT_LINE } }
/// The fields on a page something is written on.
fn fields(p: Part) -> &'static [&'static str] { match p { Part::Front => &["crew-name", "crew-about", "crew-rules", "crew-handle"], Part::Rank(_) => &["rank-name"], Part::Talk(_) => &["talk-name"], _ => &[] } }
/// How high a crew's flag is.
const FLAG: f32 = 146.0;
/// "#rrggbb".
pub(super) fn colour(t: &str) -> Option<[f32; 4]> { u32::from_str_radix(t.strip_prefix('#')?, 16).ok().filter(|_| t.len() == 7).map(hex) }
