//! Living in a page of an older web: its own links lead to people, its own window is where you talk. The page itself is
//! painted by board.rs, once, into a picture that stays until something in it changes; only what belongs to this app and
//! not to that page (dressing, the way out) is painted over it at the screen's own density.
use super::{play::Deed, shelf::Shelf, suit::{Told, Year}, *};
use crate::board::{self, Board, Cast, Flow, View, What as Put, holds};
use warren_page::{Kind, Op, Which};
use std::hash::{DefaultHasher, Hash, Hasher};

/// What living on these pages needs to remember. None of it is saved.
#[derive(Default)]
pub(super) struct Web {
    /// boards to paint: `App::boards`
    pub ready: Vec<(u32, f32, Scene)>,
    pub(super) seen: HashMap<usize, (u64, Vec<Item>, [f32; 2])>,
    /// goes up when something a board shows has changed
    pub rev: u64,
    pub down: HashMap<usize, f32>, moved: HashMap<(usize, usize), [f32; 2]>, pub clock: Option<(u32, u32)>,
    /// the words being rewritten (a slot of the year, or `t:` and a thing's name), and when the text field last let go of them
    pub edit: Option<String>, pub since: f32, pub swap: Option<String>,
    /// what has moved on each page for what is written on it, and what is not there
    pub flow: HashMap<usize, Flow>,
    /// windows of a page that were closed: (room, group)
    pub shut: std::collections::HashSet<(usize, usize)>, /// the text of the page somebody asked to read
    pub read: Option<&'static str>, /// how far round the record is
    pub turn: f32, pub play: play::Play, /// how each page lies, and the hands that move it (stuck.rs, dress.rs)
    pub laid: HashMap<usize, stuck::Lay>, /// where a page that is gone past ends (clear.rs)
    pub seams: HashMap<usize, f32>, pub dress: dress::Dress, pub keep: keep::Keep, /// pages on their way to what they are now: how they were, since when
    pub glide: HashMap<usize, (Wear, f32)>, /// what whoever looks did to the light of a room (lamp.rs)
    pub lamp: Option<super::lamp::Lamp>, /// where everything on a page is (seat.rs)
    pub places: HashMap<u64, std::rc::Rc<Vec<crate::settle::Place>>>,
    /// the eras whose picture of your own page is as it should be
    pub tried: std::collections::HashSet<usize>,
}
impl Web {
    /// The same, with everything that was done in it forgotten: other people live here now.
    pub fn fresh(&self) -> Web { Web { clock: self.clock, rev: self.rev + 1, ..Web::default() } }
    pub fn forget(&mut self) { self.seen.clear(); self.ready.clear(); self.rev += 1; }
    /// The picture of this page is gone: it is painted again when it is next seen.
    pub fn unseen(&mut self, i: usize) { self.seen.remove(&i); }
    /// What the picture of a page was made of.
    pub fn pics(&self, i: usize) -> Vec<Pic> { self.seen.get(&i).map_or(vec![], |s| s.1.iter().map(|i| i.pic).filter(|p| *p != Pic::None).collect()) }
    /// The pictures painted so far, put away and put back: in between a page is painted again whether it changed or not (spoken.rs).
    pub fn hold(&mut self) -> Web { Web { seen: std::mem::take(&mut self.seen), ready: std::mem::take(&mut self.ready), ..Web::default() } }
    pub fn put_back(&mut self, w: Web) { (self.seen, self.ready) = (w.seen, w.ready); }
    /// What was painted without this picture, or with an older one, is painted again.
    pub fn lose(&mut self, p: Pic) { self.seen.retain(|_, s| !s.1.iter().any(|i| i.pic == p)); }
}

pub(super) use super::suit::ERAS;

pub(super) fn hex(c: u32) -> [f32; 4] { [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 1.0] }
/// A colour dark enough to read on white.
pub(super) fn ink(c: [f32; 4]) -> [f32; 4] { let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]; let k = (0.36 / l.max(0.01)).min(1.0); [c[0] * k, c[1] * k, c[2] * k, c[3]] }
/// A turn that is none: everything as if it were lit in white.
pub(super) const WHITE: f32 = crate::board::WHITE;
/// The same turn round the colour wheel the painter gives a tile (painter.wgsl, `hue`).
pub(super) fn hue(c: [f32; 4], a: f32) -> [f32; 4] {
    if a == 0.0 { return c; } if a > WHITE / 2.0 { let [r, g, b] = crate::board::turned([c[0], c[1], c[2]], a); return [r, g, b, c[3]]; }
    let (k, s, n) = (0.57735, a.sin(), a.cos()); let dot = k * (c[0] + c[1] + c[2]) * (1.0 - n);
    let x = [k * (c[2] - c[1]), k * (c[0] - c[2]), k * (c[1] - c[0])];
    let v = |i: usize| (c[i] * n + x[i] * s + k * dot).clamp(0.0, 1.0); [v(0), v(1), v(2), c[3]]
}

/// The people the boards were made with, as a link names them.
const FRIENDS: [&str; 8] = ["raven", "kittie", "luna", "yuki", "earn", "max", "mew", "dylan"];

/// The doors from this number up are not rooms: they are your own page in each era, for choosing one.
pub(super) const TRIED: usize = 1 << 20;
/// Said in the window of a sample person, where the message would be said to have arrived.
const SAMPLE: &str = "คนนี้เป็นตัวอย่าง ไม่มีใครได้รับ";
type Moved = Vec<[f32; 2]>;
/// So much of something may be under a window before it is hidden.
const HIDES: f32 = 0.2;
/// How much of two is on each other.
pub(super) fn on_each_other(a: [f32; 4], b: [f32; 4]) -> f32 { ((a[0] + a[2]).min(b[0] + b[2]) - a[0].max(b[0])).max(0.0) * ((a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1])).max(0.0) }

/// Words in the middle of their place, or from its left.
fn middle(mid: bool) -> Side { if mid { Side::Centre } else { Side::Left } }

impl App {
    /// The board a room wears, if it wears one. A room whose era has no name has gone back to its old page.
    pub(super) fn worn(&self, i: usize) -> Option<&'static Board> { self.laid(i).map(|l| l.0) }
    /// That board as it is laid out in what the app leaves of a window of this size, and how large a point of it is there: the wide one where all of
    /// it fits as it is (a year of small letters waits for a real desk), the one for a phone, enlarged, in anything narrower.
    pub(super) fn laid(&self, i: usize) -> Option<(&'static Board, f32)> {
        let id = &self.house.rooms.get(i)?.era.as_ref()?.id; if id.is_empty() { return None; } let id = warren_page::like(id); let (b, w, room) = (board::of(id)?, self.w, self.space()); // (a year from a newer app: the nearest one here)
        if w >= 2160.0 { Some((b, 1.5)) } else if w >= b.from && room >= b.reach { Some((b, 1.0)) } else { board::small(id).map(|s| (s, ((if room < w { room - 16.0 } else { room }) / s.w).min(1.5))) }
    }
    /// Their year on your page.
    pub(super) fn wear_theirs(&mut self, i: usize) {
        if let Some(theirs) = self.house.rooms[i].era.clone() {
            let from = self.house.rooms[i].handle.clone(); let mine = self.house.rooms[0].era.clone().unwrap_or_default(); let mut ops = vec![Op::Wear { id: theirs.id.clone(), from: Some(from) }, Op::Tint { hue: self.light_to_wear(i, theirs.hue) }]; ops.extend(self.face_of_mine());
            for id in mine.moved.keys().chain(mine.before.get(&theirs.id).into_iter().flat_map(|m| m.keys())) { ops.push(Op::Show { part: id.clone() }); ops.push(Op::Move { what: Which::Part(id.clone()), x: Some(0.0), y: Some(0.0), s: Some(1.0), r: Some(0.0), w: None, on: None }); }
            for (id, m) in &theirs.moved { ops.push(Op::Move { what: Which::Part(id.clone()), x: Some(m.x), y: Some(m.y), s: Some(m.s), r: Some(m.r), w: None, on: None }); if m.off { ops.push(Op::Hide { part: id.clone() }); } }
            let phone = |id: &String, m: Option<&warren_page::Moved>| Op::Phone { what: Which::Part(id.clone()), x: Some(m.map_or(0.0, |m| m.x)), y: Some(m.map_or(0.0, |m| m.y)), s: Some(m.map_or(1.0, |m| m.s)), r: Some(m.map_or(0.0, |m| m.r)), w: None, on: None }; for id in mine.phone.keys().chain(mine.before.get(&format!("{}.phone", theirs.id)).into_iter().flat_map(|m| m.keys())).filter(|k| !theirs.phone.contains_key(*k)) { ops.push(phone(id, None)); } for (id, m) in &theirs.phone { ops.push(phone(id, Some(m))); }
            if mine.things.is_empty() { ops.extend(theirs.things.iter().filter(|t| t.kind == Kind::Sticker && t.photo.is_empty() && /* a stamp is of whoever was there */ t.stamped().is_none()).map(Op::add)); }
            self.visit(0); self.act(Act::Dress); self.web.dress.tray = dress::Tray::None; self.does_to_page(ops); self.asks.push(Ask::Tick);
        }
    }
    /// Is there room beside the page for the window you talk in? It may stand over the edge of the page, no more.
    pub(super) fn roomy(&self, i: usize) -> bool { let Some((b, z)) = self.laid(i) else { return false }; let edge = b.groups.iter().find(|g| g.chat).map_or(b.w, |g| g.at[0]); b.reach > 0.0 && self.w / z >= b.w - (edge - b.reach) - 6.0 && b.groups.iter().filter(|g| g.chat).all(|g| g.at[3] <= self.view()[1] / z) }
    /// How large a point of the page is on the window.
    pub(super) fn zoom(&self) -> f32 { self.zoom_of(self.cur()) }
    pub(super) fn zoom_of(&self, i: usize) -> f32 { self.laid(i).map_or(1.0, |l| l.1) }
    /// What a page has to itself, in its own points. A year laid out for a phone stands in the middle of it.
    pub(super) fn sight(&self, i: usize) -> [f32; 2] { let (b, z) = self.laid(i).map_or((None, 1.0), |l| (Some(l.0), l.1)); [(if b.is_some_and(|b| b.w < 1000.0) { self.space_now() } else { self.w } / z).round(), (self.view()[1] / z).round()] }
    /// And with what the app has beside it: so wide is its wallpaper.
    fn wall_of(&self, i: usize) -> f32 { (self.w / self.zoom_of(i)).round() }
    /// Is the page's own window for talking left out?
    fn alone(&self, i: usize) -> bool { !self.page_talks(i) }
    /// What the owner of this page put on it, or moved to where it is, on the window: the group each belongs to, and where it lies. `rest`: as when one arrives, before anything is turned or dragged.
    pub(super) fn owners_own(&self, i: usize, rest: bool) -> Vec<[f32; 4]> {
        let (Some((b, z)), Some(l)) = (self.laid(i), self.web.laid.get(&i)) else { return vec![] }; let (size, scroll, moved) = if rest { (self.sight(i), 0.0, vec![]) } else { (self.sight(i), self.down_to(i).round(), self.windows(i, b)) };
        let theirs = |s: &&stuck::Stood| !s.off && !b.talks(s.g) && match s.part { None => true, Some(p) => l.shifts.get(p).is_some_and(|w| !w.way.stays()) };
        l.all.iter().filter(theirs).map(|s| { let (o, r) = (b.off(s.g, size, scroll, &moved), s.reach()); [(s.c[0] + o[0] - r[0]) * z, (s.c[1] + o[1] - r[1]) * z + self.view()[0], r[0] * 2.0 * z, r[1] * 2.0 * z] }).collect()
    }
    /// Would the window one talks in, where the year has it, lie on something its owner put there?
    pub(super) fn talk_covers(&self, i: usize) -> bool {
        let Some((b, z)) = self.laid(i) else { return false }; let size = self.sight(i); let all = self.owners_own(i, true); !all.is_empty() && b.groups.iter().enumerate().filter(|(_, g)| g.chat).any(|(n, g)| { let o = b.off(n + 1, size, 0.0, &[]); let r = [(g.at[0] + o[0]) * z, (g.at[1] + o[1]) * z + self.view()[0], g.at[2] * z, g.at[3] * z]; all.iter().any(|t| on_each_other(r, *t) > t[2] * t[3] * HIDES) })
    }

    // ---- moving about
    pub(super) fn dragged(&self, i: usize, g: usize) -> [f32; 2] { self.web.moved.get(&(i, g)).copied().unwrap_or_default() }
    /// Drags a window of the page, never out of sight.
    pub(super) fn drag(&mut self, g: usize, to: [f32; 2]) { let i = self.cur(); if let Some(b) = self.worn(i) { let m = self.inside(i, b, g, to); self.web.moved.insert((i, g), m); } }
    fn inside(&self, i: usize, b: &Board, g: usize, to: [f32; 2]) -> [f32; 2] {
        let (s, at) = (self.sight(i), b.groups[g].at); let o = b.off(g + 1, s, 0.0, &[]);
        let one = |k: usize| { let (a, room) = (at[k] + o[k], s[k] - at[k + 2]); (a + to[k]).clamp(room.min(0.0), room.max(0.0)) - a };
        [one(0), one(1)].map(f32::round)
    }
    pub(super) fn windows(&self, i: usize, b: &Board) -> Moved {
        let shake = self.shaking(To::One(i));
        b.groups.iter().enumerate().map(|(g, p)| { let m = self.stands_under(i, b, g).unwrap_or_else(|| self.web.moved.get(&(i, g)).map_or([0.0; 2], |m| self.inside(i, b, g, *m))); if p.chat { [m[0] + shake[0], m[1] + shake[1]] } else { m } }).collect()
    }
    /// Who a link leads to. Nobody, when there is no such room: then it is not a link.
    pub(super) fn leads(&self, i: usize, go: &str) -> Option<Act> {
        let n = self.house.rooms.len(); let room = |id: &str| self.house.rooms.iter().position(|r| r.id == id);
        let ring = |on: bool| (n > 2 || (n == 2 && i == 0)).then(|| Act::Visit(match (i, on) { (0, true) => 1, (0, false) => n - 1, (i, true) => i % (n - 1) + 1, (i, false) => (i + n - 3) % (n - 1) + 1 }));
        match go {
            id if self.real(i) && FRIENDS.contains(&id) => { let n = self.worn(i)?.friends.iter().position(|f| f.id == id)?; self.seats(i).get(n).map(|k| Act::Visit(*k)) }
            "all" => Some(if i == 0 { Act::Tab(Place::People) } else { Act::Do(Deed::Shelf(Shelf::Friends)) }), "next" => ring(true), "prev" => ring(false), "random" => (n > 2).then_some(Act::Random),
            "me" => (i != 0).then_some(Act::Visit(0)),
            "you" if self.visitor(i) => None, "you" => Some(Act::Visit(if i == 0 { self.maker()? } else { 0 })), // a place kept for whoever is looking; on your own page it is its maker's
            // a page worn by somebody who is on it themselves: that place belongs to the one it was made by
            id => match room(id)? { k if k != i => Some(Act::Visit(k)), 0 => None, _ => room("kittie").filter(|k| *k != i).map(Act::Visit) },
        }
    }
    /// Whose layout you wear: the neighbour who was here in that era first.
    pub(super) fn maker(&self) -> Option<usize> { if self.net.on() { /* the next friend, after those the page already shows */ return self.circle(0).get(self.worn(0)?.friends.len()).copied(); } let e = self.house.rooms[0].era.as_ref()?; let r = &self.house.rooms; r.iter().skip(1).position(|r| r.era.as_ref().is_some_and(|o| o.id == e.id && o.words.is_empty())).map(|k| k + 1).or((r.len() > 1).then_some(1)) }
    pub(super) fn visit(&mut self, i: usize) { self.finish(); self.lamp_as_it_was(); self.show(Place::Page(i)); self.cover.set(0.0); self.web.rev += 1; }

    /// What pressing things on these pages does.
    pub(super) fn surf(&mut self, a: Act) {
        let i = self.cur();
        match a {
            Act::Visit(k) if k < self.house.rooms.len() => self.visit(k),
            Act::Random => { let n = self.house.rooms.len(); if n < 2 { return self.act(Act::Tab(Place::Swipe)); } let mut k = 1 + (self.time * 977.0) as usize % (n - 1); if k == i { k = k % (n - 1) + 1; } self.visit(k); }
            Act::Send if self.field_now() == "note" => if let Some(to) = self.whom("note") { let t = self.text("note"); self.send_off(to, &t); },
            Act::Send => for id in ["pop", "talk"] { if let Some(to) = self.whom(id).filter(|to| self.live == id || self.laid.contains_key(to)) { let t = self.text(id); self.send_off(to, &t); break; } },
            Act::Talk => { self.pop = None; self.live = "talk"; self.asks.push(Ask::Focus); }
            Act::Nudge => {
                let r = &self.house.rooms[i]; let name = r.name.clone();
                let year = Year::like(r.era.as_ref().map_or("", |e| e.id.as_str())); let text = year.nudge(&name); self.nudge(To::One(i), text);
            }
            Act::Wear(0) => self.act(Act::Dress),
            // their year, their colours, where they have everything, and their stickers when you have none; your words and photos stay.
            // Signed in, your page shows whatever face you have now; only another photo hung there is kept with it
            // it is only tried on, so nobody has to be asked whether they are sure
            Act::Wear(i) => self.wear_theirs(i),
            Act::Year(k) => { self.act(Act::Dress); self.act(Act::Era(k)); }
            Act::Era(k) => {
                self.finish(); self.web.down.remove(&0); self.asks.push(Ask::Tick); let Some((id, _)) = ERAS.get(k) else { /* the old room */ let was = self.house.rooms[0].era.clone().unwrap_or_default(); if let Some(e) = &mut self.house.rooms[0].era { e.id.clear(); } return self.kept(was, vec![]); };
                // its words stay with it, for when it is worn again
                let mut ops = vec![Op::Wear { id: (*id).into(), from: None }]; ops.extend(self.face_of_mine()); self.does_to_page(ops);
            }
            _ => {}
        }
    }
    /// In the sample house nobody knows your face but your page.
    fn face_of_mine(&self) -> Option<Op> { let r = &self.house.rooms[0]; (!self.net.on() && !r.face.is_empty() && !r.era.as_ref().is_some_and(|e| e.photos.contains_key("me"))).then(|| Op::Hang { slot: "me".into(), photo: Some(r.face.clone()) }) }
    #[cfg(test)] pub(super) fn says_now(&self, id: &str) -> String { self.says(id) }
    /// A photo was chosen or dropped. False when this is not for a page of an older web.
    pub(super) fn hang(&mut self, key: &str) -> bool {
        let i = self.cur(); if self.worn(i).is_none() { return false; }
        if i != 0 { if self.house.rooms[i].bond == Bond::Friend { self.utter(To::One(i), String::new(), Some(key.into()), None); } } else { self.hang_up_here(key); } true
    }

    /// Was this year made with them? Raven wrote what 1998 says, kittie what 2007 says. On everybody else's page, in the sample house too, the year says nothing about who has it.
    pub(super) fn born(&self, i: usize) -> bool { let r = &self.house.rooms[i]; i != 0 && !self.real(i) && r.era.as_ref().and_then(|e| Year::of(&e.id)).is_some_and(|y| y.first() == r.id) }
    /// What a slot of somebody's page says while they wrote nothing there.
    pub(super) fn unwritten(&self, i: usize, id: &str) -> String {
        if !self.born(i) && let Some(s) = self.house.rooms[i].era.as_ref().and_then(|e| warren_page::year(&e.id)).and_then(|y| y.slot(id)) { return self.plainly(i, s); }
        self.worn(i).and_then(|b| b.words.iter().find(|w| w.id == id)).map(|w| w.text.clone()).unwrap_or_default()
    }
    /// What the year says for them there. Where one tells of oneself it is what they say of themselves everywhere, when they do.
    fn plainly(&self, i: usize, s: &warren_page::Slot) -> String {
        let r = &self.house.rooms[i]; let t = s.unwritten(&r.name); if s.id != "about" { return t; } let t = if r.bio.is_empty() { t } else { r.bio.clone() }; if r.pronouns.is_empty() { t } else { format!("{t}\n{}", r.pronouns) }
    }
    /// What you are asked for in a slot of your page, in your language. Nobody else sees it and it is never kept: it is not something you said.
    pub(super) fn asked_for(&self, id: &str) -> Option<&'static str> { let s = warren_page::year(&self.house.rooms[0].era.as_ref()?.id)?.slot(id)?; let t = s.ask[usize::from(self.lang == crate::say::Lang::English)]; if t.is_empty() { self.unseen(id).then(|| self.tr("เขียนตรงนี้")) } else { Some(t) } }
    /// Would nobody but you see what the year has written there ("BFFz 4eva"), because you have not written it? Then it is not shown to you as if they did.
    fn unseen(&self, id: &str) -> bool { let Some(b) = self.worn(0) else { return false }; let own = format!("wrote:{id}"); let mut all = b.words.iter().filter(|k| k.id == id).peekable(); all.peek().is_some() && all.all(|k| k.on.as_deref().is_some_and(|c| c.contains("wrote:")) && !board::holds(&k.on, &|w| w != own && self.holds_for_others(0, w))) }
    // ---- the page as a picture
    pub(super) fn paint(&mut self, pen: &mut Pen, i: usize, b: &'static Board, [w, h, wall]: [f32; 3], scroll: f32, moved: &[[f32; 2]], alone: bool, time: f32, live: bool) -> (Flow, stuck::Lay) {
        let Some((mut e, there)) = self.gliding(i) else { return Default::default() }; if live { e.hue = self.light_of(i, e.hue); }
        // the window you talk in says whose it is; the page's first owner is already written there
        let mut words = std::borrow::Cow::Borrowed(&e.words); let mut photos = std::borrow::Cow::Borrowed(&e.photos); let year = if self.born(i) { None } else { warren_page::year(&e.id) };
        for p in year.iter().flat_map(|y| &y.photos).filter(|p| !p.now.is_empty() && !e.photos.contains_key(p.id)) { photos.to_mut().insert(p.id.into(), p.now.into()); }
        let maker = if i == 0 { self.maker() } else { None };
        // every picture the page has, by the name it has on the board
        let mut known: HashMap<String, Pic> = HashMap::new(); for (name, ..) in &b.art { if let Some(n) = name.strip_prefix("@entry:") { if let Some(k) = self.entry(i, n).and_then(|p| p.photos.first().cloned()) { let p = self.pic(&k); known.insert(name.clone(), p); } } else if !name.starts_with('@') { let p = self.pic(&format!("era/{name}")); known.insert(name.clone(), p); } } for k in photos.values() { let p = self.pic(k); known.insert(k.clone(), p); } let me = self.face(maker.unwrap_or(0));
        let pic = |name: &str, id: Option<&str>| match id.and_then(|id| photos.get(id)) { Some(k) => (known[k], true), None if name == "@me" => (me, true), None => (known.get(name).copied().unwrap_or(Pic::None), false) };
        if year.is_some() || !e.words.is_empty() { let (w, r) = (words.to_mut(), &self.house.rooms[i]); w.insert("@name".into(), Year::like(&e.id).window(&r.name)); let here = w.get("title").unwrap_or(&r.name).clone(); w.insert("@here".into(), here);
            for s in year.iter().flat_map(|y| &y.words).filter(|s| !e.words.contains_key(s.id) && b.words.iter().any(|w| w.id == s.id && w.text != s.now)) { w.insert(s.id.into(), self.plainly(i, s)); } }
        // while you dress it, an empty place says what could be there
        let mut asks: HashSet<&str> = HashSet::new(); if live && i == 0 && self.dressing() { for s in year.iter().flat_map(|y| &y.words) { let said = e.words.get(s.id); if said.map_or(s.now.is_empty() || self.unseen(s.id), |t| t.trim().is_empty()) && let Some(t) = self.asked_for(s.id).or(said.filter(|_| !s.now.is_empty() && !s.now.contains('{')).map(|_| s.now)) { asks.insert(s.id); words.to_mut().insert(s.id.into(), t.into()); } } }
        if let Some(m) = maker { words.to_mut().insert("@me".into(), self.house.rooms[m].name.clone()); }
        // what the app knows and the page says: how many friends, what is playing, what was said last
        for k in b.words.iter().filter(|k| k.id.starts_with('@')) { if let Some(t) = self.tells(i, &k.id) { words.to_mut().insert(k.id.clone(), t); } }
        let lies = self.lying(i, &e, b); let flow = b.flow(&mut pen.kit.ty, &words, &e.letters, &|w: &str| self.holds(i, w), &lies);
        let cast = self.cast_of(i, b, live); let none = cast.as_ref().map(|c| c.hide.iter().filter(|n| !c.none.contains_key(n)).copied().collect::<HashSet<usize>>()).unwrap_or_default(); let prints = b.prints(&flow, cast.as_ref(), &pic, &|p| (pen.ratio)(p));
        let (ways, fit) = if live { self.parts_lie(i, &e, b, &flow, &none, &prints) } else { (stuck::shifts(&e, b, &flow), HashSet::new()) }; let (mut lay, mut things) = self.lay_out(pen, i, &e, b, &flow, [w, h, wall], scroll, moved, time, &there, ways); lay.fit = fit; if live && i == 0 { self.callers_stand(pen, &e, b, &flow, &none, &prints, [w, h, wall], scroll, moved, &mut lay, &mut things); } let held = self.web.dress.grown(&lay);
        // for whoever goes past it ends where the app's own begins, and what does not fit is not there: not drawn, and not said to whoever listens
        let seam = if live { self.seam(i, b, &flow, &lay, &none, &prints) } else { None }; if live { match &seam { Some(s) => { self.web.seams.insert(i, s.y); } None => { self.web.seams.remove(&i); } } }
        if let Some(s) = seam.as_ref().filter(|s| !s.things.is_empty()) { for (t, (id, [from, to])) in things.iter_mut().zip(std::mem::take(&mut lay.drawn)).rev() { if !s.things.contains(&id) { continue; } if s.op >= 0.01 { for q in &mut t.1 { q.quad.b[3] *= s.op; } continue; } t.1.clear(); if let Some(h) = &mut pen.kit.heard && to <= h.len() { h.drain(from..to); } } }
        let behind = self.laid_behind(&e, b, live); let a = &*self; let has = |w: &str| a.holds(i, w); let others = |w: &str| a.holds_for_others(i, w); let far = |w: &str| a.far(i, w);
        b.draw(pen, &View { w, h, scroll, moved, alone, words: &words, asks: &asks, hue: e.hue, pic: &pic, time, clock: self.web.clock.unwrap_or((23, 58)), cast: cast.as_ref(), has: &has, others: (i == 0 && self.dressing()).then_some(&others as &dyn Fn(&str) -> bool), far: &far, turn: self.web.turn, flow: &flow, shifts: &lay.shifts, held, things: &things, wall, long: if live { a.all_long(i, b) } else { 0.0 }, seam: seam.as_ref(), behind, fit: &e.fit, letters: &e.letters });
        if seam.as_ref().is_none_or(|s| s.op > 0.5 || b.cal.as_ref().is_none_or(|c| c.g != 0 || flow.at(0, [c.x, c.y, c.w * 7.0, c.h * 5.0], false)[1] < s.y - 1.0)) { self.month(pen, i, b, [w, h], scroll, moved, &flow, e.hue); } (flow, lay)
    }
    /// They put away whom their page shows, and chose nobody since. (Of somebody else the server says so as long as it is so; what you choose is known here first.)
    pub(super) fn shows_nobody(&self, i: usize) -> bool { let r = &self.house.rooms[i]; r.away.top && (i != 0 || r.era.as_ref().is_none_or(|e| e.friends.is_none())) }
    /// Whom somebody's page shows as their friends: those they chose. Where they chose nobody: friends you have in common, and for you whoever you talk with most lately.
    pub(super) fn circle(&self, i: usize) -> Vec<usize> {
        if self.shows_nobody(i) { return vec![]; }
        let r = &self.house.rooms; let own = r[i].era.as_ref().filter(|_| i == 0).and_then(|e| e.friends.as_ref()); let only = if i != 0 && r[i].chose > 0 { r[i].chose as usize } else { usize::MAX }; let mut v: Vec<usize> = own.unwrap_or(&r[i].top).iter().take(only).filter_map(|t| self.house.find(t)).filter(|k| *k != i).collect(); if own.is_some() { v.retain(|k| r[*k].bond == Bond::Friend); return v; }
        // a page of the sample house shows whom it was made with; its first owner, where it would show whoever wears it
        if v.is_empty() && i != 0 && !self.real(i) && let Some(b) = self.worn(i) { v = b.friends.iter().filter_map(|f| self.house.find(&f.id)).map(|k| if k == i { self.house.find("kittie").unwrap_or(k) } else { k }).filter(|k| *k != i).collect(); }
        if i == 0 { let mut f: Vec<usize> = (1..r.len()).filter(|k| r[*k].bond == Bond::Friend && !v.contains(k)).collect(); f.sort_by_key(|k| -self.last_at(To::One(*k))); v.extend(f); } v
    }
    /// Who has which place among them. A year can keep one for whoever is looking: they get the next that is free, and the one it kept stays empty.
    pub(super) fn seats(&self, i: usize) -> Vec<usize> {
        if self.shows_nobody(i) { return vec![]; } let mut v = self.circle(i); let keeps = |b: &Board| b.hits.iter().any(|h| h.go.as_deref() == Some("you"));
        if i != 0 && self.real(i) && !self.visitor(i) && !v.contains(&0) && (!v.is_empty() || self.house.rooms[i].bond == Bond::Friend) && self.worn(i).is_some_and(|b| v.len() < b.friends.len() && keeps(b)) { v.push(0); } v
    }
    /// The people on somebody's page. In the sample house a board keeps the friends it was made with; whoever signed the guestbook is real everywhere.
    #[cfg(test)] pub(super) fn cast(&mut self, i: usize, b: &'static Board) -> Option<Cast> { self.cast_of(i, b, false) }
    /// `live`: the page itself, not a small picture of it.
    pub(super) fn cast_of(&mut self, i: usize, b: &'static Board, live: bool) -> Option<Cast> {
        let mut c = Cast::default(); let (real, born) = (self.real(i), self.born(i)); let who = self.seats(i); let you = b.draw.iter().find_map(|d| match &d.what { Put::Word { t, id: Some(id), .. } if id == "@me" => Some(t.clone()), _ => None });
        if real { for (n, f) in b.friends.iter().enumerate() {
            c.hide.extend(&f.more); let Some(k) = who.get(n).copied() else { c.hide.extend(f.names.iter().map(|x| x.0).chain(f.faces.iter().copied())); continue };
            for (x, max, mid) in &f.names { let t = you.clone().filter(|_| k == 0 && i != 0).unwrap_or_else(|| self.name(k)); c.say.insert(*x, (t, *max, 1, middle(*mid == 1))); } let p = self.face(k); for x in &f.faces { if p == Pic::None { c.hide.insert(*x); } else { c.pic.insert(*x, p); } }
        } }
        // their own face where the board has its first owner's, unless they hung another photo there
        let own = born || self.house.rooms[i].era.as_ref().is_some_and(|e| e.photos.contains_key("me")); let mine = self.face(i); let nobody = if i == 0 { self.maker().is_none() } else { self.visitor(i) }; let guest = Some(if i == 0 { self.maker().unwrap_or(0) } else { 0 }).filter(|k| self.face(*k) == Pic::None).map(|k| self.initial(k)); let english = self.lang == crate::say::Lang::English && !self.born(i);
        // (with nobody in it, the frame of that place goes too)
        if nobody { let v: Vec<(usize, [f32; 4])> = b.draw.iter().filter_map(|d| match (&d.what, d.at) { (Put::Art { a, .. }, Some(r)) if b.art[*a].0 == "@me" => Some((d.g, r)), _ => None }).collect(); c.hide.extend(b.draw.iter().enumerate().filter(|(_, d)| matches!(d.what, Put::Box { .. }) && d.at.is_some_and(|r| v.iter().any(|(g, a)| *g == d.g && r[0] >= a[0] - 5.0 && r[1] >= a[1] - 5.0 && r[0] + r[2] <= a[0] + a[2] + 5.0 && r[1] + r[3] <= a[1] + a[3] + 5.0))).map(|(n, _)| n)); }
        let posted = self.posted(i, b); let e = self.house.rooms[i].era.as_ref(); let year = e.map_or("", |e| e.id.as_str());
        let hung: Vec<&str> = e.iter().flat_map(|e| e.photos.keys().map(|k| k.as_str())).chain(warren_page::year(year).iter().flat_map(|y| &y.photos).filter(|p| !p.now.is_empty()).map(|p| p.id)).chain(Year::like(year).stays().iter().copied()).collect();
        for (n, d) in b.draw.iter().enumerate() { if !born && d.own == 1 { c.hide.insert(n); continue; } match &d.what {
            // no photo yet: whoever can hang one is told so, everybody else sees a letter where there is a frame for one
            // (a year that has a picture of itself there, with nobody in it, keeps that until there is one of theirs)
            Put::Art { id: Some(id), .. } if id == "me" && !own && mine == Pic::None && Year::like(year).stays().contains(&"me") => {}
            Put::Art { id: Some(id), under, .. } if id == "me" && !own => if mine == Pic::None { c.hide.insert(n); if live && i == 0 && self.dressing() { c.none.insert(n, (self.tr("รูปของคุณ").into(), true)); } else if under.is_empty() { c.none.insert(n, (self.initial(i), false)); } } else { c.pic.insert(n, mine); },
            // nobody's photo stands in for theirs: the place is empty, and says so to whoever can fill it
            Put::Art { id: Some(id), .. } if !born && id != "me" && !id.starts_with("f-") && !hung.contains(&id.as_str()) && !posted.iter().any(|p| p.0 == n) => { c.hide.insert(n); if live && i == 0 && self.dressing() { c.none.insert(n, (self.tr("ใส่รูปตรงนี้").into(), true));
                // (the small sign the year has there while it is empty makes room for that)
                if let Some(r) = d.at { c.hide.extend(b.draw.iter().enumerate().filter(|(_, o)| o.g == d.g && o.p == d.p && d.p > 0 && matches!(o.what, Put::Tile { .. }) && o.at.is_some_and(|a| a[2] < r[2] * 0.4 && a[3] < r[3] * 0.4 && a[0] >= r[0] && a[1] >= r[1] && a[0] + a[2] <= r[0] + r[2] && a[1] + a[3] <= r[1] + r[3])).map(|(k, _)| k)); } } }
            // a page can be made in two languages; whoever reads neither Thai nor Japanese reads English
            Put::Word { t, id: None, x, y, w, .. } if english && let Some((e, mid)) = crate::say::on_a_board(t) => {
                // on a button it has the button's width; and in a list whose words end in one line, that is where it ends too
                let key = if mid { b.hits.iter().filter(|h| h.g == d.g && h.at[3] < 60.0 && h.at[0] <= *x && h.at[0] + h.at[2] >= x + w && h.at[1] <= *y && h.at[1] + h.at[3] >= *y).map(|h| h.at[2] - 12.0).fold(f32::MAX, f32::min) } else { f32::MAX };
                let ends = !mid && b.draw.iter().enumerate().any(|(k, o)| k != n && o.g == d.g && o.p == d.p && matches!(&o.what, Put::Word { id: None, x: a, y: h, w: z, .. } if (a + z - x - w).abs() < 0.6 && (a - x).abs() > 1.0 && (h - y).abs() < 80.0));
                c.say.insert(n, (e.into(), if key < f32::MAX { key.max(w * 1.6) } else { (w * 1.6).max(if ends { 72.0 } else { 56.0 }) }, 1, if ends { Side::Right } else { middle(mid) }));
            }
            Put::Art { a, .. } if b.art[*a].0 == "@me" && (nobody || guest.is_some()) => { c.hide.insert(n); if let Some(t) = guest.as_ref().filter(|_| !nobody) { c.none.insert(n, (t.clone(), false)); } } Put::Word { id: Some(id), .. } if nobody && id == "@me" => { c.hide.insert(n); } _ => {}
        } }
        for (n, k) in posted { let key = self.house.posts[k.0].photos[k.1].clone(); let p = self.pic(&key); c.pic.insert(n, p); }
        let book: Vec<Note> = self.book_there(i).cloned().collect();
        for (n, g) in b.guests.iter().enumerate() {
            let Some(note) = book.get(n) else { c.hide.extend(g.all.0..g.all.1); continue }; let k = self.house.find(&note.by); c.hide.extend(g.more.iter().copied()); c.say.insert(g.name.0, (k.map_or(String::new(), |k| self.name(k)), g.name.1, 1, middle(g.name.2 == 1))); c.say.insert(g.text.0, (note.text.clone(), g.text.1, g.text.2, Side::Left));
            if let Some(x) = g.date { let w = when::wall(note.when, self.tz); c.say.insert(x, (format!("{} {} {}  {}", ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][w.m - 1], w.d, w.y, when::hm(note.when, self.tz)), 300.0, 1, Side::Left)); }
            if let Some(x) = g.face { match k.map(|k| self.face(k)) { Some(p) if p != Pic::None => { c.pic.insert(x, p); } _ => { c.hide.insert(x); } } }
        }
        Some(c)
    }
    /// The wall of some years is what somebody posted (`Cut::posts`): their own photos, the newest first, where they hung nothing else. (What is drawn, the post and which of its photos.)
    pub(super) fn posted(&self, i: usize, b: &Board) -> Vec<(usize, (usize, usize))> {
        let Some(e) = self.house.rooms[i].era.as_ref().filter(|e| !self.born(i) && Year::like(&e.id).posts()) else { return vec![] };
        let all = self.posts_of(i).into_iter().flat_map(|k| (0..self.house.posts[k].photos.len()).map(move |n| (k, n))); let mut v: Vec<(usize, [f32; 4])> = b.draw.iter().enumerate().filter(|(_, d)| matches!(&d.what, Put::Art { id: Some(id), .. } if id != "me" && !e.photos.contains_key(id))).map(|(n, d)| (n, d.at.unwrap_or_default())).collect();
        // the newest at the top, wherever that is on this layout
        v.sort_by(|a, b| (a.1[1], a.1[0]).partial_cmp(&(b.1[1], b.1[0])).unwrap_or(std::cmp::Ordering::Equal)); v.into_iter().map(|p| p.0).zip(all).collect()
    }
    /// Pixels to a point of the page, and whether they land on whole pixels of the screen.
    fn grain(&self, b: &Board, z: f32, px: f32) -> (f32, bool) { if b.px == 0.0 { (px * z, true) } else { (b.px, (px * z).fract() == 0.0) } }
    /// A room's page, painted again only when something in it changed.
    pub(super) fn compose(&mut self, i: usize) { self.composed(i, true); }
    fn composed(&mut self, i: usize, again: bool) {
        // (gone past, it is a picture of their page like any other)
        if self.place == Place::Swipe && !self.house.rooms[i].talk.is_empty() { return self.unsaid(i, |a| a.composed(i, again)); }
        let Some(b) = self.worn(i) else { return };
        let size = self.sight(i); let wall = self.wall_of(i); let (scroll, moved, alone) = (self.down_to(i).round(), self.windows(i, b), self.alone(i));
        let screen = self.kit().px; let px = self.grain(b, self.zoom_of(i), screen).0; let slid = self.rolled(Pane::Window(i));
        // pictures that move do so a few times a second; between those there is nothing to look at
        let now = self.stand.unwrap_or(self.time); let now = if b.slides(now) { now } else { (now * 20.0).floor() / 20.0 }; let step = now.to_bits(); let draft = self.drafts.get(&To::One(i)).cloned().unwrap_or_default(); let live = self.live == "talk" || self.live.is_empty(); let shown = if draft.is_empty() { if self.typing && live { None } else { Some(true) } } else { (!live).then_some(false) };
        let mut k = DefaultHasher::new();
        (self.web.rev, step, self.web.glide.get(&i).map(|_| self.time.to_bits()), shown, alone, (size.map(f32::to_bits), wall.to_bits(), self.clear().foot.to_bits(), self.out.x.to_bits(), self.place == Place::Swipe), (scroll.to_bits(), self.all_long(i, b).to_bits()), slid.to_bits(), px.to_bits()).hash(&mut k); for m in &moved { m.map(f32::to_bits).hash(&mut k); }
        let k = k.finish();
        if self.web.seen.get(&i).is_some_and(|s| s.0 == k) { return; }
        self.kit().px = px;
        let (mut end, mut flow) = (0.0, Default::default());
        let items = self.pen(|a, pen| {
            flow = a.paint(pen, i, b, [size[0], size[1], wall], scroll, &moved, alone, now, true);
            if !alone && let Some(c) = &b.chat { let o = b.off(c.g, size, scroll, &moved); end = a.chat(pen, i, c, [c.at[0] + o[0], c.at[1] + o[1], c.at[2], c.at[3]]); }
            if !alone && let (Some(hint), Some(f)) = (shown, &b.field) { let o = b.off(f.g, size, scroll, &moved); let look = Look { size: f.s, hard: b.px != 0.0, ..Look::default() }; let t = if hint { let t = a.tr(if a.net.on() { "พิมพ์ตรงนี้" } else { SAMPLE }); pen.kit.ty.cut(t, Some(&f.f), Look { max: f.at[2], ..look }, 1).unwrap_or(t.to_string()) } else { pen.kit.ty.cut(&draft, Some(&f.f), Look { max: f.at[2], ..look }, 1).unwrap_or(draft.clone()) }; pen.line(f.at[0] + o[0], f.at[1] + o[1] + (f.at[3].min(f.s * 1.7) / 2.0 + f.s * 0.35).round(), &t, &f.f, look, [f.c[0], f.c[1], f.c[2], if hint { 0.42 } else { 1.0 }], [0.0; 2], None, None); }
        });
        self.kit().px = screen; self.wish(&items); self.web.flow.insert(i, flow.0); self.web.laid.insert(i, flow.1);
        let end = end * self.zoom_of(i); if !alone { self.roll(Pane::Window(i), end); }
        let all = [wall, size[1]]; if self.web.seen.get(&i).is_none_or(|s| s.1 != items || s.2 != all) {
            self.web.ready.retain(|r| r.0 != i as u32);
            self.web.ready.push((i as u32, px, Scene { film: if self.film_behind(i).is_some() { crate::pen::GLASS } else { DARK }, at: [0.0; 2], size: all, grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items: items.clone() }));
        }
        self.web.seen.insert(i, (k, items, all));
        // how long it is, and how high the first thing on it begins, are known now that it is laid out
        if (self.down_to(i).round() != scroll || self.alone(i) != alone) && again { self.composed(i, false); }
    }
    /// How far down the page this rect lies now.
    pub(super) fn fell(&self, i: usize, at: [f32; 4]) -> f32 { self.web.flow.get(&i).map_or(at[1], |f| f.at(0, at, false)[1]) }
    /// Your page as it would be in another era.
    pub(super) fn try_on(&mut self, k: usize, time: f32) -> Scene {
        if TRIED + k >= sides::DOOR { return self.try_side(TRIED + k, time); }
        let was = self.house.rooms[0].era.clone(); let id = ERAS.get(k).map_or(String::new(), |e| e.0.into()); let new = warren_page::edit_at_home(&was.clone().unwrap_or_default(), &[Op::Wear { id, from: None }]).doc;
        self.house.rooms[0].era = Some(new); let s = self.era_door(0, time); self.house.rooms[0].era = was; s
    }
    /// The same page as a picture on its door.
    pub(super) fn era_door(&mut self, i: usize, time: f32) -> Scene { self.page_still(i, [1440.0, 900.0], time) }
    /// The top of somebody's page, for a window this large.
    pub(super) fn page_as_it_is(&mut self, i: usize, size: [f32; 2]) -> Scene { self.page_still(i, size, 0.0) }
    /// What you and they said to each other is for the page itself, when you have gone there. While a picture of it is painted (in the feed, on a
    /// card, in a list, going past), all of that is out of the house: whoever stands beside you reads none of it, whatever pages learn to show.
    pub(super) fn unsaid<T>(&mut self, i: usize, f: impl FnOnce(&mut App) -> T) -> T {
        let last = self.last_at(To::One(i)); let r = &mut self.house.rooms[i]; let was = (std::mem::take(&mut r.talk), std::mem::replace(&mut r.last, last), self.drafts.remove(&To::One(i)));
        let t = f(self); let r = &mut self.house.rooms[i]; (r.talk, r.last) = (was.0, was.1); if let Some(d) = was.2 { self.drafts.insert(To::One(i), d); } t
    }
    /// All of somebody's page as it is on a phone (the window is that wide already), whether it is one of one-pixel letters, and where
    /// links and the song can be pressed. `most`: it is cut there.
    pub(super) fn page_on_a_phone(&mut self, i: usize, [w, most]: [f32; 2]) -> Option<(Scene, bool, Vec<([f32; 4], String, bool)>)> {
        self.unsaid(i, |a| a.phone_print(i, [w, most]))
    }
    fn phone_print(&mut self, i: usize, [w, most]: [f32; 2]) -> Option<(Scene, bool, Vec<([f32; 4], String, bool)>)> {
        let b = self.house.rooms[i].era.as_ref().and_then(|e| board::small(warren_page::like(&e.id)))?; let hard = b.px != 0.0; let px = if hard { b.px } else { 2.0 }; let screen = std::mem::replace(&mut self.kit().px, px); let moved = vec![[0.0; 2]; b.groups.len()];
        // once to see how high it is, and once as high as that
        let mut out = Default::default(); let _ = self.pen(|a, pen| out = a.paint(pen, i, b, [w, b.tall, w], 0.0, &moved, true, 0.0, false)); let (flow, lay): (Flow, stuck::Lay) = out; let h = (b.h + flow.end()).ceil().min(most); let items = self.pen(|a, pen| { a.paint(pen, i, b, [w, h, w], 0.0, &moved, true, 0.0, false); }); self.kit().px = screen;
        let e = self.house.rooms[i].era.clone()?; let song = self.song_of(i).map(|s| s.url).filter(|u| !u.is_empty()); let mut v = vec![]; let around = |s: &stuck::Stood| { let [rx, ry] = s.reach(); [s.c[0] - rx, s.c[1] - ry, rx * 2.0, ry * 2.0] };
        let all: Vec<warren_page::Thing> = self.seated(i, &e, b).into_iter().map(|t| t.0).collect(); for t in &all { let url = match t.kind { warren_page::Kind::Link if !t.url.is_empty() => t.url.clone(), warren_page::Kind::Song => match &song { Some(u) => u.clone(), None => continue }, _ => continue }; if let Some(s) = lay.find(&t.id, false) { v.push((around(s), url, t.kind == warren_page::Kind::Song)); } }
        if let Some(u) = &song { for k in &b.hits { if holds(&k.on, &|w| self.holds(i, w)) && matches!(self.does(i, k.go.as_deref(), k.act.as_deref()), Some(Act::Do(play::Deed::Play | play::Deed::Listen))) { v.push((flow.at(k.g, k.at, false), u.clone(), true)); } } }
        v.retain(|(r, ..)| r[1] < h && r[0] < w && r[0] + r[2] > 0.0); for (r, ..) in &mut v { let (x, y) = (r[0].max(0.0), r[1].max(0.0)); *r = [x, y, (r[0] + r[2]).min(w) - x, (r[1] + r[3]).min(h) - y]; }
        Some((self.scene(i, [0.0; 2], [w, h], None, items), hard, v))
    }
    fn page_still(&mut self, i: usize, size: [f32; 2], time: f32) -> Scene {
        let screen = std::mem::replace(&mut self.kit().px, 1.0);
        let items = self.unsaid(i, |a| a.pen(|a, pen| if let Some(b) = a.house.rooms[i].era.as_ref().and_then(|e| board::of(&e.id)) { let moved = vec![[0.0; 2]; b.groups.len()]; a.paint(pen, i, b, [size[0], size[1], size[0]], 0.0, &moved, true, time, false); }));
        self.kit().px = screen;
        self.scene(i, [0.0; 2], size, None, items)
    }

    // ---- talking, the way each of those years did it
    /// Fills `at` with what was said. Gives back how far it can be scrolled.
    fn chat(&mut self, pen: &mut Pen, i: usize, c: &board::Chat, at: [f32; 4]) -> f32 {
        let (z, pane, to) = (self.zoom_of(i), Pane::Window(i), To::One(i));
        let many = self.house.rooms[i].talk.len();
        let year = Year::like(&c.skin); let [top, foot] = year.lining();
        let old = std::mem::replace(&mut pen.clip, [at[0], at[1], at[0] + at[2], at[1] + at[3]]);
        // from the newest back, no further than can be seen: a long friendship costs nothing
        let tall = self.hung_back(pane, to, [at[2], at[3], foot, z], |a, k| a.say(pen, i, year, k, at, None)); let all = tall.len() == many; let mut sum = top + foot + tall.iter().sum::<f32>(); let slid = self.rolled(pane) / z;
        let told = all && many > 0; if told { sum += 22.0; } let end = (sum - at[3]).max(0.0); let slid = slid.min(end);
        let mut y = if sum <= at[3] { at[1] + sum - foot } else { at[1] + at[3] - foot + slid };
        for (k, h) in (0..many).rev().zip(tall.iter().copied()) { y -= h; if y < at[1] + at[3] && y + h > at[1] { self.say(pen, i, year, k, at, Some(y.round())); } }
        // it lies on their page, and is not part of it
        if told { let t = self.tr("มีแค่คุณสองคนที่เห็น"); let look = Look { size: 12.0, side: Side::Centre, max: at[2] - 12.0, hard: year.hard(), ..Look::default() }; pen.text(at[0] + at[2] / 2.0, (y - 19.0).round(), t, Some("arimo-400"), look, [0.5, 0.5, 0.52], 1.0); }
        pen.clip = old; self.hung_so(pane, to, [at[3], foot, z], &tall);
        if all { end } else { end + 400.0 }
    }
    /// One thing said, `y` its top. Without a `y` only its height is wanted.
    fn say(&mut self, pen: &mut Pen, i: usize, year: Year, k: usize, [x, _, w, _]: [f32; 4], y: Option<f32>) -> f32 {
        let photo = self.house.rooms[i].talk[k].photo.clone().map(|p| { let p = self.pic(&p); (p, (pen.ratio)(p).max(0.2)) }); let r = &self.house.rooms[i]; let m = &r.talk[k]; let when = if m.when == 0 { String::new() } else { when::hm(m.when, self.tz) };
        let tail = (m.me && k + 1 == r.talk.len() && m.state == State::Said).then(|| if self.net.on() { "Delivered" } else { self.tr(SAMPLE) }); let text = if m.note && m.state == State::Gone { self.tr("ข้อความนี้ถูกลบแล้ว") } else { &m.text };
        year.told(pen, &Told { x, y: y.unwrap_or(0.0), w, draw: y.is_some(), hard: year.hard(), me: m.me, note: m.note, text, photo, who: if m.me { "you" } else { &r.name }, name: if m.me { &self.house.rooms[0].name } else { &r.name }, when: &when, first: k.checked_sub(1).is_none_or(|p| r.talk[p].me != m.me || r.talk[p].note), tail, hue: self.light_of(i, r.era.as_ref().map_or(0.0, |e| e.hue)) })
    }

    // ---- on the window: the painted page, what can be pressed on it, and, on your own, the tools
    pub(super) fn site(&mut self, pen: &mut Pen, i: usize, live: bool) {
        let Some(b) = self.worn(i) else { return };
        let (z, screen) = (self.zoom_of(i), pen.kit.px); let size = self.sight(i); let (scroll, moved, alone) = (self.down_to(i).round(), self.windows(i, b), self.alone(i));
        let from = self.hits.len(); let touch = live; let dress = if i == 0 { self.dress.x.clamp(0.0, 1.0) } else { 0.0 }; let dressing = i == 0 && self.dress.to > 0.0;
        let high = self.view()[1]; if self.film_behind(i).is_some() { pen.room(self.w, high); } pen.board([0.0, 0.0, self.w, high], Pic::Board(i as u32), self.grain(b, z, screen).1);
        let flow = self.web.flow.get(&i).cloned().unwrap_or_default();
        let place = |g: usize, r: [f32; 4]| { let o = b.off(g, size, scroll, &moved); let r = flow.at(g, r, true); [(r[0] + o[0]) * z, (r[1] + o[1]) * z, r[2] * z, r[3] * z] };
        let lay = self.web.laid.get(&i).cloned().unwrap_or_default(); let mid = |r: [f32; 4]| ([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0], [r[2] / 2.0, r[3] / 2.0]);
        // where something on part `p` is now: its middle, half its size, its turn. None when that part was put away
        let spot = |g: usize, p: usize, r: [f32; 4]| -> Option<([f32; 2], [f32; 2], f32)> {
            let (c, half) = mid(place(g, r)); let Some(s) = p.checked_sub(1).and_then(|p| lay.shifts.get(p)) else { return Some((c, half, 0.0)) }; if s.off { return None; }
            let o = b.off(g, size, scroll, &moved); let q = s.way.at([c[0] / z - o[0], c[1] / z - o[1]]); Some(([(q[0] + o[0]) * z, (q[1] + o[1]) * z], half.map(|v| v * s.way.s), s.way.r))
        }; let reel = self.place == Place::Swipe;
        if !reel { self.mark(touch, [self.w / 2.0, high / 2.0], [self.w / 2.0, high / 2.0], 0.0, Act::Pane(Pane::Page)); }
        let mut stuck = false; for g in 0..=b.groups.len() {
            let part = g.checked_sub(1).map(|k| &b.groups[k]);
            if dressing || (alone && part.is_some_and(|p| p.chat)) || g.checked_sub(1).is_some_and(|k| self.web.shut.contains(&(i, k)) || !self.is_there(i, b, k)) { continue; }
            // a window hides what is under it; a picture that belongs to the page does not
            if let Some(p) = part && (p.chat || b.hits.iter().any(|h| h.g == g)) { let (c, half) = mid(place(g, p.at)); self.mark(touch, c, half, 0.0, Act::Panel); }
            if !alone && let Some(c) = b.chat.as_ref().filter(|c| c.g == g) { let (c, half) = mid(place(g, c.at)); self.mark(touch, c, half, 0.0, Act::Pane(Pane::Window(i))); if touch { self.says_new(pen, Pane::Window(i), [c[0], c[1] + half[1]]); } }
            if !alone && let Some(f) = b.field.as_ref().filter(|f| f.g == g) {
                let r = place(g, f.at); let (c, half) = mid(r); self.mark(touch, c, half, 0.0, Act::Talk);
                if touch { let text = self.drafts.get(&To::One(i)).cloned().unwrap_or_default(); self.offer("talk", Field { id: "talk".into(), x: r[0], y: r[1], w: r[2], h: r[3].min(f.s * 1.7 * z), text, size: f.s * z, ink: [f.c[0], f.c[1], f.c[2]], face: f.f.clone(), ..Field::default() }); }
            }
            // a photo opens large, unless pressing it does something else
            for (k, d) in b.draw.iter().enumerate() { if d.g == g && let (Put::Art { id: Some(_), .. }, Some(at)) = (&d.what, d.at) && holds(&d.on, &|w| self.holds(i, w)) && let Some((c, half, r)) = spot(g, d.p, at) { self.mark(touch, c, half, r, Act::Do(Deed::Photo(k))); } }
            let press = |a: &mut App, h: &board::Hit| {
                let act = match h.act.as_deref() { Some("grab") => g.checked_sub(1).map(Act::Grab), _ => if holds(&h.on, &|w| a.holds(i, w)) { a.does(i, h.go.as_deref(), h.act.as_deref()) } else { None } };
                if let Some(act) = act && let Some((c, half, r)) = spot(g, h.p, h.at) { a.mark(touch, c, [half[0] + 2.0, half[1] + 2.0], r, act); }
            };
            for h in b.hits.iter().filter(|h| h.g == g && !b.row(&h.on)) { press(self, h); }
            self.days(i, b, g, touch, &place); self.visitors(i, b, g, touch, &place);
            // what its owner stuck on lies over the page, and under the computer's own windows
            if (g == b.groups.len() || b.talks(g + 1)) && !std::mem::replace(&mut stuck, true) { self.stuck_hits(i, b, &lay, touch, &|g, c| { let o = b.off(g, size, scroll, &moved); [(c[0] + o[0]) * z, (c[1] + o[1]) * z] }, z); }
            for h in b.hits.iter().filter(|h| h.g == g && b.row(&h.on)) { press(self, h); }
        }
        // what is not shown is not pressed
        if let Some(y) = self.web.seams.get(&i).map(|y| (y - scroll) * z) { let mut n = 0; self.hits.retain(|h| { n += 1; n <= from || matches!(h.act, Act::Pane(_)) || h.c[1] - h.half[1] * 0.5 < y }); }
        if self.albums_there(i) { let y = (self.its_long(i, b) - scroll) * z; let was = pen.op; if reel { pen.op = self.out.x.clamp(0.0, 1.0); } if pen.op > 0.01 { let n = self.hits.len(); self.albums_on(pen, i, y); if !touch { self.hits.truncate(n); } } pen.op = was; }
        if !reel { self.falling(pen, i, [self.w, high]); }
        if i == 0 {
            if dress > 0.003 { pen.op = dress; self.hands(pen, touch && dressing); pen.op = 1.0; }
        }
    }
    /// The name and the face of whoever wrote in the guestbook lead to their page.
    fn visitors(&mut self, i: usize, b: &Board, g: usize, touch: bool, place: &dyn Fn(usize, [f32; 4]) -> [f32; 4]) {
        let by: Vec<Option<usize>> = self.book_there(i).take(b.guests.len()).map(|n| self.house.find(&n.by).filter(|k| *k != i)).collect();
        for (v, k) in b.guests.iter().zip(by) {
            let Some(k) = k else { continue }; let Some(d) = b.draw.get(v.name.0).filter(|d| d.g == g) else { continue }; let Put::Word { x, y, w, style, .. } = &d.what else { continue };
            let mut r = [*x, y - style.s, w.max(44.0), style.s * 1.3]; if let Some(f) = v.face.and_then(|f| b.draw.get(f)).and_then(|d| d.at) { let (x, y) = (r[0].min(f[0]), r[1].min(f[1])); r = [x, y, (r[0] + r[2]).max(f[0] + f[2]) - x, (r[1] + r[3]).max(f[1] + f[3]) - y]; }
            let r = place(g, r); self.mark(touch, [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0], [r[2] / 2.0, r[3] / 2.0], 0.0, Act::Visit(k));
        }
    }
}
