//! Talking with Warren's server, without a line of networking: what is wanted goes out as `Ask`s, what comes back goes in
//! through `answer`, `heard` and `socket`. The shell only carries it, so all of them talk the same way.
//!
//! The house that came with the app waits in `Net::aside` while somebody is signed in, and is written to disk with theirs
//! inside it (`House::account`): signing out puts everything back where it was. Rooms and groups are only ever added while
//! the app runs, because everything else knows them by their number.
use super::{gaps::{self, Piece}, *};
use crate::{data::Paper, words};
use serde_json::{Value, json};
use std::collections::VecDeque;

/// What was asked, so the answer can be put where it belongs.
#[derive(Clone, Debug)]
pub(super) enum Want {
    Quiet, Login, Me, /// what happened to you (notes.rs), and a post by itself
    News { older: bool }, One(String), /// everything the first screen needs, in one answer. `first`: the app has just started, and nobody has said yet that you are still signed in
    Home { first: bool }, Channels, Talk { to: To, piece: Piece, page: usize }, Chat(To), Said { to: To, id: String }, /// (`film`: the clip this is the still of, which is up already)
    Sheet { to: To, id: String, film: Option<String> },
    Bond { i: usize, was: Bond }, Found, Maybe, People, Stories, /// the stories of one person who does not come by
    Theirs(usize), Feed { older: bool }, Posts, Book(usize), Sign { i: usize, id: String },
    /// what a story stands on: its name, the name of what goes up now, and what is up already
    StoryUp { id: String, key: String, got: Vec<String> }, Story(String), /// `stills`: which picture belongs to which clip, by what the server calls them; `film`: what was sent up is a clip and its picture comes next
    PostUp { id: String, key: String, left: Vec<String>, got: Vec<String>, stills: Vec<(String, String)>, film: bool }, Post(String), /// one that is out was changed
    Changed(String), /// your page (keep.rs)
    Page(keep::Sent), /// more pages than one (sides.rs)
    Sides(sides::Sent), /// rooms with a number (number.rs)
    Number(number::Letter), /// another face (faces.rs)
    Faced, /// the picture for links to it (link.rs)
    Card(link::Shown), /// what a song is called, by the link to it (dress/theirs.rs)
    Tune(String), Tunes(String), /// what was said with these words in it (recall.rs)
    Recalled { one: bool, turn: u32, more: bool }, /// something is taken back: a message, a post, a line in a guestbook
    Taken(String),
    Look { to: To, look: String }, /// a picture for behind it is up
    Wall { to: To, look: String }, Like { id: String, liked: bool }, /// account.rs
    Desk(account::Letter), /// crewnet.rs
    Crew(crewnet::Letter), /// show.rs
    Browse(browse::Letter), Show(show::Letter), /// kept.rs
    Kept(kept::Letter), /// what an address of a crew leads to (leads.rs), and who can be called in a talk (naming.rs)
    Lead(String), Names { talk: String, q: String }, /// GIFs to choose from (pick.rs); something said was changed, and what it was before (mend.rs)
    Gifs(u32), Mended { to: To, was: Box<Msg> } }

impl Want {
    /// Something was to be made, and the answer does not say what it is called.
    fn unnamed(&self, v: Option<&Value>) -> bool {
        let k = match self { Want::Said { to: To::Under(_), .. } => "comment", Want::Said { .. } => "message", Want::Chat(_) => "channel", Want::Post(_) => "post", Want::Story(_) => "story", Want::Sign { .. } => "entry", Want::Sheet { .. } | Want::StoryUp { .. } | Want::PostUp { .. } => "upload", _ => return false };
        v.is_none_or(|v| s(&v[k], "id").is_empty())
    }
}
/// How long it waits before it is tried again, longer every time.
const AGAIN: [i64; 5] = [2_000, 5_000, 15_000, 30_000, 60_000];
/// So many of what was said under a post come at once (worker/routes/comments.ts).
const UNDER: usize = 50;
/// What was said longer ago than this does not go out by itself.
const HOUR: i64 = 3_600_000;
/// Will the same be refused again?
fn refused(status: u32) -> bool { (400..500).contains(&status) && !matches!(status, 408 | 429) }
const ANYWAY: account::Desk = account::Desk::Sure(account::Last::Anyway);
#[derive(Default)]
pub(super) struct Net {
    /// what stands on the app's icon, as the shell was last told
    pub badge: Option<u32>, /// the house from before signing in. Somebody is signed in when it is there
    pub aside: Option<Box<House>>, waiting: HashMap<u32, Want>, count: u32, pub(super) me: String, busy: bool, wrong: Option<&'static str>, started: bool,
    /// where the server is: an address that begins with it is one of ours
    pub site: String, /// GIFs can be looked for: it has a key for that
    pub gifs: bool,
    // the open line
    line: bool, pub(super) ready: bool, pub(super) ops: Vec<String>, /// it knows of a rest from somebody (rest.rs)
    pub(super) rests: bool, retry: i64, tries: u32, ping: i64, last: i64, visiting: String, /// since when the window has not been in front
    pub(super) behind: i64, /// who is on your page now, as the server says it: first come first
    pub callers: Vec<String>,
    // things to send, one conversation at a time and in order
    held: Vec<(To, String)>, sending: HashSet<To>, /// where one did not get there: how often by now, and when it is tried again
    stumbled: HashMap<To, (usize, i64)>, /// somebody pressed for it: it goes however long ago it was said
    pressed: HashSet<String>, wrote: HashMap<To, i64>,
    // how conversations are dressed: what the server has (None: a look of the website's own), whose new one is on its way, and since when you were choosing
    looks: HashMap<To, Option<String>>, dyeing: HashSet<To>, chose: HashMap<To, i64>,
    // things to read
    queue: VecDeque<To>, reading: HashSet<To>, pub(super) whole: HashSet<To>, /// where something is missing in the middle: by the message after it (gaps.rs); and when it is asked for again
    pub(super) gaps: HashMap<To, Vec<String>>, pub(super) gap_wait: i64, /// what was said, by its words: in all of them, and in one (recall.rs)
    pub(super) recall: [recall::Recall; 2], fetched: HashMap<usize, i64>, /// who is another one by now, and when they are looked at again
    turned: HashMap<usize, i64>, glanced: HashSet<String>, late: Option<To>, seek: i64, older: bool, end: bool, plain: bool, fresh: i64, /// the first screen: on its way, when it came, and that this server is too old to know of it
    pub homing: bool, pub(super) homed: i64, old: bool,
    /// the page somebody signed in with was made on this machine, and the server may not have it yet
    pub brought: bool, /// what the server will not have: only what the net kept back goes out again by itself
    refused: HashMap<String, &'static str>, /// what did not get there although the server could be reached: the trouble is on its side
    broke: HashSet<String>, /// the server answers ordinary requests, since when there has been no line (0: there is one), and when the server is asked next instead
    answers: bool, down: i64, poll: i64, /// the last message of each conversation the server was told you have read
    acked: HashMap<To, String>, /// it was asked whether a person is signing in
    asked: bool, /// up to which message each was read, on whatever machine
    read: HashMap<To, String>, /// what went out with words in it, until it is answered: it may have to go once more. Never a password
    out: HashMap<u32, Sent>, /// it was refused for a word, and may go all the same if whoever wrote it says so
    pub again: Option<Again>, /// groups you left, and who would like you back in them
    pub back: Vec<Back>, /// conversations somebody else ended, by the server's name: what was said stays on the screen, to be reported, until it is put away
    pub ended: HashSet<String>, /// chats that say nothing when somebody writes there (true). Only those the server speaks of, by their id
    pub hushed: HashMap<String, bool>, /// chats you took out of your list, with people nobody here has met yet: by whom, which, and when something was last said there
    pub unlisted: HashMap<String, (String, i64)>, /// what was taken back did not get through (`House::taken`): when it is told again
    owing: Option<i64>, /// asked to be your friend, and none of them is to be: told one after the other
    pub nobody: VecDeque<usize> }
/// A group you left by yourself, and a friend in it who asks you to come back (docs/api.md §12).
pub(super) struct Back { pub id: String, pub name: String, pub many: usize, pub by: String }
#[derive(Clone)]
struct Sent { method: String, path: String, body: Value }
pub(super) struct Again { want: Want, sent: Sent, said: Value }
impl Net {
    pub fn on(&self) -> bool { self.aside.is_some() }
    /// Is it on its way now?
    pub fn going(&self, id: &str) -> bool { self.waiting.values().any(|w| match w { Want::PostUp { id: i, .. } | Want::Post(i) | Want::Changed(i) | Want::StoryUp { id: i, .. } | Want::Story(i) | Want::Sign { id: i, .. } => i == id, _ => false }) }
    /// Why the server did not take it, when it said so.
    pub fn why(&self, id: &str) -> Option<&'static str> { self.refused.get(id).copied().filter(|t| !t.is_empty()) }
    pub fn refuse(&mut self, id: &str, why: &'static str) { self.refused.insert(id.into(), why); }
    pub fn forget_why(&mut self, id: &str) { self.refused.remove(id); self.broke.remove(id); }
    /// Remembers whose fault it was that this did not get there.
    pub fn fault(&mut self, id: &str, status: u32) { if status >= 500 { self.broke.insert(id.into()); } else { self.broke.remove(id); } }
    pub fn broke(&self, id: &str) -> bool { self.broke.contains(id) }
    #[cfg(test)] pub fn held_there(&self, to: To) -> Vec<&str> { self.held.iter().filter(|h| h.0 == to).map(|h| h.1.as_str()).collect() }
    /// Which crews are yours is being asked already.
    pub fn waits_for_crews(&self) -> bool { self.waiting.values().any(|w| matches!(w, Want::Crew(crewnet::Letter::Mine))) }
    pub fn wrong(&self) -> Option<&'static str> { self.wrong }
    pub fn busy(&self) -> bool { self.busy }
    /// Nothing has come from the server yet. And: it could not be reached, and is asked again in a moment.
    pub fn coming(&self) -> bool { self.on() && !self.ready && self.homed == 0 }
    pub fn stuck(&self) -> bool { self.on() && !self.ready && !self.started }
    pub fn quiet_wrong(&mut self) { self.wrong = None; }
}

pub(super) fn s<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or("") }
pub(super) fn n(v: &Value, k: &str) -> i64 { v[k].as_i64().or_else(|| v[k].as_f64().map(|f| f as i64)).unwrap_or(0) }
pub(super) fn all<'a>(v: &'a Value, k: &str) -> &'a [Value] { v[k].as_array().map_or(&[], |a| a) }
/// Words without the little marks the web version makes them blink with: "[sparkle]hi[/sparkle]".
pub(super) fn plain(t: &str) -> String {
    let mut out = String::new(); let mut rest = t;
    while let Some(a) = rest.find('[') {
        out.push_str(&rest[..a]); let tail = &rest[a + 1..];
        match tail.find(']') { Some(b) if b <= 24 && { let w = tail[..b].trim_start_matches('/'); let w = w.split(['=', ' ']).next().unwrap_or(""); !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase()) } && (tail.starts_with('/') || tail[b..].contains("[/")) => rest = &tail[b + 1..], _ => { out.push('['); rest = tail; } }
    }
    out.push_str(rest); out.trim().into()
}
/// Less than this from side to side is little (app/hang.rs), and said.
const FEW: i64 = 240;
/// A picture of the server's no larger than it is shown, and how it is shaped when that is known. One that is flat is asked for wider, or there would be nothing left of its height.
pub(super) fn media(url: &str, w: u32, shape: Option<(i64, i64)>) -> String {
    let w = shape.filter(|(a, b)| *b > 0 && a / b >= 2 && w >= 640).map_or(w, |_| 2048);
    if url.is_empty() { return String::new(); } if url.starts_with("/face/") { return if url.contains('?') { url.into() } else { format!("{url}?w={}", if w <= 160 { 160 } else if w <= 320 { 320 } else { 480 }) }; } let low = url.to_ascii_lowercase(); let sized = low.starts_with("/media/") && !url.contains('?');
    let q = if !sized { String::new() } else if low.ends_with(".gif") { format!("?w={w}&still=1") } else if [".png", ".jpg", ".jpeg", ".webp"].iter().any(|e| low.ends_with(e)) { format!("?w={w}") } else { String::new() };
    let r = shape.filter(|(a, b)| *a > 0 && *b > 0).map_or(String::new(), |(a, b)| format!("#{:.4}", a as f32 / b as f32) + &if a.min(b) < FEW { format!("x{a}x{b}") } else { String::new() }); format!("{url}{q}{r}")
}
/// What the server calls a picture that hangs already: its address, without how large it is wanted here.
fn address(key: &str) -> &str { super::clip::place(key).split('?').next().unwrap_or(key) }
pub(super) fn upload(u: &Value, w: u32) -> String {
    let still = media(s(u, "url"), w, Some((n(u, "width"), n(u, "height")))); let v = &u["video"]; let film = s(v, "url"); if !still.contains('#') { return still; }
    if !film.is_empty() { return super::clip::moving(&still, v["seconds"].as_f64().unwrap_or(0.0) as f32, film); }
    // a GIF is its own film: what is shown until it moves is its first picture
    if s(u, "contentType") == "image/gif" { super::clip::moving(&still, u["seconds"].as_f64().unwrap_or(0.0) as f32, s(u, "url")) } else { still }
}
pub(super) fn encode(t: &str) -> String { t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
/// A name of the server's without its dashes, which is how a look says whose page it is.
pub(super) fn bare(id: &str) -> String { id.replace('-', "") }
/// What the server says. A browser may have cut somebody's emoji in two and sent on the half ("\\ud83d" by itself), which is no letter:
/// that half is left out, so that one name does not take everybody's first screen with it.
pub(super) fn read(t: &str) -> Option<Value> {
    if let Ok(v) = serde_json::from_str(t) { return Some(v); }
    let code = |at: usize| t.get(at..at + 6).and_then(|e| e.strip_prefix("\\u")).and_then(|h| u16::from_str_radix(h, 16).ok()); let (mut out, mut at) = (String::with_capacity(t.len()), 0);
    while let Some(k) = t[at..].find('\\') {
        out.push_str(&t[at..at + k]); at += k;
        let n = match code(at) { Some(0xd800..=0xdbff) if matches!(code(at + 6), Some(0xdc00..=0xdfff)) => 12, Some(0xd800..=0xdfff) => { at += 6; continue; } Some(_) => 6, None => 1 + t[at + 1..].chars().next().map_or(0, char::len_utf8) };
        out.push_str(&t[at..at + n]); at += n;
    }
    out.push_str(&t[at..]); serde_json::from_str(&out).ok()
}
/// The server's own names are long and have four dashes; ours begin with `m`.
pub(super) fn theirs(id: &str) -> bool { id.len() >= 32 && !id.starts_with('m') }
pub(super) fn whole(id: &str) -> &str { id.split('#').next().unwrap_or(id) }

impl App {
    // ---- what the shell hands in
    /// The answer to `Ask::Call` or `Ask::Upload` number `id`. `status` 0: there was none.
    pub fn answer(&mut self, id: u32, status: u32, body: &str) {
        let Some(want) = self.net.waiting.remove(&id) else { return }; let v = read(body);
        // a network that wants to be signed in to first answers for the server, with a page of its own: nothing got there
        let status = if status < 500 && (v.is_none() && !body.trim().is_empty() || (200..300).contains(&status) && want.unnamed(v.as_ref())) { 0 } else { status }; let v = v.unwrap_or(Value::Null); self.net.answers = status != 0; let sent = self.net.out.remove(&id);
        // a word that hurts may be there to tell of it: whoever wrote it is asked once, and nothing is taken back before they say
        if status == 400 && v["error"]["anyway"] == true && self.net.again.is_none() && let Some(sent) = sent { self.net.again = Some(Again { want, sent, said: v }); return self.act(Act::Desk(account::Do::Open(ANYWAY))); }
        self.answered(want, status, &v); self.tidy();
        // trying again does not help a file nobody can read
        if status == 415 { self.tell("เปิดไฟล์นี้ไม่ได้ ลองรูปอื่น"); }
    }
    /// It goes once more, as it was.
    pub(super) fn net_anyway(&mut self, mut k: Again) { k.sent.body["anyway"] = json!(true); self.call(k.want, &k.sent.method, &k.sent.path, Some(k.sent.body)); }
    fn answered(&mut self, want: Want, status: u32, v: &Value) {
        let ok = (200..300).contains(&status);
        if status == 401 && s(&v["error"], "code") != "invalid_credentials" && self.net.on() && !matches!(want, Want::Login) { return self.ended(); } self.held(status, &v);
        match want {
            // too many wrong passwords from this address: first it is asked whether this is a person, and then the same is sent again
            Want::Login if status == 400 && s(&v["error"], "code") == "human_check" => { (self.net.busy, self.net.asked) = (false, true); self.asks.push(Ask::Human); }
            Want::Login => { self.net.busy = false; self.texts.remove("pass"); if ok { self.move_in(&v["me"]); } else if status != 403 || self.mine.shut != Some(true) { self.net.wrong = Some(match status { 0 => "ต่อเน็ตไม่ได้ ลองอีกครั้ง", 400 | 401 | 403 | 404 => "อีเมล ชื่อผู้ใช้ หรือรหัสผ่านไม่ถูก", 429 => "ลองบ่อยไปหน่อย รอสักครู่แล้วลองใหม่", _ => "เข้าไม่ได้ตอนนี้ ลองอีกครั้ง" }); } }
            Want::Me => if ok { self.open_line(); } else { self.net.started = false; self.net.retry = self.now() + 8_000; },
            Want::Home { first } => { self.net.homing = false; if ok { self.home(&v); if first { self.open_line(); } } else if first && (status == 404 || status >= 500) { self.net.old = status == 404; self.call(Want::Me, "GET", "/api/me", None); } else if first { self.net.started = false; self.net.retry = self.now() + if self.mine.shut == Some(true) { 300_000 } else { 8_000 }; } else { self.net.old |= status == 404; if self.net.ready { self.one_by_one(); } } }
            Want::Channels => if ok { self.channels(all(&v, "channels")); },
            Want::Talk { to, piece, page } => {
                let led = matches!(piece, Piece::Around(_)); if !led { self.net.reading.remove(&to); } else if !self.awaits_led(to, ok, &piece, &v) { return; }
                if ok { self.take(to, all(&v, if let To::Under(_) = to { "comments" } else { "messages" }), &piece, page); } else if !led { self.gap_waits(); } self.seek_on(to, status, led || matches!((to, &piece), (To::Under(_), Piece::Before(_))));
            }
            Want::Recalled { one, turn, more } => self.recalled(one, turn, more, status, &v),
            Want::Taken(path) => if ok || matches!(status, 400 | 403 | 404 | 410) { self.house.taken.retain(|p| *p != path); if self.house.taken.is_empty() { self.net.owing = None; } self.asks.push(Ask::Save); }
                else { if self.net.owing.is_none() { self.tell("ยังลบไม่ได้ จะลบให้เองเมื่อต่อเน็ตได้"); } self.net.owing = Some(self.now() + 30_000); },
            Want::Chat(to) => { self.net.sending.remove(&to); if ok { let id = s(&v["channel"], "id").to_string(); let to = match to { To::One(i) => { self.house.rooms[i].chat = Some(id); to } To::Many(g) => To::Many(self.same_group(g, id)), To::Under(_) => to }; if self.net.dyeing.contains(&to) { self.send_look(to); } self.pump(to); } else if status == 410 && let To::Many(g) = to { self.net.held.retain(|h| h.0 != to); self.net.dyeing.remove(&to); self.gone(g); self.web.rev += 1; } else { self.no_chat(to, status, v); if self.net.dyeing.contains(&to) { self.undye(to); } } }
            Want::Sheet { to, id, film } => if ok { let up = s(&v["upload"], "id").to_string(); let still = self.house.talk(to).iter().find(|m| m.id == id).and_then(|m| m.photo.clone()).filter(|p| film.is_none() && clip::own_film(p).is_some()); match still { Some(p) => self.put_up(Want::Sheet { to, id, film: Some(up) }, "attachment", &p), None => self.send(to, &id, Some((up, film))) } } else { self.net.sending.remove(&to); self.failed(to, &id, status, v); self.pump(to); },
            Want::Said { to, id } => { self.net.sending.remove(&to); if ok { self.settled(to, &id, &v[if let To::Under(_) = to { "comment" } else { "message" }]); } else { self.failed(to, &id, status, v); } self.pump(to); }
            Want::Bond { i, was } => if !ok { self.house.rooms[i].bond = was; self.web.rev += 1; self.tell(desk::refusal(v).unwrap_or("ทำไม่สำเร็จ ลองอีกครั้ง")); } else if self.house.rooms[i].bond == Bond::Friend { self.people_of(vec![i]); self.stories_again(); },
            Want::Found => if ok { let mut who = vec![]; for r in all(&v, "results") { let i = self.meet(&r["user"]); if i != 0 { self.house.rooms[i].bond = bond(s(r, "relationship")); who.push(i); } } self.people_of(who); },
            Want::Maybe => if ok { self.maybe(all(&v, "suggestions")); },
            Want::People => if ok { for p in all(&v, "profiles") { self.dress_up(p); } self.asks.push(Ask::Save); },
            Want::News { older } => self.news_came(older, ok, v), Want::One(id) => self.one_came(&id, ok, v),
            Want::Stories => if ok { self.stories(all(&v, "feed"), true); }, Want::Theirs(i) => if ok { self.stories(&[json!({ "at": i, "stories": v["stories"] })], false); },
            Want::Feed { older } => { self.net.older = false; if ok { let p = all(&v, "posts"); if older && p.is_empty() { self.net.end = true; } self.posts(p, !older); } else if status == 404 { self.net.plain = true; self.posts_one_by_one(); } }
            Want::Posts => if ok { self.posts(all(&v, "posts"), false); self.grant(); },
            Want::Gifs(n) => self.gifs_came(n, status, v), Want::Mended { to, was } => self.mended_there(to, *was, status, v), Want::Kept(l) => self.kept_answer(l, status, &v), Want::Show(l) => self.show_answer(l, status, v), Want::Browse(l) => self.web_answer(l, status, v), Want::Crew(l) => self.crew_answer(l, status, v), Want::Lead(code) => self.lead_is(code, status, v), Want::Names { talk, q } => self.names_are(talk, q, status, v),
            // (what was taken away while it was on its way is taken away there too)
            Want::StoryUp { id, key, mut got } => if ok { let up = s(&v["upload"], "id").to_string(); if !key.starts_with("scene/") { self.quill.up.insert(key, up.clone()); } got.push(up); self.story_out(id, got); } else { self.not_taken(&id, status, v); },
            Want::Story(id) => if s(&v["error"], "code") == "invalid_upload" && self.quill.anew.insert(id.clone()) && let Some(k) = self.house.stories.iter().find(|k| k.id == id).cloned() { self.forget_tale(&id); self.net_story(&k); } else if ok { self.forget_tale(&id); let new = s(&v["story"], "id").to_string(); match self.house.stories.iter().position(|k| k.id == id) { Some(k) => { if self.house.stories.iter().any(|x| x.id == new) { self.house.stories.remove(k); } else { self.house.stories[k].id = new; } } None => self.call(Want::Quiet, "DELETE", &format!("/api/stories/{new}"), None) } self.asks.push(Ask::Save); } else { self.not_taken(&id, status, v); },
            Want::PostUp { id, key, left, mut got, mut stills, film } => if ok { let new = s(&v["upload"], "id").to_string(); self.quill.up.insert(key, new.clone()); if let Some(o) = stills.last_mut().filter(|o| o.1.is_empty()) { o.1 = new; } else { if film { stills.push((new.clone(), String::new())); } got.push(new); } self.post_out(id, left, got, stills); } else { self.not_taken(&id, status, v); },
            Want::Post(id) => if ok { let new = s(&v["post"], "id").to_string(); match self.house.posts.iter().position(|p| p.id == id) { Some(k) => self.it_is_out(k, &v["post"]), None => self.call(Want::Quiet, "DELETE", &format!("/api/posts/{new}"), None) } self.asks.push(Ask::Save); } else if s(&v["error"], "code") == "invalid_upload" && self.quill.anew.insert(id.clone()) && let Some(p) = self.house.posts.iter().find(|p| p.id == id).cloned() { /* what went up the last time is not there any more */ self.forget_ups(&p); self.net_post(&p); } else { self.not_taken(&id, status, v); },
            Want::Changed(id) => if ok { let Some(k) = self.house.posts.iter().position(|p| p.id == id) else { return }; self.same_pictures(k, &v["post"]); let p = self.house.posts[k].clone(); if self.quill.more.remove(&id) { return self.net_post(&p); } self.quill.was.remove(&id); if v["post"].is_object() { self.post_in(&v["post"]); } self.asks.push(Ask::Save); } else if s(&v["error"], "code") == "invalid_upload" && self.quill.anew.insert(id.clone()) && let Some(p) = self.house.posts.iter().find(|p| p.id == id).cloned() { self.forget_ups(&p); self.net_post(&p); } else { self.not_taken(&id, status, v); },
            Want::Page(sent) => self.page_answer(sent, status, v), Want::Sides(sent) => self.sides_answer(sent, status, v), Want::Number(l) => self.number_answer(l, status, v), Want::Faced => self.faced(status, v),
            Want::Tunes(q) => self.tunes_found(&q, ok, &v), Want::Tune(url) => if ok { self.tune_named(&url, &v); },
            Want::Card(s) => self.card_answer(s, status, v),
            Want::Book(i) => if ok { let there = self.named(all(&v, "entries")); let mut book: Vec<Note> = all(&v, "entries").iter().map(|k| { let w = self.meet(&k["author"]); Note { id: s(k, "id").into(), by: self.house.rooms[w].id.clone(), text: words::plain(s(k, "content")), raw: words::kept(s(k, "content")), when: n(k, "createdAt"), ago: 0 } }).collect(); let r = &mut self.house.rooms[i];
                // what you wrote while this was on its way is not in it yet
                book.splice(0..0, r.book.iter().filter(|n| !theirs(&n.id) && !there.contains(&n.id)).cloned().collect::<Vec<_>>()); if r.book.iter().map(|n| &n.id).ne(book.iter().map(|n| &n.id)) { r.book = book; self.stale[i] = true; self.web.rev += 1; } },
            Want::Sign { i, id } => { let at = self.house.rooms[i].book.iter().position(|n| n.id == id); let b = &mut self.house.rooms[i].book;
                // a vote is one tap: it is not kept to be sent again
                if ok { let new = s(&v["entry"], "id").to_string(); match at { Some(k) if b.iter().any(|n| n.id == new) => { b.remove(k); } Some(k) => b[k].id = new, None => self.net_unsign(&new) } } else if let Some(k) = at { if b[k].text.starts_with(play::VOTE) { b.remove(k); self.tell(desk::refusal(v).unwrap_or("ส่งไม่ได้ ลองอีกครั้ง")); } else { self.not_taken(&id, status, v); } } self.stale[i] = true; self.web.rev += 1; self.asks.push(Ask::Save); },
            Want::Wall { to, look } => { let up = s(&v["upload"], "url").to_string(); if !ok || up.is_empty() { self.undye(to); } else { let now = self.look(to).clone(); if now == look && let Some(o) = super::own::own(&now) { *self.look(to) = now.replace(&o.pic, &up); self.quill.twin.insert(super::own::shown(&up), o.pic); } self.send_look(to); } },
            Want::Look { to, look } => if !ok { self.undye(to); } else { let more = *self.look(to) != look; self.net.looks.insert(to, Some(look)); if more { self.send_look(to); } else { self.net.dyeing.remove(&to); } },
            Want::Like { id, liked } => if !ok && self.house.posts.iter().any(|p| p.id == id && p.liked == liked) { if let Some(p) = self.house.posts.iter_mut().find(|p| p.id == id) { p.liked = !liked; p.likes = if liked { p.likes.saturating_sub(1) } else { p.likes + 1 }; } self.heart(&id, !liked); self.asks.push(Ask::Save); self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); },
            Want::Desk(l) => self.desk_answer(l, status, &v),
            Want::Quiet => {}
        }
    }
    /// The line to the server opened, or closed by itself.
    pub fn socket(&mut self, on: bool) {
        if !self.net.on() { return; } let now = self.now(); let shut = !on && !self.net.line && self.net.started; self.net.line = on; if on { self.net.down = 0; for m in self.misses.values_mut().filter(|m| m.1 != i64::MAX) { *m = (0, now); } } else if self.net.down == 0 { self.net.down = now; } self.net.ready = false; self.net.last = now; self.net.ping = now + 30_000; self.net.visiting.clear();
        // it did not even open. The line cannot say why, an ordinary question can: the login may be over
        if shut && !self.net.waiting.values().any(|w| matches!(w, Want::Desk(account::Letter::Again))) { self.call(Want::Desk(account::Letter::Again), "GET", "/api/me", None); }
        // (whoever listens with others is not to be alone with it for longer than need be)
        if !on { self.net.tries += 1; self.net.retry = now + if self.at_any() { 700 * i64::from(self.net.tries.min(3)) } else { 1_000i64 << self.net.tries.min(5) }; if self.net.tries > 1 { for r in &mut self.house.rooms { r.here = false; } self.web.rev += 1; } }
    }
    /// Something the server said without being asked.
    pub fn heard(&mut self, text: &str) {
        if !self.net.on() { return; } self.net.last = self.now(); let Some(f) = read(text) else { return }; let d = &f["d"];
        match s(&f, "t") {
            "READY" => { self.ready(d); self.net.stumbled.clear(); self.out_again(); self.take_all_back(); self.card_later(); self.show_again(); self.look_in(); }
            // the login is over, or the account was closed: the next answer says which
            "ENDED" => self.call(Want::Desk(account::Letter::Again), "GET", "/api/me", None),
            "MESSAGE_CREATE" => { let Some(to) = self.where_is(s(d, "channelId")) else { if !d["by"].is_null() { return self.net_crews(); } return self.call(Want::Channels, "GET", "/api/channels", None) }; let (id, nonce) = (s(d, "id").to_string(), s(d, "nonce").to_string());
                if self.house.talk(to).iter().any(|m| whole(&m.id) == id) { return; } if !nonce.is_empty() && self.house.talk(to).iter().any(|m| m.id == nonce) { return self.settled(to, &nonce, d); }
                // the app said so itself when you chose; the server's line stays
                if s(&d["embed"], "type") == "look_change" && s(d, "authorId") == self.net.me { self.unnote(to); }
                let nudge = s(&d["embed"], "type") == "nudge"; if nudge && self.nudge_came(to, d) { return; }
                let came = s(&d["embed"], "type") == "came"; for m in self.words(d) { self.hear(to, m); } self.latest(to, n(d, "createdAt")); if came && s(d, "authorId") != self.net.me { self.it_happened(to, n(d, "createdAt")); } if nudge && s(d, "authorId") != self.net.me { self.nudged(to, n(d, "createdAt")); }
                // whoever answers has read what came before, on whichever machine
                if s(d, "authorId") == self.net.me { self.read_to(to, &id); self.recount(to, false); } }
            "MESSAGE_UPDATE" => if let Some(to) = self.where_is(s(d, "channelId")) { let new = self.words(d); for m in new { if let Some(o) = self.house.talk_mut(to).iter_mut().find(|o| o.id == m.id) { let born = o.born; *o = Msg { born, ..m }; } } self.redraw(to); },
            "MESSAGE_DELETE" => if let Some(to) = self.where_is(s(d, "channelId")) { self.took_away(to, s(d, "id")); },
            // the same under a post (docs/api.md §18). What I said myself comes back to me by the name it went out with
            "COMMENT_CREATE" => if let Some(to) = self.below_is(s(d, "postId")) { let (id, nonce) = (s(d, "id"), s(d, "nonce").to_string()); if self.house.talk(to).iter().any(|m| m.id == id) { return; } if !nonce.is_empty() && self.house.talk(to).iter().any(|m| m.id == nonce) { return self.settled(to, &nonce, d); } for m in self.words(d) { self.hear(to, m); } self.tidy(); },
            "COMMENT_DELETE" => if let Some(to) = self.below_is(s(d, "postId")) { self.took_away(to, s(d, "id")); },
            "COMMENT_REACT" => if let Some(to) = self.below_is(s(d, "postId")) { let (id, e, many, me) = (s(d, "id"), s(d, "emoji"), n(d, "n").max(0) as u32, d["me"].as_bool()); if let Some(m) = self.house.talk_mut(to).iter_mut().find(|m| m.id == id) { let at = m.marks.iter().position(|k| k.e == e); let me = me.unwrap_or(at.is_some_and(|k| m.marks[k].me)); match at { Some(k) if many == 0 => { m.marks.remove(k); } Some(k) => (m.marks[k].n, m.marks[k].me) = (many, me), None if many > 0 => m.marks.push(Mark { e: e.into(), n: many, me }), _ => {} } } self.redraw(to); },
            t @ ("REACTION_ADD" | "REACTION_REMOVE") => if let Some(to) = self.where_is(s(d, "channelId")) { let (id, e, me, put) = (s(d, "messageId"), s(d, "emoji"), s(d, "userId") == self.net.me, t == "REACTION_ADD");
                if let Some(m) = self.house.talk_mut(to).iter_mut().find(|m| m.id == id) { marked(m, e, me, put); } self.redraw(to); },
            "BURST" => if s(d, "userId") != self.net.me && let Some(to) = self.where_is(s(d, "channelId")) { let who = self.house.find(s(d, "userId")); self.burst_heard(to, who, rise::real(s(d, "photo")).unwrap_or(s(d, "emoji")), n(d, "n").max(1) as u32); },
            "TYPING_START" => { let who = s(d, "userId"); if who != self.net.me && let (Some(to), Some(i)) = (self.where_is(s(d, "channelId")), self.house.find(who)) { let name = self.name(i); self.writing.insert(to, (name, self.time + 8.0)); } }
            "PRESENCE_UPDATE" => if let Some(i) = self.house.find(s(d, "userId")) { let here = !matches!(s(d, "status"), "" | "offline"); let busy = s(d, "status") == "dnd"; if (self.house.rooms[i].here, self.house.rooms[i].busy) != (here, busy) { (self.house.rooms[i].here, self.house.rooms[i].busy) = (here, busy); self.web.rev += 1; } },
            t if t == "CREW" || t.starts_with("CREW_") => self.crew_heard(t, d),
            "CHANNEL_CREATE" | "CHANNEL_UPDATE" => self.channels(std::slice::from_ref(d)),
            "CHANNEL_DELETE" if d["aside"] == true => if let Some(to) = self.where_is(s(d, "id")) { self.unlist(to); },
            "CHANNEL_DELETE" => if let Some(to) = self.where_is(s(d, "id")) { if self.house.talk(to).iter().any(|m| !m.me && !m.note && theirs(&m.id)) { self.net.ended.insert(s(d, "id").into()); self.writing.remove(&to); self.web.rev += 1; } else { self.put_away(to); } },
            "CHANNEL_ACK" => if let Some(to) = self.where_is(s(d, "channelId")) { self.read_to(to, s(d, "messageId")); self.recount(to, false); },
            "RELATIONSHIP_ADD" => { let i = self.meet(&d["user"]); if i != 0 { let b = bond(s(d, "type")); let was = std::mem::replace(&mut self.house.rooms[i].bond, b); self.tie(i, d); self.web.rev += 1; if b == Bond::Blocked { self.shun(i); } if b != was { if b == Bond::Asks && !self.house.rooms[i].asks_far { let who = self.name(i); let text = self.tr("อยากเป็นเพื่อนกับคุณ").to_string(); self.asks.push(Ask::Ring { who, text, path: "/friends".into() }); } self.people_of(vec![i]); if b == Bond::Friend { self.stories_again(); if was == Bond::Asked { self.toast = Some((To::One(i), self.time)); let (who, text) = (self.name(i), self.tr("เป็นเพื่อนกับคุณแล้ว").to_string()); let path = format!("/@{}", self.house.rooms[i].handle); self.asks.push(Ask::Ring { who, text, path }); } } } } }
            "NOTE" => self.news(d), "RESTS" => self.rests_are(&d["rests"]), "NOTES_SEEN" => self.news_seen(d),
            "GROUP_ASK" => self.asked_back(std::slice::from_ref(d), true), "GROUP_ASK_END" => { let c = s(d, "channelId"); self.net.back.retain(|b| b.id != c); self.web.rev += 1; }
            "VISIT" => { let id = s(d, "userId").to_string(); let had = self.net.callers.len(); self.net.callers.retain(|v| *v != id); if d["on"] == true { self.net.callers.push(id); } if had != self.net.callers.len() { self.web.rev += 1; } },
            "RELATIONSHIP_REMOVE" => if let Some(i) = self.house.find(s(d, "userId")) { self.house.rooms[i].bond = Bond::None; self.house.rooms[i].why.clear(); self.web.rev += 1; },
            // (of yourself it says which of your pages is worn, app/sides.rs: that is put on first, and then this is about it)
            "SIDES" => self.sides_moved(d["rev"].as_i64()),
            "USER_UPDATE" if s(d, "id") == self.net.me && let (Some(side), Some(rev)) = (d["side"].as_str(), d["page"].as_i64()) => { let on = side == self.side_on(); if on { if !self.house.sides.owed { self.meet(d); } self.page_moved(rev); } else { self.is_worn(side, rev); } }
            "USER_UPDATE" => { let i = self.meet(d); if i == 0 && let Some(rev) = d["page"].as_i64() { self.page_moved(rev); } else { self.is_another(i); } }
            "STORY_CREATE" => if s(d, "userId") != self.net.me { self.stories_again(); }, "STORY_DELETE" => { let id = s(d, "storyId"); if self.over.is_none() { self.house.stories.retain(|k| k.id != id); } }
            // it is said where they talk, without a sound: only whoever is called hears it ring
            "CALL_UPDATE" => self.call_is(d),
            "PORTAL_UPDATE" => self.web_seen(s(d, "channelId"), &d["portal"]),
            "WATCH_UPDATE" => { self.show_way(d); self.show_is(s(d, "channelId"), &d["state"]); } "WATCH_DID" => self.show_did(d),
            "CALL_END" => self.call_over(s(d, "channelId")),
            "CALL_RING" => self.it_rings(d),
            _ => {}
        }
    }
    /// Everything there is, for keeping: the house, and the one of whoever is signed in inside it.
    pub fn saved(&self) -> String {
        let mut h = self.house.clone(); h.half = self.halves(); h.trying = self.tried(); if let Some(p) = self.others_see() { h.rooms[0].era = Some(p.clone()); } let Some(old) = &self.net.aside else { return serde_json::to_string(&h).unwrap_or_default() }; let now = self.now(); for (to, g) in &self.net.gaps { gaps::after_last(h.talk_mut(*to), g); }
        for r in &mut h.rooms { r.talk.retain(|m| m.state != State::Gone); let k = r.talk.len().saturating_sub(60); r.talk.drain(..k); r.here = false; } for p in &mut h.posts { p.notes.retain(|m| m.state != State::Gone); } for g in &mut h.groups { g.talk.retain(|m| m.state != State::Gone); let k = g.talk.len().saturating_sub(60); g.talk.drain(..k); }
        h.groups.retain(|g| !g.out && !self.net.ended.contains(&g.id)); for r in &mut h.rooms { if r.chat.as_ref().is_some_and(|c| self.net.ended.contains(c)) { r.talk.clear(); r.chat = None; } } h.stories.retain(|k| now - k.when < 86_400_000); h.posts.sort_by_key(|p| (theirs(&p.id), -p.when)); h.posts.truncate(60);
        let used: HashSet<String> = h.groups.iter().flat_map(|g| g.who.iter().cloned().chain(g.talk.iter().map(|m| m.by.clone()))).chain(h.posts.iter().flat_map(|p| std::iter::once(p.by.clone()).chain(p.notes.iter().map(|n| n.by.clone())))).chain(h.stories.iter().map(|k| k.by.clone())).chain(h.crews.iter().filter(|c| c.me.is_some() && !c.out).flat_map(|c| std::iter::once(c.id.clone()).chain(c.faces.iter().cloned()).chain(c.talks.iter().flat_map(|t| t.here.iter().cloned())))).chain(h.posts.iter().map(|p| p.crew.clone())).collect(); h.crews.retain(|c| c.me.is_some() && !c.out); let kept: HashSet<String> = h.crews.iter().map(|c| c.id.clone()).collect(); h.groups.retain(|g| g.crew.is_empty() || kept.contains(&g.crew));
        let mut first = true; h.rooms.retain(|r| std::mem::take(&mut first) || r.bond != Bond::None || !r.talk.is_empty() || used.contains(&r.id));
        h.owed = self.owed(); let mut out = (**old).clone(); out.account = Some(Box::new(h)); serde_json::to_string(&out).unwrap_or_default()
    }

    // ---- small things
    pub(super) fn call(&mut self, want: Want, method: &str, path: &str, body: Option<Value>) { let id = self.numbered(want); if let Some(b) = &body && method != "GET" && !path.starts_with("/api/auth") && path != "/api/me" { self.net.out.insert(id, Sent { method: method.into(), path: path.into(), body: b.clone() }); } self.asks.push(Ask::Call { id, method: method.into(), path: path.into(), body: body.map(|b| b.to_string()) }); }
    /// A number of its own for something the shell does.
    pub(super) fn numbered(&mut self, want: Want) -> u32 { self.net.count += 1; let id = self.net.count; self.net.waiting.insert(id, want); id }
    pub(super) fn put_up(&mut self, want: Want, kind: &str, key: &str) { self.put_piece(want, kind, key, None); }
    /// …or a piece of it.
    pub(super) fn put_piece(&mut self, want: Want, kind: &str, key: &str, cut: Option<[f32; 4]>) { let id = self.numbered(want); self.asks.push(Ask::Upload { id, kind: kind.into(), key: super::clip::place(key).into(), name: None, cut }); }
    fn put_up_paper(&mut self, want: Want, p: Paper) { let id = self.numbered(want); self.asks.push(Ask::Upload { id, kind: "attachment".into(), key: p.at, name: Some(p.name), cut: None }); }
    /// Over the open line when the server takes it there, else as a request of its own.
    pub(super) fn op(&mut self, op: &str, d: Value) -> bool { if !self.net.ready || !self.net.ops.iter().any(|o| o == op) { return false; } self.asks.push(Ask::Tell { text: json!({ "op": op, "d": d }).to_string() }); true }
    /// One line at the foot of the window, for a moment.
    pub(super) fn tell(&mut self, t: &'static str) { let t = self.tr(t).to_string(); self.notice = Some((t, self.time)); }
    pub(super) fn redraw(&mut self, to: To) { self.web.rev += 1; if let To::One(i) = to { self.stale[i] = true; } self.asks.push(Ask::Save); }
    pub(super) fn where_is(&self, chat: &str) -> Option<To> { if chat.is_empty() { return None; } self.house.rooms.iter().position(|r| r.chat.as_deref() == Some(chat)).map(To::One).or_else(|| self.house.groups.iter().position(|g| g.id == chat).map(To::Many)) }
    pub(super) fn way_to(&self, to: To) -> String { if let Some((c, t)) = self.crew_of(to) { return format!("/crew/{}/{}", self.house.rooms.iter().find(|r| r.id == self.house.crews[c].id).map_or("", |r| &r.handle), self.house.crews[c].talks[t].id); } self.chat_of(to).map_or("/chat".into(), |c| format!("/chat/{c}")) }
    pub(super) fn chat_of(&self, to: To) -> Option<String> { match to { To::One(i) => self.house.rooms[i].chat.clone(), To::Many(g) => Some(self.house.groups[g].id.clone()).filter(|c| theirs(c)), To::Under(_) => None } }
    /// Where what is said there is kept: what is said in a conversation, and what is said under a post, are asked for and sent in the same way. None: the server does not have the place yet.
    pub(super) fn line_to(&self, to: To) -> Option<String> { if let To::Under(n) = to { return self.house.known.get(n).filter(|id| theirs(id)).map(|id| format!("/api/posts/{id}/comments")); } self.chat_of(to).map(|c| format!("/api/channels/{c}/messages")) }
    /// What is said under a post the server speaks of, when that post is here.
    fn below_is(&mut self, post: &str) -> Option<To> { self.house.posts.iter().any(|p| p.id == post).then(|| self.under_post(post)) }
    /// A post of yours is out, and the server calls it `is`. (Its list may have brought it here before the answer did.)
    fn post_is(&mut self, was: &str, is: &str) {
        let Some(k) = self.house.posts.iter().position(|p| p.id == was) else { return }; self.house.renamed(was, is); for o in [self.over.as_mut(), self.mine.from.as_deref_mut()].into_iter().flatten() { if let super::over::Over::Post(o) = o && o == was { *o = is.into(); } } let Some(o) = self.house.posts.iter().position(|p| p.id == is) else { self.house.posts[k].id = is.into(); return };
        let notes = std::mem::take(&mut self.house.posts[k].notes); let p = &mut self.house.posts[o]; p.said += notes.len() as u32; p.notes.extend(notes); self.house.posts.remove(k);
    }
    /// Somebody took back what they said. Whoever saw it can still tell us about it.
    fn took_away(&mut self, to: To, id: &str) {
        let mut kept = false; let mut n = 0; let on = self.net.on(); self.house.talk_mut(to).retain_mut(|m| { if whole(&m.id) != id || m.state == State::Gone { return true; } n += 1; if m.me || m.note || kept || !on { return false; } kept = true; *m = Msg { id: id.into(), when: m.when, by: std::mem::take(&mut m.by), note: true, state: State::Gone, ..Msg::default() }; true });
        if let Some(k) = self.house.under(to) { let p = &mut self.house.posts[k]; p.said = p.said.saturating_sub(n); } self.unquote(to, id); self.redraw(to);
    }
    pub(super) fn latest(&mut self, to: To, when: i64) { let l = match to { To::One(i) => &mut self.house.rooms[i].last, To::Many(g) => &mut self.house.groups[g].last, To::Under(_) => return }; *l = (*l).max(when); }
    /// Another picture of somebody, everywhere it is seen: also on a page made for whoever chose nothing (`page_from`), which has it as one of its things.
    pub(super) fn wears(&mut self, i: usize, face: &str) {
        let bare = |k: &str| k.split(['?', '#']).next().unwrap_or("").to_string(); let r = &mut self.house.rooms[i]; if r.face == face { return; }
        let was = bare(&std::mem::replace(&mut r.face, face.into())); if !was.is_empty() && !face.is_empty() { for t in &mut r.page.things { if let What::Photo { key, .. } | What::Song { key, .. } = &mut t.what && bare(key) == was { *key = media(&bare(face), 640, None); } } }
        self.stale[i] = true; self.web.rev += 1;
    }
    /// Somebody the server speaks of: found, or let in.
    pub(super) fn meet(&mut self, u: &Value) -> usize {
        let id = s(u, "id"); let i = self.house.find(id).unwrap_or_else(|| { self.house.rooms.push(Room { id: id.into(), bond: Bond::None, ..Room::default() }); self.stale.push(true); self.house.rooms.len() - 1 }); if let Some((c, last)) = self.net.unlisted.remove(id) { self.unlisted_is(i, c, last); }
        let r = &mut self.house.rooms[i]; let (name, face) = (s(u, "displayName"), media(s(u, "avatarUrl"), 320, None)); let name = if name.is_empty() { s(u, "username") } else { name };
        if !name.is_empty() && r.name != name { r.name = name.into(); self.stale[i] = true; self.web.rev += 1; /* (a page nobody named says their name) */ } if !s(u, "username").is_empty() { r.handle = s(u, "username").into(); } if !s(u, "username").is_empty() { self.wears(i, &face); } i
    }

    // ---- in and out
    pub(super) fn net_sign_in(&mut self) { self.sign_in_as(None); }
    fn sign_in_as(&mut self, human: Option<String>) {
        let (login, pass) = (self.text("login").trim().to_string(), self.text("pass")); if self.net.busy { return; } if login.is_empty() || pass.is_empty() { self.net.wrong = Some("ใส่อีเมลหรือชื่อผู้ใช้ กับรหัสผ่านก่อน"); return; }
        self.net.wrong = None; self.net.busy = true; self.asks.push(Ask::Blur); let mut b = json!({ "login": login, "password": pass }); if let Some(h) = human { b["human"] = json!(h); } self.call(Want::Login, "POST", "/api/auth/login", Some(b));
    }
    /// The answer to whether a person is signing in. True when that was what was asked.
    pub(super) fn signs_in(&mut self, token: &str) -> bool { if !std::mem::take(&mut self.net.asked) { return false; } if token.is_empty() { self.net.wrong = Some("ตรวจไม่ผ่าน ลองอีกครั้ง"); } else { self.sign_in_as(Some(token.into())); } true }
    pub(super) fn net_sign_out(&mut self) { if self.net.on() { self.call(Want::Quiet, "POST", "/api/auth/logout", None); self.leave(); } }
    #[cfg(test)] pub(super) fn go_home_again(&mut self) { self.go_home(true); }
    #[cfg(test)] pub(super) fn move_in_as(&mut self, id: &str) { self.move_in(&json!({ "id": id, "username": "me", "displayName": "Me" })); }
    #[cfg(test)] pub(super) fn heard_profile(&mut self, p: Value) { if self.of_the_worn(&p["side"]) { self.era_of(0, &p); } }
    #[cfg(test)] pub(super) fn heard_of(&mut self, them: &Value, p: &Value) -> usize { self.dress_up(&json!({ "user": them, "profile": p })); self.meet(them) }
    /// Somebody signed in: their own house, and the sample put away with everything in it.
    pub(super) fn move_in(&mut self, me: &Value) {
        // (from a post back to where it was opened: nothing on it is theirs to press yet)
        while matches!(self.place, Place::Post(_)) { if self.can_back() { self.back(); } else { self.show(Place::Feed); } }
        let stood = if let Place::Page(i) = self.place && i != 0 && theirs(&self.house.rooms[i].id) { Some(self.at()) } else { None }; let came = self.mine.came.take(); let (wish, wrote, made) = (self.mine.wish.take(), std::mem::take(&mut self.mine.wrote), self.mine.made.take()); if let Some((story, _)) = &made { self.house.half.remove(if *story { "story" } else { "post" }); }
        // what the sample's neighbours wrote on your page, and their names, stay with them
        let others = |k: &String| k.starts_with("n-") || k.starts_with("f-") || (k.len() == 2 && k.starts_with('c'));
        let mut mine = Room { id: s(me, "id").into(), ..Room::default() }; let was = &self.house.rooms[0]; (mine.era, mine.page) = (was.era.clone(), was.page.clone()); let before = self.house.wore.get(&mine.id).filter(|e| !e.id.is_empty()).cloned(); let new = before.is_none(); if !new { mine.era = before; }
        // the page everybody starts with is nobody's yet: they have the one others see when they look them up. Its words wait for the first era they pick
        if new && let Some(e) = mine.era.as_mut().filter(|e| e.starter) { e.id.clear(); e.starter = false; } if !new || mine.era.as_ref().is_none_or(|e| e.id.is_empty()) { mine.page = Page::default(); } let brought = mine.era.as_ref().is_some_and(|e| !e.id.is_empty());
        // their name stands where they wrote none (`unwritten`); the sample's face is not theirs, a photo of their own is
        if new && let Some(e) = &mut mine.era { if e.photos.get("me").is_some_and(|p| !p.starts_with("my-")) { e.photos.remove("me"); } e.from.clear(); e.words.retain(|k, _| !others(k)); e.photos.retain(|k, _| !others(k)); }
        let made_before = if new && brought { self.house.sides.clone() } else { Default::default() }; let id = mine.id.clone(); let aside = self.house.aside.remove(&id); self.house.wore.remove(&id); let owed = self.house.left.remove(&id);
        // what they had not sent when their login ran out
        let kept = self.house.kept.remove(&id).map_or(House::default(), |k| *k); let rooms = std::iter::once(mine).chain(kept.rooms.into_iter().skip(1)).collect();
        let trying = self.house.tries.remove(&id).or(kept.trying); let manner = self.house.manner; let own = self.house.owns.remove(&id).unwrap_or_default(); self.house.been = true; let old = std::mem::replace(&mut self.house, House { rooms, groups: kept.groups, posts: kept.posts, stories: kept.stories, half: kept.half, taken: kept.taken, owed, trying, passed: kept.passed, manner, own, sides: aside.unwrap_or(kept.sides), ..House::default() }); self.anew(); self.net.aside = Some(Box::new(old)); self.net_wake(); self.drafts_back(); self.net.started = true; self.net.brought = brought; self.net.me = s(me, "id").into(); self.sides_brought(made_before, |e| { if e.photos.get("me").is_some_and(|p| !p.starts_with("my-")) { e.photos.remove("me"); } e.from.clear(); e.starter = false; e.words.retain(|k, _| !others(k)); e.photos.retain(|k, _| !others(k)); }); self.meet(me); self.texts.clear(); self.go_home(false); self.open_line(); self.asks.push(Ask::Save);
        // whoever came by somebody's link stays with them
        (self.mine.wish, self.mine.wrote, self.mine.made, self.mine.back) = (wish, wrote, made, stood.is_some()); if let Some(p) = stood.or(came) { self.go(&p); }
    }
    pub(super) fn leave(&mut self) { self.call_nobody(); if self.net.aside.is_some() { if self.dress.to > 0.0 { self.hands_off(false); self.notice = None; } self.finish(); } let Some(mut old) = self.net.aside.take() else { return }; let id = self.house.rooms[0].id.clone(); (old.wore.remove(&id), old.left.remove(&id)); old.tries.remove(&id); if let Some(t) = self.house.trying.take() { old.tries.insert(id.clone(), t); }
        // the server has their page. Only what has not reached it yet waits here for them
        // (and what they made their own of the app: hint.rs, keys.rs, member.rs)
        let own = std::mem::take(&mut self.house.own); if own != crate::data::Own::default() { old.owns.insert(id.clone(), own); }
        // (and pages of theirs that were made or changed here, app/sides.rs)
        if self.house.sides.unsent() || self.owed().is_some() && self.several() { old.aside.insert(id.clone(), std::mem::take(&mut self.house.sides)); }
        if let Some(o) = self.owed() && let Some(e) = self.house.rooms[0].era.take() { old.wore.insert(id.clone(), e); old.left.insert(id, o); } let eyes = self.house.manner; self.house = *old; self.house.account = None; self.same_eyes(eyes); let (w, tz) = (self.now(), self.tz); self.house.date(w, tz); self.anew(); self.drafts_back(); self.asks.extend([Ask::Socket { on: false }, Ask::Save, Ask::Forget, Ask::Blur]); }
    /// Another house: nothing of what was being done in the last one goes on.
    fn anew(&mut self) {
        // numbers go on from where they were: an answer to somebody who has left must not be taken for one of yours
        self.net = Net { count: self.net.count, badge: self.net.badge, ..Net::default() }; self.mine = Default::default(); self.around_in = false; self.moods = Default::default(); self.news = Default::default(); self.stale = vec![true; self.house.rooms.len()]; self.web = self.web.fresh(); self.uses.clear(); self.doors.clear(); self.covers.clear(); self.rows.clear(); self.rolls.clear(); self.drafts.clear(); self.laid.clear(); self.re.clear(); self.writing.clear(); self.trail.clear();
        (self.chat, self.pop, self.menu, self.toast, self.over, self.fling, self.press, self.wheel, self.mends, self.live) = (None, None, None, None, None, None, None, None, None, ""); self.pick = Default::default(); (self.place, self.under, self.deck, self.swiped) = (Place::Feed, Place::Feed, vec![0], 0);
        for k in ["link", "linkname", "tune", "tunename"] { self.texts.remove(k); }
        self.go.set(0.0); self.cover.set(1.0); self.lift.set(0.0); self.pops.set(0.0); self.dress.set(0.0); self.house.known.clear(); self.measure_up();
    }
    fn open_line(&mut self) { self.net.retry = self.now() + 20_000; self.asks.push(Ask::Socket { on: true }); }

    /// Asks for all of the first screen.
    fn go_home(&mut self, first: bool) { if !self.net.homing { self.net.homing = true; self.call(Want::Home { first }, "GET", "/api/home", None); } }
    /// The first screen: who you are, who you know, what they wear, and what happened. The line says who is here, and what is new from then on.
    /// `more`: one that came just now, and not all there are.
    fn asked_back(&mut self, list: &[Value], more: bool) {
        if !more { self.net.back.clear(); } for d in list { let id = s(d, "channelId").to_string(); let by = self.meet(&d["by"]); let b = Back { name: plain(s(d, "name")), many: n(d, "members").max(0) as usize, by: self.house.rooms[by].id.clone(), id }; self.net.back.retain(|k| k.id != b.id); self.net.back.insert(if more { 0 } else { self.net.back.len() }, b); } self.web.rev += 1;
    }
    fn home(&mut self, d: &Value) {
        if self.not_theirs(&d["me"]) { return; }
        self.card_later(); let now = self.now(); self.net.homed = now; if !self.net.line && self.net.down == 0 { self.net.down = now; } self.mine.shut = None; self.sides_named(&d["sides"]); self.net.site = s(d, "site").into(); self.net.gifs = d["features"]["gifs"] == true; self.notice(d["notice"].as_bool() == Some(true)); if d["sides"].is_null() || self.of_the_worn(&d["sides"]["now"]) { self.meet(&d["me"]); } self.mine_is(&d["me"]); self.settings_are(&d["settings"]); let who = self.bonds(all(d, "relationships")); self.channels(all(d, "channels")); self.unlisted_are(all(d, "aside")); self.asked_back(all(d, "groupAsks"), false); self.news_are(&d["notes"]); self.net.rests = d["rests"].is_array(); self.rests_are(&d["rests"]); self.crews_are(&d["crews"]);
        for p in all(d, "profiles") { self.dress_up(p); if let Some(i) = self.house.find(s(&p["user"], "id")) { self.net.fetched.insert(i, now); } }
        (self.net.fresh, self.net.end, self.net.older) = (now, false, false); self.stories(all(d, "stories"), true); self.posts(all(d, "posts"), true); self.maybe(all(d, "suggestions"));
        if self.net.ready { self.people_of(who); self.net_visit(0); } self.web.rev += 1; self.asks.push(Ask::Save); self.grant();
        // the conversation somebody came for is among them: no need to wait for the line
        if self.mine.later.as_deref().and_then(|p| p.rsplit('/').next()).is_some_and(|c| self.where_is(c).is_some()) { self.go_on(); }
    }
    /// The same from a server that does not know the first screen, or could not give it just now.
    fn one_by_one(&mut self) {
        let who = (0..self.house.rooms.len()).filter(|i| *i == 0 || matches!(self.house.rooms[*i].bond, Bond::Friend | Bond::Asks | Bond::Asked)).collect();
        self.people_of(who); self.net_fresh(); self.net_visit(0); self.call(Want::Maybe, "GET", "/api/relationships/suggestions", None); self.grant();
    }
    /// How you stand with everybody; whoever is not in the list is nobody to you. Gives back whose pages are worth having.
    fn bonds(&mut self, list: &[Value]) -> Vec<usize> {
        let mut kept: HashSet<usize> = HashSet::from([0]); let mut who = vec![0];
        for r in list { let i = self.meet(&r["user"]); if i == 0 { continue; } self.house.rooms[i].bond = bond(s(r, "type")); self.tie(i, r); kept.insert(i); if matches!(self.house.rooms[i].bond, Bond::Friend | Bond::Asks | Bond::Asked) { who.push(i); } }
        for i in 1..self.house.rooms.len() { if !kept.contains(&i) { self.house.rooms[i].bond = Bond::None; } } who
    }
    /// Does anybody you know know them? Only said when not, and only of who asked.
    fn tie(&mut self, i: usize, r: &Value) { let m = &mut self.house.rooms[i]; (m.asks_far, m.came) = (r["tie"].as_bool() == Some(false), r["via"].as_str() == Some("mine")); }
    /// People you may like.
    fn maybe(&mut self, list: &[Value]) { let mut who = vec![]; for r in list { let i = self.meet(&r["user"]); let m = n(r, "mutuals"); let why = if m > 0 { swipe::WHY[1].replace("{}", &m.to_string()) } else { swipe::WHY[2].to_string() }; if i != 0 { self.house.rooms[i].why = why; who.push(i); } } self.people_of(who); }

    /// Everything at once, when the line opens.
    fn ready(&mut self, d: &Value) {
        if self.not_theirs(&d["me"]) { return; }
        let again = self.net.tries > 0;
        let net = &mut self.net; (net.ready, net.tries, net.me) = (true, 0, s(&d["me"], "id").into()); net.ops = all(d, "ops").iter().filter_map(|o| o.as_str().map(String::from)).collect(); net.reading.clear();
        if self.of_the_worn(&d["profile"]["side"]) { self.meet(&d["me"]); self.lines(0, &d["profile"]); self.era_of(0, &d["profile"]); }
        if self.now() - self.net.homed >= 15_000 { self.net.fetched.clear(); }
        let who = self.bonds(all(d, "relationships")); for r in &mut self.house.rooms[1..] { r.here = false; }
        for p in all(d, "presences") { if let Some(i) = self.house.find(s(p, "userId")) { let r = &mut self.house.rooms[i]; (r.here, r.busy) = (!matches!(s(p, "status"), "" | "offline"), s(p, "status") == "dnd"); } }
        self.net.callers = all(d, "visitors").iter().filter_map(|v| v.as_str().map(String::from)).collect(); let had: HashMap<To, u32> = self.talks().into_iter().map(|t| (t, self.house.unread(t))).collect(); self.channels(all(d, "channels")); self.crews_are(&d["crews"]); self.calls_are(all(d, "calls")); self.web.rev += 1;
        if again { let mut v: Vec<To> = self.talks().into_iter().filter(|t| self.house.unread(*t) > had.get(t).copied().unwrap_or(0) && !self.sees(*t)).collect(); v.sort_by_key(|t| -self.said_last(*t)); self.net.late = v.first().copied(); }
        if self.now() - self.net.homed < 15_000 { self.people_of(who); self.net_visit(0); } else if self.net.old { self.one_by_one(); } else { self.go_home(false); }
        let open: Vec<To> = [self.pop, self.chat].into_iter().flatten().collect(); for to in open { self.net_open(to); } if let Some(to) = self.whom("note") { self.net_under(to); } let waits: Vec<To> = self.net.held.iter().map(|h| h.0).collect(); for to in waits { self.pump(to); } self.asks.push(Ask::Save); self.net_phone(); self.go_on();
    }
    pub(super) fn house_channels(&mut self, c: &Value) { if !c["id"].is_null() { self.channels(std::slice::from_ref(c)); } }
    fn channels(&mut self, list: &[Value]) {
        for c in list {
            let id = s(c, "id").to_string(); self.net.ended.remove(&id); if let Some(on) = c["muted"].as_bool() { self.net.hushed.insert(id.clone(), on); } let mut who: Vec<usize> = all(c, "members").iter().map(|m| self.meet(m)).collect(); who.retain(|i| *i != 0);
            // what it is stands in its kind, not in how many are there: a group that two are left in is still a group
            let two = match s(c, "type") { "dm" => true, "" => who.len() == 1, _ => false }; if two && who.is_empty() { continue; }
            let to = if !two { let ids: Vec<String> = who.iter().map(|i| self.house.rooms[*i].id.clone()).collect(); let g = self.house.groups.iter().position(|g| g.id == id).unwrap_or_else(|| { self.house.groups.push(Group { id: id.clone(), ..Group::default() }); self.house.groups.len() - 1 }); { let k = &mut self.house.groups[g]; (k.who, k.name, k.out, k.far) = (ids, s(c, "name").into(), false, c["tie"].as_bool() == Some(false)); (k.face, k.owner, k.code, k.until) = (media(s(c, "iconUrl"), 320, None), s(c, "ownerId").into(), s(c, "code").into(), n(c, "codeUntil")); } /* (one in which nothing was said yet is as new as itself) */ if s(c, "lastMessageId").is_empty() { self.latest(To::Many(g), born(&id)); } To::Many(g) }
                else { let going = self.net.waiting.values().any(|w| matches!(w, Want::Desk(super::account::Letter::Unlisted(o)) if *o == id)); let r = &mut self.house.rooms[who[0]]; (r.chat, r.talks_far, r.unlisted) = (Some(id.clone()), c["tie"].as_bool() == Some(false), r.unlisted && going); To::One(who[0]) };
            // one you just chose is newer than what the server says
            if let Some(t) = c.get("theme") { let look = self.look_from(to, t); if !self.net.dyeing.contains(&to) { *self.look(to) = look.clone().unwrap_or_default(); } self.net.looks.insert(to, look); }
            let last = s(c, "lastMessageId"); self.read_to(to, s(c, "lastReadMessageId")); self.latest(to, born(last)); let have = self.house.talk(to).iter().rev().find(|m| theirs(&m.id)).map(|m| whole(&m.id).to_string()).unwrap_or_default();
            let new = !last.is_empty() && last != have; let more = new && self.net.read.get(&to).is_none_or(|r| last > r.as_str()); self.recount(to, more);
            if new && !self.net.queue.contains(&to) { self.net.queue.push_back(to); }
        }
        // the last ones talked with first
        let mut q: Vec<To> = std::mem::take(&mut self.net.queue).into(); q.sort_by_key(|t| -self.last_at(*t)); self.net.queue = q.into(); self.web.rev += 1;
    }
    /// Read up to here. Never less than was known already: an answer that was on its way is older than what you did meanwhile.
    pub(super) fn read_to(&mut self, to: To, id: &str) { let r = self.net.read.entry(to).or_default(); if id > r.as_str() { *r = id.into(); } }
    /// How many of theirs came after that; at least one, while all that is known is that there is `more`.
    pub(super) fn recount(&mut self, to: To, more: bool) { if !self.net.read.contains_key(&to) { return; } let k = self.unread_there(to); *self.house.unread_mut(to) = k.max(u32::from(more)); }
    /// Somebody put you out of it, or whoever you wrote with is not there any more.
    /// Whether nothing is said when somebody writes there; None where the server knows nothing of it.
    pub(super) fn hushed(&self, to: To) -> Option<bool> { self.net.hushed.get(&self.chat_of(to)?).copied() }
    pub(super) fn has_ended(&self, to: To) -> bool { !self.net.ended.is_empty() && self.chat_of(to).is_some_and(|c| self.net.ended.contains(&c)) }
    pub(super) fn put_away(&mut self, to: To) {
        if let Some(c) = self.chat_of(to) { self.net.ended.remove(&c); }
        match to { To::Many(g) => self.gone(g), To::One(i) => { let r = &mut self.house.rooms[i]; r.talk.clear(); (r.chat, r.unread, r.last) = (None, 0, 0); if self.chat == Some(to) { self.chat = None; } if self.pop == Some(to) { self.pop = None; } self.redraw(to); self.asks.push(Ask::Save); } To::Under(_) => {} }
    }
    pub(super) fn gone(&mut self, g: usize) { let k = &mut self.house.groups[g]; k.out = true; k.who.clear(); k.talk.clear(); k.unread = 0; k.last = 0; /* whoever stands in it goes back to where they came from */ self.forget_ways(|w| w.chat == Some(To::Many(g))); if self.chat == Some(To::Many(g)) { self.chat = None; } if self.pop == Some(To::Many(g)) { self.pop = None; } self.asks.push(Ask::Save); }

    // ---- what was said
    /// A message of the server's: more than one when it brought several pictures.
    fn words(&mut self, v: &Value) -> Vec<Msg> {
        // (one said under a post brings who said it along)
        if !v["author"].is_null() { self.meet(&v["author"]); } let who = if v["author"].is_null() { s(v, "authorId") } else { s(&v["author"], "id") }; let (id, by, when) = (s(v, "id").to_string(), who.to_string(), n(v, "createdAt")); if !v["by"]["user"].is_null() { self.meet(&v["by"]["user"]); } let (called, rank) = (v["named"].as_bool() == Some(true), s(&v["by"], "rank").to_string()); let calls: Vec<String> = all(v, "calls").iter().filter_map(|c| c.as_str().map(String::from)).collect(); let me = by == self.net.me; let name = if me { self.tr("คุณ").to_string() } else { self.house.find(&by).map_or(String::new(), |i| self.name(i)) }; let (mut text, mut raw) = (words::plain(s(v, "content")), words::kept(s(v, "content"))); let e = &v["embed"]; let mut card = None;
        if s(e, "type") == "look_change" { let text = self.dyed(&name, &by, e); return vec![Msg { id, when, note: true, me, by, text, ..Msg::default() }]; }
        if s(e, "type") == "nudge" { let text = self.nudge_line(me, &name, self.where_is(s(v, "channelId"))); return vec![Msg { id, when, note: true, me, by, text, did: nudge::DID, ..Msg::default() }]; }
        if s(e, "type") == "came" { let text = if me { self.tr("คุณเข้ามาในห้องแล้ว").into() } else { format!("{name} {}", self.tr("เข้ามาแล้ว")) }; return vec![Msg { id, when, note: true, me, by, text, did: number::CAME, ..Msg::default() }]; }
        let happened = match s(e, "type") {
            "story_reply" => { if text.is_empty() { text = s(e, "reaction").into(); } card = Some(Card { kind: "story".into(), id: s(e, "storyId").into(), photo: Some(media(s(e, "thumbUrl"), 320, None)).filter(|p| !p.is_empty()), text: String::new() }); None }
            "post_share" => { card = Some(Card { kind: "post".into(), id: s(e, "postId").into(), photo: Some(media(s(e, "thumbUrl"), 640, None)).filter(|p| !p.is_empty()), text: words::plain(s(e, "caption")) }); None }
            "watch" => Some(self.tr(if matches!(s(e, "src"), "" | "yt") { "ชวนดู {}" } else { "ชวนฟัง {}" }).replace("{}", &words::plain(s(e, "title")))), "portal" => Some(self.tr("เปิดเว็บดูด้วยกัน").to_string()), "call" => Some(self.how_it_went(me, &e["end"])), _ => None };
        if let Some(t) = happened { let did = match s(e, "type") { "call" => if !me && !e["end"].is_null() && e["end"]["answered"].as_bool() != Some(true) { 2 } else { 1 }, "watch" => if matches!(s(e, "src"), "" | "yt") { 3 } else { 4 }, "portal" => 5, _ => 0 }; return vec![Msg { id, when, note: true, me, by, text: format!("{name} {t}"), did, ..Msg::default() }]; }
        let r = &v["replyTo"]; let re = (!r.is_null()).then(|| Quote { id: s(r, "id").into(), who: if s(r, "authorId") == self.net.me { self.tr("คุณ").into() } else { self.house.find(s(r, "authorId")).map_or(s(r, "name").into(), |i| self.name(i)) }, text: if r["earlier"].as_bool() == Some(true) { self.tr("ข้อความก่อนที่คุณจะเข้ามา").into() } else if r["deleted"].as_bool() == Some(true) { self.tr("ข้อความนี้ถูกลบแล้ว").into() } else if s(r, "content").is_empty() { self.tr("ส่งรูป").into() } else if clip::gif_in(s(r, "content")).is_some() { self.tr("ส่ง GIF").into() } else { words::plain(s(r, "content")) }, gone: r["earlier"].as_bool() == Some(true) || r["deleted"].as_bool() == Some(true) });
        let marks: Vec<Mark> = all(v, "reactions").iter().map(|r| { let who = all(r, "userIds"); /* (under a post it is only said how many, and whether you are one) */ if let Some(many) = r["count"].as_u64() { return Mark { e: s(r, "emoji").into(), n: many as u32, me: r["me"].as_bool() == Some(true) }; } Mark { e: s(r, "emoji").into(), n: who.len() as u32, me: who.iter().any(|w| w.as_str() == Some(&self.net.me)) } }).filter(|m| m.n > 0).collect();
        let mut things: Vec<(Option<String>, Option<Paper>)> = vec![]; if let Some(g) = clip::gif_in(s(v, "content")) { things.push((Some(g), None)); text.clear(); raw.clear(); } let edited = n(v, "editedAt") > 0; for a in all(v, "attachments") { let kind = s(a, "contentType"); things.push(if kind.starts_with("image/") { (Some(upload(a, 640)), None) } else if !a["still"].is_null() { (Some(clip::moving(&upload(&a["still"], 640), a["seconds"].as_f64().unwrap_or(0.0) as f32, s(a, "url"))), None) } else { (None, Some(Paper { name: s(a, "filename").into(), kind: kind.into(), size: n(a, "size").max(0) as u64, at: s(a, "url").into(), long: a["seconds"].as_f64().unwrap_or(0.0) as f32 })) }); }
        let first = Msg { id: id.clone(), when, me, by: by.clone(), re, card, called, rank: rank.clone(), calls: calls.clone(), edited, ..Msg::default() }; let many = things.len(); if many < 2 { let (photo, paper) = things.pop().unwrap_or_default(); return vec![Msg { text, raw, photo, paper, marks, ..first }]; }
        // the words belong to the last picture
        things.into_iter().enumerate().map(|(k, (photo, paper))| if k + 1 == many { Msg { id: if k == 0 { id.clone() } else { format!("{id}#{k}") }, text: text.clone(), raw: raw.clone(), photo, paper, marks: marks.clone(), when, me, by: by.clone(), rank: rank.clone(), calls: calls.clone(), ..Msg::default() } } else { Msg { id: if k == 0 { id.clone() } else { format!("{id}#{k}") }, photo, paper, ..if k == 0 { first.clone() } else { Msg { when, me, by: by.clone(), rank: rank.clone(), ..Msg::default() } } } }).collect()
    }
    /// A page of a conversation came. `page`: so many were asked for.
    pub(super) fn take(&mut self, to: To, list: &[Value], piece: &Piece, page: usize) {
        let mut new: Vec<Msg> = list.iter().flat_map(|v| self.words(v)).collect(); new.sort_by(|a, b| (a.when, whole(&a.id)).cmp(&(b.when, whole(&b.id)))); let newest = *piece == Piece::New;
        let old = std::mem::take(self.house.talk_mut(to)); let (time, last) = (self.time, old.iter().rev().find(|m| theirs(&m.id)).map(|m| whole(&m.id).to_string()).filter(|_| newest && self.lately(to)));
        // (what came while the line was down is as new as what comes over it)
        for m in &mut new { if let Some(o) = old.iter().find(|o| o.id == m.id) { m.born = o.born; } else if last.as_ref().is_some_and(|l| whole(&m.id) > l.as_str()) { m.born = time; } } let (sent, mine): (Vec<Msg>, Vec<Msg>) = old.into_iter().partition(|m| theirs(&m.id));
        // (around one there are half of them before it, and the rest from it on)
        let short = if let Piece::Around(id) = piece { let n = list.iter().filter(|m| s(m, "id") < id.as_str()).count(); [n < page / 2, list.len() - n < page - page / 2] } else { [list.len() < page; 2] }; let mut talk = self.lay_in(to, sent, new, piece, short);
        // what is still on its way, or never got there, stays at the end
        talk.extend(mine.into_iter().filter(|m| m.state != State::Said || !m.note && newest)); let at = talk.last().map_or(0, |m| m.when); let many = talk.len() as u32; *self.house.talk_mut(to) = talk; if let Some(k) = self.house.under(to) { let all = self.net.whole.contains(&to); let p = &mut self.house.posts[k]; p.said = if all { many } else { p.said.max(many) }; } self.latest(to, at); if self.no_end(to) { return self.redraw(to); }
        if self.sees(to) { self.net_read(to); *self.house.unread_mut(to) = 0; } else { self.recount(to, false); if self.net.late == Some(to) && self.house.unread(to) > 0 { self.toast = Some((to, self.time)); let (who, text, path) = (self.title(to), self.last(to).0, self.way_to(to)); self.asks.push(Ask::Ring { who, text, path }); } } if self.net.late == Some(to) { self.net.late = None; } self.redraw(to);
    }
    /// How many of the messages that are here nobody has read yet. One with several pictures is one.
    fn unread_there(&self, to: To) -> u32 { let read = self.net.read.get(&to).map_or("", |r| r); self.house.talk(to).iter().filter(|m| !m.me && !m.note && theirs(&m.id) && !m.id.contains('#') && whole(&m.id) > read && !self.folded(m)).count() as u32 }
    fn settled(&mut self, to: To, id: &str, v: &Value) {
        self.net.held.retain(|h| h.1 != id); self.net.stumbled.remove(&to); self.net.pressed.remove(id); self.net.forget_why(id);
        let (new, when) = (s(v, "id").to_string(), n(v, "createdAt")); self.end_is(to, &new); let talk = self.house.talk_mut(to); if talk.iter().any(|m| m.id == new) { talk.retain(|m| m.id != id); } else if let Some(m) = talk.iter_mut().find(|m| m.id == id) { m.id = new.clone(); m.state = State::Said; m.calls = all(v, "calls").iter().filter_map(|c| c.as_str().map(String::from)).collect(); if when > 0 { m.when = when; } /* (how long a sound is, the server found out) */ if let Some(p) = &mut m.paper { p.long = v["attachments"][0]["seconds"].as_f64().unwrap_or(0.0) as f32; } }
        // (what answers it was perhaps written before it got there)
        for m in self.house.talk_mut(to) { if let Some(q) = m.re.as_mut().filter(|q| q.id == id) { q.id = new.clone(); } }
        // somebody was written to: from now on there are answers to be told about
        self.latest(to, when); self.read_to(to, s(v, "id")); self.asks.push(Ask::Save);
    }
    /// It did not get there. What the server will not have stands aside with its reason; anything else stays the first in line, and is tried again in a while.
    fn failed(&mut self, to: To, id: &str, status: u32, v: &Value) {
        self.net.fault(id, status); if !self.net.held.iter().any(|h| h.1 == id) { return; } if !refused(status) { return self.stumble(to); }
        // it did get there, and was taken away since
        if let Some(k) = self.house.under(to).filter(|_| status == 410) { self.net.held.retain(|h| h.1 != id); let p = &mut self.house.posts[k]; let n = p.notes.len(); p.notes.retain(|m| m.id != id); p.said = p.said.saturating_sub((n - p.notes.len()) as u32); return self.asks.push(Ask::Save); }
        self.net.held.retain(|h| h.1 != id); let file = self.house.talk(to).iter().any(|m| m.id == id && (m.paper.is_some() || m.photo.as_deref().is_some_and(|p| clip::own_film(p).is_some()))); self.net.refused.insert(id.into(), match s(&v["error"], "code") { "unsupported_type" | "unreadable" if file => "ส่งไฟล์แบบนี้ไม่ได้", "too_large" if file => "ไฟล์ใหญ่ไป ส่งได้ไม่เกิน 25 MB", _ => desk::refusal(v).unwrap_or("") }); if let Some(m) = self.house.talk_mut(to).iter_mut().find(|m| m.id == id) { m.state = State::Failed; } self.asks.push(Ask::Save);
    }
    /// There is no conversation to say it in yet. (The server makes it only once, however often it is asked.)
    fn no_chat(&mut self, to: To, status: u32, v: &Value) {
        if !refused(status) { return self.stumble(to); } let why = desk::refusal(v).unwrap_or(""); let ids: Vec<String> = self.net.held.iter().filter(|h| h.0 == to).map(|h| h.1.clone()).collect(); self.net.held.retain(|h| h.0 != to);
        for id in &ids { self.net.fault(id, status); if refused(status) { self.net.refused.insert(id.clone(), why); } } for m in self.house.talk_mut(to) { if ids.contains(&m.id) { m.state = State::Failed; } } self.asks.push(Ask::Save);
    }
    /// Not now: all that waits there says so, and it is tried again by itself.
    fn stumble(&mut self, to: To) {
        let n = self.net.stumbled.get(&to).map_or(0, |s| s.0); self.net.stumbled.insert(to, (n + 1, self.now() + AGAIN[n.min(AGAIN.len() - 1)]));
        let ids: Vec<String> = self.net.held.iter().filter(|h| h.0 == to).map(|h| h.1.clone()).collect(); for m in self.house.talk_mut(to) { if ids.contains(&m.id) { m.state = State::Failed; } } self.asks.push(Ask::Save);
    }
    /// What you said and nobody has yet goes out, in the order you said it. What is older than an hour waits for you.
    fn out_again(&mut self) {
        let now = self.now(); let posts: Vec<String> = self.house.posts.iter().filter(|p| p.notes.iter().any(|m| m.me && !theirs(&m.id))).map(|p| p.id.clone()).collect(); let under: Vec<To> = posts.iter().map(|id| self.under_post(id)).collect();
        let all = (1..self.house.rooms.len()).map(To::One).chain((0..self.house.groups.len()).map(To::Many)).chain(under).collect::<Vec<_>>();
        for to in all {
            let v: Vec<String> = self.house.talk(to).iter().filter(|m| m.me && !m.note && m.state == State::Failed && !theirs(&m.id) && now - m.when < HOUR && !self.net.refused.contains_key(&m.id) && !self.net.held.iter().any(|h| h.1 == m.id)).map(|m| m.id.clone()).collect();
            if !v.is_empty() { self.net.held.extend(v.into_iter().map(|id| (to, id))); self.as_said(to); } self.pump(to);
        } self.once_more(true);
    }
    /// What waits there, in the order it was said.
    fn as_said(&mut self, to: To) { let ids: Vec<String> = self.house.talk(to).iter().map(|m| m.id.clone()).collect(); let (mut here, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.net.held).into_iter().partition(|h| h.0 == to); here.sort_by_key(|h| ids.iter().position(|i| *i == h.1)); self.net.held = rest; self.net.held.extend(here); }
    /// Why the server did not take it, if it said.
    pub(super) fn why_not(&self, m: &Msg) -> Option<&'static str> { self.net.refused.get(&m.id).copied().filter(|t| !t.is_empty()) }
    /// Will it go out by itself?
    pub(super) fn waits(&self, m: &Msg) -> bool { self.net.on() && !self.net.refused.contains_key(&m.id) && (self.net.held.iter().any(|h| h.1 == m.id) || !self.net.ready && self.now() - m.when < HOUR) }
    /// The same in words, for under it.
    pub(super) fn waits_for(&self, m: &Msg) -> &'static str { if self.net.broke(&m.id) { "ฝั่ง Warren ขัดข้องอยู่ จะส่งให้เอง" } else { "รอเน็ต แล้วจะส่งให้เอง" } }
    pub(super) fn net_say(&mut self, to: To, id: &str) { if !self.net.on() { return; } self.net.held.push((to, id.into())); if self.net.stumbled.contains_key(&to) && let Some(m) = self.house.talk_mut(to).iter_mut().find(|m| m.id == id) { m.state = State::Failed; } self.pump(to); }
    /// Somebody presses for it: now, whatever was said about it. What was said before it and waits goes first.
    pub(super) fn net_say_again(&mut self, to: To, id: &str) {
        if !self.net.on() { return; } self.net.forget_why(id); self.net.pressed.insert(id.into()); if !self.net.held.iter().any(|h| h.1 == id) { self.net.held.push((to, id.into())); self.as_said(to); } self.net.stumbled.remove(&to); self.pump(to);
    }
    /// Sends the first of what waits there, and the next once it has arrived: that is how they stay in order.
    fn pump(&mut self, to: To) {
        loop {
            if self.net.sending.contains(&to) || self.net.stumbled.get(&to).is_some_and(|s| self.now() < s.1) { return; } let Some(id) = self.net.held.iter().find(|h| h.0 == to).map(|h| h.1.clone()) else { self.net.stumbled.remove(&to); return };
            let now = self.now(); let old = !self.net.pressed.contains(&id); let m = self.house.talk_mut(to).iter_mut().find(|m| m.id == id);
            // taken back meanwhile, or so long ago that somebody has to say whether it is still meant
            let photo = match m { Some(m) if old && now - m.when > HOUR => { m.state = State::Failed; None } Some(m) => Some((m.photo.clone(), m.paper.clone())), None => None }; let Some((photo, paper)) = photo else { self.net.held.retain(|h| h.1 != id); continue };
            if self.line_to(to).is_none() { return self.begin(to); } self.net.sending.insert(to); return match photo.filter(|p| clip::gif_out(p).is_none()) { Some(p) => { let first = clip::own_film(&p).unwrap_or(&p).to_string(); self.put_up(Want::Sheet { to, id, film: None }, "attachment", &first) } None => match paper { Some(p) => self.put_up_paper(Want::Sheet { to, id, film: None }, p), None => self.send(to, &id, None) } };
        }
    }
    /// Has the server make a conversation it does not have yet.
    /// (A post of yours that is not out yet: what was said under it goes after it, `Want::Post`.)
    pub(super) fn net_begin(&mut self, to: To) { if !self.net.sending.contains(&to) { self.begin(to); } }
    fn begin(&mut self, to: To) { if let To::Under(_) = to { return self.stumble(to); } self.net.sending.insert(to); match to { To::One(i) => { let who = self.house.rooms[i].id.clone(); self.call(Want::Chat(to), "POST", "/api/channels/dm", Some(json!({ "userId": who }))) } To::Many(g) => self.net_group(g), To::Under(_) => {} } }
    /// `up`: what goes with it is there; with a clip, its still and the clip.
    fn send(&mut self, to: To, id: &str, up: Option<(String, Option<String>)>) {
        let (Some(path), Some(m)) = (self.line_to(to), self.house.talk(to).iter().find(|m| m.id == id).cloned()) else { self.net.sending.remove(&to); return }; let mut b = json!({ "content": m.photo.as_deref().and_then(clip::gif_out).unwrap_or_else(|| if m.raw.is_empty() { m.text.clone() } else { m.raw.clone() }), "nonce": id });
        if let Some(q) = m.re.filter(|q| theirs(&q.id)) { b["replyToId"] = json!(whole(&q.id)); } match up { Some((still, Some(film))) => { b["stills"] = json!({ film.as_str(): still }); b["attachmentIds"] = json!([film]); } Some((u, None)) => b["attachmentIds"] = json!([u]), None => {} } if let Some(c) = m.card.filter(|c| theirs(&c.id)) { b["embed"] = if c.kind == "post" { json!({ "type": "post_share", "postId": c.id }) } else { json!({ "type": "story_reply", "storyId": c.id }) }; }
        self.call(Want::Said { to, id: id.into() }, "POST", &path, Some(b));
    }
    /// A group has its name from the server. When an answer was lost, the server's list may have brought it here before: then they are one.
    fn same_group(&mut self, g: usize, id: String) -> usize {
        let Some(k) = self.house.groups.iter().position(|x| x.id == id && !x.out).filter(|k| *k != g) else { self.house.groups[g].id = id; return g }; let (was, is) = (To::Many(g), To::Many(k)); let (talk, look) = { let x = &mut self.house.groups[g]; (std::mem::take(&mut x.talk), std::mem::take(&mut x.look)) };
        self.house.groups[k].talk.extend(talk); if self.house.groups[k].look.is_empty() { self.house.groups[k].look = look; } for h in &mut self.net.held { if h.0 == was { h.0 = is; } } if self.net.dyeing.remove(&was) { self.net.dyeing.insert(is); } if self.chat == Some(was) { self.chat = Some(is); } if self.pop == Some(was) { self.pop = Some(is); } self.gone(g); self.web.rev += 1; k
    }
    pub(super) fn net_group(&mut self, g: usize) { if self.net.on() { let (who, id) = (self.house.groups[g].who.clone(), self.house.groups[g].id.clone()); self.net.sending.insert(To::Many(g)); self.call(Want::Chat(To::Many(g)), "POST", "/api/channels/group", Some(json!({ "userIds": who, "nonce": id }))); } }
    pub(super) fn net_unsay(&mut self, to: To, id: &str) { if self.net.on() && theirs(id) && let Some(p) = self.line_to(to) { let id = whole(id).to_string(); self.house.talk_mut(to).retain(|m| whole(&m.id) != id); self.withdraw(format!("{p}/{id}")); } }
    /// What you took back is gone here at once, and for everybody as soon as the server has heard of it. It is told until it has.
    pub(super) fn withdraw(&mut self, path: String) { if !self.house.taken.contains(&path) { self.house.taken.push(path.clone()); } self.asks.push(Ask::Save); let want = Want::Taken(path.clone()); self.call(want, "DELETE", &path, None); }
    fn take_all_back(&mut self) { for p in self.house.taken.clone() { self.withdraw(p); } }
    /// Is it one of those? By the name the server has for it.
    pub(super) fn taken(all: &[String], id: &str) -> bool { !all.is_empty() && theirs(id) && all.iter().any(|p| p.rsplit('/').next() == Some(encode(whole(id)).as_str())) }
    pub(super) fn net_mark(&mut self, to: To, id: &str, e: &str, put: bool) { if self.net.on() && theirs(id) && let Some(p) = self.line_to(to) { self.call(Want::Quiet, if put { "PUT" } else { "DELETE" }, &format!("{p}/{}/reactions/{}", whole(id), encode(e)), None); } }
    pub(super) fn net_writing(&mut self, to: To) {
        if !self.net.on() { return; } let now = self.now(); if self.net.wrote.get(&to).is_some_and(|t| now - t < 4_000) { return; } let Some(c) = self.chat_of(to) else { return };
        self.net.wrote.insert(to, now); if !self.op("TYPING", json!({ "c": c })) { self.call(Want::Quiet, "POST", &format!("/api/channels/{c}/typing"), None); }
    }
    pub(super) fn net_read(&mut self, to: To) {
        if !self.net.on() || self.has_ended(to) { return; } let (Some(c), Some(m)) = (self.chat_of(to), self.house.talk(to).iter().rev().find(|m| theirs(&m.id)).map(|m| whole(&m.id).to_string())) else { return }; self.read_to(to, &m);
        if self.net.acked.insert(to, m.clone()).as_ref() == Some(&m) { return; } if !self.op("ACK", json!({ "c": c, "m": m })) { self.call(Want::Quiet, "POST", &format!("/api/channels/{c}/ack"), Some(json!({ "messageId": m }))); }
    }
    pub(super) fn net_open(&mut self, to: To) { if self.crew_of(to).is_some() { if self.net.on() { self.ask_talk(to, false); } return; } if self.net.on() && (self.net.ready || self.net.homed > 0) && self.chat_of(to).is_some() && self.house.talk(to).iter().filter(|m| theirs(&m.id)).count() < 20 && !self.net.whole.contains(&to) { self.ask_talk(to, false); } }
    /// Something was said there and none of it is here. Some(true): it is on its way.
    pub(super) fn net_awaits(&self, to: To) -> Option<bool> { self.not_here(to).then(|| !self.net.stuck() && (!self.net.ready || self.net.reading.contains(&to))) }
    pub(super) fn net_older(&mut self, to: To) { if self.net.on() && !self.net.whole.contains(&to) { self.ask_talk(to, true); } }
    /// Is there anything before the first of them here, as far as one knows?
    pub(super) fn more_before(&self, to: To) -> bool { self.net.on() && !self.net.whole.contains(&to) && !self.has_ended(to) && self.line_to(to).is_some() }
    pub(super) fn ask_talk(&mut self, to: To, older: bool) { if older { self.ask_before(to, 30); } else { self.ask_piece(to, Piece::New, 30); } }
    /// So many of those before the first of them here.
    pub(super) fn ask_before(&mut self, to: To, page: usize) { let first = self.house.talk(to).iter().find(|m| theirs(&m.id)).map(|m| whole(&m.id).to_string()); self.ask_piece(to, first.map_or(Piece::New, Piece::Before), page); }
    pub(super) fn ask_piece(&mut self, to: To, piece: Piece, page: usize) {
        let page = if let To::Under(_) = to { UNDER } else { page }; let Some(path) = self.line_to(to).filter(|_| !self.has_ended(to)) else { return };
        // (one after the other; only what somebody is led to does not wait for the rest)
        if !matches!(piece, Piece::Around(_)) && !self.net.reading.insert(to) { return; } let from = match &piece { Piece::New => String::new(), Piece::Before(id) => format!("&before={id}"), Piece::After(id) => format!("&after={id}"), Piece::Around(id) => format!("&around={id}") };
        self.call(Want::Talk { to, piece, page }, "GET", &format!("{path}?limit={page}{from}"), None);
    }

    // ---- how a conversation is dressed. The website has looks of its own (shared/chatTheme.ts): one of those goes there, close
    // to the year, and its `preset` says which of ours it stands for: "era-2007", or whose page, by their name without dashes
    fn look(&mut self, to: To) -> &mut String { match to { To::One(i) => &mut self.house.rooms[i].look, To::Many(g) => &mut self.house.groups[g].look, To::Under(_) => unreachable!("under a post it is the maker's look, and nobody chooses another") } }
    /// You chose another look for a conversation.
    pub(super) fn net_look(&mut self, to: To) {
        // one at a time: what is chosen meanwhile goes when that one is answered
        if !self.net.on() || self.net.dyeing.contains(&to) { return; } let look = self.look(to).clone(); if self.net.looks.get(&to).map_or(look.is_empty(), |l| l.as_ref() == Some(&look)) { return; }
        self.net.dyeing.insert(to); self.net.chose.insert(to, self.now()); if self.chat_of(to).is_some() { self.send_look(to); } else if !self.net.sending.contains(&to) { self.begin(to); }
    }
    fn send_look(&mut self, to: To) {
        let Some(c) = self.chat_of(to) else { return }; let look = self.look(to).clone(); // (a picture of one's own goes up first)
        if let Some(key) = super::own::own(&look).map(|o| o.pic).filter(|p| p.starts_with("my-")) { return self.put_up(Want::Wall { to, look }, "bg", &key); }
        let theme = self.look_for_web(to, &look); self.call(Want::Look { to, look }, "PUT", &format!("/api/channels/{c}/theme"), Some(json!({ "theme": theme })));
    }
    /// The server would not have it: the old one is back, and nothing says it was changed.
    fn undye(&mut self, to: To) { let was = self.net.looks.get(&to).cloned().flatten().unwrap_or_default(); *self.look(to) = was; self.net.dyeing.remove(&to); self.unnote(to); self.redraw(to); self.tell("เปลี่ยนธีมไม่สำเร็จ ลองอีกครั้ง"); }
    /// Takes back what the app itself noted down since you were choosing.
    fn unnote(&mut self, to: To) { if let Some(t) = self.net.chose.get(&to).copied() { self.house.talk_mut(to).retain(|m| !(m.note && !theirs(&m.id) && m.when >= t)); } }
    /// One of our looks as one of the website's. Null: none.
    fn look_for_web(&self, to: To, look: &str) -> Value {
        if let Some(o) = super::own::own(look) { let all: Value = serde_json::from_str(include_str!("looks.json")).unwrap_or_default(); return o.theme(all["plain"].clone()); }
        let whose = match look { "@me" => Some(0), l => l.strip_prefix('@').and_then(|id| self.house.find(id)) }; if look.is_empty() || (whose.is_none() && look.starts_with('@')) { return Value::Null; }
        let suit = whose.map(|i| self.suit(i)); let year = match whose { Some(i) => self.suit(i).year.id(), None => look };
        let all: Value = serde_json::from_str(include_str!("looks.json")).unwrap_or_default(); let mut t = all[year].clone();
        // a year nobody described for the website: the plain window in its colours
        if t.is_null() && let Some(year) = suit::Year::of(year) { let c = self.cloth(&suit::Suit { who: 0, year, hue: 0.0 }); let p = |v: [f32; 4]| json!(css(v)); t = all["plain"].clone(); t["preset"] = json!(format!("era-{}", year.id())); t["palette"] = json!({ "bg": p(c.tone.paper), "text": p(bar::solid(c.tone.ink)), "accent": p(c.accent), "mine": p(c.accent), "theirs": p(c.tone.lift), "head": p(c.tone.paper), "input": p(c.tone.lift) }); }
        if let Some(i) = whose { t["preset"] = json!(bare(&self.house.rooms[i].id)); }
        if year == "film" { let i = whose.unwrap_or(if let To::One(i) = to { i } else { 0 }); let w = &WORLDS[self.world(i)]; t["wallpaper"]["video"] = json!(format!("/kit/scenes/{}.mp4", w.id)); t["palette"]["mine"] = json!(css(bar::solid(self.own_colour(i)))); }
        // turned as far as they turned their page. A picture cannot be turned there, so it stays away
        if let Some(s) = suit.filter(|s| s.hue != 0.0) { for c in t["palette"].as_object_mut().into_iter().flat_map(|p| p.values_mut()) { let n = u32::from_str_radix(c.as_str().unwrap_or("").trim_start_matches('#'), 16).unwrap_or(0); *c = json!(css(s.dye(n))); } t["wallpaper"]["image"] = Value::Null; }
        t
    }
    /// Which of ours a `preset` stands for.
    fn look_named(&self, preset: &str) -> Option<String> {
        if let Some(y) = preset.strip_prefix("era-") { return (y == "plain" || suit::Year::of(y).is_some()).then(|| y.into()); } if preset.is_empty() { return None; }
        let i = self.house.rooms.iter().position(|r| bare(&r.id) == preset)?; Some(if i == 0 { "@me".into() } else { format!("@{}", self.house.rooms[i].id) })
    }
    /// The look the server has for a conversation. None: one the website made of which nothing goes here.
    pub(super) fn look_from(&self, to: To, theme: &Value) -> Option<String> {
        if theme.is_null() { return Some(String::new()); } let Some(look) = self.look_named(s(theme, "preset")) else { let o = super::own::Own::of_theme(theme); return (o != super::own::Own::default()).then(|| o.look()); };
        // with one other person, the way their page is needs no saying
        Some(if let To::One(i) = to && look.strip_prefix('@') == Some(self.house.rooms[i].id.as_str()) { String::new() } else { look })
    }
    /// "Luna changed the chat's theme to 2009 gyaru".
    pub(super) fn dyed(&self, name: &str, by: &str, e: &Value) -> String {
        if e["off"] == true { return format!("{name} {}", self.tr("เอาธีมแชทออก")); } if s(e, "preset") == "own" { return format!("{name} {}", self.tr("เปลี่ยนหน้าตาแชทนี้")); } let Some(look) = self.look_named(s(e, "preset")) else { return format!("{name} {}", self.tr("เปลี่ยนหน้าตาแชทบนเว็บ")) };
        let to = match look.strip_prefix('@') { Some("me") => self.tr("แบบห้องของคุณ").into(), Some(id) if id == by => self.tr("แบบห้องของตัวเอง").into(), Some(id) => format!("{} {}", self.tr("แบบห้องของ"), self.house.find(id).map_or(String::new(), |i| self.name(i))), None => self.tr(era::ERAS.iter().find(|y| y.0 == look).map(|y| y.1).or(suit::found::of(&look).map(|f| f.word)).unwrap_or(if look == "plain" { "แบบเรียบ" } else { "แบบวิดีโอ" })).into() };
        format!("{name} {} {to}", self.tr("เปลี่ยนธีมแชทเป็น"))
    }

    // ---- people
    /// Asks for the pages of these people, those that were not asked for just now.
    pub(super) fn people_of(&mut self, who: Vec<usize>) {
        let now = self.now(); let ids: Vec<String> = who.into_iter().filter(|i| theirs(&self.house.rooms[*i].id) && self.net.fetched.get(i).is_none_or(|t| now - t > 15_000)).collect::<Vec<_>>().into_iter().map(|i| { self.net.fetched.insert(i, now); i }).map(|i| self.house.rooms[i].id.clone()).collect();
        for some in ids.chunks(24) { self.call(Want::People, "GET", &format!("/api/profiles/by-ids?ids={}", some.join(",")), None); }
    }
    /// Somebody is another one now: their page, their face or their name. Whoever has them before their eyes sees it at once; everybody else when it is a while since
    /// they were last looked at. Nothing that was said of them is let fall: who changes twice in a breath is seen as they are after the second.
    fn is_another(&mut self, i: usize) {
        let now = self.now(); let to = Some(To::One(i)); let seen = self.place == Place::Page(i) || self.chat == to || self.pop == to || self.place == Place::Swipe; let due = self.net.fetched.get(&i).map_or(now, |t| t + if seen { 700 } else { 15_000 }); let at = self.net.turned.entry(i).or_insert(due); *at = due.min(*at); self.others_turn(now);
    }
    fn others_turn(&mut self, now: i64) {
        // (one question at a time: an answer from before must not come after the one that is right)
        if self.net.turned.is_empty() || self.net.waiting.values().any(|w| matches!(w, Want::People)) { return; } let due: Vec<usize> = self.net.turned.iter().filter(|t| now >= *t.1).map(|t| *t.0).collect(); for i in &due { self.net.turned.remove(i); self.net.fetched.remove(i); } if !due.is_empty() { self.people_of(due); }
    }
    /// The line under a name: what they say about now, or how they are.
    fn lines(&mut self, i: usize, p: &Value) { let t = [s(p, "statusText"), s(p, "mood")].into_iter().map(plain).find(|t| !t.is_empty()).unwrap_or_default(); let song = crate::data::Song { title: plain(shown(p, "songTitle", "song")), url: shown(p, "songUrl", "song").into(), ..Default::default() }; let (bio, how) = (plain(shown(p, "bio", "about")), plain(s(p, "pronouns"))); let away = crate::data::Away { top: !p["away"]["top8"].is_null(), posts: n(&p["away"], "posts"), book: p["away"]["wall"] == true }; if i == 0 { self.had_away(p); } let r = &mut self.house.rooms[i]; if r.away != away { r.away = away; self.stale[i] = true; self.web.rev += 1; } r.book_shut = s(p, "wallPolicy") == "friends"; r.line = t; if r.song != song { r.song = song; self.web.rev += 1; } if (&r.bio, &r.pronouns) != (&bio, &how) { (r.bio, r.pronouns) = (bio, how); self.stale[i] = true; self.web.rev += 1; } }
    /// The older web they wear, when they do. Your own stays as this machine has it until the server knows of one.
    fn era_of(&mut self, i: usize, p: &Value) {
        let e = &p["theme"]["era"]; let wear = keep::inward(e);
        if i == 0 { self.sides_decided(wear.is_some()); } if i == 0 && wear.is_none() && std::mem::take(&mut self.net.brought) { return self.net_dressed(); } // so that others see what you see
        if i == 0 { return self.page_from_afar(e); } let r = &mut self.house.rooms[i]; if r.era != wear { let was = std::mem::replace(&mut r.era, wear); self.stale[i] = true; self.web.rev += 1; if let Some(w) = was { self.softly(i, w); } }
    }
    /// Somebody's whole profile: who they are now, and their page.
    pub(super) fn dress_up(&mut self, v: &Value) {
        // (your own, with another of your pages than the one you wear here: app/sides.rs)
        if s(&v["user"], "id") == self.house.rooms[0].id && !v["profile"]["side"].is_null() && !self.of_the_worn(&v["profile"]["side"]) { return; }
        let i = self.meet(&v["user"]); let p = &v["profile"]; self.lines(i, p); self.era_of(i, p); self.house.rooms[i].fresh = if p.get("dressedAt").is_some() { n(p, "dressedAt") } else { n(p, "updatedAt") /* a server from before round 47 */ }; let mut top: Vec<String> = vec![]; for u in all(v, "top8").iter().chain(all(v, "mutualFriends")) { let k = self.meet(u); let id = self.house.rooms[k].id.clone(); if !top.contains(&id) { top.push(id); } } let r = &mut self.house.rooms[i]; r.many = n(&v["counts"], "friends") as u32; let chose = all(v, "top8").len() as u32; if r.top != top || r.chose != chose { (r.top, r.chose) = (top, chose); self.stale[i] = true; self.web.rev += 1; }
        let t = &p["theme"]; self.house.rooms[i].older = !t["free"].is_null() || ["video", "image", "gradient"].iter().any(|k| !t["bg"][k].is_null()); // (whoever made none has the server's plain one)
        self.plain_page(i, p);
    }
    /// The page for whoever dressed none, as their profile says it is now.
    pub(super) fn plain_page(&mut self, i: usize, p: &Value) { let r = &self.house.rooms[i]; let page = page_from(&r.id, &r.name, p); let r = &mut self.house.rooms[i]; if serde_json::to_string(&r.page).ok() != serde_json::to_string(&page).ok() { r.page = page; self.stale[i] = true; self.web.rev += 1; } }
    /// What is on somebody's page besides the page. Whoever came by a link may read it too.
    pub(super) fn net_visit(&mut self, i: usize) { if !self.real(i) { return; } self.albums_of(i); if self.worn(i).is_some() && !self.house.rooms[i].handle.is_empty() { let h = encode(&self.house.rooms[i].handle); self.call(Want::Book(i), "GET", &format!("/api/profiles/{h}/guestbook"), None); } if i != 0 { self.people_of(vec![i]); let id = self.house.rooms[i].id.clone(); if self.rests(i) && self.house.rooms[i].bond == Bond::Friend { self.call(Want::Theirs(i), "GET", &format!("/api/users/{id}/stories"), None); } if self.house.rooms[i].bond != Bond::Friend || self.net.plain || self.rests(i) { self.call(Want::Posts, "GET", &format!("/api/users/{id}/posts"), None); } } }
    pub(super) fn net_sign(&mut self, i: usize, id: &str, text: &str) { if self.net.on() && !self.house.rooms[i].handle.is_empty() { let h = encode(&self.house.rooms[i].handle); self.call(Want::Sign { i, id: id.into() }, "POST", &format!("/api/profiles/{h}/guestbook"), Some(json!({ "content": text, "nonce": id }))); } }
    /// One the server has not named yet is not there to be taken out.
    pub(super) fn net_unsign(&mut self, id: &str) { if self.net.on() && theirs(id) { self.withdraw(format!("/api/guestbook/{}", encode(id))); } }
    pub(super) fn net_bond(&mut self, i: usize, was: Bond) { if !self.net.on() { return; } let id = self.house.rooms[i].id.clone(); let how = if self.house.rooms[i].bond == Bond::None { "DELETE" } else { "PUT" }; self.call(Want::Bond { i, was }, how, &format!("/api/relationships/{id}"), None); }
    pub(super) fn net_seek(&mut self) { if self.net.on() { self.net.seek = self.now() + 300; } }

    // ---- the feed
    /// Is somebody signed in here?
    pub fn is_in(&self) -> bool { self.net.on() }
    /// The server ended it: a password was changed, or somebody signed out everywhere.
    pub fn ended(&mut self) {
        if !self.net.on() { return; } let some = self.lock_up();
        self.open_desk(account::Desk::In); self.tell(if some { "ต้องเข้าสู่ระบบใหม่ ที่ยังไม่ได้ส่งเก็บไว้ให้แล้ว" } else { "ออกจากระบบแล้ว เข้าใหม่อีกครั้งได้เลย" });
    }
    /// Their house is put away, and what they had not sent is kept in it for when they come again. Was there any?
    fn lock_up(&mut self) -> bool { if self.dress.to > 0.0 { self.hands_off(false); } let id = self.house.rooms[0].id.clone(); let k = self.still_here(); let some = k.is_some(); self.leave(); if let Some(k) = k { self.house.kept.insert(id, Box::new(k)); } some }
    /// The server says it is somebody else who is signed in than whose house this is (a phone set up from a copy, a login from before).
    /// Nothing of either is shown to the other: the house is locked up, and whoever it is moves into their own.
    fn not_theirs(&mut self, me: &Value) -> bool { let was = self.house.rooms[0].id.clone(); if !self.net.on() || s(me, "id").is_empty() || was.is_empty() || s(me, "id") == was { return false; } self.lock_up(); self.move_in(me); self.house.rooms[0].era = None; self.house.rooms[0].page = Page::default(); self.net.brought = false; true }
    /// What Apple calls this phone, or another system this machine: where notifications go.
    pub fn device(&mut self, token: &str) { if self.phone != token { self.phone = token.into(); self.net_phone(); } }
    /// Is the feed being asked for?
    pub(super) fn net_looking(&self) -> bool { self.net.older }
    /// Notifications come to this phone from now on, for whoever is signed in. (Signing out ends it: the server forgets the phone with the session.)
    pub(super) fn net_phone(&mut self) { if self.net.ready && !self.phone.is_empty() { let lang = if self.lang == crate::say::Lang::Thai { "th" } else { "en" }; let b = json!({ "token": self.phone, "platform": "ios", "lang": lang }); self.call(Want::Quiet, "POST", "/api/push/devices", Some(b)); } }
    fn stories_again(&mut self) { self.call(Want::Stories, "GET", "/api/stories/feed", None); }
    /// Home again: what happened since is there, unless it was looked at just now.
    pub(super) fn net_again(&mut self) { if self.net.ready && !self.net.homing && self.now() - self.net.fresh > 20_000 { self.net_fresh(); } }
    pub(super) fn net_fresh(&mut self) { if !self.net.on() { return; } self.net.fresh = self.now(); self.net.end = false; self.stories_again(); if self.net.plain { self.posts_one_by_one(); } else if !self.net.older { self.net.older = true; self.call(Want::Feed { older: false }, "GET", "/api/feed", None); } }
    pub(super) fn net_more(&mut self) { if !self.net.on() || self.net.older || self.net.end || self.net.plain { return; } if let Some(p) = self.house.posts.iter().filter(|p| theirs(&p.id) && self.feeds(p)).min_by_key(|p| p.when) { let id = p.id.clone(); self.net.older = true; self.call(Want::Feed { older: true }, "GET", &format!("/api/feed?before={id}"), None); } }
    /// A server that has no feed yet: what a few friends posted, each asked for by themselves.
    fn posts_one_by_one(&mut self) { let mut who: Vec<usize> = (0..self.house.rooms.len()).filter(|i| *i == 0 || self.house.rooms[*i].bond == Bond::Friend).collect(); who.sort_by_key(|i| if *i == 0 { i64::MIN } else { -self.last_at(To::One(*i)) }); for i in who.into_iter().take(12) { let id = self.house.rooms[i].id.clone(); self.call(Want::Posts, "GET", &format!("/api/users/{id}/posts"), None); } }
    pub(super) fn post_in(&mut self, v: &Value) { self.posts(std::slice::from_ref(v), false); }
    pub(super) fn posts(&mut self, list: &[Value], fresh: bool) {
        // a like that is still on its way is not in this list yet
        let pressed: HashSet<String> = self.net.waiting.values().filter_map(|w| if let Want::Like { id, .. } = w { Some(id.clone()) } else { None }).collect();
        let mut last = i64::MAX; let mut seen = HashSet::new();
        for v in list { let i = self.meet(&v["author"]); let id = s(v, "id"); seen.insert(id.to_string()); last = last.min(n(v, "createdAt")); let liked = v["likedByMe"].as_bool().unwrap_or(false);
            // a server that does not say who: you know about yourself
            let crew = if v["crew"].is_null() { String::new() } else { self.crew_lite(&v["crew"]); s(&v["crew"], "id").to_string() }; let pinned = v["pinned"].as_bool() == Some(true);
            let hearts = if v["likers"].is_array() { all(v, "likers").iter().map(|u| { let i = self.meet(u); self.house.rooms[i].id.clone() }).collect() } else if liked { vec![self.house.rooms[0].id.clone()] } else { vec![] };
            let p = Post { hearts, id: id.into(), by: self.house.rooms[i].id.clone(), text: words::plain(s(v, "caption")), raw: words::kept(s(v, "caption")), photos: all(v, "media").iter().map(|m| upload(m, 960)).collect(), when: n(v, "createdAt"), ago: 0, likes: n(v, "likeCount") as u32, liked, said: n(v, "commentCount") as u32, notes: vec![], crew, pinned, hang: s(v, "hang").into(), edited: n(v, "editedAt"), friends: v["friends"].as_bool() == Some(true), hidden: v["hidden"].as_bool() == Some(true) };
            // one of yours that got there, though its answer was lost
            if let Some(name) = self.named(std::slice::from_ref(v)).into_iter().next() && let Some(k) = self.house.posts.iter().position(|o| o.id == name) { self.it_is_out(k, v); }
            match self.house.posts.iter_mut().find(|o| o.id == p.id) { Some(o) => { let notes = std::mem::take(&mut o.notes); let mut p = Post { notes, ..p }; if self.quill.was.contains_key(&p.id) { /* what you changed in it is on its way */ (p.text, p.raw, p.photos, p.hang, p.friends, p.edited) = (std::mem::take(&mut o.text), std::mem::take(&mut o.raw), std::mem::take(&mut o.photos), std::mem::take(&mut o.hang), o.friends, o.edited); } if pressed.contains(&p.id) { (p.liked, p.likes, p.hearts) = (o.liked, o.likes, std::mem::take(&mut o.hearts)); } *o = p; } None => self.house.posts.push(p) } }
        // taken away since
        if fresh && !list.is_empty() { let feeds: Vec<bool> = self.house.posts.iter().map(|p| self.feeds(p)).collect(); let mut k = 0; self.house.posts.retain(|p| { k += 1; !feeds[k - 1] || !theirs(&p.id) || p.when < last || seen.contains(&p.id) }); } self.asks.push(Ask::Save);
    }
    /// `whole`: all there are for you; else those of one person, whom you went to see.
    fn stories(&mut self, feed: &[Value], whole: bool) {
        let mut v: Vec<Story> = self.house.stories.iter().filter(|k| !theirs(&k.id) || !whole || self.rests_id(&k.by)).cloned().collect(); if !whole { for f in feed { if let Some(r) = self.house.rooms.get(n(f, "at") as usize) { v.retain(|k| k.by != r.id || !theirs(&k.id)); } } }
        for f in feed { let i = if whole { self.meet(&f["user"]) } else { (n(f, "at") as usize).min(self.house.rooms.len() - 1) }; for k in all(f, "stories") { let mut k = self.tale_is(k, i); if let Some(o) = self.house.stories.iter().find(|o| o.id == k.id) { k.seen |= o.seen; if k.crews.is_empty() { k.crews = o.crews.clone(); } } v.retain(|o| o.id != k.id); v.push(k); } }
        let there: HashSet<String> = feed.iter().flat_map(|f| self.named(all(f, "stories"))).collect(); v.retain(|k| !there.contains(&k.id));
        // what is up in a crew is not among these when it is for that crew alone
        let more: Vec<Story> = self.house.stories.iter().filter(|k| theirs(&k.id) && !k.crews.is_empty() && !v.iter().any(|o| o.id == k.id)).map(|k| Story { apart: true, ..k.clone() }).collect(); v.extend(more);
        // not while one is being looked at: they are known by their number
        if self.over.is_none() { self.house.stories = v; self.asks.push(Ask::Save); } else { self.net.fresh = 0; }
    }
    /// A story of the server's, put up by whoever lives in room `i`.
    pub(super) fn tale_is(&self, k: &Value, i: usize) -> Story {
        let id = s(k, "id").to_string(); let lays = tale_lay::lays_in(&k["overlay"]); let [text, raw] = tale_lay::told(&lays); let mid = !lays.is_empty() && lays.iter().all(|l| l.words() && l.plate == "none" && (0.3..0.66).contains(&l.y));
        // a film is known by the picture it came with; one from before they had any stands for itself, and the shell takes a picture out of it
        let photo = if s(k, "kind") == "video" { let (m, film) = (&k["media"], s(&k["media"], "url")); let still = upload(&k["still"], 1280); let still = if still.is_empty() && !film.is_empty() { let (w, h) = (n(m, "width"), n(m, "height")); format!("{film}#{:.4}", if w > 0 && h > 0 { w as f32 / h as f32 } else { 9.0 / 16.0 }) } else { still }; if film.is_empty() { still } else { super::clip::moving(&still, m["seconds"].as_f64().unwrap_or(0.0) as f32, film) } } else { upload(&k["media"], 1280) }; let photo = Some(photo).filter(|p| !p.is_empty());
        let look = id.bytes().fold(0usize, |a, b| a * 31 % 9973 + b as usize) % PLACES; let crews = all(k, "crews").iter().filter_map(|c| c.as_str().map(String::from)).collect();
        Story { seen: i == 0 || k["seen"].as_bool().unwrap_or(false), id, by: self.house.rooms[i].id.clone(), photo, text, raw, lays, wash: s(k, "background").into(), eyes: n(k, "viewCount").max(0) as u32, look: look as u8, when: n(k, "createdAt"), ago: 0, mid, crews, apart: k["friends"].as_bool() == Some(false) }
    }
    pub(super) fn net_saw(&mut self, id: &str) { if self.net.on() && theirs(id) { self.call(Want::Quiet, "POST", &format!("/api/stories/{id}/view"), None); } }
    pub(super) fn net_story(&mut self, k: &Story) { if self.net.on() { self.story_out(k.id.clone(), vec![]); } }
    /// A story goes out: first what it stands on, a film before the picture of it, and then the story itself. What is there already does not go up again.
    fn story_out(&mut self, id: String, mut got: Vec<String>) {
        let Some(k) = self.house.stories.iter().find(|k| k.id == id).cloned() else { return }; let key = k.photo.clone().unwrap_or_else(|| format!("scene/{}", WORLDS[k.look as usize % PLACES].id)); let still = super::clip::place(&key).to_string(); let film = super::clip::film(&key).map(|f| f.1.to_string()).filter(|f| { let l = f.to_ascii_lowercase(); l.ends_with(".mp4") || l.starts_with("/media/") && !l.ends_with(".gif") }); let mut need: Vec<String> = film.clone().into_iter().collect(); if film.as_ref() != Some(&still) { need.push(if still.starts_with("/media/") { still } else { key.clone() }); }
        while let Some(one) = need.get(got.len()).cloned() { if one.starts_with("/media/") { got.push(address(&one).into()); } else if let Some(up) = self.quill.up.get(super::clip::place(&one)).cloned() { got.push(up); } else { return self.put_up(Want::StoryUp { id, key: super::clip::place(&one).into(), got }, "story", &one); } }
        let font = self.dressy(0).and_then(|o| self.cloth(&o).face).and_then(words::face_name); let mut b = json!({ "kind": if film.is_some() { "video" } else { "image" }, "uploadId": got.first(), "overlay": { "layers": tale_lay::lays_out(&self.lays_on(&k), k.photo.is_some(), font) }, "nonce": id }); if let Some(s) = got.get(1) { b["still"] = json!(s); } if !k.crews.is_empty() { b["crews"] = json!(k.crews); b["friends"] = json!(!k.apart); } self.call(Want::Story(id), "POST", "/api/stories", Some(b));
    }
    fn forget_tale(&mut self, id: &str) { let Some(p) = self.house.stories.iter().find(|k| k.id == id).and_then(|k| k.photo.clone()) else { return }; self.quill.up.remove(super::clip::place(&p)); if let Some((_, f)) = super::clip::film(&p) { self.quill.up.remove(f); } }
    /// Which of the things that wait here are in this list by now, under the name they went out with. Nothing else is a sign of it: two
    /// photos without a word look the same from here. (While one is still on its way its answer says so.)
    fn named(&self, list: &[Value]) -> HashSet<String> { list.iter().map(|v| s(v, "nonce")).filter(|n| !n.is_empty() && !self.net.going(n)).map(String::from).collect() }
    /// A post goes out, or what was changed in one that is out: first the pictures the server does not have, one after the other, and then the post itself.
    pub(super) fn net_post(&mut self, p: &Post) { if !self.net.on() { return; } if self.net.going(&p.id) { self.quill.more.insert(p.id.clone()); return; } self.post_out(p.id.clone(), p.photos.clone(), vec![], vec![]); }
    fn post_out(&mut self, id: String, mut left: Vec<String>, mut got: Vec<String>, mut stills: Vec<(String, String)>) {
        let Some(p) = self.house.posts.iter().find(|p| p.id == id).cloned() else { return };
        while !left.is_empty() {
            // one that hangs there already is known by its address, and one that got there when this was tried before does not go up again
            let key = left.remove(0); if key.starts_with("/media/") { got.push(address(&key).into()); continue; } let there = |a: &App, k: &str| a.quill.up.get(k).cloned(); let place = super::clip::place(&key).to_string();
            // a clip goes up as two: the film, and then the picture of it
            if let Some((_, f)) = super::clip::film(&key).filter(|f| f.1.ends_with(".mp4")) { let f = f.to_string(); left.insert(0, place); match there(self, &f) { Some(n) => { stills.push((n.clone(), String::new())); got.push(n); continue; } None => return self.put_up(Want::PostUp { id, key: f.clone(), left, got, stills, film: true }, "post", &f) } }
            match there(self, &place) { Some(n) => if let Some(o) = stills.last_mut().filter(|o| o.1.is_empty()) { o.1 = n; } else { got.push(n); }, None => return self.put_up(Want::PostUp { id, key: place, left, got, stills, film: false }, "post", &key) }
        }
        let mut b = json!({ "caption": if p.raw.is_empty() { &p.text } else { &p.raw }, "uploadIds": got }); if !stills.is_empty() { b["stills"] = Value::Object(stills.into_iter().map(|(a, b)| (a, json!(b))).collect()); } if p.crew.is_empty() { b["friends"] = json!(p.friends); }
        if theirs(&id) { b["hang"] = if p.hang.is_empty() { Value::Null } else { json!(p.hang) }; return self.call(Want::Changed(id.clone()), "PATCH", &format!("/api/posts/{id}"), Some(b)); }
        if !p.hang.is_empty() { b["hang"] = json!(p.hang); } b["nonce"] = json!(id); let path = if p.crew.is_empty() { "/api/posts".to_string() } else { format!("/api/crews/{}/posts", p.crew) }; self.call(Want::Post(id), "POST", &path, Some(b));
    }
    /// The server has it, and calls it something else: whatever is open on it stays open.
    fn it_is_out(&mut self, k: usize, v: &Value) {
        let new = s(v, "id").to_string(); let p = self.house.posts[k].clone(); self.forget_ups(&p); self.quill.tries.remove(&p.id); self.post_is(&p.id, &new); if let Some(k) = self.house.posts.iter().position(|p| p.id == new) { self.same_pictures(k, v); }
        // what was said under it meanwhile goes after it
        let to = self.under_post(&new); self.net.stumbled.remove(&to); self.pump(to);
    }
    /// Its pictures are the server's from now on, and until those are here they are shown as they were made.
    fn same_pictures(&mut self, k: usize, v: &Value) {
        // (what went up for it is its own: another post with the same photo sends one of its own)
        let p = self.house.posts[k].clone(); self.forget_ups(&p); let keys: Vec<String> = all(v, "media").iter().map(|m| upload(m, 960)).collect(); let p = &mut self.house.posts[k]; if keys.len() != p.photos.len() || keys.iter().any(String::is_empty) { return; } for (new, old) in keys.iter().zip(&p.photos) { if !old.starts_with("/media/") { self.quill.twin.insert(new.clone(), old.clone()); } } p.photos = keys;
    }
    pub(super) fn forget_ups(&mut self, p: &Post) { for k in &p.photos { self.quill.up.remove(super::clip::place(k)); if let Some((_, f)) = super::clip::film(k) { self.quill.up.remove(f); } } }
    /// How far a post is on its way up: which of its pictures goes now, of how many, and how much of all of it is there.
    pub(super) fn climbed(&self, id: &str) -> Option<(usize, usize, f32)> {
        let (n, got) = self.net.waiting.iter().find_map(|(n, w)| if let Want::PostUp { id: i, got, stills, .. } = w && i == id { Some((*n, got.len() - usize::from(stills.last().is_some_and(|o| o.1.is_empty())))) } else { None })?; let all = self.house.posts.iter().find(|p| p.id == id)?.photos.len().max(1); Some(((got + 1).min(all), all, ((got as f32 + self.quill.parts.get(&n).copied().unwrap_or(0.0)) / all as f32).min(1.0)))
    }
    /// It did not get there and nobody is to blame: it is tried again by itself, a little later every time.
    pub(super) fn try_later(&mut self, id: &str) { let n = self.quill.tries.get(id).map_or(0, |t| t.0); self.quill.tries.insert(id.into(), (n + 1, self.now() + AGAIN[n.min(AGAIN.len() - 1)])); }
    /// Posts and stories that wait for that. `all`: the line is open again, and with it every one of the last hour goes.
    fn once_more(&mut self, all: bool) {
        let now = self.now(); let me = self.house.rooms[0].id.clone(); if !all && self.quill.tries.is_empty() { return; } let h = &self.house; let due = |id: &str, by: &str, when: i64| *by == me && !theirs(id) && now - when < HOUR && !self.net.refused.contains_key(id) && !self.net.going(id) && (all || self.quill.tries.get(id).is_some_and(|t| now >= t.1));
        let v: Vec<account::About> = h.posts.iter().enumerate().filter(|(_, p)| due(&p.id, &p.by, p.when)).map(|(k, _)| account::About::Post(k)).chain(h.stories.iter().enumerate().filter(|(_, s)| due(&s.id, &s.by, s.when)).map(|(k, _)| account::About::Story(k))).collect(); for a in v { self.send_again(a); }
    }
    /// Will it go out by itself?
    pub(super) fn goes_again(&self, id: &str, when: i64) -> bool { self.net.on() && self.quill.tries.contains_key(id) && !self.net.refused.contains_key(id) && self.now() - when < HOUR }
    /// Puts you first among those who liked it, or takes you out.
    pub(super) fn heart(&mut self, id: &str, liked: bool) { let me = self.house.rooms[0].id.clone(); if let Some(p) = self.house.posts.iter_mut().find(|p| p.id == id) { p.hearts.retain(|h| *h != me); if liked { p.hearts.insert(0, me); } } }
    pub(super) fn net_like(&mut self, id: &str, liked: bool) { self.heart(id, liked); if self.net.on() && theirs(id) { self.call(Want::Like { id: id.into(), liked }, if liked { "PUT" } else { "DELETE" }, &format!("/api/posts/{id}/like"), None); } }
    /// What was said under a post that is opened, as it is now.
    pub(super) fn net_under(&mut self, to: To) { self.ask_talk(to, false); }
    /// Was more said before what is here?
    pub(super) fn net_before(&self, to: To) -> bool { self.net.on() && !self.net.whole.contains(&to) && self.house.under(to).is_some_and(|k| { let p = &self.house.posts[k]; p.said as usize > p.notes.len() && p.notes.iter().any(|m| theirs(&m.id)) }) }
    /// Once for every post that is looked at, and not for one that is only passed.
    pub(super) fn net_glance(&mut self, id: &str) { if self.net.on() && theirs(id) && self.net.glanced.insert(id.into()) { let to = self.under_post(id); self.net_under(to); } }

    /// Keeps the line open, and reads what is waiting, a few at a time.
    /// The line does not come up, but the server answers: some networks let nothing through but ordinary requests.
    fn no_line(&self) -> bool { !self.net.line && self.net.down > 0 && self.now() - self.net.down > 6_000 && self.net.homed > 0 && self.net.answers }
    /// Asks for what the line would have said, every few seconds, for as long as there is none; and for a conversation that is open and did not come.
    fn ask_instead(&mut self, now: i64) {
        if self.net.homed == 0 || now < self.net.poll { return; } let none = !self.net.line && self.net.down > 0 && now - self.net.down > 6_000; self.net.poll = now + if none && !self.net.answers { 40_000 } else if none { 8_000 } else { 4_000 };
        for to in [self.pop, self.chat].into_iter().flatten().collect::<Vec<_>>() { if none || self.not_here(to) { if self.chat_of(to).is_some() { self.ask_talk(to, false); } } }
        if none && let Some(to) = self.whom("note") { self.net_under(to); }
        // no line will say more than the first screen did about a conversation somebody came for
        if none { self.go_on(); if now - self.net.homed > 30_000 { self.go_home(false); } if self.net.answers { self.out_again(); } }
    }
    /// Something was said there, and it is not here yet.
    pub(super) fn not_here(&self, to: To) -> bool { self.net.on() && self.last_at(to) > 0 && !self.net.whole.contains(&to) && !self.house.talk(to).iter().any(|m| theirs(&m.id)) }
    pub(super) fn net_tick(&mut self) {
        self.close_gaps(); self.rest_tick(); let now = self.now(); if !self.net.on() || now == 0 { return; }
        if !self.net.started { if now >= self.net.retry { self.net.started = true; self.net.me = self.house.rooms[0].id.clone(); if self.net.old { self.call(Want::Me, "GET", "/api/me", None); } else { self.go_home(true); } } return; }
        if !self.net.nobody.is_empty() && !self.net.waiting.values().any(|w| matches!(w, Want::Bond { .. })) && let Some(i) = self.net.nobody.pop_front() { self.net_bond(i, Bond::Asks); }
        self.ask_instead(now); self.card_tick(); self.others_turn(now); if self.net.owing.is_some_and(|t| now >= t) { self.net.owing = Some(now + 30_000); self.take_all_back(); } if !matches!(&self.over, Some(over::Over::Desk(d)) if *d == ANYWAY) && let Some(k) = self.net.again.take() { self.answered(k.want, 400, &k.said); self.tidy(); }
        if self.net.line {
            if now - self.net.last > 80_000 { self.asks.push(Ask::Socket { on: false }); return self.socket(false); }
            if now >= self.net.ping { self.net.ping = now + 30_000; self.asks.push(Ask::Tell { text: "ping".into() }); }
        } else if now >= self.net.retry && self.net.retry > 0 { self.open_line(); }
        let due: Vec<To> = self.net.stumbled.iter().filter(|s| now >= s.1.1).map(|s| *s.0).collect(); for to in due { self.pump(to); }
        if !self.net.ready && !self.no_line() { return; } self.once_more(false);
        while self.net.reading.len() < 4 && let Some(to) = self.net.queue.pop_front() { self.ask_talk(to, false); }
        self.recall_tick(now); if self.net.seek > 0 && now >= self.net.seek { self.net.seek = 0; let q = self.text("find").trim().trim_start_matches('@').to_string(); if q.chars().count() >= 2 { self.call(Want::Found, "GET", &format!("/api/users/search?q={}", encode(&q)), None); } }
        let u = self.seen_on(now); let c = self.stands_in(); let p = self.open_post().filter(|p| theirs(p)).unwrap_or_default(); let at = format!("{u}|{c}|{p}"); let of = |t: &str| if t.is_empty() { Value::Null } else { json!(t) }; if at != self.net.visiting && (at != "||" || !self.net.visiting.is_empty()) && self.op("VISIT", json!({ "u": of(&u), "c": of(&c), "p": of(&p) })) { self.net.visiting = at; } self.crew_tick(now);
        if self.front && !self.net.homing && self.place == Place::Feed && self.over.is_none() && now - self.net.fresh > 180_000 { self.net_fresh(); }
    }
    /// When a conversation was last said something in, as far as anybody knows.
    pub(super) fn last_at(&self, to: To) -> i64 { let l = match to { To::One(i) => self.house.rooms[i].last, To::Many(g) => self.house.groups[g].last, To::Under(_) => 0 }; self.house.talk(to).last().map_or(0, |m| m.when).max(l) }
    /// What was still being sent when the app was closed did not get there.
    pub(super) fn net_wake(&mut self) {
        self.net.looks = self.house.rooms.iter().enumerate().filter(|r| r.1.chat.is_some()).map(|(i, r)| (To::One(i), Some(r.look.clone()))).chain(self.house.groups.iter().enumerate().map(|(g, k)| (To::Many(g), Some(k.look.clone())))).collect();
        for r in &mut self.house.rooms { for m in &mut r.talk { if m.me && !m.note && !theirs(&m.id) { m.state = State::Failed; } } } for m in self.house.groups.iter_mut().flat_map(|g| &mut g.talk).chain(self.house.posts.iter_mut().flat_map(|p| &mut p.notes)) { if m.me && !m.note && !theirs(&m.id) { m.state = State::Failed; } }
    }
}
pub(super) fn css(c: [f32; 4]) -> String { let b = |v: f32| (v * 255.0).round() as u8; format!("#{:02x}{:02x}{:02x}", b(c[0]), b(c[1]), b(c[2])) }
fn bond(t: &str) -> Bond { match t { "friend" => Bond::Friend, "pending_in" => Bond::Asks, "pending_out" => Bond::Asked, "blocked" => Bond::Blocked, _ => Bond::None } }
/// When something was made: the server's names begin with it.
pub(super) fn born(id: &str) -> i64 { let hex: String = id.chars().filter(|c| *c != '-').take(12).collect(); if hex.len() == 12 { i64::from_str_radix(&hex, 16).unwrap_or(0) } else { 0 } }
fn marked(m: &mut Msg, e: &str, me: bool, put: bool) {
    let k = m.marks.iter().position(|x| x.e == e);
    match (k, put) { (Some(k), true) => if !me || !m.marks[k].me { m.marks[k].n += 1; m.marks[k].me |= me; }, (None, true) => m.marks.push(Mark { e: e.into(), n: 1, me }), (Some(k), false) => if !me || m.marks[k].me { m.marks[k].n = m.marks[k].n.saturating_sub(1); if me { m.marks[k].me = false; } if m.marks[k].n == 0 { m.marks.remove(k); } }, _ => {} }
}
/// The same of a profile, unless it was put away in the app before this one (`what`). Only you are still told what it says, and it is not on your page either.
fn shown<'a>(p: &'a Value, k: &str, what: &str) -> &'a str { if p["away"][what].is_null() { s(p, k) } else { "" } }
/// A page for somebody who never dressed one here: the place they chose on the web, their name, their face, what they wrote.
fn page_from(id: &str, name: &str, p: &Value) -> Page {
    let k = lot(id); let film = s(&p["theme"]["bg"], "video"); let t = &p["theme"];
    // (the film they had behind it; else one of ours among the pictures they put up. Nothing of either: no film, unless they made a page of their own around something else)
    let named = |url: &str| { let f = url.rsplit('/').next().unwrap_or(""); let f = f.split('.').next().unwrap_or(""); WORLDS[..PLAIN].iter().find(|w| url.contains("/scenes/") && w.id == f) }; let old = made_before(t);
    let own = named(film).or_else(|| all(t, "blocks").iter().filter(|b| b["hidden"] != true).flat_map(|b| all(b, "images")).find_map(|i| named(s(i, "url")))); let bare = own.is_none() && old.is_none();
    let world = own.unwrap_or(&WORLDS[if bare { PLAIN } else { k % PLACES }]).id.to_string();
    let at = |x: f32, y: f32, w: f32, r: f32| Spot { x, y, w, r }; let mut things = vec![]; let mut put = |what: What, tall: Spot, wide: Spot| { let id = things.len() as u32 + 1; things.push(Thing { id, what, tall, wide: Some(wide) }); };
    let face = media(s(p, "avatarUrl"), 640, None); let latin = name.is_ascii(); let font = letters_of(s(t, "headingFont"), s(t, "font")); let has = !face.is_empty(); /* a short name is not blown up to the width of a long one */ let long = name.chars().count() as f32;
    let (bio, mood) = (plain(shown(p, "bio", "about")), [s(p, "mood"), s(p, "pronouns")].into_iter().map(plain).find(|t| !t.is_empty()).unwrap_or_default()); let bio: String = bio.chars().take(260).collect(); let song = plain(shown(p, "songTitle", "song"));
    // whoever chose nothing: their face, their name and what they wrote, one under the other
    if bare {
        let word = What::Word { text: name.into(), font: "inter-700".into(), of: Stuff::Milk, colour: 0 }; let w = (long * 30.0 + 24.0).min(320.0); let mut y = if has { 210.0 } else { 300.0 };
        if has { put(What::Photo { key: face.clone(), of: Stuff::Round }, at(195.0, y, 148.0, 0.0), at(405.0, y - 20.0, 168.0, 0.0)); y += 128.0; }
        put(word, at(195.0, y, w, 0.0), at(405.0, y, w * 1.25, 0.0)); y += 92.0;
        if !bio.is_empty() || !mood.is_empty() { put(What::Note { title: mood, text: bio, of: Stuff::Glass }, at(195.0, y + 20.0, 320.0, 0.0), at(405.0, y + 20.0, 360.0, 0.0)); y += 130.0; }
        if !song.is_empty() { put(What::Song { title: song, by: name.into(), key: face }, at(195.0, y, 300.0, 0.0), at(405.0, y, 320.0, 0.0)); }
        return Page { world, things, old: Some(crate::page::Old { ink: [1.0; 3], own: OWN[k % OWN.len()] }) };
    }
    let of = [Stuff::Chrome, Stuff::Pearl, Stuff::Gold, Stuff::Foil][k / 11 % 4]; let long = long * 62.0 + 20.0;
    if has { put(What::Photo { key: face.clone(), of: Stuff::Paper }, at(150.0, 350.0, 210.0, -0.06), at(240.0, 400.0, 250.0, -0.05)); }
    put(What::Word { text: name.into(), font: font.into(), of, colour: 0 }, at(195.0, 165.0, 318f32.min(long), 0.0), if latin { at(300.0, 140.0, 470f32.min(long * 1.1), 0.0) } else { at(300.0, 170.0, 380f32.min(long * 0.9), 0.0) });
    if !bio.is_empty() || !mood.is_empty() { put(What::Note { title: mood, text: bio, of: if old.is_some() { Stuff::Smoke } else { Stuff::Glass } }, at(195.0, 610.0, 320.0, 0.0), at(610.0, 330.0, 300.0, 0.0)); }
    if !song.is_empty() { put(What::Song { title: song, by: name.into(), key: face }, at(195.0, 740.0, 300.0, 0.0), at(610.0, 520.0, 290.0, 0.0)); }
    Page { world, things, old }
}
/// Whoever chose something of their own in the app before this one: a film, a picture, or where everything stood.
fn made_before(t: &Value) -> Option<crate::page::Old> {
    if t["free"].is_null() && ["video", "image", "gradient"].iter().all(|k| t["bg"][k].is_null()) { return None; }
    let c = |k: &str| crate::words::colour(s(t, k)); let own = c("accent").or(c("link"))?; Some(crate::page::Old { ink: c("link").or(c("text")).unwrap_or([1.0; 3]), own })
}
/// The letters that came with the app, for those one could choose from a longer list before. worker/door/person.ts (`lettersOf`) says the same.
fn letters_of(head: &str, all: &str) -> &'static str {
    let one = |f: &str| Some(match f {
        "pirata" | "grenze" | "jacquard" => "pirata", "unifraktur" | "gothic" => "unifraktur", "bodoni" | "dmserif" | "abril" | "playfair" | "cinzel" | "italiana" => "bodoni", "imfell" | "cormorant" | "serif" | "times" => "gelasio-400i",
        "anton" | "bebas" | "archivo" | "impact" | "rubikmono" | "blackops" | "stencil" | "bungee" | "bungeeshade" | "shrikhand" | "monoton" => "anton", "greatvibes" | "sacramento" | "parisienne" | "pinyon" | "lobster" | "yellowtail" | "dancing" | "script" => "greatvibes",
        "silkscreen" | "vt323" | "pixelify" | "dotgothic" | "tiny5" | "jersey" | "pixel" | "press" => "silkscreen", "specialelite" | "courierprime" | "cutive" | "majormono" | "mono" => "elite", "michroma" | "audiowide" | "syncopate" | "megrim" | "wallpoet" | "y2k" => "michroma",
        "sniglet" | "chewy" | "gochi" | "mochiy" | "cherrybomb" | "luckiest" | "bubble" => "sniglet", "hachimaru" => "hachi", "marker" | "creepster" | "nosifer" | "eater" | "butcherman" | "glitch" | "wetpaint" | "spray" | "dirt" => "marker", "comic" => "comic-700", "verdana" => "dejavu-700", "" => return None, _ => "inter-700",
    }); one(head).or_else(|| one(all)).unwrap_or("inter-700")
}
