//! What somebody has: their photos, what they wrote, what others wrote in their guestbook, and what they posted on one day.
//! Every link on a page of an older web that promised one of these opens here, in the style of whoever it is about.
use super::{bar::Slot, over::Over, play::Deed, suit, *};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shelf { /// the friends of theirs that may be seen
    Friends, Pics, Words, Book, /// counted from 1970
    Day(i64) }
/// Something written: whose post it is, or words that stand on the page itself.
enum Bit { Post(usize), Page { head: String, text: String } }

impl App {
    /// Their posts; of yours also those that are not on your page (they are paler).
    fn on_shelf(&self, i: usize) -> Vec<usize> { if i == 0 { self.posts_by(0) } else { self.posts_of(i) } }
    /// Every photo of theirs, the newest first: from posts, then those that hang on their page.
    fn pics_of(&self, i: usize) -> Vec<(String, Option<usize>)> {
        let mut v: Vec<(String, Option<usize>)> = vec![]; for k in self.on_shelf(i) { for p in &self.house.posts[k].photos { v.push((p.clone(), Some(k))); } }
        let e = self.house.rooms[i].era.as_ref(); if let Some(b) = self.worn(i) { for d in &b.draw { if let crate::board::What::Art { id: Some(id), a, .. } = &d.what && !id.starts_with("f-") { let k = match e.and_then(|e| e.photos.get(id)) { Some(k) => k.clone(), None if !self.born(i) => if id == "me" { self.house.rooms[i].face.clone() } else { continue }, None => format!("era/{}", b.art[*a].0) }; if !k.is_empty() && !v.iter().any(|x| x.0 == k) { v.push((k, None)); } } } }
        // and those they stuck on it themselves
        for t in e.iter().flat_map(|e| &e.things).filter(|t| matches!(t.kind, warren_page::Kind::Photo | warren_page::Kind::Gif) && !t.photo.is_empty()) { if !v.iter().any(|x| x.0 == t.photo) { v.push((t.photo.clone(), None)); } } v
    }
    #[cfg(test)] pub(super) fn reads(&self, i: usize) -> Vec<String> { self.words_by(i).into_iter().map(|b| match b { Bit::Post(k) => self.house.posts[k].text.clone(), Bit::Page { text, .. } => text }).collect() }
    fn words_by(&self, i: usize) -> Vec<Bit> {
        let mut v: Vec<Bit> = self.on_shelf(i).into_iter().filter(|k| !self.house.posts[*k].text.is_empty()).map(Bit::Post).collect();
        // what they wrote on the page itself, not what the page came with
        let has = |id: &str| self.worn(i).is_some_and(|b| b.words.iter().any(|w| w.id == id)) && (self.born(i) || self.house.rooms[i].era.as_ref().is_some_and(|e| e.words.contains_key(id)));
        for (head, text) in [("", "b1"), ("", "b2"), ("", "b3"), ("poemname", "poem"), ("diary", "about"), ("", "post"), ("", "quote"), ("hello", "about"), ("", "more"), ("", "about2")] {
            if !has(text) || (!head.is_empty() && !has(head)) { continue; } let t = self.words_of(i, text); if t.trim().is_empty() || v.iter().any(|b| matches!(b, Bit::Page { text, .. } if *text == t)) { continue; } let head = if head.is_empty() { String::new() } else { self.words_of(i, head) }; v.push(Bit::Page { head, text: t });
        }
        if let Some(t) = self.web.read.map(|id| self.words_of(i, id)) && let Some(k) = v.iter().position(|b| matches!(b, Bit::Page { text, .. } if *text == t)) { v[..=k].rotate_right(1); } v
    }

    /// How many friends their page says they have.
    fn friends_of(&self, i: usize) -> usize { self.tells(i, "@friends").unwrap_or_else(|| self.words_of(i, "@friends")).chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0) }
    /// Whom of their friends you may see: those they chose to show first, then those who are yours too. Nobody you blocked.
    pub(super) fn mates(&self, i: usize) -> Vec<usize> { let you = (i != 0 && !self.real(i) && self.house.rooms[i].bond == Bond::Friend).then_some(0); { let r = &self.house.rooms[i]; let more = r.top.iter().skip(if i == 0 || r.chose == 0 { usize::MAX } else { r.chose as usize }).filter_map(|t| self.house.find(t)).filter(|k| *k != i); self.circle(i).into_iter().chain(more) }.filter(|k| *k != 0).chain(you).filter(|k| self.house.rooms[*k].bond != Bond::Blocked).collect() }
    pub(super) fn shelf(&mut self, pen: &mut Pen, i: usize, what: Shelf, all: [f32; 4]) {
        let wide = self.wide(); let s = self.dressy(i); let [x, y, w, h] = self.sheet_of(pen, all, if wide { 720.0 } else { all[2] }, if wide { (all[3] - 90.0).min(720.0) } else { all[3] - 40.0 }); let g = 8.0; let bar = [x + g, y + g, w - g * 2.0, 60.0]; let c = self.tone();
        // whose it is, on the bar they have over a conversation
        if let Some(s) = &s { self.head_of(pen, s, bar); suit::corners(pen, bar, 14.0, c.paper); }
        self.within(s.as_ref(), |a| {
            let c = a.tone(); a.portrait(pen, i, [bar[0] + 12.0, bar[1] + 11.0], 38.0, Some(c.paper)); let name = if i == 0 { a.tr("คุณ").to_string() } else { a.name(i) }; let at = [bar[0] + 62.0, bar[1] + 15.0, bar[2] - 120.0];
            match &s { Some(s) => { a.lettered(pen, s, &name, at, 22.0); } None => { a.label(pen, at, &name, 20.0, true, c.ink); } } a.knob(pen, [bar[0] + bar[2] - 28.0, bar[1] + 30.0], icons::CLOSE, 22.0, c.ink, Act::Shut);
        });
        let (pics, words, notes) = (self.pics_of(i), self.words_by(i), self.book(i).cloned().collect::<Vec<_>>()); let mut top = bar[1] + bar[3] + 10.0;
        // four things to look at; a day is a fifth, and there is a way back to the others
        let mates = self.mates(i); let all_of = self.friends_of(i).max(mates.len());
        let tabs = [(Shelf::Pics, "รูป", pics.len()), (Shelf::Words, "ที่เขียนไว้", words.len()), (Shelf::Book, "สมุดเยี่ยม", notes.len()), (Shelf::Friends, "เพื่อน", all_of)]; let tw = (w - 32.0) / 4.0; pen.flat([x + 16.0, top, w - 32.0, 44.0], c.lift, 22.0, 0, 0.0, None);
        for (n, (to, t, many)) in tabs.into_iter().enumerate() { let r = [x + 16.0 + n as f32 * tw, top, tw, 44.0]; let on = to == what; if on { pen.flat([r[0] + 3.0, r[1] + 3.0, tw - 6.0, 38.0], bar::solid(c.ink), 19.0, 0, 0.0, None); } else { self.glow(pen, r, 22.0); } let ink = if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }; let t = format!("{}  {many}", self.tr(t)); let look = Look { size: if wide { 14.5 } else { 13.0 }, bold: on, side: Side::Centre, ..Look::default() }; let t = self.fit(pen, &t, look, tw - 6.0); pen.text(r[0] + tw / 2.0, r[1] + 12.0, &t, None, look, ink, 1.0); self.hot(pen, r, if on { Act::Panel } else { Act::Do(Deed::Shelf(to)) }); }
        top += 54.0; let shut = self.house.rooms[i].away.book; let sign = what == Shelf::Book && !(shut && i != 0); let foot = y + h - if sign { 66.0 } else { 0.0 }; let (l, inner) = (x + 16.0, w - 32.0);
        self.hot(pen, [x, top, w, foot - top], Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, top, x + w, foot]); let slid = self.rolled(Pane::Over); let from = top + 4.0 - slid; let mut at = from; let mut none = None;
        // (on your own the way to more of it comes first)
        if i == 0 && (what == Shelf::Pics || what == Shelf::Words) { let r = [l, at, inner, 52.0]; pen.flat(r, c.lift, 26.0, 0, 0.0, None); self.glow(pen, r, 26.0); let pics = what == Shelf::Pics; pen.icon([l + 28.0, at + 26.0], if pics { icons::IMAGE } else { icons::PENCIL }, 21.0, c.ink, 1.0); let t = self.tr(if pics { "โพสต์รูปหรือคลิป" } else { "วันนี้มีอะไรมาเล่า" }); self.label(pen, [l + 52.0, at + 15.5, inner - 70.0], t, 15.0, false, c.ink); self.hot(pen, r, if pics { Act::Write(write::Do::Pick) } else { Act::NewPost }); at += 64.0; }
        // what of it nobody else sees, and where that is changed
        let off = match what { Shelf::Book => shut, Shelf::Pics | Shelf::Words => self.on_shelf(0).into_iter().any(|k| self.off_page(k)), _ => false };
        if i == 0 && off { let t = self.tr(if what == Shelf::Book { "คุณปิดสมุดเยี่ยมไว้ มีแค่คุณที่เห็น เปิดได้ในตั้งค่า" } else { "โพสต์สีจางไม่ได้อยู่บนหน้าคุณ เอากลับมาได้ในตั้งค่า" }); let h = pen.text(l, at + 2.0, t, None, Look { size: 13.5, lead: 1.42, max: inner, ..Look::default() }, c.soft, 1.0)[1]; self.hot(pen, [l - 4.0, at - 2.0, inner + 8.0, h + 8.0], Act::Set(settings::Set::Seen)); at += h + 14.0; }
        match what {
            Shelf::Pics => { let cols = if wide { 4 } else { 3 }; let gap = 8.0; let z = ((inner - gap * (cols - 1) as f32) / cols as f32).floor(); if pics.is_empty() { none = Some("ยังไม่มีรูป"); }
                for (n, (key, post)) in pics.iter().enumerate() { let r = [l + (n % cols) as f32 * (z + gap), at + (n / cols) as f32 * (z + gap), z, z]; if r[1] > foot || r[1] + z < top { continue; } let p = self.pic(key); let was = pen.op; if post.is_some_and(|k| self.off_page(k)) { pen.op *= 0.4; } self.framed(pen, i, r, p, 8.0); pen.op = was; let act = match (post, p) { (Some(k), _) => Act::Post(*k), (None, Pic::Photo(n)) => Act::Peek(n), _ => continue }; self.hot(pen, r, act); } at += pics.len().div_ceil(cols) as f32 * (z + gap); }
            Shelf::Friends => {
                // the server tells whom they chose to show, whom you share with them, and how many there are: never all of their names
                if mates.is_empty() { none = Some(if all_of == 0 && !self.shows_nobody(i) { "ยังไม่มีเพื่อน" } else { "ไม่ได้เลือกเพื่อนคนไหนมาโชว์" }); } else if mates.len() < all_of { let t = self.tr(if self.visitor(i) { "เห็นได้เฉพาะเพื่อนที่เลือกโชว์ไว้" } else { "เห็นได้เฉพาะเพื่อนที่เลือกโชว์ไว้ กับคนที่เป็นเพื่อนกับคุณด้วย" }); at += pen.text(l, at + 2.0, t, None, Look { size: 13.5, max: inner, ..Look::default() }, c.soft, 1.0)[1] + 14.0; }
                for k in mates { let r = [l - 6.0, at - 4.0, inner + 12.0, 56.0]; self.glow(pen, r, 14.0); self.portrait(pen, k, [l, at + 1.0], 46.0, None); let name = if k == 0 { self.tr("คุณ").to_string() } else { self.name(k) }; let line = self.house.rooms[k].line.clone(); self.label(pen, [l + 60.0, at + if line.is_empty() { 14.0 } else { 4.0 }, inner - 64.0], &name, 15.5, true, c.ink); if !line.is_empty() { self.label(pen, [l + 60.0, at + 27.0, inner - 64.0], &line, 13.5, false, c.soft); } self.hot(pen, r, Act::Card(k)); at += 60.0; }
            }
            Shelf::Words => { if words.is_empty() { none = Some("ยังไม่ได้เขียนอะไร"); } for b in &words { let was = pen.op; if matches!(b, Bit::Post(k) if self.off_page(*k)) { pen.op *= 0.45; } at += self.written(pen, i, b, [l, at, inner]); pen.op = was; } }
            Shelf::Day(day) => { let had: Vec<usize> = self.on_shelf(i).into_iter().filter(|k| when::wall(self.house.posts[*k].when, self.tz).day == day).collect(); if let Some(k) = had.first() { let t = when::day(self.house.posts[*k].when, self.now(), self.tz, self.lang); self.label(pen, [l, at + 4.0, inner], &t, 17.0, true, c.ink); at += 40.0; } else { none = Some("วันนั้นไม่ได้โพสต์อะไร"); } for k in had { at += self.written(pen, i, &Bit::Post(k), [l, at, inner]); } }
            Shelf::Book => { if notes.is_empty() { let r = &self.house.rooms[i]; none = Some(if i != 0 && shut { "เขาปิดสมุดเยี่ยมไว้" } else if i != 0 && r.book_shut && r.bond != crate::data::Bond::Friend { "มีแต่เพื่อนที่อ่านสมุดเยี่ยมนี้ได้" } else { "ยังไม่มีใครเขียน เขียนคนแรกเลย" }); }
                for (row, n) in notes.iter().enumerate() { let k = self.house.find(&n.by); if i == 0 || k == Some(0) { self.knob(pen, [l + inner - 16.0, at + 12.0], icons::TRASH, 15.0, c.soft, Act::Do(Deed::Unsign(row))); } if k.is_some_and(|k| k != 0) { self.knob(pen, [l + inner - if i == 0 { 50.0 } else { 16.0 }, at + 12.0], icons::MORE, 16.0, c.soft, Act::Desk(account::Do::Open(account::Desk::More(account::About::Wall(i, row))))); } if let Some(k) = k { self.portrait(pen, k, [l, at + 2.0], 40.0, None); if k != 0 { self.hot(pen, [l - 2.0, at, 44.0, 44.0], Act::Card(k)); } } let name = k.map_or(String::new(), |k| if k == 0 { self.tr("คุณ").into() } else { self.name(k) }); let nw = self.label(pen, [l + 52.0, at, inner * 0.55], &name, 14.5, true, c.ink); let t = self.ago(n.when); pen.text(l + 60.0 + nw, at + 1.5, &t, None, Look { size: 12.5, ..Look::default() }, c.soft, 1.0); at += 21.0 + pen.text(l + 52.0, at + 21.0, &n.text, None, Look { size: 15.0, max: inner - 84.0, ..Look::default() }, c.ink, 1.0)[1].max(22.0); let a = account::About::Wall(i, row); if self.unsent(a).is_some() { at += 6.0; at += self.waiting_why(pen, a, Some([l + 52.0, at]), inner - 84.0); if self.waiting_row(pen, a, [l + 52.0, at - 8.0, inner - 84.0]) { at += 34.0; } } at += 16.0; } }
        }
        if let Some(t) = none { pen.text(x + w / 2.0, at + 26.0, self.tr(t), None, Look { size: 14.5, side: Side::Centre, ..Look::default() }, c.soft, 1.0); at += 60.0; }
        pen.clip = clip; self.roll(Pane::Over, at - from + 20.0 - (foot - top));
        if sign {
            pen.flat([x, foot, w, 1.0], c.line, 0.0, 0, 0.0, None); let f = [l, foot + 11.0, inner, 44.0]; if !self.may_sign(i) {
                // only friends write here: how to become one stands beside it
                let t = self.tr("เป็นเพื่อนกันก่อน ถึงจะเขียนได้"); let (b, _, act) = self.bonding(i); let can = matches!(act, Act::Add(_) | Act::Accept(_) | Act::Desk(account::Do::Open(account::Desk::Let(_)))); let b = self.tr(b); let bw = if can { self.long(pen, b, 14.0, true) + 34.0 } else { 0.0 }; self.label(pen, [l + 4.0, foot + 22.0, inner - bw - 12.0], t, 14.0, false, c.soft); if can { self.button(pen, [l + inner - bw, foot + 11.0, bw, 44.0], b, true, true, act); } return;
            }
            self.hot(pen, [x, foot, w, all[3] - foot], Act::Bar("sign")); pen.flat(f, c.lift, 22.0, 0, 0.0, None); let hint = self.tr("เขียนสมุดเยี่ยม"); self.slot(pen, Slot { id: "sign", at: [l + 18.0, foot + 21.0, inner - 72.0, 24.0], hit: [l, foot + 11.0, inner - 48.0, 44.0], hint, size: 15.0, lines: false, secret: false }); if !self.text("sign").trim().is_empty() { self.knob(pen, [l + inner - 24.0, foot + 33.0], icons::SEND, 20.0, c.ink, Act::Enter("sign")); }
        }
    }
    /// One thing they wrote. Gives back how high it is.
    fn written(&mut self, pen: &mut Pen, i: usize, b: &Bit, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let look = Look { size: 15.0, ..Look::default() };
        let h = match b {
            Bit::Post(k) => { let p = self.house.posts[*k].clone(); let pic = p.photos.first().map(|k| self.pic(k)); let tx = if pic.is_some() { 92.0 } else { 0.0 }; let look = Look { max: w - tx, ..look }; let t = pen.kit.ty.cut(&p.text, None, look, 5).unwrap_or(p.text.clone()); let th = if t.is_empty() { 0.0 } else { pen.text(x + tx, y + 2.0, &t, None, look, c.ink, 1.0)[1] + 5.0 }; let ago = self.ago(p.when); pen.text(x + tx, y + 2.0 + th, &ago, None, Look { size: 12.5, ..Look::default() }, c.soft, 1.0); if let Some(q) = pic { self.framed(pen, i, [x, y, 78.0, 78.0], q, 8.0); } let h = (th + 22.0).max(if pic.is_some() { 82.0 } else { 0.0 }); self.hot(pen, [x, y - 6.0, w, h + 12.0], Act::Post(*k)); h }
            Bit::Page { head, text } => { let mut at = y; if !head.is_empty() { at += pen.text(x, at, head, None, Look { size: 16.0, bold: true, max: w, ..Look::default() }, c.ink, 1.0)[1] + 3.0; } at += pen.text(x, at, text, None, Look { max: w, ..look }, c.ink, 1.0)[1]; at - y + 2.0 }
        };
        pen.flat([x, y + h + 11.0, w, 1.0], c.line, 0.0, 0, 0.0, None); h + 24.0
    }
    /// A photo that was opened from here goes back here.
    pub(super) fn goes_under(&mut self, new: &Over) { self.web.play.under = match (&self.over, new) { (Some(o @ Over::Shelf(..)), Over::Post(_) | Over::Peek(_)) => Some(o.clone()), _ => None }; }
}
