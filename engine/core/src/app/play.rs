//! What stands on the pages of an older web and does something: the player, the poll, the calendar, the guestbook, the phone's
//! keys. A page names a thing (`data-go`, `data-act`, `data-if`, `@words` in docs/eras/*.html) and here is what it means. What a
//! name leads to is always something real; where there is nothing, `holds` says so and the page closes over the place.
use super::{over::Over, shelf::Shelf, *};
use crate::{board::{Board, What as Put}, data::Song};

/// Pressing it does this, on the page that is open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed { /// the song of the page: start or stop it, from the top, from somewhere (in hundredths)
    Play, Again, From(u8), /// it is on another site: go there
    Listen, /// closes a window of the page
    Close(usize), Talk, /// write on it, the phone's own way: the same key again is the next letter
    Key(char), Shelf(Shelf), Sign, /// take this one out of the guestbook, counted as the sheet shows them
    Unsign(usize), Vote(u8), /// back to the top
    Top, To(&'static str), /// what they wrote, this text of the page first
    Read(&'static str), /// a photo of the page, large, by the number of what is drawn
    Photo(usize), Share, Attach, Month(i32), Cancel, /// a key of the remote of the light
    Lamp(super::lamp::Key) }

/// None of it is saved.
#[derive(Default)]
pub(super) struct Play { /// whose song it is
    pub who: Option<usize>, /// somebody pressed play, so the next page may start by itself. Stopping takes it back
    pub loud: bool, /// it was asked for and cannot be heard yet: for how long
    pub wait: Option<f32>, /// the key pressed last, which of its letters, and when
    key: Option<(char, usize, f32)>, /// how many months from this one a calendar shows
    pub month: i32, /// what lay under a photo that was opened from it
    pub under: Option<Over> }

/// What each key of the phones writes. 2001 had letters, 2009 kana; the last ones are whole faces.
const KEYS: &[(char, &[&str])] = &[
    ('1', &[".", ",", "?", "!", "1"]), ('2', &["a", "b", "c", "2"]), ('3', &["d", "e", "f", "3"]), ('4', &["g", "h", "i", "4"]), ('5', &["j", "k", "l", "5"]), ('6', &["m", "n", "o", "6"]), ('7', &["p", "q", "r", "s", "7"]), ('8', &["t", "u", "v", "8"]), ('9', &["w", "x", "y", "z", "9"]), ('0', &[" ", "0"]),
    ('あ', &["あ", "い", "う", "え", "お", "1"]), ('か', &["か", "き", "く", "け", "こ", "2"]), ('さ', &["さ", "し", "す", "せ", "そ", "3"]), ('た', &["た", "ち", "つ", "て", "と", "4"]), ('な', &["な", "に", "ぬ", "ね", "の", "5"]), ('は', &["は", "ひ", "ふ", "へ", "ほ", "6"]), ('ま', &["ま", "み", "む", "め", "も", "7"]), ('や', &["や", "ゆ", "よ", "8"]), ('ら', &["ら", "り", "る", "れ", "ろ", "9"]), ('わ', &["わ", "を", "ん", "ー", "0"]),
    ('☺', &["☺", "♥", "♪", "★", "☹"]), ('♥', &["♥"]), ('絵', &["♡", "☆", "♪", "♥", "★"]), ('顔', &["(≧▽≦)", "(;_;)", "orz", "(^_^)v", "(>_<)"]) ];
/// How long the same key goes on with the same letter.
const AGAIN: f32 = 1.1;
/// Seconds until a song that was asked for is said to be on its way, and how.
const SLOW: f32 = 2.0; const COMING: &str = "กำลังโหลดเพลง";
/// How a vote is written in the guestbook: it is the one thing everybody on the server can read and only friends can write.
pub(super) const VOTE: &str = "☑ ";

/// Is this a sound itself, and not a page that has one on it? Ours, one that came with the app, or an address that ends like a sound does.
pub(super) fn plays(url: &str) -> bool {
    let u = url.split(['?', '#']).next().unwrap_or_default().to_ascii_lowercase(); let ours = u.strip_prefix(HOME).unwrap_or(&u);
    ours.starts_with("/media/") || ours.starts_with("song/") || ours.starts_with("my-") || (web(&u) && [".mp3", ".m4a", ".aac", ".wav", ".mp4", ".flac"].iter().any(|e| u.ends_with(e)))
}
fn web(u: &str) -> bool { u.starts_with("https://") || u.starts_with("http://") }
/// Whose site an address leads to, as it is, so that nobody is sent anywhere else than it says.
fn site(url: &str) -> Option<String> {
    let u = url.to_ascii_lowercase(); if !web(&u) { return None; } let h = u.split_once("://")?.1.split(['/', '?', '#', '\\']).next()?.rsplit('@').next()?; let h = h.strip_prefix("www.").unwrap_or(h); (h.contains('.') && h.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))).then(|| h.to_string())
}
/// Does an address lead to something to listen to? A sound itself, or one song, list or film where people keep those; not the front page of such a place.
pub(super) fn a_song(url: &str) -> bool {
    if plays(url) { return true; } let Some(h) = site(url) else { return false }; let u = url.split_once("://").map_or("", |u| u.1); let path = u.split_once('/').map_or("", |p| p.1); let deep = path.split(['?', '#']).next().unwrap_or("").split('/').filter(|p| !p.is_empty()).count(); let on = |d: &str| h == d || h.strip_suffix(d).is_some_and(|h| h.ends_with('.'));
    if on("youtu.be") || on("spotify.link") || h == "on.soundcloud.com" { return deep >= 1; } if on("youtube.com") { return ["watch?", "shorts/", "live/", "playlist?", "embed/"].iter().any(|p| path.starts_with(p) && path.len() > p.len() + 2); }
    if on("spotify.com") || on("soundcloud.com") || on("bandcamp.com") || on("music.apple.com") || on("joox.com") || on("tidal.com") || on("deezer.com") { return deep >= 2; } if on("ug.coldter.com") || on("vimeo.com") || on("tiktok.com") || on("mixcloud.com") { return deep >= 1; } false
}
pub(super) const HOME: &str = "https://warren.watsocial.net";

impl App {
    /// The song of somebody's page.
    pub(super) fn song_of(&self, i: usize) -> Option<Song> { let r = self.house.rooms.get(i)?; let own = r.era.as_ref().and_then(|e| e.song.as_ref()).filter(|s| !s.url.is_empty()).map(|s| Song { title: s.title.clone(), by: s.by.clone(), url: s.url.clone() }); own.or_else(|| Some(r.song.clone())).filter(|s| plays(&s.url) || site(&s.url).is_some()) }
    /// The same, when it is a sound this app can play itself.
    fn tape(&self, i: usize) -> Option<Song> { self.song_of(i).filter(|s| plays(&s.url)) }
    /// Is the song of this page the one that can be heard?
    fn hears(&self, i: usize) -> bool { self.web.play.who == Some(i) && self.tune.playing && self.song_of(i).is_some_and(|s| s.url == self.tune.url) }
    /// What was written in somebody's guestbook, the newest first. Votes are counted, not shown.
    pub(super) fn book(&self, i: usize) -> impl Iterator<Item = &Note> { self.house.rooms.get(i).into_iter().flat_map(|r| r.book.iter()).filter(|n| !n.text.starts_with(VOTE)) }
    /// What of it hangs on the page: not what of yours never got there, and nothing when it is shut.
    pub(super) fn book_there(&self, i: usize) -> impl Iterator<Item = &Note> { let me = &self.house.rooms[0].id; let shut = self.house.rooms.get(i).is_some_and(|r| r.away.book); self.book(i).filter(move |n| !shut && !(self.net.on() && n.by == *me && !net::theirs(&n.id) && !self.net.going(&n.id))) }
    /// Their posts, the newest first. None on the picture behind a link: it stays as it is until the page is changed, and a post may be
    /// taken down, or kept for friends, long before that.
    pub(super) fn posts_of(&self, i: usize) -> Vec<usize> { let (mut v, till) = (self.posts_by(i), self.house.rooms[i].away.posts); v.retain(|k| self.house.posts[*k].when > till || till == 0); v }
    /// All of them, for looking through your own.
    pub(super) fn posts_by(&self, i: usize) -> Vec<usize> { if self.link.still { return vec![]; } let id = &self.house.rooms[i].id; let mut v: Vec<usize> = (0..self.house.posts.len()).filter(|k| self.house.posts[*k].by == *id && self.house.posts[*k].crew.is_empty()).collect(); v.sort_by_key(|k| -self.house.posts[*k].when); v }
    /// Of your own: it is from before you put the posts of your page away.
    pub(super) fn off_page(&self, k: usize) -> bool { let (me, p) = (&self.house.rooms[0], &self.house.posts[k]); me.away.posts != 0 && p.when <= me.away.posts && p.by == me.id && p.crew.is_empty() }
    /// The answers a poll has on this page, in their owner's words.
    fn answers(&self, i: usize) -> [String; 3] { ["p1", "p2", "p3"].map(|id| self.words_of(i, id)) }
    /// The words called `id` on somebody's page, as they stand.
    pub(super) fn words_of(&self, i: usize, id: &str) -> String { self.house.rooms[i].era.as_ref().and_then(|e| e.words.get(id).cloned()).or_else(|| self.worn(i)?.words.iter().find(|w| w.id == id).map(|w| w.text.clone())).unwrap_or_default() }
    /// How many chose each answer (everybody's latest vote counts), and which one you did.
    pub(super) fn votes(&self, i: usize) -> ([u32; 3], Option<usize>) {
        let all = self.answers(i); let (mut n, mut mine, mut seen) = ([0; 3], None, HashSet::new()); let me = &self.house.rooms[0].id;
        for v in &self.house.rooms[i].book { let Some(t) = v.text.strip_prefix(VOTE) else { continue }; if !seen.insert(&v.by) { continue; } if let Some(k) = all.iter().position(|a| a.trim() == t.trim()) { n[k] += 1; if v.by == *me { mine = Some(k); } } } (n, mine)
    }

    /// Somebody who exists, not one of the sample's people: signed in everybody is, and whoever's link you came by.
    pub(super) fn real(&self, i: usize) -> bool { self.net.on() || self.visitor(i) }
    /// Is there something of theirs in every place of the page? With the one a year was made with there is, and while you dress yours
    /// you have to see where something could be. On all other pages a place nobody filled is not there.
    fn full(&self, i: usize) -> bool { self.born(i) || (i == 0 && self.dressing()) }
    /// Its part was put away: the page closes up there, as where nobody wrote or hung anything.
    fn shelved(&self, i: usize, id: &str) -> bool {
        let Some(y) = self.house.rooms[i].era.as_ref().filter(|e| e.moved.values().any(|m| m.off)).and_then(|e| warren_page::year(&e.id)) else { return false };
        y.slot(id).map(|s| s.part).or_else(|| y.photos.iter().find(|p| p.id == id).map(|p| p.part)).is_some_and(|p| self.part_gone(i, p))
    }
    /// This part, or one it lies on, was put away.
    fn part_gone(&self, i: usize, part: &str) -> bool {
        let Some(e) = self.house.rooms[i].era.as_ref() else { return false }; let Some(y) = warren_page::year(&e.id) else { return false }; let mut at = Some(part); for _ in 0..5 { let Some(p) = at else { break }; if e.moved.get(p).is_some_and(|m| m.off) { return true; } at = y.part(p).and_then(|p| p.up); } false
    }
    /// The nth of what they posted, the newest first.
    pub(super) fn entry(&self, i: usize, n: &str) -> Option<&Post> { self.posts_of(i).get(n.parse::<usize>().ok()?).map(|k| &self.house.posts[*k]) }
    fn wrote(&self, i: usize, id: &str) -> bool { let r = &self.house.rooms[i]; !self.shelved(i, id) && match r.era.as_ref().and_then(|e| e.words.get(id)) { Some(t) => !t.trim().is_empty(), /* (what they say of themselves everywhere stands there too: era.rs `plainly`) */ None => id == "about" && !(r.bio.is_empty() && r.pronouns.is_empty()) } }
    /// The post, and which of its photos, that fills this place of the wall (`App::posted`).
    fn posted_at(&self, i: usize, id: &str) -> Option<(usize, usize)> { let b = self.worn(i)?; self.posted(i, b).into_iter().find(|(n, _)| matches!(&b.draw[*n].what, Put::Art { id: Some(x), .. } if x == id)).map(|p| p.1) }
    pub(super) fn hangs(&self, i: usize, id: &str) -> bool { !self.shelved(i, id) && (self.house.rooms[i].era.as_ref().and_then(|e| e.photos.get(id)).is_some_and(|k| !k.is_empty()) || self.posted_at(i, id).is_some()) }
    /// Is this so on somebody's page now? The words of `data-if`.
    pub(super) fn holds(&self, i: usize, w: &str) -> bool { self.so(i, w, self.full(i)) }
    /// And is it so for everybody else? What is only there for whoever dresses the page is not.
    pub(super) fn holds_for_others(&self, i: usize, w: &str) -> bool { /* (of your friends others see only those you chose) */ if i == 0 && self.net.on() && let Some(n) = w.strip_prefix("friend:") { return self.chosen().is_some_and(|c| c.len() > n.parse().unwrap_or(usize::MAX)); } self.so(i, w, self.born(i)) }
    fn so(&self, i: usize, w: &str, full: bool) -> bool {
        let friend = self.house.rooms[i].bond == Bond::Friend; let nth = |t: &str| t.parse::<usize>().unwrap_or(usize::MAX);
        match w.split_once(':') {
            Some(("note", n)) => self.book_there(i).nth(nth(n)).is_some(), Some(("voted", n)) => self.votes(i).1 == Some(nth(n)), Some(("shut", g)) => self.web.shut.contains(&(i, nth(g))),
            // a place among friends nobody takes. In the sample house the page keeps those it was made with
            Some(("wrote", id)) => full || self.wrote(i, id), Some(("hung", id)) => full || self.hangs(i, id), Some(("posted", id)) => self.posted_at(i, id).is_some(),
            Some(("lamp", w)) => self.lamp_is(i, w), Some(("friend", n)) => !self.real(i) || self.seats(i).len() > nth(n),
            // what they posted, the newest first, for a year that is a journal: there is such a post, it has a photo, it says something
            Some(("entry", n)) => self.entry(i, n).is_some(), Some(("entrypic", n)) => self.entry(i, n).is_some_and(|p| !p.photos.is_empty()), Some(("entrytext", n)) => self.entry(i, n).is_some_and(|p| !p.text.trim().is_empty()),
            _ => match w {
                "made" => self.born(i), "you" => if i == 0 { self.maker().is_some() } else { !self.visitor(i) && (!self.real(i) || { let v = self.seats(i); !v.is_empty() && !v.contains(&0) }) }, "mine" => i == 0, "theirs" => i != 0, "lamp" => self.lamp_is(i, ""), /* something of its owner's lies there in place of the year's wall */ "behind" => self.house.rooms[i].era.as_ref().is_some_and(|e| !e.ground.is_empty()),
                // nothing on the wall of 2014 yet
                "bare" => !full && !["post", "post2", "post3", "quote"].iter().any(|w| self.wrote(i, w)) && self.house.rooms[i].era.as_ref().is_none_or(|e| !e.photos.keys().any(|k| k != "me")) && self.worn(i).is_none_or(|b| self.posted(i, b).is_empty()), "friend" => i != 0 && friend, "stranger" => i != 0 && !friend, "writes" => i == 0 || friend, "song" => self.song_of(i).is_some(), "tape" => self.tape(i).is_some(), "away" => self.song_of(i).is_some_and(|s| !plays(&s.url)), "playing" => self.hears(i), "real" => self.real(i),
                "post" => self.posts_of(i).iter().any(|k| !self.house.posts[*k].photos.is_empty() || !self.house.posts[*k].text.is_empty()), "narrow" => self.narrow(i), "before" => self.web.play.month < 0, "line" => !self.house.rooms[i].line.is_empty(), "here" => i == 0 || self.house.rooms[i].here, "befriended" => !self.part_gone(i, "friends") && self.tells(i, "@friends").is_none_or(|n| n != "0"), "now" => !self.link.still, /* something waits for whoever looks */ "mail" | "asks" => self.tells(i, if w == "mail" { "@mail" } else { "@asks" }).is_some_and(|n| n != "0"), _ => false }
        }
    }
    /// How much of something there is, 0 to 1. The words of `data-far`.
    pub(super) fn far(&self, i: usize, w: &str) -> f32 {
        match w.split_once(':') { Some(("vote", n)) => { let (v, _) = self.votes(i); v[n.parse::<usize>().unwrap_or(0).min(2)] as f32 / (v.iter().sum::<u32>().max(1)) as f32 } _ => if self.web.play.who == Some(i) && self.tune.length > 0.0 { self.tune.at / self.tune.length } else { 0.0 } }
    }
    /// What the app writes on somebody's page: the words whose names start with @.
    pub(super) fn tells(&self, i: usize, id: &str) -> Option<String> {
        let r = &self.house.rooms[i]; let time = |s: f32| format!("{:02}:{:02}", s as u32 / 60, s as u32 % 60); let many = |n: usize| n.to_string(); let now = when::wall(self.now(), self.tz);
        Some(match id {
            "@said" => r.talk.iter().rev().find(|m| !m.me && !m.note).map(|m| if m.text.is_empty() { self.sent(m).into() } else { m.text.clone() }).or_else(|| Some(r.line.clone()).filter(|l| !l.is_empty())).unwrap_or_else(|| self.tr(if r.last > 0 { "อ่านในแชท" } else { "ยังไม่เคยคุยกัน" }).into()),
            "@bond" => self.tr(self.bonding(i).0).into(), "@line" => r.line.clone(), "@own" => r.name.clone(), "@says" => format!("{} says:", r.name),
            "@where" => format!("{} {}", self.tr("ฟังที่"), self.song_of(i).and_then(|s| site(&s.url)).unwrap_or_default()), "@site" => format!("♪ {}", self.song_of(i).and_then(|s| site(&s.url)).unwrap_or_default()),
            "@song" => self.song_of(i).map(|s| s.title).unwrap_or_default(), "@by" => self.song_of(i).map(|s| s.by).unwrap_or_default(),
            "@at" => time(if self.web.play.who == Some(i) { self.tune.at } else { 0.0 }), "@length" => if self.web.play.who == Some(i) && self.tune.length > 0.0 { time(self.tune.length) } else { "--:--".into() },
            "@book" => many(self.book_there(i).count()), "@shown" => many(self.book_there(i).count().min(self.worn(i).map_or(0, |b| b.guests.len()))), "@count" => format!("{:07}", self.book_there(i).count()), "@sms" => { let n = self.drafts.get(&To::One(i)).map_or(0, |t| t.chars().count()); format!("{}/160", 160 - n % 160) } "@posts" => many(self.posts_of(i).len()),
            // as many as there are: what the server counted, or in the sample house those who are in it
            "@friends" => many(if self.shows_nobody(i) { 0 } else if self.real(i) { (r.many as usize).max(self.circle(i).len()) } else { self.mates(i).len() }),
            // what the first one collected was seen by thousands. A post has the likes it has
            _ if id.starts_with("@entry:") => self.entry(i, &id[7..])?.text.clone(), _ if id.starts_with("@entrysaid:") => { let p = self.entry(i, &id[11..])?; match (p.said as usize).max(p.notes.len()) { 0 => String::new(), 1 => "1 comment".into(), n => format!("{n} comments") } }
            _ if id.starts_with("@entryday:") => { let w = when::wall(self.entry(i, &id[10..])?.when, self.tz); format!("{}, {} {} {}, {}", ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"][w.wd % 7], w.d, ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"][w.m - 1], w.y, when::hm(self.entry(i, &id[10..])?.when, self.tz)) }
            _ if id.starts_with("@notes:") => { if self.born(i) { return None; } self.posted_at(i, &id[7..]).map_or(0, |(k, _)| self.house.posts[k].likes).to_string() + " notes" }
            // the same as a number only, the way it was written on a video: 940, 12.4K
            _ if id.starts_with("@hearts:") => { if self.born(i) { return None; } let n = self.posted_at(i, &id[8..]).map_or(0, |(k, _)| self.house.posts[k].likes); if n < 10_000 { n.to_string() } else { format!("{}.{}K", n / 1000, n / 100 % 10) } }
            // whoever has no account has no letters and no friends here: those of the sample house are not theirs
            "@mail" | "@asks" | "@online" if self.visitor(i) => many(0),
            "@mail" => many(self.unheard() as usize), "@asks" => many(self.house.rooms.iter().filter(|r| r.bond == Bond::Asks && !r.far()).count()), "@online" => many(self.house.rooms.iter().skip(1).filter(|r| r.here && r.bond == Bond::Friend).count()),
            "@votes" => many(self.votes(i).0.iter().sum::<u32>() as usize), "@last" => r.talk.iter().rev().find(|m| !m.me && !m.note && m.when > 0).map_or("--:--".into(), |m| when::hm(m.when, self.tz)),
            "@month" => format!("{}月", self.shown_month(i).1), "@date" => format!("{:02}/{:02} ({})", now.m, now.d, ["日", "月", "火", "水", "木", "金", "土"][now.wd]), "@today" => format!("{}/{}/{}", now.m, now.d, now.y),
            "@weekday" | "@day" | "@monthly" => { let [week, day, month] = when::leaf(now, self.lang); match id { "@weekday" => week, "@day" => day, _ => month } }
            "@claps" => { let p = self.posts_of(i).first().map(|k| &self.house.posts[*k]); many(p.map_or(0, |p| p.likes as usize)) } "@comments" => { let p = self.posts_of(i).first().map(|k| &self.house.posts[*k]); many(p.map_or(0, |p| (p.said as usize).max(p.notes.len()))) }
            _ => return None })
    }

    /// What pressing something on somebody's page does. Nothing at all: then it cannot be pressed.
    pub(super) fn does(&self, i: usize, go: Option<&str>, act: Option<&str>) -> Option<Act> {
        if let Some(go) = go { return self.leads(i, go); } let act = act?; let talks = self.page_talks(i); let d = |d: Deed| Some(Act::Do(d));
        match act.split_once(':') {
            Some(("entry", n)) => return self.posts_of(i).get(n.parse::<usize>().ok()?).map(|k| Act::Post(*k)), Some(("vote", n)) => return d(Deed::Vote(n.parse().ok()?)), Some(("key", k)) => return d(Deed::Key(k.chars().next()?)), Some(("from", n)) => return d(Deed::From(n.parse().ok()?)), Some(("month", n)) => return d(Deed::Month(n.parse().ok()?)), Some(("light", k)) => return d(Deed::Lamp(super::lamp::Key::of(k)?)), Some(("close", g)) => return self.worn(i)?.groups.iter().position(|p| p.id == g).map(|g| Act::Do(Deed::Close(g))),
            Some(("photo", id)) => return self.worn(i)?.draw.iter().position(|d| matches!(&d.what, Put::Art { id: Some(x), .. } if x == id)).map(|k| Act::Do(Deed::Photo(k))), Some(("words", id)) => return self.worn(i)?.words.iter().find(|w| w.id == id).map(|w| Act::Do(Deed::Read(w.id.as_str()))), Some(("to", id)) => return self.worn(i)?.parts.iter().find(|p| p.id == id).map(|p| Act::Do(Deed::To(p.id.as_str()))), _ => {}
        }
        match act {
            "wear" => Some(Act::Wear(i)), "bond" => (i != 0).then(|| self.bonding(i).2), "mail" => Some(Act::Tab(Place::Chats)), "asks" => Some(Act::Tab(Place::People)), "home" => Some(Act::Tab(Place::Feed)), "browse" => Some(Act::Tab(Place::Swipe)), "find" => Some(Act::Seek),
            // to yourself there is nothing to say: it is where the others wrote to you
            "talk" => if i == 0 { Some(Act::Tab(Place::Chats)) } else if talks { Some(Act::Talk) } else { d(Deed::Talk) },
            "send" if talks => Some(if self.text("talk").trim().is_empty() { Act::Talk } else { Act::Send }), "nudge" if talks || (i != 0 && self.house.rooms[i].bond == Bond::Friend) => Some(Act::Nudge), "open" if i != 0 => Some(Act::Open(To::One(i))), "attach" if talks => d(Deed::Attach), "cancel" if talks => d(Deed::Cancel),
            "play" => d(Deed::Play), "listen" => d(Deed::Listen), "again" => d(Deed::Again), "top" => d(Deed::Top), "share" => d(Deed::Share), "sign" => d(Deed::Sign),
            "pics" => d(Deed::Shelf(Shelf::Pics)), "words" => d(Deed::Shelf(Shelf::Words)), "book" => d(Deed::Shelf(Shelf::Book)), "post" => self.posts_of(i).first().map(|k| Act::Post(*k)), _ => None,
        }
    }
    pub(super) fn deed(&mut self, d: Deed) { self.deed_on(self.cur(), d); }
    pub(super) fn deed_on(&mut self, i: usize, d: Deed) {
        self.web.rev += 1;
        match d {
            Deed::Listen => if let Some(url) = self.song_of(i).map(|s| s.url).filter(|u| !plays(u)) { self.song_up(i, url); },
            Deed::Play => if self.hears(i) { self.web.play.loud = false; self.hush(); } else { self.web.play.loud = true; let at = if self.web.play.who == Some(i) { self.tune.at } else { 0.0 }; self.sound(i, at); },
            Deed::Again => { self.web.play.loud = true; self.sound(i, 0.0); }
            Deed::From(n) => { let at = if self.web.play.who == Some(i) { self.tune.length * n as f32 / 100.0 } else { 0.0 }; self.web.play.loud = true; self.sound(i, at); }
            Deed::Close(g) => { if self.worn(i).is_some_and(|b| b.groups.get(g).is_some_and(|g| g.id == "play")) { self.web.play.loud = false; self.hush(); } self.web.shut.insert((i, g)); self.live = ""; self.asks.push(Ask::Blur); }
            Deed::Talk => { let chat = self.worn(i).and_then(|b| b.groups.iter().position(|g| g.chat)); if self.shut_up(i) && let Some(g) = chat { self.web.shut.remove(&(i, g)); if self.page_talks(i) { return self.act(Act::Talk); } } // (whoever wants to say something wants that: nobody is asked to be a friend by it, and no request is taken back)
                match self.house.rooms[i].bond { Bond::Friend => self.act(Act::Pop(To::One(i))), Bond::Asked => self.say_so("ส่งคำขอไปแล้ว เขารับเมื่อไหร่ก็คุยกันได้เลย"), Bond::Asks => self.act(Act::Desk(super::account::Do::Open(super::account::Desk::Let(i)))), _ => self.say_so("เป็นเพื่อนกันก่อน ถึงจะคุยกันได้") } }
            Deed::Key(k) => self.type_key(i, k), Deed::Cancel => { self.drafts.remove(&To::One(i)); self.asks.push(Ask::Blur); }
            Deed::Read(id) => { self.act(Act::Do(Deed::Shelf(Shelf::Words))); self.web.read = Some(id); }
            Deed::Shelf(s) => { self.web.read = None; self.rolls.remove(&Pane::Over); self.lift_up(Over::Shelf(i, s)); }
            Deed::Sign => { self.rolls.remove(&Pane::Over); self.lift_up(Over::Shelf(i, Shelf::Book)); if self.may_sign(i) { self.write_in("sign"); } }
            Deed::Vote(n) => { let (_, mine) = self.votes(i); let t = self.answers(i)[(n as usize).min(2)].clone(); if !self.may_sign(i) { self.say_so("เป็นเพื่อนกันก่อน ถึงจะโหวตได้"); } else if mine != Some(n as usize) && !t.is_empty() { let me = self.house.rooms[0].id.clone(); while let Some(k) = self.house.rooms[i].book.iter().position(|v| v.by == me && v.text.starts_with(VOTE)) { self.tear_out(i, k); } self.write_down(i, format!("{VOTE}{t}")); self.asks.push(Ask::Tick); } }
            Deed::Unsign(n) => { let Some(Over::Shelf(i, _)) = self.over else { return }; let me = self.house.rooms[0].id.clone(); let id = self.book(i).nth(n).filter(|v| i == 0 || v.by == me).map(|v| v.id.clone()); if let Some(k) = self.house.rooms[i].book.iter().position(|v| Some(&v.id) == id.as_ref()) { self.tear_out(i, k); } }
            Deed::Top => { self.fling = None; self.web.down.insert(i, 0.0); }
            Deed::To(id) => if let Some(p) = self.worn(i).and_then(|b| b.parts.iter().find(|p| p.id == id)) { let y = self.fell(i, p.at); self.fling = None; self.web.down.insert(i, (y - 12.0).max(0.0)); self.turn_page(0.0); },
            Deed::Photo(k) if self.worn(i).is_some_and(|b| self.posted(i, b).iter().any(|w| w.0 == k)) => if let Some((_, (post, _))) = self.worn(i).and_then(|b| self.posted(i, b).into_iter().find(|w| w.0 == k)) { self.act(Act::Post(post)); },
            Deed::Photo(k) => if let Some(Put::Art { a, id: Some(id), .. }) = self.worn(i).and_then(|b| b.draw.get(k)).map(|d| &d.what) {
                let e = self.house.rooms[i].era.clone().unwrap_or_default(); let key = e.photos.get(id).cloned().unwrap_or_else(|| if id == "me" && self.real(i) { self.house.rooms[i].face.clone() } else { format!("era/{}", self.worn(i).map_or("", |b| b.art[*a].0.as_str())) }); if let Pic::Photo(n) = self.pic(&key) { self.act(Act::Peek(n)); }
            },
            Deed::Share => self.pass_on(super::account::About::Room(i)),
            Deed::Attach => { self.pop = None; self.pick(false); }
            Deed::Lamp(k) => self.lamp_key(i, k),
            Deed::Month(by) => self.web.play.month = (self.web.play.month + by).clamp(-24, 0),
        }
    }
    /// What something is called for whoever listens, where only a sign is drawn on it.
    pub(super) fn deed_name(&self, d: Deed) -> Option<String> {
        let i = self.cur();
        Some(self.tr(match d { Deed::Vote(n) => return Some(self.answers(i)[(n as usize).min(2)].clone()), Deed::Key('#') => "ลบ", Deed::Key(k) => return Some(k.to_string()), Deed::Listen => return self.tells(i, "@where"), Deed::From(n) => return Some(format!("{n}%")),
            Deed::Talk => return Some(format!("{} {}", self.tr("คุยกับ"), self.name(i))), Deed::Share => "ส่งห้องนี้ต่อ", Deed::Sign => "เขียนสมุดเยี่ยม", Deed::Shelf(Shelf::Pics) => "รูป", Deed::Shelf(Shelf::Words) | Deed::Read(_) => "ที่เขียนไว้", Deed::Shelf(Shelf::Book) => "สมุดเยี่ยม", Deed::Shelf(Shelf::Friends) => "เพื่อน", Deed::Shelf(Shelf::Day(_)) => "โพสต์ของวันนั้น", Deed::Top => "กลับขึ้นบนสุด", Deed::To(id) => return Some(format!("{} {}", self.tr("ไปที่"), self.tr(match id { "photo" if i != 0 => "รูป", "about" if i != 0 => "เรื่องของเขา", _ => dress::called(id) }))), Deed::Cancel => "ยกเลิก",
            Deed::Play => if self.hears(self.cur()) { "หยุดเพลง" } else { "เล่นเพลงของห้องนี้" }, Deed::Again => "เริ่มเพลงใหม่", Deed::Close(_) => "ปิดอันนี้", Deed::Photo(_) => "ดูรูป", Deed::Month(n) => if n < 0 { "ก่อนหน้า" } else { "ถัดไป" }, Deed::Unsign(_) => "เอาข้อความนี้ออก", Deed::Attach => "แนบรูป", Deed::Lamp(k) => k.called() }).into())
    }
    /// Something the app has to say, at the foot of the window.
    fn say_so(&mut self, t: &'static str) { let t = self.tr(t).to_string(); self.notice = Some((t, self.time)); }
    /// The page's own window to talk in was closed.
    pub(super) fn shut_up(&self, i: usize) -> bool { self.worn(i).is_some_and(|b| b.groups.iter().enumerate().any(|(g, p)| p.chat && self.web.shut.contains(&(i, g)))) }
    /// Typed on the phone that lies on the page.
    fn type_key(&mut self, i: usize, k: char) {
        let mut t = self.drafts.get(&To::One(i)).cloned().unwrap_or_default(); if k == '#' { t.pop(); self.web.play.key = None; } else {
            let Some((_, all)) = KEYS.iter().find(|x| x.0 == k) else { return }; let n = match self.web.play.key { Some((was, n, at)) if was == k && all.len() > 1 && self.time - at < AGAIN && t.ends_with(all[n]) => { t.truncate(t.len() - all[n].len()); (n + 1) % all.len() } _ => 0 }; t.push_str(all[n]); self.web.play.key = Some((k, n, self.time));
        }
        self.live = "talk"; self.pop = None; self.drafts.insert(To::One(i), t); self.asks.push(Ask::Tick);
    }

    // ---- the song
    /// Plays the song of somebody's page from `at` seconds. The one before it, if any, is over.
    fn sound(&mut self, i: usize, at: f32) { let Some(url) = self.tape(i).map(|s| s.url) else { return }; self.alone_over(); if self.tune.url != url { self.tune = Tune { url: url.clone(), ..Tune::default() }; } self.tune.at = at; self.web.play.who = Some(i); self.web.play.wait = Some(0.0); self.asks.push(Ask::Song { url, play: true, at }); }
    /// A song somebody sent is on its way: it is nobody's page's.
    pub(super) fn sound_of_paper(&mut self) { self.web.play.who = None; self.web.play.loud = false; self.web.play.wait = Some(0.0); }
    pub(super) fn hush(&mut self) { self.alone_over(); self.web.play.wait = None; if self.tune.playing || self.web.play.who.is_some() { let (url, at) = (self.tune.url.clone(), self.tune.at); self.tune.playing = false; self.asks.push(Ask::Song { url, play: false, at }); self.web.rev += 1; } }
    /// It can be heard now. What was said while it was on its way goes.
    pub(super) fn heard_it(&mut self) { if self.web.play.wait.take().is_some_and(|w| w >= SLOW) && self.notice.as_ref().is_some_and(|n| n.0 == self.tr(COMING)) { self.notice = None; } }
    /// The shell cannot play it: the file is gone, is no sound, or nothing here makes any. A button that keeps quiet about that is a painted one.
    pub(super) fn no_song(&mut self) { if self.web.play.wait.take().is_none() && !self.tune.playing { return; } self.tune.playing = false; self.web.play.loud = false; self.web.rev += 1; self.say_so("เปิดเพลงนี้ไม่ได้"); }
    /// The record goes round while it can be heard, and nobody hears a page they have left.
    pub(super) fn play_on(&mut self, dt: f32) {
        let here = if self.place.paged() && self.cover.to == 0.0 { Some(self.cur()) } else { None };
        if let Some(i) = self.web.play.who && here != Some(i) { self.hush(); self.web.play.who = None; }
        // whoever pressed play once wants the next page to be heard too
        if let Some(i) = here && self.web.play.loud && self.web.play.who.is_none() && self.cover.x < 0.01 && self.go.x == self.go.to { if self.tape(i).is_some() { self.sound(i, 0.0); } else { self.web.play.who = Some(i); } }
        // a song that takes its time says so, and one that never comes is given up
        if let Some(was) = self.web.play.wait { let now = was + dt; self.web.play.wait = Some(now); if was < SLOW && now >= SLOW { self.say_so(COMING); } if now > 25.0 { let (url, at) = (self.tune.url.clone(), self.tune.at); self.asks.push(Ask::Song { url, play: false, at }); self.no_song(); } }
        if self.tune.playing && self.web.play.who.is_some() { self.web.turn = (self.web.turn + dt * 1.5) % std::f32::consts::TAU; }
    }

    // ---- the guestbook
    pub(super) fn may_sign(&self, i: usize) -> bool { i == 0 || self.house.rooms[i].bond == Bond::Friend && !self.house.rooms[i].away.book }
    /// What was typed in it.
    pub(super) fn sign(&mut self, text: String) { let Some(Over::Shelf(i, _)) = self.over else { return }; let text: String = text.chars().take(1000).collect(); /* as much as the server takes */ if text.is_empty() || !self.may_sign(i) { return; } self.signed(i); self.write_down(i, text); self.rolls.remove(&Pane::Over); }
    fn write_down(&mut self, i: usize, text: String) { if self.visitor(i) { let id = self.house.rooms[i].id.clone(); self.ask_join(id, account::Wish::Do(Deed::Sign)); return; } let note = Note { raw: String::new(), id: self.name_it(), by: self.house.rooms[0].id.clone(), when: self.now(), text: text.clone(), ago: 0 }; let id = note.id.clone(); self.house.rooms[i].book.insert(0, note); self.stale[i] = true; self.web.rev += 1; self.asks.push(Ask::Save); self.net_sign(i, &id, &text); }

    /// Out of the guestbook again: what you wrote, or what stands in your own.
    fn tear_out(&mut self, i: usize, k: usize) { let n = self.house.rooms[i].book.remove(k); self.stale[i] = true; self.web.rev += 1; self.asks.push(Ask::Save); self.net_unsign(&n.id); }

    // ---- the calendar
    /// The month a calendar shows: year, month, on which weekday it starts, how many days it has, and the number of its first day.
    fn shown_month(&self, _i: usize) -> (i64, usize, usize, u32, i64) {
        let now = when::wall(self.now(), self.tz); let m = now.y * 12 + now.m as i64 - 1 + self.web.play.month as i64; let (y, m) = (m.div_euclid(12), m.rem_euclid(12) as usize + 1);
        let long = |y: i64, m: usize| match m { 2 => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 };
        // back from today, a month at a time
        let mut first = now.day - now.d as i64 + 1; let (mut a, mut b) = (now.y, now.m); while (a, b) != (y, m) { if b == 1 { (a, b) = (a - 1, 12); } else { b -= 1; } first -= long(a, b) as i64; } (y, m, (first + 4).rem_euclid(7) as usize, long(y, m), first)
    }
    /// Each day: its number, where it stands, whether something was posted, and whether it is today.
    fn each_day(&self, i: usize, b: &Board) -> Vec<(u32, [f32; 4], bool, i64)> {
        let Some(c) = &b.cal else { return vec![] }; let (_, _, from, long, first) = self.shown_month(i); let had: HashSet<i64> = self.posts_of(i).iter().map(|k| when::wall(self.house.posts[*k].when, self.tz).day).collect();
        (0..long).map(|d| { let n = from + d as usize; (d + 1, [c.x + (n % 7) as f32 * c.w, c.y + (n / 7) as f32 * c.h, c.w, c.h], had.contains(&(first + d as i64)), first + d as i64) }).collect()
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn month(&mut self, pen: &mut Pen, i: usize, b: &Board, size: [f32; 2], scroll: f32, moved: &[[f32; 2]], flow: &crate::board::Flow, hue: f32) {
        let Some(c) = &b.cal else { return }; let o = b.off(c.g, size, scroll, moved); let today = when::wall(self.now(), self.tz).day; let l = Look { size: c.style.s, side: Side::Centre, hard: c.style.hard == 1, ..Look::default() }; let hot = era::hue(c.hot, hue); let ink = era::hue(c.style.c, hue);
        for (d, r, had, day) in self.each_day(i, b) {
            let r = flow.at(c.g, r, false); let (x, y) = (r[0] + o[0] + r[2] / 2.0, r[1] + o[1] + r[3] / 2.0); let z = (r[2].min(r[3]) - 2.0).min(34.0); let t = d.to_string(); let now = day == today && !self.link.still;
            if now { pen.flat([(x - z.max(c.style.s * 1.9) / 2.0).round(), (y - z / 2.0).round(), z.max(c.style.s * 1.9).round(), z.round()], hot, z / 2.0, 0, 0.0, None); }
            let col = if now { [1.0; 4] } else if had { hot } else { ink }; let base = (y + c.style.s * 0.36).round(); let w = pen.kit.ty.measure(&t, Some(&c.style.f), Look { side: Side::Left, ..l }).0; pen.line((x - w / 2.0).round(), base, &t, &c.style.f, Look { side: Side::Left, ..l }, col, [0.0; 2], None, None);
            if had { pen.flat([(x - w / 2.0).round(), base + 2.0, w.round(), 1.0], col, 0.0, 0, 0.0, None); }
        }
    }
    /// The days something was posted on, to press.
    pub(super) fn days(&mut self, i: usize, b: &Board, g: usize, touch: bool, place: &dyn Fn(usize, [f32; 4]) -> [f32; 4]) {
        if b.cal.as_ref().is_none_or(|c| c.g != g) { return; } for (_, r, had, day) in self.each_day(i, b) { if had { let r = place(g, r); self.mark(touch, [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0], [r[2] / 2.0, r[3] / 2.0], 0.0, Act::Do(Deed::Shelf(Shelf::Day(day)))); } }
    }
}
