//! The whole app: four places that never change (the feed, people one after another, chats, friends) and everybody's own page.
//! A shell (Swift, a browser) hands in touches, keys, words, film and what the server says, and shows what comes out. It
//! decides nothing, and nothing here talks to a system: that is how the same app runs on all of them.
use crate::{data::{Card, Mark, Quote, State}, icons, page::*, pen::{BEHIND, EMOJI, POSTER, STAGE, stands, Fix, Glass, Item, Kit, NOCLIP, Pen, Pic, Scene}, text::{Look, Side}, when};
pub use crate::data::{Bond, Crew, Group, Half, House, Msg, Note, Post, Room, Story, To, Wear};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
mod account;
mod hint;
pub mod keys;
pub mod member;
mod desk;
mod early;
mod fall;
mod far;
mod folk;
mod made;
mod mend;
mod hands;
mod link;
mod room;
mod era;
mod lamp;
mod stuck;
mod seat;
mod dress;
mod behind;
pub mod manner;
mod yours;
mod keep;
mod sides;
mod kept;
mod suit; pub(crate) use suit::{Once, pages}; #[cfg(any(test, feature = "trial"))] pub use suit::trial; #[cfg(any(test, feature = "trial"))] mod measured;
pub mod bar;
mod chats;
mod looks;
mod face;
mod feed;
mod more;
mod rest;
mod hang;
mod first;
mod people;
mod papers;
mod quoted;
mod gaps;
mod recall;
mod listed;
mod sought;
mod nudge;
mod faces;
mod number;
mod outside;
mod own;
mod rise;
mod slash;
mod pick;
mod stand;
mod swipe;
mod clear;
pub mod light;
mod card;
mod over;
mod tale;
mod tale_lay;
mod net;
mod play;
mod shelf;
mod edit;
pub mod caption;
mod touch;
mod ways;
mod crews;
mod before;
mod fresh;
mod crewnet;
mod notes;
mod settings;
mod post;
mod stays;
mod clip;
mod together;
mod ring;
mod show;
pub mod browse;
mod leads; mod alone;
mod naming;
mod spoken;
mod write;
mod writing;
pub use spoken::Said;
pub use link::CARD;
pub use edit::Row;
pub use clip::{Clip, runs};
pub use together::Live;
pub use show::Show;
#[cfg(test)] mod tests;
#[cfg(test)] mod tests_page;

/// The footage behind a page that has none.
pub const DARK: u32 = u32::MAX;
const WHITE: [f32; 3] = [1.0; 3];
const BLACK: [f32; 3] = [0.043, 0.043, 0.05];

/// Where you can be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Place { #[default] Feed, Swipe, /// your crews, and one of them (crews.rs)
    Crews, Crew(usize), /// something about a crew that is changed or looked at by itself
    Keep(usize, crews::Part), Chats, People, Page(usize), /// one post with all that was said under it: on a phone it has the window to itself (`House::known`)
    Post(u32), /// what happened to you (notes.rs)
    Notes, /// what can be set, a page for each (settings.rs)
    Settings(settings::Set) }
impl Place { /// is it somebody's page that fills the window?
    fn paged(self) -> bool { matches!(self, Place::Swipe | Place::Page(_)) }
    /// can a conversation be open in it?
    fn talks(self) -> bool { matches!(self, Place::Chats | Place::Crew(_)) } }

/// What the shell has to do.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "do", rename_all = "lowercase")]
pub enum Ask {
    Save, /// pictures and clips to choose from, so many at most. `from`: "camera", taken now; "shelf", those there are; "any": whoever is asked says which
    /// `files`: other files too; from "song": the song of their page
    Pick { most: u32, from: &'static str, files: bool }, /// the language somebody chose for Warren: "th", "en", or "" for what the machine speaks. For the shell's own few words
    Lang { lang: String }, Focus, Blur, Tick, /// somebody wrote while you were not looking
    /// (`path`: what `App::go` opens when they press it)
    Ring { who: String, text: String, path: String }, /// the number on the app's icon
    Badge { n: u32 }, Open { url: String },
    /// ask the server; the answer goes to `App::answer` with the same number
    Call { id: u32, method: String, path: String, body: Option<String> }, /// (`name`: what a file that is no picture is called; it goes up as it is)
    Upload { id: u32, kind: String, key: String, name: Option<String>, /// only this piece of it: from its left, its top, how wide and how high, each 0 to 1. (Of a GIF: of its first picture)
        cut: Option<[f32; 4]> }, /// fetch a file and open it, or (`keep`) put it where this machine keeps what was fetched. How it went comes back through `App::paper_is`
    Paper { url: String, name: String, keep: bool },
    /// keep a line to the server open (or not); what comes in goes to `App::heard`
    Socket { on: bool }, Tell { text: String },
    /// play this song from here (seconds), or be quiet. How it goes comes back through `App::song`, a few times a second
    Song { url: String, play: bool, at: f32 }, /// the system's own way to pass a link on
    Share { url: String, text: String }, Copy { text: String }, /// where you are now, as an address of ours: for a browser's own bar
    At { path: String },
    /// the check that somebody signing up is a person; the token goes to `App::human`
    Human,
    /// paint `App::shot(n)`, `w` by `h` pixels, and send it as a JPEG this good to `PUT path`, bare, with `rev` as `X-Warren-Page`
    Card { id: u32, rev: i64, good: u32, /// 0: the picture for links to your page; 1 and on: the page itself, in pieces
        n: u32, path: String, w: u32, h: u32 },
    /// somebody pressed for it: the system is to be asked whether notifications may be shown. What comes of it is told by `may_notify`
    Notify, /// open where the system says what we may use ("mic"): there it was refused, and only there it can be changed
    Allow { what: &'static str }, /// what was done to the browser one is in with others, in order: the page that carries it passes it on (`warren.hand`, a JSON list)
    Hand { text: String }, /// the system's own way to choose where sound comes out: a phone's loudspeaker, its ear piece, what is in one's ears
    Route, /// all of the screen for the window, or as it was before. (Whoever leaves it in the system's own way: `App::key("small")`)
    Whole { on: bool }, /// the five keys in the system's own glass, or none of that now (keys.rs)
    Bar { bar: Option<keys::Bar> }, /// the picture the app stands under on this machine, by its name in keys.rs; empty: Warren's own
    Icon { name: String }, /// whoever was signed in here is gone: once the house is saved, their pictures go too, those the server sent and those made here that the house does not name
    Forget }
/// The song the shell is playing, as it last said.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tune { pub url: String, pub at: f32, pub length: f32, pub playing: bool }

/// Where the shell should lay its own text field (typing belongs to the system: Thai input, dictation, autocorrect).
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Field { pub id: String, pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub text: String, /// the look of what is typed; `face` is a font file's name, or empty for Inter
    pub size: f32, pub ink: [f32; 3], pub face: String, /// and the one Thai is written in beside it, which has no letters for that
    pub thai: String, /// more than one line; Return still means done, Shift and Return a new one
    pub lines: bool, /// a password: the shell must not show it
    pub secret: bool, /// a page to write on: Return is a new line there, and Command (or Control) with it sends (`App::key("send")`)
    pub page: bool, pub bold: bool, /// how far apart its lines are, for its size (0: 1.42)
    pub lead: f32, /// how large what is not Thai is beside Thai, for its size (0: as large)
    pub latin: f32, /// what lies about a page is dark: the keyboard comes up against that, not against what the words stand on
    pub night: bool, /// it goes on under what lies above and below it: from here to there it can be seen (both 0: all of it)
    pub band: [f32; 2] }
impl Field {
    /// It lies under something above `a` and below `b`: whoever lays a field of their own there cuts it off at both, as what is painted is cut.
    fn cut(&mut self, a: f32, b: f32) {
        if self.page { return; } let [p, q] = if self.band == [0.0; 2] { [f32::NEG_INFINITY, f32::INFINITY] } else { self.band }; let (a, b) = (a.max(p), b.min(q));
        self.band = if a <= self.y - 8.0 && b >= self.y + self.h + 8.0 { [0.0; 2] } else { let a = a.max(0.0); [a, b.clamp(a + 1.0, a.max(1e4) + 1.0)] };
    }
    /// It moves with what it lies on, and so does where it can be seen.
    fn sink(&mut self, by: f32) { self.y += by; if !self.page && self.band != [0.0; 2] { self.band = self.band.map(|v| v + by); } }
}

#[derive(Clone, Copy)]
struct Spring { x: f32, v: f32, to: f32, stiff: f32 }
impl Spring {
    fn at(x: f32, stiff: f32) -> Spring { Spring { x, v: 0.0, to: x, stiff } }
    fn step(&mut self, dt: f32) -> bool {
        let damp = 2.0 * self.stiff.sqrt() * 0.92;
        for _ in 0..4 { self.v += ((self.to - self.x) * self.stiff - self.v * damp) * dt / 4.0; self.x += self.v * dt / 4.0; }
        if (self.to - self.x).abs() < 0.0006 && self.v.abs() < 0.004 { self.x = self.to; self.v = 0.0; }
        self.x != self.to
    }
    fn set(&mut self, x: f32) { *self = Spring::at(x, self.stiff); }
}

/// Something that scrolls by itself. How far each is, and can be, is in `App::rolls`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Pane { Feed, Rail, Tray, List, /// your crews, one of them, what happened, a post with a window to itself
    Crews, Crew(usize), Keep, /// on a wide window: the talks of a crew, beside whatever is open
    Doors, Notes, Settings, Post, Talk(To), Small(To), Side, People, /// on a phone: who asked, whom you asked, whom you may like
    Meet(Bond), Page, /// the window an old page has to talk in
    Window(usize), Over, Looks, /// a picture far longer than the window, read from its top down
    Strip, /// what a conversation can wear
    Dyes, /// whom those are for
    Parts, /// what is laid out to be sent
    Laid, /// the ways to write: the whole ones, then letters, colours, how they move
    Hands(u8), /// the card about somebody, on a phone: pulled down, it goes away
    Near, /// the people in a call
    Circle, /// what can be put on for everybody
    Pick, /// every emoji, and GIFs (pick.rs)
    Picks(pick::Tab), /// the rows over the foot while you dress your page
    Kit(u8), /// what is only looked at before one has it: a crew's front, its talks, one of them; and the years to choose from under it (before.rs)
    Before(u8), /// your moods in a row, and how long one stays (sides.rs); hours and minutes on two wheels
    Moods(u8), Wheel(u8) }
impl Pane { fn across(self) -> bool { matches!(self, Pane::Kit(_) | Pane::Moods(_) | Pane::Circle | Pane::Tray | Pane::Looks | Pane::Dyes | Pane::Parts | Pane::Laid | Pane::Hands(_) | Pane::Meet(_) | Pane::Before(3)) } /// the newest is at the foot, and that is where it rests
    fn hangs(self) -> bool { matches!(self, Pane::Talk(_) | Pane::Small(_) | Pane::Window(_) | Pane::Before(2)) } }

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Nothing, /// the app's own ground: nothing to press, and nothing under it either
    Panel, Pane(Pane), Tab(Place), /// somebody's page
    Card(usize), /// the card about them (card.rs), and closing it
    Who(usize), Leave, Back, /// what happened to you
    Notes, Note(usize), /// something that was said, by its words (recall.rs)
    Recall(recall::Do), Set(settings::Set), /// the words beside a key once more (hint.rs)
    HintsAgain, /// what stands on the five keys; the card (keys.rs, member.rs)
    Keyed(keys::Do), Member(member::Do), Seek, Clear, Shut, Type(&'static str), Enter(&'static str), /// the bar a field lies in, down to the edge of the window: what is pressed there and is nothing else is the field
    Bar(&'static str),
    Talk, /// hands on your page, off it, and what they do there (dress.rs)
    Dress, Done, Dressing(dress::Do), /// not now: what the strip at the foot of a page asked (first.rs)
    Later, /// how this machine shows it: larger, in another language…
    Suit(manner::Set),
    // on a page of an older web (era.rs)
    Visit(usize), Random, Send, Nudge, Grab(usize), Wear(usize), Era(usize), /// your page in that year, from wherever you are
    Year(usize), /// what somebody stuck on their page, by its number (stuck.rs)
    Stuck(usize),
    // talking (chats.rs)
    Open(To), Pop(To), PopShut, Attach, /// every emoji, and GIFs (pick.rs)
    Pick(pick::Do), /// the ways one can write; opens what was hidden in something said
    Hand(hands::Do), Bare(account::About), Menu(To, usize), React(To, usize, usize), /// the same with one that is there already, by its place; what was said is changed (mend.rs)
    Marked(To, usize, usize), Mend(To, usize), /// emoji somebody sent, pressed: they rise for everybody there (rise.rs)
    Burst(To, usize), /// a conversation the way you make it (own.rs)
    Own(own::Do), /// a file that was sent: to see or hear it, to have it; and the photo that is looked at, to have that
    Paper(To, usize), Fetch(To, usize), Take(u32), Reply(To, usize), /// what that one answers: there (quoted.rs)
    Answered(To, usize), Unsay(To, usize), Again(To, usize), Link(To, usize), /// somebody is called in what is being written
    Call(naming::Whom), NoReply, /// the looks a conversation can have, and choosing one of them (`LOOKS`)
    Looks, Looked(suit::found::For), Dye(To, usize), /// how much of other people's style to show
    Quiet(u8), NewChat, Choose(usize), Start,
    // the feed, stories, people
    Like(usize), Post(usize), /// a post, at what was said under it; what was said before what is here
    Below(usize), Before(To), /// to the first of what came while one read further back (stays.rs)
    Latest(Pane), /// what is written under a post is for them only
    Alone(bool), Story(usize), Step(i32), Quick(usize), Peek(u32), Leaf(usize), /// lets the clip that is looked at be heard, or not any more
    Loud, NewStory, NewPost, /// throws away what was left in the window something is made in
    Afresh, Look(usize), Drop(usize), Publish, Turn(i32), Add(usize), Accept(usize), Refuse(usize),
    // you
    Plus, /// putting something up, and changing it afterwards (write.rs)
    Write(write::Do), /// what lies on a story that is made (tale_lay.rs)
    Lay(tale_lay::Do), Door, SignIn, SignOut, /// your account, and what you do not want to see (account.rs)
    Desk(account::Do), /// crews (crews.rs)
    Crew(crews::Do), /// talking out loud (together.rs)
    Be(together::Do), /// watching and listening together (show.rs)
    Show(show::Do), /// a browser everybody here looks at (browse.rs)
    Browse(browse::Do), /// a film or a song on the card of its address, for oneself (alone.rs)
    Lone(alone::Do), /// stories after their day (kept.rs)
    Kept(kept::Do), /// your moods (sides.rs)
    Mood(sides::Do), /// talking by a number (number.rs)
    Number(number::Do), /// a face without a photo (faces.rs)
    Faces(faces::Do), /// this device is to tell of what comes in
    Bell, /// what a page of an older web has on it (play.rs)
    Do(play::Deed) }
struct Hit { c: [f32; 2], half: [f32; 2], r: f32, act: Act }

#[derive(Clone, Copy)]
struct Press { from: [f32; 2], at: [f32; 2], act: Act, t: f32, moved: bool, start: Spot, grab: f32, pace: touch::Pace, mode: Drag }
#[derive(Clone, Copy, PartialEq)]
enum Drag { Tap, Pages, Scroll(Pane), /// something of your page is in the hand (dress.rs)
    Hand, /// one of the photos of what is being made (write.rs); something that lies on a story (tale_lay.rs)
    Thumb, Lay, Window, /// what a hand does to a browser everybody looks at is done to the page in it (browse.rs)
    Browse, /// held long enough to have done something already
    Held, /// fingers only (touch.rs): back to the last screen, a sheet pushed away, the next person's stories
    Back, Sink, Hop, /// the photo that is to be your face (face.rs)
    Face }

pub struct App {
    /// Moving pictures and lines stand as they are this many seconds in: for comparing one system's picture with another's.
    pub stand: Option<f32>, reel: clip::Reel,
    kit: Option<Box<Kit>>, pub house: House, w: f32, h: f32, /// all of the window, from its top to its foot
    full: f32, safe: [f32; 2], keys: f32, time: f32,
    /// how high the bars at the top and (on a phone) at the foot are; `h` is what lies between
    top: f32, foot: f32, lang: crate::say::Lang, dark: bool, still: bool, /// how the machine itself is set, and its window
    given: manner::Given, /// unix milliseconds, when that was, minutes from Greenwich
    wall: (i64, f32), tz: i32, /// where the machine is, as clocks are named after places ("Asia/Bangkok"); empty when it does not say
    zone: String, front: bool, /// what the machine's clock says at this very moment, where it can be asked (unix milliseconds); and whether it was not stopped for a picture
    pub ticks: Option<fn() -> i64>, goes: bool,
    // where you are. `cover` 1: one of the app's own places is over the pages. `deck`: the pages lying one after another
    place: Place, under: Place, cover: Spring, deck: Vec<usize>, go: Spring, /// whose page is laid out already though nobody sees it yet, and since when this one lies still (`lay_ahead`)
    ahead: (Option<usize>, f32), early: early::Early, trail: Vec<ways::Way>, /// what you write under a post goes to whoever made it, and to nobody else; the end of what was said under it is what one looks at, and stays in sight when more is said
    alone: bool, low: bool, /// which of the things in an open post is on its stage, and the way from one to the next (post.rs)
    leaf: post::Leaf, raised: post::Raised, stays: stays::Stays, quoted: quoted::Quoted, sought: sought::Sought, nudges: nudge::Nudges, guise: faces::Guise, number: number::Number, /// nobody is signed in, and somebody looks around all the same (outside.rs)
    around_in: bool, /// may this device tell of what comes in while nobody looks (yours.rs)
    bell: yours::Bell, /// when something was last touched
    stirred: f32, woke: f32, /// what moves behind a talk has a clock of its own: how late it is there, and how fast that goes (post.rs, `breath`)
    air: [f32; 2], /// pictures of pages that are on screen: whose, where, and which part of the page
    covers: Vec<(usize, [f32; 4], [f32; 4])>,
    dress: Spring, /// 0: going past pages, 1: in one of them. Between the two the page stays where it is, and what lies over it comes or goes (clear.rs)
    out: Spring, /// what is asked at the foot of a page (first.rs, `foot_strip`): whether it is there, and how high it is with the air over it
    strip: Spring, strip_high: f32,
    hits: Vec<Hit>, press: Option<Press>, wheel: Option<(f32, f32)>, notch: f32, mouse: [f32; 2], rolls: HashMap<Pane, [f32; 2]>, fling: Option<(Pane, f32)>,
    // words: which field is being typed in, what stands in each of them
    live: &'static str, field: Option<Field>, first: Option<(&'static str, Field)>, typing: bool, texts: HashMap<&'static str, String>, /// what each field is for, and whether what stands in it is nobody else's business: for whoever listens (spoken.rs)
    hints: HashMap<&'static str, (String, bool)>, drafts: HashMap<To, String>, /// photos that lie in a conversation's field and are not sent yet
    laid: HashMap<To, Vec<String>>, /// since when something was typed that is not in the file
    scribbled: Option<f32>,
    // talking
    chat: Option<To>, pop: Option<To>, pops: Spring, re: HashMap<To, String>, menu: Option<(To, String)>, pick: pick::Picker, /// something said is being changed
    mends: Option<mend::Mend>, rise: rise::Rise, falls: fall::Falls, owning: Option<To>, papered: bool, lain: usize, rows: Vec<(To, usize, [f32; 4])>, swiped: usize, advice: hint::Hints, /// the system has glass of its own for the bar; when a stamp came down on the card
    pub glass_here: bool, /// the app can stand under another picture here; which one the shell was told
    pub icons_here: bool, icon_told: Option<String>, stamped: Option<f32>, /// the bar as that glass is to show it, and as it was told last (keys.rs)
    pill_now: Option<keys::Bar>, pill_told: Option<keys::Bar>, toast: Option<(To, f32)>, writing: HashMap<To, (String, f32)>,
    over: Option<over::Over>, lift: Spring, count: u32,
    photos: Vec<String>, asked: HashSet<u32>, wanted: Vec<(u32, String)>, /// pictures that did not come: how often, and when they are asked for again
    misses: HashMap<u32, (u32, i64)>, drawn: usize, /// how each picture is shaped, which may be known before it is here and stays known when it was thrown away
    ratios: HashMap<Pic, f32>, /// those the shell has in its hands at this moment
    here: HashSet<Pic>, stale: Vec<bool>, doors: HashSet<usize>, uses: HashMap<usize, HashSet<Pic>>,
    asks: Vec<Ask>, web: era::Web, /// what stands in for the app's own colours while somebody's style is being drawn (suit.rs)
    skin: Option<bar::Tone>, /// the looks for a conversation are open
    dyeing: bool, /// whom the looks that are shown are for
    part: suit::found::For, shelf: hands::Shelf, /// the post you just put your sticker on, and when
    pasted: Option<(String, f32)>, /// one line at the foot of the window, since when
    notice: Option<(String, f32)>, back: Option<(rest::Back, f32)>, net: net::Net, news: notes::News, /// what is playing
    pub tune: Tune, /// says that whoever is signing up is a person
    token: String, near: card::Near, link: link::Link, mine: account::Account, moods: sides::Moods, /// the address last told to the shell
    told: String, /// what is being typed, when the shell has no text field of its own (edit.rs)
    edit: Option<edit::Edit>, quill: write::Quill, /// how much of the bar's left and right end the window's own buttons take, and those the app draws itself (caption.rs)
    pub corner: [f32; 2], knobs: Option<caption::Caption>,
    den: crews::Den, together: together::Together, shows: show::Shows, webs: browse::Webs, lone: alone::Lone, kept: kept::Kept, leads: leads::Leads, naming: naming::Naming, touch: touch::Touch, /// what this phone is called for notifications
    phone: String,
}

impl App {
    pub fn new(mut house: House) -> App {
        // somebody was signed in when the app was closed: their house is the one to be in
        let mut net = net::Net::default(); if let Some(mine) = house.account.take().filter(|h| !h.rooms.is_empty()) { let mut mine = mine; mine.afresh(net::theirs); net.aside = Some(Box::new(std::mem::replace(&mut house, *mine))); }
        let n = house.rooms.len();
        let mut a = App { falls: Default::default(), reel: clip::Reel::default(), moods: Default::default(), kept: kept::Kept::default(),
            stand: None,
            kit: Some(Box::new(Kit::new(2.0))), house, w: 390.0, h: 844.0, full: 844.0, safe: [0.0; 2], keys: 0.0, time: 0.0, top: bar::TOP, foot: 0.0, lang: Default::default(), dark: false, still: false, given: Default::default(), wall: (0, 0.0), tz: 0, zone: String::new(), front: true, ticks: None, goes: false,
            place: Place::Feed, under: Place::Feed, cover: Spring::at(1.0, 260.0), deck: vec![0], go: Spring::at(0.0, 210.0), ahead: (None, 0.0), early: Default::default(), out: Spring::at(1.0, 300.0), strip: Spring::at(0.0, 300.0), strip_high: 150.0, trail: vec![], covers: vec![],
            dress: Spring::at(0.0, 320.0), hits: vec![], press: None, wheel: None, notch: 0.0, mouse: [-1.0; 2], rolls: HashMap::new(), fling: None,
            live: "", field: None, first: None, typing: false, texts: HashMap::new(), hints: HashMap::new(), drafts: HashMap::new(), laid: HashMap::new(), scribbled: None,
            chat: None, pop: None, pops: Spring::at(0.0, 380.0), re: HashMap::new(), menu: None, pick: Default::default(), mends: None, rise: Default::default(), advice: Default::default(), glass_here: false, icons_here: false, icon_told: None, stamped: None, pill_now: None, pill_told: None, owning: None, papered: false, lain: 0, rows: vec![], swiped: 0, toast: None, writing: HashMap::new(), over: None, lift: Spring::at(0.0, 420.0), count: 0,
            alone: false, low: false, leaf: Default::default(), raised: Default::default(), stays: Default::default(), quoted: Default::default(), sought: Default::default(), nudges: Default::default(), guise: Default::default(), number: Default::default(), around_in: false, bell: Default::default(), stirred: 0.0, woke: 0.0, air: [0.0; 2], photos: vec![], asked: HashSet::new(), wanted: vec![], misses: HashMap::new(), drawn: 0, ratios: HashMap::new(), here: HashSet::new(), stale: vec![true; n], doors: HashSet::new(), uses: HashMap::new(), asks: vec![], web: era::Web::default(), skin: None, dyeing: false, part: Default::default(), shelf: Default::default(), pasted: None, notice: None, back: None, net, news: Default::default(), tune: Tune::default(), token: String::new(), near: Default::default(), link: Default::default(), mine: Default::default(), told: String::new(), den: Default::default(), together: Default::default(), shows: show::Shows::default(), webs: Default::default(), lone: Default::default(), leads: Default::default(), naming: Default::default(), touch: Default::default(), phone: String::new(), edit: None, quill: Default::default(), corner: [bar::CORNER, 0.0], knobs: None,
        };
        a.house.named(); if let Some(o) = &mut a.net.aside { o.named(); } a.drafts_back(); a.hands_back(); if a.net.on() { a.net_wake(); } a
    }
    /// The picture called `key`. It is asked for when it is first drawn, and not before.
    fn pic(&mut self, key: &str) -> Pic {
        if key.is_empty() { return Pic::None; }
        if let Some(i) = self.photos.iter().position(|k| k == key) { let p = Pic::Photo(i as u32); return self.as_made(key, p).unwrap_or(p); }
        self.photos.push(key.into()); let p = Pic::Photo(self.photos.len() as u32 - 1);
        // the server says how a picture is shaped before it comes: "/media/x.jpg?w=960#1.3333"
        if let Some(r) = clip::shape(key) { self.ratios.insert(p, r.max(0.05)); }
        self.as_made(key, p).unwrap_or(p)
    }
    fn face(&mut self, i: usize) -> Pic { let k = self.house.rooms[i].face.clone(); self.pic(&k) }

    // ---- what the shell calls
    pub fn kit(&mut self) -> &mut Kit { self.kit.get_or_insert_with(|| Box::new(Kit::new(2.0))) }
    /// Pictures to load: (number, key). An `emoji:` is one to draw.
    pub fn wants(&mut self) -> Vec<(u32, String)> {
        let kit = self.kit(); let e: Vec<_> = kit.emoji.iter().enumerate().map(|(i, e)| (EMOJI + i as u32, format!("emoji:{e}"))).collect();
        let from = std::mem::replace(&mut self.drawn, e.len()); let mut v = std::mem::take(&mut self.wanted); for k in &mut v { if k.1.starts_with("my-") { k.1 = clip::place(&k.1).into(); } } v.extend(e.into_iter().skip(from)); v.extend(self.kit().emoji_again().into_iter().map(|(n, e)| (n, format!("emoji:{e}")))); v
    }
    /// A picture did not come: no net, or a server that is busy. It is asked for again after a while, later each time, and at once when the
    /// line is back (`net::socket`).
    pub fn missed(&mut self, id: u32) { if !self.asked.contains(&id) { return; } let now = self.now(); let m = self.misses.entry(id).or_default(); *m = (m.0 + 1, now + [2_000, 8_000, 30_000, 120_000].get(m.0 as usize).copied().unwrap_or(600_000)); }
    fn ask_misses(&mut self) {
        let now = self.now(); let due: Vec<u32> = self.misses.iter().filter(|(_, m)| m.1 <= now).map(|(i, _)| *i).collect();
        for i in due { if let Some(m) = self.misses.get_mut(&i) { m.1 = i64::MAX; } let world = if i >= STAGE { Some(i - STAGE) } else if i >= POSTER { Some(i - POSTER) } else { None }; let key = match world { Some(n) => WORLDS.get(n as usize).map(|w| format!("scene/{}", w.id)), None => self.photos.get(i as usize).cloned() }; if let Some(k) = key.filter(|_| self.asked.contains(&i)) { self.wanted.push((i, k)); } else { self.misses.remove(&i); } }
    }
    /// A picture arrived. What was painted without it is painted again.
    pub fn got(&mut self, pic: Pic, w: f32, h: f32) {
        match pic { Pic::Photo(n) => { self.misses.remove(&n); } Pic::Poster(n) => { self.misses.remove(&(POSTER + n)); } _ => {} }
        if let Pic::Poster(n) = pic { self.asked.insert(POSTER + n); }
        self.ratios.insert(pic, w / h); self.here.insert(pic); if matches!(pic, Pic::Still(_)) { return; }
        for (i, used) in &self.uses { if used.contains(&pic) && let Some(s) = self.stale.get_mut(*i) { *s = true; } if used.contains(&pic) { self.web.tried.remove(i); } }
        self.web.lose(pic); if self.near.seen.as_ref().is_some_and(|s| s.3.iter().any(|t| t.pic == pic)) { self.near.seen = None; }
    }
    /// Files of ours that what is shown needs and that are not here: typefaces by name, lists of words as "words/…" (the web only).
    pub fn files(&mut self) -> Vec<String> { std::mem::take(&mut self.kit().ty.wants) }
    /// Those that only something further down needs: they can wait until what is on the screen is there.
    pub fn ahead(&mut self) -> Vec<String> { std::mem::take(&mut self.kit().ty.ahead) }
    /// Some of them came. What was drawn without them is drawn again.
    pub fn came(&mut self) { self.kit().came(); self.ahead.0 = None; self.stale.fill(true); self.web.tried.clear(); self.web.rev += 1; }
    /// A picture was thrown away to make room: it is asked for again when it is next seen.
    pub fn lost(&mut self, pic: Pic) {
        self.here.remove(&pic);
        match pic { Pic::Photo(n) if n < EMOJI => { self.asked.remove(&n); } Pic::Photo(n) => self.kit().lost_emoji(n), Pic::Poster(n) => { self.asked.remove(&(POSTER + n)); } Pic::Board(i) => self.web.unseen(i as usize),
            Pic::Still(i) if i as usize >= era::TRIED => { self.web.tried.remove(&(i as usize)); } Pic::Still(i) => if let Some(s) = self.stale.get_mut(i as usize) { *s = true; }, _ => {} }
    }
    /// Everything that was handed over is gone (another graphics card): it is asked for again as it is seen, and all is drawn anew.
    pub fn afresh(&mut self) { self.kit().clear(); self.web.forget(); self.web.tried.clear(); self.asked.clear(); self.here.clear(); self.wanted.clear(); self.misses.clear(); self.drawn = 0; self.stale.fill(true); }
    /// What stood behind the pages of this world was thrown away.
    pub fn lost_stage(&mut self, world: u32) { self.asked.remove(&(STAGE + world)); }
    /// The pictures on the pages that can be seen: they are painted into one picture, and that is painted again whenever something in it moves.
    pub fn in_use(&self) -> Vec<Pic> { let mut v = self.link.needs.clone(); if !self.covered() { v.extend(self.near().iter().flat_map(|(_, i)| self.web.pics(*i))); } v }
    pub fn film_started(&mut self, world: usize) { self.asked.insert(STAGE + world as u32); for (i, r) in self.house.rooms.iter().enumerate() { if r.page.world == WORLDS[world].id { self.stale[i] = true; } } }
    /// Which films should be running: only the rooms on screen.
    pub fn films(&self) -> Vec<usize> { let mut v = if self.covered() { vec![] } else { self.near() }; if let Some(i) = self.near.who.filter(|_| self.stilled() < 1.0) { v.push((0, i)); } let mut v: Vec<usize> = v.into_iter().filter_map(|(_, i)| self.film_of(i)).collect(); v.sort(); v.dedup(); v }
    /// Pages of an older web that changed since they were last painted: (room, pixels to a point, what to paint).
    pub fn boards(&mut self) -> Vec<(u32, f32, Scene)> { std::mem::take(&mut self.web.ready) }
    /// What time it is: unix milliseconds, and how many minutes ahead of Greenwich the wall is.
    /// Where the machine is, by the name its clock goes by ("Asia/Bangkok"): then times that somebody chose stay right when clocks change there.
    pub fn zone(&mut self, name: &str) { if name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_+-/".contains(&b)) { self.zone = name.into(); } }
    pub fn clock(&mut self, ms: i64, tz: i32) {
        if self.wall.0 == 0 { self.house.date(ms, tz); }
        self.goes = self.ticks.is_some_and(|t| (t() - ms).abs() < 2000); (self.wall, self.tz) = ((ms, self.time), tz); let w = when::wall(ms, tz); if self.web.clock != Some((w.h, w.min)) { self.web.clock = Some((w.h, w.min)); self.web.rev += 1; }
    }
    /// The machine's language ("th", "en-US", …) and whether it is set to dark.
    /// How the song is going: where it is, how long it is, whether it can be heard. `length` 0: not known.
    /// `at` below 0: it cannot be played here, whatever the reason.
    pub fn song(&mut self, at: f32, length: f32, playing: bool) { if at < 0.0 { return self.no_song(); } if playing { self.heard_it(); } let was = self.tune.clone(); self.tune = Tune { url: was.url.clone(), at, length, playing }; if was.playing != playing || was.at.floor() != at.floor() { self.web.rev += 1; } }
    /// The check that somebody is a person gave this. Empty: it failed, or was closed.
    pub fn human(&mut self, token: &str) { if self.signs_in(token) || self.number_human(token) { return; } self.token = token.into(); self.is_human(); }
    /// Is the window the one being looked at?
    pub fn front(&mut self, on: bool) { if self.front && !on { self.net.behind = self.now(); } self.together.new |= self.front != on; self.front = on; if on { self.see(); } }
    /// The pointer is here. Is there something to press?
    pub fn points(&mut self, x: f32, y: f32) -> bool {
        let [x, y] = [x, y].map(|v| self.from_window(v));
        self.mouse = [x, y]; self.near.mouse = true; let act = self.hit([x, y]); self.web_hover([x, y], act == Act::Browse(browse::Do::Face));
        match act { Act::Browse(browse::Do::Face) | Act::Nothing | Act::Panel | Act::Bar(_) | Act::Pane(_) | Act::Grab(_) => false, _ => true }
    }
    pub fn asks(&mut self) -> Vec<Ask> { std::mem::take(&mut self.asks) }
    pub fn is_typing(&mut self, on: bool) { self.typing = on; self.web.rev += 1; if !on { self.web.since = self.time; if !self.asks.contains(&Ask::Focus) { self.quill.ready = false; } } else { self.quill.ready = true; self.see(); } }
    /// Unix milliseconds. By the machine's own clock wherever it can be asked: the frames only say how much time went by for what moves, and that is less than what did whenever one took long, or nobody looked.
    fn now(&self) -> i64 { if self.wall.0 == 0 { 0 } else if let Some(t) = self.ticks.filter(|_| self.goes) { t() } else { self.wall.0 + ((self.time - self.wall.1) * 1000.0) as i64 } }
    /// Somebody is signed in, and nothing of theirs is known here yet: not from the server, and not from the last time.
    pub fn nothing_yet(&self) -> bool { self.net.coming() && self.house.rooms.len() < 2 && self.house.posts.is_empty() && self.house.groups.is_empty() }
    /// The colour of whoever has no year: the one they chose before, or their film's.
    fn own_colour(&self, i: usize) -> [f32; 3] { let r = &self.house.rooms[i]; match self.world(i) { _ if r.page.old.is_some() => r.page.old.map_or([0.0; 3], |o| o.own), PLAIN => OWN[lot(&r.id) % OWN.len()], k => WORLDS[k].mine } }
    fn world(&self, i: usize) -> usize { WORLDS.iter().position(|w| w.id == self.house.rooms[i].page.world).unwrap_or(PLAIN) }
    /// Is one of the app's own places over everything?
    fn covered(&self) -> bool { self.cover.x == 1.0 && self.cover.to == 1.0 }
    /// The pages that can be seen now: (their place in the deck, whose).
    fn near(&self) -> Vec<(usize, usize)> { let n = self.deck.len() - 1; let (a, b) = (self.go.x.floor().max(0.0) as usize, self.go.x.ceil().max(0.0) as usize); let (a, b) = (a.min(n), b.min(n)); if a == b { vec![(a, self.deck[a])] } else { vec![(a, self.deck[a]), (b, self.deck[b])] } }
    /// Whose page is open, or was last.
    fn cur(&self) -> usize { self.deck[(self.go.to.round().max(0.0) as usize).min(self.deck.len() - 1)] }
    fn wide(&self) -> bool { self.w >= 760.0 }
    pub fn place(&self) -> Place { self.place }
    /// How low something may stand: above the tabs, or above a keyboard that covers them.
    fn floor(&self) -> f32 { self.top + self.h - (self.keys - self.foot).max(0.0) }

    // ---- words
    /// Who the words in a field are for.
    fn whom(&self, id: &str) -> Option<To> { match id { "pop" => self.pop, "talk" => if self.place.talks() { self.chat } else if let Place::Page(i) = self.place { Some(To::One(i)) } else { None }, "note" => { let id = self.open_post()?; self.house.known.iter().position(|k| *k == id).map(To::Under) } _ => None } }
    fn text(&self, id: &str) -> String {
        if let Some(to) = self.whom(id) { return self.drafts.get(&to).cloned().unwrap_or_default(); }
        self.texts.get(id).cloned().unwrap_or_default()
    }
    /// The field's words changed (or, `done`, return was pressed).
    pub fn typed(&mut self, text: &str, done: bool) {
        // (the field is told anew at every picture that is drawn. Where those come slowly a shell asks for it in between, and would put the text of the last picture back over the letters typed since)
        let Some(id) = self.field.as_ref().map(|f| f.id.clone()) else { return }; self.letters_in(id.clone(), text, done);
        let now = if done && self.whom(&id).is_some() { self.text(&id) } else { text.to_string() }; if let Some(f) = self.field.as_mut().filter(|f| f.id == id) { f.text = now; }
    }
    fn letters_in(&mut self, id: String, text: &str, done: bool) {
        self.scribbled = Some(self.time); if id == "talk" && self.before_typed(text, done) { return; }
        if let Some(to) = self.whom(&id) {
            if done { if self.names_open() { self.drafts.insert(to, text.into()); if self.naming_key("return") { return; } } return self.send_off(to, text); }
            let was = self.drafts.insert(to, text.into()).unwrap_or_default(); if was.is_empty() != text.is_empty() { self.web.rev += 1; } if !text.is_empty() { self.net_writing(to); } return;
        }
        if id == "word" { return self.rewrite(text, done); } if id == "web" { return self.web_typed(text, done); }
        self.mended(&id);
        let Some(id) = ["find", "recall", "reply", "caption", "story", "login", "pass", "who", "sign", "link", "linkname", "tune", "tunename", "crew-find", "crew-name", "crew-about", "crew-rules", "crew-who", "rank-name", "talk-name", "album", "put", "site", "emoji", "gif", "dye", "mood", number::FIELD].into_iter().find(|k| *k == id).or_else(|| Self::account_field(&id)) else { return };
        if id == "find" && self.text(id) != text { self.sought_anew(); } /* (pasted: all of it came at once) */ let whole = text.chars().count() > self.text(id).chars().count() + 4; self.texts.insert(id, text.into()); if id == "find" || id == "who" { self.seek(); } if id == "recall" { self.recall_typed(true); } if id == "crew-find" && whole && self.lead_pasted(text) { return; } if matches!(id, "crew-find" | "crew-who") { self.crew_seek(); } if id == "put" { self.put_typed(); } if id == "tune" { self.tune_typed(); } if id == number::FIELD { self.number_typed(); } if matches!(id, "emoji" | "gif") { self.pick_typed(id); } if id == "dye" { self.rolls.remove(&Pane::Dyes); }
        if done { self.enter_field(id); }
    }
    /// Return was pressed in a field that is not a conversation.
    fn enter_field(&mut self, id: &'static str) {
        let text = self.text(id).trim().to_string();
        match id {
            "find" => self.sought_go(), "recall" => self.recall_enter(), "mood" => self.mood_enter(), number::FIELD => self.act(Act::Number(number::Do::Enter)),
            "emoji" | "gif" => self.pick_enter(id), "dye" => self.dye_enter(), "crew-find" if self.lead_pasted(&text) => {} "crew-find" | "crew-who" | "crew-about" | "crew-rules" | "put" => self.asks.push(Ask::Blur), "crew-name" | "rank-name" | "talk-name" => self.act(Act::Crew(crews::Do::Save)), "album" => self.album_enter(),
            "reply" => self.answer_story(text), "site" => self.web_visit(), "web" => { let t = self.text("web"); self.web_typed(&t, true); } "sign" => self.sign(text), "link" | "linkname" => self.stick_link(), "tunename" if self.text("tune").is_empty() => { self.live = "tune"; self.asks.push(Ask::Focus); } "tune" | "tunename" => self.stick_song(), "login" => { self.live = "pass"; self.asks.push(Ask::Focus); } "pass" if !matches!(self.over, Some(over::Over::Desk(account::Desk::In))) => self.account_enter(id), "pass" => self.act(Act::SignIn), _ if Self::account_field(id).is_some() => self.account_enter(id), "caption" | "story" => self.asks.push(Ask::Blur), _ => {}
        }
    }
    /// A field at `at`. The one being typed in is the shell's own; the others only show what stands in them.
    /// The field in use, and the one that would be if none is.
    fn fields(&mut self, mut f: impl FnMut(&mut Field)) { for x in [self.field.as_mut(), self.first.as_mut().map(|x| &mut x.1)].into_iter().flatten() { f(x); } }
    fn offer(&mut self, id: &'static str, mut f: Field) { if !f.face.is_empty() { f.thai = crate::text::thai_for(&f.face).into(); } if self.live == id { self.field = Some(f); } else if self.first.is_none() { self.first = Some((id, f)); } }

    /// Somebody said something (the shell's own tests; the server's words come through net.rs).
    pub fn said(&mut self, room: &str, text: String, photo: Option<String>) { let when = self.now(); if let Some(i) = self.house.find(room) { let id = self.name_it(); self.hear(To::One(i), Msg { id, when, text, photo, ..Msg::default() }); } }
    /// A name for something made here.
    fn name_it(&mut self) -> String { self.count += 1; format!("m{}-{}", self.now(), self.count) }
    /// What somebody chose is no picture, or one this machine cannot read.
    pub fn no_photo(&mut self) { self.web.dress.drop = None; self.arrives(None); self.tell("เปิดไฟล์นี้ไม่ได้ ลองรูปอื่น"); }
    /// The song somebody chose for their page: it is being made ready ("coming"), it is here, or why it is not ("bad", "long").
    pub fn add_song(&mut self, key: &str, title: &str, by: &str) { match key { "coming" => self.tell("กำลังเตรียมเพลง"), "bad" => self.tell("เปิดไฟล์เพลงนี้ไม่ได้ ลองไฟล์อื่น"), "long" => self.tell("ไฟล์นี้ใหญ่เกินไป เพลงใส่ได้ไม่เกิน 20 MB"), k => self.own_song(k, title, by) } }
    /// One is ready. It goes where it was asked for (`photos_coming`), wherever one is by now; what nobody announced goes to what is open.
    pub fn add_photo(&mut self, key: &str) {
        if self.arrives(Some(key)) { return; }
        if let Some(over::Over::Make(m)) = &mut self.over { if m.story { m.photos.clear(); } if m.photos.len() < write::MOST { m.photos.push(key.into()); } let id = made::field(m.story); return self.write_in(id); }
        if let Some(over::Over::Desk(account::Desk::Me | account::Desk::Faces)) = self.over { return self.new_face(key); } if let Some(over::Over::Desk(account::Desk::Called(g))) = self.over { return if self.net.on() { self.lay_face(key, face::Whose::Group(g)) } else { self.crowd_face(g, Some((key, None))) }; }
        let id = self.field_now(); let to = self.taker(); if self.over.is_some() && to.is_none() { return; }
        if let Some(to) = to { let v = self.laid.entry(to).or_default(); if v.len() < 10 { v.push(key.into()); } self.scribbled = Some(self.time); self.asks.push(Ask::Tick); return self.write_in(id); }
        match self.place {
            Place::Page(_) => { self.hang(key); }
            Place::Keep(c, crews::Part::Front) => if self.net.on() { self.lay_face(key, face::Whose::Crew(c)) } else { self.crew_face(c, key, None) },
            Place::Crew(c) if self.chat.is_none() => { self.act(Act::Crew(crews::Do::Post(c))); self.add_photo(key); }
            _ => { self.act(Act::NewPost); self.add_photo(key); }
        }
    }
    pub fn key(&mut self, k: &str) {
        if self.naming_key(k) || self.web_key(k) { return; }
        match k {
            "send" => if matches!(self.over, Some(over::Over::Make(_))) { self.act(Act::Publish); },
            "small" => if self.takes_all().is_some() { self.unfill(); },
            "escape" if matches!(self.over, Some(over::Over::Moods)) && !self.typing => if !self.mood_back() { self.act(Act::Shut); },
            "escape" => if self.takes_all().is_some() { self.unfill(); } else if self.before_shuts() {} else if self.write_less() {} else if self.near.who.is_some() { self.card_away(); } else if self.menu.is_some() || self.picking() { self.menu = None; self.pick_shut(); } else if self.unmend() {} else if self.shelf.open && matches!(self.over, Some(over::Over::Post(_))) { self.shelf.open = false; } else if self.over.is_some() { self.act(Act::Shut); } else if self.show_shut() {} else if self.dyeing || self.shelf.open { self.dyeing = false; self.shelf.open = false; } else if self.web.edit.is_some() { self.finish(); self.asks.push(Ask::Blur); } else if self.dress.to > 0.0 { if !self.dress_less() { self.hands_off(false); } }
                else if self.sought_back() {} else if self.typing || !self.text("find").is_empty() { self.texts.remove("find"); self.asks.push(Ask::Blur); } else if self.pop.is_some() { self.act(Act::PopShut); } else if self.can_back() { self.act(Act::Back); },
            "left" | "right" | "up" | "down" if self.dressing() && self.picked().is_some() => self.nudge_picked(k),
            "undo" if self.dressing() => self.act(Act::Dressing(dress::Do::Undo)), "redo" if self.dressing() => self.act(Act::Dressing(dress::Do::Redo)),
            "left" | "right" if self.leaves() > 1 => { let n = self.leaf_now(); self.act(Act::Leaf(if k == "right" { n + 1 } else { n.wrapping_sub(1) })); }
            "left" | "right" | "up" | "down" => { let by = if matches!(k, "right" | "down") { 1 } else { -1 }; if matches!(self.over, Some(over::Over::Story(_))) { if matches!(k, "left" | "right") { self.act(Act::Step(by)); } } else if self.over.is_none() && self.place == Place::Swipe { self.act(Act::Turn(by)); } }
            "delete" => if self.dressing() && self.web.edit.is_none() { self.act(Act::Dressing(dress::Do::Corner(dress::Corner::Off))) },
            "1" | "2" | "3" | "4" | "5" => self.act(Act::Tab(ways::ROOTS[k.parse::<usize>().unwrap_or(1) - 1])),
            "tab" | "backtab" => self.next_field(k == "backtab"),
            "find" => self.sought_by_key(), "new" => self.act(Act::NewChat), "back" => if self.can_back() { self.act(Act::Back) },
            _ => {}
        }
    }

    // ---- touch
    fn over_hit(h: &Hit, p: [f32; 2]) -> bool { let (d, s, c) = ([p[0] - h.c[0], p[1] - h.c[1]], h.r.sin(), h.r.cos()); (d[0] * c + d[1] * s).abs() <= h.half[0] && (d[1] * c - d[0] * s).abs() <= h.half[1] }
    fn hit(&self, p: [f32; 2]) -> Act { self.hits.iter().rev().find(|h| Self::over_hit(h, p)).map_or(Act::Nothing, |h| h.act) }
    /// What would scroll here: the topmost thing that can, under whatever is to be pressed on it.
    fn pane(&self, p: [f32; 2], across: bool) -> Option<Pane> {
        for h in self.hits.iter().rev().filter(|h| Self::over_hit(h, p)) { match h.act { Act::Pane(k) if k.across() == across => return Some(k), Act::Panel | Act::Bar(_) => return None, _ => {} } }
        None
    }
    /// The end a thing can be scrolled to, as it is drawn. Gives back where it is.
    fn roll(&mut self, p: Pane, end: f32) -> f32 { let r = self.rolls.entry(p).or_default(); r[1] = end.max(0.0); r[0] = r[0].clamp(0.0, r[1]); r[0] + self.pulled(p) }
    fn rolled(&self, p: Pane) -> f32 { self.rolls.get(&p).map_or(0.0, |r| r[0]) + self.pulled(p) }
    /// Gives back how much of it there was no room for.
    fn slide(&mut self, p: Pane, d: [f32; 2]) -> f32 {
        if p == Pane::Page { self.turn_page(d[1]); return 0.0; } if p == Pane::Near { self.near.pull = (self.near.pull + d[1]).max(0.0); return 0.0; } if p == Pane::Looks { self.leaf_by(d[0]); return 0.0; } if !self.near.held { self.card_away(); }
        let r = self.rolls.entry(p).or_default(); let by = if p.across() { -d[0] } else if p.hangs() { d[1] } else { -d[1] }; let was = r[0]; r[0] = (r[0] + by).clamp(0.0, r[1]); let left = was + by - r[0]; let (now, end) = (r[0], r[1]);
        if matches!(p, Pane::Window(_)) { self.web.rev += 1; } if now != was { self.menu = None; self.stays_put(p); self.seek_no_more(); }
        if now == end && by > 0.0 && let Pane::Talk(to) | Pane::Small(to) = p { self.net_older(to); }
        if (p == Pane::Post || p == Pane::Over && matches!(self.over, Some(over::Over::Post(_)))) && (now != was || !self.raised.on()) { self.low = now == end && end > 0.0; self.raised.by_hand(); }
        if p == Pane::Feed && end - now < 600.0 && by > 0.0 { self.net_more(); } left
    }
    pub fn down(&mut self, x: f32, y: f32) {
        let [x, y] = [x, y].map(|v| self.from_window(v));
        self.stir();
        let act = if self.caught(y) { Act::Panel } else { self.aim([x, y]) }; self.mouse = [x, y]; self.quill.at = [x, y];
        let mut p = Press { from: [x, y], at: [x, y], act, t: self.time, moved: false, start: Spot { x: 0.0, y: 0.0, w: 0.0, r: 0.0 }, grab: self.go.x, pace: Default::default(), mode: Drag::Tap };
        if self.dressing() { self.web.dress.at = [x, y]; p.act = self.meant(act, [x, y]); if let Act::Dressing(d) = p.act && self.grasp(d, [x, y], false) { p.mode = Drag::Hand; } }
        if self.face_held(act, [x, y]) { p.mode = Drag::Face; }
        self.web.swap = None;
        if let Act::Grab(g) = act { p.mode = Drag::Window; let m = self.dragged(self.cur(), g); p.start = Spot { x: m[0], y: m[1], w: 0.0, r: 0.0 }; }
        if act == Act::Browse(browse::Do::Face) { p.mode = Drag::Browse; }
        // the words stay in hand while something that belongs to them is pressed; on a phone a press on what was said puts the keyboard away
        let stays = matches!(act, Act::Answered(..) | Act::Type(_) | Act::Bar(_) | Act::Latest(_) | Act::Enter("web") | Act::Talk | Act::Panel | Act::Send | Act::Nudge | Act::Grab(_) | Act::Dressing(dress::Do::Face(_) | dress::Do::Ink(_) | dress::Do::Cut(_)) | Act::Pick(_) | Act::Hand(_) | Act::Bare(_) | Act::Mend(..) | Act::Marked(..) | Act::Burst(..) | Act::Own(_) | Act::Call(_) | Act::Attach | Act::Write(_) | Act::Lay(_) | Act::Publish | Act::Drop(_) | Act::Reply(..) | Act::NoReply | Act::Menu(..) | Act::React(..) | Act::Looks | Act::Looked(_) | Act::Dye(..) | Act::Clear | Act::Do(play::Deed::Key(_))) || (self.wide() && matches!(act, Act::Pane(Pane::Talk(_) | Pane::Small(_) | Pane::Window(_))));
        // (a page that is written on can be moved about under one's thumb: only a press beside the words puts the keyboard away, see `up`)
        let stays = stays || matches!(act, Act::Browse(_)) && self.live == "web";
        if self.typing && !stays && !(act == Act::Pane(Pane::Over) && self.field.as_ref().is_some_and(|f| f.page)) { self.asks.push(Ask::Blur); }
        self.press = Some(p); if p.mode == Drag::Browse { self.web_down([x, y]); }
    }
    pub fn moved(&mut self, x: f32, y: f32) { let [x, y] = [x, y].map(|v| self.from_window(v)); self.goes([x, y]); }
    fn goes(&mut self, [x, y]: [f32; 2]) {
        self.stir();
        self.mouse = [x, y]; let Some(mut p) = self.press.take() else { return };
        let d = [x - p.from[0], y - p.from[1]];
        if !p.moved && d[0].hypot(d[1]) > self.slop() {
            p.moved = true;
            if p.mode == Drag::Tap && let Act::Write(write::Do::Thumb(k)) = p.act && self.thumb_up(k, [x, y]) { p.mode = Drag::Thumb; }
            if p.mode == Drag::Tap && let Act::Lay(d) = p.act && self.lay_up(d, p.from) { p.mode = Drag::Lay; }
            if p.mode == Drag::Tap { let across = d[0].abs() > d[1].abs(); p.mode = if let Some(m) = self.swept(&p, across, d) { p.from = [x, y]; m } else if let Some(k) = self.pane(p.from, across) { Drag::Scroll(k) } else if !across && self.place == Place::Swipe && self.over.is_none() { Drag::Pages } else { Drag::Tap }; }
        }
        let step = [x - p.at[0], y - p.at[1]]; p.pace.moved(step);
        match p.mode {
            Drag::Pages if p.moved => self.pull(p.grab, -d[1] / self.view()[1]),
            Drag::Scroll(k) if p.moved => self.tug(k, step),
            Drag::Back | Drag::Sink | Drag::Hop => self.sweep(p.mode, [x - p.from[0], y - p.from[1]]),
            Drag::Window => if let Act::Grab(g) = p.act { let z = self.zoom(); self.drag(g, [p.start.x + d[0] / z, p.start.y + d[1] / z]); },
            Drag::Browse if p.moved || !self.touch.on => self.web_drag([x, y], step),
            Drag::Hand if p.moved => self.pull_along([x, y]), Drag::Thumb => self.thumb_to([x, y]), Drag::Lay => self.lay_to([x, y]), Drag::Face => self.face_to(p.act, [x, y], step),
            _ => {}
        }
        p.at = [x, y];
        self.press = Some(p);
    }
    pub fn up(&mut self) {
        let Some(p) = self.press.take() else { return };
        if p.mode == Drag::Hand { self.let_go(); } self.thumb_down(); self.lay_down(); let v = p.pace.speed(); if self.touch.on { self.mouse = [-1.0; 2]; } if !matches!(p.mode, Drag::Scroll(_)) { self.throw(Pane::Page, [0.0; 2]); }
        if !p.moved && p.act == Act::Pane(Pane::Over) && !self.wide() && self.typing && self.field.as_ref().is_some_and(|f| f.page) { self.asks.push(Ask::Blur); }
        match p.mode {
            Drag::Pages if p.moved => self.settle(p.grab.round(), -v[1] / self.view()[1]),
            Drag::Scroll(Pane::Near) if p.moved => if self.near.pull > 80.0 || v[1] > 500.0 { self.card_away(); },
            Drag::Scroll(k) if p.moved => self.throw(k, v),
            Drag::Back | Drag::Sink | Drag::Hop => self.swept_to(p.mode, [p.at[0] - p.from[0], p.at[1] - p.from[1]], v),
            Drag::Browse => { if p.moved { self.web_thrown(v); } self.web_up(p.at, p.moved, p.t) }
            Drag::Tap if p.act == Act::Show(show::Do::Seek) => self.show_seek(p.at[0]), Drag::Tap if p.act == Act::Show(show::Do::Soft) => { self.press = Some(p); self.softened(); self.press = None; }
            Drag::Tap if p.act == Act::Lone(alone::Do::Seek) => self.alone_seek(p.at[0]),
            Drag::Tap | Drag::Hand if !p.moved => self.step_into(p.act),
            _ => {}
        }
    }
    /// Pulls the pages past each other, never further than the next one.
    fn pull(&mut self, from: f32, by: f32) { let n = self.deck.len() as f32 - 1.0; let raw = from + by.clamp(-1.0, 1.0); self.go.x = if raw < 0.0 { raw * 0.35 } else if raw > n { n + (raw - n) * 0.35 } else { raw }; self.go.v = 0.0; self.go.to = self.go.x; }
    /// Let go: a sixth of the way, or a flick, is enough for the next one.
    fn settle(&mut self, from: f32, speed: f32) { let n = self.deck.len() as f32 - 1.0; self.go.v = speed; let d = self.go.x + speed.clamp(-3.0, 3.0) * 0.2 - from; let to = from + if d.abs() > 0.16 { d.signum() } else { 0.0 }; self.turn_to(to.clamp(0.0, n)); }
    fn turn_to(&mut self, to: f32) { if self.go.to != to { self.go.to = to; self.asks.push(Ask::Tick); } }
    /// Here a notch of the mouse counts, one by one: it is handed over whole, not in pieces that glide.
    pub fn by_notch(&self, x: f32, y: f32) -> bool { matches!(self.pane([x, y].map(|v| self.from_window(v)), false), Some(Pane::Wheel(_))) }
    /// Two fingers on a trackpad, or a wheel. `phase`: 0 a wheel's notch, 1 moving, 2 let go, 3 gliding on by itself.
    pub fn wheel(&mut self, x: f32, y: f32, dx: f32, dy: f32, phase: u32) {
        let [x, y, dx, dy] = [x, y, dx, dy].map(|v| self.from_window(v));
        self.stir();
        if phase == 2 { self.leaf_go(0.0); if let Some((from, v)) = self.wheel.take() { self.settle(from, v); } return; }
        let across = dx.abs() > dy.abs(); if phase != 3 { self.fling = None; }
        if self.hit([x, y]) == Act::Browse(browse::Do::Face) { return self.web_roll([x, y], [dx, dy]); } if self.face_wheel([x, y], dy, phase) { return; }
        // the things in a post one after another: a notch is a whole one, and what glides on by itself after two fingers let go is nothing more
        if across && self.wheel.is_none() && self.pane([x, y], true) == Some(Pane::Looks) && matches!(phase, 0 | 3) { if phase == 0 && dx.abs() > 1.0 && self.time - self.notch > 0.35 { self.notch = self.time; let n = self.leaf_now(); self.leaf_to(if dx < 0.0 { n + 1 } else { n.wrapping_sub(1) }); } return; }
        if self.wheel.is_none() && let Some(k) = self.pane([x, y], across) { if let Pane::Wheel(k) = k { self.sheet_wheel(k, dy); } else { self.slide(k, [dx, dy]); } return; }
        if self.place != Place::Swipe || self.over.is_some() || phase == 3 || matches!(self.hit([x, y]), Act::Panel | Act::Bar(_)) { return; }
        // one page after another: they follow the fingers, and a notch is a whole one
        if phase == 0 { if dy.abs() > 1.0 && self.time - self.notch > 0.35 { self.notch = self.time; self.act(Act::Turn(if dy < 0.0 { 1 } else { -1 })); } return; }
        let (from, v) = self.wheel.unwrap_or((self.go.x.round(), 0.0));
        self.pull(from, self.go.x - from - dy / self.view()[1]); self.wheel = Some((from, v * 0.6 - dy / self.view()[1] * 0.4 * 60.0));
    }

    // ---- going somewhere
    /// Straight to somebody's page: from a notification, a link.
    pub fn enter(&mut self, room: &str) { if let Some(i) = self.house.find(room) { self.lamp_as_it_was(); self.show(Place::Page(i)); self.cover.set(0.0); } }
    /// What is being looked at has been read.
    fn see(&mut self) { for to in [self.pop, self.whom("talk")].into_iter().flatten() { if self.sees(to) { self.read(to); } } }

    // ---- doing things
    fn act(&mut self, a: Act) {
        self.hint_by(); if self.join_first(a) { return; }
        if self.menu.is_some() && !matches!(a, Act::Menu(..) | Act::React(..)) { self.menu = None; }
        if self.picking() && !matches!(a, Act::Pick(_) | Act::Keyed(_) | Act::Panel | Act::Nothing | Act::Pane(Pane::Picks(_)) | Act::Type("emoji" | "gif")) { self.pick_shut(); }
        if matches!(a, Act::Open(_) | Act::Pop(_) | Act::PopShut | Act::Back | Act::Tab(_)) { self.dyeing = false; self.shelf.open = false; self.unmend(); }
        if !matches!(a, Act::Seek | Act::Type(_) | Act::Bar(_) | Act::Clear | Act::Panel | Act::Pane(_) | Act::Nothing) { self.sought_past(); }
        // whatever is done from the card is the end of it, but for how you stand with them
        if let Act::Card(i) = a && self.near.who == Some(i) { self.near.grown = self.covers.first().copied().filter(|c| c.0 == i); }
        if self.near.who.is_some() && !matches!(a, Act::Who(_) | Act::Add(_) | Act::Accept(_) | Act::Refuse(_) | Act::Panel | Act::Pane(_)) { self.card_away(); }
        if matches!(a, Act::Tab(_)) && self.out_here() { self.around_in = true; }
        match a {
            // you know who you are: your face is the way to your own page, wherever it is
            Act::Who(0) => self.act(Act::Card(0)), Act::Who(i) => self.card_up(i, true), Act::Leave => {}
            // the one you are in: first back to it, then to its beginning
            Act::Tab(p) if self.over.is_none() && self.place == p && (self.wide() || self.trail.is_empty()) => { self.trail.clear(); match p { Place::Feed => { self.rolls.remove(&Pane::Feed); self.net_fresh(); } Place::People => { self.rolls.remove(&Pane::People); } Place::Crews => { self.rolls.remove(&Pane::Crews); } Place::Swipe => self.show(p), _ => { self.rolls.remove(&Pane::List); } } }
            Act::Tab(p) if self.over.is_none() && self.can_back() && p == self.root() => self.to_root(),
            Act::Tab(p) => { self.texts.remove("find"); self.show(p); }
            Act::Back if self.web_whole() => self.web_deed(browse::Do::Small), Act::Back if self.takes_all().is_some() && !self.low_window() => self.unfill(), Act::Back => self.back(), Act::Notes => self.show(Place::Notes), Act::Note(k) => self.to_note(k), Act::Set(s) => self.set(s),
            Act::Card(i) => self.show(Place::Page(i)),
            Act::Clear => { self.texts.remove("find"); self.asks.push(Ask::Focus); }
            Act::Seek => { if self.place != Place::People { self.show(Place::People); } self.over = None; self.asks.retain(|a| *a != Ask::Blur); self.live = "find"; self.asks.push(Ask::Focus); }
            Act::Type(id) | Act::Bar(id) => self.write_soon(id), Act::Latest(p) => self.to_new(p),
            Act::Enter(id) => self.enter_field(id),
            Act::Dress | Act::Done => { self.tinker(a); if a == Act::Done { self.card_now(); self.ask_open(); } } Act::Dressing(d) => self.dress_act(d), Act::Later => self.later(), Act::Suit(s) => self.suit_me(s),
            Act::Pane(Pane::Page) if self.dressing() => self.bare_pressed(),
            Act::Hand(d) => self.hand_deed(d), Act::Pick(d) => self.pick_deed(d), Act::Bare(a) => self.bare(a), Act::Take(n) => self.keep_photo(n),
            Act::Open(_) | Act::Pop(_) | Act::PopShut | Act::Attach | Act::Call(_) | Act::Menu(..) | Act::React(..) | Act::Marked(..) | Act::Mend(..) | Act::Answered(..) | Act::Burst(..) | Act::Own(_) | Act::Paper(..) | Act::Fetch(..) | Act::Reply(..) | Act::Unsay(..) | Act::Again(..) | Act::Link(..) | Act::Looks | Act::Looked(_) | Act::Dye(..) | Act::NoReply | Act::NewChat | Act::Choose(_) | Act::Start => self.chatter(a),
            Act::Turn(by) => { let n = self.deck.len() as f32 - 1.0; self.turn_to((self.go.to.round() + by as f32).clamp(0.0, n)); }
            Act::Plus if self.place == Place::Crews && self.over.is_none() => self.act(Act::Crew(crews::Do::New)),
            Act::Like(_) | Act::Post(_) | Act::Below(_) | Act::Before(_) | Act::Alone(_) | Act::Story(_) | Act::Step(_) | Act::Quick(_) | Act::Peek(_) | Act::Quiet(_) | Act::HintsAgain | Act::Leaf(_) | Act::Loud | Act::NewStory | Act::NewPost | Act::Afresh | Act::Look(_) | Act::Drop(_) | Act::Publish | Act::Shut | Act::Plus | Act::Door | Act::SignIn | Act::SignOut => self.raise(a),
            Act::Desk(d) => self.desk(d), Act::Number(d) => self.number(d), Act::Faces(d) => self.faces_do(d), Act::Bell => self.bell_on(), Act::Crew(d) => self.crew_do(d), Act::Write(d) => self.write_deed(d), Act::Lay(d) => self.lay_deed(d), Act::Be(d) => self.be(d), Act::Show(d) => self.show_deed(d), Act::Browse(d) => self.web_deed(d), Act::Keyed(d) => self.keys_deed(d), Act::Member(d) => self.member_deed(d), Act::Lone(d) => self.lone(d), Act::Kept(d) => self.kept_deed(d), Act::Recall(d) => self.recall_deed(d), Act::Mood(d) => self.mood_deed(d),
            Act::Add(_) | Act::Accept(_) | Act::Refuse(_) => self.befriend(a),
            Act::Do(d) => self.deed(d), Act::Stuck(k) => self.press_stuck(k),
            a => self.surf(a),
        }
    }

    /// Moves everything on by `dt` seconds. False when nothing but the film is moving.
    pub fn tick(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.05); if !self.misses.is_empty() { self.ask_misses(); }
        self.time += dt; if let Some(p) = &mut self.press { p.pace.tick(dt); }
        // the field let go of the words for good, not only on its way to the next ones
        if self.web.edit.is_some() && !self.typing && !self.web.dress.mends() && self.time - self.web.since > 0.5 { self.finish(); }
        if let Some(p) = self.press && !p.moved && p.mode == Drag::Tap && self.time - p.t > 0.42 {
            if self.hold_page(p.from) { self.press = Some(Press { mode: Drag::Hand, ..p });
            } else if let Some((to, k)) = self.said_at(p.from) { self.act(Act::Menu(to, k)); self.asks.push(Ask::Tick); self.press = Some(Press { mode: Drag::Held, ..p });
            } else if self.dots_at(p.from) { self.asks.push(Ask::Tick); self.press = Some(Press { mode: Drag::Held, ..p }); }
            // one of the five, held: what stands on them is one's own
            else if self.net.on() && matches!(self.hit(p.from), Act::Tab(_)) && self.place != Place::Settings(settings::Set::Keys) { self.act(Act::Set(settings::Set::Keys)); self.asks.push(Ask::Tick); self.press = Some(Press { mode: Drag::Held, ..p }); }
        }
        if let Some(p) = self.press && self.touch.on && !p.moved && p.mode == Drag::Browse && self.time - p.t > 0.55 { self.web_other(p.from); self.asks.push(Ask::Tick); self.press = Some(Press { mode: Drag::Held, ..p }); }
        let held = matches!(self.press, Some(p) if p.mode == Drag::Pages) || self.wheel.is_some(); let early = std::mem::take(&mut self.early.on);
        let mut on = !held && self.go.step(dt);
        on |= self.leaf_on(dt) | self.rising() | self.going() | self.quoting() | self.shakes() | std::mem::take(&mut self.sought.again); self.strip.to = if self.strip_on() { 1.0 } else { 0.0 }; if self.still { self.strip.set(self.strip.to); } for s in [&mut self.strip, &mut self.cover, &mut self.out, &mut self.dress, &mut self.pops, &mut self.lift] { on |= s.step(dt); }
        if let Some(s) = &mut self.quill.big { on |= s.step(dt); } on |= self.glide(dt); let goes = on || held;
        if self.pop.is_some() && self.pops.to == 0.0 && self.pops.x <= 0.01 { self.pop = None; }
        if self.toast.is_some_and(|t| self.time - t.1 > 5.0) { self.toast = None; } if self.notice.as_ref().is_some_and(|t| self.time - t.1 > if self.undoes().is_some() { rest::UNDO } else { 4.0 }) { self.notice = None; self.back = None; } self.asked_enough();
        self.writing.retain(|_, w| w.1 > self.time); let at = self.at(); if at != self.told { self.told = at.clone(); self.asks.push(Ask::At { path: at }); }
        self.story_on(dt); on |= self.card_on(dt); if on || held || self.fling.is_some() || self.reel_waits() { self.early.moved = self.time; } on |= self.together_on(dt); on |= self.rise_on(); on |= self.falls_on(); self.airs(dt); on |= self.ring_on(); on |= self.web_on(dt); let sec = self.show_on(); self.play_on(dt); self.net_tick(); self.leads_tick(); self.naming_tick(); self.pick_tick(); self.dyes_on(); self.news_on(); self.keep_on(); on |= self.sides_on(dt); self.scribbling(); on |= self.glides_on(); on |= self.hands_on(dt) || self.lamp_on(); on |= self.before_goes(dt);
        // the sample's people are nobody: only what somebody real wrote is worth a number on the icon
        let n = if self.net.on() { self.unheard() } else { 0 }; if self.net.badge != Some(n) { self.net.badge = Some(n); self.asks.push(Ask::Badge { n }); }
        self.stamp_month(); self.icon_said(); on |= self.hint_on() || self.stamped.is_some_and(|t| self.time - t < 0.5); self.page_on(goes); self.show_page(); on || held || sec || self.reel_waits() || self.press.is_some() || self.web.play.wait.is_some() || early
    }

    /// Is this picture here by now?
    fn is_here(&self, p: Pic) -> bool { self.here.contains(&p) }
    /// Doors that no longer look like their room, of those that were seen.
    pub fn stills(&mut self, ready: impl Fn(usize) -> bool) -> Vec<(u32, Scene)> {
        if matches!(self.press, Some(p) if p.mode == Drag::Hand) { return vec![]; }
        let far: Vec<u32> = self.doors.iter().filter(|i| **i < era::TRIED && self.worn(**i).is_none()).map(|i| self.world(*i)).filter(|w| !ready(*w)).map(|w| w as u32).collect(); for w in far { self.stage(w); }
        let mut seen: Vec<usize> = self.doors.iter().copied().filter(|i| if *i >= era::TRIED { !self.web.tried.contains(i) } else { self.stale.get(*i) == Some(&true) && (self.worn(*i).is_some() || ready(self.world(*i))) }).collect(); seen.sort();
        // one a frame, so opening the app does not stall
        let Some(i) = seen.first().copied() else { return vec![] };
        let scene = if i >= era::TRIED { self.web.tried.insert(i); self.try_on(i - era::TRIED, 0.0) } else { self.stale[i] = false; self.door(i) }; self.wish(&scene.items);
        self.uses.insert(i, scene.items.iter().map(|i| i.pic).filter(|p| matches!(p, Pic::Photo(_) | Pic::Poster(_))).collect());
        self.ratios.insert(Pic::Still(i as u32), scene.size[0] / scene.size[1]); vec![(i as u32, scene)]
    }
    /// Asks for the pictures in something that was just drawn, the first time each is seen.
    fn wish(&mut self, items: &[Item]) { if self.early.hush { return; } for i in items { if let Pic::Photo(n) = i.pic && n < EMOJI && !self.asked.contains(&n) && let Some(k) = self.photos.get(n as usize) { self.asked.insert(n); self.wanted.push((n, k.clone())); }
        if let Pic::Poster(n) = i.pic && n as usize != PLAIN && let Some(w) = WORLDS.get(n as usize) && self.asked.insert(POSTER + n) { self.wanted.push((POSTER + n, format!("scene/{}", w.id))); } } }
    /// Something stands in this world: it needs what is behind it, until the film runs.
    fn stage(&mut self, n: u32) { if n as usize == PLAIN { return; } if let Some(w) = WORLDS.get(n as usize) && self.asked.insert(STAGE + n) { self.wanted.push((STAGE + n, format!("scene/{}", w.id))); } }
    fn scene(&self, i: usize, at: [f32; 2], size: [f32; 2], cut: Option<[f32; 4]>, items: Vec<Item>) -> Scene {
        if self.worn(i).is_some() { return Scene { film: DARK, at, size, grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut, items }; }
        self.filmed(self.world(i), Scene { film: DARK, at, size, grade: [1.0; 4], focus: 0.5, cut, items })
    }
    /// The same with this footage behind it, the way that place is lit.
    fn filmed(&self, k: usize, s: Scene) -> Scene { if k == PLAIN { return Scene { film: DARK, grade: [1.0, 1.0, 1.0, 0.0], ..s }; } let w = &WORLDS[k]; Scene { film: k as u32, grade: [w.exposure, w.contrast, w.colour, if self.wide() { 0.5 } else { 0.42 }], focus: if s.size[0] > s.size[1] { 0.5 } else { w.focus }, ..s } }
    fn pen(&mut self, f: impl FnOnce(&mut App, &mut Pen)) -> Vec<Item> {
        let Some(mut kit) = self.kit.take() else { return vec![] };
        // a picture's shape may become known while drawing (pic), so what was learned is put back together after
        let ratios = std::mem::take(&mut self.ratios);
        let ratio = |p: Pic| ratios.get(&p).copied().unwrap_or(1.0); let here = |p: Pic| ratios.contains_key(&p);
        let mut pen = Pen { kit: &mut kit, items: vec![], op: 1.0, clip: NOCLIP, ratio: &ratio, here: &here };
        f(self, &mut pen);
        let items = pen.items;
        self.kit = Some(kit); let new = std::mem::replace(&mut self.ratios, ratios); self.ratios.extend(new);
        items
    }

    pub fn frame(&mut self) -> Vec<Scene> {
        self.lay_ahead(); self.make_early();
        if self.kit().full { self.kit().clear(); self.web.forget(); } self.touch.brow = self.bars_in().0.ink;
        self.together.panes.clear(); self.shows.pane = None; self.alone_anew(); self.quill.foot = None; self.reel.few.clear(); self.hits.clear(); self.field = None; self.first = None; self.doors.clear(); self.rows.clear(); self.near.spots.clear(); self.near.panes.clear(); self.near.main = None; self.whole_window(); if let Some(to) = self.takes_all() { return self.frame_filled(to); }
        let near = if self.covered() { vec![] } else { self.near() };
        self.card_measured(); for (_, i) in &near { self.compose(*i); } self.come_alive();
        let (many, [top, high]) = (near.len() > 1, self.view()); let open = self.over.is_none() && self.cover.to == 0.0;
        let mut scenes: Vec<Scene> = near.into_iter().map(|(k, i)| {
            let dy = ((k as f32 - self.go.x) * high).round();
            let from = self.hits.len(); let live = open && (!many || i == self.cur());
            let items = self.pen(|a, pen| a.page(pen, i, live)); self.heard_at(1.0, top + dy);
            for h in &mut self.hits[from..] { h.c[1] += top + dy; }
            self.fields(|f| { f.sink(top + dy); f.cut((top + dy).max(top), (top + dy + high).min(top + high)); });
            let s = self.scene(i, [0.0, top + dy], [self.w, high], Some([0.0, (top + dy).max(top), self.w, (top + dy + high).min(top + high)]), items); match self.film_behind(i) { Some(k) => self.filmed(k, s), None => s }
        }).collect();
        self.look_under(&scenes); let mut items = self.pen(|a, pen| a.over_all(pen)); self.wish(&items);
        for s in &scenes { self.wish(&s.items); if !stands(s.film) { self.stage(s.film); } }
        // the place, and then the bars with whatever lies over both: they show what is under them
        let bars = self.touch.bars.min(items.len()); let up = items.split_off(bars); self.touch.lifted = self.touch.lifted.saturating_sub(bars); self.look_at_reel(&items, &up);
        let flat = |film: u32, items: Vec<Item>| Scene { film, at: [0.0; 2], size: [self.w, self.full], grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items };
        scenes.push(flat(DARK, items)); scenes.push(flat(BEHIND, up));
        let mut scenes = self.slid(scenes); if self.field.is_none() && let Some((id, f)) = self.first.take() { self.live = id; self.field = Some(f); }
        if self.edit.is_some() { self.words_frame(); let words = self.pen(|a, pen| a.words_draw(pen)); if let Some(s) = scenes.last_mut() { s.items.extend(words); } }
        let card = self.card(); let over = !card.is_empty() || self.over.is_some() || self.menu.is_some() || !self.covered() || self.pop.is_some() && self.pops.x < 0.995; self.panes_done(over); self.show_done(over); self.alone_done(); scenes.extend(card); let strip = self.call_strip(); scenes.extend(strip); let word = self.toasts(); scenes.extend(word); let ring = self.ring_shown(); scenes.extend(ring); self.read_the_top(&scenes); self.pill_said();
        scenes
    }
    /// While one looks at somebody's page, the next one's is laid out once for nobody to see: their letters are made and their pictures
    /// asked for in that quiet moment, and not in the frames in which the page flies in.
    fn lay_ahead(&mut self) {
        if self.place != Place::Swipe || self.cover.x > 0.0 || self.go.x != self.go.to || self.kit.as_ref().is_none_or(|k| k.heard.is_some()) { self.ahead = (None, self.time); return; }
        let Some(i) = self.deck.get(self.go.to.round().max(0.0) as usize + 1).copied() else { return }; if self.ahead.0 == Some(i) || self.time - self.ahead.1 < 0.1 { return; }
        // (its letters a few at a time, in case somebody goes on in the meantime)
        if self.worn(i).is_some() && !self.kit().full && !self.letters(i, early::FEW, false) { self.early.on = true; return; }
        self.ahead.0 = Some(i); self.compose(i); let items = self.pen(|a, pen| a.page(pen, i, false)); self.wish(&items);
    }
    /// A film, or the browser everybody looks at, and nothing else (show.rs, `takes_all`).
    fn frame_filled(&mut self, to: To) -> Vec<Scene> {
        self.touch.lifted = 0; let items = self.pen(|a, pen| { a.touch.page = (pen.kit.heard.as_ref().map_or(0, |h| h.len()), a.hits.len()); a.covers.clear(); a.filling(pen, to); a.touch.bars = pen.items.len(); }); self.wish(&items); if self.field.is_none() && let Some((id, f)) = self.first.take() { self.live = id; self.field = Some(f); }
        let mut scenes = vec![Scene { film: DARK, at: [0.0; 2], size: [self.w, self.full], grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items }]; self.panes_done(false); self.show_done(false); let word = self.toasts(); scenes.extend(word); let ring = self.ring_shown(); scenes.extend(ring); self.read_the_top(&scenes); self.pill_said(); scenes
    }
    /// Everything that is the app and not somebody's page, from the ground up.
    fn over_all(&mut self, pen: &mut Pen) {
        self.touch.page = (pen.kit.heard.as_ref().map_or(0, |h| h.len()), self.hits.len());
        self.covers.clear(); if self.cover.to == 1.0 { self.near.grown = None; } self.covers.extend(self.near.grown); let t = self.cover.x.clamp(0.0, 1.0);
        if t > 0.003 { self.screen(pen, t); } else { self.shade_the_top(pen); self.around(pen); }
        self.looking_again(pen); self.touch.bars = pen.items.len(); let (roof, floor) = (if self.deep() { 0.0 } else { self.top }, self.top + self.h); if t > 0.003 { self.fields(|f| f.cut(roof, floor)); } if !self.out_here() { self.bar(pen); if !self.wide() && (!self.deep() || self.leaving()) { self.tabs(pen); } self.mood_pill(pen); self.popup(pen); self.song_over(pen); self.dress_foot(pen); } if self.over.is_none() { self.noticed(pen); } self.before_over(pen); self.behind_a_sheet(pen); (self.touch.lifted, self.touch.heard) = (pen.items.len(), pen.kit.heard.as_ref().map_or(0, |h| h.len())); self.lifted(pen); if self.over.is_some() { self.noticed(pen); } self.dragged_over(pen); self.hint_shown(pen); self.caption_draw(pen);
    }
    /// One of the app's own places, and the page growing out of it (or going back into it).
    fn screen(&mut self, pen: &mut Pen, t: f32) {
        let (w, c, all) = (self.w, self.tone(), self.full); let [top, h] = self.view();
        // it is whole until the page has grown over all of it: two pages are never seen through each other
        pen.flat([0.0, 0.0, w, all], c.paper, 0.0, 0, 0.0, None); if self.cover.to == 1.0 { self.mark(true, [w / 2.0, all / 2.0], [w / 2.0, all / 2.0], 0.0, Act::Panel); }
        // what scrolls goes on under the bars
        let clip = std::mem::replace(&mut pen.clip, [0.0, 0.0, w, all]); let n = self.hits.len();
        match self.under { Place::Chats => self.chats(pen), Place::People => self.people(pen), Place::Crews => self.crews(pen), Place::Crew(c) => self.crew(pen, c, None), Place::Keep(c, p) => self.crew(pen, c, Some(p)), Place::Post(p) => self.post_page(pen, p), Place::Notes => self.notes(pen), Place::Settings(s) => self.settings(pen, s), _ if self.out_here() => self.outside_drawn(pen), _ => self.feed(pen) }
        pen.clip = clip; if self.cover.to < 1.0 { self.hits.truncate(n); (self.field, self.first) = (None, None); }
        if t < 0.997 {
            let i = self.cur(); let k = 1.0 - t; let k = k * k * (3.0 - 2.0 * k); let to = [0.0, top, w, h]; let l = |a: f32, b: f32| a + (b - a) * k;
            match self.covers.iter().find(|c| c.0 == i).copied() {
                // what grows is the page itself, so that it is there when it has grown; over it, until it is no longer small, the picture that was pressed
                Some((_, [x, y, cw, ch], u)) => {
                    let r = [l(x, to[0]), l(y, to[1]), l(cw, to[2]), l(ch, to[3])]; let round = 12.0 * (1.0 - k); let from = self.part_shown(i, u, ch / cw); let m = |n: usize, whole: f32| l(from[n], whole); let uv = [m(0, 0.0), m(1, 0.0), m(2, 1.0), m(3, 1.0)];
                    if let Some(k) = self.film_behind(i) { pen.art(r, Pic::Poster(k as u32), None, round, Fix::default(), None, None); } pen.art(r, Pic::Board(i as u32), Some(uv), round, Fix::default(), None, None);
                    let left = 1.0 - (k / 0.4).min(1.0); if left > 0.0 { self.doors.insert(i); pen.op = left; let u = self.shown_part(i, uv).unwrap_or(u); pen.art(r, Pic::Still(i as u32), Some(u), round, Fix::default(), None, None); }
                }
                None => if self.cover.to == 1.0 { self.cover.set(1.0); } else { self.cover.set(0.0); }
            }
        }
        pen.op = 1.0;
    }

    fn mark(&mut self, on: bool, c: [f32; 2], half: [f32; 2], r: f32, act: Act) { if on { self.hits.push(Hit { c, half, r, act }); } }
    /// Something to press, only where it can be seen.
    fn hot(&mut self, pen: &Pen, [x, y, w, h]: [f32; 4], act: Act) {
        let c = pen.clip; let (a, b, r, d) = (x.max(c[0]), y.max(c[1]), (x + w).min(c[2]), (y + h).min(c[3])); if r > a && d > b && pen.op > 0.4 { self.hits.push(Hit { c: [(a + r) / 2.0, (b + d) / 2.0], half: [(r - a) / 2.0, (d - b) / 2.0], r: 0.0, act }); }
    }
    /// Is the pointer over this?
    fn under_mouse(&self, pen: &Pen, [x, y, w, h]: [f32; 4]) -> bool { let (m, c) = (self.mouse, pen.clip); m[0] >= x.max(c[0]) && m[0] < (x + w).min(c[2]) && m[1] >= y.max(c[1]) && m[1] < (y + h).min(c[3]) }
    /// Somebody's page, whatever it is made of.
    fn page(&mut self, pen: &mut Pen, i: usize, live: bool) { if self.worn(i).is_some() { self.site(pen, i, live) } else { self.room(pen, i) } }
}

/// Words are baked at a few widths only, a little larger than shown, so growing one does not bake it every frame.
fn bake(w: f32) -> f32 { 1.09f32.powf((w.max(8.0).ln() / 1.09f32.ln()).ceil()).round() }
