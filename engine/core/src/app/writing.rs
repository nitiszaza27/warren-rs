//! The window a post is written in (write.rs has what it stands on). The post hangs there as it will hang in the feed, painted by what
//! paints it there (hang.rs), and the words are typed where they stand: there is no second picture of it that could be wrong.
use super::{hang::{self, Cut, Shown, Words}, post::PLATE, suit::{self, Suit}, write::{coming, Do, Make, FOOT, LONG, MOST, THUMB, TOP}, *};
use crate::{data::Half, words};

impl App {
    // ---- the window
    /// The post as it would be if it went out now.
    fn as_it_is(&mut self, m: &Make, text: &str) -> Post { let h = m.half(text.into()); let h = Half { hang: m.hang.clone(), ..h }; let hang = self.settled_hang(&h); let t = h.said(); Post { by: self.house.rooms[0].id.clone(), text: words::plain(&t), raw: words::kept(&t), photos: h.photos, hang, when: self.now(), ..Post::default() } }
    /// Making a post, or changing one: the post itself as it will hang, and one writes on it.
    pub(super) fn writing(&mut self, pen: &mut Pen, m: &Make, all: [f32; 4]) {
        let wide = self.wide(); let c = self.tone(); 
        // (as wide as the post will be; words alone need no more height than this, and with the first picture it grows, once)
        let to = if m.photos.is_empty() { 0.0 } else { 1.0 }; let big = { let s = self.quill.big.get_or_insert(Spring::at(to, 300.0)); s.to = to; s.x.clamp(0.0, 1.0) };
        let [x, y, w, h] = if wide { self.sheet_of(pen, all, hang::COLUMN + 48.0, 540.0 + 260.0 * big) } else { self.whole(pen, all) }; let text = self.text("caption"); let empty = m.photos.is_empty() && text.trim().is_empty(); let old = !m.of.is_empty();
        // (on its side, over a keyboard, there is no room for what this is called)
        let head = if h < 250.0 { 0.0 } else { TOP }; let foot = y + h - FOOT; let typing = self.live == "caption" && self.quill.ready;
        if head > 0.0 { let l = if wide { x + 24.0 } else { self.left() }; let cy = y + TOP / 2.0; let mut end = x + w - 14.0; if wide { self.knob(pen, [x + w - 30.0, cy], icons::CLOSE, 22.0, c.soft, Act::Shut); end -= 36.0; } else { self.knob(pen, [l + 9.0, cy], icons::CLOSE, 23.0, c.ink, Act::Shut); }
            let changed = old && self.differs(m, &text); if changed || !old && !empty { let t = self.tr(if old { "เอาแบบเดิม" } else { "พักไว้ก่อน" }); let bw = self.long(pen, t, 13.0, true) + 26.0; self.button(pen, [end - bw, cy - 15.0, bw, 30.0], t, false, true, Act::Afresh); end -= bw + 10.0; }
            let l = if wide { l } else { l + 34.0 }; let t = self.tr(if old { "แก้โพสต์" } else { "โพสต์ใหม่" }); self.label(pen, [l, cy - 12.5, end - l], t, 18.0, true, c.ink); }
        // what it is made of, unless something is being written: then there is only that
        let low = self.keys > 120.0 && !wide || h < 420.0; let n = m.photos.len(); let cols = ((w - 28.0 + 8.0) / (THUMB + 8.0)).floor().max(1.0) as usize; let cells = n + usize::from(n < MOST); let strip = if n > 1 && !low && !self.shelf.open { cells.div_ceil(cols) as f32 * (THUMB + 8.0) + 12.0 } else { 0.0 };
        let floor = self.shelf_of(pen, None, "caption", None, [x, w], foot, y + head).min(foot - strip); let own = self.dressy(0); let (cx, cw) = if wide { (x + 24.0, w - 48.0) } else { (x, w) };
        // (why it was not taken stands still over it: what was written may have gone further down than that)
        let why = m.why.map(|t| self.tr(t)); let look = Look { size: 13.5, bold: true, max: cw - 32.0, ..Look::default() }; let wh = why.map_or(0.0, |t| pen.kit.ty.measure(t, None, look).1 + 14.0); if let Some(t) = why { pen.text(cx + 16.0, y + head + 8.0, t, None, look, chats::clear(chats::hex3(bar::RED), c.paper), 1.0); }
        let from = y + head + wh; let view = [x, from, w, floor - from]; let clip = suit::held(pen, view); self.hot(pen, view, Act::Pane(Pane::Over));
        // the post, in the frame it will have
        let hint = self.tr(if n == 0 { "วันนี้มีอะไรมาเล่า" } else { "เล่าหน่อยว่ารูปอะไร" }); let bare = text.trim().is_empty(); let mut p = self.as_it_is(m, &text); if bare { p.text = hint.into(); } else if typing && text.ends_with('\n') { let more = format!("{}.", "\n".repeat(text.chars().rev().take_while(|c| *c == '\n').count())); p.text.push_str(&more); if !p.raw.is_empty() { p.raw.push_str(&more); } } let pics: Vec<Pic> = m.photos.iter().map(|k| if coming(k) { Pic::None } else { self.pic(k) }).collect();
        let s = Shown { who: 0, own: own.as_ref(), post: &p, pics: &pics, page: false, k: None, acts: &[], there: None, words: if bare { Words::Pale } else if typing && !m.ask { Words::Room } else { Words::All } }; let g = self.hung_as(pen, &s, cw, PLATE); let mut page = self.page_of(pen, &g, own.as_ref());
        // (a line that was only just begun has nothing on it, and has to be there all the same)
        let way = words::typed_in(self.hand(None), &text); let plain = self.hand(None).is_empty() || self.house.quiet == 2; let set = Look { size: if plain { page.look.size } else { (page.look.size * way.k * 2.0).round() / 2.0 }, bold: if plain { page.look.bold } else { way.bold }, lead: if plain { page.look.lead } else { way.lead }, ..page.look }; let face = way.face.filter(|_| !plain).or(page.face); if typing { let t = if text.is_empty() || text.ends_with('\n') { format!("{text}.") } else { text.clone() }; page.at[3] = page.at[3].max(pen.kit.ty.measure(&t, face, set).1); } let ink = if plain { page.ink } else { self.typed_ink(pen, &p.raw, page.ink, way.ink) };
        let fx = cx + ((cw - g.frame[0]) / 2.0).max(0.0).round();
        let tall = g.frame[1];
        // there may be more of it than the feed has room for: that is said, and so is what waits from before
        let lines = if n == 0 { 12 } else { hang::LINES }; let more = !bare && page.at[3] > (lines as f32 + 0.5) * page.look.size * page.look.lead; let aside = if empty && !old { self.asides() } else { vec![] }; let after = if more { 30.0 } else { 0.0 } + if empty && wide { 34.0 } else { 0.0 } + if aside.is_empty() { 0.0 } else { 44.0 + aside.len() as f32 * 62.0 };
        // the line one writes on stays in sight, whatever the keyboard does
        let end = 10.0 + tall + after + 16.0 - view[3]; self.roll(Pane::Over, end); let eye = (text.len(), (self.keys + view[3] * 3.0 + page.at[1] * 7.0) as i32, self.quill.caret.map_or(-1, |c| c[1] as i32)); if typing && self.quill.eye != eye { self.quill.eye = eye; let [a, b] = self.quill.caret.filter(|_| self.typing).unwrap_or([page.at[3] - page.look.size * page.look.lead, page.at[3]]); let at = 10.0 + page.at[1]; let r = self.rolls.entry(Pane::Over).or_default(); r[0] = r[0].max(at + b + 16.0 - view[3]).min(at + a - 8.0).clamp(0.0, r[1]); }
        let top = view[1] - self.rolled(Pane::Over); let fy = (top + 10.0).round();
        let name = self.tr("คุณ").to_string(); let when = match self.house.posts.iter().find(|p| old && p.id == m.of) { Some(p) => self.ago(p.when), None => self.tr("ตอนนี้").to_string() }; let n0 = self.hits.len(); self.hang_it(pen, &s, &g, [fx, fy], [&name, &when], Some(([if wide { fx } else { fx + 12.0 }, if wide { g.frame[0] } else { cw - 24.0 }], self.now())), false);
        // (nothing on it leads anywhere yet; what moves can be heard)
        let new = self.hits.split_off(n0); self.hits.extend(new.into_iter().filter(|h| h.act == Act::Loud));
        let places = g.photos(); for (k, key) in m.photos.iter().enumerate() { let Some(r) = places.get(k) else { break }; let r = [fx + r[0], fy + r[1], r[2], r[3]]; if coming(key) { self.soon(pen, r, self.quill.films.contains(key)); } if n == 1 { /* (a clip says in that corner how long it is) */ let low = clip::film(key).is_some(); self.off(pen, [r[0] + r[2] - 22.0, if low { r[1] + r[3] - 22.0 } else { r[1] + if g.cut == Cut::Bare { 74.0 } else { 22.0 } }], 0); } }
        let plate = [fx + g.side.max(8.0), fy + g.frame[1] - PLATE + 9.0, g.frame[0] - g.side.max(8.0) * 2.0, PLATE - 18.0]; self.ways(pen, own.as_ref(), plate, (&pics, g.cut));
        let r = [fx + page.at[0], fy + page.at[1], page.at[2], page.at[3]]; let hit = [fx + page.hit[0], fy + page.hit[1], page.hit[2], page.hit[3]]; if self.hints.get("caption").is_none_or(|h| h.0 != hint) { self.hints.insert("caption", (hint.into(), false)); } self.hot(pen, hit, Act::Type("caption"));
        // the field they are typed in, laid exactly over where they stand (and out of sight while a list lies there, so that the keyboard stays). Until it is there they are painted, with everything a field of the system's cannot show
        if typing { self.offer("caption", Field { id: "caption".into(), x: r[0], y: r[1], w: r[2], h: r[3], text: text.clone(), size: set.size, ink, face: face.unwrap_or_default().into(), bold: set.bold, lead: set.lead, latin: if plain || way.latin == 1.0 { 0.0 } else { way.latin }, night: c.ink[0] > 0.5, lines: true, page: true, band: [view[1], if m.ask { view[1] } else { floor }], ..Field::default() }); }
        let mut at = fy + tall + 8.0; if more { let t = self.tr(if n == 0 { "ในหน้าแรกเห็น 12 บรรทัดแรก ที่เหลือกดเข้าไปอ่าน" } else { "ในหน้าแรกเห็น 4 บรรทัดแรก ที่เหลือกดเข้าไปอ่าน" }); self.label(pen, [cx + 16.0, at + 2.0, cw - 32.0], t, 13.0, false, c.soft); at += 30.0; } if empty && wide { let t = self.tr("ลากรูปหรือคลิปมาวางได้เลย"); pen.text(cx + cw / 2.0, at + 8.0, t, None, Look { size: 13.5, side: Side::Centre, ..Look::default() }, c.soft, 1.0); at += 34.0; }
        if !aside.is_empty() { self.put_there(pen, &aside, [if wide { fx } else { cx + 14.0 }, at, if wide { g.frame[0] } else { cw - 28.0 }]); }
        pen.clip = clip; self.quill.cells.clear(); if strip > 0.0 { self.strip(pen, m, [x + 14.0, foot - strip + 4.0], cols); }
        self.make_foot(pen, m, [x, foot, w], if old { "บันทึก" } else { "โพสต์" }, !empty, LONG); self.who_list(pen, m, [x, w], foot, y + head);
    }
    /// On the plate of the frame, where later one answers: the ways it can hang, when there is more than one. Else what will be there, still faint.
    fn ways(&mut self, pen: &mut Pen, own: Option<&Suit>, [x, y, w, h]: [f32; 4], (pics, now): (&[Pic], Cut)) {
        let shape = pics.first().map_or(1.0, |p| (pen.ratio)(*p)); let mut can: Vec<(Cut, &'static str, u8)> = vec![(Cut::Frame, "ในกรอบ", 0)]; if own.is_some() { match pics.len() { 1 => { if shape < 1.9 { can.push((Cut::Bare, "เต็มขอบ", 1)); } if shape < 0.98 { can.push((Cut::Aside, "คู่กับคำ", 3)); } } 2..=4 => can.push((Cut::Pile, "โยนไว้", 2)), _ => {} } }
        self.within(own, |a| {
            let c = a.tone(); if can.len() < 2 { match own { Some(s) => a.tab(pen, s, [x, y, w, h]), None => pen.flat([x, y, w, h], c.lift, h / 2.0, 0, 0.0, None) } let was = pen.op; pen.op *= 0.4; pen.icon([x + 24.0, y + h / 2.0], icons::HEART_LINE, 23.0, c.ink, 1.0); pen.icon([x + 62.0, y + h / 2.0], icons::TALK, 18.0, c.soft, 1.0); pen.op = was; return; }
            if let Some(s) = own { a.tab(pen, s, [x, y, w, h]); } let part = ((w - 8.0) / can.len() as f32).floor();
            for (n, (cut, t, id)) in can.into_iter().enumerate() { let r = [x + 4.0 + n as f32 * part, y + 4.0, part, h - 8.0]; let on = cut == now; if on { pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.13], 6.0, 0, 0.0, None); } else { a.glow(pen, r, 6.0); } let again = on && cut == Cut::Pile; let look = Look { size: 13.5, bold: on, ..Look::default() }; let t = a.tr(t); let t = a.fit(pen, t, look, part - if again { 40.0 } else { 12.0 }); let tw = pen.kit.ty.measure(&t, None, look).0; let l = r[0] + (part - tw - if again { 22.0 } else { 0.0 }) / 2.0; pen.text(l, y + h / 2.0 - 9.6, &t, None, look, if on { c.ink } else { c.soft }, 1.0); if again { pen.icon([l + tw + 14.0, y + h / 2.0], icons::REDO, 15.0, c.ink, 1.0); } a.hot(pen, [r[0], y - 4.0, part, h + 8.0], Act::Write(Do::Hang(id))); }
        });
    }
}
