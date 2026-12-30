//! Your account: in, up, what you can change about it, and out again; whom you do not want here; and telling Warren that
//! something is not right. One sheet at a time, each a step from the last; what the server wants to know is asked there and
//! nowhere else.
//!
//! The fields a shell may want another keyboard for: `a-mail` and `login` (an address), `a-user` (no capitals), `a-pass` (a new
//! password), `pass` (the one you have), `a-born` (numbers and a slash).
use super::{bar::{Slot, solid}, net::Want, over::Over, play::{self, Deed}, *};
use serde_json::{Value, json};

/// Which sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Desk { In, Up, /// look around with nothing but a name
    Try, Forgot, /// somebody who only looked around makes it theirs
    Claim, Me, Mail, Pass, /// one subject of the settings, over something half made (settings.rs)
    Set(settings::Set), /// delete it all
    /// somebody who only looked around leaves, and their page goes with them
    Out, /// asked once, when your page is dressed: may new people come across it
    Open, /// which piece of a photo a crew's picture is (face.rs)
    Piece, /// this account is held back for a while, or closed (desk.rs)
    Held, Shut, /// who is in a group, and what it is called
    Folk(usize), Called(usize), Gone, /// what others call you, and nothing else: for whoever came in without saying
    Named, /// one's face, without a photo (faces.rs)
    Faces, /// the three dots (more.rs), passing something on, and for how long you have a rest from somebody (rest.rs)
    More(About), On(About), Rest(usize), Tell(About), Block(usize), /// before something is done that cannot be taken back with one more press
    Sure(Last), /// people nobody you know knows, and one of them before you say yes (far.rs)
    Far, Let(usize), /// who has seen a story of yours, all you ever put up, which albums one is in, and one of those (kept.rs)
    Saw(usize), Past, Keep(usize), Album(usize), /// before one that only some people saw goes where everybody can look: which, and into which album (none of them: a new one)
    Shown(usize, usize) }
/// What is asked about once more: out of a group, no friends any more, something of yours gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Last { Out, Quit(usize), /// somebody out of a group that is yours
    Kick(usize, usize), Unfriend(usize), Delete(About), /// words that hurt, and may be meant to tell of it (docs/api.md, `anyway`)
    Anyway, /// everybody unknown who asks to be your friend
    Nobody }
impl Last { fn deed(self) -> Do { match self { Last::Out => Do::Out, Last::Quit(g) => Do::Quit(g), Last::Kick(g, i) => Do::Kick(g, i), Last::Unfriend(i) => Do::Unfriend(i), Last::Delete(a) => Do::Delete(a), Last::Anyway => Do::Anyway, Last::Nobody => Do::Nobody } } }
/// What a menu, or a report, is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum About { Room(usize), Said(To, usize), Post(usize), Story(usize), /// under a post: (post, which)
    Note(usize, usize), /// in a guestbook: (whose, which of those its sheet shows)
    Wall(usize, usize), /// a group: its name, its picture, how it looks
    Crowd(usize), /// a crew: what it is called, its picture, its front
    Crew(usize) }
impl About { /// Many people's, and nobody's own: there is nobody to block with it.
    pub(super) fn many(self) -> bool { matches!(self, About::Crowd(_) | About::Crew(_)) } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Do { Out, Open(Desk), Back, Send, Reason(usize), Also, /// what this page of the settings needs is asked for once more
    Again(settings::Set), /// only friends may write to you
    Friends(bool), /// others may see that you are here
    Stand(usize), /// friends see that you are on their page (yours.rs)
    Roam(bool), /// what was put away on your page in the app before this one is there again (yours.rs, `HID`)
    Shown(usize, bool), /// one of the things one is told of, or not any more; signed out on another machine, or on all of them; everything of yours to take along
    Told(usize), There(Option<usize>), Carry, /// people nobody introduced may come across your page
    Found(bool), /// friends of friends may
    Via(bool), /// only friends may write under your posts; and in your guestbook
    Under(bool), Wall(bool), /// only friends see your posts; and your guestbook
    Posts(bool), Book(bool), Unblock(usize), /// out of a group for good
    Quit(usize), /// choose a message of this conversation to report, or leave it
    Point(To), /// a conversation somebody else ended goes off your list
    Away(To), /// nothing is said any more, or again, when somebody writes there
    Hush(To), /// a chat of two out of your list (listed.rs)
    Off(usize), /// they are nudged, and whether yours may shake (nudge.rs)
    Nudge(To), Shakes(bool), /// into a group that waits for your yes, and the yes
    Enter(usize), Stay(usize), /// what a message says is copied
    Words(To, usize), /// a friend is put into a group
    Bring(usize, usize), Kick(usize, usize), /// the picture of a group goes
    Bare(usize), /// none of the unknown who ask to be your friend
    Nobody, /// everything you sent there is taken back
    Unsay(To), /// back into a group you left, or not
    Join(usize, bool), /// it goes out all the same
    Anyway, /// one of those who wait: a friend or not; their page; what they wrote; never again (far.rs)
    Let(usize, bool), Look(usize), Hear(usize), Shun(usize), Unfriend(usize), /// takes away something you made, or what somebody said under a post of yours
    Delete(About), /// something of yours that did not get there: once more, or back to where it was written (made.rs)
    Resend(About), Redo(About), /// your own page goes to another app
    Pass(usize), /// something goes to somebody you talk with; to another app; its address is copied, and what it says
    Give(About, To), Share(About), Link(About), Text(About), /// what you are called here, to be told to somebody
    Handle, /// the address of Warren, to be copied
    Write, /// a rest from somebody, for so many hours (0: until you end it), and the end of it; a post that does not come by again, or does; what was just done is taken back
    Rest(usize, u32), Wake(usize), Hide(usize, bool), Undo, /// the look of the chat that is open is changed
    Dye, Read(&'static str), Face, /// an AI may not dress your page any more; where another one gets in; what Warren decided, and why
    Cut(usize), Address, /// which piece of a photo is one's face (face.rs): the photo itself, how close it is, that it is this one
    Lay, Near, Use, Why, /// the mail that proves the address, once more
    Prove }

/// What the server wants to hear, and what we call it.
const REASONS: [(&str, &str); 10] = [("harassment", "คุกคาม รังแก ตามตื๊อ"), ("private", "เอาเรื่องส่วนตัวหรือรูปของฉันมาลง"), ("minor_safety", "เกี่ยวกับเด็กหรือเยาวชน"), ("sexual_content", "โป๊เปลือย หรือเรื่องเพศ"), ("self_harm", "ทำร้ายตัวเอง"), ("hate", "เหยียด หรือเกลียดชัง"), ("violence", "ความรุนแรง หรือข่มขู่"), ("spam", "สแปม หลอกลวง"), ("impersonation", "แอบอ้างเป็นคนอื่น"), ("other", "อย่างอื่น")];
/// What the switch does, in plain words: it also tells others that whoever turns it on is 18 or over.
pub(super) const VIA: &str = "เพื่อนของเพื่อนเห็นคุณในคำแนะนำ และค้นเจอด้วยชื่อบางส่วน ปิดแล้วยังหาคุณเจอด้วยชื่อผู้ใช้เต็ม";
pub(super) const FOUND: &str = "คนอายุ 18 ปีขึ้นไปที่ยังไม่รู้จักคุณ จะเห็นห้องของคุณได้ และหาคุณจากบางส่วนของชื่อได้";
const FIELDS: [&str; 8] = ["a-name", "a-user", "a-mail", "a-pass", "a-born", "a-line", "a-why", "a-they"];

/// What somebody without an account pressed on the page of a real person: done as soon as they have one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Wish { Add, Talk, Tell, Block, /// something on their page (play.rs)
    Do(play::Deed), /// a like, or something to say, under a post: there the name beside it is the post's
    Like, Note, /// a post or a story (made.rs)
    Make }

/// What is known of the account, and what is being done about it.
#[derive(Default)]
pub(super) struct Account {
    pub guest: bool, mail: String, proved: bool, friends: bool, known: bool, /// (yours.rs)
    pub yours: super::yours::Yours, /// only friends write under your posts, and in your guestbook; nothing where the server has no such thing
    /// no birthday is known
    undated: bool, under: Option<bool>, wall: Option<bool>, pub posts: Option<bool>, book: Option<bool>, /// may people nobody introduced come across your page: only there for those who may choose
    found: Option<bool>, /// friends of friends may come across you. Nothing: a server from before that
    via: Option<bool>,
    pub busy: bool, pub wrong: Option<&'static str>, /// which field that is about
    /// what the account keeps of the ways one writes, whole: what the app knows nothing of goes back as it was
    pub style: Value, at: &'static str, pub done: Option<&'static str>, pub trail: Vec<Desk>, pub reason: Option<usize>, pub also: bool, /// which one is asked about (`still_at`)
    pub sure: String, /// signing up waits for the check
    pub(super) asked: Option<Desk>, /// the post or the story this was asked about, open again when it is done
    /// a message is being chosen here, to tell us about
    pub telling: Option<To>, pub from: Option<Box<Over>>, /// how far that was scrolled; and the stories one went on from, to somebody's page or elsewhere: how many ways back there were then, and where it lay
    pub down: Option<[f32; 2]>, /// where the list of the settings lay when one of them was opened
    pub list: Option<[f32; 2]>, pub left: Vec<(usize, Place, super::tale::Reel)>, pub face: Option<String>, pub piece: Option<super::face::Piece>, /// pictures that move, by their name
    pub moves: HashSet<String>, /// an address that leads to something the server has not told us about yet
    pub later: Option<String>, /// an address of your own somebody came by before they were signed in
    pub came: Option<String>, /// on whose page (the server's name for them) what was pressed; and that you stood on somebody's page when you signed in
    pub wish: Option<(String, Wish)>, /// what they made before they had an account, and whether it is a story
    pub made: Option<(bool, Half)>, /// their page is new and asks for a few things as soon as it is known (dress/quick.rs)
    pub start: bool, /// and what was written
    pub wrote: String, pub back: bool, /// (the AIs that may dress your page, the address where one gets in)
    pub ais: Option<(Vec<desk::Ai>, String)>, /// why a page of the settings could not be read, the last time it was asked for
    pub unread: Option<&'static str>, /// held back, or (true) closed; and whether there is something from Warren to read
    pub shut: Option<bool>, pub notice: bool, /// who got what is being passed on
    pub given: Vec<To>, /// in which order they stood there when that was opened: nobody changes places under a finger
    pub stood: Vec<To> }

impl Account {
    /// Has the server said how things are set? Until then nothing is shown as if it were off.
    pub fn knows(&self) -> bool { self.known }
    pub fn mail(&self) -> &str { &self.mail }
    /// Only friends: may write to you, under your posts, in your guestbook. Nothing where the server has no such thing.
    pub fn may_write(&self) -> [Option<bool>; 3] { [Some(self.friends), self.under, self.wall] }
    /// Only friends: see your posts, your guestbook.
    pub fn may_see(&self) -> [Option<bool>; 2] { [self.posts, self.book] }
    /// Friends of friends, and people nobody introduced, come across you.
    pub fn may_find(&self) -> (Option<bool>, Option<bool>) { (self.via, self.found) }
    pub fn busy(&self) -> bool { self.busy }
    pub fn wait(&mut self) { self.busy = true; }
}

/// An answer that is on its way.
#[derive(Clone, Debug)]
pub(super) enum Letter { /// back in a group (true), or it was said that you are not coming
    Joined(bool), In, Mine, Saved(&'static str), Settings, Forgot, Gone, Told { about: String, who: usize, block: bool }, Blocked(usize), Free(usize), Alone(usize), FaceUp, Face, Go, Again, Ais, Cut, Proof, /// where you are signed in; that one, or those, are signed out; an address for everything of yours
    Logins, There, Carry, /// something of your page is there again, or away
    Back(usize, bool), /// what a chat was before it was made quiet, or not; a friend was put into a group, or asked
    Hushed(String, bool), /// a rest from somebody, and how that stood before; a post that does not come by (true)
    Rested(String, Option<i64>), Hid(String, bool), Brought, /// somebody is out of a group, and who was in it before; its picture is up; it wears it
    Kicked(String, Vec<String>), CrowdUp(String), Crowd, /// yes to a group
    Stayed(String), /// all you said in a group is taken back, and then you leave it (true); you left it
    Unsaid(String, bool), Left(String), /// a chat is out of your list; and back in it
    Unlisted(String), Relisted(To), /// you nudged them: where, and the line of it
    Nudged(To, String) }

/// Where people write to Warren: `contact` in shared/site.ts.
pub(super) const CONTACT: &str = "warren@coldter.com";
/// The day somebody was born, however they wrote it: 24/12/2005, 24-12-2548, 2005-12-24, 24122005.
pub(super) fn born(t: &str) -> Option<String> {
    let t: String = t.chars().map(|c| if ('๐'..='๙').contains(&c) { char::from(b'0' + (c as u32 - '๐' as u32) as u8) } else { c }).collect(); let t = t.trim();
    // (all of it in one, as many type it on a phone: the day first, or the year)
    if t.len() == 8 && t.bytes().all(|c| c.is_ascii_digit()) { return born(&format!("{}/{}/{}", &t[..2], &t[2..4], &t[4..])).or_else(|| born(&format!("{}/{}/{}", &t[..4], &t[4..6], &t[6..]))); }
    let n: Vec<u32> = t.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [a, b, c] = n[..] else { return None }; let (d, m, y) = if a > 31 { (c, b, a) } else { (a, b, c) }; let y = if y > 2400 { y - 543 } else { y };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0); let days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    ((1900..=2100).contains(&y) && (1..=12).contains(&m) && d >= 1 && d <= days[m as usize - 1]).then(|| format!("{y:04}-{m:02}-{d:02}"))
}
/// How many letters take room: the marks above and below another do not, so a Thai name may be as long as any.
fn wide(t: &str) -> usize { use swash::text::{Category as C, Codepoint}; t.chars().filter(|c| !matches!(c.category(), C::Mark | C::SpacingMark | C::EnclosingMark | C::NonspacingMark)).count() }
fn handle(t: &str) -> String { t.trim().trim_start_matches('@').to_lowercase() }

impl App {
    pub(super) fn account_field(id: &str) -> Option<&'static str> { FIELDS.into_iter().find(|f| *f == id) }
    /// Return in one of the fields: the next empty one, else the button.
    pub(super) fn account_enter(&mut self, id: &'static str) {
        let Some(Over::Desk(d)) = self.over else { return }; let f = self.wanted_by(d); let at = f.iter().position(|x| x.0 == id).unwrap_or(0);
        match f.iter().skip(at + 1).find(|x| self.text(x.0).trim().is_empty()) { Some(x) => { self.live = x.0; self.asks.push(Ask::Focus); } None => self.desk(Do::Send) }
    }
    /// (whoever came in with one press was not asked for a birthday: an account of their own has one)
    fn wanted_by(&self, d: Desk) -> &'static [(&'static str, &'static str, bool)] { let f = Self::asks_for(d); if d == Desk::Claim && !self.mine.undated { &f[1..] } else { f } }
    /// What a sheet asks for: (field, hint, whether it is a password).
    fn asks_for(d: Desk) -> &'static [(&'static str, &'static str, bool)] {
        match d {
            Desk::In => &[("login", "อีเมลหรือชื่อผู้ใช้", false), ("pass", "รหัสผ่าน", true)],
            Desk::Up => &[("a-name", "ชื่อที่อยากให้เรียก", false), ("a-user", "ชื่อผู้ใช้ เช่น luna2k", false), ("a-born", "วันเกิด เช่น 24/12/2005", false), ("a-mail", "อีเมล ไม่ใส่ก็ได้", false), ("a-pass", "ตั้งรหัสผ่าน 8 ตัวขึ้นไป", true)],
            Desk::Try => &[("a-name", "ชื่อที่อยากให้เห็น ไม่ใส่ก็ได้", false)],
            Desk::Claim => &[("a-born", "วันเกิด เช่น 24/12/2005", false), ("a-user", "ชื่อผู้ใช้ เช่น luna2k", false), ("a-mail", "อีเมล ไม่ใส่ก็ได้", false), ("a-pass", "ตั้งรหัสผ่าน 8 ตัวขึ้นไป", true)],
            Desk::Forgot => &[("a-mail", "อีเมล", false)], Desk::Me => &[("a-name", "ชื่อที่อยากให้เรียก", false), ("a-user", "ชื่อผู้ใช้ เช่น luna2k", false), ("a-they", "ให้เรียกแทนว่า เช่น เธอ, he/him", false), ("a-line", "ตอนนี้เป็นยังไง", false)],
            Desk::Called(_) => &[("a-group", "ชื่อกลุ่ม", false)], Desk::Named => &[("a-name", "ชื่อที่อยากให้เรียก", false)],
            Desk::Mail => &[("a-mail", "อีเมลใหม่", false), ("pass", "รหัสผ่านตอนนี้", true)], Desk::Pass => &[("pass", "รหัสผ่านตอนนี้", true), ("a-pass", "ตั้งรหัสผ่าน 8 ตัวขึ้นไป", true)],
            Desk::Gone => &[("pass", "รหัสผ่านตอนนี้", true)], Desk::Tell(_) => &[("a-why", "เล่าเพิ่มได้ ถ้าอยากเล่า", false)], _ => &[],
        }
    }
    fn titles(&self, d: Desk) -> (&'static str, &'static str, &'static str) {
        match d {
            Desk::In => ("เข้าสู่ระบบ", "บัญชีเดียว ใช้ได้ทุกเครื่อง", "เข้าสู่ระบบ"), Desk::Up => ("สมัคร Warren", "ไม่ใส่อีเมลก็ได้ แต่ถ้าลืมรหัสผ่านจะเอาบัญชีคืนไม่ได้", "สมัครเลย"),
            Desk::Try => ("เข้าเลย ไม่ต้องสมัคร", "ไม่ใช้อีเมล ไม่ต้องตั้งรหัส อยากเก็บไว้ถาวรค่อยสมัครทีหลังได้ ถ้าไม่ได้เข้ามา 14 วัน ทุกอย่างของคุณในนี้จะถูกลบ", "เข้าเลย"), Desk::Claim => ("เก็บห้องนี้ไว้ถาวร", "ตั้งชื่อผู้ใช้กับรหัสผ่าน แล้วเข้าได้จากทุกเครื่อง อีเมลไม่ใส่ก็ได้ มีไว้เผื่อลืมรหัสผ่าน ลิงก์ที่ส่งไปแล้วยังพามาหาคุณได้อีก 90 วัน", "เก็บไว้เลย"),
            Desk::Named => ("ชื่อของคุณ", "คนที่คุยด้วยเห็นชื่อนี้ เปลี่ยนอีกเมื่อไรก็ได้", "ใช้ชื่อนี้"), Desk::Forgot => ("ลืมรหัสผ่าน", "เราจะส่งลิงก์ตั้งรหัสใหม่ไปให้ทางอีเมล", "ส่งลิงก์"), Desk::Me => ("ชื่อและรูป", "", "บันทึก"), Desk::Mail => ("เปลี่ยนอีเมล", "มีไว้เผื่อลืมรหัสผ่านเท่านั้น", "บันทึก"),
            Desk::Pass => ("เปลี่ยนรหัสผ่าน", "เครื่องอื่นที่เข้าไว้จะถูกออกจากระบบ", "บันทึก"), Desk::Set(s) => (s.title(), "", ""),
            Desk::Gone => ("ลบบัญชี", "ห้อง โพสต์ สตอรี่ และรูปของคุณจะหายไปถาวร เอากลับมาไม่ได้ เหลือแค่คำในข้อความที่ส่งไปแล้ว เก็บไว้ 7 วัน เผื่อคนที่ได้รับต้องการรายงานเท่านั้น", "ลบบัญชีถาวร"), Desk::Out => ("ออกเลยไหม", "ยังไม่ได้สมัคร ออกแล้วห้องนี้กับทุกอย่างในนี้จะถูกลบ เอากลับมาไม่ได้", "ออกและลบเลย"), Desk::Open => ("ให้คนใหม่เจอห้องคุณไหม", FOUND, "ให้เจอได้"), Desk::Held => ("ตอนนี้ส่งอะไรยังไม่ได้", "บัญชีของคุณอ่านได้อย่างเดียวอยู่สักพัก ดูได้ว่าเพราะอะไร และตอบกลับได้", "ดูว่าเพราะอะไร"),
            Desk::Shut => ("บัญชีนี้ถูกปิด", "ดูได้ว่าเพราะอะไร และตอบกลับได้", "ดูว่าเพราะอะไร"), Desk::Piece | Desk::Faces | Desk::Saw(_) | Desk::Shown(..) | Desk::Past | Desk::Keep(_) | Desk::Album(_) | Desk::More(_) | Desk::On(_) | Desk::Rest(_) | Desk::Far | Desk::Let(_) | Desk::Folk(_) => ("", "", ""), Desk::Called(_) => ("ชื่อกับรูปกลุ่ม", "ทุกคนในกลุ่มเห็น ไม่ใส่ก็ได้", "บันทึก"), Desk::Tell(_) => ("รายงาน", "เขาจะไม่รู้ว่าใครรายงาน", "ส่งรายงาน"),
            Desk::Sure(Last::Out) => ("ออกจากระบบ", "ห้อง เพื่อน และแชทของคุณรออยู่ที่เดิม", "ออกจากระบบ"),
            Desk::Sure(Last::Quit(_)) => ("ออกจากกลุ่ม", "ข้อความในกลุ่มจะหายไปจากแชทของคุณ จะกลับเข้ามาได้ต่อเมื่อมีคนในกลุ่มเพิ่มคุณอีกครั้ง", "ออกจากกลุ่ม"),
            Desk::Sure(Last::Kick(..)) => ("เอาออกจากกลุ่ม", "จะอ่านที่คุยกันต่อจากนี้ไม่ได้ คุณเป็นคนเดียวที่ชวนกลับเข้ามาได้", "เอาออก"),
            Desk::Sure(Last::Nobody) => ("ไม่รับคำขอทั้งหมด", "ทุกคนที่คุณไม่รู้จักและขอเป็นเพื่อนจะหายไปจากที่นี่ ส่วนคนที่ส่งข้อความมายังอยู่", "ไม่รับทั้งหมด"),
            Desk::Sure(Last::Unfriend(_)) => ("เลิกเป็นเพื่อน", "จะไม่เห็นโพสต์กับสตอรี่ของกันอีก เขาจะไม่ได้รับการแจ้งเตือน", "เลิกเป็นเพื่อน"),
            Desk::Sure(Last::Anyway) => ("ส่งแบบนี้เลย", "มีคำที่ทำร้ายคนอื่นได้อยู่ในนี้ ถ้ากำลังเล่าว่าเคยโดนเรียกแบบนี้ ก็ส่งได้", "ส่งแบบนี้เลย"),
            Desk::Sure(Last::Delete(a @ About::Story(_))) if self.whose(a) != Some(0) => ("เอาสตอรี่นี้ออก", "จะไม่มีใครในแก๊งเห็นอีก และเอากลับมาไม่ได้", "เอาออก"),
            Desk::Sure(Last::Delete(About::Said(..))) => ("ลบข้อความนี้", "จะหายไปจากแชทของทุกคนในนี้ และเอากลับมาไม่ได้", "ลบ"),
            Desk::Sure(Last::Delete(a)) => (match a { About::Story(_) => "ลบสตอรี่นี้", About::Note(..) => "ลบความเห็นนี้", _ => "ลบโพสต์นี้" }, "ลบแล้วเอากลับมาไม่ได้", "ลบ"),
            Desk::Block(_) => ("", "จะไม่เห็นกันอีก ทั้งห้อง โพสต์ และข้อความ เขาจะไม่รู้ว่าถูกบล็อก", "บล็อก"),
        }
    }

    // ---- doing
    pub(super) fn open_desk(&mut self, d: Desk) {
        let again = matches!(self.over, Some(Over::Desk(_))); let me = &self.house.rooms[0]; let (name, user, line, they) = (me.name.clone(), me.handle.clone(), me.line.clone(), me.pronouns.clone()); let mail = self.mine.mail.clone();
        (self.mine.wrong, self.mine.at, self.mine.done, self.mine.busy, self.mine.asked) = (None, "", None, false, None); self.texts.remove("pass"); self.texts.remove("a-pass"); self.net.quiet_wrong();
        if matches!(d, Desk::Tell(_)) { self.mine.telling = None; }
        match d {
            Desk::Me => { self.texts.insert("a-name", name); self.texts.insert("a-user", user); self.texts.insert("a-line", line); self.texts.insert("a-they", they); (self.mine.face, self.mine.piece) = (None, None); } Desk::Mail => { self.texts.insert("a-mail", mail); }
            Desk::Named => { let made_up = self.nameless(); self.texts.insert("a-name", if made_up { String::new() } else { name }); }
            Desk::Far => self.far_met(), Desk::More(a) => self.know_whose(a), Desk::On(a) => { self.mine.given.clear(); self.mine.stood = self.receivers(a); }
            Desk::Called(g) => { (self.mine.face, self.mine.piece) = (None, None); let name = self.house.groups.get(g).map_or(String::new(), |g| g.name.clone()); self.texts.insert("a-group", name); }
            Desk::Tell(_) => { self.texts.remove("a-why"); (self.mine.reason, self.mine.also) = (None, false); } Desk::Sure(s) => { self.mine.also = false; self.mine.sure = if let Last::Delete(a) = s { self.mark_of(a) } else { String::new() }; } Desk::Set(s) => self.set_needs(s), _ => {}
        }
        if again { self.over = Some(Over::Desk(d)); self.live = ""; self.rolls.remove(&Pane::Over); self.asks.push(Ask::Blur); } else { self.mine.trail.clear(); let stood = self.rolls.remove(&Pane::Over); self.put_by(); let from = self.over.take().filter(|o| matches!(o, Over::Post(_) | Over::Story(_) | Over::Make(_))); self.lift_up(Over::Desk(d)); (self.mine.from, self.mine.down) = (from.map(Box::new), stood); }
        if let Some(f) = self.wanted_by(d).iter().find(|f| self.text(f.0).is_empty()).filter(|_| !matches!(d, Desk::Tell(_) | Desk::Gone)) { self.write_in(f.0); }
    }
    /// Only somebody with an account can do this to a person who really exists. Nobody is told it was done when it was not: they are
    /// asked to join, and it is done then.
    pub(super) fn join_first(&mut self, a: Act) -> bool {
        if a == Act::Shut { (self.mine.wish, self.mine.made) = (None, None); } if self.net.on() { return false; }
        let here = self.cur(); let (i, w) = match a { Act::Do(d @ (Deed::Sign | Deed::Vote(_))) => (here, Wish::Do(d)), Act::Do(Deed::Talk | Deed::Key(_) | Deed::Cancel | Deed::Attach) | Act::Nudge => (here, Wish::Talk),
            Act::Like(k) => { let Some(p) = self.house.posts.get(k) else { return false }; let id = p.id.clone(); return self.house.find(&p.by).is_some_and(|i| self.visitor(i)) && self.ask_join(id, Wish::Like); }
            Act::Add(i) | Act::Accept(i) | Act::Refuse(i) => (i, Wish::Add), Act::Pop(To::One(i)) | Act::Open(To::One(i)) => (i, Wish::Talk), Act::Desk(Do::Open(Desk::Tell(About::Room(i)))) => (i, Wish::Tell), Act::Desk(Do::Open(Desk::Block(i))) => (i, Wish::Block), _ => return false };
        self.visitor(i) && self.ask_join(self.house.rooms[i].id.clone(), w)
    }
    /// You have no account, and they are somebody who really exists.
    pub(super) fn visitor(&self, i: usize) -> bool { !self.net.on() && self.house.rooms.get(i).is_some_and(|r| net::theirs(&r.id)) }
    pub(super) fn ask_join(&mut self, id: String, w: Wish) -> bool { self.open_desk(Desk::Up); self.mine.wish = Some((id, w)); true }
    /// They have an account now, and it is known how they stand with everybody.
    pub(super) fn grant(&mut self) {
        if self.net.homing || !self.net.on() { return; } let Some((id, w)) = self.mine.wish.clone() else { return }; if w == Wish::Make { self.mine.wish = None; return self.made_before(); }
        if matches!(w, Wish::Like | Wish::Note) { let Some(k) = self.house.posts.iter().position(|p| p.id == id) else { return };
            // coming back to their page closes whatever is open: only then
            if w == Wish::Note && self.house.find(&self.house.posts[k].by).is_none_or(|i| self.place != Place::Page(i)) { return; }
            self.mine.wish = None; if w == Wish::Like { if !self.house.posts[k].liked { self.act(Act::Like(k)); } } else { let t = std::mem::take(&mut self.mine.wrote); let id = self.house.posts[k].id.clone(); self.act(Act::Post(k)); let to = self.under_post(&id); self.drafts.insert(to, t); } return; }
        let Some(i) = self.house.find(&id) else { return };
        if matches!(w, Wish::Do(_)) && (self.worn(i).is_none() || self.place != Place::Page(i)) { return; } // their page is still on its way
        self.mine.wish = None; if i == 0 { return; } let b = self.house.rooms[i].bond;
        match w { Wish::Add if b == Bond::None => self.act(Act::Add(i)), Wish::Add if b == Bond::Asks => self.act(Act::Accept(i)), Wish::Talk if b == Bond::Friend => self.act(Act::Pop(To::One(i))), Wish::Talk if b == Bond::None => self.act(Act::Add(i)), Wish::Tell => self.desk(Do::Open(Desk::Tell(About::Room(i)))), Wish::Block => self.desk(Do::Open(Desk::Block(i))), Wish::Do(d) => self.deed_on(i, d), _ => {} }
    }
    /// Your page is dressed: asked once on this machine, and only those who may choose.
    pub(super) fn ask_open(&mut self) { if self.net.on() && self.mine.found == Some(false) && !self.house.asked && self.over.is_none() { self.house.asked = true; self.open_desk(Desk::Open); self.asks.push(Ask::Save); } }
    pub(super) fn desk(&mut self, what: Do) {
        match what {
            Do::Open(d) => { if let Some(Over::Desk(was)) = self.over { self.mine.trail.push(was); let trail = std::mem::take(&mut self.mine.trail); self.open_desk(d); self.mine.trail = trail; } else { self.open_desk(d); } }
            Do::Back => match self.mine.trail.pop() { Some(d) => { let typed = matches!(self.over, Some(Over::Desk(Desk::Faces))).then(|| FIELDS.map(|f| (f, self.texts.get(f).cloned()))); let trail = std::mem::take(&mut self.mine.trail); self.open_desk(d); self.mine.trail = trail; /* (what was typed before one went to look for a face) */ for (f, t) in typed.into_iter().flatten() { if let Some(t) = t { self.texts.insert(f, t); } } } None => self.act(Act::Shut) },
            Do::Send => self.send_desk(),
            Do::Reason(k) => { self.mine.reason = Some(k); self.mine.wrong = None; self.asks.push(Ask::Tick); }
            Do::Also => self.mine.also = !self.mine.also,
            Do::Friends(on) => { self.mine.friends = on; self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "dmPrivacy": if on { "friends" } else { "everyone" } }))); }
            Do::Stand(k) => self.stand_as(k), Do::Shown(k, on) => self.bring_back(k, on), Do::Told(k) => self.tell_me(k), Do::There(k) => self.leave_there(k), Do::Carry => self.take_along(),
            Do::Under(on) => { self.mine.under = Some(on); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "commentsFrom": if on { "friends" } else { "everyone" } }))); }
            Do::Posts(on) => { self.mine.posts = Some(on); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "postsFor": if on { "friends" } else { "everyone" } }))); }
            Do::Book(on) => { self.mine.book = Some(on); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "wallFor": if on { "friends" } else { "everyone" } }))); }
            Do::Wall(on) => { self.mine.wall = Some(on); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "wallFrom": if on { "friends" } else { "everyone" } }))); }
            Do::Hush(to) => self.hush_chat(to), Do::Off(i) => self.take_off(i), Do::Nudge(to) => { if self.over.is_some() { self.act(Act::Shut); } self.card_away(); self.nudge(to, None); } Do::Shakes(on) => self.let_shake(on), Do::Bring(g, i) => self.take_in(g, i),
            Do::Away(to) => { self.mine.telling = None; self.put_away(to); }
            Do::Point(to) => if self.mine.telling == Some(to) { self.mine.telling = None; self.asks.push(Ask::Tick); } else { self.mine.from = None; self.act(Act::Shut); if !self.sees(to) { self.act(Act::Open(to)); } self.mine.telling = Some(to); },
            Do::Join(k, yes) => { if k >= self.net.back.len() { return; } let b = self.net.back.remove(k); let path = format!("/api/me/group-asks/{}", b.id); self.call(Want::Desk(Letter::Joined(yes)), if yes { "PUT" } else { "DELETE" }, &path, None); self.asks.push(Ask::Tick); }
            Do::Anyway => { let k = self.net.again.take(); self.act(Act::Shut); if let Some(k) = k { self.net_anyway(k); } }
            Do::Kick(g, i) => self.kick(g, i), Do::Bare(g) => self.crowd_face(g, None),
            Do::Quit(g) => { let all = self.mine.also; self.act(Act::Shut); if g >= self.house.groups.len() { return; } match self.chat_of(To::Many(g)).filter(|_| self.net.on()) { Some(c) => if all { self.unsay_all(c, true); } else { self.quit_group(c); }, None => { self.gone(g); self.web.rev += 1; self.tell("ออกจากกลุ่มแล้ว"); } } }
            Do::Unsay(to) => if let Some(c) = self.chat_of(to).filter(|_| self.net.on() && matches!(to, To::Many(_))) { self.unsay_all(c, false); },
            Do::Nobody | Do::Let(..) | Do::Look(_) | Do::Hear(_) | Do::Shun(_) | Do::Enter(_) | Do::Stay(_) => self.far_do(what),
            Do::Roam(on) => self.roam(on),
            Do::Via(on) => { self.mine.via = Some(on); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "viaFriends": on }))); }
            Do::Found(on) => { self.mine.found = Some(on); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "discover": on }))); }
            Do::Unblock(i) => if self.house.rooms.get(i).is_some_and(|r| r.bond == Bond::Blocked) { self.house.rooms[i].bond = Bond::None; let id = self.house.rooms[i].id.clone(); self.call(Want::Desk(Letter::Free(i)), "DELETE", &format!("/api/relationships/{id}"), None); },
            Do::Unfriend(i) => { self.act(Act::Shut); if self.house.rooms.get(i).is_none_or(|r| r.bond != Bond::Friend) { return; } self.house.rooms[i].bond = Bond::None; self.web.rev += 1; self.asks.push(Ask::Save); if self.net.on() { let id = self.house.rooms[i].id.clone(); self.call(Want::Desk(Letter::Alone(i)), "DELETE", &format!("/api/relationships/{id}"), None); } self.tell("เลิกเป็นเพื่อนแล้ว"); }
            Do::Resend(a) => self.send_again(a), Do::Redo(a) => self.take_back(a),
            Do::Delete(About::Said(to, k)) => { let k = self.still_at(to, k); self.act(Act::Shut); if let Some(k) = k { self.act(Act::Unsay(to, k)); } self.tell("ลบแล้ว"); }
            Do::Delete(About::Note(p, k)) => if let Some(id) = self.house.posts.get(p).map(|p| p.id.clone()) { let to = self.under_post(&id); let k = self.still_at(to, k); self.act(Act::Shut); if let Some(k) = k { self.act(Act::Unsay(to, k)); } self.tell("ลบแล้ว"); },
            Do::Delete(a) => { let out = self.tale_open().zip(self.whose(a).filter(|i| *i != 0)); let path = match (self.mark_of(a), a) { (id, _) if !net::theirs(&id) => None, (id, About::Story(_)) if let Some((c, _)) = out => Some(format!("/api/crews/{}/stories/{id}", self.house.crews[c].id)), (id, About::Post(_)) => Some(format!("/api/posts/{id}")), (id, About::Story(_)) => Some(format!("/api/stories/{id}")), _ => None }; if let About::Post(_) = a { let id = self.mark_of(a); self.house.half.remove(&format!("edit {id}")); } self.hide(a); self.act(Act::Shut); self.tell("ลบแล้ว"); if self.net.on() && let Some(p) = path { self.withdraw(p); } }
            Do::Out => self.act(Act::SignOut),
            Do::Pass(i) => { self.act(Act::Shut); self.pass_on(About::Room(i)); }
            Do::Words(to, k) => { self.menu = None; self.web.rev += 1; if let Some(text) = self.house.talk(to).get(k).map(|m| m.text.clone()) { self.asks.push(Ask::Copy { text }); self.tell("คัดลอกแล้ว"); } }
            Do::Write => { self.asks.push(Ask::Copy { text: CONTACT.into() }); self.tell("คัดลอกแล้ว"); }
            Do::Handle => { let text = format!("@{}", self.house.rooms[0].handle); self.asks.push(Ask::Copy { text }); self.tell("คัดลอกแล้ว"); }
            Do::Link(a) => if let Some(text) = self.address_of(a) { self.act(Act::Shut); self.asks.push(Ask::Copy { text }); self.tell("คัดลอกลิงก์แล้ว"); },
            Do::Share(a) => if let Some(url) = self.address_of(a) { /* (with nobody here yet, what goes out is "be friends with me": the same page, and a picture that asks for it) */ let url = if a == About::Room(0) && self.net.on() && self.receivers(a).is_empty() { format!("{url}/hi") } else { url }; let text = self.whose(a).map_or(String::new(), |i| self.name(i)); self.act(Act::Shut); self.asks.push(Ask::Share { url, text }); }, Do::Give(a, to) => self.give(a, to),
            Do::Text(a) => if let Some(text) = self.wrote_in(a).map(String::from) { self.act(Act::Shut); self.asks.push(Ask::Copy { text }); self.tell("คัดลอกแล้ว"); },
            Do::Rest(i, h) => self.rest_from(i, h), Do::Wake(i) => { let Some(id) = self.house.rooms.get(i).map(|r| r.id.clone()) else { return }; self.wake(&id); if matches!(self.over, Some(Over::Desk(Desk::More(_)))) { let n = self.short(i); self.act(Act::Shut); self.notice = Some((format!("{} {n}", self.tr("เลิกพักแล้ว จะเห็นโพสต์กับสตอรี่ของ")), self.time)); } else { self.asks.push(Ask::Tick); } }
            Do::Hide(k, on) => { let Some(id) = self.house.posts.get(k).map(|p| p.id.clone()) else { return }; self.act(Act::Shut); self.hide_post(&id, on); if !on { self.tell("เลิกซ่อนแล้ว"); } } Do::Undo => self.take_it_back(), Do::Dye => { self.act(Act::Shut); self.act(Act::Looks); }
            Do::Read(p) => self.asks.push(Ask::Open { url: p.into() }), Do::Again(s) => { self.asks.push(Ask::Tick); self.set_needs(s); }
            Do::Face => self.asks.push(Ask::Pick { most: 1, from: "any", files: false }), Do::Cut(k) => self.cut_off(k), Do::Address => self.copy_address(), Do::Use => self.use_piece(), Do::Lay | Do::Near => {} Do::Why => self.read_why(), Do::Prove => if !self.mine.busy { self.mine.busy = true; self.call(Want::Desk(Letter::Proof), "POST", "/api/auth/verify/resend", None); },
        }
    }
    /// Where somebody's page is, for anybody to open.
    pub(super) fn address(&self, i: usize) -> String { format!("https://warren.watsocial.net/@{}", self.house.rooms.get(i).map_or("", |r| if r.handle.is_empty() { &r.id } else { &r.handle })) }
    #[cfg(test)] pub(super) fn hide_it_now(&mut self, id: &str) { self.hide_it(id); }
    #[cfg(test)] pub(super) fn mine_friends(&self) -> bool { self.mine.friends }
    #[cfg(test)] pub(super) fn wrong_now(&self) -> (&'static str, Option<&'static str>) { (self.mine.at, self.mine.wrong) }
    /// Somebody is writing where something was wrong.
    pub(super) fn mended(&mut self, id: &str) { if !id.is_empty() && self.mine.at == id { (self.mine.at, self.mine.wrong) = ("", None); } }
    fn no(&mut self, at: &'static str, t: &'static str) { (self.mine.at, self.mine.wrong, self.mine.busy) = (at, Some(t), false); if !at.is_empty() && Self::account_field(at).is_some() && self.wide() { self.live = at; self.asks.push(Ask::Focus); } }
    /// What is wrong with what stands in the fields, before anybody is asked.
    fn amiss(&self, d: Desk) -> Option<(&'static str, &'static str)> {
        for (id, _, secret) in self.wanted_by(d) {
            let t = self.text(id); let t = if *secret { t } else { t.trim().to_string() };
            let bad = match *id {
                /* (what can be left out) */ "a-name" if t.is_empty() && d == Desk::Try => continue, "a-mail" if t.is_empty() && matches!(d, Desk::Up | Desk::Claim) => continue, "a-name" if t.is_empty() => "ใส่ชื่อก่อน", "a-name" if wide(&t) > 32 || t.chars().count() > 96 => "ชื่อยาวได้ไม่เกิน 32 ตัว",
                "a-user" => { let u = handle(&t); if u.is_empty() { "ใส่ชื่อผู้ใช้ก่อน" } else if d == Desk::Me && u == self.house.rooms[0].handle { continue } else if u.len() < 2 || u.len() > 32 || u.contains("..") || u.starts_with('.') || u.ends_with('.') || !u.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.') { "ชื่อผู้ใช้ใช้ได้แค่ a-z 0-9 จุด และขีดล่าง 2-32 ตัว" } else { continue } }
                "a-mail" => { let ok = t.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.')) && !t.contains(char::is_whitespace); if ok { continue } "อีเมลไม่ถูก ลองดูอีกที" }
                "a-pass" if t.chars().count() < 8 => "รหัสผ่านต้องมี 8 ตัวขึ้นไป", "pass" | "login" if t.is_empty() && !(d == Desk::Gone && self.mine.guest) => "ใส่ให้ครบก่อน",
                "a-born" => match born(&t) { None => "ใส่วันเกิดแบบ วัน/เดือน/ปี", Some(b) => { if self.young(&b) { "ต้องอายุ 13 ปีขึ้นไปถึงจะใช้ Warren ได้" } else { continue } } }, _ => continue };
            return Some((id, bad));
        }
        None
    }
    fn young(&self, b: &str) -> bool {
        let p: Vec<i64> = b.split('-').filter_map(|x| x.parse().ok()).collect(); let days = |y: i64, m: i64, d: i64| { let y = if m <= 2 { y - 1 } else { y }; let e = y.div_euclid(400); let o = y - e * 400; let n = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1; e * 146_097 + o * 365 + o / 4 - o / 100 + n - 719_468 };
        let now = (self.now() + self.tz as i64 * 60_000).div_euclid(86_400_000); p.len() == 3 && self.now() > 0 && days(p[0] + 13, p[1], p[2]) > now
    }
    fn send_desk(&mut self) {
        let Some(Over::Desk(d)) = self.over else { return }; if self.mine.busy || self.mine.done.is_some() && !matches!(d, Desk::Me | Desk::Called(_)) { return; }
        if d == Desk::In { return self.net_sign_in(); }
        if let Desk::Block(i) = d { return self.block(i); } if let Desk::Sure(l) = d { return self.act(Act::Desk(l.deed())); }
        if matches!(d, Desk::Held | Desk::Shut) { return self.read_why(); }
        if let Desk::Tell(a) = d { return self.tell_on(a); }
        if let Some((at, t)) = self.amiss(d) { return self.no(at, t); }
        (self.mine.wrong, self.mine.at, self.mine.done, self.mine.busy) = (None, "", None, true); self.asks.push(Ask::Blur);
        match d {
            // somebody who is not here yet: is it a person at all?
            Desk::Up | Desk::Try => { self.mine.asked = Some(d); self.asks.push(Ask::Human); }
            Desk::Claim => { let mut b = json!({ "email": self.text("a-mail").trim(), "username": handle(&self.text("a-user")), "password": self.text("a-pass") }); if self.mine.undated { b["dateOfBirth"] = json!(born(&self.text("a-born")).unwrap_or_default()); } self.call(Want::Desk(Letter::Saved("เก็บไว้ให้แล้ว")), "POST", "/api/auth/guest/claim", Some(b)); }
            Desk::Forgot => { let b = json!({ "email": self.text("a-mail").trim() }); self.call(Want::Desk(Letter::Forgot), "POST", "/api/auth/forgot", Some(b)); }
            Desk::Me => {
                let me = &self.house.rooms[0]; let (name, user, line) = (self.text("a-name").trim().to_string(), handle(&self.text("a-user")), self.text("a-line").trim().to_string()); let (a, b, c) = (name != me.name, user != me.handle, line != me.line); let mut m = serde_json::Map::new();
                if a { m.insert("displayName".into(), json!(name)); } if b { m.insert("username".into(), json!(user)); }
                if c { self.house.rooms[0].line = line.clone(); self.call(Want::Quiet, "PATCH", "/api/me/profile", Some(self.of_side(json!({ "statusText": line })))); }
                let they: String = self.text("a-they").trim().chars().take(40).collect(); if they != self.house.rooms[0].pronouns { self.house.rooms[0].pronouns = they.clone(); self.web.rev += 1; self.call(Want::Quiet, "PATCH", "/api/me/profile", Some(self.of_side(json!({ "pronouns": they })))); }
                if m.is_empty() { self.mine.busy = false; self.mine.done = Some("บันทึกแล้ว"); self.asks.push(Ask::Save); } else { let b = if a { self.of_side(Value::Object(m)) } else { Value::Object(m) }; self.call(Want::Desk(Letter::Saved("บันทึกแล้ว")), "PATCH", "/api/me", Some(b)); }
            }
            Desk::Called(g) => self.call_it(g),
            Desk::Named => { let b = self.of_side(json!({ "displayName": self.text("a-name").trim() })); self.call(Want::Desk(Letter::Saved("บันทึกแล้ว")), "PATCH", "/api/me", Some(b)); }
            Desk::Mail => { let b = json!({ "email": self.text("a-mail").trim(), "currentPassword": self.text("pass") }); self.call(Want::Desk(Letter::Saved("ส่งลิงก์ยืนยันไปที่อีเมลใหม่แล้ว")), "PATCH", "/api/me", Some(b)); }
            Desk::Pass => { let b = json!({ "password": self.text("a-pass"), "currentPassword": self.text("pass") }); self.call(Want::Desk(Letter::Saved("เปลี่ยนรหัสผ่านแล้ว")), "PATCH", "/api/me", Some(b)); }
            Desk::Out => { self.raise(Act::Shut); self.net_sign_out(); }
            Desk::Open => { self.act(Act::Shut); self.desk(Do::Found(true)); /* (where there is nobody yet the place itself says so, and a word over it would lie on its keys) */ if !(matches!(self.place, Place::Swipe | Place::People) && self.friendless() && self.waits_to_meet()) { self.tell("คนใหม่เจอห้องคุณได้แล้ว"); } }
            Desk::Gone => { let b = if self.mine.guest { json!({}) } else { json!({ "password": self.text("pass") }) }; self.call(Want::Desk(Letter::Gone), "POST", "/api/me/delete", Some(b)); }
            _ => self.mine.busy = false,
        }
    }
    /// The check that somebody is a person came back.
    pub(super) fn is_human(&mut self) {
        let Some(d) = self.mine.asked.take() else { return }; if !matches!(self.over, Some(Over::Desk(x)) if x == d) { self.mine.busy = false; return; } let token = std::mem::take(&mut self.token); if token.is_empty() { return self.no("", "ตรวจไม่ผ่าน ลองอีกครั้ง"); }
        let (name, day) = (self.text("a-name").trim().to_string(), born(&self.text("a-born")).unwrap_or_default());
        if d == Desk::Try { self.call(Want::Desk(Letter::In), "POST", "/api/auth/guest", Some(json!({ "displayName": name, "human": token }))); }
        else { let b = json!({ "displayName": name, "dateOfBirth": day, "human": token, "username": handle(&self.text("a-user")), "email": self.text("a-mail").trim(), "password": self.text("a-pass") }); self.call(Want::Desk(Letter::In), "POST", "/api/auth/register", Some(b)); }
    }

    // ---- what is not right
    /// (what the server calls it, whose it is)
    fn target(&self, a: About) -> Option<(Value, usize)> {
        let h = &self.house;
        Some(match a {
            About::Room(i) => (json!({ "kind": "profile", "userId": h.rooms.get(i)?.id }), i),
            About::Said(to, k) => { let m = h.talk(to).get(k)?; let i = match to { To::One(i) => i, _ => h.find(&m.by)? }; (json!({ "kind": "message", "channelId": self.chat_of(to)?, "messageId": m.id.split('#').next(), "authorId": h.rooms[i].id }), i) }
            About::Post(k) => { let p = h.posts.get(k)?; (json!({ "kind": "post", "postId": p.id, "userId": p.by }), h.find(&p.by)?) }
            About::Story(k) => { let s = h.stories.get(k)?; (json!({ "kind": "story", "storyId": s.id, "userId": s.by }), h.find(&s.by)?) }
            About::Note(p, k) => { let p = h.posts.get(p)?; let n = p.notes.get(k)?; (json!({ "kind": "comment", "postId": p.id, "commentId": net::whole(&n.id), "userId": n.by }), h.find(&n.by)?) }
            About::Crowd(g) => { let i = self.whose(a)?; (json!({ "kind": "group", "channelId": self.chat_of(To::Many(g))?, "userId": h.rooms[i].id }), i) }
            About::Crew(c) => { let k = h.crews.get(c)?; (json!({ "kind": "crew", "crewId": k.id, "userId": k.owner }), self.whose(a)?) }
            About::Wall(i, k) => { let n = self.book(i).nth(k)?; (json!({ "kind": "guestbook", "entryId": n.id, "userId": n.by }), h.find(&n.by)?) }
        })
    }
    pub(super) fn whose(&self, a: About) -> Option<usize> { match a { About::Room(i) => (i < self.house.rooms.len()).then_some(i), About::Said(To::One(i), _) => Some(i), About::Said(to, k) => self.house.talk(to).get(k).and_then(|m| self.house.find(&m.by)), About::Post(k) => self.house.posts.get(k).and_then(|p| self.house.find(&p.by)), About::Story(k) => self.house.stories.get(k).and_then(|p| self.house.find(&p.by)), About::Note(p, k) => self.house.posts.get(p).and_then(|p| p.notes.get(k)).and_then(|n| self.house.find(&n.by)), About::Wall(i, k) => self.book(i).nth(k).and_then(|n| self.house.find(&n.by)), /* (alone in it: nobody's but yours) */ About::Crowd(g) => self.house.groups.get(g).map(|g| g.who.iter().filter_map(|w| self.house.find(w)).find(|i| *i != 0).unwrap_or(0)), About::Crew(c) => self.crew_room(c) } }
    fn tell_on(&mut self, a: About) {
        let Some(k) = self.mine.reason else { return self.no("", "เลือกก่อนว่าเรื่องอะไร") }; let Some(who) = self.whose(a) else { return self.act(Act::Shut) }; let block = self.mine.also && !a.many();
        // the sample's people are nobody: what you do about them stays here
        if !self.net.on() { self.hide(a); if block { self.shun(who); } self.act(Act::Shut); return self.tell(if a.many() { "ขอบคุณที่บอก" } else { "ขอบคุณที่บอก เราจะไม่ให้คุณเห็นอีก" }); }
        let Some((target, _)) = self.target(a) else { return self.no("", "ส่งไม่ได้ ลองอีกครั้ง") }; let why = self.text("a-why").trim().chars().take(1000).collect::<String>(); let mut b = json!({ "target": target, "reason": REASONS[k].0, "block": block }); if !why.is_empty() { b["details"] = json!(why); }
        (self.mine.wrong, self.mine.busy) = (None, true); let about = self.mark_of(a); self.call(Want::Desk(Letter::Told { about, who, block }), "POST", "/api/reports", Some(b));
    }
    /// Which one it is by now that was meant when it was asked about: others may have come or gone while the question stood there. None: it is gone already.
    /// (One that was still on its way has another name when it has arrived.)
    fn still_at(&self, to: To, k: usize) -> Option<usize> { let (all, id) = (self.house.talk(to), &self.mine.sure); if id.is_empty() { return (k < all.len()).then_some(k); } all.iter().position(|m| m.id == *id).or_else(|| (!net::theirs(id) && k < all.len()).then_some(k)) }
    /// The name of a thing, which stays the same while others come and go.
    fn mark_of(&self, a: About) -> String { match a { About::Post(k) => self.house.posts.get(k).map(|p| p.id.clone()), About::Story(k) => self.house.stories.get(k).map(|p| p.id.clone()), About::Note(p, k) => self.house.posts.get(p).and_then(|p| p.notes.get(k)).map(|n| n.id.clone()), About::Said(to, k) => self.house.talk(to).get(k).map(|m| m.id.clone()), About::Wall(i, k) => self.book(i).nth(k).map(|n| n.id.clone()), About::Room(_) | About::Crowd(_) | About::Crew(_) => None }.unwrap_or_default() }
    fn hide(&mut self, a: About) { let id = self.mark_of(a); self.hide_it(&id); }
    /// What you told us about is not shown to you again.
    fn hide_it(&mut self, id: &str) {
        if id.is_empty() { return; } let h = &mut self.house; if !h.hid.iter().any(|k| k == id) { h.hid.push(id.into()); let n = h.hid.len(); if n > 400 { h.hid.drain(..n - 400); } } self.posts_go(|p| p.id == id); let h = &mut self.house; h.stories.retain(|s| s.id != id); self.kept.past.retain(|s| s.id != id); for r in &mut h.rooms { for a in &mut r.albums { a.stories.retain(|s| s.id != id); } } for p in &mut h.posts { let n = p.notes.len(); p.notes.retain(|k| k.id != id); p.said = p.said.saturating_sub((n - p.notes.len()) as u32); }
        for (i, r) in h.rooms.iter_mut().enumerate() { let n = r.book.len(); r.book.retain(|k| k.id != id); if r.book.len() != n && let Some(s) = self.stale.get_mut(i) { *s = true; } r.talk.retain(|m| m.me || m.id != id); } for g in &mut h.groups { g.talk.retain(|m| m.me || m.id != id); } self.web.rev += 1; self.asks.push(Ask::Save);
    }
    /// Posts are taken away, and nobody is left standing in one of them, nor led back to it: one goes to where one came from.
    pub(super) fn posts_go(&mut self, gone: impl Fn(&Post) -> bool) {
        let ids: Vec<String> = self.house.posts.iter().filter(|p| gone(p)).map(|p| p.id.clone()).collect(); if ids.is_empty() { return; } self.house.posts.retain(|p| !gone(p));
        let at: Vec<u32> = (0..self.house.known.len()).filter(|n| ids.contains(&self.house.known[*n])).map(|n| n as u32).collect(); self.forget_ways(|w| matches!(w.place, Place::Post(n) if at.contains(&n)));
    }
    /// The server sends again what you do not want to see: what you told us about, and what somebody you blocked said under a post.
    pub(super) fn tidy(&mut self) {
        let h = &mut self.house; let shut: HashSet<String> = h.rooms.iter().filter(|r| r.bond == Bond::Blocked).map(|r| r.id.clone()).collect(); if h.hid.is_empty() && shut.is_empty() && h.taken.is_empty() { return; } let (hid, taken) = (&h.hid, &h.taken); let back = |id: &String| App::taken(taken, id); let gone = |id: &String| hid.contains(id) || back(id);
        h.posts.retain(|p| !gone(&p.id) && !shut.contains(&p.by)); h.stories.retain(|s| !gone(&s.id) && !shut.contains(&s.by)); for p in &mut h.posts { let n = p.notes.len(); p.notes.retain(|k| !gone(&k.id) && !shut.contains(&k.by)); p.said = p.said.saturating_sub((n - p.notes.len()) as u32); }
        for r in &mut h.rooms { r.talk.retain(|m| if m.me { !back(&m.id) } else { !gone(&m.id) }); r.book.retain(|k| !gone(&k.id) && !shut.contains(&k.by)); } for g in &mut h.groups { g.talk.retain(|m| if m.me { !back(&m.id) } else { !gone(&m.id) }); }
    }
    /// Said in a group by somebody you blocked: folded away.
    /// All you sent in a group goes, for everybody. Also when you are not in it any more.
    fn unsay_all(&mut self, c: String, leave: bool) { let path = format!("/api/channels/{c}/messages?by=me"); self.call(Want::Desk(Letter::Unsaid(c, leave)), "DELETE", &path, None); }
    fn quit_group(&mut self, c: String) { let path = format!("/api/channels/{c}/members/{}", self.house.rooms[0].id); self.call(Want::Desk(Letter::Left(c)), "DELETE", &path, None); }
    pub(super) fn folded(&self, m: &Msg) -> bool { !m.me && !m.note && !m.by.is_empty() && self.house.find(&m.by).is_some_and(|i| self.house.rooms[i].bond == Bond::Blocked) }
    /// Nothing stands before this sheet: it closes, it does not lead back.
    pub(super) fn mine_from_here(&mut self) { self.mine.trail.clear(); }
    pub(super) fn block(&mut self, i: usize) { let on = self.net.on(); self.shun(i); self.act(Act::Shut); if on { let id = self.house.rooms[i].id.clone(); self.call(Want::Desk(Letter::Blocked(i)), "PUT", &format!("/api/relationships/{id}/block"), None); } self.tell("บล็อกแล้ว"); }
    /// Somebody is not here any more, for you: nothing of theirs is shown, and you are not standing in their page.
    pub(super) fn shun(&mut self, i: usize) {
        let Some(id) = self.house.rooms.get(i).filter(|_| i != 0).map(|r| r.id.clone()) else { return }; let r = &mut self.house.rooms[i]; (r.bond, r.unread) = (Bond::Blocked, 0); r.why.clear();
        self.posts_go(|p| p.by == id); self.house.stories.retain(|s| s.by != id); for p in &mut self.house.posts { let n = p.notes.len(); p.notes.retain(|k| k.by != id); p.said = p.said.saturating_sub((n - p.notes.len()) as u32); p.hearts.retain(|h| *h != id); } self.house.rooms[0].book.retain(|n| n.by != id);
        if self.pop == Some(To::One(i)) { self.pop = None; } self.forget_ways(|w| w.place == Place::Page(i) || w.chat == Some(To::One(i))); if self.chat == Some(To::One(i)) { self.chat = None; } self.web.rev += 1; self.asks.push(Ask::Save);
    }

    // ---- what the server said
    pub(super) fn desk_answer(&mut self, l: Letter, status: u32, v: &Value) {
        let ok = (200..300).contains(&status); if !matches!(l, Letter::Settings | Letter::Mine | Letter::Free(_) | Letter::Alone(_) | Letter::Unsaid(..) | Letter::Left(_) | Letter::Blocked(_) | Letter::Go | Letter::Ais | Letter::Cut | Letter::Logins | Letter::There | Letter::Back(..) | Letter::Hushed(..) | Letter::Unlisted(_) | Letter::Relisted(_) | Letter::Nudged(..) | Letter::Rested(..) | Letter::Hid(..) | Letter::Brought | Letter::Stayed(_)) { self.mine.busy = false; }
        // what the server did not like, in our words
        let gone = matches!(l, Letter::Gone); // there the password is the one you have
        let refused = |fallback: &'static str| -> (&'static str, &'static str) {
            let e = &v["error"]; let f = &e["fields"]; let code = e["code"].as_str().unwrap_or(""); let taken = code == "taken";
            if status == 0 { ("", "ต่อเน็ตไม่ได้ ลองอีกครั้ง") } else if status == 429 { ("", "ลองบ่อยไปหน่อย รอสักครู่แล้วลองใหม่") } else if code == "human_check" { ("", "ตรวจไม่ผ่าน ลองอีกครั้ง") }
            else if !f["username"].is_null() { ("a-user", if taken { "มีคนใช้ชื่อผู้ใช้นี้แล้ว" } else { "ชื่อผู้ใช้ใช้ได้แค่ a-z 0-9 จุด และขีดล่าง 2-32 ตัว" }) } else if !f["email"].is_null() { ("a-mail", if taken { "อีเมลนี้มีบัญชีอยู่แล้ว" } else { "อีเมลไม่ถูก ลองดูอีกที" }) }
            else if !f["dateOfBirth"].is_null() { ("a-born", "ต้องอายุ 13 ปีขึ้นไปถึงจะใช้ Warren ได้") } else if !f["displayName"].is_null() { ("a-name", "ชื่อยาวได้ไม่เกิน 32 ตัว") } else if !f["currentPassword"].is_null() || matches!(status, 401 | 403) || (gone && !f["password"].is_null()) { ("pass", "รหัสผ่านไม่ถูก") } else if !f["password"].is_null() { ("a-pass", "รหัสผ่านต้องมี 8 ตัวขึ้นไป") } else { ("", fallback) }
        };
        match l {
            // whoever joins has years to choose from, not an empty room
            // (whoever came for a room to talk is brought there, and their page waits until they look at it)
            Letter::In => if ok { let talks = self.mine.came.as_deref().is_some_and(|c| c.starts_with("/r/")); self.texts.remove("a-pass"); self.move_in(&v["me"]); self.mine_is(&v["me"]); if self.mine.back || talks { return; } self.quick_start(); } else { let (at, t) = refused("สมัครไม่ได้ตอนนี้ ลองอีกครั้ง"); self.no(at, t); },
            Letter::Mine => if ok { self.mine_is(&v["me"]); self.settings_are(&v["settings"]); } else { self.mine.unread = Some(desk::unread(status, v)); },
            Letter::Settings => if ok { self.settings_are(&v["settings"]); } else { self.mine.known = false; self.tell("บันทึกไม่ได้ ลองอีกครั้ง"); self.call(Want::Desk(Letter::Again), "GET", "/api/me", None); },
            Letter::Again => if ok { self.settings_are(&v["settings"]); },
            Letter::Back(k, on) => self.brought_back(k, on, ok.then_some(v)),
            Letter::Saved(t) => if ok { self.card_later(); self.texts.remove("pass"); self.texts.remove("a-pass"); self.mine_is(&v["me"]); self.meet(&v["me"]); self.mine.done = Some(t); self.asks.push(Ask::Save); if matches!(self.over, Some(Over::Desk(Desk::Named))) { self.act(Act::Shut); self.tell(t); } if matches!(self.over, Some(Over::Desk(Desk::Claim))) { self.act(Act::Shut); self.tell(t); self.call(Want::Desk(Letter::Again), "GET", "/api/me", None); } } else { let (at, t) = refused("บันทึกไม่ได้ ลองอีกครั้ง"); self.no(at, t); },
            Letter::Forgot => if ok { self.mine.done = Some("ส่งแล้ว ถ้าอีเมลนี้มีบัญชี จะได้รับลิงก์ในไม่กี่นาที"); } else { let (at, t) = refused("ส่งไม่ได้ ลองอีกครั้ง"); self.no(at, t); },
            Letter::Gone => if ok { let id = self.house.rooms[0].id.clone(); self.leave(); (self.house.wore.remove(&id), self.house.left.remove(&id), self.house.kept.remove(&id)); self.house.tries.remove(&id); self.mine = Account::default(); self.asks.push(Ask::Save); self.tell("ลบบัญชีแล้ว"); } else { let (at, t) = refused("ลบไม่ได้ตอนนี้ ลองอีกครั้ง"); self.no(at, t); },
            Letter::Told { about, who, block } => if ok || status == 409 { self.hide_it(&about); if block { self.shun(who); } if matches!(self.over, Some(Over::Desk(Desk::Tell(_)))) { self.act(Act::Shut); } self.tell(if about.is_empty() && !block { "ขอบคุณที่บอก เราจะเข้าไปดู" } else { "ขอบคุณที่บอก เราจะเข้าไปดู และไม่ให้คุณเห็นอีก" }); } else if status == 404 { self.no("", "นานเกินไปแล้ว รายงานอันนี้ไม่ได้"); } else { let (_, t) = refused("ส่งไม่ได้ ลองอีกครั้ง"); self.no("", t); },
            Letter::Proof => if ok { (self.mine.wrong, self.mine.done) = (None, Some("ส่งลิงก์ไปที่อีเมลแล้ว")); } else { let (_, t) = refused("ส่งไม่ได้ ลองอีกครั้ง"); self.no("", t); },
            Letter::Logins => if ok { self.logins_are(v); } else { self.mine.unread = Some(desk::unread(status, v)); }, Letter::There => { if !ok { self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); } self.ask_logins(); }
            Letter::Carry => match v["url"].as_str() { Some(u) if ok => { self.tell("เปิดในเบราว์เซอร์แล้ว ไฟล์จะโหลดลงเครื่อง"); self.asks.push(Ask::Open { url: u.into() }); } _ => self.tell(if status == 429 { "เพิ่งขอไป รอสักครู่แล้วลองใหม่" } else { "ทำไม่สำเร็จ ลองอีกครั้ง" }) },
            Letter::Ais => if ok { self.ais_are(&v); } else { self.mine.unread = Some(desk::unread(status, v)); }, Letter::Cut => { if !ok { self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); } self.ask_ais(); }
            Letter::Blocked(i) => if !ok { self.house.rooms[i].bond = Bond::None; self.web.rev += 1; self.tell("บล็อกไม่ได้ ลองอีกครั้ง"); },
            Letter::Free(i) => if !ok { self.house.rooms[i].bond = Bond::Blocked; self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); },
            Letter::Alone(i) => if !ok { self.house.rooms[i].bond = Bond::Friend; self.web.rev += 1; self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); },
            // first what was said, and only then the group itself: whoever is out of it with their words still in there cannot get at them
            Letter::Unsaid(c, leave) => if ok || status == 404 { if let Some(g) = self.house.groups.iter().position(|g| g.id == c) { self.house.groups[g].talk.retain(|m| !m.me || m.note); } self.web.rev += 1; self.asks.push(Ask::Save); if leave { self.quit_group(c); } else { self.tell("ลบข้อความของคุณแล้ว"); } } else { self.tell("ลบไม่ได้ตอนนี้ ลองอีกครั้ง"); },
            Letter::Left(c) => if ok || matches!(status, 403 | 404) { if let Some(g) = self.house.groups.iter().position(|g| g.id == c) { self.gone(g); } self.net.ended.remove(&c); self.web.rev += 1; self.tell("ออกจากกลุ่มแล้ว"); } else { self.tell("ออกไม่ได้ตอนนี้ ลองอีกครั้ง"); },
            Letter::Kicked(c, was) => self.kicked(&c, was, ok, status),
            Letter::CrowdUp(c) => if ok { let up = v["upload"]["id"].as_str().unwrap_or("").to_string(); self.crowd_wears(&c, Some(&up)); } else { self.mine.face = None; let (_, t) = refused("ส่งรูปไม่ได้ ลองอีกครั้ง"); self.no("", t); },
            Letter::Crowd => { self.mine.face = None; if ok { self.house_channels(&v["channel"]); self.mine.done = Some("บันทึกแล้ว"); } else { let (_, t) = refused("ส่งรูปไม่ได้ ลองอีกครั้ง"); self.no("", t); } }
            Letter::FaceUp => if ok { self.mine.busy = true; let id = v["upload"]["id"].as_str().unwrap_or("").to_string(); self.call(Want::Desk(Letter::Face), "PATCH", "/api/me/profile", Some(self.of_side(json!({ "avatarUploadId": id })))); } else { let (_, t) = refused("ส่งรูปไม่ได้ ลองอีกครั้ง"); self.no("", t); },
            Letter::Face => if ok { self.card_later(); self.mine.face = None; self.mine.done = Some("บันทึกแล้ว"); let p = &v["profile"]; if let Some(f) = p["avatarUrl"].as_str() { let f = net::media(f, 320, None); self.face_is(&f); self.own_photo_worn(); } self.asks.push(Ask::Save); } else { let (_, t) = refused("ส่งรูปไม่ได้ ลองอีกครั้ง"); self.no("", t); },
            Letter::Stayed(id) => if ok { self.house_channels(&v["channel"]); } else { if let Some(g) = self.house.groups.iter_mut().find(|g| g.id == id) { g.far = true; } self.web.rev += 1; self.tell(super::desk::refusal(v).unwrap_or("ทำไม่สำเร็จ ลองอีกครั้ง")); },
            Letter::Rested(id, was) => self.rested(&id, was, ok, v), Letter::Hid(id, on) => self.hid(&id, on, ok),
            Letter::Unlisted(id) => self.taken_off(&id, ok, status), Letter::Relisted(to) => self.put_back_went(to, ok, status, v), Letter::Nudged(to, id) => self.nudge_went(to, &id, ok, status, v), Letter::Hushed(id, was) => if !ok { self.net.hushed.insert(id, was); self.web.rev += 1; self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); }, Letter::Brought => self.brought(ok, status, v),
            Letter::Joined(yes) => if yes && ok { self.house_channels(&v["channel"]); self.tell("กลับเข้ากลุ่มแล้ว"); } else if !ok && status != 404 { self.net_fresh(); if yes { self.tell(super::desk::refusal(v).unwrap_or("ทำไม่สำเร็จ ลองอีกครั้ง")); } },
            Letter::Go => if ok { let u = if v["user"].is_null() { &v["profile"] } else { &v["user"] }; let i = self.meet(u); self.dress_up(v); if i != 0 || u["id"].as_str() == Some(self.house.rooms[0].id.as_str()) { self.show(Place::Page(i)); self.cover.set(0.0); self.arrived(i); self.grant(); } } else { self.tell(if status == 0 { "ต่อเน็ตไม่ได้ ลองอีกครั้ง" } else { "ไม่เจอใครชื่อนี้" }); },
        }
    }
    pub(super) fn mine_is(&mut self, me: &Value) { if me["id"].is_null() { return; } self.mine.guest = me["guest"].as_bool().unwrap_or(false); self.mine.mail = me["email"].as_str().unwrap_or("").into(); self.mine.proved = me["emailVerified"].as_bool().unwrap_or(true); self.mine.undated = me["dateOfBirth"].as_str() == Some(""); }
    pub(super) fn settings_are(&mut self, s: &Value) { if s.is_null() { return; } if s["appTheme"].is_object() { self.ways_are(&s["appTheme"]); self.nudges.off = s["appTheme"]["nudges"] == "off"; } self.mine.known = true; self.mine.friends = s["dmPrivacy"].as_str() == Some("friends"); self.mine.yours.are(s); self.mine.found = s["discover"].as_bool(); self.mine.via = s["viaFriends"].as_bool(); let only = |k: &str| s[k].as_str().map(|v| v == "friends"); (self.mine.under, self.mine.wall, self.mine.posts, self.mine.book) = (only("commentsFrom"), only("wallFrom"), only("postsFor"), only("wallFor")); }

    // ---- painted
    pub(super) fn desk_sheet(&mut self, pen: &mut Pen, d: Desk, all: [f32; 4]) {
        match d { Desk::Me | Desk::Faces | Desk::Called(_) | Desk::Piece if self.has_piece() => self.piece_sheet(pen, all), Desk::Faces => self.faces_sheet(pen, all), Desk::Piece => {} Desk::Set(s) => self.set_sheet(pen, s, all), Desk::Far => self.far_sheet(pen, all), Desk::Folk(g) => self.folk_sheet(pen, g, all), Desk::Let(i) => self.let_sheet(pen, i, all), Desk::More(a) => self.more_sheet(pen, a, all), Desk::On(a) => self.pass_sheet(pen, a, all), Desk::Rest(i) => self.rest_sheet(pen, i, all), Desk::Tell(a) => self.tell_sheet(pen, a, all), Desk::Saw(k) => self.saw_sheet(pen, k, all), Desk::Past => self.past_sheet(pen, all), Desk::Keep(k) => self.keep_sheet(pen, k, all), Desk::Album(a) => self.album_sheet(pen, a, all), Desk::Shown(k, a) => self.shown_sheet(pen, k, a, all), _ => self.form(pen, d, all) }
    }
    pub(super) fn top_of(&mut self, pen: &mut Pen, [x, y, w, _]: [f32; 4], title: &str) {
        let c = self.tone(); let back = !self.mine.trail.is_empty(); let l = if back { self.knob(pen, [x + 28.0, y + 34.0], icons::LEFT, 20.0, c.ink, Act::Desk(Do::Back)); x + 52.0 } else { x + 24.0 };
        self.label(pen, [l, y + 21.0, w - 76.0 - (l - x)], title, 19.0, true, c.ink); self.knob(pen, [x + w - 30.0, y + 34.0], icons::CLOSE, 22.0, c.soft, Act::Shut);
    }
    /// A sheet that asks for something and has one button.
    fn form(&mut self, pen: &mut Pen, d: Desk, all: [f32; 4]) {
        let c = self.tone(); let (title, sub, go) = self.titles(d); let name; let title = match d { Desk::Block(i) => { name = format!("{} {}?", self.tr("บล็อก"), self.name(i)); &name } Desk::Sure(Last::Kick(_, i)) => { name = self.tr("เอา {} ออก?").replace("{}", &self.name(i)); &name } Desk::Sure(_) => { name = format!("{}?", self.tr(title)); &name } _ => self.tr(title) };
        let sub = if let Desk::Block(i) = d && self.house.groups.iter().any(|g| !g.out && g.who.contains(&self.house.rooms[i].id)) { "จะไม่เห็นห้อง โพสต์ และแชทของกันอีก เขาจะไม่รู้ว่าถูกบล็อก แต่ในกลุ่มที่อยู่ด้วยกัน เขายังอ่านข้อความของคุณได้ ถ้าไม่อยากให้อ่าน ให้ออกจากกลุ่มนั้น" } else { sub };
        // what this device would forget is counted, before it does
        let sub = match self.left_here() { n if n > 0 && d == Desk::Sure(Last::Out) => self.tr(if n == 1 { "มีอย่างหนึ่งในเครื่องนี้ที่ยังไม่ได้ส่งหรือเขียนค้างไว้ ถ้าออกตอนนี้จะหายไป" } else { "มี {} อย่างในเครื่องนี้ที่ยังไม่ได้ส่งหรือเขียนค้างไว้ ถ้าออกตอนนี้จะหายไป" }).replace("{}", &n.to_string()), _ if d == Desk::Me => self.only_in_this().unwrap_or_default(), _ if sub.is_empty() => String::new(), _ => self.tr(sub).to_string() };
        let look = Look { size: 13.5, max: 380f32.min(all[2] - 20.0) - 48.0, ..Look::default() }; let wrong = if d == Desk::In { self.net.wrong() } else { self.mine.wrong }; let note = wrong.map(|t| (t, true)).or(self.mine.done.map(|t| (t, false))).or_else(|| { let (new, me) = (handle(&self.text("a-user")), &self.house.rooms[0].handle); (d == Desk::Me && !self.mine.guest && !new.is_empty() && new != *me).then_some(("ลิงก์ที่ไปหาชื่อเดิมจะเปิดไม่ได้อีก คนอื่นเอาชื่อเดิมไปใช้ไม่ได้ 90 วัน ระหว่างนั้นคุณเปลี่ยนกลับมาใช้ได้", false)) });
        let sh = if sub.is_empty() { 0.0 } else { pen.kit.ty.measure(&sub, None, look).1 + 12.0 }; let nh = note.map_or(0.0, |(t, _)| pen.kit.ty.measure(self.tr(t), None, look).1 + 12.0); let f = self.wanted_by(d); let f = if d == Desk::Gone && self.mine.guest { &[][..] } else { f }; let own = if d == Desk::Me { self.style_of(0) } else { None }; let face = if matches!(d, Desk::Called(_) | Desk::Named) { 92.0 } else if d != Desk::Me { 0.0 } else if own.is_some() { 142.0 } else { 92.0 };
        let more: &[(&str, &str, Desk)] = match d { Desk::In => &[("", "ลืมรหัสผ่าน", Desk::Forgot), ("ยังไม่มีบัญชี", "สมัคร", Desk::Up)], Desk::Up => &[("มีบัญชีแล้ว", "เข้าสู่ระบบ", Desk::In), ("ยังไม่อยากสมัคร", "ลองเข้าไปดูก่อน", Desk::Try)], Desk::Try => &[("เอาแบบถาวรเลย", "สมัคร", Desk::Up), ("มีบัญชีแล้ว", "เข้าสู่ระบบ", Desk::In)], Desk::Out => &[("ถ้าเสียดาย", "เก็บห้องนี้ไว้ถาวร", Desk::Claim)], Desk::Shut => &[("ไม่อยากอยู่ต่อแล้ว", "ลบบัญชี", Desk::Gone)], _ => &[] };
        let beside = match d { Desk::Open => Some(("ยังก่อน", Act::Shut)), Desk::Sure(l) => Some((if l == Last::Anyway { "กลับไปแก้" } else { "ไม่ใช่ตอนนี้" }, Act::Shut)), Desk::Mail if self.mine.known && !self.mine.proved && !self.mine.mail.is_empty() => Some(("ส่งลิงก์ยืนยันไปที่อีเมลนี้", Act::Desk(Do::Prove))), _ => None };
        let law = matches!(d, Desk::Up | Desk::Try | Desk::Claim); let lh = if law { 44.0 } else { 0.0 };
        let [x, y, w, h] = self.sheet_of(pen, all, 380.0, 62.0 + if matches!(d, Desk::Sure(Last::Quit(_))) { 50.0 } else { 0.0 } + sh + face + f.len() as f32 * 54.0 + nh + 62.0 + lh + (more.len() + usize::from(beside.is_some())) as f32 * 32.0 + if more.is_empty() { 8.0 } else { 14.0 }); self.top_of(pen, [x, y, w, h], title); let (l, inner) = (x + 24.0, w - 48.0); let mut at = y + 60.0;
        if !sub.is_empty() { at += pen.text(l, at - 4.0, &sub, None, look, c.soft, 1.0)[1] + 12.0; }
        // the way everybody else sees you, while you write it
        if face > 0.0 { let mid = x + w / 2.0; let r = [mid - 38.0, at, 76.0, 76.0];
            let new = self.mine.face.clone(); if let Some(s) = &own { let was = new.map(|k| std::mem::replace(&mut self.house.rooms[0].face, k)); self.stamp(pen, s, [mid, at + 42.0], 84.0, -0.05); if let Some(k) = was { self.house.rooms[0].face = k; } let n = self.text("a-name").trim().to_string(); let n = if n.is_empty() { self.name(0) } else { n }; let nw = self.rehearse(pen, |a, pen| a.plate_name(pen, Some(s), &n, [l, at, inner - 20.0])); self.plate_name(pen, Some(s), &n, [mid - (nw - 7.0) / 2.0, at + 98.0, inner - 20.0]); } else if let Some(k) = new { let p = self.pic(&k); pen.art(r, p, None, 38.0, Fix::default(), None, None); } else { if let Desk::Called(g) = d { self.crowd(pen, To::Many(g), [r[0], r[1]], 76.0, c.paper); } else { self.portrait(pen, 0, [r[0], r[1]], 76.0, None); } }
            if let Desk::Called(g) = d && self.house.groups.get(g).is_some_and(|g| !g.face.is_empty()) && !self.mine.busy { let t = self.tr("เอารูปออก"); let look = Look { size: 13.5, bold: true, ..Look::default() }; pen.text(r[0] + 92.0, at + 28.0, t, None, look, c.soft, 1.0); let tw = self.long(pen, t, 13.5, true); self.hot(pen, [r[0] + 84.0, at + 18.0, tw + 16.0, 40.0], Act::Desk(Do::Bare(g))); }
            /* (their charm hangs at the foot of it) */ let b = if own.is_some() { [r[0] + 64.0, r[1] - 8.0, 28.0, 28.0] } else { [r[0] + 52.0, r[1] + 50.0, 28.0, 28.0] }; pen.flat([b[0] - 2.0, b[1] - 2.0, 32.0, 32.0], c.paper, 16.0, 0, 0.0, None); pen.flat(b, solid(c.ink), 14.0, 0, 0.0, None); pen.icon([b[0] + 14.0, b[1] + 14.0], icons::PENCIL, 15.0, [c.paper[0], c.paper[1], c.paper[2]], 1.0); self.hot(pen, r, if matches!(d, Desk::Called(_)) { Act::Desk(Do::Face) } else { Act::Faces(faces::Do::Open) }); at += face; }
        let here = note.is_some_and(|n| n.1) && f.iter().any(|x| x.0 == self.mine.at); let tell = |a: &App, pen: &mut Pen, at: f32| if let Some((t, _)) = note { pen.text(l + 2.0, at - 3.0, a.tr(t), None, look, chats::clear(chats::hex3(bar::RED), a.tone().paper), 1.0); };
        for (id, hint, secret) in f { self.box_for(pen, id, hint, *secret, [l, at, inner, 46.0]); at += 54.0; if here && *id == self.mine.at { tell(self, pen, at); at += nh; } }
        if here {} else if let Some((t, bad)) = note { let t = self.tr(t); pen.text(l, at + 1.0, t, None, look, if bad { chats::clear(chats::hex3(bar::RED), c.paper) } else { c.ink }, 1.0); at += nh; }
        if matches!(d, Desk::Sure(Last::Quit(_))) { let on = self.mine.also; at += self.switch(pen, [l, at, inner], icons::TRASH, "ลบทุกอย่างที่ฉันส่งในกลุ่มนี้", on, Act::Desk(Do::Also)) + 4.0; }
        let busy = self.mine.busy || (d == Desk::In && self.net.busy()); let r = [l, at + 4.0, inner, 46.0]; let act = if d == Desk::In { Act::SignIn } else { Act::Desk(Do::Send) };
        if matches!(d, Desk::Gone | Desk::Out | Desk::Block(_) | Desk::Sure(_)) && !matches!(d, Desk::Sure(Last::Anyway | Last::Out)) { pen.flat(r, era::hex(bar::RED), 23.0, 0, 0.0, None); let was = pen.op; if busy { pen.op *= 0.5; } pen.text(x + w / 2.0, r[1] + 12.7, self.tr(go), None, Look { size: 14.5, bold: true, side: Side::Centre, ..Look::default() }, WHITE, 1.0); pen.op = was; if !busy { self.glow(pen, r, 23.0); self.hot(pen, r, act); } }
        else { self.button(pen, r, self.tr(if busy { "รอแป๊บนึง..." } else { go }), true, !busy, act); }
        at += 62.0; if let Some((t, act)) = beside { let t = self.tr(t); let tw = self.long(pen, t, 14.0, true); let from = x + (w - tw) / 2.0; pen.text(from, at, t, None, Look { size: 14.0, bold: true, ..Look::default() }, c.ink, 1.0); self.hot(pen, [from - 16.0, at - 8.0, tw + 32.0, 34.0], act); }
        if law { self.law(pen, [x, at, w], if d == Desk::Try { "กดแล้วถือว่าอายุ 13 ปีขึ้นไป และยอมรับ" } else { "กดแล้วถือว่ายอมรับ" }); at += lh; }
        for (a, b, to) in more { let (a, b) = (if a.is_empty() { "" } else { self.tr(a) }, self.tr(b)); let look = Look { size: 14.0, ..Look::default() }; let aw = if a.is_empty() { 0.0 } else { pen.kit.ty.measure(a, None, look).0 + 8.0 }; let bw = self.long(pen, b, 14.0, true); let from = x + (w - aw - bw) / 2.0; pen.text(from, at, a, None, look, c.soft, 1.0); pen.text(from + aw, at, b, None, Look { bold: true, ..look }, c.ink, 1.0); self.hot(pen, [from - 6.0, at - 6.0, aw + bw + 12.0, 32.0], Act::Desk(Do::Open(*to))); at += 32.0; }
    }
    pub(super) fn box_for(&mut self, pen: &mut Pen, id: &'static str, hint: &'static str, secret: bool, r: [f32; 4]) {
        let c = self.tone(); let [l, at, inner, h] = r; pen.flat(r, c.lift, 14.0, 0, 0.0, None); let bad = self.mine.at == id && self.mine.wrong.is_some(); if bad { pen.flat(r, era::hex(bar::RED), 14.0, 0, 1.5, None); } else if self.live == id && self.typing { pen.flat(r, solid(c.ink), 14.0, 0, 1.5, None); }
        let hint = self.tr(hint); self.slot(pen, Slot { id, at: [l + 16.0, at + (h - 24.0) / 2.0, inner - 32.0, 24.0], hit: r, hint, size: 15.0, lines: false, secret });
    }
    /// One line of a list: a picture, words, what it is now or a switch.
    pub(super) fn desk_row(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], path: &'static str, t: &str, now: &str, act: Act, red: bool) { self.desk_tall(pen, [x, y, w, 46.0], path, t, now, act, red); }
    /// The same with room for something under it.
    pub(super) fn desk_tall(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4], path: &'static str, t: &str, now: &str, act: Act, red: bool) {
        let r = [x, y, w, h]; self.glow(pen, r, 12.0); self.desk_said(pen, [x, y, w], path, t, now, red); self.hot(pen, r, act);
    }
    /// One of a list on a card behind which there is more. What lights up under the mouse is as large as the plate under the one that is open.
    pub(super) fn desk_on(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4], path: &'static str, t: &str, now: &str, act: Act, red: bool) {
        self.glow(pen, [x + 2.0, y + 2.0, w - 4.0, h - 4.0], 12.0); self.desk_said(pen, [x, y + h / 2.0 - 23.0, w - 22.0], path, t, now, red); pen.icon([x + w - 20.0, y + h / 2.0], icons::NEXT, 16.0, self.tone().soft, 1.0); self.hot(pen, [x, y, w, h], act);
    }
    fn desk_said(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], path: &'static str, t: &str, now: &str, red: bool) {
        let c = self.tone(); let ink = if red { chats::clear(chats::hex3(bar::RED), c.paper) } else { c.ink }; pen.icon([x + 24.0, y + 23.0], path, 20.0, ink, 1.0); let nw = if now.is_empty() { 0.0 } else { self.long(pen, now, 13.5, false).min(w * 0.42) };
        self.label(pen, [x + 48.0, y + 12.0, w - 66.0 - nw], t, 15.0, false, ink); if !now.is_empty() { self.label(pen, [x + w - nw - 14.0, y + 13.5, nw + 2.0], now, 13.5, false, c.soft); }
    }
    pub(super) fn switch(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], path: &'static str, t: &'static str, on: bool, act: Act) -> f32 {
        // (larger letters go on in a second line: what is not said whole cannot be decided)
        let c = self.tone(); let look = Look { size: 15.0, max: w - 118.0, lead: 1.3, ..Look::default() }; let t = self.tr(t); let th = pen.kit.ty.measure(t, None, look).1; let h = if th > 30.0 { th + 24.0 } else { 46.0 }; let r = [x, y, w, h]; self.glow(pen, r, 12.0); pen.icon([x + 24.0, y + h / 2.0], path, 20.0, c.ink, 1.0); if h > 46.0 { pen.text(x + 48.0, y + 12.0, t, None, look, c.ink, 1.0); } else { self.label(pen, [x + 48.0, y + 12.0, w - 118.0], t, 15.0, false, c.ink); } let s = [x + w - 56.0, y + h / 2.0 - 13.0, 44.0, 26.0]; pen.flat(s, if on { solid(c.ink) } else { [c.ink[0], c.ink[1], c.ink[2], 0.2] }, 13.0, 0, 0.0, None); pen.flat([s[0] + if on { 21.0 } else { 3.0 }, s[1] + 3.0, 20.0, 20.0], c.paper, 10.0, 0, 0.0, None); self.hot(pen, r, act); h
    }
    /// What scrolled out of its frame cannot be pressed there.
    pub(super) fn keep_in(&mut self, from: usize, [_, y, _, h]: [f32; 4]) { let mut k = from; while k < self.hits.len() { let t = &mut self.hits[k]; let (a, b) = ((t.c[1] - t.half[1]).max(y), (t.c[1] + t.half[1]).min(y + h)); if b - a < 6.0 { self.hits.remove(k); } else { t.c[1] = (a + b) / 2.0; t.half[1] = (b - a) / 2.0; k += 1; } } }
    /// The crew something was written in, and who did, when you may make people quiet there.
    pub(super) fn quiets(&self, a: About) -> Option<(usize, usize)> {
        let c = match a { About::Said(to, _) => self.crew_of(to)?.0, About::Post(p) | About::Note(p, _) => { let id = &self.house.posts.get(p)?.crew; self.house.crews.iter().position(|c| !id.is_empty() && c.id == *id)? } _ => return None };
        let i = self.whose(a)?; (i != 0 && self.crew_may(c, "keep")).then_some((c, i))
    }
    /// How they stand there is known by the time the menu is read: nobody makes quiet who stands above them.
    pub(super) fn know_whose(&mut self, a: About) {
        let Some((c, i)) = self.quiets(a) else { return }; if self.den.one.as_ref().is_some_and(|o| o.0 == c && o.1.who == i) { return; }
        self.den.one = self.den.people.iter().find(|m| self.den.of == Some(c) && m.who == i).cloned().map(|m| (c, m)); if self.den.one.is_none() { self.net_whom(c, i); }
    }
    /// Somebody was made quiet, or may speak again.
    pub(super) fn quieted(&mut self, c: usize, m: &super::crews::Member) {
        if self.den.one.as_ref().is_some_and(|o| o.0 == c && o.1.who == m.who) { self.den.one = Some((c, m.clone())); } if !matches!(self.over, Some(Over::Desk(Desk::More(a))) if self.quiets(a) == Some((c, m.who))) { return; }
        self.act(Act::Shut); let n = self.name(m.who); let t = if m.hushed > self.now() { format!("{n} {}", self.hushed_till("ต้องเงียบ", m.hushed)) } else { format!("{n} {}", self.tr("คุยได้แล้ว")) }; self.notice = Some((t, self.time));
    }
    fn tell_sheet(&mut self, pen: &mut Pen, a: About, all: [f32; 4]) {
        let c = self.tone(); let Some(i) = self.whose(a) else { return self.act(Act::Shut) }; let [x, y, w, h] = self.sheet_of(pen, all, 400.0, 755.0); let title = self.tr("รายงาน"); self.top_of(pen, [x, y, w, h], title); let foot = y + h - 70.0; let body = [x, y + 58.0, w, foot - y - 62.0]; self.hot(pen, body, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, body[1], x + w, body[1] + body[3]]); let from = self.hits.len(); let slid = self.rolled(Pane::Over); let mut at = body[1] + 6.0 - slid; let (l, inner) = (x + 12.0, w - 24.0);
        let look = Look { size: 13.5, max: inner - 24.0, ..Look::default() }; let _ = i; pen.text(l + 12.0, at, self.tr(if let About::Crowd(_) = a { "คนในกลุ่มจะไม่รู้ว่าใครรายงาน" } else if a.many() { "คนในแก๊งจะไม่รู้ว่าใครรายงาน" } else { "เขาจะไม่รู้ว่าใครรายงาน" }), None, look, c.soft, 1.0); at += 22.0; if matches!(a, About::Said(..)) { let t = self.tr("ข้อความก่อนและหลังอันนี้ อย่างละไม่เกิน 5 ข้อความ จะส่งไปให้เราดูด้วย โดยไม่มีชื่อใคร"); at += pen.text(l + 12.0, at, t, None, look, c.soft, 1.0)[1]; } at += 8.0;
        for (k, (_, t)) in REASONS.iter().enumerate() { let r = [l, at, inner, 42.0]; self.glow(pen, r, 12.0); let on = self.mine.reason == Some(k); let d = [l + 14.0, at + 10.0, 22.0, 22.0]; if on { pen.icon([d[0] + 11.0, d[1] + 11.0], icons::TICK, 25.0, c.ink, 1.0); } else { pen.flat(d, c.line, 11.0, 0, 2.0, None); } let t = self.tr(t); self.label(pen, [l + 50.0, at + 10.0, inner - 60.0], t, 15.0, on, c.ink); self.hot(pen, r, Act::Desk(Do::Reason(k))); at += 43.0; }
        // somebody may need more than a form
        if self.mine.reason.is_some_and(|k| REASONS[k].0 == "self_harm") { let t = self.tr("ถ้าตอนนี้มีใครอยู่ในอันตราย โทรหาคนใกล้ตัว หรือสายด่วนสุขภาพจิต 1323 (ไทย) ได้ตลอด 24 ชั่วโมง"); let q = pen.kit.ty.measure(t, None, Look { size: 13.5, max: inner - 32.0, ..Look::default() }).1; pen.flat([l + 4.0, at + 4.0, inner - 8.0, q + 20.0], c.lift, 14.0, 0, 0.0, None); pen.text(l + 16.0, at + 14.0, t, None, Look { size: 13.5, max: inner - 32.0, ..Look::default() }, c.ink, 1.0); at += q + 32.0; }
        at += 6.0; let hint = self.tr("เล่าเพิ่มได้ ถ้าอยากเล่า"); let b = [l + 4.0, at, inner - 8.0, 76.0]; pen.flat(b, c.lift, 14.0, 0, 0.0, None); self.slot(pen, Slot { id: "a-why", at: [b[0] + 14.0, at + 11.0, b[2] - 28.0, 56.0], hit: b, hint, size: 14.5, lines: true, secret: false }); at += 84.0;
        if !a.many() { let t = "บล็อกด้วย"; let on = self.mine.also; self.switch(pen, [l, at, inner], icons::BAN, t, on, Act::Desk(Do::Also)); at += 48.0; }
        self.keep_in(from, body); pen.clip = clip; self.roll(Pane::Over, at + slid - (body[1] + body[3]) + 6.0);
        if let Some(t) = self.mine.wrong { let t = self.tr(t); pen.text(x + w / 2.0, foot - 18.0, t, None, Look { size: 13.0, side: Side::Centre, ..Look::default() }, chats::clear(chats::hex3(bar::RED), c.paper), 1.0); }
        let ready = self.mine.reason.is_some() && !self.mine.busy; let r = [x + 20.0, foot + 6.0, w - 40.0, 46.0]; let was = pen.op; if !ready { pen.op *= 0.35; } self.button(pen, r, self.tr("ส่งรายงาน"), true, false, Act::Desk(Do::Send)); pen.op = was; if ready { self.hot(pen, r, Act::Desk(Do::Send)); }
    }

    // ---- from outside: a link, a notification
    /// Opens what an address of ours leads to: `/@name`, `/chat/<id>`, `/p/<post>`, `/settings`, `/login`, `/register`. What it does not know opens the feed.
    pub fn go(&mut self, path: &str) {
        let p = path.split(['?', '#']).next().unwrap_or("").trim_end_matches('/').replacen("/channels/@me", "/chat", 1); let p = p.as_str(); let p = p.strip_prefix("/app").filter(|r| r.is_empty() || r.starts_with('/')).unwrap_or(p); self.mine.later = None; let mut k = p.split('/').filter(|x| !x.is_empty()); let (a, b) = (k.next().unwrap_or(""), k.next().unwrap_or(""));
        // an album on somebody's page, and what that page looks like: the page comes first (kept.rs, first.rs)
        let way: Vec<&str> = p.split('/').filter(|x| !x.is_empty()).collect(); let of = match way[..] { ["u", _, ref w @ ..] => w, [who, ref w @ ..] if who.starts_with('@') => w, _ => &[] };
        self.kept.way = match of { ["h", id] => { self.kept.asked.clear(); Some((kept::Way::Album(id.to_string()), None)) } ["look"] => Some((kept::Way::Look, None)), _ => None };
        // (a post of somebody's has its own address, also the one that is sent to others)
        if a == "u" && let (Some("p"), Some(id)) = (k.next(), k.next()) && net::theirs(id) { return self.to_post(id.into()); }
        let name = a.strip_prefix('@').or((a == "u").then_some(b)).map(|n| n.to_lowercase());
        if let Some(n) = name.filter(|n| !n.is_empty()) {
            if let Some(i) = self.house.rooms.iter().position(|r| !r.crew && (self.net.on() || net::theirs(&r.id)) && r.bond != Bond::Blocked && (r.handle.eq_ignore_ascii_case(&n) || r.id == n)) { self.show(Place::Page(i)); self.cover.set(0.0); self.arrived(i); return; }
            return if n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') { self.call(Want::Desk(Letter::Go), "GET", &format!("/api/profiles/{n}"), None) } else { self.tell("ไม่เจอใครชื่อนี้") };
        }
        // your own friends and chats, and nobody is signed in: who you are comes first, and then there
        if !self.net.on() && matches!(a, "friends" | "chat" | "crew" | "notes") { if self.place != Place::Feed { self.show(Place::Feed); } self.mine_from_here(); self.open_desk(Desk::In); self.mine.came = Some(path.into()); return; }
        // (from the sign-up of the website: worker/door/sign.ts)
        if a == "start" { if self.net.on() && !self.quick() /* (a shell may say it twice: at its start, and when it is known who is there) */ { self.show(Place::Page(0)); self.cover.set(0.0); self.mine.start = true; } return; }
        match (a, b) { ("sample", "swipe") => self.act(Act::Tab(Place::Swipe)), ("sample", "chat") => self.act(Act::Tab(Place::Chats)), ("sample", "friends") => self.act(Act::Tab(Place::People)), ("sample", id) if !self.net.on() => { let i = if id == "me" { Some(0) } else { self.house.find(id) }; self.show(i.map_or(Place::Feed, Place::Page)); self.cover.set(0.0); } ("chat", "") => self.act(Act::Tab(Place::Chats)), ("chat", id) => { if let Some(to) = self.where_is(id) { self.act(Act::Open(to)); } else { self.mine.later = self.net.on().then(|| path.to_string()); if self.mine.later.is_some() { self.chat = None; } if self.place != Place::Chats || self.can_back() { self.act(Act::Tab(Place::Chats)); } } } ("p", id) => self.to_post(id.into()), ("r", v) => { let v = v.to_string(); self.number_way(&v); } ("swipe", _) => self.act(Act::Tab(Place::Swipe)), ("friends", _) => self.act(Act::Tab(Place::People)), ("sample", "crews") | ("crews", _) => self.act(Act::Tab(Place::Crews)), ("crew", h) if !h.is_empty() => { let t = p.split('/').filter(|x| !x.is_empty()).nth(2).unwrap_or("").to_string(); let h = h.to_string(); self.crew_way(&h, &t); } ("notes", _) => self.show(Place::Notes), ("settings", _) => self.show(Place::Settings(settings::Set::NAMES.iter().find(|n| n.1 == b).map_or(settings::Set::List, |n| n.0))), ("login", _) if !self.net.on() => self.open_desk(Desk::In), ("register", _) if !self.net.on() => self.open_desk(Desk::Up), _ => if self.place != Place::Feed || self.over.is_some() { self.show(Place::Feed); } }
    }
    /// Everybody is here now: where you wanted to go before that. Not when you have gone somewhere else meanwhile, and only once.
    pub(super) fn go_on(&mut self) { if let Some(p) = self.mine.later.take() && self.place == Place::Chats { self.go(&p); if self.mine.later.take().is_some() { self.tell("ไม่เจอแชทนี้"); if self.wide() && let Some(to) = self.talks().first().copied() { self.act(Act::Open(to)); } } } }
    /// The address of what is being looked at, for a browser's own bar.
    pub fn at(&self) -> String { let ours = if self.net.on() { "/app" } else { "/app/sample" }; match self.place { Place::Feed => "/app".into(), Place::Swipe => format!("{ours}/swipe"), Place::Chats => self.chat.and_then(|t| self.chat_of(t)).map_or(format!("{ours}/chat"), |c| format!("/app/chat/{c}")), Place::People => format!("{ours}/friends"), Place::Crews => format!("{ours}/crews"), Place::Keep(c, _) if c >= self.house.crews.len() => "/app/crews".into(), Place::Crew(c) | Place::Keep(c, _) => self.crew_at(c), Place::Post(p) => self.house.known.get(p as usize).map_or("/app".into(), |id| format!("/app/p/{id}")), Place::Notes => "/app/notes".into(), Place::Settings(s) => format!("/app/settings{}", settings::Set::NAMES.iter().find(|n| n.0 == s).map_or(String::new(), |n| format!("/{}", n.1))), Place::Page(i) if !self.net.on() && !net::theirs(&self.house.rooms[i].id) => format!("/app/sample/{}", if i == 0 { "me" } else { &self.house.rooms[i].id }), Place::Page(i) => { let r = &self.house.rooms[i]; format!("/app/@{}", if r.handle.is_empty() { &r.id } else { &r.handle }) } } }
}
#[cfg(test)] mod tests { use super::born;
    #[test] fn a_birthday_is_read_however_it_is_written() {
        for (t, want) in [("24/12/2005", Some("2005-12-24")), ("24-12-2548", Some("2005-12-24")), ("2005-12-24", Some("2005-12-24")), ("1 2 2001", Some("2001-02-01")), ("29/2/2004", Some("2004-02-29")), ("29/2/2005", None), ("31/4/2001", None), ("", None), ("hello", None), ("24/12", None), ("99999999999/1/1", None)] { assert_eq!(born(t).as_deref(), want, "{t}"); }
    }
}
