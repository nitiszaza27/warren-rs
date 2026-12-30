//! What a conversation can wear, and looking round in it: a field to type the word into one would type anywhere else (weirdcore, แฟน, "old web"), whom
//! they are for, and every look as it is, large enough to see what it is, with that word under it (suit/found.rs).
use super::{bar::{on, solid}, era::ERAS, suit::{corners, found::{self, For, PARTS}, held, Suit, LOOKS}, *};

/// One look to choose from: how wide, how high where there is room, and what lies between two of them.
const CARD: [f32; 3] = [116.0, 150.0, 12.0];

impl App {
    /// The looks there are to choose from, by their place in `LOOKS`. A group has no page of its own, and nothing that is made for two. (The rain is not offered since round 57. Whoever wears it keeps it.)
    fn offered(to: To) -> Vec<usize> { let many = matches!(to, To::Many(_)); (0..LOOKS.len()).filter(|k| LOOKS[*k] != "lofi" && !(many && (LOOKS[*k].is_empty() || found::of(LOOKS[*k]).is_some_and(|f| f.whom == [For::Two])))).collect() }
    pub(super) fn called(&self, k: usize) -> &'static str { match LOOKS[k] { "" => self.tr("ห้องของเขา"), "@me" => self.tr("ห้องของคุณ"), "plain" => self.tr("เรียบ"), y => ERAS.iter().find(|e| e.0 == y).map(|e| self.tr(e.1)).or(found::of(y).map(|f| f.word)).unwrap_or(y) } }
    /// The word it is looked for by, and what there is to see.
    fn worded(&self, k: usize) -> (&'static str, &'static str) { match found::of(LOOKS[k]) { Some(f) => (f.word, self.tr(f.line)), None => (self.called(k), self.tr(match LOOKS[k] { "" => "ตามที่เขาแต่งไว้", "@me" => "ตามที่คุณแต่งไว้", "plain" => "ไม่มีอะไรเลย", _ => "" })) } }
    /// Those that are shown now, the nearest to what is typed first.
    pub(super) fn dyes(&self, to: To) -> Vec<usize> { let all = Self::offered(to); let q = self.text("dye"); if !q.trim().is_empty() { return found::seek(&q, &all, |k| self.called(k)); } if self.part == For::All { return all; } let mut v: Vec<usize> = all.into_iter().filter(|k| found::of(LOOKS[*k]).is_some_and(|f| f.whom.contains(&self.part))).collect(); /* (what was made for them before what suits them as well) */ v.sort_by_key(|k| found::of(LOOKS[*k]).is_none_or(|f| f.whom[0] != self.part || f.whom.len() > 1)); v }
    /// Opened where the one it wears can be seen; or put away.
    pub(super) fn looks_open(&mut self) {
        self.owning = None; self.dyeing = !self.dyeing; self.shelf.open = false; self.texts.remove("dye"); self.part = For::All; let Some(to) = self.pop.or(self.chat).filter(|_| self.dyeing) else { return };
        let now = self.look_of(to); let n = Self::offered(to).iter().position(|k| LOOKS[*k] == now).map_or(0, |n| n + 1); self.rolls.insert(Pane::Dyes, [(n as f32 - 1.0).max(0.0) * (CARD[0] + CARD[2]), 1e6]);
    }
    /// Whoever was looking for one and has put them away writes in the conversation again.
    pub(super) fn dyes_on(&mut self) { if self.dyeing { return; } self.texts.remove("dye"); if self.live == "dye" { self.live = self.field_now(); self.asks.push(if self.wide() { Ask::Focus } else { Ask::Blur }); } }
    /// Return in the field: the first of them, if anything was typed.
    pub(super) fn dye_enter(&mut self) { if let Some(to) = self.pop.or(self.chat).filter(|_| !self.text("dye").trim().is_empty()) && let Some(k) = self.dyes(to).first().copied() { self.act(Act::Dye(to, k)); } self.asks.push(Ask::Blur); }

    /// All that, lying on the composer, whose top is `foot`; nothing of it goes over `roof`. Gives back its own top.
    pub(super) fn looks(&mut self, pen: &mut Pen, to: To, [x, w]: [f32; 2], foot: f32, roof: f32) -> f32 {
        if !self.dyeing || self.house.quiet == 2 { return foot; } let c = self.tone(); let now = self.look_of(to).to_string(); let mine = own::own(&now).is_some() || self.owning == Some(to); let row = if mine { 48.0 } else { 0.0 };
        // (over a phone's keyboard, in the small window and on a phone on its side there is less of it: first the cards are lower, then what stands under them goes, then whom they are for)
        let room = foot - roof; let parts = room > 250.0; let under = if room > 320.0 { 58.0 } else { 28.0 }; let top = 56.0 + if parts { 42.0 } else { 0.0 }; let (sw, gap) = (CARD[0], CARD[2]); let sh = (room - 64.0 - top - under - row - 10.0).clamp(54.0, CARD[1]); let h = top + sh + under + row + 10.0; let y = foot - h;
        pen.flat([x, y, w, h], c.paper, 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], c.line, 0.0, 0, 0.0, None); self.hot(pen, [x, y, w, h], Act::Panel); let clip = held(pen, [x, y, w, h]);
        self.finder(pen, "dye", "หาธีม เช่น weirdcore, แฟน, เศร้า", [x + 16.0, y + 10.0, (w - 32.0).min(460.0)]);
        let q = !self.text("dye").trim().is_empty(); if parts {
            let line = [x, y + 54.0, w, 42.0]; self.hot(pen, line, Act::Pane(Pane::Parts)); let look = Look { size: 13.5, bold: true, ..Look::default() }; let all: Vec<(For, &'static str)> = PARTS.iter().filter(|p| !matches!((to, p.0), (To::Many(_), For::Two) | (To::One(_), For::Crew))).map(|p| (p.0, self.tr(p.1))).collect();
            let wide: Vec<f32> = all.iter().map(|p| pen.kit.ty.measure(p.1, None, look).0.ceil() + 26.0).collect(); let slid = self.roll(Pane::Parts, wide.iter().sum::<f32>() + (wide.len() - 1) as f32 * 7.0 + 32.0 - w); let mut at = x + 16.0 - slid;
            for ((p, t), tw) in all.into_iter().zip(wide) { let on = !q && p == self.part; let r = [at, y + 58.0, tw, 33.0]; pen.flat(r, if on { solid(c.ink) } else { c.lift }, 16.5, 0, 0.0, None); self.glow(pen, r, 16.5); pen.text(at + 13.0, y + 65.0, t, None, look, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, [at - 3.0, y + 54.0, tw + 6.0, 42.0], Act::Looked(p)); at += tw + 7.0; }
        }
        let all = self.dyes(to); let y0 = y + top; let first = !q && self.part == For::All; self.hot(pen, [x, y0 - 4.0, w, h - top - row], Act::Pane(Pane::Dyes)); let none = all.is_empty(); let said = if none { 190.0 } else { 0.0 };
        let slid = self.roll(Pane::Dyes, (all.len() + 1) as f32 * (sw + gap) - gap + 32.0 + said - w); let place = |n: usize| [(x + 16.0 + said + n as f32 * (sw + gap) - slid).round(), y0, sw, sh];
        if none { let t = self.tr("ยังไม่มีธีมชื่อนี้ แต่แต่งเองจากรูปของคุณได้"); pen.text(x + 18.0 - slid, y0 + 6.0, t, None, Look { size: 14.0, max: said - 20.0, lead: 1.45, ..Look::default() }, c.soft, 1.0); }
        let name = |a: &mut App, pen: &mut Pen, r: [f32; 4], word: &str, line: &str, on: bool| {
            if on { pen.flat([r[0] - 4.0, r[1] - 4.0, sw + 8.0, sh + 8.0], solid(c.ink), 14.0, 0, 2.0, None); } else { a.glow(pen, r, 10.0); }
            let look = Look { size: 13.5, bold: true, ..Look::default() }; let t = a.fit(pen, word, look, sw); pen.text(r[0] + 1.0, r[1] + sh + 7.0, &t, None, look, c.ink, 1.0);
            if under > 30.0 { let look = Look { size: 11.5, max: sw + 4.0, lead: 1.3, ..Look::default() }; let t = pen.kit.ty.cut(line, None, look, 2).unwrap_or(line.into()); pen.text(r[0] + 1.0, r[1] + sh + 26.0, &t, None, look, c.soft, 1.0); }
        };
        // (what one makes oneself comes first; among those that were looked for, last)
        { let r = place(if first { 0 } else { all.len() }); self.own_sample(pen, to, r); if mine { self.own_row(pen, to, [x, y + h - row - 4.0, w]); } let (t, l) = (self.tr("แต่งเอง"), self.tr("รูปกับสีของคุณ")); name(self, pen, r, t, l, mine); self.hot(pen, [r[0] - gap / 2.0, r[1] - 6.0, sw + gap, sh + under], Act::Own(own::Do::Open(to))); }
        for (n, k) in all.into_iter().enumerate() {
            let r = place(n + usize::from(first)); if r[0] > x + w || r[0] + sw < x { continue; } let on = LOOKS[k] == now && !mine; let s = self.look_suit(to, LOOKS[k]); self.sample(pen, to, s.as_ref(), r, c.paper); pen.hush(r); /* (nobody said that) */
            let (word, line) = self.worded(k); name(self, pen, r, word, line, on); self.hot(pen, [r[0] - gap / 2.0, r[1] - 6.0, sw + gap, sh + under], Act::Dye(to, k));
        }
        pen.clip = clip; y
    }
    /// A conversation in one look, small, on `paper`: the place it is in, and two things said there in its letters.
    fn sample(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, r: [f32; 4], paper: [f32; 4]) {
        let [x, y, w, h] = r; let two = h > 84.0; let say = |a: &mut App, pen: &mut Pen, s: Option<&Suit>| for (t, me) in [("ถึงไหนแล้ว", false), ("ใกล้แล้ว", true)] {
            if !me && !two { continue; } let t = a.tr(t); let cl = s.map(|s| a.cloth(s)); let look = Look { size: 11.0, ..Look::default() }; let face = cl.as_ref().and_then(|c| c.face); let tw = pen.kit.ty.measure(t, face, look).0.ceil().min(w - 34.0); let b = [if me { x + w - tw - 26.0 } else { x + 9.0 }, if me { y + h - 34.0 } else { y + h * 0.5 - 20.0 }, tw + 17.0, 25.0];
            match (s, &cl) { (Some(s), Some(cl)) => { if s.year.bare() { pen.flat([b[0] - 3.0, b[1] - 3.0, b[2] + 6.0, b[3] + 6.0], cl.tone.paper, cl.round.min(14.0), 0, 0.0, None); } a.bubble(pen, s, b, me, true, true); } _ => { let c = a.tone(); pen.flat(b, if me { a.accent(to) } else { c.lift }, 12.5, 0, 0.0, None); } }
            let ink = cl.map_or_else(|| if me { let p = on(a.accent(to)); [p[0], p[1], p[2]] } else { a.tone().ink }, |c| if me { c.mine } else { c.theirs }); pen.text(b[0] + 8.5, b[1] + 4.6, t, face, look, ink, 1.0);
        };
        if let Some(s) = s { self.ground(pen, s, r); let clip = held(pen, r); say(self, pen, Some(s)); pen.clip = clip; corners(pen, r, 10.0, paper); let k = self.tone().ink; pen.flat(r, [k[0], k[1], k[2], 0.22], 10.0, 0, 1.0, None); }
        else { self.within(None, |a| { let c = a.tone(); pen.flat(r, c.paper, 10.0, 0, 0.0, None); pen.flat(r, c.line, 10.0, 0, 1.0, None); say(a, pen, None); }); }
    }
}
