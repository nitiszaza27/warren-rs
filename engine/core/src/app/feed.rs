//! Home: what everybody did. Stories along the top, then one post after another, each in a frame cut from what its maker's page
//! is made of. Inside the frame everything is theirs: the photo, their sticker, their name in their letters. Outside it everything
//! is the app: calm ground, one kind of type, the heart always in the same place. What is theirs is cut square, what is the
//! app's is round.
use super::account::About;
use super::{bar::solid, hang::{Shown, Sign, COLUMN, LARGE}, *};

/// One thing in the feed: a post, or a page dressed anew. Photos put up one after another without a word are one thing.
#[derive(Clone, Debug, PartialEq)]
struct Stop { who: usize, posts: Vec<usize>, page: bool, when: i64 }
#[derive(Clone, Debug, PartialEq)]
enum Bit { Write, Stop(Stop), /// whom else there is, while your own people have not done much
    More, /// your own page, while there is nothing else yet
    Yours }
/// Emoji and nothing else are a picture, and as large as one: how large, for how many there are and how wide they may stand. None: there are words, or
/// so many emoji that they are read like some.
pub(super) fn emoji_alone(text: &str, room: f32) -> Option<f32> { let n = crate::text::only_emoji(text)?; let (size, row) = match n { 1 => (104.0f32, n), 2 => (92.0, n), 3 => (84.0, n), 4..=6 => (60.0, n), 7..=12 => (44.0, 4), _ => return None }; Some(size.min(room / row as f32 / 1.32).floor()) }
/// Words as large as a photo. `cut`: there are more of them than fitted; `mid`: they stand in the middle of what they lie on.
pub(super) struct Big { pub mid: bool, pub t: String, pub flow: Option<(std::sync::Arc<crate::words::Flow>, Look)>, pub face: Option<&'static str>, pub look: Look, /// from the edge of what they lie on: beside them, and over them
    pub pad: f32, pub top: f32, pub cut: bool, pub size: [f32; 2] }
const DAY: i64 = 86_400_000;
/// How far apart two things can be and still be told as one.
const NEAR: i64 = 20 * 3_600_000;
/// How many pages of others go beside each other.
fn across(w: f32) -> f32 { (w / 230.0).floor().clamp(2.0, 3.0) }

impl App {
    /// Do they belong in your feed?
    pub(super) fn mine(&self, id: &str) -> bool { self.house.find(id).is_some_and(|i| i == 0 || self.house.rooms[i].bond == Bond::Friend) }
    /// Does it come by in yours? What hangs on the board of a crew does for whoever is in it, whoever put it up.
    pub(super) fn feeds(&self, p: &Post) -> bool { !p.hidden && !self.rests_id(&p.by) && if p.crew.is_empty() { self.mine(&p.by) } else { self.in_crew(&p.crew) } }
    fn stream(&self) -> Vec<Bit> {
        let now = self.now(); let mut v: Vec<(i64, usize, Option<usize>)> = self.house.posts.iter().enumerate().filter(|(_, p)| self.feeds(p)).filter_map(|(k, p)| Some((p.when, self.house.find(&p.by)?, Some(k)))).collect();
        v.extend(self.house.rooms.iter().enumerate().skip(1).filter(|(i, r)| r.bond == Bond::Friend && r.fresh > 0 && !self.rests(*i) && now - r.fresh < 7 * DAY && self.worn(*i).is_some()).map(|(i, r)| (r.fresh, i, None)));
        v.sort_by_key(|b| -b.0); let mut stops: Vec<Stop> = vec![];
        let lost = |k: usize| self.unsent(About::Post(k)).is_some_and(|t| !t.is_empty()); // it has something to say about itself
        for (when, who, post) in v {
            // whatever has words, or was talked about, stands alone; only photos nobody said anything to go in with the ones before. And what
            // somebody hung themselves, and saw hanging before they sent it (write.rs), hangs like that: nothing joins it, and it joins nothing
            let mute = post.is_none_or(|k| { let p = &self.house.posts[k]; p.hang.is_empty() && p.crew.is_empty() && p.text.is_empty() && p.notes.is_empty() && p.said == 0 && !p.photos.is_empty() && !lost(k) });
            let k = stops.iter().rposition(|s| s.who == who && s.when - when < NEAR && mute && s.posts.len() < 4 && s.posts.first().is_none_or(|f| !lost(*f) && (post.is_none() || self.house.posts[*f].hang.is_empty()) && (post.is_none() || !self.house.posts[*f].photos.is_empty()))).unwrap_or_else(|| { stops.push(Stop { who, posts: vec![], page: false, when }); stops.len() - 1 });
            match post { Some(p) => stops[k].posts.push(p), None => stops[k].page = true }
        }
        let mut v: Vec<Bit> = std::iter::once(Bit::Write).chain(stops.into_iter().map(Bit::Stop)).collect(); if (v.len() < 6 || self.friendless()) && self.strangers_and_friends(0) != [0] { v.insert(v.len().min(3), Bit::More); } if !v.iter().any(|b| matches!(b, Bit::Stop(_))) { v.push(Bit::Yours); } v
    }
    #[cfg(test)] pub(super) fn feed_has_more(&self) -> bool { self.stream().contains(&Bit::More) }
    #[cfg(test)] pub(super) fn feed_posts(&self) -> Vec<usize> { self.stream().into_iter().flat_map(|b| if let Bit::Stop(s) = b { s.posts } else { vec![] }).collect() }
    #[cfg(test)] pub(super) fn feed_stops(&self) -> Vec<(usize, usize, bool, i64)> { self.stream().into_iter().filter_map(|b| if let Bit::Stop(s) = b { Some((s.who, s.posts.len(), s.page, s.when)) } else { None }).collect() }
    /// The stories of one person that are still there, the oldest first: of those that are for friends, and not for a crew alone.
    pub(super) fn stories_of(&self, i: usize) -> Vec<usize> { let (id, now) = (&self.house.rooms[i].id, self.now()); let mut v: Vec<usize> = self.house.stories.iter().enumerate().filter(|(_, s)| s.by == *id && !s.apart && now - s.when < DAY).map(|s| s.0).collect(); v.sort_by_key(|k| self.house.stories[*k].when); v }
    /// Everybody with a story: you, then what you have not seen, the newest first.
    pub(super) fn ring(&self) -> Vec<usize> {
        let mut v: Vec<(usize, (u8, i64))> = (0..self.house.rooms.len()).filter(|i| *i == 0 || self.house.rooms[*i].bond == Bond::Friend && !self.rests(*i)).filter_map(|i| { let s = self.stories_of(i); let last = self.house.stories[*s.last()?].when; let seen = s.iter().all(|k| self.house.stories[*k].seen); Some((i, (if i == 0 { 0 } else if seen { 2 } else { 1 }, -last))) }).collect();
        v.sort_by_key(|k| k.1); v.into_iter().map(|k| k.0).collect()
    }
    /// The width there is for the app's own places, and where it starts.
    pub(super) fn measure(&self) -> (f32, f32) { let side = if self.w >= 1100.0 { 32.0 } else if self.wide() { 22.0 } else { 12.0 }; let w = (self.w - side * 2.0).min(1680.0); (((self.w - w) / 2.0).round(), w) }

    pub(super) fn feed(&mut self, pen: &mut Pen) {
        let (w, h, top, c, wide) = (self.w, self.h, self.top, self.tone(), self.wide()); self.hot(pen, [0.0, top, w, h], Act::Pane(Pane::Feed));
        let slid = self.rolled(Pane::Feed); let (x, full) = self.measure(); let rail = if w >= 1180.0 && !(self.net.on() && self.friendless()) { 284.0 } else { 0.0 }; let side = if rail > 0.0 { rail + 40.0 } else { 0.0 };
        // a line of people is read down the middle, and whoever is here stands right beside it: the rest of a wide window is left alone
        let room = (full - side).min(COLUMN); let x = (x + (full - side - room) / 2.0).round(); let full = room + side;
        let mut y = (top + if wide { 22.0 } else { 12.0 } - slid).round();
        if rail == 0.0 && !self.net.on() { y += self.sample_note(pen, [x, y, room], false) + 16.0; }
        if self.has_tray() { y += self.tray(pen, [x, y, room]) + if wide { 20.0 } else { 14.0 }; }
        let bits = self.stream(); let some = bits.iter().any(|b| matches!(b, Bit::Stop(_))); let more = bits.contains(&Bit::More); let shown = if more { self.met(room) } else { vec![] };
        for b in &bits { pen.kit.ty.far = y >= pen.clip[3]; y += match b { Bit::Write => self.write(pen, [x, y, room]), Bit::Stop(s) => self.stop(pen, s, [x, y, room]), Bit::More => self.more(pen, [x, y, room]), Bit::Yours => { let s = Stop { who: 0, posts: vec![], page: true, when: 0 }; self.stop(pen, &s, [x, y, room]) } } + match b { Bit::Write => if wide { 30.0 } else { 18.0 }, _ => if wide { 48.0 } else { 30.0 } }; }
        pen.kit.ty.far = false; let mut end = y;
        // there is always somewhere to go on to
        if more || !some { end += 20.0; } else { let t = self.tr("ดูครบแล้ว"); pen.text(x + room / 2.0, end + 18.0, t, None, Look { size: 14.0, side: Side::Centre, max: room, ..Look::default() }, c.soft, 1.0); let t = self.tr("ปัดดูห้องคนอื่น"); let bw = self.long(pen, t, 14.5, true) + 40.0; self.button(pen, [x + (room - bw) / 2.0, end + 48.0, bw, 40.0], t, true, true, Act::Tab(Place::Swipe)); end += 120.0; }
        if rail > 0.0 { // it moves only as far as it is longer than the window, and then stays
            let long = self.rolls.get(&Pane::Rail).map_or(0.0, |r| r[1]); let up = slid.min((long - h).max(0.0)); let from = top + 22.0 - up; let ry = self.rail(pen, [x + full - rail, from, rail], &shown); self.rolls.insert(Pane::Rail, [0.0, ry - from + 34.0]); }
        self.roll(Pane::Feed, end + slid - top - h);
    }

    // ---- stories
    fn has_tray(&self) -> bool { !self.ring().is_empty() || !self.tale_crews().is_empty() }
    fn tray(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let wide = self.wide(); let (sw, sh, gap) = if wide { (120.0, 184.0, 16.0) } else { (112.0, 170.0, 10.0) }; let ring = self.ring(); let mine = ring.first() == Some(&0); let y = y + 8.0; let crews = self.tale_crews();
        let slid = self.roll(Pane::Tray, (ring.len() + crews.len() + usize::from(!mine)) as f32 * (sw + gap) - gap - w); self.hot(pen, [x, y - 8.0, w, sh + 16.0], Act::Pane(Pane::Tray)); let edge = if wide { 10.0 } else { x }; let clip = pen.clip; pen.clip = [x - edge, clip[1], x + w + edge, clip[3]]; let mut at = x - slid;
        // the first place is yours, and always one to put something
        if !mine {
            let r = [at, y, sw, sh]; pen.flat(r, c.lift, 18.0, 0, 0.0, None); self.glow(pen, r, 18.0); let f = if wide { 60.0 } else { 50.0 }; let m = at + sw / 2.0; self.worn_face(pen, 0, [m - f / 2.0, y + sh * 0.2], f, Some(c.lift)); self.plus(pen, [m + f * 0.36, y + sh * 0.2 + f * 0.86], c.lift);
            let t = self.tr("เพิ่มสตอรี่"); let look = Look { size: 13.0, bold: true, side: Side::Centre, max: sw - 14.0, ..Look::default() }; pen.text(m, y + sh * 0.68, t, None, look, c.ink, 1.0); self.hot(pen, r, Act::NewStory); at += sw + gap;
        }
        // then the crews with something new, each as one, and everybody by themselves
        let n = usize::from(mine); for (crew, i) in ring[..n].iter().map(|i| (None, *i)).chain(crews.iter().filter_map(|c| Some((Some(*c), self.crew_room(*c)?)))).chain(ring[n..].iter().map(|i| (None, *i))).collect::<Vec<_>>() {
            if at > x + w + 20.0 { break; }
            if at + sw > x - 20.0 && let Some(c) = crew { let v = self.tales(c); if let Some(k) = v.iter().copied().find(|k| !self.house.stories[*k].seen).or(v.last().copied()) { let (r, name, new) = ([at, y, sw, sh], self.crew_name(c), self.tale_count(c)[1]); self.piece(pen, i, r, &name, true, |a, pen, r, round| a.story_face(pen, k, r, round, 0.44)); self.count(pen, [at + sw - 18.0, y + 18.0], new as u32, self.tone().paper); self.hot(pen, r, Act::Crew(crews::Do::Tale(c, usize::MAX))); } }
            else if at + sw > x - 20.0 {
                let s = self.stories_of(i); let new = i == 0 || s.iter().any(|k| !self.house.stories[*k].seen); let Some(k) = s.iter().copied().find(|k| !self.house.stories[*k].seen).or(s.last().copied()) else { continue };
                let r = [at, y, sw, sh]; let name = if i == 0 { self.tr(match s.iter().filter_map(|k| self.unsent(About::Story(*k))).max_by_key(|t| t.len()) { None => "ของคุณ", Some("") => "กำลังส่ง", Some(_) => "ยังไม่ได้ส่ง" }).to_string() } else { self.name(i) }; self.piece(pen, i, r, &name, new, |a, pen, r, round| a.story_face(pen, k, r, round, 0.44)); self.hot(pen, r, Act::Story(i));
                if i == 0 { let d = [at + sw - 20.0, y + 20.0]; self.plus(pen, d, c.paper); self.hot(pen, [d[0] - 20.0, d[1] - 20.0, 40.0, 40.0], Act::NewStory); }
            }
            at += sw + gap;
        }
        pen.clip = clip; sh + 16.0
    }
    pub(super) fn plus(&self, pen: &mut Pen, d: [f32; 2], on: [f32; 4]) { let c = self.tone(); pen.flat([d[0] - 14.0, d[1] - 14.0, 28.0, 28.0], on, 14.0, 0, 0.0, None); pen.flat([d[0] - 12.0, d[1] - 12.0, 24.0, 24.0], solid(c.ink), 12.0, 0, 0.0, None); pen.icon(d, icons::ADD, 16.0, [c.paper[0], c.paper[1], c.paper[2]], 1.0); }
    /// A story that is words and nothing else, small: they are what there is to see, as large as there is room for, in the letters of whoever wrote them. (All others: tale_lay.rs.)
    #[allow(clippy::too_many_arguments)]
    pub(super) fn story_look(&mut self, pen: &mut Pen, own: Option<&suit::Suit>, ground: Pic, photo: bool, [text, raw]: [&str; 2], [x, y, w, h]: [f32; 4], round: f32, k: f32) {
        pen.flat([x, y, w, h], [0.1, 0.1, 0.11, 1.0], round, 0, 0.0, None); let dim = if photo || text.is_empty() { 1.0 } else { 0.72 }; pen.art([x, y, w, h], ground, None, round, Fix { bri: dim, ..Fix::default() }, None, None); if text.is_empty() { return; }
        let cl = own.map(|o| self.cloth(o)); let face = cl.and_then(|c| c.face); let pad = if photo { cl.map_or([14.0, 8.0], |c| [c.pad[0] + 2.0, c.pad[1] + 1.0]) } else { [0.0; 2] };
        let look = Look { size: if photo { 19.0 } else { 29.0 } * k.max(0.5), bold: face.is_none(), lead: 1.36, max: (w - 44.0 * k - pad[0] * 2.0).max(40.0), side: Side::Centre, ..Look::default() };
        // (written some way, it is so here too: unless it is small, and there is more of it than there is room for)
        let lines = ((h - 64.0) / (look.size * look.lead)).clamp(2.0, if h < 260.0 { 5.0 } else { 14.0 }) as usize; let flow = self.flow(pen, raw, face, Look { bold: false, ..look }, false).filter(|f| k >= 0.8 || f.0.size[1] <= (h - 24.0).max(lines as f32 * look.size * look.lead)); let t = if k < 0.8 { pen.kit.ty.cut(text, face, look, lines).unwrap_or(text.into()) } else { text.to_string() }; let (tw, th) = flow.as_ref().map_or_else(|| pen.kit.ty.measure(&t, face, look), |f| (f.0.size[0], f.0.size[1])); let ty = if photo { y + h * 0.86 - th } else { y + (h - th) / 2.0 };
        // on a photo it is said the way they say things
        let b = [(x + (w - tw) / 2.0 - pad[0]).round(), (ty - pad[1]).round(), tw.ceil() + pad[0] * 2.0, th + pad[1] * 2.0]; let ink = match own { Some(o) if photo => { self.bubble(pen, o, b, false, true, true); self.cloth(o).theirs } _ if photo => { pen.flat(b, [0.0, 0.0, 0.0, 0.55], 12.0, 0, 0.0, None); WHITE } _ if flow.is_some() => { /* (in place of the shadow plain words have there: these may be of any colour) */ pen.soft([b[0] + 6.0, b[1] + 6.0, (b[2] - 12.0).max(8.0), (b[3] - 12.0).max(8.0)], 0.42, 14.0, 22.0 * k.max(0.4)); WHITE } _ => { pen.text(x + w / 2.0, ty + 1.5, &t, face, look, [0.0; 3], 0.5); WHITE } };
        if let Some(f) = &flow { let round = if photo { cl.map_or(12.0, |c| c.round.min(12.0)) } else { 10.0 }; let plate = if photo { b } else { [b[0] - 14.0, b[1] - 8.0, b[2] + 28.0, b[3] + 16.0] }; let accent = cl.map_or(solid(ink), |c| c.accent); return self.set_words(pen, f, face, [b[0] + pad[0], ty], ink, accent, Some((plate, round)), ""); }
        pen.text(x + w / 2.0, ty, &t, face, look, ink, 1.0);
    }

    // ---- what is in a column. Each draws itself at (x, y), so wide, and says how high it is
    /// Where you say something: your face, and room beside it. It is the app's, so nobody's cloth is near it.
    fn write(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone();
        // nobody has a story to show: beside it, where a story starts
        if !self.has_tray() { let half = ((w - 10.0) / 2.0).floor().min(230.0); for (n, (path, t, act)) in [(icons::IMAGE, "โพสต์ใหม่", Act::NewPost), (icons::ADD, "เพิ่มสตอรี่", Act::NewStory)].into_iter().enumerate() { let r = [x + n as f32 * (half + 10.0), y, half, 56.0]; pen.flat(r, c.lift, 28.0, 0, 0.0, None); self.glow(pen, r, 28.0); let t = self.tr(t); let tw = self.long(pen, t, 15.0, true); let from = r[0] + (half - tw - 30.0) / 2.0; pen.icon([from + 10.0, y + 28.0], path, 21.0, c.ink, 1.0); pen.text(from + 30.0, y + 17.5, t, None, Look { size: 15.0, bold: true, ..Look::default() }, c.ink, 1.0); self.hot(pen, r, act); } return 56.0; }
        let r = [x, y, w, 52.0]; pen.flat(r, c.lift, 26.0, 0, 0.0, None); self.glow(pen, r, 26.0); self.worn_face(pen, 0, [x + 10.0, y + 9.0], 34.0, Some(c.lift)); let t = self.half(false).map_or(self.tr("วันนี้มีอะไรมาเล่า").to_string(), |t| format!("{}{t}", self.tr("ร่าง: "))); self.label(pen, [x + 58.0, y + 15.5, w - 58.0 - 52.0], &t, 15.0, false, c.soft); pen.icon([x + w - 28.0, y + 26.0], icons::IMAGE, 21.0, c.ink, 1.0); self.hot(pen, r, Act::NewPost); self.hot(pen, [x + w - 58.0, y, 58.0, 52.0], Act::Write(write::Do::Pick)); 52.0
    }
    /// Whose it is and when. Pressed, it leads to their page.
    pub(super) fn byline(&mut self, pen: &mut Pen, i: usize, [x, y, w]: [f32; 3], did: &str, when: i64) {
        let c = self.tone(); self.portrait(pen, i, [x, y], 34.0, Some(c.paper)); let name = if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) }; let t = self.ago(when); let tw = pen.text(x + w, y + 8.5, &t, None, Look { size: 12.5, side: Side::Right, ..Look::default() }, c.soft, 1.0)[0];
        let nw = self.label(pen, [x + 43.0, y + if did.is_empty() { 7.0 } else { -1.0 }, w - 55.0 - tw], &name, 14.5, true, c.ink); if !did.is_empty() { self.label(pen, [x + 43.0, y + 18.0, w - 55.0 - tw], did, 12.5, false, c.soft); } self.someone(pen, i, [x, y - 3.0, 50.0 + nw, 40.0]);
    }
    /// One post by itself, wherever it stands.
    pub(super) fn one_stop(&mut self, pen: &mut Pen, k: usize, at: [f32; 3]) -> f32 { let (Some(who), when) = (self.house.find(&self.house.posts[k].by), self.house.posts[k].when) else { return 0.0 }; self.stop(pen, &Stop { who, posts: vec![k], page: false, when }, at) }
    /// What somebody put up, or their page when that is what they made: one thing in their cloth, with their name on it, what they said, and the plate to answer on. It is as wide as the column, whatever it is.
    fn stop(&mut self, pen: &mut Pen, s: &Stop, [x, y, w]: [f32; 3]) -> f32 {
        let i = s.who; let k = s.posts.first().copied(); let p = k.map_or_else(|| Post { id: self.house.rooms[i].id.clone(), ..Post::default() }, |k| self.house.posts[k].clone()); let mut p = p; let there = self.hangs_there(&mut p); let own = self.dressy(i); let w = w.min(COLUMN); let when = if k.is_some() { p.when } else { s.when }; let yours = k.is_none() && when == 0;
        let (mut pics, mut acts): (Vec<Pic>, Vec<Act>) = (vec![], vec![]); for &o in &s.posts { for q in self.house.posts[o].photos.clone() { pics.push(self.pic(&q)); acts.push(Act::Post(o)); } } if k.is_none() { pics.push(if when == 0 { self.now_of(i) } else { Pic::Still(i as u32) }); acts.push(Act::Card(i)); } else if let Some(q) = there.as_ref().and_then(|t| t.pic.as_ref()) { pics.push(self.pic(q)); acts.extend(k.map(Act::Post)); } else if pics.is_empty() { acts.extend(k.map(Act::Post)); }
        // the frame: from edge to edge on a phone
        let (fx, room) = if self.wide() { (x, w) } else { (0.0, self.w) }; let it = Shown { who: i, own: own.as_ref(), post: &p, pics: &pics, page: k.is_none(), k, acts: &acts, there: there.as_ref(), words: Default::default() }; let foot = if !yours { post::PLATE } else if own.is_some() { 10.0 } else { 0.0 };
        let mut g = self.hung_as(pen, &it, room, foot); let signs: Vec<Sign> = k.map_or(vec![], |k| self.crew_sign(k).into_iter().chain(s.page.then(|| Sign { icon: icons::BRUSH, t: self.tr("ห้องใหม่").into(), act: Some(Act::Card(i)) })).collect()); let signs = self.tags_on(pen, &mut g, signs); let (side, [fw, fh]) = (g.side, g.frame);
        let h = fh + if yours { self.yours_tall(pen, w) } else { 0.0 };
        if y > pen.clip[3] + 200.0 || y + h < pen.clip[1] - 200.0 { return h; }

        if p.said > 0 && p.notes.is_empty() && self.fling.is_none() && self.over.is_none() && y + h > pen.clip[1] && y < pen.clip[3] && let Some(id) = k.map(|k| self.house.posts[k].id.clone()) { self.net_glance(&id); }
        // Only what is in front of you is lit: the cloth of whoever is on their way in or out lies in the dusk, and so does everybody's for those who want it calmer. And only that one is alive
        let eye = self.top + self.h * 0.46; let looked = y <= eye && y + h + 24.0 > eye && self.over.is_none(); let name = if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) }; let ago = if let Some(t) = k.and_then(|k| self.not_out(k)) { t.to_string() } else if when == 0 { String::new() } else { self.ago(when) }; if k.is_none() { self.doors.insert(i); }
        self.hang_it(pen, &it, &g, [fx, y], [&name, &ago], Some(([x, w], when)), looked);
        // what plays there says so (it does when the post is open)
        if there.as_ref().is_some_and(|t| t.plays && t.pic.is_some()) && let Some(o) = g.middle([fx, y]) { pen.flat([o[0] - 27.0, o[1] - 27.0, 54.0, 54.0], [0.0, 0.0, 0.0, 0.6], 27.0, 0, 0.0, None); pen.icon([o[0] + 1.0, o[1]], icons::PLAY, 28.0, WHITE, 1.0); }
        // on a frame that has a new page behind it hangs the way there
        let plate = [fx + side.max(8.0), y + fh - foot + 9.0, fw - side.max(8.0) * 2.0, foot - 18.0];
        let Some(k) = k else { if yours { self.yours(pen, [x, y + fh, w]); } else { self.new_page(pen, i, own.as_ref(), plate); } return h };
        self.plate(pen, k, own.as_ref(), plate); for (t, r) in signs { self.hang_tag(pen, own.as_ref(), t, [fx + r[0], y + r[1], r[2], r[3]]); }
        h
    }
    /// On the frame of a page that was dressed anew: the two things to do about it.
    fn new_page(&mut self, pen: &mut Pen, i: usize, own: Option<&suit::Suit>, [x, y, w, h]: [f32; 4]) {
        self.within(own, |a| { let c = a.tone(); let half = if i == 0 { w } else { (w - 8.0) / 2.0 }; for (n, (path, t, act)) in [(icons::DOOR, "ห้องใหม่ เปิดดู", Act::Card(i)), (icons::BRUSH, "ใช้หน้าตานี้", Act::Wear(i))].into_iter().take(if i == 0 { 1 } else { 2 }).enumerate() { let r = [x + n as f32 * (half + 8.0), y, half, h]; a.tab_to_press(pen, own, r, (c.lift, h / 2.0), true); let t = a.tr(t); let look = Look { size: 14.0, bold: true, ..Look::default() }; let t = a.fit(pen, t, look, half - 44.0); let tw = pen.kit.ty.measure(&t, None, look).0; let l = r[0] + (half - tw - 25.0) / 2.0; pen.icon([l + 9.0, y + h / 2.0], path, 18.0, c.ink, 1.0); pen.text(l + 25.0, y + h / 2.0 - 10.0, &t, None, look, c.ink, 1.0); a.hot(pen, r, act); } });
    }
    /// Words without a photo are the photo: the fewer, the larger, and in the letters of whoever wrote them. `room`: how much of it they can have.
    pub(super) fn big(&self, pen: &mut Pen, own: Option<&suit::Suit>, [text, raw]: [&str; 2], room: [f32; 2], large: bool) -> Big {
        let face = own.and_then(|o| self.cloth(o).face); let long = text.chars().count(); let pad = if large { 32.0 } else { 22.0 }; let size = if long < 45 { 29.0 } else if long < 130 { 22.0 } else { 17.5 } * if large { 1.0 } else { 0.92 }; let max = (room[0] - pad * 2.0).max(60.0); let alone = emoji_alone(text, max); let size = alone.unwrap_or(size); let look = Look { size, bold: face.is_none() && long < 130 && alone.is_none(), lead: if alone.is_some() { 1.24 } else { 1.42 }, max, ..Look::default() };
        let lines = (((room[1] - pad * 2.0) / (size * 1.42)).floor().max(1.0) as usize).min(12); let t = pen.kit.ty.cut(text, face, look, lines); let cut = t.is_some(); let t = t.unwrap_or(text.into()); let flow = self.flow(pen, raw, face, Look { bold: false, ..look }, false).filter(|f| f.0.size[1] <= (lines as f32 * size * 1.55).max(room[1].min(520.0) - pad * 2.0)); let cut = cut && flow.is_none(); let th = flow.as_ref().map_or_else(|| pen.kit.ty.measure(&t, face, look).1, |f| f.0.size[1]);
        Big { mid: alone.is_some(), t, flow, face, look, pad, top: pad, cut, size: [room[0], (th + pad * 2.0).max(120.0).round()] }
    }
    /// How far from the left of what they lie on, `w` wide, they begin.
    pub(super) fn starts_at(pen: &mut Pen, b: &Big, w: f32) -> f32 { if !b.mid { return b.pad; } let tw = b.flow.as_ref().map_or_else(|| pen.kit.ty.measure(&b.t, b.face, b.look).0, |f| f.0.size[0]); ((w - tw) / 2.0).round().max(b.pad) }
    pub(super) fn in_words(&mut self, pen: &mut Pen, own: Option<&suit::Suit>, b: &Big, r: [f32; 4], id: &str) { let x = r[0] + Self::starts_at(pen, b, r[2]); let ink = match own { Some(o) => { self.panel(pen, o, r); self.cloth(o).tone.ink } None => { let c = self.tone(); pen.flat(r, c.lift, 16.0, 0, 0.0, None); c.ink } }; let Some(f) = &b.flow else { return self.plain_words(pen, &b.t, b.face, b.look, [x, r[1] + b.top], ink) }; let a = own.map_or(solid(ink), |o| self.cloth(o).accent); self.set_words(pen, f, b.face, [x, r[1] + b.top], ink, a, Some(([r[0] + 8.0, r[1] + 8.0, r[2] - 16.0, r[3] - 16.0], 6.0)), id); }
    /// How much light falls on what lies in `r`: all of it in the middle of the window, less on the way in and out.
    pub(super) fn lit(&self, [_, y, _, h]: [f32; 4]) -> f32 { let off = ((y + h / 2.0 - self.top - self.h / 2.0).abs() / (self.h * 0.5 + h * 0.4)).clamp(0.0, 1.0); let t = ((off - 0.4) / 0.5).clamp(0.0, 1.0); (1.0 - t * t * (3.0 - 2.0 * t) * 0.62).min(if self.house.quiet == 1 { 0.3 } else { 1.0 }) }
    /// Those the feed itself shows you: the side does not name them again.
    fn met(&self, w: f32) -> Vec<usize> { self.strangers_and_friends(0).into_iter().filter(|i| *i != 0).take(across(w) as usize).collect() }
    /// Pages you could go to, and the way to all of them.
    fn more(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let cols = across(w); let gap = if w >= LARGE { 18.0 } else { 14.0 }; let cw = ((w + gap) / cols - gap).floor(); let who = self.met(w); let h = 48.0 + if who.is_empty() { 0.0 } else { Self::card_high(cw) };
        if y > pen.clip[3] + 200.0 || y + h < pen.clip[1] - 200.0 { return h; }
        let t = self.tr("ปัดดูห้องคนอื่น"); let bw = self.long(pen, t, 13.0, true) + 28.0; let head = self.tr("แวะไปห้องคนอื่น"); self.label(pen, [x, y + 4.0, w - bw - 14.0], head, 17.0, true, c.ink); self.button(pen, [x + w - bw, y, bw, 32.0], t, false, true, Act::Tab(Place::Swipe));
        for (n, &i) in who.iter().enumerate() { let line = self.reason(i); self.page_card(pen, i, [x + n as f32 * (cw + gap), y + 50.0, cw], &line, stand::End::Nothing); }
        h
    }

    // ---- the side: who is here
    fn rail(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], shown: &[usize]) -> f32 {
        let c = self.tone(); let mut y = y; if !self.net.on() { y += self.sample_note(pen, [x, y, w], true) + 26.0; }
        let title = |pen: &mut Pen, y: f32, t: &str| { pen.text(x, y, t, None, Look { size: 14.0, bold: true, ..Look::default() }, c.soft, 1.0); };
        let asks: Vec<usize> = (1..self.house.rooms.len()).filter(|i| self.house.rooms[*i].bond == Bond::Asks && !self.house.rooms[*i].far()).collect();
        if !asks.is_empty() { title(pen, y, self.tr("อยากเป็นเพื่อนกับคุณ")); y += 30.0; for i in asks.into_iter().take(4) { self.person(pen, i, [x, y, w], Some(Act::Who(i))); let bw = (w - 60.0) / 2.0; self.button(pen, [x + 52.0, y + 58.0, bw, 30.0], self.tr("รับ"), true, true, self.yes(i)); self.button(pen, [x + 60.0 + bw, y + 58.0, bw, 30.0], self.tr("ไม่รับ"), false, true, Act::Refuse(i)); y += 100.0; } y += 12.0; }
        let here: Vec<usize> = (1..self.house.rooms.len()).filter(|i| self.house.rooms[*i].here && self.house.rooms[*i].bond == Bond::Friend && !self.rests(*i)).collect();
        // with few of them here the others stand below, whoever you talked with last first: the place beside the feed is never empty, and nothing jumps when somebody comes
        let mut rest: Vec<usize> = if here.len() < 4 { (1..self.house.rooms.len()).filter(|i| !self.house.rooms[*i].here && self.house.rooms[*i].bond == Bond::Friend && !self.rests(*i)).collect() } else { vec![] }; rest.sort_by_key(|i| -self.last_at(To::One(*i))); rest.truncate(6 - here.len().min(6));
        if !here.is_empty() { title(pen, y, self.tr("อยู่ตอนนี้")); y += 28.0; for i in here.into_iter().take(7) { self.person(pen, i, [x, y, w], Some(Act::Who(i))); y += 57.0; } y += 20.0; }
        if !rest.is_empty() { title(pen, y, self.tr("เพื่อน")); y += 28.0; for i in rest { self.person(pen, i, [x, y, w], Some(Act::Who(i))); y += 57.0; } y += 20.0; }
        let maybe: Vec<usize> = self.strangers().into_iter().filter(|i| !shown.contains(i)).take(5).collect();
        if !maybe.is_empty() { title(pen, y, self.tr("น่าจะถูกใจ")); y += 28.0; for i in maybe {
            // whoever was asked says so, and the way to take it back is a word
            if self.house.rooms[i].bond == Bond::Asked { let t = self.tr("ยกเลิก"); let bw = self.long(pen, t, 13.0, true) + 26.0; self.person(pen, i, [x, y, w - bw - 14.0], Some(Act::Who(i))); self.button(pen, [x + w - bw, y + 11.0, bw, 30.0], t, false, true, Act::Refuse(i)); } else { self.person(pen, i, [x, y, w - 44.0], Some(Act::Who(i))); self.knob(pen, [x + w - 16.0, y + 26.0], icons::INVITE, 20.0, c.ink, Act::Add(i)); } y += 57.0; } }
        y
    }
    /// One line of a list of people: a face, a name. What their page is like shows as the ring round the face, and no more.
    pub(super) fn person(&mut self, pen: &mut Pen, i: usize, [x, y, w]: [f32; 3], act: Option<Act>) {
        let c = self.tone(); let r = [x - 8.0, y, w + 16.0, 52.0]; let n = self.name(i); let line = self.standing(i);
        if act.is_some() { self.glow(pen, r, 14.0); } self.worn_face(pen, i, [x + 2.0, y + 6.0], 40.0, Some(c.paper)); self.label(pen, [x + 56.0, y + 6.0, w - 56.0], &n, 14.5, true, c.ink); self.label(pen, [x + 56.0, y + 27.0, w - 56.0], &line, 12.5, false, c.soft); match act { Some(Act::Who(_)) => self.someone(pen, i, r), Some(a) => self.hot(pen, r, a), None => {} }
    }
    /// Nobody here is real, and it says so: first that, then where the real ones are. Never cut, however narrow it is.
    pub(super) fn sample_note(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], tall: bool) -> f32 {
        let c = self.tone(); let (one, two, b) = (self.tr("คนในนี้เป็นตัวอย่าง"), self.tr(if self.house.been { "เข้าสู่ระบบเพื่อเจอเพื่อนจริงของคุณ" } else { "ห้องของคุณเองใช้เวลาไม่ถึงนาที" }), self.tr(self.door_says())); let bw = self.long(pen, b, 13.5, true) + 30.0; let room = if tall { w - 32.0 } else { w - bw - 42.0 }; let (big, small) = (Look { size: 15.0, bold: true, max: room, ..Look::default() }, Look { size: 13.5, max: room, ..Look::default() });
        let (bh, sh) = (pen.kit.ty.measure(one, None, big).1, pen.kit.ty.measure(two, None, small).1); let words = bh + 2.0 + sh; let h = words + 22.0 + if tall { 48.0 } else { 0.0 }; pen.flat([x, y, w, h], c.lift, 16.0, 0, 0.0, None); pen.text(x + 16.0, y + 10.0, one, None, big, c.ink, 1.0); pen.text(x + 16.0, y + 12.0 + bh, two, None, small, c.soft, 1.0);
        let r = if tall { [x + 16.0, y + words + 22.0, w - 32.0, 36.0] } else { [x + w - bw - 12.0, y + (h - 34.0) / 2.0, bw, 34.0] }; self.button(pen, r, b, true, true, Act::Door); h
    }
}
