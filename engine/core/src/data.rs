//! What there is: people and their pages, what was said, what was posted. The app reads and changes this and nothing else;
//! it is the sample that came with it, or what Warren's server says (net.rs). Times are unix milliseconds.
use crate::page::Page;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn no(b: &bool) -> bool { !*b }
fn unsaid(v: &[String; 2]) -> bool { v.iter().all(String::is_empty) }
fn nil<T: Default + PartialEq>(v: &T) -> bool { *v == T::default() }

/// How you stand with somebody.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bond { #[default] Friend, /// they asked you
    Asks, /// you asked them
    Asked, None, /// you do not want them here
    Blocked }

/// What somebody put away on their page in the app before this one, and has not written anew. Words and a song that were put away are not in the room at
/// all (app/net.rs, `lines`); these have to be known: whom the page shows, and the posts from before this moment. It is so on your own page too:
/// what is on it is what others see.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Away { #[serde(default, skip_serializing_if = "no")] pub top: bool, #[serde(default, skip_serializing_if = "nil")] pub posts: i64, /// nobody reads the guestbook, and nobody writes in it
    #[serde(default, skip_serializing_if = "no")] pub book: bool }
/// Somebody, and their page. `rooms[0]` is you.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Room {
    pub id: String, pub name: String, #[serde(default)] pub face: String, #[serde(default)] pub here: bool, /// here, and does not want to be disturbed
    #[serde(default, skip_serializing_if = "no")] pub busy: bool, #[serde(default)] pub unread: u32,
    /// they made their page in the app before this one: there is an older one to go back to
    #[serde(default, skip_serializing_if = "no")] pub older: bool,
    #[serde(default, skip_serializing_if = "nil")] pub away: Away,
    #[serde(default)] pub page: Page, #[serde(default, skip_serializing_if = "Option::is_none")] pub era: Option<Wear>, #[serde(default)] pub talk: Vec<Msg>,
    #[serde(default, skip_serializing_if = "nil")] pub bond: Bond, /// their address: warren/u/…
    #[serde(default, skip_serializing_if = "nil")] pub handle: String, /// the line they wrote about now
    #[serde(default, skip_serializing_if = "nil")] pub line: String, /// what they say of themselves, and how they want to be spoken of: any year shows it until they write there
    #[serde(default, skip_serializing_if = "nil")] pub bio: String, #[serde(default, skip_serializing_if = "nil")] pub pronouns: String, /// why you are shown somebody you do not know. Empty: they are not shown
    #[serde(default, skip_serializing_if = "nil")] pub why: String, /// when their page last changed, or how many minutes before the app was opened
    #[serde(default, skip_serializing_if = "nil")] pub fresh: i64, #[serde(default, skip_serializing_if = "nil")] pub ago: i64,
    /// the server's name for your conversation
    #[serde(default, skip_serializing_if = "Option::is_none")] pub chat: Option<String>, /// when something was last said there, when that is known before what was said is
    #[serde(default, skip_serializing_if = "nil")] pub last: i64, /// you took it out of your list (app/listed.rs)
    #[serde(default, skip_serializing_if = "no")] pub unlisted: bool, /// whom they show on their page, best friend first
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub top: Vec<String>, /// how many friends they have, as far as the server says
    #[serde(default, skip_serializing_if = "nil")] pub many: u32, /// how many of `top` they put there themselves; whoever comes after those is a friend you have in common
    #[serde(default, skip_serializing_if = "nil")] pub chose: u32, /// what others wrote in their guestbook, the newest first
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub book: Vec<Note>, /// stories that were to stay, at the end of their page (app/kept.rs)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub albums: Vec<Album>,
    /// the song of their page
    #[serde(default, skip_serializing_if = "nil")] pub song: Song,
    /// how your conversation is dressed: "" the way their page is, "plain", a year ("2007"), "@me" the way yours is
    #[serde(default, skip_serializing_if = "nil")] pub look: String,
    /// nobody you know knows them, and they asked to be your friend, or wrote to you without an answer yet: both wait quietly, where people you
    /// do not know wait. `came`: from your own page
    #[serde(default, skip_serializing_if = "no")] pub asks_far: bool, #[serde(default, skip_serializing_if = "no")] pub talks_far: bool, #[serde(default, skip_serializing_if = "no")] pub came: bool, /// only their friends read their guestbook
    #[serde(default, skip_serializing_if = "no")] pub book_shut: bool, /// not a person: what a crew is called, its picture, and what it wears
    #[serde(default, skip_serializing_if = "no")] pub crew: bool }
/// The song somebody has on their profile: `url` is what the shell plays, empty when there is none. The one in their page document comes first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Song { #[serde(default)] pub title: String, #[serde(default, skip_serializing_if = "nil")] pub by: String, #[serde(default)] pub url: String }
impl Room {
    /// Do they wait among people you do not know?
    pub fn far(&self) -> bool { (self.bond == Bond::Asks && self.asks_far) || (self.talks_far && matches!(self.bond, Bond::None | Bond::Asks | Bond::Asked)) }
}
/// An older web a room is dressed in (board.rs), and what its owner changed there: the page document, defined once in
/// engine/page and the same on the server. `page` waits underneath.
pub use warren_page::Page as Wear;

/// A conversation of more than two. `who` are ids of rooms, without you.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Group { /// as `Room::look`, where "" is plain and "@id" the way somebody's page is
    #[serde(default, skip_serializing_if = "nil")] pub look: String, pub id: String, #[serde(default)] pub name: String, pub who: Vec<String>, #[serde(default)] pub unread: u32, #[serde(default)] pub talk: Vec<Msg>, #[serde(default, skip_serializing_if = "nil")] pub last: i64, /// you are not in it any more: it stands nowhere
    #[serde(default, skip_serializing_if = "no")] pub out: bool, /// somebody put you among people you do not know: it waits, quietly, for your yes
    #[serde(default, skip_serializing_if = "no")] pub far: bool, /// its picture, when somebody gave it one; and whose it is, who may take others out of it
    #[serde(default, skip_serializing_if = "nil")] pub face: String, #[serde(default, skip_serializing_if = "nil")] pub owner: String, /// it is one of the talks of this crew, and stands there and not among your chats
    #[serde(default, skip_serializing_if = "nil")] pub crew: String, /// whoever types this number is in it (app/number.rs), until then
    #[serde(default, skip_serializing_if = "nil")] pub code: String, #[serde(default, skip_serializing_if = "nil")] pub until: i64 }

/// One emoji under a message: how many put it there, and whether you did.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mark { pub e: String, pub n: u32, #[serde(default, skip_serializing_if = "no")] pub me: bool }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Quote { #[serde(default)] pub id: String, pub who: String, pub text: String, /// it cannot be gone to: `text` says why
    #[serde(default)] pub gone: bool }
/// A GIF, as Warren's server names what is in it (docs/api.md, GIFs): where it moves, its first picture, and its size.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gif { pub id: String, #[serde(default)] pub title: String, #[serde(rename = "mp4")] pub url: String, #[serde(default)] pub still: String, #[serde(rename = "width")] pub w: u32, #[serde(rename = "height")] pub h: u32 }
/// A file that goes with something said: what it is called, what it is ("application/pdf"), how large, where it is, and of a sound how many seconds (0: nobody said; app/papers.rs).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Paper { pub name: String, #[serde(default)] pub kind: String, #[serde(default)] pub size: u64, pub at: String, #[serde(default, skip_serializing_if = "nil")] pub long: f32 }
/// What a message is about: a story it answers, a post it brings along.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Card { pub kind: String, #[serde(default)] pub id: String, #[serde(default, skip_serializing_if = "Option::is_none")] pub photo: Option<String>, #[serde(default)] pub text: String }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum State { #[default] Said, Going, Failed, /// whoever wrote it took it back while it was here: what it said is gone, and it can still be told about
    Gone }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Msg {
    #[serde(default, skip_serializing_if = "nil")] pub id: String, #[serde(default, skip_serializing_if = "nil")] pub when: i64, /// under a post of the sample: so many minutes ago
    #[serde(default, skip_serializing_if = "nil")] pub ago: i64,
    /// the sample's times, "23:41": turned into `when` once
    #[serde(default, skip_serializing_if = "nil")] pub at: String,
    /// something that happened, not something said; and what people did together there: a call (1), one you missed (2), a film (3), a song (4), a browser (5); and a nudge (6)
    #[serde(default, skip_serializing_if = "nil")] pub did: u8,
    #[serde(default, skip_serializing_if = "no")] pub note: bool, #[serde(default, skip_serializing_if = "no")] pub me: bool, /// in a group: whose
    #[serde(default, skip_serializing_if = "nil")] pub by: String,
    #[serde(default)] pub text: String, /// the same as it was written, with the marks for how (words.rs); empty when there are none
    #[serde(default, skip_serializing_if = "nil")] pub raw: String, #[serde(default, skip_serializing_if = "Option::is_none")] pub photo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub re: Option<Quote>, #[serde(default, skip_serializing_if = "Vec::is_empty")] pub marks: Vec<Mark>, #[serde(default, skip_serializing_if = "Option::is_none")] pub card: Option<Card>,
    /// in the talk of a crew: you were called by name, or with everybody; and the rank of whoever wrote it that has a colour
    #[serde(default, skip_serializing_if = "no")] pub called: bool, #[serde(default, skip_serializing_if = "nil")] pub rank: String,
    /// …and the words after an @ in it that call somebody, in small letters (docs/api.md §14 `calls`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub calls: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub paper: Option<Paper>, /// it was changed after it was said
    #[serde(default, skip_serializing_if = "no")] pub edited: bool,
    #[serde(skip)] pub born: f32, #[serde(skip)] pub state: State }

/// Something shown for a day: a photo, words, or words on a photo. `look` is which ground and letters (app/story.rs).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Story { /// its words stand in the middle of it, as over one of our own scenes, and not at its foot
    #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub mid: bool, #[serde(default)] pub id: String, pub by: String, #[serde(default, skip_serializing_if = "Option::is_none")] pub photo: Option<String>, #[serde(default)] pub text: String, /// the same with its marks, when it has any
    #[serde(default, skip_serializing_if = "nil")] pub raw: String, #[serde(default)] pub look: u8, #[serde(default)] pub when: i64, #[serde(default, skip_serializing_if = "nil")] pub ago: i64, #[serde(default)] pub seen: bool,
    /// the crews it is up in; and that it is for them only, and not among what friends see (app/tale.rs)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub crews: Vec<String>, #[serde(default, skip_serializing_if = "no")] pub apart: bool, /// what lies on it, the lowest first (app/tale_lay.rs); one from before there was any has only its words
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub lays: Vec<Lay>, /// what it stands on when that is no picture: colours running into each other, as the website writes them; how many have seen it, of yours
    #[serde(default, skip_serializing_if = "nil")] pub wash: String, #[serde(default, skip_serializing_if = "nil")] pub eyes: u32 }
/// Stories of one person that stay when their day is over: under one name, with one picture on the front.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Album { #[serde(default)] pub id: String, pub title: String, #[serde(default, skip_serializing_if = "nil")] pub cover: String, #[serde(default)] pub stories: Vec<Story>, /// yours, from when you had put the albums of your page away: it is not on it until something is done to it
    #[serde(default, skip_serializing_if = "no")] pub away: bool }
impl Album { /// Does it stand on the page it belongs to?
    pub fn there(&self) -> bool { !self.stories.is_empty() && !self.away } }
/// One thing that lies on a story: words, an emoji, a GIF or one of the stickers. Where its middle is, 0 to 1 of the story from side to side and
/// from top to bottom; how large, 1 as it comes (0: nobody put it anywhere yet); how far it is turned, in degrees.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lay { #[serde(default)] pub x: f32, #[serde(default)] pub y: f32, #[serde(default, skip_serializing_if = "none")] pub s: f32, #[serde(default, skip_serializing_if = "none")] pub r: f32, /// its words. While it is made they are plain, and `hand` says how they are written; out there the marks are in them
    #[serde(default, skip_serializing_if = "nil")] pub text: String, #[serde(default, skip_serializing_if = "nil")] pub hand: String, /// what they stand on: "own" the way they say things, "none", a colour; nothing: as it is when nobody chose. And "left" or "right" when they are not in the middle
    #[serde(default, skip_serializing_if = "nil")] pub plate: String, #[serde(default, skip_serializing_if = "nil")] pub side: String, #[serde(default, skip_serializing_if = "nil")] pub emoji: String, /// where the GIF or the sticker is, the first picture of it when it moves, and its width by its height
    #[serde(default, skip_serializing_if = "nil")] pub gif: String, #[serde(default, skip_serializing_if = "nil")] pub still: String, #[serde(default, skip_serializing_if = "none")] pub shape: f32 }
impl Lay {
    pub fn words(&self) -> bool { self.emoji.is_empty() && self.gif.is_empty() }
    /// Is there anything of it to be seen?
    pub fn there(&self) -> bool { !self.words() || !self.text.trim().is_empty() }
    /// Its words with the marks of the way they are written.
    pub fn said(&self) -> String { said(&self.hand, &self.text) }
}
fn none(v: &f32) -> bool { *v == 0.0 }
fn said(hand: &str, text: &str) -> String { let t = text.trim(); if t.is_empty() || hand.is_empty() || !crate::words::is_way(hand) { t.into() } else { crate::words::written(hand, t) } }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Post { #[serde(default)] pub id: String, pub by: String, #[serde(default)] pub text: String, #[serde(default, skip_serializing_if = "nil")] pub raw: String, pub photos: Vec<String>, #[serde(default)] pub when: i64, #[serde(default, skip_serializing_if = "nil")] pub ago: i64, #[serde(default)] pub likes: u32, #[serde(default)] pub liked: bool, /// who of those you know liked it, the last one first: ids of rooms
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub hearts: Vec<String>, /// how much was said under it; `notes` may hold less. It is a conversation like any other (`To::Under`), and whose each is stands in `by`
    #[serde(default)] pub said: u32, #[serde(default)] pub notes: Vec<Msg>, /// it hangs on the board of this crew
    #[serde(default, skip_serializing_if = "nil")] pub crew: String, #[serde(default, skip_serializing_if = "no")] pub pinned: bool, /// how its maker hung it ("pile-4821": which way, and the luck in it); when it was changed; yours: only your friends see it
    #[serde(default, skip_serializing_if = "nil")] pub hang: String, #[serde(default, skip_serializing_if = "nil")] pub edited: i64, #[serde(default, skip_serializing_if = "no")] pub friends: bool, /// it does not come by in your feed again (app/rest.rs)
    #[serde(default, skip_serializing_if = "no")] pub hidden: bool }

/// A rest from somebody, by their id: until when, 0 for as long as you like (app/rest.rs).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rest { pub who: String, #[serde(default)] pub until: i64 }

/// A crew: a place many people have together (app/crews.rs). What it is called, its picture and what it wears are a room's, kept with the others
/// under the same id; each of its talks is a group. Here is the rest.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Crew { pub id: String, #[serde(default)] pub about: String, /// "open", "ask", "invite"
    #[serde(default)] pub join: String, #[serde(default)] pub listed: bool, #[serde(default)] pub rules: Vec<String>, #[serde(default)] pub owner: String, #[serde(default)] pub many: u32, #[serde(default)] pub here: u32, #[serde(default)] pub faces: Vec<String>, #[serde(default)] pub last: i64,
    /// the highest first; the last one is everybody's
    #[serde(default)] pub ranks: Vec<Rank>, #[serde(default)] pub talks: Vec<Talk>, /// None: you are not in it
    #[serde(default, skip_serializing_if = "Option::is_none")] pub me: Option<Standing>, #[serde(default, skip_serializing_if = "no")] pub asked: bool, #[serde(default, skip_serializing_if = "nil")] pub asks: u32,
    /// it is over, or not for you any more; and the server said that something about it is new
    #[serde(default, skip_serializing_if = "no")] pub out: bool, #[serde(skip)] pub old: bool, /// its stories as the server counts them, all and those you have not seen, while they are not here yet
    #[serde(skip)] pub tales: [u32; 2] }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rank { pub id: String, pub name: String, #[serde(default, skip_serializing_if = "nil")] pub colour: String, #[serde(default)] pub can: Vec<String>, #[serde(default, skip_serializing_if = "no")] pub base: bool, #[serde(default)] pub n: u32 }
/// One talk of a crew: who sees it and who writes in it (None: everybody, else these ranks). What is said there is in the group with the same id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Talk { pub id: String, #[serde(default, skip_serializing_if = "Option::is_none")] pub see: Option<Vec<String>>, #[serde(default, skip_serializing_if = "Option::is_none")] pub say: Option<Vec<String>>, #[serde(default, skip_serializing_if = "nil")] pub slow: u32, #[serde(default)] pub mine: bool, /// how often you were called there
    #[serde(default, skip_serializing_if = "nil")] pub named: u32, #[serde(default)] pub here: Vec<String>, /// the last thing said, as far as the server told it with the crew
    #[serde(default, skip_serializing_if = "nil")] pub line: String, #[serde(default, skip_serializing_if = "nil")] pub at: i64 }
/// What you are in a crew. `notify`: "all", "mentions", "none".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Standing { #[serde(default)] pub ranks: Vec<String>, #[serde(default)] pub can: Vec<String>, #[serde(default, skip_serializing_if = "no")] pub owner: bool, #[serde(default)] pub notify: String, #[serde(default, skip_serializing_if = "nil")] pub hushed: i64 }
/// A line in somebody's guestbook.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Note { #[serde(default)] pub id: String, pub by: String, pub text: String, #[serde(default, skip_serializing_if = "nil")] pub raw: String, #[serde(default)] pub when: i64, #[serde(default, skip_serializing_if = "nil")] pub ago: i64 }

/// Who something is for. A post is for one of them; a story for any of its friends and crews together, and never for everybody.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seen { #[serde(default, skip_serializing_if = "no")] pub friends: bool, #[serde(default, skip_serializing_if = "no")] pub all: bool, /// those of these crews, by their id
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub crews: Vec<String> }
impl Seen { pub fn nobody(&self) -> bool { !self.friends && !self.all && self.crews.is_empty() } }
/// What was started and is not sent (app/made.rs, app/write.rs): the photos, the words, and the place a story has behind it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Half { #[serde(default, skip_serializing_if = "Vec::is_empty")] pub photos: Vec<String>, #[serde(default)] pub text: String, #[serde(default, skip_serializing_if = "nil")] pub look: u8, /// who it is for (nobody chosen: as such a thing begins), and the way it is written, as words.rs has it
    #[serde(default, skip_serializing_if = "Seen::nobody")] pub seen: Seen, #[serde(default, skip_serializing_if = "nil")] pub hand: String, /// how it hangs, as in `Post::hang`; only a number while nobody chose
    #[serde(default, skip_serializing_if = "nil")] pub hang: String, /// the post that is being changed with it; when it was put aside
    #[serde(default, skip_serializing_if = "nil")] pub of: String, #[serde(default, skip_serializing_if = "nil")] pub when: i64, /// what lies on a story, and which of it `text` and `hand` are the words of
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub lays: Vec<Lay>, #[serde(default, skip_serializing_if = "nil")] pub pen: usize }
impl Half { /// Is there anything in it that somebody made?
    pub fn empty(&self) -> bool { self.photos.is_empty() && self.text.trim().is_empty() && !self.lays.iter().any(Lay::there) }
    /// Its words with the marks of the way they are written.
    pub fn said(&self) -> String { said(&self.hand, &self.text) }
    /// Everything that lies on it, as it goes out: the words with their marks, and nothing that is empty.
    pub fn laid(&self) -> Vec<Lay> {
        let mut v: Vec<Lay> = self.lays.iter().map(|l| Lay { text: l.said(), hand: String::new(), ..l.clone() }).collect(); match v.get_mut(self.pen).filter(|l| l.words()) { Some(l) => l.text = self.said(), None => v.push(Lay { text: self.said(), ..Lay::default() }) } v.retain(Lay::there); v
    } }
/// What of the app itself somebody has made their own on this machine: it goes with them when they leave, and comes back with them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Own { /// the words beside a key that were seen: which, on how many days, and the last of them (app/hint.rs)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub hints: Vec<(String, u8, i64)>, /// what stands on the five keys (app/keys.rs)
    #[serde(default, skip_serializing_if = "nil")] pub keys: crate::app::keys::Keys, /// under which picture the app stands on this machine; empty: its own
    #[serde(default, skip_serializing_if = "String::is_empty")] pub icon: String, /// the card (app/member.rs)
    #[serde(default, skip_serializing_if = "nil")] pub member: crate::app::member::Member }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct House { /// how much of other people's style you want to see: 0 all of it, 1 a little, 2 none
    #[serde(default, skip_serializing_if = "nil")] pub quiet: u8, /// how this machine shows it: app/manner.rs
    #[serde(default, skip_serializing_if = "nil")] pub manner: crate::app::manner::Manner, /// the way you write where you chose to, as words.rs has it: "[font=gothic][color=#ece6da]", by the names `half` has for those places
    #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub hands: HashMap<String, String>, /// (what is in files from before there was one for each: app/hands.rs, `hands_back`)
    #[serde(default, skip_serializing_if = "nil")] pub hand: String, /// the microphone was off when you last left a call: that is how you come into the next one
    #[serde(default, skip_serializing_if = "no")] pub mum: bool, /// by how much films, songs and the browser one shares are softer on this machine than they are, of 100
    #[serde(default, skip_serializing_if = "nil")] pub softer: u8, /// by what you are heard on this machine, and hear, by their names; empty: whatever the system uses
    #[serde(default, skip_serializing_if = "unsaid")] pub by: [String; 2], /// the emoji used lately, the last one first; the colour of a hand in them (0: yellow); the GIFs that are kept (app/pick.rs)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub lately: Vec<String>, #[serde(default, skip_serializing_if = "nil")] pub tone: u8, #[serde(default, skip_serializing_if = "Vec::is_empty")] pub gifs: Vec<Gif>, /// the ways of writing somebody made and kept: what each is called, and its marks
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub ways: Vec<(String, String)>, /// goes up when the sample neighbours change: see `renew`
    #[serde(default)] pub edition: u32, /// goes up when more is known of a message than before: see `afresh`
    #[serde(default, skip_serializing_if = "nil")] pub heard: u8, pub rooms: Vec<Room>, #[serde(default)] pub groups: Vec<Group>, #[serde(default, skip_serializing_if = "Vec::is_empty")] pub crews: Vec<Crew>, #[serde(default)] pub stories: Vec<Story>, #[serde(default)] pub posts: Vec<Post>, /// the house of whoever is signed in; this one waits until they leave (app/net.rs)
    #[serde(default, skip_serializing_if = "Option::is_none")] pub account: Option<Box<House>>, /// how accounts that were here dressed their page, for when they come back: by the server's name for them
    #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub wore: HashMap<String, Wear>, /// and what of that the server does not have yet. When it has all of it, nothing of them stays here
    #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub left: HashMap<String, Owed>, /// what they had not sent when their login ran out, for when they come back. Nobody else sees it
    #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub kept: HashMap<String, Box<House>>, /// the one who lives here was asked whether new people may come across their page
    #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub asked: bool, /// and was told that friends see it when one is on their page (app/yours.rs)
    #[serde(default, skip_serializing_if = "no")] pub roamed: bool, /// they made their page in the app before this one, and were asked whether it is to be in a year (app/first.rs)
    #[serde(default, skip_serializing_if = "no")] pub offered: bool, /// whom you are having a rest from
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub rests: Vec<Rest>, /// what you told us about: it is not shown to you again
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub hid: Vec<String>, /// what you took back and the server has not heard of yet: where it is there
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub taken: Vec<String>, /// strangers and their groups that wait, as far as you have looked at them
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub met: Vec<String>, /// what was done to your page and has not reached the server yet
    #[serde(default, skip_serializing_if = "Option::is_none")] pub owed: Option<Owed>, /// more than one page, one of them worn; and those of accounts that were here with something in them that the server does not have
    #[serde(default, skip_serializing_if = "nil")] pub sides: Sides, #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub aside: HashMap<String, Sides>, /// by where it is written: "post", "story", "board <crew>", "story <crew>", "note <post>", "talk <room or group>"; "edit <post>", "aside <when>"
    #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub half: HashMap<String, Half>,
    /// somebody has been signed in on this machine: whoever comes back is asked who they are, whoever has never been here is not
    #[serde(default, skip_serializing_if = "no")] pub been: bool,
    /// yours, and that of accounts that were here, by the server's name for them
    #[serde(default, skip_serializing_if = "nil")] pub own: Own, #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub owns: HashMap<String, Own>,
    /// what you were trying on your page when you left it; and what accounts that were here were, by the server's name for them
    #[serde(default, skip_serializing_if = "Option::is_none")] pub trying: Option<Trying>, #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub tries: HashMap<String, Trying>, /// whose pages you went past, and when that was last: who you have not met yet comes first (app/swipe.rs)
    #[serde(default, skip_serializing_if = "HashMap::is_empty")] pub passed: HashMap<String, i64>,
    /// posts whose conversation was looked at, by the number it has in `To::Under`. Posts come and go; these numbers stay, for as long as the app runs
    #[serde(skip)] pub known: Vec<String>, /// what is said under a post that is gone
    #[serde(skip)] pub nowhere: (Vec<Msg>, u32) }
/// Somebody is not the same all day: the pages they have besides the one that is worn, and when each begins (app/sides.rs, docs/api.md §28). In the
/// app they are moods, and what they are called is nobody's but theirs. Nothing in it: they have the one page everybody starts with.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sides { #[serde(default)] pub all: Vec<Side>, /// the one that is worn, here
    #[serde(default)] pub on: String, #[serde(default, skip_serializing_if = "Vec::is_empty")] pub times: Vec<Begins>, /// when what is worn was put on, for how long that is (0: until the next one begins), and which comes back then
    #[serde(default, skip_serializing_if = "nil")] pub since: i64, #[serde(default, skip_serializing_if = "nil")] pub until: i64, #[serde(default, skip_serializing_if = "nil")] pub back: String, /// what the clock does next
    #[serde(default, skip_serializing_if = "Option::is_none")] pub next: Option<(i64, String)>, /// the server has not heard yet: which one is worn; when each begins
    #[serde(default, skip_serializing_if = "no")] pub owed: bool, #[serde(default, skip_serializing_if = "no")] pub late: bool, /// where the server thinks they are: a name, or none and minutes from Greenwich
    #[serde(default, skip_serializing_if = "nil")] pub zone: String, #[serde(default, skip_serializing_if = "nil")] pub off: i32 }
/// One of them. While it is worn it is `rooms[0]` that counts, and `era`, `who` and `trying` here are from the last time it was put away.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Side { pub id: String, #[serde(default)] pub name: String, #[serde(default)] pub mark: String, #[serde(default, skip_serializing_if = "Option::is_none")] pub era: Option<Wear>, #[serde(default, skip_serializing_if = "nil")] pub who: Who, #[serde(default, skip_serializing_if = "Option::is_none")] pub trying: Option<Trying>, /// made here, and the server does not have it yet
    #[serde(default, skip_serializing_if = "no")] pub new: bool, /// there is one, and what is on it has not come yet
    #[serde(default, skip_serializing_if = "no")] pub bare: bool }
/// Who somebody is in one of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Who { #[serde(default)] pub name: String, #[serde(default)] pub face: String, #[serde(default)] pub line: String, #[serde(default)] pub bio: String, #[serde(default)] pub pronouns: String, #[serde(default)] pub top: Vec<String>, #[serde(default)] pub chose: u32 }
/// From this many minutes after midnight on, on these days (a bit for each, Monday first), that one is worn until the next begins.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Begins { pub side: String, pub at: u16, pub days: u8 }
/// Every step in the order it was done (app/keep.rs), and the server's number for the page they were done to.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Owed { #[serde(default)] pub deeds: Vec<serde_json::Value>, #[serde(default)] pub rev: Option<i64> }
/// What somebody is trying on their page and has not said "เสร็จ" to: nobody else has seen it. One step after another, as operations; `whole`: it cannot be said in those,
/// so this is the page itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trying { #[serde(default)] pub steps: Vec<Vec<serde_json::Value>>, #[serde(default, skip_serializing_if = "Option::is_none")] pub whole: Option<Wear> }
/// One conversation: with a room, a group, or under a post.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum To { One(usize), Many(usize), /// (`House::known`)
    Under(usize) }

/// 1: a message says what was done together
const HEARD: u8 = 1;
impl House {
    /// What was said is kept as an older Warren understood it: that is let go of, once, and asked for again when somebody opens it. What only is here (on its way, or not sent) stays.
    pub fn afresh(&mut self, theirs: impl Fn(&str) -> bool) {
        if self.heard >= HEARD { return; } self.heard = HEARD; for t in self.rooms.iter_mut().map(|r| &mut r.talk).chain(self.groups.iter_mut().map(|g| &mut g.talk)) { t.retain(|m| m.state != State::Said || !theirs(&m.id)); }
    }
    /// The neighbours of `sample` when they are newer than the saved ones; your own room stays yours, and so does what you said to people who are still there.
    pub fn renew(self, sample: House) -> House {
        if self.edition >= sample.edition || self.rooms.is_empty() { return self; }
        let mut new = sample; new.account = self.account; new.wore = self.wore; new.left = self.left; new.kept = self.kept; new.quiet = self.quiet; new.own = self.own; new.been = self.been; new.owns = self.owns; new.manner = self.manner; new.half = self.half; (new.lately, new.tone, new.gifs) = (self.lately, self.tone, self.gifs); (new.trying, new.tries, new.passed) = (self.trying, self.tries, self.passed); let mut old = self.rooms.into_iter(); let mut mine = old.next().unwrap_or_else(|| new.rooms[0].clone());
        if mine.era.is_none() { mine.era = new.rooms[0].era.clone(); }
        // saved before pages said so themselves
        if let (Some(m), Some(s)) = (&mut mine.era, &new.rooms[0].era) && (Wear { starter: s.starter, ..m.clone() }) == *s { m.starter = s.starter; }
        new.rooms[0] = mine;
        for r in old { if let Some(n) = new.rooms.iter_mut().skip(1).find(|n| n.id == r.id) { n.look = r.look; if r.talk.len() > n.talk.len() { n.talk = r.talk; } } }
        new
    }
    pub fn find(&self, id: &str) -> Option<usize> { self.rooms.iter().position(|r| r.id == id) }
    /// Which post it is that this is said under. None: it is gone.
    pub fn under(&self, to: To) -> Option<usize> { let To::Under(n) = to else { return None }; let id = self.known.get(n)?; self.posts.iter().position(|p| p.id == *id) }
    /// What is said under the post called that.
    pub fn below(&mut self, id: &str) -> To { To::Under(self.known.iter().position(|k| k == id).unwrap_or_else(|| { self.known.push(id.into()); self.known.len() - 1 })) }
    /// A post has its name from the server now: whatever was said under it goes on under that one.
    pub fn renamed(&mut self, was: &str, is: &str) { for k in &mut self.known { if k == was { *k = is.into(); } } }
    pub fn talk(&self, to: To) -> &[Msg] { match to { To::One(i) => self.rooms.get(i).map_or(&[], |r| &r.talk), To::Many(g) => self.groups.get(g).map_or(&[], |g| &g.talk), To::Under(_) => self.under(to).map_or(&[], |k| &self.posts[k].notes) } }
    pub fn talk_mut(&mut self, to: To) -> &mut Vec<Msg> { match to { To::One(i) => &mut self.rooms[i].talk, To::Many(g) => &mut self.groups[g].talk, To::Under(_) => match self.under(to) { Some(k) => &mut self.posts[k].notes, None => { self.nowhere.0.clear(); &mut self.nowhere.0 } } } }
    /// (what is said under posts is not counted as unread: the bell tells of it)
    pub fn unread(&self, to: To) -> u32 { match to { To::One(i) => self.rooms[i].unread, To::Many(g) => self.groups[g].unread, To::Under(_) => 0 } }
    pub fn unread_mut(&mut self, to: To) -> &mut u32 { match to { To::One(i) => &mut self.rooms[i].unread, To::Many(g) => &mut self.groups[g].unread, To::Under(_) => { self.nowhere.1 = 0; &mut self.nowhere.1 } } }
    /// Everything has a name to be found by, and what was said under a post says whether you said it. (The sample, and houses from before, leave it out.)
    pub fn named(&mut self) {
        let nameless = |t: &mut Vec<Msg>| for (i, m) in t.iter_mut().enumerate() { if m.id.is_empty() { m.id = format!("s{i}"); } }; let me = self.rooms.first().map(|r| r.id.clone()).unwrap_or_default();
        for r in &mut self.rooms { nameless(&mut r.talk); } for g in &mut self.groups { nameless(&mut g.talk); }
        for (i, p) in self.posts.iter_mut().enumerate() { if p.id.is_empty() { p.id = format!("p{i}"); } nameless(&mut p.notes); for m in &mut p.notes { m.me = m.by == me; } }
        for (i, s) in self.stories.iter_mut().enumerate() { if s.id.is_empty() { s.id = format!("t{i}"); } }
    }
    /// Gives everything in the sample a time. What was said keeps the pauses it was written with ("23:41", "23:43"), and every
    /// conversation ends a little longer ago than the one before it, so the sample was always talked in just now. `ago` minutes is counted from now, every time the app opens, so a sample story never runs out.
    pub fn date(&mut self, now: i64, tz: i32) {
        const DAY: i64 = 86_400_000;
        let old = |talk: &mut Vec<Msg>| {
            if talk.iter().all(|m| m.when != 0) { return None; } let mut next = now;
            for m in talk.iter_mut().rev() {
                if m.when != 0 { next = m.when; continue; } let min = m.at.split_once(':').and_then(|(h, m)| Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?)); let Some(min) = min else { continue };
                let local = next + tz as i64 * 60_000; let mut t = local - local.rem_euclid(DAY) + min * 60_000; if t > local { t -= DAY; } m.when = t - tz as i64 * 60_000; next = m.when; m.at.clear();
            }
            // something that happened has no time of its own: it came with what was said before it
            for k in 0..talk.len() { if talk[k].when == 0 { talk[k].when = if k > 0 { talk[k - 1].when + 30_000 } else { talk.iter().find(|m| m.when != 0).map_or(now, |m| m.when) - 30_000 }; } }
            talk.last().map(|m| m.when)
        };
        let mut ends: Vec<(i64, To)> = vec![]; for (i, r) in self.rooms.iter_mut().enumerate() { if let Some(t) = old(&mut r.talk) { ends.push((t, To::One(i))); } if r.ago > 0 { r.fresh = now - r.ago * 60_000; } }
        for (g, k) in self.groups.iter_mut().enumerate() { if let Some(t) = old(&mut k.talk) { ends.push((t, To::Many(g))); } }
        // (what is said in crews is no more or less lately than your chats: they are counted by themselves)
        const SINCE: [i64; 8] = [2, 9, 26, 58, 134, 251, 430, 1140]; ends.sort_by_key(|e| (self.unread(e.1) == 0, -e.0)); let (crews, ends): (Vec<_>, Vec<_>) = ends.into_iter().partition(|e| matches!(e.1, To::Many(g) if !self.groups[g].crew.is_empty()));
        for (k, (end, to)) in ends.into_iter().enumerate().chain(crews.into_iter().enumerate()) { let by = now - (SINCE.get(k).copied().unwrap_or(1140 + (k as i64 - 7) * 1500)) * 60_000 - end; for m in self.talk_mut(to) { m.when += by; } }
        for s in &mut self.stories { if s.ago > 0 { s.when = now - s.ago * 60_000; } }
        for r in &mut self.rooms { for s in r.albums.iter_mut().flat_map(|a| &mut a.stories) { if s.ago > 0 { s.when = now - s.ago * 60_000; } } for n in &mut r.book { if n.ago > 0 { n.when = now - n.ago * 60_000; } } }
        for p in &mut self.posts { if p.ago > 0 { p.when = now - p.ago * 60_000; } for n in &mut p.notes { if n.ago > 0 { n.when = now - n.ago * 60_000; } } }
    }
}
