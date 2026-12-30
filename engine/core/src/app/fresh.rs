//! The first minutes of a crew, when nobody is in it but you: nothing hangs on its board, nobody has said anything, and none of your friends know of it.
//! What is missing is seen as the place it will have, in the crew's own cloth, and every one of those places is what puts something there. Friends are asked
//! in from here with one press each: the link goes to them in your chat with them. All of it is gone as soon as there is something real in its stead.
use super::{account::About, alone::Spot, crews::{Do, Part}, leads::Lead, stand::{End, Stands}, suit::Suit, *};

/// How many friends stand there to be asked; the rest are behind the invitation itself.
pub(super) const FRIENDS: usize = 6;

impl App {
    /// Nothing hangs on the board yet: a picture's place, a story's, and a line to write on. Gives back where that ends.
    pub(super) fn bare_board(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let gap = if w > 480.0 { 16.0 } else { 10.0 }; let high = if w > 480.0 { 330.0 } else { (w * 0.62).round() }; self.bare_frames(pen, k, s, [x, y, w, high], gap); let mut at = y;
        at += high + gap; let id = self.house.crews[k].id.clone(); let r = [x, at, w, 60.0]; self.box_to_press(pen, s, r, 30.0); self.worn_face(pen, 0, [x + 14.0, at + 12.0], 36.0, Some(c.paper)); let t = self.house.half.get(&format!("board {id}")).filter(|h| !h.text.trim().is_empty()).map_or(self.tr("เขียนอะไรให้แก๊งอ่าน").to_string(), |h| format!("{}{}", self.tr("ร่าง: "), h.text.replace('\n', " "))); self.label(pen, [x + 62.0, at + 19.0, w - 80.0], &t, 15.0, false, c.soft); self.hot(pen, r, Act::Crew(Do::Post(k))); at += 60.0;
        at + 26.0
    }
    /// The two frames by themselves: whatever is in them is still to come.
    fn bare_frames(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w, high]: [f32; 4], gap: f32) {
        let Some(i) = self.crew_room(k) else { return }; let c = self.tone(); let big = ((w - gap) * 0.62).round();
        for (r, sign, name, act) in [([x, y, big, high], icons::IMAGE, "รูปแรก", Act::Write(write::Do::Board(k))), ([x + big + gap, y, w - big - gap, high], icons::ADD, "สตอรี่แรก", Act::Crew(Do::Tell(k)))] {
            let name = self.tr(name); let own = s.is_some(); self.piece(pen, i, r, name, true, |a, pen, q, round| { let p = c.paper; pen.flat(q, p, round, 0, 0.0, None); if own { let was = pen.op; pen.op *= 0.3; a.weave(pen, &a.suit(i), q, r, 1.0, 0.0); pen.op = was; } let z = (q[2] * 0.3).clamp(40.0, 64.0); let m = [q[0] + q[2] / 2.0, q[1] + q[3] / 2.0]; pen.flat([m[0] - z / 2.0, m[1] - z / 2.0, z, z], bar::solid(c.ink), z / 2.0, 0, 0.0, None); pen.icon(m, sign, z * 0.46, [p[0], p[1], p[2]], 1.0); }); self.hot(pen, r, act);
        }
    }
    /// What hung on its board last, small, one beside the other, for where a crew stands among others of yours. Nothing there yet: the frames that wait. `y` `None`: only how high that is.
    pub(super) fn lately_hung(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, w]: [f32; 2], y: Option<f32>) -> f32 {
        let (gap, high) = if w > 480.0 { (12.0, 216.0) } else { (8.0, 172.0) }; let id = self.house.crews[k].id.clone(); let mut v: Vec<(usize, usize)> = (0..self.house.posts.len()).filter(|p| self.house.posts[*p].crew == id).filter_map(|p| Some((p, self.house.find(&self.house.posts[p].by).filter(|i| self.house.rooms[*i].bond != Bond::Blocked)?))).collect(); v.sort_by_key(|p| -self.house.posts[p.0].when);
        if v.is_empty() { let bare = self.may_tell(k) && self.crew_may(k, "post") && (!self.net.on() || self.den.seen.contains(&k)); if bare && let Some(y) = y { let part = if w > 980.0 { 620.0 } else { w }; self.bare_frames(pen, k, s, [x, y, part, high], gap); if part < w { self.ask_friends(pen, k, s, [x + part + 24.0, y, w - part - 24.0], 2); } } return if bare { high } else { 0.0 }; }
        let Some(y) = y else { return high }; let n = ((w + gap) / (high * 0.82 + gap)).floor().max(2.0); let cw = ((w - gap * (n - 1.0)) / n).floor(); v.truncate(n as usize); for (at, (p, i)) in v.into_iter().enumerate() { let r = [x + at as f32 * (cw + gap), y, cw, high]; let post = self.house.posts[p].clone(); let name = self.name(i);
            self.piece(pen, i, r, &name, true, |a, pen, q, round| { if let Some(key) = post.photos.first() { let p = a.pic(key); pen.flat(q, [0.09, 0.09, 0.1, 1.0], round, 0, 0.0, None); let u = pen.crop(p, q[2], q[3]); pen.art(q, p, Some(u), round, Fix::default(), None, None); return; }
                let own = a.dressy(i); a.within(own.as_ref(), |a| { let c = a.tone(); pen.flat(q, c.paper, round, 0, 0.0, None); let look = Look { size: 14.0, lead: 1.4, max: q[2] - 20.0, ..Look::default() }; let lines = ((q[3] - 20.0) / 21.0).floor().max(1.0) as usize; let t = pen.kit.ty.cut(&post.text, None, look, lines).unwrap_or(post.text.clone()); let h = pen.kit.ty.measure(&t, None, look).1; pen.text(q[0] + 10.0, q[1] + (q[3] - h) / 2.0, &t, None, look, c.ink, 1.0); }); }); self.hot(pen, r, Act::Post(p)); } high
    }
    /// Whoever of your friends could be in it, while you are alone there. Gives back how high they are.
    pub(super) fn ask_friends(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3], most: usize) -> f32 {
        if self.house.crews[k].many > 1 || !self.crew_may(k, "invite") { return 0.0; } let mut v: Vec<usize> = self.receivers(About::Crew(k)).into_iter().filter_map(|t| if let To::One(i) = t { Some(i) } else { None }).collect(); if v.is_empty() { return self.what_they_get(pen, k, s, [x, y, w]); } let more = v.len() > most && most == FRIENDS; v.truncate(most);
        let t = self.tr("ชวนเพื่อนเข้ามา"); self.on_wall_big(pen, s, t, [x, y, w]); let mut at = y + 40.0; let cols = if w > 520.0 && v.len() > 1 { 2 } else { 1 }; let gap = 10.0; let cw = ((w - gap * (cols - 1) as f32) / cols as f32).floor();
        // (each on their own plate, on the app's own ground and not in the crew's: they are not in it)
        let skin = self.skin.take(); for (n, i) in v.iter().enumerate() { let r = [x + (n % cols) as f32 * (cw + gap), at + (n / cols) as f32 * 74.0, cw, 64.0]; let done = self.den.asked.contains(&(k, *i)); let line = self.standing(*i); let t = self.tr(if done { "ชวนแล้ว" } else { "ชวนมา" }); self.stand(pen, To::One(*i), r, Stands { line: &line, end: End::Word(t, !done, if done { Act::Open(To::One(*i)) } else { Act::Crew(Do::Ask(k, *i)) }), act: Some(Act::Who(*i)), ..Stands::default() }); } self.skin = skin;
        at += v.len().div_ceil(cols) as f32 * 74.0; if more { let t = self.tr("ชวนคนอื่นอีก"); let bw = self.long(pen, t, 14.5, true) + 40.0; self.button(pen, [x, at + 2.0, bw, 42.0], t, false, true, Act::Crew(Do::Part(k, Part::Invite))); at += 52.0; } at - y + 8.0
    }
    /// Nobody to ask in here: the link goes out by itself, and this is how it lies before whoever gets it. Gives back how high that is.
    fn what_they_get(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3]) -> f32 {
        if !self.net.on() { return 0.0; } let Some(i) = self.crew_room(k) else { return 0.0 }; let act = Act::Crew(Do::Part(k, Part::Invite)); let t = self.tr("ส่งลิงก์ไป เขาจะเห็นแบบนี้"); self.on_wall_big(pen, s, t, [x, y, w]); let at = y + 42.0;
        let l = Lead::Crew { id: self.house.rooms[i].id.clone(), many: self.house.crews[k].many.max(1), at: 0 }; let spot = Spot::Room(i); let [cw, ch] = self.lead_box(pen, &l, w, s, spot); self.lead_card(pen, &l, [x, at, cw, ch], s, spot); if let Some(h) = self.hits.last_mut() { h.act = act; }
        let t = self.tr("ส่งลิงก์ชวน"); let bw = self.long(pen, t, 14.5, true) + 44.0; let beside = cw + 16.0 + bw <= w; let b = if beside { [x + cw + 16.0, at + (ch - 44.0) / 2.0, bw, 44.0] } else { [x, at + ch + 12.0, cw, 44.0] }; self.button(pen, b, t, true, true, act); if beside { 42.0 + ch + 8.0 } else { 42.0 + ch + 12.0 + 44.0 + 8.0 }
    }
    /// A heading on whatever the crew has on its walls.
    fn on_wall_big(&mut self, pen: &mut Pen, s: Option<&Suit>, t: &str, [x, y, w]: [f32; 3]) { let c = self.tone(); if let Some(s) = s { let tw = self.long(pen, t, 16.0, true).min(w - 24.0); self.tab(pen, s, [x, y, tw + 24.0, 32.0]); } self.label(pen, [x + if s.is_some() { 12.0 } else { 2.0 }, y + 5.5, w - 24.0], t, 16.0, true, c.ink); }
    /// A friend is asked in: the link goes to them in your chat. Where there is none yet it is made first, and goes as soon as it is there.
    pub(super) fn ask_into(&mut self, c: usize, i: usize) {
        if self.den.asked.contains(&(c, i)) { return; } self.den.asked.push((c, i)); self.asks.push(Ask::Tick); if let Some((_, url)) = self.den.link.clone().filter(|l| l.0 == c) { return self.utter(To::One(i), url, None, None); }
        let first = self.den.owed.is_empty(); self.den.owed.push((c, i)); if first { self.net_way_in(c); }
    }
    /// The link came, or it did not: then nobody was asked.
    pub(super) fn asked_into(&mut self, c: usize) { let (now, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.den.owed).into_iter().partition(|o| o.0 == c); self.den.owed = rest; let url = self.den.link.clone().filter(|l| l.0 == c); for o in &now { match &url { Some((_, url)) => self.utter(To::One(o.1), url.clone(), None, None), None => self.den.asked.retain(|a| a != o) } } if url.is_none() && !now.is_empty() { self.tell("ชวนไม่สำเร็จ ลองอีกครั้ง"); } }
}
