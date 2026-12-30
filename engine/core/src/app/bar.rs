//! What never changes. A page can look like anything; the bar over it, the four places and everything small they are made of
//! look the same for everybody, on every machine.
use super::{era::hex, *};

/// How high the bar is, and the tabs at the foot of a phone.
pub const TOP: f32 = 44.0;
pub const FOOT: f32 = 50.0;
/// Where it starts: a Mac keeps its three buttons in that corner, a browser has them outside.
pub(super) const CORNER: f32 = if cfg!(target_os = "macos") { 86.0 } else { 10.0 };
/// The five: what each is called, and its sign when you are there and when you are not.
pub(super) const TABS: [(Place, &str, &str, &str); 5] = [(Place::Feed, "หน้าแรก", icons::HOME, icons::HOME_LINE), (Place::Swipe, "ปัดดู", icons::LOOK, icons::LOOK_LINE), (Place::Crews, "แก๊ง", icons::CREW, icons::CREW_LINE), (Place::Chats, "แชท", icons::CHAT, icons::CHAT_LINE), (Place::People, "เพื่อน", icons::PEOPLE, icons::PEOPLE_LINE)];
/// How much of a bar's own colour lies over what goes on under it.
const COAT: f32 = 0.66;

/// The colours of everything that is the app and not somebody's page.
#[derive(Clone, Copy)]
pub(super) struct Tone { pub paper: [f32; 4], pub ink: [f32; 3], pub soft: [f32; 3], pub line: [f32; 4], pub lift: [f32; 4] }
/// What the app's own places stand on: a window that has nothing to show yet is this.
pub fn ground(dark: bool) -> [f32; 3] { let g = if dark { grey(0.075) } else { [1.0; 4] }; [g[0], g[1], g[2]] }
fn grey(v: f32) -> [f32; 4] { [v, v, v * 1.01, 1.0] }
pub(super) fn solid(c: [f32; 3]) -> [f32; 4] { [c[0], c[1], c[2], 1.0] }
/// Black or white, whichever can be read on it.
pub(super) fn on(c: [f32; 4]) -> [f32; 3] { if 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2] > 0.62 { BLACK } else { WHITE } }
pub(super) const RED: u32 = 0xe5193f;

/// Somewhere to type. `at` is where the words stand, `hit` what is pressed to start.
pub(super) struct Slot<'a> { pub id: &'static str, pub at: [f32; 4], pub hit: [f32; 4], pub hint: &'a str, pub size: f32, pub lines: bool, pub secret: bool }

impl App {
    pub(super) fn tone(&self) -> Tone {
        if let Some(t) = self.skin { return t; }
        if self.dark { Tone { paper: solid(ground(true)), ink: [0.96; 3], soft: [0.62; 3], line: grey(0.2), lift: grey(0.155) } } else { Tone { paper: solid(ground(false)), ink: [0.07; 3], soft: [0.43; 3], line: grey(0.87), lift: grey(0.945) } }
    }
    pub(super) fn tr(&self, th: &'static str) -> &'static str { self.lang.say(th) }
    /// The same inside a sentence, after something else: "@luna, came from your page". (Two things on one line have a comma between them, two sentences what `then` puts there. Never a dot in the middle.)
    pub(super) fn low(&self, th: &'static str) -> String { let t = self.tr(th); let mut c = t.chars(); c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect()) }
    /// One sentence and then another.
    pub(super) fn then(&self, a: &str, b: &str) -> String { let end = if a.is_ascii() && !a.ends_with(['.', '?', '!']) { "." } else { "" }; format!("{a}{end} {b}") }
    pub(super) fn ago(&self, ms: i64) -> String { when::ago(ms, self.now(), self.tz, self.lang) }
    /// The letter their name begins with: what stands for a face nobody has seen yet.
    pub(super) fn initial(&self, i: usize) -> String { let n = &self.house.rooms[i].name; n.chars().find(|c| !matches!(c, 'เ'..='ไ') && c.is_alphanumeric()).or(n.chars().next()).map(|c| c.to_uppercase().collect()).unwrap_or_default() }
    pub(super) fn name(&self, i: usize) -> String { self.house.rooms.get(i).map_or(String::new(), |r| r.name.clone()) }

    // ---- the bar
    /// A bar, or anything else the place goes on under: ground glass in the colour of `c`'s paper.
    pub(super) fn glass(&self, pen: &mut Pen, r: [f32; 4], c: &Tone, coat: f32, round: f32) { pen.frost(r, [c.paper[0], c.paper[1], c.paper[2], if self.house.quiet == 2 { 1.0 } else { coat }], 1.5, round, 0); }
    /// What the bars are painted in: the app's own colours, and over somebody's page theirs, turning into the next one's as the pages pass. With them the colour of whatever is chosen.
    pub(super) fn bars_in(&self) -> (Tone, [f32; 3]) {
        let own = |a: &App, t: Tone| { let a = a.accent(To::One(0)); (t, chats::clear([a[0], a[1], a[2]], t.paper)) }; let plain = own(self, self.tone()); let paged = self.place.paged() && self.cover.x < 0.5; if self.house.quiet == 2 || !paged { return plain; }
        let of = |i: usize| match self.dressy(i) { Some(s) => { let c = self.cloth(&s); (c.tone, chats::clear([c.accent[0], c.accent[1], c.accent[2]], c.tone.paper)) } None => plain };
        let near = self.near(); let Some((_, a)) = near.first() else { return plain }; let (x, i) = of(*a); let Some((_, b)) = near.get(1) else { return (x, i) }; let (y, j) = of(*b); let t = self.go.x.fract(); let m = |a: f32, b: f32| a + (b - a) * t;
        let three = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|k| m(a[k], b[k])); let four = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|k| m(a[k], b[k])); (Tone { paper: four(x.paper, y.paper), ink: three(x.ink, y.ink), soft: three(x.soft, y.soft), line: four(x.line, y.line), lift: four(x.lift, y.lift) }, three(i, j))
    }
    pub(super) fn bar(&mut self, pen: &mut Pen) {
        if !self.wide() { return self.thin_bar(pen); } let (w, c, y) = (self.w, self.tone(), self.top - TOP / 2.0); let place = self.place; let dressing = self.dress.to > 0.0;
        if place.paged() || self.cover.x < 1.0 { pen.flat([0.0, 0.0, w, self.top], c.paper, 0.0, 0, 0.0, None); } else { self.glass(pen, [0.0, 0.0, w, self.top], &c, 0.8, 0.0); } pen.flat([0.0, self.top - 1.0, w, 1.0], c.line, 0.0, 0, 0.0, None);
        self.mark(true, [w / 2.0, self.top / 2.0], [w / 2.0, self.top / 2.0], 0.0, Act::Panel);
        // (its place stays when there is nothing behind you: the five beside it do not jump)
        let mut x = self.corner[0]; let can = self.can_back(); pen.icon([x + 16.0, y], icons::LEFT, 19.0, c.ink, if can { 1.0 } else { 0.0 }); if can { self.hot(pen, [x - 2.0, y - 20.0, 36.0, 40.0], Act::Back); } x += 38.0;
        // (over somebody's page it is their colour, chosen to be seen on their paper; this bar is the app's)
        let own = self.bars_in().1; let own = if chats::contrast(own, [c.lift[0], c.lift[1], c.lift[2]]) < 3.0 { chats::clear(own, c.lift) } else { own }; let (words, lit) = (w >= 1320.0, self.stands_at());
        for (k, (p, t, ..)) in TABS.into_iter().enumerate() {
            let here = Some(p) == lit; let t = self.tr(t); let look = Look { size: 13.5, bold: here, ..Look::default() };
            let tw = if words { pen.kit.ty.measure(t, None, Look { bold: true, ..look }).0 + 7.0 } else { 0.0 }; let n = self.waiting(p); let r = [x, y - 16.0, tw + 41.0 + if words && n > 0 { 23.0 } else { 0.0 }, 32.0];
            if here { pen.flat(r, c.lift, 10.0, 0, 0.0, None); } else { self.glow(pen, r, 10.0); }
            let sign = self.sign_of(k); self.key_sign(pen, k, sign, here, [x + 20.5, y], 19.0, (if here { own } else { c.soft }, 1.0)); if words { pen.text(x + 36.0, y - 9.6, t, None, look, if here { c.ink } else { c.soft }, 1.0); }
            if n > 0 { self.count(pen, if words { [x + 36.0 + tw + 7.0, y] } else { [x + 29.0, y - 8.0] }, n, if here { c.lift } else { c.paper }); } else if self.dotted(p) { self.dot(pen, [x + 27.0, y - 8.0], if here { c.lift } else { c.paper }); } self.hot(pen, [x, y - 20.0, r[2], 40.0], Act::Tab(p)); x += r[2] + 3.0;
        }
        // you, what happened, and something new
        let mut r = w - self.corner[1] - 14.0; self.you_there(pen, [r - 28.0, y - 12.0], 24.0); r -= 40.0; self.bell(pen, [r - 15.0, y], 19.0); r -= 36.0;
        let b = [r - 30.0, y - 15.0, 30.0, 30.0]; pen.flat(b, c.lift, 15.0, 0, 0.0, None); self.glow(pen, b, 15.0); pen.icon([r - 15.0, y], icons::ADD, 17.0, c.ink, 1.0); self.hot(pen, [r - 34.0, y - 20.0, 38.0, 40.0], Act::Plus); r -= 40.0; r = self.call_piece(pen, r, y, r - x - 130.0);
        if !dressing && let Place::Page(i) = place {
            let mut todo: Vec<(&'static str, bool, Act)> = vec![]; if i == 0 { todo.push((self.to_dress(), true, Act::Dress)); if self.moods_offered() { todo.push(("อารมณ์", false, Act::Mood(sides::Do::Open))); } if self.net.on() { todo.push(("ส่งห้องของคุณ", false, Act::Desk(account::Do::Pass(0)))); } } else { if !self.page_talks(i) { todo.push(self.bonding(i)); } if self.worn(i).is_some() { todo.push(("ใช้หน้าตานี้", false, Act::Wear(i))); } }
            let (sign, act) = self.more_of(i); self.knob(pen, [r - 21.0, y], sign, 20.0, c.ink, act); if i == 0 { self.told_dot(pen, [r - 13.0, y - 8.0]); } r -= 46.0;
            for (t, strong, act) in todo { let t = self.tr(t); let tw = self.long(pen, t, 13.0, true) + 30.0; self.button(pen, [r - tw - 4.0, y - 15.0, tw, 30.0], t, strong, true, act); r -= tw + 12.0; }
        }
        // whose page this is. Pressed, it is where you say whose you want
        let room = (w * 0.3).min(400.0).min(r - x - 32.0).max(60.0); let px = ((w - room) / 2.0).clamp(x + 14.0, (r - room - 10.0).max(x + 14.0)).round(); if place == Place::People { return self.seeker(pen, [px, y, room]); }
        pen.flat([px, y - 15.0, room, 30.0], c.lift, 15.0, 0, 0.0, None);
        if let Place::Page(i) = place {
            let look = Look { size: 13.5, bold: true, ..Look::default() }; let name = if i == 0 { self.tr("ห้องของคุณ").to_string() } else { self.name(i) };
            let name = self.fit(pen, &name, look, room - 92.0); let tw = pen.kit.ty.measure(&name, None, look).0; let from = (px + (room - tw - 28.0) / 2.0).round();
            self.portrait(pen, i, [from, y - 10.0], 20.0, Some(c.lift)); pen.text(from + 28.0, y - 9.6, &name, None, look, c.ink, 1.0); pen.icon([px + room - 18.0, y], icons::SEARCH, 14.0, c.soft, 1.0);
        } else { let look = Look { size: 13.5, ..Look::default() }; let t = self.tr(if self.net.on() { "ค้นหา" } else { "หาใคร" }); let tw = pen.kit.ty.measure(t, None, look).0; let from = px + (room - tw - 22.0) / 2.0; pen.icon([from + 7.0, y], icons::SEARCH, 14.0, c.soft, 1.0); pen.text(from + 22.0, y - 9.6, t, None, look, c.soft, 1.0); self.sought_hint(pen, [px + room - 14.0, y], px + room - from - tw - 50.0); }
        self.hot(pen, [px, y - 17.0, room, 34.0], Act::Seek);
    }
    /// What else there is to do about whoever's page this is; on your own that is everything there is to set.
    fn more_of(&self, i: usize) -> (&'static str, Act) { if i == 0 { (icons::SET, Act::Set(settings::Set::List)) } else { (icons::MORE, Act::Desk(account::Do::Open(account::Desk::More(account::About::Room(i))))) } }
    /// Warren has something to say to you.
    fn told_dot(&self, pen: &mut Pen, at: [f32; 2]) { if self.mine.notice { self.dot(pen, at, self.tone().paper); } }
    /// Your own face is the way to your own page, from wherever you are.
    fn you_there(&mut self, pen: &mut Pen, [x, y]: [f32; 2], s: f32) {
        let c = self.tone(); if self.place == Place::Page(0) { pen.flat([x - 4.0, y - 4.0, s + 8.0, s + 8.0], solid(c.ink), s / 2.0 + 4.0, 0, 2.0, None); }
        self.portrait(pen, 0, [x, y], s, None); self.told_dot(pen, [x + s - 2.0, y + 3.0]); self.hot(pen, [x - 6.0, y - 8.0, s + 12.0, s + 16.0], Act::Card(0));
    }
    /// What happened to you, and how much of it you have not looked at.
    fn bell(&mut self, pen: &mut Pen, at: [f32; 2], size: f32) {
        if !self.net.on() { return; } let (c, n, here) = (self.tone(), self.news_n(), self.place == Place::Notes); self.knob(pen, at, if here { icons::BELL } else { icons::BELL_LINE }, size, c.ink, Act::Notes); if n > 0 { self.count(pen, [at[0] + 8.0, at[1] - 8.0], n, c.paper); }
    }
    /// Where you say whom you are looking for. `at`: its left end, its middle, how long it is.
    pub(super) fn seeker(&mut self, pen: &mut Pen, [px, y, room]: [f32; 3]) {
        let c = self.tone(); let some = !self.text("find").is_empty(); pen.flat([px, y - 15.0, room, 30.0], c.lift, 15.0, 0, 0.0, None); pen.icon([px + 17.0, y], icons::SEARCH, 15.0, c.soft, 1.0);
        let hint = self.tr(if self.net.on() { "คน แชท แก๊ง หรือข้อความ" } else { "คน แชท หรือแก๊ง" }); let tw = room - if some { 66.0 } else { 38.0 }; let hint = [hint, self.tr("คนหรือข้อความ"), self.tr("ค้นหา")].into_iter().find(|t| self.long(pen, t, 13.5, false) <= tw).unwrap_or(hint); self.slot(pen, Slot { id: "find", at: [px + 32.0, y - 12.0, tw, 24.0], hit: [px, y - 17.0, room, 34.0], hint, size: 13.5, lines: false, secret: false });
        if some { pen.icon([px + room - 18.0, y], icons::CLEAR, 16.0, c.soft, 1.0); self.hot(pen, [px + room - 34.0, y - 17.0, 32.0, 34.0], Act::Clear); }
    }
    /// On a phone: over one of the five its name, and what can be begun there. Whatever lies on one of them has only its own way back.
    fn thin_bar(&mut self, pen: &mut Pen) {
        let (w, c, y) = (self.w, self.tone(), self.safe[0] + TOP / 2.0); if self.dressing() && self.dress.x > 0.995 { return; } // (undo and done lie over it: dress_foot)
        if self.deep() { return self.way_back(pen); } if self.place == Place::Swipe { return; }
        // nothing lies under it yet: it is the paper itself
        let pane = match self.place { Place::Feed => Pane::Feed, Place::Crews => Pane::Crews, Place::Chats => Pane::List, _ => Pane::People }; let under = (self.rolled(pane) / 14.0).clamp(0.0, 1.0); let was = pen.op; pen.op = was * under; self.glass(pen, [0.0, 0.0, w, self.top], &c, COAT, 0.0); pen.flat([0.0, self.top - 0.5, w, 0.5], c.line, 0.0, 0, 0.0, None); pen.op = was;
        self.mark(true, [w / 2.0, self.top / 2.0], [w / 2.0, self.top / 2.0], 0.0, Act::Panel); let mut r = w - self.corner[1] - 14.0;
        self.you_there(pen, [r - 30.0, y - 15.0], 30.0); r -= 48.0; if self.net.on() { self.bell(pen, [r - 14.0, y], 23.0); r -= 44.0; }
        self.knob(pen, [r - 14.0, y], icons::ADD, 23.0, c.ink, Act::Plus); r -= 40.0;
        let look = Look { size: 23.0, bold: true, ..Look::default() }; let l = self.left() + 2.0; if self.place == Place::Feed { return self.sign_of_the_house(pen, [l, y - 16.0], 29.0, &c); }
        let t = TABS.iter().find(|t| t.0 == self.place).map_or("", |t| self.tr(t.1)); let t = self.fit(pen, t, look, r - l); pen.text(l, y - 16.0, &t, None, look, c.ink, 1.0);
    }
    /// What this is called, its first letter the one on its icon: `size` across, and the others stand on the same line. `at`: where the line of letters begins.
    pub(super) fn sign_of_the_house(&mut self, pen: &mut Pen, [x, y]: [f32; 2], size: f32, c: &Tone) {
        let letters = size * 0.8; let foot = y + 0.5 * 1.42 * 23.0 + 0.36 * 23.0; pen.icon([x + size / 2.0, foot - size * 0.4615], icons::MARK, size, c.ink, 1.0); let look = Look { size: letters, bold: true, ..Look::default() };
        let from = pen.told(); pen.text(x + size * 0.875, foot - letters * (0.71 + 0.364), "arren", None, look, c.ink, 1.0); pen.hear_instead(from, [x, y, size + letters * 2.6, 32.0], "Warren");
    }
    /// A round pane that floats over whatever is there, with a sign on it.
    pub(super) fn bead(&mut self, pen: &mut Pen, at: [f32; 2], path: &'static str, size: f32, c: &Tone, act: Act) { let r = [at[0] - 19.0, at[1] - 19.0, 38.0, 38.0]; let head = &self.touch.light.head; let k = ((at[0] / self.w * head.len() as f32) as usize).min(head.len().saturating_sub(1)); let coat = self.coat(head.get(k..=k).unwrap_or_default(), c, 0.5, 1.0); self.glass(pen, r, c, coat, 19.0); pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.1], 19.0, 0, 0.75, None); self.knob(pen, at, path, size, c.ink, act); }
    /// The way back from whatever lies on one of the five.
    fn way_back(&mut self, pen: &mut Pen) {
        let y = self.safe[0] + TOP / 2.0 + 2.0; let r = self.w - self.corner[1] - 14.0; let left = [self.left() + 17.0, y];
        match self.place {
            Place::Page(i) if self.cover.x < 0.5 => { let (c, _) = self.bars_in(); let was = std::mem::replace(&mut pen.op, self.out.x.clamp(0.0, 1.0));
                // where the page begins it leaves room for these. Turned further its words come by here: then they go under a pane, as they do everywhere else in the app
                let turned = ((self.down_to(i) + self.before(i)) * self.zoom_of(i) / 14.0).clamp(0.0, 1.0); if turned > 0.0 { let op = pen.op; pen.op *= turned; let coat = self.coat(&self.touch.light.head, &c, 0.42, 0.72); let foot = self.safe[0] + TOP + 4.0; self.glass(pen, [0.0, 0.0, self.w, foot], &c, coat, 0.0); pen.flat([0.0, foot - 0.5, self.w, 0.5], [c.line[0], c.line[1], c.line[2], c.line[3] * 0.7], 0.0, 0, 0.0, None); pen.op = op; }
                self.bead(pen, left, icons::LEFT, 19.0, &c, Act::Back);
                if self.dress.to > 0.0 { pen.op = was; return; } let (sign, act) = self.more_of(i); self.bead(pen, [r - 19.0, y], sign, 20.0, &c, act); if i == 0 { self.told_dot(pen, [r - 5.0, y - 14.0]); }
                // the one thing to do here is said, and not laid over the page
                let (t, strong, act) = if i == 0 { (self.to_dress(), true, Act::Dress) } else { self.bonding(i) }; let t = self.tr(t); let bw = self.long(pen, t, 14.5, true) + 34.0; let b = [r - 46.0 - bw, y - 19.0, bw, 38.0]; let skin = self.skin.replace(c); self.button(pen, b, t, strong, true, act); self.skin = skin; /* (a page may have the very colour of its button) */ pen.flat(b, [c.paper[0], c.paper[1], c.paper[2], 0.45], 19.0, 0, 1.0, None); let mut l = b[0] - 27.0; if i == 0 && self.net.on() { self.bead(pen, [l, y], icons::PASS, 19.0, &c, Act::Desk(account::Do::Pass(0))); l -= 46.0; } if i == 0 && self.moods_offered() && l > left[0] + 40.0 { self.bead(pen, [l, y], icons::SMILE, 20.0, &c, Act::Mood(sides::Do::Open)); } pen.op = was; }
            // (a conversation, a post and what happened have it in a head of their own)
            Place::Crew(c) if self.chat.is_none() => self.crew_head(pen, c),
            _ => {}
        }
    }
    /// The five, under the thumb.
    pub(super) fn tabs(&mut self, pen: &mut Pen) {
        let foot = FOOT + self.safe[1]; let gone = if self.place.paged() { self.out.x.clamp(0.0, 1.0) } else { 0.0 }; let (w, y, was) = (self.w, self.full - foot * (1.0 - gone), self.hits.len()); if self.keys >= foot { return; } if self.glassy() { return self.pill_drawn(pen, gone); } let (c, own) = self.bars_in(); let n = TABS.len() as f32;
        pen.hush([0.0, y, w, foot]); let coat = if self.place.paged() { self.coat(&self.touch.light.foot, &c, 0.42, 0.72) } else { COAT }; self.glass(pen, [0.0, y, w, foot], &c, coat, 0.0); pen.flat([0.0, y, w, 0.5], [c.line[0], c.line[1], c.line[2], c.line[3] * 0.7], 0.0, 0, 0.0, None); self.mark(true, [w / 2.0, y + foot / 2.0], [w / 2.0, foot / 2.0], 0.0, Act::Panel); let root = self.root();
        for (k, (p, t, ..)) in TABS.into_iter().enumerate() {
            let here = p == root; let r = [w / n * k as f32, y, w / n, FOOT]; let x = r[0] + r[2] / 2.0; let (ink, down) = (if here { own } else { c.ink }, self.pressed() && self.under_mouse(pen, r)); let a = if here { 1.0 } else { 0.72 };
            // under a thumb it gives a little
            let sign = self.sign_of(k); self.key_sign(pen, k, sign, here, [x, y + 18.5], if down { 21.0 } else { 25.0 }, (ink, a)); pen.text(x, y + 32.0, self.tr(t), None, Look { size: 10.0, bold: here, side: Side::Centre, ..Look::default() }, ink, a);
            let n = self.waiting(p); if n > 0 { self.count(pen, [x + 13.0, y + 9.0], n, c.paper); } else if self.dotted(p) { self.dot(pen, [x + 12.0, y + 9.0], c.paper); } self.hot(pen, r, Act::Tab(p));
        }
        if gone > 0.5 { self.hits.truncate(was); }
    }
    /// How many are waiting to be read, in the conversations your list shows: somebody blocked, or kept quiet, does not count.
    pub(super) fn unheard(&self) -> u32 { self.talks().into_iter().filter(|t| self.hushed(*t) != Some(true)).map(|t| self.house.unread(t)).sum() }
    /// How many wait behind a place. What the sample's people wrote is counted in their own house, and not beside somebody who exists.
    pub(super) fn waiting(&self, p: Place) -> u32 { if matches!(self.place, Place::Page(i) if self.visitor(i)) { return 0; } match p { Place::Chats => self.unheard(), Place::People => self.house.rooms.iter().filter(|r| r.bond == Bond::Asks && !r.asks_far).count() as u32, Place::Crews => self.crews_heard(), _ => 0 } }
    /// One line about what was just done, or could not be. It lies over the window that is open: that is what it is about.
    pub(super) fn noticed(&mut self, pen: &mut Pen) {
        if let Some((t, born)) = self.notice.clone() { let (c, age) = (self.tone(), self.time - born); let back = self.undoes().is_some(); let a = (age / 0.18).min(1.0) * ((if back { rest::UNDO } else { 4.0 } - age) / 0.25).clamp(0.0, 1.0); let look = Look { size: 14.0, bold: true, ..Look::default() }; let undo = self.undo_word(); let uw = if back { self.long(pen, undo, 14.0, true).ceil() + 26.0 } else { 0.0 }; let t = self.fit(pen, &t, look, self.w - 72.0 - uw); let tw = pen.kit.ty.measure(&t, None, look).0.ceil(); let w = tw + 40.0 + uw; let x = ((self.w - w) / 2.0).round(); let y = if self.dressing() { self.floor().min(self.foot_top()) } else { self.quill.foot.filter(|_| self.over.is_some()).unwrap_or(self.floor() - self.moods_low()) } - 62.0;
            // above the bar one dresses with, and never on what is being written
            let y = self.field.as_ref().filter(|f| f.x < x + w && f.x + f.w > x && f.y < y + 54.0 && f.y + f.h > y - 12.0).map_or(y, |f| if f.page { f.band[0] + 8.0 } else { f.y - 66.0 }); let r = [x, y + (1.0 - a) * 12.0, w, 42.0]; let base = std::mem::replace(&mut pen.op, a); self.shade(pen, r, 21.0); pen.flat(r, solid(c.ink), 21.0, 0, 0.0, None); pen.text(r[0] + 20.0, r[1] + 11.0, &t, None, look, [c.paper[0], c.paper[1], c.paper[2]], 1.0);
            // what was done can be taken back for as long as this stands here
            if back { let p = c.paper; pen.flat([r[0] + 30.0 + tw, r[1] + 12.0, 1.0, 18.0], [p[0], p[1], p[2], 0.3], 0.0, 0, 0.0, None); pen.text(r[0] + 42.0 + tw, r[1] + 11.0, undo, None, look, [p[0], p[1], p[2]], 1.0); self.hot(pen, [r[0] + 30.0 + tw, r[1] - 4.0, w - tw - 30.0, 50.0], Act::Desk(account::Do::Undo)); } pen.op = base; }
        if self.notice.is_none() && self.over.is_none() { self.ask_mine(pen); self.foot_strip(pen); }
    }
    /// Somebody wrote while you were looking at something else. It lies over every screen, and stays where it is while one slides over another.
    pub(super) fn toasts(&mut self) -> Option<Scene> {
        if self.together.bare || self.over.is_some() { return None; } let (to, born) = self.toast?; let brow = self.touch.brow; let items = self.pen(|a, pen| a.toast_drawn(pen, to, born)); self.touch.brow = brow; self.wish(&items);
        Some(Scene { film: DARK, at: [0.0; 2], size: [self.w, self.full], grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items })
    }
    fn toast_drawn(&mut self, pen: &mut Pen, to: To, born: f32) {
        let (c, age) = (self.tone(), self.time - born); let t = (age / 0.18).min(1.0) * ((5.0 - age) / 0.25).clamp(0.0, 1.0); let w = 348f32.min(self.w - 20.0); let (x, y) = (self.w - w - if self.wide() { 16.0 } else { 10.0 }, self.top.max(self.safe[0] + TOP) + 12.0 - (1.0 - t) * 14.0); // (under the way back, on every screen)
        let base = std::mem::replace(&mut pen.op, t); self.shade(pen, [x, y, w, 62.0], 16.0); pen.flat([x, y, w, 62.0], c.paper, 16.0, 0, 0.0, None);
        let room = w - 80.0; pen.flat([x, y, w, 62.0], c.line, 16.0, 0, 1.0, None); self.crowd(pen, to, [x + 12.0, y + 11.0], 40.0, c.paper); let name = match self.crew_of(to) { Some((k, _)) => format!("{}, {}", self.crew_name(k), self.title(to)), None => self.title(to) }; let line = if self.house.talk(to).is_empty() { self.tr("เป็นเพื่อนกับคุณแล้ว ทักได้เลย").to_string() } else { self.last(to).0 };
        self.label(pen, [x + 64.0, y + 10.0, room], &name, 14.0, true, c.ink); self.label(pen, [x + 64.0, y + 31.0, room], &line, 13.0, false, c.soft);
        self.hot(pen, [x, y, w, 62.0], if self.wide() { Act::Pop(to) } else { Act::Open(to) }); pen.op = base;
    }

    // ---- small things
    /// The app's own button: a pill, dark or quiet.
    pub(super) fn button(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4], t: &str, strong: bool, touch: bool, act: Act) {
        let c = self.tone(); pen.flat([x, y, w, h], if strong { solid(c.ink) } else { c.lift }, h / 2.0, 0, 0.0, None); let size = if h < 36.0 { 13.0 } else { 14.5 }; if touch { self.glow(pen, [x, y, w, h], h / 2.0); }
        pen.text(x + w / 2.0, y + h / 2.0 - size * 0.71, t, None, Look { size, bold: true, side: Side::Centre, ..Look::default() }, if strong { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0);
        if touch { self.hot(pen, [x, y, w, h], act); }
    }
    /// A picture to press, no more than that; a disc shows under it when the pointer is there.
    pub(super) fn knob(&mut self, pen: &mut Pen, at: [f32; 2], path: &'static str, size: f32, ink: [f32; 3], act: Act) {
        let r = [at[0] - 17.0, at[1] - 17.0, 34.0, 34.0]; if self.under_mouse(pen, r) { pen.flat(r, [ink[0], ink[1], ink[2], 0.1], 17.0, 0, 0.0, None); }
        // a thumb needs more of it than a pointer
        let e = if self.wide() { 0.0 } else { 5.0 }; pen.icon(at, path, size, ink, 1.0); self.hot(pen, [r[0] - e, r[1] - e, 34.0 + e * 2.0, 34.0 + e * 2.0], act);
    }
    /// The pointer is on something that can be pressed.
    pub(super) fn glow(&self, pen: &mut Pen, r: [f32; 4], round: f32) { self.glow_in(pen, r, (round, 0)); }
    pub(super) fn glow_in(&self, pen: &mut Pen, r: [f32; 4], (round, square): (f32, u32)) { if self.pressed() && self.under_mouse(pen, r) { let k = self.tone().ink; pen.flat(r, [k[0], k[1], k[2], 0.07], round, square, 0.0, None); } }
    /// A soft shadow: what is over the rest.
    pub(super) fn shade(&self, pen: &mut Pen, [x, y, w, h]: [f32; 4], r: f32) { let k = if self.dark { 1.9 } else { 1.0 }; pen.soft([x, y + 10.0, w, h], 0.26 * k, r, 26.0); pen.soft([x, y + 1.0, w, h], 0.14 * k, r, 4.0); }
    /// How many new messages: red, ringed by what it lies on.
    pub(super) fn dot(&self, pen: &mut Pen, [x, y]: [f32; 2], on: [f32; 4]) { pen.flat([x - 6.0, y - 6.0, 12.0, 12.0], on, 6.0, 0, 0.0, None); pen.flat([x - 4.0, y - 4.0, 8.0, 8.0], hex(RED), 4.0, 0, 0.0, None); }
    /// Nobody is counted there, but somebody is.
    pub(super) fn dotted(&self, p: Place) -> bool { self.waiting(p) == 0 && !matches!(self.place, Place::Page(i) if self.visitor(i)) && match p { Place::People | Place::Chats => self.far_new_in(p), Place::Crews => self.crews_stir(), _ => false } }
    pub(super) fn count(&self, pen: &mut Pen, [x, y]: [f32; 2], n: u32, on: [f32; 4]) {
        let t = n.min(99).to_string(); let w = if n > 9 { 23.0 } else { 17.0 };
        pen.flat([x - w / 2.0 - 2.0, y - 10.5, w + 4.0, 21.0], on, 10.5, 0, 0.0, None); pen.flat([x - w / 2.0, y - 8.5, w, 17.0], hex(RED), 8.5, 0, 0.0, None);
        pen.text(x, y - 7.8, &t, None, Look { size: 11.0, bold: true, side: Side::Centre, ..Look::default() }, WHITE, 1.0);
    }
    /// Somebody is here now.
    pub(super) fn lamp(&self, pen: &mut Pen, at: [f32; 2], r: f32, on: [f32; 4]) { self.lamp_of(pen, at, r, on, false) }
    /// …or does not want to be disturbed.
    pub(super) fn lamp_of(&self, pen: &mut Pen, [x, y]: [f32; 2], r: f32, on: [f32; 4], busy: bool) { let o = r + 2.0; pen.flat([x - o, y - o, o * 2.0, o * 2.0], on, o, 0, 0.0, None); pen.flat([x - r, y - r, r * 2.0, r * 2.0], if busy { hex(0xe5484d) } else { hex(0x1fbf5c) }, r, 0, 0.0, None); }
    /// How round a face is that is `s` large: a person's all the way, a crew's hardly, for it is a place.
    pub(super) fn round_of(&self, i: usize, s: f32) -> f32 { if self.house.rooms[i].crew { (s * 0.14).round() } else { s / 2.0 } }
    /// Somebody's face, or their first letter when they have not put one up. `on`: what it lies on, to show whether they are here.
    pub(super) fn portrait(&mut self, pen: &mut Pen, i: usize, [x, y]: [f32; 2], s: f32, on: Option<[f32; 4]>) {
        let r = &self.house.rooms[i]; let (none, here) = (r.face.is_empty(), r.here && i != 0 && !r.crew); let round = self.round_of(i, s);
        if none { let c = self.tone(); let t = self.initial(i); pen.flat([x, y, s, s], c.line, round, 0, 0.0, None); pen.text(x + s / 2.0, y + s / 2.0 - s * 0.32, &t, None, Look { size: s * 0.45, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); }
        else { let c = self.tone(); pen.flat([x, y, s, s], c.lift, round, 0, 0.0, None); let p = self.face(i); pen.art([x, y, s, s], p, None, round, Fix::default(), None, None); pen.flat([x, y, s, s], [c.ink[0], c.ink[1], c.ink[2], 0.14], round, 0, 1.0, None); }
        if here && let Some(on) = on { let r = (s * 0.13).clamp(3.5, 6.0); let busy = self.house.rooms[i].busy; self.lamp_of(pen, [x + s - r, y + s - r], r, on, busy); }
    }
    /// Whoever a conversation is with: one face, or two of them.
    pub(super) fn crowd(&mut self, pen: &mut Pen, to: To, [x, y]: [f32; 2], s: f32, on: [f32; 4]) {
        match to {
            To::One(i) => self.worn_face(pen, i, [x, y], s, Some(on)), To::Under(_) => if let Some(i) = self.host(to) { self.worn_face(pen, i, [x, y], s, Some(on)); },
            To::Many(g) if !self.house.groups[g].crew.is_empty() => if let Some(i) = self.house.find(&self.house.groups[g].crew.clone()) { self.worn_face(pen, i, [x, y], s, Some(on)); },
            // (a picture somebody gave it is what everybody knows it by)
            To::Many(g) if !self.house.groups[g].face.is_empty() => { let k = self.house.groups[g].face.clone(); let p = self.pic(&k); let c = self.tone(); pen.flat([x, y, s, s], c.lift, s / 2.0, 0, 0.0, None); pen.art([x, y, s, s], p, None, s / 2.0, Fix::default(), None, None); pen.flat([x, y, s, s], [c.ink[0], c.ink[1], c.ink[2], 0.14], s / 2.0, 0, 1.0, None); }
            // (a room nobody has come into yet)
            To::Many(_) if self.nobody_in(to).is_some() => { let c = self.tone(); pen.flat([x, y, s, s], c.lift, s / 2.0, 0, 0.0, None); pen.icon([x + s / 2.0, y + s / 2.0], icons::NUMBER, (s * 0.5).round(), c.ink, 1.0); }
            To::Many(g) => { let who: Vec<usize> = self.house.groups[g].who.iter().filter_map(|w| self.house.find(w)).take(2).collect(); if let [i] = who[..] { return self.portrait(pen, i, [x, y], s, Some(on)); } let k = s * 0.68; for (n, i) in who.iter().enumerate() { let d = if n == 0 { 0.0 } else { s - k }; pen.flat([x + d - 2.0, y + d - 2.0, k + 4.0, k + 4.0], on, k / 2.0 + 2.0, 0, 0.0, None); self.portrait(pen, *i, [x + d, y + d], k, None); } }
        }
    }
    /// One line of the app's own type, no wider than `at[2]`. Gives back how wide it came out.
    pub(super) fn label(&self, pen: &mut Pen, at: [f32; 3], t: &str, size: f32, bold: bool, ink: [f32; 3]) -> f32 { let look = Look { size, bold, ..Look::default() }; let t = self.fit(pen, t, look, at[2]); pen.text(at[0], at[1], &t, None, look, ink, 1.0)[0] }
    pub(super) fn long(&self, pen: &mut Pen, t: &str, size: f32, bold: bool) -> f32 { pen.kit.ty.measure(t, None, Look { size, bold, ..Look::default() }).0 }
    /// As much of a line as there is room for.
    pub(super) fn fit(&self, pen: &mut Pen, t: &str, look: Look, w: f32) -> String { let t = if t.contains('\n') { t.replace('\n', " ") } else { t.into() }; pen.kit.ty.cut(&t, None, Look { max: w.max(20.0), ..look }, 1).unwrap_or(t) }
    /// Is that where the shell's own field lies, or will as soon as somebody types?
    pub(super) fn typed_here(&self, id: &str) -> bool { let mine = self.live == id || (self.live.is_empty() && self.first.is_none()); #[cfg(any(test, feature = "trial"))] let mine = mine && !suit::trial::bare(); mine }
    /// Somewhere to type: what stands in it, or what it is for. The one in use is the shell's own field, laid in the same place.
    pub(super) fn slot(&mut self, pen: &mut Pen, s: Slot) {
        let c = self.tone(); let [x, y, w, h] = s.at; let text = self.text(s.id); let mine = self.typed_here(s.id); let look = Look { size: s.size, max: if s.lines { w } else { f32::INFINITY }, ..Look::default() };
        if text.is_empty() { let y = if s.lines { y } else { y + h / 2.0 - s.size * 0.71 }; let t = self.fit(pen, s.hint, look, w); pen.text(x, y, &t, None, Look { max: f32::INFINITY, ..look }, c.soft, 1.0); }
        else if !mine { let t = if s.secret { "•".repeat(text.chars().count()) } else { text.clone() }; let y = if s.lines { y } else { y + h / 2.0 - s.size * 0.71 }; let t = if s.lines { t } else { self.fit(pen, &t, look, w) }; pen.text(x, y, &t, None, look, c.ink, 1.0); }
        if self.hints.get(s.id).is_none_or(|h| h.0 != s.hint) { self.hints.insert(s.id, (s.hint.into(), s.secret)); }
        self.hot(pen, s.hit, Act::Type(s.id));
        let mut f = Field { id: s.id.into(), x, y, w, h, text, size: s.size, ink: c.ink, face: String::new(), lines: s.lines, secret: s.secret, ..Field::default() }; f.cut(pen.clip[1], pen.clip[3]); self.offer(s.id, f);
    }
}
