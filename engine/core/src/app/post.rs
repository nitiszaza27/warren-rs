//! What somebody put up (how it hangs in the feed: hang.rs): the plate on its frame where you do something with it, and the page
//! it has to itself. A heart, a word for everybody and a word for them alone are one thing: you answer. So they are in one
//! place, made of what the frame is made of. What is said under a post is a conversation like any other (`To::Under`), in the
//! look of whoever made the post: the rows, the strip on one of them and the place to write are the chat's (chats.rs).
use super::{account::About, alone::Spot, bar::solid, hang, suit::{self, held, Suit}, *};

/// How high the plate is, with the room around it.
pub(super) const PLATE: f32 = 60.0;
/// Nobody touched anything for so long: everything stands still, and the machine can rest.
const RESTS: f32 = 15.0;
/// The same behind a talk.
const AIRS: f32 = 24.0;
pub(super) const GLINT: &str = "f M12 1C12.9 8.6 15.4 11.1 23 12 15.4 12.9 12.9 15.4 12 23 11.1 15.4 8.6 12.9 1 12 8.6 11.1 11.1 8.6 12 1Z";

/// Where a row is measured and not drawn: below every window.
pub(super) const FAR: f32 = 1e6;
/// How much of it something may lose, or be wider and higher, to fill the stage: a photo from a phone fills a phone's window.
const FILLS: [f32; 2] = [0.82, 1.16];
/// Narrower than this for how high it is, and a picture is read from its top down, as wide as there is room for.
const STRIP: f32 = 0.42;
/// Which of the things in an open post is on its stage, in whole things; `held`: a hand has it, and `at.to` is where it was taken from.
pub(super) struct Leaf { at: Spring, held: bool }
impl Default for Leaf { fn default() -> Leaf { Leaf { at: Spring::at(0.0, 260.0), held: false } } }

/// What stands above a keyboard that came up under an open post (or the shelf that opened there), and where one was before.
/// `low`, `end`: where the place to write began, and how far down it went, until then; `gap`: how far it still is from where it goes, `since` when that began; `sticks`: whether the end was being followed.
#[derive(Default)]
pub(super) struct Raised { on: bool, up: bool, was: f32, low: f32, end: f32, what: Above, gap: f32, since: f32, sticks: bool }
/// The last words; the one that is being answered; whatever stood lowest before; the way back up from the last words; and nothing, once a hand has moved it.
#[derive(Clone, Default, PartialEq)]
pub(super) enum Above { #[default] Hand, Last, One(String), Lowest, Back }
impl Raised { pub(super) fn on(&self) -> bool { self.on } pub(super) fn by_hand(&mut self) { self.what = Above::Hand; } /// so much came in over what one reads
    pub(super) fn grew(&mut self, by: f32) { self.was += by; self.end += by; } }
/// How long it takes to get there where the keyboard does not take it along.
const RISES: f32 = 0.28;

pub(super) fn luck(id: &str) -> u32 { id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) >> 3 }
/// Something that jumps about, 0 to 1, always the same for the same two numbers.
pub(super) fn dice(a: u32, b: u32) -> f32 { let n = a.wrapping_mul(374_761_393).wrapping_add(b.wrapping_mul(668_265_263)); let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177); ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0 }

impl App {
    /// The post with a window to itself: a page on a phone, a sheet where there is room for one.
    pub(super) fn open_post(&self) -> Option<String> { match (&self.over, self.place) { (Some(over::Over::Post(id)), _) => Some(id.clone()), (_, Place::Post(n)) => self.house.known.get(n as usize).cloned(), _ => None } }
    /// To a post, as this window shows one.
    pub(super) fn go_to_post(&mut self, id: String) {
        if self.open_post().as_ref() == Some(&id) && self.over.is_none() { return self.say_here(); }
        self.put_by(); let to = self.under_post(&id); self.net_under(to); for p in [Pane::Post, Pane::Over] { self.opens_new(p, to); } self.quoted = Default::default(); (self.alone, self.low, self.leaf, self.raised) = (false, false, Leaf::default(), Raised::default()); if self.wide() { self.rolls.remove(&Pane::Over); return self.lift_up(over::Over::Post(id)); }
        if let To::Under(n) = to { self.rolls.remove(&Pane::Post); self.show(Place::Post(n as u32)); }
    }
    /// To what was said under it, the last of it; and when nothing was, to where one says something.
    pub(super) fn go_below(&mut self, id: String) { let none = self.house.posts.iter().find(|p| p.id == id).is_some_and(|p| p.said == 0 && p.notes.is_empty()); self.go_to_post(id); self.low = true; if none { self.say_here(); } }
    fn say_here(&mut self) { self.live = "note"; self.asks.retain(|a| *a != Ask::Blur); self.asks.push(Ask::Focus); }
    /// A photo as a print, turned: paper round it, a shadow under it.
    pub(super) fn turned_print(&self, pen: &mut Pen, s: &Suit, p: Pic, c: [f32; 2], half: [f32; 2], rot: f32) {
        let cl = self.cloth(s); let (e, foot, paper) = s.year.print(&cl); let spin = Some([c[0], c[1], rot]);
        let r = [c[0] - half[0], c[1] - half[1], half[0] * 2.0, half[1] * 2.0]; let all = [r[0] - e, r[1] - e, r[2] + e * 2.0, r[3] + e + foot]; pen.soft([all[0], all[1] + 5.0, all[2], all[3]], 0.38, 2.0, 11.0); pen.flat(all, solid([paper[0], paper[1], paper[2]]), 1.5, 0, 0.0, spin); pen.flat(r, cl.tone.lift, 0.0, 0, 0.0, spin); pen.art(r, p, None, 0.0, Fix::default(), None, spin);
    }

    // ---- what is alive
    /// Seconds, in small steps, for what moves by itself the way pictures of those years did. None: nothing does now.
    pub(super) fn beat(&self) -> Option<f32> { if self.house.quiet != 0 || self.still || !self.front || self.near.who.is_some() { return None; } if let Some(t) = self.stand { return Some(t); } if self.stands_still() { return None; } Some(((self.time - self.woke) * 12.0).floor() / 12.0) }
    /// Nobody did anything for a while, and everything that moves is back where it stands.
    fn stands_still(&self) -> bool { let end = ((self.stirred - self.woke + RESTS) / crate::words::ROUND).ceil() * crate::words::ROUND; self.time - self.woke >= end }
    /// Somebody did something. What had come to rest begins again, from where it stands.
    pub(super) fn stir(&mut self) { if self.stands_still() { self.woke = self.time; } self.stirred = self.time; }
    /// How late it is for what moves behind a talk. It never jumps and never goes in steps: when nobody has done anything for a while it slows down until
    /// it stands, wherever it is, and goes on from there. So a wall may move in any time it likes.
    pub(super) fn breath(&self) -> f32 { self.stand.unwrap_or(self.air[0]) }
    /// Another step of it. Nobody is told that something moves: a shell that is not told paints at the pace of a film, which is plenty for this and a third of the work.
    pub(super) fn airs(&mut self, dt: f32) {
        let to = self.pop.or(if self.place.talks() { self.chat } else { None }); let on = self.house.quiet == 0 && !self.still && self.front && self.time - self.stirred < AIRS && to.and_then(|t| self.talk_suit(t)).is_some_and(|s| s.year.air());
        let [t, v] = self.air; let v = v + (f32::from(on) - v) * (dt * 1.6).min(1.0); let v = if v < 0.01 && !on { 0.0 } else { v }; self.air = [t + dt * v, v];
    }
    /// What moves on their frame while it is the one you look at: each year its own.
    pub(super) fn glints(&mut self, pen: &mut Pen, s: &Suit, r: [f32; 4], seed: u32) {
        if s.year.id() == "film" && self.world(s.who) == PLAIN { return; } // (dust in the light of a projector, and there is none)
        let Some(t) = self.beat() else { return }; let a = self.cloth(s).accent; s.year.glints(self, pen, [a[0], a[1], a[2]], r, seed, t);
    }

    // ---- the plate
    /// What you can do about something, as part of the frame it hangs in: your heart, and something said. The last thing somebody said stands on it, with their name, and stands still.
    pub(super) fn plate(&mut self, pen: &mut Pen, k: usize, own: Option<&Suit>, [x, y, w, h]: [f32; 4]) {
        self.within(own, |a| {
            let c = a.tone(); match own { Some(s) => a.tab(pen, s, [x, y, w, h]), None => pen.flat([x, y, w, h], c.lift, h / 2.0, 0, 0.0, None) } if a.waiting_row(pen, About::Post(k), [x + 10.0, y + h / 2.0 - 22.0, w - 20.0]) { return; }
            let cy = y + h / 2.0; let at = a.your_heart(pen, k, own, [x + 6.0, cy]); let at = a.few_who(pen, k, [at, cy], if w > 420.0 { 5 } else { 3 }); pen.flat([at + 5.0, cy - 11.0, 1.0, 22.0], [c.ink[0], c.ink[1], c.ink[2], 0.2], 0.0, 0, 0.0, None); let from = at + 16.0; let p = &a.house.posts[k]; let (said, by) = (p.said.max(p.notes.len() as u32), a.house.find(&p.by));
            a.knob(pen, [x + w - 20.0, cy], icons::MORE, 18.0, c.soft, Act::Desk(account::Do::Open(account::Desk::More(About::Post(k))))); let mut end = x + w - 42.0;
            if said > 0 { let t = said.to_string(); let tw = a.long(pen, &t, 13.0, true); pen.text(end - tw, cy - 9.3, &t, None, Look { size: 13.0, bold: true, ..Look::default() }, c.ink, 1.0); pen.icon([end - tw - 11.0, cy], icons::TALK, 16.0, c.ink, 1.0); end -= tw + 28.0; }
            let room = end - from; let press = [from - 8.0, y, x + w - 38.0 - from, h]; a.glow(pen, press, 8.0); a.hot(pen, press, Act::Below(k));
            let last = a.said_last_under(k); if said == 0 { let t = match by.filter(|i| *i != 0).map(|i| a.name(i)) { Some(n) => format!("{} {n}", a.tr("พูดอะไรกับ")), None => a.tr("พูดอะไรเพิ่ม").to_string() }; pen.icon([from + 9.0, cy], icons::TALK, 18.0, c.soft, 1.0); a.label(pen, [from + 25.0, cy - 10.0, room - 25.0], &t, 14.0, false, c.soft); }
            else if let Some((who, t)) = last { let nw = a.label(pen, [from, cy - 9.8, room * 0.42], &who, 13.5, true, c.ink); a.label(pen, [from + 7.0 + nw, cy - 9.8, room - 7.0 - nw], &t, 13.5, false, c.ink); }
        });
    }
    /// Whoever liked it, you first: small, side by side after the heart, and not on the picture. All of them are there when it is opened. Gives back where they end.
    fn few_who(&mut self, pen: &mut Pen, k: usize, [x, cy]: [f32; 2], most: usize) -> f32 {
        if self.house.quiet == 2 { return x; } let me = &self.house.rooms[0].id; let p = &self.house.posts[k]; let who: Vec<usize> = p.liked.then_some(0).into_iter().chain(p.hearts.iter().filter(|h| *h != me).filter_map(|h| self.house.find(h)).filter(|i| !self.rests(*i))).take(most).collect(); if who.is_empty() { return x; }
        // yours has just come, and the others make room for it
        let t = self.pasted.as_ref().filter(|q| q.0 == p.id && p.liked).map_or(1.0, |q| ((self.time - q.1) / 0.26).clamp(0.0, 1.0)); let new = 1.0 - (1.0 - t).powi(3); let (z, step, on, lit) = (22.0, 15.0, self.tone().lift, pen.op); let from = x + 3.0 - (1.0 - new) * if who.len() > 1 { step } else { z + 8.0 };
        for (n, i) in who.iter().enumerate().rev() { let l = from + n as f32 * step; pen.op = lit * if n == 0 { new } else { 1.0 }; pen.flat([l - 1.5, cy - z / 2.0 - 1.5, z + 3.0, z + 3.0], on, z, 0, 0.0, None); self.portrait(pen, *i, [l, cy - z / 2.0], z, None); } pen.op = lit;
        let end = from + (who.len() - 1) as f32 * step + z; if end > x { self.hot(pen, [x, cy - 20.0, end - x, 40.0], Act::Post(k)); } end + 5.0
    }
    /// Who said the last thing under it, and what, on one line.
    pub(super) fn said_last_under(&self, k: usize) -> Option<(String, String)> { let to = To::Under(self.house.known.iter().position(|n| *n == self.house.posts[k].id).unwrap_or(usize::MAX)); self.house.posts[k].notes.iter().rev().filter(|m| !m.note && !self.folded(m)).find_map(|m| { let i = self.house.find(&m.by).filter(|i| !self.rests(*i))?; Some((if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) }, self.said_short(to, m))) }) }
    pub(super) fn said_short(&self, to: To, m: &Msg) -> String { if m.text.is_empty() { self.sent(m).into() } else { self.called_out(to, m).replace('\n', " ") } }
    /// Your heart on something, and how many there are. Gives back where it ends.
    pub(super) fn your_heart(&mut self, pen: &mut Pen, k: usize, own: Option<&Suit>, [x, cy]: [f32; 2]) -> f32 {
        let c = self.tone(); let p = &self.house.posts[k]; let (liked, n, id) = (p.liked, p.likes, p.id.clone()); let red = own.map_or(chats::hex3(bar::RED), |s| { let a = self.cloth(s).accent; chats::clear([a[0], a[1], a[2]], c.lift) });
        // pressed, it jumps
        let t = self.pasted.as_ref().filter(|p| p.0 == id).map_or(1.0, |p| ((self.time - p.1) / 0.42).clamp(0.0, 1.0)); let z = 23.0 * (1.0 + 0.55 * (t * std::f32::consts::PI).sin() * (1.0 - t)); let t = n.to_string(); let tw = if n > 0 { self.long(pen, &t, 14.0, true) + 4.0 } else { 0.0 }; let r = [x, cy - 20.0, 38.0 + tw, 40.0];
        self.glow(pen, r, 10.0); pen.icon([x + 18.0, cy], if liked { icons::HEART } else { icons::HEART_LINE }, z, if liked { red } else { c.ink }, 1.0); if n > 0 { pen.text(x + 34.0, cy - 10.0, &t, None, Look { size: 14.0, bold: true, ..Look::default() }, c.ink, 1.0); } self.hot(pen, r, Act::Like(k)); x + r[2]
    }

    // ---- one post, and all of the window for it
    /// Over whatever has a window to itself on a phone: the way back, whose it is, and what else there is. In the look of whoever it is about. Gives back where what lies under it begins.
    pub(super) fn head_line(&mut self, pen: &mut Pen, s: Option<&Suit>, name: &str, line: &str, whose: Option<To>) -> [f32; 2] { self.head_beside(pen, s, name, line, whose, 1) }
    /// The same, with so many keys at the right end of it: a name ends before them.
    pub(super) fn head_beside(&mut self, pen: &mut Pen, s: Option<&Suit>, name: &str, line: &str, whose: Option<To>, keys: usize) -> [f32; 2] {
        let c = self.tone(); self.touch.brow = c.ink; let (w, roof) = (self.w, self.top + HEAD); match s { Some(s) => self.head_of(pen, s, [0.0, 0.0, w, roof]), None => { /* (only over the front of a crew does anything go on under it: elsewhere there is nothing to see through it) */ if matches!(self.place, Place::Crew(_)) && self.chat.is_none() { self.glass(pen, [0.0, 0.0, w, roof], &c, 0.72, 0.0); } else { pen.flat([0.0, 0.0, w, roof], c.paper, 0.0, 0, 0.0, None); } pen.flat([0.0, roof - 0.5, w, 0.5], c.line, 0.0, 0, 0.0, None); } } self.mark(true, [w / 2.0, roof / 2.0], [w / 2.0, roof / 2.0], 0.0, Act::Panel);
        let y = roof - HEAD / 2.0; self.knob(pen, [self.left() + 9.0, y], icons::LEFT, 22.0, c.ink, Act::Back); let mut x = self.left() + 32.0; let end = w - self.corner[1] - 50.0 - keys.saturating_sub(1) as f32 * 40.0;
        if let Some(to) = whose { self.crowd(pen, to, [x, y - 17.0], 34.0, c.paper); x += 45.0; } let room = end - x; let up = if line.is_empty() { 11.0 } else { 19.5 };
        let mut ly = y + 2.5; let nw = match s { Some(s) if line.is_empty() => self.lettered(pen, s, name, [x, y - up - 1.0, room], 20.0)[0], Some(s) => { let n = self.titled(pen, s, name, [x, y - up - 1.0, room], 18.0, ly); ly = n[1]; n[0] } None => self.label(pen, [x, y - up, room], name, if line.is_empty() { 18.0 } else { 15.5 }, true, c.ink) }; if !line.is_empty() { let line = whose.map_or(line.to_string(), |to| self.number_whole(pen, to, line, room)); self.label(pen, [x, ly, room], &line, 12.5, false, c.soft); }
        match whose { Some(To::One(i)) => self.someone(pen, i, [x - 47.0, y - 20.0, nw + 52.0, 40.0]), Some(To::Many(g)) if self.net.on() && self.crew_of(To::Many(g)).is_none() => self.hot(pen, [x - 47.0, y - 20.0, nw + 52.0, 40.0], Act::Desk(account::Do::Open(account::Desk::Folk(g)))), _ => {} } [w - self.corner[1] - 26.0, y]
    }
    /// Where a line at the top of a phone's window begins.
    pub(super) fn left(&self) -> f32 { if cfg!(target_os = "macos") && self.safe[0] < 1.0 && !self.wide() { self.corner[0] } else { 16.0 } }
    pub(super) fn post_page(&mut self, pen: &mut Pen, n: u32) {
        let id = self.house.known.get(n as usize).cloned().unwrap_or_default(); let k = self.house.posts.iter().position(|p| p.id == id); let who = k.and_then(|k| self.house.find(&self.house.posts[k].by));
        let (Some(k), Some(i)) = (k, who) else { let t = self.tr("โพสต์"); self.head_line(pen, None, t, "", None); let (w, c, t) = (self.w, self.tone(), self.tr("โพสต์นี้ดูไม่ได้แล้ว")); pen.text(w / 2.0, self.full * 0.42, t, None, Look { size: 15.0, side: Side::Centre, max: w - 48.0, ..Look::default() }, c.soft, 1.0); return };
        let s = self.dressy(i); let s = s.as_ref(); self.within(s, |a| a.one_post(pen, k, i, To::Under(n as usize), s));
    }
    /// On a phone: what they put up, and under it what was said, all the way down to where one says something.
    fn one_post(&mut self, pen: &mut Pen, k: usize, i: usize, to: To, s: Option<&Suit>) {
        let (w, full, c) = (self.w, self.full, self.tone()); let (id, when) = (self.house.posts[k].id.clone(), self.when_of(&self.house.posts[k])); let roof = self.top + HEAD; let whole = [0.0, 0.0, w, full]; if let Some(s) = s { self.paper(pen, s, whole); } self.hot(pen, whole, Act::Pane(Pane::Post));
        // what is on the stage leaves room for the heart and for a line to write; a keyboard that comes up does not make it smaller
        let pics = self.things_in(k); let most = self.top + self.h - roof - 70.0 - 62.0; let stage = if pics.is_empty() { 0.0 } else { self.stage_tall(pen, &pics, w, most.max(160.0)) };
        let menu = self.said_under(pen, [k, i], to, s, Under { pane: Pane::Post, at: [0.0, roof, w, self.floor() - roof], stage, hearts: true, words: true }, |a, pen, y| a.on_stage(pen, s, &pics, [0.0, y, w, stage], [0.0, y, w, stage], roof, true));
        let (n, t) = (if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) }, when); let at = self.head_line(pen, s, &n, &t, Some(To::One(i))); if let Some(k) = self.house.posts.iter().position(|p| p.id == id) { self.knob(pen, at, icons::MORE, 21.0, c.ink, Act::Desk(account::Do::Open(account::Desk::More(About::Post(k))))); }
        self.over_under(pen, to, menu, [0.0, roof, w, 0.0]);
    }
    /// Where there is room for a sheet: what they put up in its frame, larger, and beside it the conversation, in the same look.
    pub(super) fn post_sheet(&mut self, pen: &mut Pen, id: &str, all: [f32; 4]) {
        let Some(k) = self.house.posts.iter().position(|p| p.id == id) else { return self.act(Act::Shut) }; let p = self.house.posts[k].clone(); let Some(i) = self.house.find(&p.by) else { return self.act(Act::Shut) }; let c = self.tone(); let own = self.dressy(i); let to = self.under_post(id);
        // `g`: how far everything is from the edge of the sheet, and from each other
        let (g, side) = (14.0, 392.0f32.min(all[2] * 0.5)); let [mt, ms, mf] = if own.is_some() { [58.0, 16.0, 16.0] } else { [0.0; 3] }; let most = (all[3] - 70.0).min(880.0); let pics = self.things_in(k); let shape = pics.iter().map(|q| (pen.ratio)(*q)).fold(f32::MAX, f32::min).clamp(0.6, 1.9); let (iw, ih) = ((all[2] - 60.0 - side - g * 3.0 - ms * 2.0).clamp(120.0, 960.0), most - g * 2.0 - mt - mf);
        let there = if pics.is_empty() { self.lead_of(&p.text).map(|l| l.0) } else { None };
        let big = (pics.is_empty() && there.is_none()).then(|| self.big(pen, own.as_ref(), [&p.text, &p.raw], [iw.min(600.0), ih], true)); let (pw, ph) = match &big { _ if let Some(l) = &there => { let b = self.lead_box(pen, l, iw.min(576.0), own.as_ref(), Spot::Post(k)); (b[0], b[1].min(ih)) } Some(b) => (b.size[0], b.size[1].min(ih)), None => { let (a, b) = if iw / ih > shape { (ih * shape, ih) } else { (iw, iw / shape) }; (a.max(340.0f32.min(iw)), b) } }; let (fw, fh) = ((pw + ms * 2.0).round(), (ph + mt + mf).round());
        let [x, y, w, h] = self.sheet_of(pen, all, fw + side + g * 3.0, (fh + g * 2.0).max(560.0).min(most)); let frame = [x + g, (y + (h - fh) / 2.0).round(), fw, fh]; let photo = [frame[0] + ms, frame[1] + mt, fw - ms * 2.0, fh - mt - mf];
        if let Some(o) = &own { self.mount(pen, o, frame, [mt, ms, mf], 1.0); }
        if let Some(b) = &big { if let Some(o) = &own { self.weave(pen, o, photo, frame, 1.0, 0.0); } self.in_words(pen, own.as_ref(), b, photo, &p.id); } else if let Some(l) = &there { if let Some(o) = &own { self.weave(pen, o, photo, frame, 1.0, 0.0); } self.within(own.as_ref(), |a| a.lead_card(pen, l, photo, own.as_ref(), Spot::Post(k))); } else { self.on_stage(pen, own.as_ref(), &pics, photo, frame, photo[1], false); if own.is_none() { suit::corners(pen, photo, 14.0, c.paper); } }
        if let Some(o) = &own { let (n, t) = (if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) }, self.when_of(&p)); let r = self.tag(pen, o, &n, &t, [frame[0], frame[1], fw, mt]); self.someone(pen, i, r); }
        // the conversation, on their wall
        let r = [frame[0] + fw + g, y + g, x + w - g - (frame[0] + fw + g), h - g * 2.0]; let s = own.as_ref(); let clip = held(pen, r); let head = 56.0;
        let menu = self.within(s, |a| {
            let c = a.tone(); if let Some(s) = s { a.paper(pen, s, r); } a.hot(pen, r, Act::Pane(Pane::Over)); let under = held(pen, [r[0], r[1] + head, r[2], r[3] - head]);
            let menu = a.said_under(pen, [k, i], to, s, Under { pane: Pane::Over, at: [r[0], r[1] + head, r[2], r[3] - head], stage: 0.0, hearts: s.is_none(), words: big.as_ref().is_none_or(|b| b.cut) }, |_, _, _| {});
            pen.clip = under; let q = [r[0], r[1], r[2], head]; match s { Some(s) => a.head_of(pen, s, q), None => pen.flat([q[0], q[1] + head - 1.0, q[2], 1.0], c.line, 0.0, 0, 0.0, None) } a.hot(pen, q, Act::Panel);
            let end = q[0] + q[2]; let cy = q[1] + head / 2.0; a.knob(pen, [end - 24.0, cy], icons::CLOSE, 21.0, c.ink, Act::Shut); a.knob(pen, [end - 60.0, cy], icons::MORE, 19.0, c.ink, Act::Desk(account::Do::Open(account::Desk::More(About::Post(k)))));
            if s.is_some() { a.hearts_row(pen, k, s, [q[0] + 10.0, cy - 23.0, q[2] - 96.0]); } else { a.byline(pen, i, [q[0] + 6.0, cy - 17.0, q[2] - 96.0], "", p.when); } menu
        });
        pen.clip = clip; suit::corners(pen, r, 14.0, c.paper); pen.flat(r, c.line, 14.0, 0, 1.0, None); self.within(s, |a| a.over_under(pen, to, menu, [r[0], r[1] + head, r[2], 0.0]));
    }

    // ---- the stage
    /// The photos and clips of a post, in the order they were put.
    fn things_in(&mut self, k: usize) -> Vec<Pic> { let v = self.house.posts[k].photos.clone(); v.iter().map(|q| self.pic(q)).collect() }
    /// How many there are in the post that is open.
    pub(super) fn leaves(&self) -> usize { self.open_post().and_then(|id| self.house.posts.iter().find(|p| p.id == id)).map_or(0, |p| p.photos.len()) }
    /// Which one is looked at.
    pub(super) fn leaf_now(&self) -> usize { (self.leaf.at.to.round().max(0.0) as usize).min(self.leaves().saturating_sub(1)) }
    pub(super) fn leaf_to(&mut self, n: usize) { if n < self.leaves() { self.leaf.at.to = n as f32; self.leaf.held = false; self.rolls.remove(&Pane::Strip); } }
    fn leaf_wide(&self) -> f32 { self.hits.iter().rev().find(|h| h.act == Act::Pane(Pane::Looks)).map_or(self.w, |h| h.half[0] * 2.0).max(1.0) }
    /// A hand moves it by `d` points: the next one comes in as this one goes out, and past the last it gives only a little.
    pub(super) fn leaf_by(&mut self, d: f32) { let end = self.leaves().saturating_sub(1) as f32; let by = -d / self.leaf_wide(); let from = self.leaf.at.to; self.leaf.held = true; let x = &mut self.leaf.at.x; let out = *x + by < 0.0 || *x + by > end; *x = (*x + if out { by * 0.35 } else { by }).clamp((from - 1.0).max(-0.4), (from + 1.0).min(end + 0.4)); }
    /// Let go, at `v` points a second: a fifth of the way, or a flick, is enough for the next one.
    pub(super) fn leaf_go(&mut self, v: f32) { if !std::mem::take(&mut self.leaf.held) { return; } let end = self.leaves().saturating_sub(1) as f32; let v = -v / self.leaf_wide(); let l = &mut self.leaf.at; let d = l.x - l.to + v.clamp(-3.0, 3.0) * 0.15; l.v = v; if d.abs() > 0.2 { let to = (l.to + d.signum()).clamp(0.0, end); if to != l.to { l.to = to; self.rolls.remove(&Pane::Strip); self.asks.push(Ask::Tick); } } }
    /// Is something before the one that is looked at? (Else a finger that goes that way goes back.)
    pub(super) fn leaf_first(&self) -> bool { self.leaf.at.to <= 0.0 && !self.leaf.held }
    pub(super) fn leaf_on(&mut self, dt: f32) -> bool { !self.leaf.held && self.leaf.at.step(dt) }
    /// How high the stage is, `w` wide: as the highest of them needs, but never more than there is room for; and all of that when they nearly need it.
    fn stage_tall(&self, pen: &Pen, pics: &[Pic], w: f32, most: f32) -> f32 { let need = pics.iter().map(|q| if let Some(d) = self.own_dots(*q) { hang::grown([w - 24.0, f32::MAX], Some(d))[1] + 44.0 } else { w / (pen.ratio)(*q).max(0.05) }).fold(0.0, f32::max); if need * FILLS[1] >= most { most.round() } else { need.round() } }
    /// Is it far longer than anybody's window?
    fn is_long(&self, pen: &Pen, q: Pic) -> bool { (pen.ratio)(q) < STRIP && self.own_dots(q).is_none() && self.film_in(q).is_none() }
    /// Where something lies whole in `r`; one of a few dots no larger than they bear.
    fn lies_whole(&self, pen: &Pen, q: Pic, [x, y, w, h]: [f32; 4]) -> [f32; 4] { match self.own_dots(q) { Some(d) => { let z = hang::grown([w, h], Some(d)); [(x + (w - z[0]) / 2.0).round(), (y + (h - z[1]) / 2.0).round(), z[0], z[1]] } None => self.contain(pen, q, [x, y, w, h]) } }
    /// Something far longer than its place, as wide as that: one goes down it with a finger. `front`: it is the one that is looked at.
    fn read_down(&mut self, pen: &mut Pen, q: Pic, [x, y, w, h]: [f32; 4], front: bool) { let z = (w / (pen.ratio)(q).max(0.01)).round(); let slid = if front { self.hot(pen, [x, y, w, h], Act::Pane(Pane::Strip)); self.roll(Pane::Strip, z - h) } else { 0.0 }; pen.art([x, y - slid, w, z], q, None, 0.0, Fix::default(), None, None); }
    /// One of them at a time, as large as the stage: what nearly has its shape fills it, anything else is hung on their cloth, whole. The others are beside it, a finger away, and never under it.
    /// `roof`: what of it is under the bar cannot be pressed. `opens`: pressed, it has the whole window.
    #[allow(clippy::too_many_arguments)]
    fn on_stage(&mut self, pen: &mut Pen, s: Option<&Suit>, pics: &[Pic], r: [f32; 4], all: [f32; 4], roof: f32, opens: bool) {
        let [x, y, w, h] = r; if y > pen.clip[3] || y + h < pen.clip[1] { return; } let clip = held(pen, r); let many = pics.len(); let at = self.leaf.at.x; let fills: Vec<bool> = pics.iter().map(|q| self.is_long(pen, *q) || self.own_dots(*q).is_none() && { let k = h * (pen.ratio)(*q).max(0.05) / w; k >= FILLS[0] && k <= FILLS[1] }).collect();
        if fills.contains(&false) { match s { Some(o) => self.weave(pen, o, r, all, 1.0, 0.0), None => { let l = self.tone().lift; pen.flat(r, l, 0.0, 0, 0.0, None); } } }
        let seen = [x, y.max(roof), w, h - (roof - y).max(0.0)]; if many > 1 { self.hot(pen, seen, Act::Pane(Pane::Looks)); }
        for (m, q) in pics.iter().enumerate() {
            let dx = ((m as f32 - at) * w).round(); if dx.abs() >= w { continue; } let front = m == self.leaf_now(); let q0 = [x + dx, y, w, h]; let long = self.is_long(pen, *q);
            let q0 = if long && !opens { self.read_down(pen, *q, q0, front); q0 } else if long { let z = w / (pen.ratio)(*q).max(0.01); pen.art([q0[0], y, w, z], *q, None, 0.0, Fix::default(), None, None); q0 } else if fills[m] { pen.flat(q0, self.tone().lift, 0.0, 0, 0.0, None); pen.art(q0, *q, None, 0.0, Fix::default(), None, None); q0 } else { let e = if s.is_some() { 12.0 } else { 0.0 }; let q0 = self.lies_whole(pen, *q, [x + dx + e, y + e, w - e * 2.0, h - e * 2.0]); self.hang_up(pen, s, q0, *q, 0.0); q0 };
            let lost = self.never_came(*q); if opens && !lost && let Pic::Photo(n) = *q { self.hot(pen, [seen[0].max(x + dx), seen[1], w, seen[3]], Act::Peek(n)); } if dx.abs() >= 1.0 { continue; }
            if lost || long && opens { let ink = s.map_or(self.tone().soft, |o| self.cloth(o).tone.soft); self.says_of(pen, *q, q0, ink, false); } else { self.reel_sign(pen, *q, q0, true); }
        }
        if many > 1 { self.leaf_dots(pen, many, [x + w / 2.0, y + h - 20.0], !opens); if !opens { let n = self.leaf_now(); for (path, dx, to) in [(icons::PREV, 28.0, n.wrapping_sub(1)), (icons::NEXT, w - 28.0, n + 1)] { if to < many { self.disc(pen, [x + dx, y + h / 2.0], path, Act::Leaf(to)); } } } }
        pen.clip = clip;
    }
    /// How many there are, and which one this is.
    pub(super) fn leaf_dots(&mut self, pen: &mut Pen, many: usize, [x, y]: [f32; 2], small: bool) {
        let step = 13.0; let w = (many - 1) as f32 * step; let r = [x - w / 2.0 - 11.0, y - 10.0, w + 22.0, 20.0]; pen.flat(r, [0.0, 0.0, 0.0, 0.42], 10.0, 0, 0.0, None); let at = self.leaf.at.x;
        for m in 0..many { let near = (1.0 - (m as f32 - at).abs()).clamp(0.0, 1.0); let d = 5.5 + 2.0 * near; let c = [x - w / 2.0 + m as f32 * step, y]; pen.flat([c[0] - d / 2.0, c[1] - d / 2.0, d, d], [1.0, 1.0, 1.0, 0.45 + 0.55 * near], d / 2.0, 0, 0.0, None); self.hot(pen, [c[0] - step / 2.0, y - if small { 10.0 } else { 14.0 }, step, if small { 20.0 } else { 28.0 }], Act::Leaf(m)); }
    }
    /// One photo with all of the window; when it is one of several in the open post, the others are where they are on its stage.
    /// A photo by itself. One can have it: beside the cross.
    pub(super) fn peek(&mut self, pen: &mut Pen, n: u32, all: [f32; 4]) {
        let room = [0.0, self.safe[0], all[2], all[3] - self.safe[0] - self.safe[1] * 0.6]; let k = self.open_post().and_then(|id| self.house.posts.iter().position(|p| p.id == id)); let pics = k.map_or(vec![], |k| self.things_in(k)); let of = pics.len() > 1 && pics.contains(&Pic::Photo(n));
        pen.flat(all, [0.0, 0.0, 0.0, 0.8], 0.0, 0, 0.0, None); /* (nothing of what it came from beside it) */ if of { self.hot(pen, all, Act::Pane(Pane::Looks)); self.hot(pen, all, Act::Shut); } let pics = if of { pics } else { vec![Pic::Photo(n)] }; let e = if self.wide() { 24.0 } else { 0.0 };
        for (m, q) in pics.iter().enumerate() { let dx = if of { ((m as f32 - self.leaf.at.x) * all[2]).round() } else { 0.0 }; if dx.abs() >= all[2] { continue; } if self.is_long(pen, *q) { let w = all[2].min(760.0); self.read_down(pen, *q, [dx + (all[2] - w) / 2.0, 0.0, w, all[3]], !of || m == self.leaf_now()); self.hot(pen, all, Act::Shut); continue; } let r = self.lies_whole(pen, *q, [dx + e, room[1] + e, all[2] - e * 2.0, room[3] - e * 2.0]); pen.art(r, *q, None, if e > 0.0 { 12.0 } else { 0.0 }, Fix::default(), None, None); if dx.abs() < 1.0 { self.reel_sign(pen, *q, r, true); } }
        if of { self.leaf_dots(pen, pics.len(), [all[2] / 2.0, all[3] - self.safe[1].max(14.0) - 10.0], false); } self.knob(pen, [all[2] - 34.0, 34.0 + self.safe[0]], icons::CLOSE, 24.0, WHITE, Act::Shut); if self.may_keep(n) { self.knob(pen, [all[2] - 80.0, 34.0 + self.safe[0]], icons::FETCH, 22.0, WHITE, Act::Take(n)); }
    }

    // ---- what was said under it
    /// Can they be told something alone?
    fn can_tell(&self, i: usize) -> bool { i != 0 && self.house.rooms[i].bond == Bond::Friend }
    /// Whoever made the post this is under, when they can.
    pub(super) fn tellable(&self, to: To) -> Option<usize> { if !matches!(to, To::Under(_)) { return None; } self.host(to).filter(|i| self.can_tell(*i)) }
    /// Under a post where one may only read.
    pub(super) fn under_shut(&self, to: To) -> bool { self.house.under(to).is_some_and(|k| self.board_shut(k).is_some()) }
    /// All of a post that scrolls, and what stands under it: whatever `first` draws (`u.stage` high), its words, who liked it, what was said, and where one says something. Gives back which one was pressed for more, and where it lies.
    fn said_under(&mut self, pen: &mut Pen, [k, _]: [usize; 2], to: To, s: Option<&Suit>, u: Under, first: impl FnOnce(&mut App, &mut Pen, f32)) -> Option<(usize, [f32; 4])> {
        let [x, y, w, h] = u.at; let foot = y + h; let shut = self.board_shut(k); let (l, inner) = (x + 14.0, w - 28.0); let small = u.pane == Pane::Over;
        // what lies at the foot of it, and how much of the place that leaves
        let strip = [x, foot, w]; let low = match &shut { Some(t) => self.rehearse(pen, |a, pen| a.silent_strip(pen, s, t, strip)), None => { let top = foot - self.composer_tall(pen, to, s, "note", [x, w]); if self.shelf.open { self.rehearse(pen, |a, pen| a.shelf_of(pen, Some(to), "note", s, [x, w], top, y)) } else if self.picking() && !App::picks_apart(w) { self.rehearse(pen, |a, pen| a.picks_in(pen, to, [x, w], top, y)) } else { top } } };
        let tall: Vec<f32> = (0..self.house.talk(to).len()).map(|m| self.row(pen, to, s, m, [l, inner], FAR, small).0).collect();
        let all = u.stage + self.below(pen, k, to, s, &u, &tall, [l, FAR, inner], false).0; let end = y + all + 18.0 - low; let from = all - tall.iter().sum::<f32>(); self.read_on(u.pane, to, from, &tall); self.rises(u.pane, to, k, [y, low, all, end.max(0.0)], &tall); self.read_to_new(u.pane, to, [from, end.max(0.0), low - y], &tall); if self.low { self.rolls.insert(u.pane, [end.max(0.0); 2]); } let at = y - self.roll(u.pane, end);
        first(self, pen, at); let menu = self.below(pen, k, to, s, &u, &tall, [l, at + u.stage, inner], true).1;
        match &shut { Some(t) => { self.silent_strip(pen, s, t, strip); } None => { let top = self.composer(pen, to, s, "note", [x, w], foot); if !App::picks_apart(w) { self.picks_in(pen, to, [x, w], top, y); } self.shelf_of(pen, Some(to), "note", s, [x, w], top, y); } } self.read_so(u.pane, to, [from, low - y], &tall); self.says_new(pen, u.pane, [x + w / 2.0, low]); if self.house.posts[k].said > 0 && self.house.posts[k].notes.is_empty() { let id = self.house.posts[k].id.clone(); self.net_glance(&id); } menu
    }
    /// A keyboard takes the lower half of a phone, and with it what one is about to answer. Whoever writes has the last words above it, as in a talk; whoever answers somebody has that one; whoever read on to somewhere in the middle has what they were at. When it goes, everything is where it was: unless something was said, or a hand moved it.
    fn rises(&mut self, pane: Pane, to: To, k: usize, [y, low, all, end]: [f32; 4], tall: &[f32]) {
        let now = self.rolls.get(&pane).map_or(0.0, |r| r[0]); let up = (self.typing && self.live == "note" || self.shelf.open) && (!self.wide() || self.keys > self.foot); let time = self.time; let p = &self.house.posts[k]; let any = p.said > 0 || !p.notes.is_empty(); let re = self.re.get(&to).filter(|id| self.house.talk(to).iter().any(|m| m.id == **id)).cloned();
        // (how far down the first of them begins, and one of them ends)
        let from = all - tall.iter().sum::<f32>(); let ends = |m: usize| from + tall[..=m].iter().sum::<f32>(); let r = &mut self.raised;
        if !r.on { if !up || !any { (r.low, r.end) = (low, end); return; } let read = now > 0.0 && now < r.end - 1.0 && !tall.is_empty() && ends(0) <= now + r.low - y; *r = Raised { on: true, up, was: now, low: if r.low > 0.0 { r.low } else { low }, what: if read { Above::Lowest } else { Above::Last }, gap: if read { 0.0 } else { (now - r.end).min(0.0) }, since: time, sticks: std::mem::take(&mut self.low), end: r.end }; }
        // something was said: that is what one looks at now
        if self.low { r.what = Above::Hand; }
        let to_one = |id: &str| self.house.talk(to).iter().position(|m| m.id == id).filter(|m| *m < tall.len()).map(|m| (y + ends(m) + 8.0 - low).min(ends(m) - tall[m]));
        let goes = |what: &Above, was: f32, r: &Raised| match what { Above::Hand => now, Above::Last => end, Above::Back => was, Above::Lowest => was + (r.low - low).max(0.0), Above::One(id) => to_one(id).map_or(now, |v| v.max(was)) };
        // it is about something else now: from where one is, there
        let next = match (&r.what, re) { (Above::Hand, None) => None, (w, Some(id)) if *w != Above::One(id.clone()) => Some(Above::One(id)), (Above::One(_), None) => Some(Above::Lowest), (Above::Last, _) if !up && !r.sticks && r.was < r.end - 1.0 => Some(Above::Back), (Above::Back, _) if up => Some(Above::Last), _ => None };
        if let Some(w) = next { let gap = now - goes(&w, r.was, r); (r.what, r.gap, r.since) = (w, gap, time); } else if r.up != up { r.since = time; r.gap = 0.0; } r.up = up;
        let t = ((time - r.since) / RISES).clamp(0.0, 1.0); let at = goes(&r.what, r.was, r) + r.gap * (1.0 - t).powi(3); let hand = r.what == Above::Hand; /* (whom one answers may still stand over the field when the keyboard is gone: then it is not all as it was yet) */ let same = !matches!(r.what, Above::One(_) | Above::Lowest) || (at - r.was).abs() < 1.0; if !up && self.keys <= self.foot && t >= 1.0 && same { r.on = false; (r.low, r.end) = (low, end); if !hand { self.low = r.sticks; } }
        if !hand { self.rolls.insert(pane, [at.clamp(0.0, end), end]); }
    }
    /// Is it still on its way there?
    pub(super) fn rising(&self) -> bool { self.raised.on && self.time - self.raised.since < RISES + 0.05 }
    /// What comes after the stage, from `y` down. `draw`: false to learn only how high it is.
    #[allow(clippy::too_many_arguments)]
    fn below(&mut self, pen: &mut Pen, k: usize, to: To, s: Option<&Suit>, u: &Under, tall: &[f32], [l, from, inner]: [f32; 3], draw: bool) -> (f32, Option<(usize, [f32; 4])>) {
        let c = self.tone(); let cl = s.map(|s| self.cloth(s)); let mut y = from; let mid = l + inner / 2.0; let small = u.pane == Pane::Over; let p = self.house.posts[k].clone(); let why = self.waiting_why(pen, About::Post(k), None, inner - 32.0);
        // an address in it brings what is there; with nothing else written, that is all there is. (Where there is a sheet it has the frame beside this)
        let lead = self.lead_of(&p.text); let mut p = p; if lead.is_some() && let Some(url) = leads::link(&p.text).map(String::from) { p.text = leads::without(&p.text, &url).to_string(); p.raw = leads::without(&p.raw, &url).to_string(); } let lead = lead.filter(|_| !(small && p.photos.is_empty())); let text = u.words && !p.text.is_empty();
        if text || why > 0.0 {
            let font = cl.and_then(|c| c.face); let alone = p.photos.is_empty(); let emoji = super::feed::emoji_alone(&p.text, inner - 32.0).filter(|_| alone); let look = Look { size: if let Some(z) = emoji { z } else if alone && p.text.chars().count() < 130 { 24.0 } else if small { 16.0 } else { 17.0 }, lead: 1.42, max: inner - 32.0, ..Look::default() }; let face = if alone { font } else { None }; let flow = if text { self.flow(pen, &p.raw, face, look, false) } else { None }; let th = if let Some(f) = &flow { f.0.size[1] } else if !text { 0.0 } else { pen.kit.ty.measure(&p.text, face, look).1 }; let tw = if emoji.is_none() { 0.0 } else { flow.as_ref().map_or_else(|| pen.kit.ty.measure(&p.text, face, look).0, |f| f.0.size[0]) }; let left = if emoji.is_some() { ((inner - tw) / 2.0).round() } else { 16.0 }; let r = [l, y + 12.0, inner, th + why + 28.0];
            if draw { if let Some(s) = s { self.panel(pen, s, r); } self.waiting_why(pen, About::Post(k), Some([l + 16.0, y + 25.0]), inner - 32.0); if let Some(f) = &flow { let a = cl.map_or(solid(c.ink), |c| c.accent); self.set_words(pen, f, face, [l + left, y + 25.0 + why], c.ink, a, Some(([r[0] + 6.0, r[1] + 4.0, r[2] - 12.0, r[3] - 6.0], 10.0)), &p.id); self.veiled(pen, &f.0, &p.id, r, About::Post(k)); } else if text { pen.text(l + left, y + 25.0 + why, &p.text, face, look, c.ink, 1.0); } } y += r[3] + 12.0;
        }
        if let Some((what, _)) = lead { if text { y += 8.0; } let b = self.lead_box(pen, &what, inner, s, Spot::Post(k)); if draw { self.lead_card(pen, &what, [(mid - b[0] / 2.0).round(), y, b[0], b[1]], s, Spot::Post(k)); } y += b[1] + 12.0; }
        if u.hearts { y += 12.0; if draw && !self.waiting_row(pen, About::Post(k), [l + 4.0, y, inner - 8.0]) { self.hearts_row(pen, k, s, [l, y, inner]); } y += 50.0; } else { y += 6.0; }
        // what was said is a conversation, and looks like one
        if p.notes.is_empty() { if draw { let t = self.tr(if p.said > 0 { if self.net.stuck() { "ยังต่อไม่ติด กำลังลองใหม่" } else { "รอข้อความแป๊บนึง..." } } else if self.board_shut(k).is_some() { "ยังไม่มีใครพูดอะไร" } else { "ยังไม่มีใครพูดอะไร พูดก่อนเลย" }); pen.text(mid, y + 16.0, t, None, Look { size: 14.0, side: Side::Centre, max: inner, ..Look::default() }, c.soft, 1.0); } return (y + 48.0 - from, None); }
        if self.net_before(to) { if draw { let t = self.tr("ดูที่พูดก่อนหน้านี้"); let bw = self.long(pen, t, 13.5, true) + 34.0; self.button(pen, [mid - bw / 2.0, y + 10.0, bw, 32.0], t, false, true, Act::Before(to)); } y += 50.0; }
        let mut menu = None; for (m, h) in tall.iter().enumerate() {
            y += h; if !draw || y < pen.clip[1] || y - h > pen.clip[3] { continue; } let Some(r) = self.row(pen, to, s, m, [l, inner], y, small).1 else { continue }; self.rows.push((to, m, [l - 14.0, y - h, inner + 28.0, *h])); if self.menu.as_ref().is_some_and(|o| o.0 == to && self.house.talk(to)[m].id == o.1) { menu = Some((m, r)); }
        } (y - from, menu)
    }
    /// What lies over all of it for a moment: what can be done with one of them, whom one can call, the emoji.
    fn over_under(&mut self, pen: &mut Pen, to: To, menu: Option<(usize, [f32; 4])>, [x, y, w, _]: [f32; 4]) {
        let foot = self.hits.iter().rev().find(|h| h.act == Act::Type("note")).map_or(self.floor(), |h| h.c[1] - h.half[1] - 11.0); if let Some((m, r)) = menu { self.strip_of(pen, to, m, r, [x, y, w, foot - y]); }
        self.names_over(pen, "note", [x, w], foot, y); if App::picks_apart(w) { self.picks_in(pen, to, [x, w], foot, y); }
    }
    /// Your heart, on a plate of what they are made of, and after it whoever liked it, each as their own sticker.
    fn hearts_row(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3]) {
        let c = self.tone(); let p = &self.house.posts[k]; let (likes, liked, hearts) = (p.likes, p.liked, p.hearts.clone()); let nw = if likes > 0 { let n = likes.to_string(); self.long(pen, &n, 14.0, true) + 4.0 } else { 0.0 }; let r = [x, y + 2.0, 46.0 + nw, 42.0]; match s { Some(s) => self.tab(pen, s, r), None => pen.flat(r, c.lift, 21.0, 0, 0.0, None) } let at = self.your_heart(pen, k, s, [x + 4.0, y + 23.0]) + 14.0;
        let me = self.house.rooms[0].id.clone(); let mut who: Vec<usize> = hearts.iter().filter(|h| **h != me).filter_map(|h| self.house.find(h)).collect(); if liked { who.insert(0, 0); } let z = 38.0;
        for (n, i) in who.into_iter().take(((x + w - 18.0 - at) / (z * 0.8)).max(0.0) as usize).enumerate() { let c = [at + z / 2.0 + n as f32 * z * 0.8, y + 23.0]; match self.dressy(i) { Some(own) => self.stamp(pen, &own, c, z, [-0.09, 0.06, -0.04, 0.1][n % 4]), None => self.portrait(pen, i, [c[0] - 15.0, c[1] - 15.0], 30.0, None) } self.someone(pen, i, [c[0] - z / 2.0, c[1] - z / 2.0, z * 0.8, z]); }
    }
    /// What is being said under a post goes the way of everything that is said: unless it is for them alone, or whoever says it is nobody here yet. True: it goes on.
    pub(super) fn may_say_under(&mut self, to: To, text: &str) -> bool {
        let (Some(k), Some(i)) = (self.house.under(to), self.host(to)) else { return false }; if text.is_empty() && !self.laid.contains_key(&to) { return false; }
        if self.alone && self.can_tell(i) { self.tell_them(to, k, i, text); return false; } if self.visitor(i) { self.mine.wrote = text.into(); self.drafts.insert(to, text.into()); let id = self.house.posts[k].id.clone(); self.ask_join(id, account::Wish::Note); return false; } if self.board_shut(k).is_some() { self.drafts.insert(to, text.into()); return false; } true
    }
    /// It goes to them alone: into the conversation you have with them, with the post it is about.
    fn tell_them(&mut self, to: To, k: usize, i: usize, text: &str) {
        let p = self.house.posts[k].clone(); let photos = self.laid.remove(&to).unwrap_or_default(); let text = self.in_hand(to, text); self.utter(To::One(i), text, None, Some(Card { kind: "post".into(), id: p.id, photo: p.photos.first().cloned(), text: p.text })); for q in photos { self.utter(To::One(i), String::new(), Some(q), None); }
        self.drafts.remove(&to); self.re.remove(&to); let t = format!("{} {}", self.tr("ส่งในแชทแล้ว ถึง"), self.name(i)); self.notice = Some((t, self.time)); self.asks.extend([Ask::Blur, Ask::Tick]);
    }
}
/// Where a post and what is said under it lie: what scrolls, all of its place, how high what comes first is, and whether who liked it and its words come after that.
struct Under { pane: Pane, at: [f32; 4], stage: f32, hearts: bool, words: bool }
/// How high the head of such a window is, under the clock.
pub(super) const HEAD: f32 = 54.0;
