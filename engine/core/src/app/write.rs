//! Putting something up, from the thought of it until it hangs in the feed, and after that. The window is a plain form of the app's own;
//! in the middle of it hangs the post itself, painted by what paints it in the feed, and one writes straight into it. What it is made of
//! stands under it, and at the foot, where the thumb is, over the keyboard: who sees it, what can be put in, and the way out.
//! Nothing that was made here goes by itself: what is left begun waits (made.rs), what is taken out can be had back, what is put aside
//! lies where the next one is begun. A story is made in a window of its own with the same foot, the same list and the same photos.
use super::{account, bar::{self, solid}, hang::Cut, made::{board, field, key_of}, net::theirs, over::Over, post::luck, rest::Back, settings::Set, suit, *};
use crate::{data::{Half, Lay, Seen}, words};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { /// the list of who may see it, and everybody in it: your friends, those of a crew (by its place among them)
    Who, All, Friends, Crew(usize), /// a photo of what is in front of you now
    Shoot, /// something new, with the photos first: for everybody, for a crew
    Pick, Board(usize), /// one of the ways it can hang. The one it hangs in, once more: thrown anew
    Hang(u8), /// one of its photos, held to be put somewhere else
    Thumb(usize), /// what was just taken out comes back
    /// one of those that were put aside: taken up again, or thrown away
    Side(usize), Toss(usize), /// a post of yours, changed
    Edit(usize) }

/// What is being made in the window that is open.
#[derive(Clone, Debug, Default)]
pub(super) struct Make { /// where it was begun: at this crew, and not at home. (Where it goes says `seen`.)
    pub crew: String, pub story: bool, pub photos: Vec<String>, pub look: u8, /// it was left here the last time; why the server did not take it
    pub left: bool, pub why: Option<&'static str>, /// who it is for, the way it is written, how it hangs (`Half`)
    pub seen: Seen, pub hand: String, pub hang: String, /// the post that is changed with it
    pub of: String, /// the list of who may see it is open; it goes out as soon as its last photo is here
    pub ask: bool, pub waits: bool, /// a story: what lies on it, which of it the field writes the words of, which was pressed last (tale_lay.rs)
    pub lays: Vec<Lay>, pub pen: usize, pub pick: Option<usize> }

/// Where the photos go that are on their way: into what is begun under this name, or into the field of a conversation.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Goal { Make(String), Talk(To), /// behind what is said there (own.rs)
    Wall(To), /// wherever one happens to be when they come
    Else }
/// Something that was taken out, and can still be had back.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Gone { Photo { key: String, at: usize, photo: String }, Lay { key: String, at: usize, lay: Box<Lay> }, Half(String, Half), /// what a post was going to be, before it was made as it is again
    Change(String, Half) }

#[derive(Default)]
pub(super) struct Quill {
    /// the words are typed in now, or are about to be: the system's field lies where they stand, and they are not painted. The caret in it, from its top (None: the shell does not say), and what was last looked at
    pub ready: bool, /// how far the words that are painted now are veiled (hang.rs, `Words`)
    pub veil: f32, pub caret: Option<[f32; 2]>, pub eye: (usize, i32, i32),
    /// photos that were chosen and are being made ready, in the order they come: their place, and where that is. Where the next ones go that are chosen
    soon: VecDeque<(String, Goal)>, pub goal: Option<Goal>, pub films: HashSet<String>, count: u32,
    /// what the server calls a photo that went up, by the name it has here: it does not go up twice
    pub up: HashMap<String, String>, /// how much of what goes up is there, by the number it was asked for with
    pub parts: HashMap<u32, f32>, /// a picture of the server's and the same one as it was made here: until the first has come, the second is shown
    pub twin: HashMap<String, String>, /// posts that were changed and the server has not said yes to: as they were
    pub was: HashMap<String, Post>, /// those that were changed once more meanwhile; those whose pictures were sent up anew, for the server had thrown them away
    pub more: HashSet<String>, pub anew: HashSet<String>, /// what did not get there: how often that was, and when it is tried again
    pub tries: HashMap<String, (usize, i64)>,
    /// the photo that is in the hand, and where that is; where each of them lies
    held: Option<(usize, [f32; 2])>, pub cells: Vec<[f32; 4]>, /// something is being dragged over the window, and since when it is not any more
    pub over: bool, /// where the foot of the window begins, for whatever lies over it
    pub foot: Option<f32>, /// this machine can take photos
    pub lens: bool, /// how much room the window takes where there is more than it needs: 0 for words alone, 1 with pictures
    pub big: Option<Spring>, /// the story that is being made, as it lies in its window; and where that was pressed last
    pub easel: super::tale_lay::Easel, pub at: [f32; 2] }

/// The most a post can say, and a story; the most pictures there are in one.
pub(super) const LONG: usize = 2200;
pub(super) const TOLD: usize = 300;
pub(super) const MOST: usize = 10;
/// How high the foot is, and the head over what is being made.
pub(super) const FOOT: f32 = 58.0;
pub(super) const TOP: f32 = 54.0;
pub(super) const THUMB: f32 = 54.0;

/// A photo that is not here yet has a place already.
pub(super) fn coming(key: &str) -> bool { key.starts_with("soon-") }

impl Make {
    /// The same as it is kept. (How a post that is changed hangs is only worth keeping when somebody chose it.)
    pub fn half(&self, text: String) -> Half { let hang = if !self.of.is_empty() && !self.hang.contains('-') { String::new() } else { self.hang.clone() }; Half { photos: self.photos.clone(), text, look: if self.story { self.look } else { 0 }, seen: self.seen.clone(), hand: self.hand.clone(), hang, of: self.of.clone(), when: 0, pen: if self.plain() { 0 } else { self.pen }, lays: if self.plain() { vec![] } else { self.lays.iter().enumerate().map(|(n, l)| if n == self.pen { Lay { text: String::new(), hand: String::new(), ..l.clone() } } else { l.clone() }).collect() } } }
    /// Nothing lies on it but the words that are written, and those where they come by themselves: then there is nothing about it to keep.
    fn plain(&self) -> bool { !self.story || self.lays.iter().enumerate().all(|(n, l)| n == self.pen && l.words() && l.s == 0.0 && l.plate.is_empty()) }
}

impl App {
    // ---- the window opens
    /// The window for something that was begun, or for something new (`h` empty).
    pub(super) fn make_from(&mut self, m: Make, h: Half) {
        let left = !h.empty(); let id = field(m.story); let mut seen = h.seen; if m.of.is_empty() { seen.crews.retain(|c| self.may_post(c)); } if seen.nobody() { seen = self.begins(&m); } let (mut lays, mut pen) = (h.lays, h.pen); if m.story && lays.get(pen).is_none_or(|l| !l.words()) { pen = lays.len(); lays.push(Lay::default()); } let hang = if !h.hang.is_empty() { h.hang } else if !m.of.is_empty() { luck(&m.of).to_string() } else { self.quill.count += 1; ((self.now().unsigned_abs() as u32).wrapping_mul(31).wrapping_add(self.quill.count * 7919) % 100_000).to_string() };
        self.lift_up(Over::Make(Make { photos: h.photos, look: h.look, left, seen, hand: h.hand, hang, of: if h.of.is_empty() { m.of.clone() } else { h.of }, lays, pen, pick: None, ..m })); self.shelf.open = false; self.rolls.remove(&Pane::Over); self.quill.eye = Default::default(); self.quill.big = None; let story = matches!(&self.over, Some(Over::Make(m)) if m.story); self.texts.insert(id, h.text); if story { self.write_in(id); } else { self.write_soon(id); }
    }
    /// Who sees something while nobody has said so: where it was begun, or as you have set it. A story is never for everybody.
    fn begins(&self, m: &Make) -> Seen { if !m.crew.is_empty() { Seen { crews: vec![m.crew.clone()], ..Seen::default() } } else if m.story || self.only_friends() { Seen { friends: true, ..Seen::default() } } else { Seen { all: true, ..Seen::default() } } }
    /// You have set that only friends see what you post: that is above whatever one post says.
    fn only_friends(&self) -> bool { self.net.on() && self.mine.posts == Some(true) }
    /// May you put something up at this crew now?
    pub(super) fn may_post(&self, id: &str) -> bool { self.house.crews.iter().position(|c| c.id == id && c.me.is_some() && !c.out).is_some_and(|c| self.crew_may(c, "post") && self.hushed_until(c) <= self.now()) }
    /// The words are about to be typed: until the keyboard is there the field is held ready.
    pub(super) fn write_soon(&mut self, id: &'static str) { self.live = id; self.quill.ready = true; self.asks.retain(|a| *a != Ask::Blur); self.asks.push(Ask::Focus); }
    /// Whatever lay over the foot is put away.
    pub(super) fn write_quiet(&mut self) { if let Some(Over::Make(m)) = &mut self.over { m.ask = false; } if self.pick.of == Some(pick::For::Tale) { self.pick_shut(); } }
    /// Is one of them open? Then that goes first, and not the window.
    pub(super) fn write_less(&mut self) -> bool { if self.pick.of == Some(pick::For::Tale) { self.pick_shut(); return true; } let Some(Over::Make(m)) = &mut self.over else { return false }; let some = std::mem::take(&mut m.ask) | std::mem::take(&mut self.shelf.open); if some { self.asks.push(Ask::Tick); } some }

    pub(super) fn write_deed(&mut self, d: Do) {
        match d {
            Do::Who => { self.shelf.open = false; if self.pick.of == Some(pick::For::Tale) { self.pick_shut(); } if let Some(Over::Make(m)) = &mut self.over { m.ask ^= true; } }
            Do::All | Do::Friends | Do::Crew(_) => self.for_whom(d),
            Do::Shoot => self.pick(true), Do::Pick => { self.making_of(false); self.photos_first(); } Do::Board(c) => if let Some(id) = self.house.crews.get(c).map(|c| c.id.clone()) { self.making_for(&id); self.photos_first(); },
            Do::Hang(w) => self.hang_so(w), Do::Thumb(_) => self.tell("ลากเพื่อสลับที่"),
            Do::Side(n) => { let v = self.asides(); let Some((key, _)) = v.get(n) else { return }; let key = key.clone(); self.put_aside(); if let (Some(h), Some(Over::Make(m))) = (self.house.half.remove(&key), self.over.clone()) { self.make_from(Make { story: m.story, crew: m.crew, ..Make::default() }, Half { when: 0, ..h }); self.scribbled = Some(self.time); } }
            Do::Toss(n) => { let v = self.asides(); if let Some((key, h)) = v.get(n) { self.house.half.remove(key); let t = self.tr("ลบแล้ว").into(); self.undo(t, Back::Made(Gone::Half(key.clone(), h.clone()))); self.asks.extend([Ask::Tick, Ask::Save]); } }
            Do::Edit(k) => self.edit_post(k),
        }
    }
    /// The photos are what it begins with: the keyboard waits until they are there.
    fn photos_first(&mut self) { self.no_keys(); self.pick(false); }
    /// It is there to be looked at first: on a phone no keyboard comes up.
    pub(super) fn no_keys(&mut self) { if !self.wide() { self.live = ""; self.quill.ready = false; self.asks.retain(|a| *a != Ask::Focus); } }
    fn for_whom(&mut self, d: Do) {
        let ceiling = self.only_friends(); let crew = if let Do::Crew(c) = d { self.house.crews.get(c).map(|c| c.id.clone()) } else { None }; if d == Do::All && ceiling { return self.act(Act::Desk(account::Do::Open(account::Desk::Set(Set::Seen)))); }
        let Some(Over::Make(m)) = &mut self.over else { return }; let s = &mut m.seen;
        if !m.story { *s = match (d, crew) { (Do::All, _) => Seen { all: true, ..Seen::default() }, (_, Some(c)) => Seen { crews: vec![c], ..Seen::default() }, _ => Seen { friends: true, ..Seen::default() } }; m.ask = false; }
        // of a story any of them together, and the last one stays
        else { let was = s.clone(); match crew { Some(c) => if let Some(k) = s.crews.iter().position(|x| *x == c) { s.crews.remove(k); } else { s.crews.push(c); }, None => s.friends ^= true } s.all = false; if s.nobody() { *s = was; } }
        self.scribbled = Some(self.time); self.asks.push(Ask::Tick);
    }

    // ---- photos on their way
    /// Asks for photos and clips, or for the camera. Wherever one is when they come, they go to what they were asked for.
    pub(super) fn pick(&mut self, shoot: bool) {
        let goal = self.goal(); let there = match (&goal, &self.over) { (_, Some(Over::Make(m))) if !m.story => m.photos.len(), (Goal::Talk(to), _) => self.laid.get(to).map_or(0, Vec::len), _ => 0 }; let one = matches!(&self.over, Some(Over::Make(m)) if m.story);
        let most = if one { 1 } else { MOST.saturating_sub(there) }; if most == 0 { return self.tell("ใส่ได้ 10 รูป เอาบางรูปออกก่อน"); } let from = if shoot { "camera" } else if self.quill.lens && matches!(goal, Goal::Make(_)) { "shelf" } else { "any" }; let files = matches!(goal, Goal::Talk(to) if self.takes_papers(to)); self.quill.goal = Some(goal); self.asks.push(Ask::Pick { most: most as u32, from, files });
    }
    fn goal(&self) -> Goal {
        match &self.over { Some(Over::Make(m)) => return Goal::Make(key_of(m)), Some(o) if !matches!(o, Over::Post(_)) => return Goal::Else, _ => {} } if let Some(to) = self.taker() { return Goal::Talk(to); } if self.over.is_some() { return Goal::Else; }
        match self.place { Place::Page(_) | Place::Keep(..) => Goal::Else, Place::Crew(c) => self.house.crews.get(c).map_or(Goal::Else, |c| Goal::Make(board(&c.id))), _ => Goal::Make("post".into()) }
    }
    /// So many were chosen, dropped or pasted, and are being made ready: their places are there at once. 0: none was, after all.
    pub fn photos_coming(&mut self, n: u32) {
        let goal = match self.quill.goal.take() { Some(g) => g, None => self.goal() }; self.quill.over = false; if n == 0 { return; }
        // dropped where nothing is being made: then something is, from now on
        if self.over.is_none() && let Goal::Make(k) = &goal { match k.strip_prefix("board ") { Some(c) => { let c = c.to_string(); self.making_for(&c); } None if k == "post" => self.making_of(false), None => {} } }
        let mut full = false;
        for _ in 0..n.min(40) {
            let mut slot = String::new(); if let Goal::Make(key) = &goal { self.quill.count += 1; let s = format!("soon-{}", self.quill.count); if let Some(v) = self.photos_of(key) { if v.0 { v.1.clear(); } if v.1.len() < MOST { v.1.push(s.clone()); slot = s; } else { full = true; } } }
            self.quill.soon.push_back((slot, goal.clone()));
        }
        if full { self.tell("ใส่ได้ 10 รูป ที่เหลือไม่ได้ใส่"); }
    }
    /// The photos of what is begun under that name, whether its window is open or not. True: there is room for one only.
    fn photos_of(&mut self, key: &str) -> Option<(bool, &mut Vec<String>)> { if let Some(Over::Make(m)) = &mut self.over && key_of(m) == key { return Some((m.story, &mut m.photos)); } let one = key.starts_with("story"); Some((one, &mut self.house.half.entry(key.into()).or_default().photos)) }
    /// One of them is here, or (None) will not be. False: nobody said that any would come.
    pub(super) fn arrives(&mut self, photo: Option<&str>) -> bool {
        let Some((slot, goal)) = self.quill.soon.pop_front() else { return false }; self.quill.films.remove(&slot); self.asks.push(Ask::Tick);
        match goal {
            Goal::Make(key) => { if slot.is_empty() { return true; } if let Some((_, v)) = self.photos_of(&key) && let Some(k) = v.iter().position(|p| *p == slot) { match photo { Some(p) => v[k] = p.into(), None => { v.remove(k); } } } if self.house.half.get(&key).is_some_and(Half::empty) { self.house.half.remove(&key); } self.scribbled = Some(self.time);
                // it was sent already, and only waited for this one
                if let Some(Over::Make(m)) = &mut self.over && m.waits && !m.photos.iter().any(|p| coming(p)) { m.waits = false; self.publish(); } }
            Goal::Talk(to) => if let Some(p) = photo { let v = self.laid.entry(to).or_default(); if v.len() < MOST { v.push(p.into()); } self.scribbled = Some(self.time); let id = self.field_now(); if self.taker() == Some(to) { self.write_in(id); } },
            Goal::Wall(to) => if let Some(p) = photo { self.own_picture(to, p); },
            Goal::Else => return photo.is_none(),
        } true
    }
    /// The next one of those that are coming is a film: that takes longer, and shows.
    pub(super) fn film_next(&mut self) -> bool { match self.quill.soon.front() { Some((s, _)) if !s.is_empty() => { self.quill.films.insert(s.clone()); true } _ => false } }
    /// The talk the next one is meant for.
    pub(super) fn goal_talk(&self) -> Option<To> { match self.quill.soon.front() { Some((_, Goal::Talk(to))) => Some(*to), _ => None } }
    /// Is the next one meant for a post, for something said, or for neither of the two?
    pub(super) fn next_goal(&self) -> Option<(bool, bool)> { self.quill.soon.front().map(|s| match &s.1 { Goal::Make(_) => (true, false), Goal::Talk(_) => (false, true), Goal::Else | Goal::Wall(_) => (false, false) }) }
    /// Something is dragged over the window, or is not any more.
    pub fn drags(&mut self, on: bool) { self.quill.over = on; }
    /// Where the caret stands, from the top of the field: its upper and its lower end.
    pub fn caret_at(&mut self, up: f32, down: f32) { let [up, down] = [up, down].map(|v| self.from_window(v)); self.quill.caret = Some([up, down]); }
    /// The same from a shell that only knows how many letters are before it (as JavaScript counts them).
    pub fn caret_on(&mut self, n: usize) {
        let Some(f) = self.field.clone().filter(|f| f.page) else { return }; let px = self.kit().px; let t = self.text(&f.id); let mut k = 0; let at = t.char_indices().find(|(_, c)| { let on = k >= n; k += c.len_utf16(); on }).map_or(t.len(), |c| c.0);
        let s = self.kit().ty.stops(&t, (!f.face.is_empty()).then_some(f.face.as_str()), super::edit::look(&f), px); let row = s.all.iter().find(|s| s.from >= at).map_or(s.rows.len().max(1) - 1, |s| s.row); self.caret_at(row as f32 * s.lead, (row + 1) as f32 * s.lead);
    }
    /// This machine has a camera.
    pub fn camera(&mut self, on: bool) { self.quill.lens = on; }
    /// So much of what was asked for with this number is up there: 0 to 1.
    pub fn climbs(&mut self, id: u32, part: f32) { self.quill.parts.insert(id, part.clamp(0.0, 1.0)); }
    /// A picture of the server's that has not come is shown as it was made here: nothing goes white when a post is sent.
    pub(super) fn as_made(&mut self, key: &str, p: Pic) -> Option<Pic> {
        if self.quill.twin.is_empty() || self.here.contains(&p) { return None; } let mine = self.quill.twin.get(key)?.clone(); if let Pic::Photo(n) = p && self.asked.insert(n) { self.wanted.push((n, key.into())); } Some(self.pic(&mine))
    }

    // ---- what was taken out, and what was put aside
    pub(super) fn drop_photo(&mut self, k: usize) {
        let Some(Over::Make(m)) = &mut self.over else { return }; if k >= m.photos.len() { return; } let key = key_of(m); let photo = m.photos.remove(k); self.scribbled = Some(self.time); self.asks.push(Ask::Tick); if coming(&photo) { return; } let t = self.tr("เอารูปออกแล้ว").into(); self.undo(t, Back::Made(Gone::Photo { key, at: k, photo }));
    }
    pub(super) fn have_back(&mut self, g: Gone) {
        self.asks.push(Ask::Save);
        match g {
            Gone::Photo { key, at, photo } => if let Some((one, v)) = self.photos_of(&key) { if one { v.clear(); } let at = at.min(v.len()); if v.len() < MOST { v.insert(at, photo); } },
            Gone::Lay { key, at, lay } => self.lay_back(&key, at, *lay),
            Gone::Half(key, h) => match self.over.clone() { Some(Over::Make(m)) if key_of(&m) == key => { if m.story { self.over = None; } self.make_from(Make { story: m.story, crew: m.crew, ..Make::default() }, h); } _ => { self.house.half.insert(key, h); } },
            Gone::Change(id, h) => if let Some(k) = self.house.posts.iter().position(|p| p.id == id) { self.house.half.insert(format!("edit {id}"), h); self.over = None; self.edit_post(k); }
        }
    }
    /// What was put aside, the last one first. What was begun for a crew one cannot write to any more lies here too: nowhere else leads to it.
    pub(super) fn asides(&self) -> Vec<(String, Half)> { let mut v: Vec<(String, Half)> = self.house.half.iter().filter(|(k, h)| k.starts_with("aside ") || !h.empty() && k.strip_prefix("board ").is_some_and(|c| !self.may_post(c))).map(|(k, h)| (k.clone(), h.clone())).collect(); v.sort_by(|a, b| b.1.when.cmp(&a.1.when).then(b.0.cmp(&a.0))); v }
    /// Puts what is in the window aside, so that something else can be begun. It is not thrown away: only whoever made it does that.
    fn put_aside(&mut self) -> bool {
        let Some(Over::Make(m)) = &self.over else { return false }; let (key, id) = (key_of(m), field(m.story)); let h = m.half(self.text(id)); self.house.half.remove(&key); self.texts.remove(id); if h.empty() { return false; }
        self.lay_aside(h); true
    }
    pub(super) fn lay_aside(&mut self, h: Half) { self.quill.count += 1; let now = self.now(); self.house.half.insert(format!("aside {now}-{}", self.quill.count), Half { when: now, ..h }); self.asks.push(Ask::Save); }
    /// The window anew, with nothing in it; a post that is being changed is as it was before.
    pub(super) fn from_nothing(&mut self) {
        let Some(Over::Make(m)) = self.over.clone() else { return }; self.asks.push(Ask::Tick);
        if !m.of.is_empty() { let h = m.half(self.text("caption")); let id = m.of.clone(); self.house.half.remove(&key_of(&m)); self.over = None; let Some(k) = self.house.posts.iter().position(|p| p.id == id) else { return }; self.edit_post(k); let t = self.tr("กลับเป็นแบบเดิมแล้ว").into(); self.undo(t, Back::Made(Gone::Change(id, h))); return; }
        // (a story has no place to lie in: it is thrown away, and can be had back)
        if m.story { let h = m.half(self.text("story")); let key = key_of(&m); self.over = None; self.house.half.remove(&key); self.make_from(Make { story: true, crew: m.crew, ..Make::default() }, Half::default()); let t = self.tr("เริ่มใหม่แล้ว").into(); return self.undo(t, Back::Made(Gone::Half(key, h))); }
        // (it is seen where it went: right under the empty one)
        self.put_aside(); self.over = None; self.make_from(Make { crew: m.crew, ..Make::default() }, Half::default());
    }

    // ---- who sees it
    /// In few words who that is, and the sign for it.
    pub(super) fn seen_by(&self, s: &Seen) -> (&'static str, String) {
        let crews: Vec<String> = s.crews.iter().filter_map(|c| self.house.find(c)).map(|i| self.name(i)).collect();
        if s.all && !self.only_friends() { return (icons::WORLD, self.tr("ทุกคน").into()); } if s.all || s.friends && crews.is_empty() { return (icons::PEOPLE_LINE, self.tr("เพื่อน").into()); }
        // (the crew it was for is gone: somebody has to be chosen again)
        if crews.is_empty() { return (icons::PEOPLE_LINE, self.tr("ใครเห็น").into()); }
        let first = if s.friends { self.tr("เพื่อน").to_string() } else { crews.first().cloned().unwrap_or_default() }; let more = crews.len() + usize::from(s.friends) - 1; (if s.friends { icons::PEOPLE_LINE } else { icons::CREW_LINE }, if more > 0 { format!("{first} +{more}") } else { first })
    }
    /// Everybody it could be for. On a phone it lies on the foot (`foot`: its upper edge); where there is room it is a small sheet over it.
    pub(super) fn who_list(&mut self, pen: &mut Pen, m: &Make, [x, w]: [f32; 2], foot: f32, roof: f32) {
        if !m.ask { return; } let c = self.tone(); let now = self.now(); let crews: Vec<usize> = (0..self.house.crews.len()).filter(|k| m.of.is_empty() && self.may_post(&self.house.crews[*k].id) && now >= 0).collect(); let shut = self.only_friends(); let mut rows: Vec<Do> = vec![]; if !m.story { rows.push(Do::All); } rows.push(Do::Friends); rows.extend(crews.into_iter().map(Do::Crew));
        let small = w > 600.0; const ROW: f32 = 58.0; let all = rows.len() as f32 * ROW; let h = (all + 52.0).min(foot - roof - 6.0); let r = if small { [x + 12.0, foot - h - 6.0, 360.0, h] } else { [x, foot - h, w, h] }; if h < 100.0 { return; }
        // whatever is beside it closes it
        self.hot(pen, [x, roof, w, foot - roof], Act::Write(Do::Who)); if small { self.shade(pen, r, 18.0); pen.flat(r, c.paper, 18.0, 0, 0.0, None); pen.flat(r, c.line, 18.0, 0, 1.0, None); } else { pen.soft([r[0], r[1], r[2], r[3]], 0.16, 16.0, 18.0); pen.flat([r[0], r[1], r[2], r[3] + 1.0], c.paper, 0.0, 0, 0.0, None); pen.flat([r[0], r[1], r[2], 1.0], c.line, 0.0, 0, 0.0, None); } self.hot(pen, r, Act::Panel);
        let t = self.tr("ใครเห็น"); self.label(pen, [r[0] + 18.0, r[1] + 15.0, r[2] - 36.0], t, 14.0, true, c.soft); let list = [r[0], r[1] + 44.0, r[2], h - 48.0]; self.hot(pen, list, Act::Pane(Pane::Side)); let slid = self.roll(Pane::Side, all - list[3]); let clip = suit::held(pen, list);
        for (n, d) in rows.into_iter().enumerate() {
            let y = list[1] + n as f32 * ROW - slid; let q = [r[0] + 8.0, y, r[2] - 16.0, ROW - 2.0]; self.glow(pen, q, 12.0); let dull = d == Do::All && shut;
            let (on, title, line) = match d { Do::All => (m.seen.all && !shut, self.tr("ทุกคน").to_string(), self.tr(if shut { "คุณตั้งไว้ว่าให้แค่เพื่อนเห็น กดเพื่อเปลี่ยน" } else { "ไม่ใช่เพื่อนก็เปิดดูได้" }).to_string()), Do::Crew(k) => { let id = self.house.crews[k].id.clone(); (m.seen.crews.contains(&id), self.crew_name(k), self.tr(if m.story { "คนในแก๊งนี้เห็น" } else { "ขึ้นบอร์ดของแก๊ง คนในแก๊งเห็น" }).to_string()) } _ => (m.seen.friends || m.seen.all && shut, self.tr("เพื่อน").to_string(), self.tr("เฉพาะเพื่อนของคุณ").to_string()) };
            let was = pen.op; if dull { pen.op *= 0.5; } let at = [q[0] + 10.0, y + 9.0]; match d { Do::Crew(k) => if let Some(i) = self.crew_room(k) { self.worn_face(pen, i, [at[0] + 2.0, at[1] + 2.0], 34.0, Some(c.paper)); }, _ => { pen.flat([at[0], at[1], 38.0, 38.0], c.lift, 19.0, 0, 0.0, None); pen.icon([at[0] + 19.0, at[1] + 19.0], if d == Do::All { icons::WORLD } else { icons::PEOPLE_LINE }, 20.0, c.ink, 1.0); } }
            let tw = q[2] - 60.0 - 44.0; self.label(pen, [q[0] + 60.0, y + 8.5, tw], &title, 15.0, true, c.ink); self.label(pen, [q[0] + 60.0, y + 29.5, tw], &line, 12.5, false, c.soft); pen.op = was; if on { pen.icon([q[0] + q[2] - 24.0, y + ROW / 2.0 - 1.0], icons::TICK, 24.0, c.ink, 1.0); } self.hot(pen, q, Act::Write(d));
        }
        pen.clip = clip;
    }
    /// What stands under whatever is being made, over the keyboard when there is one: who sees it, what can be put in, and the way out. `t`: what that is called, `can`: there is something to send, `max`: how many letters there may be.
    pub(super) fn make_foot(&mut self, pen: &mut Pen, m: &Make, [x, y, w]: [f32; 3], t: &'static str, can: bool, max: usize) {
        let c = self.tone(); let mid = y + FOOT / 2.0; let end = x + w; self.quill.foot = Some(y); self.hot(pen, [x, y, w, FOOT], Act::Panel); pen.flat([x, y, w, 1.0], c.line, 0.0, 0, 0.0, None);
        let long = self.text(field(m.story)).trim().chars().count(); let left = max as i64 - long as i64; let t = self.tr(t); let bw = (self.long(pen, t, 14.5, true) + 34.0).max(72.0).round(); let r = [end - 14.0 - bw, mid - 19.0, bw, 38.0]; let was = pen.op; if !can || left < 0 || m.waits { pen.op *= 0.35; } self.button(pen, r, t, true, false, Act::Publish); pen.op = was; self.hot(pen, [r[0] - 4.0, r[1] - 8.0, bw + 18.0, 54.0], Act::Publish);
        // (how much room there is left is only worth a word when there is not much)
        if left <= (max / 10).min(100) as i64 { let n = left.to_string(); let nw = self.long(pen, &n, 12.5, true) + 16.0; let q = [end - 14.0 - nw, y - 30.0, nw, 23.0]; pen.flat(q, c.lift, 11.5, 0, 0.0, None); pen.text(q[0] + 8.0, q[1] + 2.7, &n, None, Look { size: 12.5, bold: true, ..Look::default() }, if left < 0 { chats::clear(chats::hex3(bar::RED), c.lift) } else { c.ink }, 1.0); }
        let mut tx = r[0] - 25.0; self.aa(pen, None, [tx, mid], c.paper); tx -= 42.0; if self.quill.lens { self.knob(pen, [tx, mid], icons::CAMERA, 22.0, c.ink, Act::Write(Do::Shoot)); tx -= 42.0; } self.knob(pen, [tx, mid], icons::IMAGE, 22.0, c.ink, Act::Attach); if m.story { tx -= 42.0; if self.pick.of == Some(pick::For::Tale) { pen.flat([tx - 17.0, mid - 17.0, 34.0, 34.0], c.lift, 17.0, 0, 0.0, None); } self.knob(pen, [tx, mid], icons::STICKER, 22.0, c.ink, Act::Pick(pick::Do::Open(pick::For::Tale, pick::Tab::Things))); }
        let (path, who) = self.seen_by(&m.seen); let room = tx - 22.0 - (x + 10.0); let fixed = !m.of.is_empty() && !m.seen.crews.is_empty(); let look = Look { size: 13.5, bold: true, ..Look::default() }; let who = self.fit(pen, &who, look, room - if fixed { 42.0 } else { 58.0 }); let ww = pen.kit.ty.measure(&who, None, look).0; let q = [x + 10.0, mid - 17.0, (ww + if fixed { 42.0 } else { 58.0 }).min(room), 34.0];
        pen.flat(q, c.lift, 17.0, 0, 0.0, None); pen.icon([q[0] + 19.0, mid], path, 16.0, c.ink, 1.0); pen.text(q[0] + 32.0, mid - 9.6, &who, None, look, c.ink, 1.0); if !fixed { self.glow(pen, q, 17.0); pen.icon([q[0] + q[2] - 15.0, mid], if m.ask { icons::DOWN } else { icons::UP }, 13.0, c.soft, 1.0); self.hot(pen, [q[0] - 6.0, q[1] - 9.0, q[2] + 8.0, 52.0], Act::Write(Do::Who)); }
    }

    /// Something is on its way to this place.
    pub(super) fn soon(&mut self, pen: &mut Pen, r: [f32; 4], film: bool) {
        let c = self.tone(); let on = c.lift; pen.flat(r, on, 0.0, 0, 0.0, None); let t = (self.time * 0.9).fract(); let clip = suit::held(pen, r); let w = r[2] * 0.6; pen.fade([r[0] - w + (r[2] + w * 2.0) * t - w / 2.0, r[1], w, r[3]], [c.ink[0], c.ink[1], c.ink[2]], [0.0, 0.08], [0.0, 1.0], [1.0, 0.0], 0.0); pen.clip = clip;
        if r[2] > 80.0 { pen.icon([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 - 10.0], if film { icons::PLAY } else { icons::IMAGE }, 24.0, c.soft, 1.0); if r[2] > 150.0 { let t = self.tr(if film { "กำลังเตรียมคลิป" } else { "กำลังเอารูปมา" }); pen.text(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 + 10.0, t, None, Look { size: 13.0, side: Side::Centre, ..Look::default() }, c.soft, 1.0); } }
    }
    /// The photos of a post, small and in their order: held, each can be put somewhere else; the last place is for more.
    pub(super) fn strip(&mut self, pen: &mut Pen, m: &Make, [x, y]: [f32; 2], cols: usize) {
        let c = self.tone(); let cell = |k: usize| [x + (k % cols) as f32 * (THUMB + 8.0), y + (k / cols) as f32 * (THUMB + 8.0), THUMB, THUMB]; let held = self.quill.held;
        for (k, key) in m.photos.iter().enumerate() { let r = cell(k); self.quill.cells.push(r); if held.is_some_and(|h| h.0 == k) { pen.flat(r, c.line, 10.0, 0, 1.5, None); continue; } if coming(key) { self.soon(pen, r, self.quill.films.contains(key)); } else { let p = self.pic(key); pen.flat(r, c.lift, 10.0, 0, 0.0, None); pen.art(r, p, None, 10.0, Fix::default(), None, None); if clip::film(key).is_some() { pen.icon([r[0] + 14.0, r[1] + THUMB - 14.0], icons::PLAY, 13.0, WHITE, 1.0); } } self.hot(pen, r, Act::Write(Do::Thumb(k))); self.off(pen, [r[0] + THUMB - 11.0, r[1] + 11.0], k); }
        let n = m.photos.len(); if n < MOST { let r = cell(n); pen.flat(r, c.lift, 10.0, 0, 0.0, None); self.glow(pen, r, 10.0); pen.icon([r[0] + THUMB / 2.0, r[1] + THUMB / 2.0], icons::ADD, 22.0, c.ink, 1.0); self.hot(pen, r, Act::Attach); }
        if let Some((k, at)) = held && let Some(key) = m.photos.get(k) { let z = THUMB + 12.0; let r = [at[0] - z / 2.0, at[1] - z / 2.0 - 8.0, z, z]; self.shade(pen, r, 12.0); let p = self.pic(key); pen.art(r, p, None, 12.0, Fix::default(), None, None); }
    }
    /// A photo is taken into the hand, carried, and laid down.
    pub(super) fn thumb_up(&mut self, k: usize, at: [f32; 2]) -> bool { let n = if let Some(Over::Make(m)) = &self.over { m.photos.len() } else { 0 }; if n < 2 || k >= n { return false; } self.quill.held = Some((k, at)); self.asks.push(Ask::Tick); true }
    pub(super) fn thumb_to(&mut self, at: [f32; 2]) {
        let Some((k, _)) = self.quill.held else { return }; let near = |r: &[f32; 4]| (r[0] + r[2] / 2.0 - at[0]).hypot(r[1] + r[3] / 2.0 - at[1]); let to = self.quill.cells.iter().enumerate().map(|(n, r)| (n, near(r))).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|t| t.1 < THUMB * 0.62).map_or(k, |t| t.0);
        if to != k && let Some(Over::Make(m)) = &mut self.over && to < m.photos.len() { let p = m.photos.remove(k); m.photos.insert(to, p); self.asks.push(Ask::Tick); self.scribbled = Some(self.time); } self.quill.held = Some((to, at));
    }
    pub(super) fn thumb_down(&mut self) { if self.quill.held.take().is_some() { self.asks.push(Ask::Tick); } }
    /// Chosen how it hangs; a heap, chosen once more, is thrown anew.
    fn hang_so(&mut self, w: u8) {
        let Some(Over::Make(m)) = &mut self.over else { return }; let way = ["frame", "bare", "pile", "aside"][w.min(3) as usize]; let (was, n) = m.hang.split_once('-').unwrap_or(("", &m.hang)); let n = n.parse::<u32>().unwrap_or(0) % 100_000; let n = if was == way && w == 2 { (n * 31 + 17) % 100_000 } else { n }; m.hang = format!("{way}-{n}"); self.scribbled = Some(self.time); self.asks.push(Ask::Tick);
    }
    /// What was put aside from here, to be taken up again.
    pub(super) fn put_there(&mut self, pen: &mut Pen, all: &[(String, Half)], [x, y, w]: [f32; 3]) {
        let c = self.tone(); let t = self.tr("ที่พักไว้"); self.label(pen, [x, y + 14.0, w], t, 14.0, true, c.soft); for (n, (_, h)) in all.iter().enumerate() {
            let r = [x, y + 40.0 + n as f32 * 62.0, w, 56.0]; pen.flat(r, c.lift, 14.0, 0, 0.0, None); self.glow(pen, r, 14.0); let q = [r[0] + 8.0, r[1] + 8.0, 40.0, 40.0]; match h.photos.iter().find(|p| !coming(p)) { Some(p) => { let p = self.pic(&p.clone()); pen.art(q, p, None, 8.0, Fix::default(), None, None); } None => pen.icon([q[0] + 20.0, q[1] + 20.0], icons::WORDS, 20.0, c.soft, 1.0) }
            let t = h.text.trim().replace('\n', " "); let t = if t.is_empty() { self.so_many(h.photos.len()) } else { t }; let (_, who) = self.seen_by(&h.seen); let line = format!("{}, {who}", self.ago(h.when)); self.label(pen, [r[0] + 60.0, r[1] + 8.5, w - 112.0], &t, 14.5, true, c.ink); self.label(pen, [r[0] + 60.0, r[1] + 29.0, w - 112.0], &line, 12.5, false, c.soft); self.hot(pen, r, Act::Write(Do::Side(n))); self.knob(pen, [r[0] + w - 25.0, r[1] + 28.0], icons::TRASH, 17.0, c.soft, Act::Write(Do::Toss(n))); }
    }
    pub(super) fn so_many(&self, n: usize) -> String { self.tr("{} รูป").replace("{}", &n.to_string()) }
    /// Something is held over the window: where it would fall is said while it can still be taken elsewhere.
    pub(super) fn dragged_over(&mut self, pen: &mut Pen) {
        if !self.quill.over { return; } let t = match self.goal() { Goal::Make(k) => if k.starts_with("story") { self.tr("วางเพื่อใส่ในสตอรี่").to_string() } else { self.tr("วางเพื่อใส่ในโพสต์").to_string() }, Goal::Talk(to) => format!("{} {}", self.tr("วางเพื่อส่งให้"), self.title(to)), Goal::Wall(_) => return, Goal::Else => match self.place { Place::Page(0) if self.over.is_none() => self.tr("วางบนห้องของคุณ").to_string(), _ => return } };
        let c = self.tone(); let r = [8.0, self.top + 8.0, self.w - 16.0, self.full - self.top - 16.0]; pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.05], 18.0, 0, 0.0, None); pen.flat(r, solid(c.ink), 18.0, 0, 2.5, None); let look = Look { size: 16.0, bold: true, ..Look::default() }; let t = self.fit(pen, &t, look, self.w - 100.0); let w = pen.kit.ty.measure(&t, None, look).0 + 44.0; let q = [((self.w - w) / 2.0).round(), (self.full * 0.46).round(), w, 48.0]; self.shade(pen, q, 24.0); pen.flat(q, solid(c.ink), 24.0, 0, 0.0, None); pen.text(q[0] + 22.0, q[1] + 12.6, &t, None, look, [c.paper[0], c.paper[1], c.paper[2]], 1.0);
    }

    /// How it hangs, said once and for all: what was seen before it went is what everybody sees after.
    pub(super) fn settled_hang(&mut self, h: &Half) -> String {
        // (a way that was chosen is kept as it was, also when it cannot be taken now: a photo may be put back)
        if h.hang.contains('-') { return h.hang.clone(); } if h.photos.is_empty() { return String::new(); } if self.dressy(0).is_none() { return format!("frame-{}", h.hang.parse::<u32>().unwrap_or(0) % 1_000_000); } let shapes: Vec<f32> = h.photos.iter().map(|k| { let p = self.pic(k); self.ratios.get(&p).copied().unwrap_or(1.0) }).collect();
        // (the words have no say in it: a way that came and went with the length of them would make everything jump while one writes)
        let p = Post { hang: h.hang.clone(), ..Post::default() }; let way = match self.cut(&p, &shapes, true) { Cut::Frame => "frame", Cut::Bare => "bare", Cut::Pile => "pile", Cut::Aside => "aside" }; format!("{way}-{}", h.hang.parse::<u32>().unwrap_or(0) % 1_000_000)
    }

    // ---- the same for whoever hears it
    pub(super) fn write_said(&self, d: Do) -> Option<String> {
        Some(match d { Do::Who => { let who = if let Some(Over::Make(m)) = &self.over { self.seen_by(&m.seen).1 } else { String::new() }; format!("{} {who}", self.tr("ใครเห็น")) } Do::Crew(c) => self.crew_name(c), Do::Thumb(n) => format!("{} {}", self.tr("รูปที่"), n + 1), Do::All => self.tr("ทุกคน").into(), Do::Friends => self.tr("เพื่อน").into(), Do::Shoot => self.tr("ถ่ายรูป").into(), Do::Pick | Do::Board(_) => self.tr("โพสต์รูป").into(),
            Do::Hang(w) => self.tr(["ในกรอบ", "เต็มขอบ", "โยนไว้", "คู่กับคำ"][w.min(3) as usize]).into(), Do::Toss(_) => self.tr("ลบที่พักไว้นี้").into(), Do::Edit(_) => self.tr("แก้โพสต์").into(), Do::Side(n) => { let h = self.asides().into_iter().nth(n)?.1; let t = h.text.trim().to_string(); if t.is_empty() { self.so_many(h.photos.len()) } else { t } } })
    }
    /// Is it the one that is chosen?
    pub(super) fn write_on(&self, d: Do) -> bool { let Some(Over::Make(m)) = &self.over else { return false }; match d { Do::Who => m.ask, Do::All => m.seen.all && !self.only_friends(), Do::Friends => m.seen.friends || m.seen.all && self.only_friends(), Do::Crew(c) => self.house.crews.get(c).is_some_and(|c| m.seen.crews.contains(&c.id)), Do::Hang(w) => m.hang.split_once('-').is_some_and(|h| h.0 == ["frame", "bare", "pile", "aside"][w.min(3) as usize]), _ => false } }

    // ---- a post of yours, changed
    /// A post as something that can be written on.
    pub(super) fn undone(&self, p: &Post) -> Half { let (hand, text) = words::undone(if p.raw.is_empty() { &p.text } else { &p.raw }); Half { photos: p.photos.clone(), text, hand, hang: p.hang.clone(), of: p.id.clone(), seen: if !p.crew.is_empty() { Seen { crews: vec![p.crew.clone()], ..Seen::default() } } else { Seen { friends: p.friends, all: !p.friends, ..Seen::default() } }, ..Half::default() } }
    /// Can it be changed? One of yours that is out; what is still on its way goes back to where it was written instead.
    pub(super) fn can_edit(&self, k: usize) -> bool { self.house.posts.get(k).is_some_and(|p| p.by == self.house.rooms[0].id && (theirs(&p.id) || !self.net.on())) }
    fn edit_post(&mut self, k: usize) {
        if !self.can_edit(k) { return; } let p = self.house.posts[k].clone(); let m = Make { of: p.id.clone(), crew: p.crew.clone(), ..Make::default() }; let h = self.house.half.get(&key_of(&m)).cloned().filter(|h| !h.empty()).unwrap_or_else(|| self.undone(&p)); self.make_from(m, h);
    }
    /// Is anything of it other than it is out there?
    pub(super) fn differs(&self, m: &Make, text: &str) -> bool { self.house.posts.iter().find(|p| p.id == m.of).is_none_or(|p| { let (a, b) = (self.undone(p), m.half(text.into())); a.text.trim() != b.text.trim() || (&a.photos, &a.hand, &a.hang, &a.seen) != (&b.photos, &b.hand, &b.hang, &b.seen) }) }
    /// What was changed is there at once, and goes to the server. When that says no, it is as it was, and the change waits to be tried again.
    pub(super) fn change(&mut self, m: &Make, h: Half) {
        self.house.half.remove(&key_of(m)); let Some(k) = self.house.posts.iter().position(|p| p.id == m.of) else { return }; let same = !self.differs(m, &h.text); self.texts.remove("caption"); self.over = None; self.lift.set(0.0); self.live = ""; self.asks.extend([Ask::Blur, Ask::Tick, Ask::Save]); if same { return; }
        let was = self.house.posts[k].clone(); let raw = h.said(); let now = self.now(); let p = &mut self.house.posts[k]; (p.text, p.raw, p.photos, p.hang) = (words::plain(&raw), words::kept(&raw), h.photos, h.hang); if p.crew.is_empty() { p.friends = h.seen.friends; } if (&p.text, &p.raw, &p.photos) != (&was.text, &was.raw, &was.photos) { p.edited = now; }
        if self.net.on() { let p = p.clone(); self.quill.anew.remove(&p.id); self.quill.was.entry(p.id.clone()).or_insert(was); self.net_post(&p); } self.web.rev += 1;
    }
    /// The server did not take the change: the post is what it was, and what it was to be is kept where it was written.
    pub(super) fn not_changed(&mut self, id: &str, why: Option<&'static str>) {
        self.quill.more.remove(id); let Some(was) = self.quill.was.remove(id) else { return }; let Some(k) = self.house.posts.iter().position(|p| p.id == id) else { return }; let new = self.house.posts[k].clone(); let h = self.undone(&new); { let p = &mut self.house.posts[k]; (p.text, p.raw, p.photos, p.hang, p.friends, p.edited) = (was.text, was.raw, was.photos, was.hang, was.friends, was.edited); }
        self.house.half.insert(format!("edit {id}"), h); self.asks.push(Ask::Save); if why.is_some() && self.over.is_none() { self.edit_post(k); if let Some(Over::Make(m)) = &mut self.over { m.why = why; } return; } self.tell(why.unwrap_or("ยังแก้ไม่ได้ ที่แก้ไว้เก็บให้แล้ว"));
    }
    /// One of yours that is not out yet says so where others say how long ago: that stands at the head, whatever hangs under it.
    pub(super) fn not_out(&self, k: usize) -> Option<&'static str> { self.unsent(account::About::Post(k)).map(|t| self.tr(if t.is_empty() { "กำลังส่ง" } else { "ยังไม่ได้ส่ง" })) }
    /// When it was put up, and that it was changed since.
    pub(super) fn when_of(&self, p: &Post) -> String { if let Some(t) = self.house.posts.iter().position(|q| q.id == p.id).and_then(|k| self.not_out(k)) { return t.into(); } let t = self.ago(p.when); if p.edited > 0 { format!("{t}, {}", self.tr("แก้แล้ว")) } else { t } }
}
