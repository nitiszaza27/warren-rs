//! How what somebody put up hangs in its frame, whatever it is: a picture as long as a street or one dot wide, ten at once, a clip beside a
//! photo, something see-through, one that never comes, a page of words. First everything is measured (`hung_as`), then it is painted (`hang_it`).
//! Neither asks where in the house the post is, so one that is still being written can be shown as it is going to be.
use super::{account::About, bar::solid, feed::Big, post::luck, suit::{held, Suit}, *};
use crate::words::Flow;
use std::sync::Arc;

/// How a post hangs in its frame. Which one is up to the post: what its maker asked for, how its photos are shaped, how much was said, and a little luck that never changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cut { /// their cloth all round
    Frame, /// the photo from edge to edge, their name laid on it
    Bare, /// photos thrown on their cloth, one over the other
    Pile, /// a photo, and what they said beside it in their own letters
    Aside }
/// What is to hang: whose it is, what they wear, what they put up, and its pictures.
pub(super) struct Shown<'a> { pub who: usize, pub own: Option<&'a Suit>, pub post: &'a Post, pub pics: &'a [Pic], /// not a post but a page dressed anew
    pub page: bool, /// which post of the house it is. None: it is still being written
    pub k: Option<usize>, /// what pressing each picture does. Without them nothing of it can be pressed
    pub acts: &'a [Act], /// what is at the address they put into it
    pub there: Option<&'a leads::There>, pub words: Words }
/// How much of what was said is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Words { #[default] /// as much as there is room for: it is out
    Some, /// all of it, for it is still being written: as it is, pale (nothing is there yet but what could be), or only the room it needs, for the field it is typed in lies there
    All, Pale, Room }
/// Where the words of it stand and what they are set in: for the field they are typed in. From the corner of the frame; `hit` is all of the place they have.
pub(super) struct Page { pub at: [f32; 4], pub hit: [f32; 4], pub look: Look, pub face: Option<&'static str>, pub ink: [f32; 3] }
/// Everything about it that has a size, from the corner of its frame.
pub(super) struct Hung { pub cut: Cut, /// the border of the frame over what hangs in it, and beside it
    pub top: f32, pub side: f32, /// the whole frame, and what is in the middle of it: photos, or words as large as one
    pub frame: [f32; 2], pub size: [f32; 2], /// what hangs there does not fill it: their cloth shows at its sides
    loose: bool, laid: Vec<[f32; 4]>, heap: Vec<Thrown>, words: Option<Big>, /// the words beside a photo, and the place they have there
    by: Option<(Big, [f32; 4])>, /// what they said about it, how wide that is, and how high the box it lies in (0: there is none)
    pub said: Told, pub cw: f32, pub box_h: f32, gap: f32, large: bool }
impl Hung {
    /// The middle of the first picture on it, wherever that is by now: out of sight as well, when the words under it are still seen. `at`: the corner of the frame.
    pub(super) fn middle(&self, at: [f32; 2]) -> Option<[f32; 2]> { let c = self.laid.first().map(|r| [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]).or_else(|| self.heap.first().map(|t| t.0))?; Some([at[0] + self.side + c[0], at[1] + self.top + c[1]]) }
}
#[derive(Default)]
pub(super) struct Told { t: Option<String>, flow: Option<(Arc<Flow>, Look)>, look: Look, pad: f32, why: f32, /// how far down what is at their address is said
    there: f32, pub h: f32 }
/// A tag on a post: in which crew it was said, or that there is a new room behind it.
pub(super) struct Sign { pub icon: &'static str, pub t: String, /// where it leads
    pub act: Option<Act> }
/// A photo thrown on the cloth: its middle, half its size, how it is turned.
type Thrown = ([f32; 2], [f32; 2], f32);

/// Whatever is read one after another stands in one column, and every post is as wide as it. Nothing stands beside a post: so there is never an
/// empty place where nothing was said, and what somebody said about it is said once, on its plate.
pub(super) const COLUMN: f32 = 720.0;
/// From here on a frame has the larger letters and edges of a wide window.
pub(super) const LARGE: f32 = 600.0;
/// So much of a photo's height is shown at least when it fills the frame. One that would lose more hangs whole, on their cloth.
const KEPT: f32 = 0.8;
/// So many lines of what was said about a photo: the rest of it is there when it is opened.
pub(super) const LINES: usize = 4;
/// Between one of a few and the next.
const BETWEEN: f32 = 6.0;
/// A photo by itself is shown as it is, up to so high and so flat for its width; of what is longer, a part.
const ALONE: [f32; 2] = [0.75, 3.2];
/// A few dots are not blown up to a wall of fog: nothing is shown larger than so many times its size, and nothing smaller than a finger.
const GROWN: f32 = 2.5;
const FINGER: f32 = 44.0;
/// Less of it than this is shown: that is said.
const PART: f32 = 0.45;

/// Where photos go that were put up together: up to three, whole, beside and under each other, so that they fill `w` and are no higher than `most`. Higher ones make it narrower, or, when they have to fill it (`full`), lose a little at the top and the foot. How large that came out, and where each lies in it.
pub(super) fn lay(shapes: &[f32], w: f32, most: f32, full: bool) -> ([f32; 2], Vec<[f32; 4]>) {
    let g = BETWEEN; let [low, flat] = if shapes.len() == 1 { ALONE } else { [0.75, 1.9] }; let r: Vec<f32> = shapes.iter().take(3).map(|r| r.clamp(low, flat)).collect();
    let at = |w: f32| match r[..] {
        [a] => (w / a, vec![[0.0, 0.0, w, w / a]]), [a, b] => { let h = (w - g) / (a + b); (h, vec![[0.0, 0.0, h * a, h], [h * a + g, 0.0, h * b, h]]) }
        [a, b, c] if a < 1.25 => { let s = 1.0 / b + 1.0 / c; let h = (w - g + g / s) / (a + 1.0 / s); let (x, z) = (h * a + g, (h - g) / s); (h, vec![[0.0, 0.0, h * a, h], [x, 0.0, z, z / b], [x, z / b + g, z, z / c]]) }
        [a, b, c] => { let (y, h) = (w / a + g, (w - g) / (b + c)); (y + h, vec![[0.0, 0.0, w, w / a], [0.0, y, h * b, h], [h * b + g, y, h * c, h]]) } _ => (0.0, vec![]) };
    let (mut w, (mut h, mut v)) = (w, at(w)); if h > most && !full { w = (w * most / h).max(300.0).min(w); (h, v) = at(w); } if h > most { for r in &mut v { r[1] *= most / h; r[3] *= most / h; } h = most; }
    // whole points, and nothing between two of them that should touch the edge
    let (w, h) = (w.round(), h.round()); for r in &mut v { let (a, b) = ((r[0] + r[2]).round().min(w), (r[1] + r[3]).round().min(h)); (r[0], r[1]) = (r[0].round(), r[1].round()); (r[2], r[3]) = (a - r[0], b - r[1]); } ([w, h], v)
}
/// How large something of `own` dots is shown where there is room for `r`.
pub(super) fn grown([w, h]: [f32; 2], own: Option<[f32; 2]>) -> [f32; 2] { let Some(o) = own else { return [w, h] }; let a = (o[0] * GROWN).max(FINGER).min(w); [a.round(), (o[1] * GROWN).max(FINGER).min(h).min((a * ALONE[1]).max(FINGER)).round()] }
/// Where photos thrown on each other lie in `w`: all of each inside it, however it is shaped and turned, with the paper round it (`paper`: beside and over it, under it). And how high all of it is.
pub(super) fn pile(seed: u32, shapes: &[f32], own: &[Option<[f32; 2]>], paper: [f32; 2], w: f32, most: f32) -> (f32, Vec<Thrown>) {
    let own = |n: usize| own.get(n).copied().flatten();
    // one by itself is one that is too small to fill anything
    if let [r] = shapes { let [a, b] = grown([(w * 0.7).round(), (w * 0.7 / r.clamp(ALONE[0], ALONE[1])).min(most).round()], own(0)); return (b + 40.0 + paper[1].round(), vec![([(w / 2.0).round(), (b / 2.0 + 24.0).round()], [a / 2.0, b / 2.0], (post::dice(seed, 0) - 0.5) * 0.12)]); }
    let h = (w * if shapes.len() == 2 { 0.9 } else { 1.06 }).min(most).round(); let at: &[[f32; 3]] = match shapes.len() { 2 => &[[0.33, 0.36, 0.60], [0.68, 0.63, 0.58]], 3 => &[[0.31, 0.29, 0.54], [0.71, 0.40, 0.50], [0.42, 0.72, 0.54]], _ => &[[0.29, 0.27, 0.50], [0.72, 0.29, 0.48], [0.30, 0.73, 0.48], [0.71, 0.72, 0.50]] };
    let side = if seed & 1 == 0 { 1.0 } else { -1.0 }; (h, shapes.iter().zip(at).enumerate().map(|(n, (r, a))| { let r = r.clamp(0.6, 1.7); let pw = (w * a[2] * h * a[2] * r).sqrt().min(w * 0.72); let rot = (post::dice(seed, n as u32) - 0.5) * 0.09 + if n % 2 == 0 { -0.045 } else { 0.045 } * side;
        // how far it reaches from its middle: to a side, up, down
        let (s, c) = (rot.abs().sin(), rot.abs().cos()); let reach = |[a, b]: [f32; 2]| { let (x, up, down) = (a / 2.0 + paper[0], b / 2.0 + paper[0], b / 2.0 + paper[1]); [x * c + down * s, up * c + x * s, down * c + x * s] };
        let mut z = grown([pw, pw / r], own(n)); for _ in 0..40 { let e = reach(z); if e[0] * 2.0 <= w && e[1] + e[2] <= h { break; } z = [z[0] * 0.95, z[1] * 0.95]; } let e = reach(z); let x = if side > 0.0 { a[0] } else { 1.0 - a[0] };
        ([(w * x).min(w - e[0]).max(e[0]), (h * a[1]).min(h - e[2]).max(e[1])], [z[0] / 2.0, z[1] / 2.0], rot) }).collect())
}
/// More than one empty line in a row is one: what somebody left out does not need the room of what they said.
fn tight(t: &str) -> String { let mut o = String::with_capacity(t.len()); let mut empty = 0; for l in t.trim_end().split('\n') { empty = if l.trim().is_empty() { empty + 1 } else { 0 }; if empty > 1 { continue; } if !o.is_empty() || empty > 0 { o.push('\n'); } o.push_str(l); } o.trim_start_matches('\n').into() }

impl Hung {
    /// Where the photos lie that have a place in the frame, from its corner.
    pub(super) fn photos(&self) -> Vec<[f32; 4]> { if self.heap.is_empty() { self.laid.iter().map(|r| [self.side + r[0], self.top + r[1], r[2], r[3]]).collect() } else { self.heap.iter().map(|(c, h, _)| [self.side + c[0] - h[0], self.top + c[1] - h[1], h[0] * 2.0, h[1] * 2.0]).collect() } }
}
impl App {
    /// What whoever put it up asked for, and the luck of it: "pile-4821". Without a word from them the post itself decides.
    fn wants_it(&self, p: &Post) -> (Option<Cut>, u32) {
        let (way, n) = p.hang.split_once('-').unwrap_or((&p.hang, "")); (match way { "frame" => Some(Cut::Frame), "bare" => Some(Cut::Bare), "pile" => Some(Cut::Pile), "aside" => Some(Cut::Aside), _ => None }, n.parse().unwrap_or_else(|_| luck(&p.id)))
    }
    /// How it hangs. A way its photos cannot take is not taken.
    pub(super) fn cut(&self, p: &Post, shapes: &[f32], own: bool) -> Cut {
        let ((wish, seed), words) = (self.wants_it(p), p.text.chars().count()); if !own { return Cut::Frame; } let aside = shapes.len() == 1 && shapes[0] < 0.98 && (6..=110).contains(&words);
        // (asked for, it is taken for as little as one word)
        match wish { Some(Cut::Aside) if shapes.len() == 1 && shapes[0] < 0.98 && (1..=110).contains(&words) => return Cut::Aside, Some(Cut::Bare) if shapes.len() == 1 && shapes[0] < 1.9 => return Cut::Bare, Some(Cut::Pile) if (2..5).contains(&shapes.len()) => return Cut::Pile, Some(_) => return Cut::Frame, None => {} }
        match shapes { [_] if aside && seed % 5 < 2 => Cut::Aside, [r] if *r < 1.45 && seed % 5 > 2 => Cut::Bare, [_, _, ..] if shapes.len() < 5 && seed % 4 != 0 => Cut::Pile, _ => Cut::Frame }
    }
    /// How large a picture is by itself, when that is so little that it matters.
    pub(super) fn own_dots(&self, p: Pic) -> Option<[f32; 2]> { let Pic::Photo(n) = p else { return None }; clip::grain(self.photos.get(n as usize)?) }
    /// It was asked for more than once and did not come.
    pub(super) fn never_came(&self, p: Pic) -> bool { matches!(p, Pic::Photo(n) if self.misses.get(&n).is_some_and(|m| m.0 > 1)) }

    /// Measures it. `w`: how much room there is, `foot`: how much of the frame is kept free under everything, for what one does about it. The frame is as wide as that room, up to the column, whatever hangs in it.
    pub(super) fn hung_as(&mut self, pen: &mut Pen, s: &Shown, w: f32, foot: f32) -> Hung {
        let p = s.post; let room = w.min(COLUMN); let large = room >= LARGE; let most = if large { (self.h * 0.68).clamp(320.0, 620.0) } else { (self.h * 0.66).clamp(300.0, 560.0) };
        let shapes: Vec<f32> = s.pics.iter().map(|q| if s.page { 1.6 } else { (pen.ratio)(*q) }).collect(); let own: Vec<Option<[f32; 2]>> = s.pics.iter().map(|q| self.own_dots(*q)).collect();
        // one that is a few dots lies on their cloth by itself, as large as it is
        let little = matches!((&shapes[..], &own[..]), ([r], [Some(_)]) if { let a = room - 20.0; let full = [a, (a / r.clamp(ALONE[0], ALONE[1])).min(most)]; let z = grown(full, own[0]); z[0] < full[0] * 0.98 });
        let cut = if s.page { Cut::Frame } else if little { if s.own.is_some() { Cut::Pile } else { Cut::Frame } } else { self.cut(p, &shapes, s.own.is_some()) };
        let cut = if cut == Cut::Bare && large && room / shapes[0] * KEPT > most { Cut::Frame } else { cut }; let [top, side] = match (s.own, cut, large) { (Some(_), Cut::Bare, _) => [0.0, 0.0], (Some(_), _, true) => [58.0, 16.0], (Some(_), ..) => [54.0, 10.0], (None, _, true) => [48.0, 0.0], _ => [50.0, 0.0] }; let iw = room - side * 2.0;
        let open = s.words != Words::Some; let words = s.pics.is_empty().then(|| { let b = self.big(pen, s.own, [&tight(&p.text), &p.raw], [iw, f32::INFINITY], large); if open { self.all_of(pen, b, [&p.text, &p.raw], iw) } else { b } }); let (mut heap, mut loose) = (vec![], false);
        let (size, laid) = match (&words, cut) { (Some(b), _) => (b.size, vec![]),
            (_, Cut::Pile) => { let paper = s.own.map_or([0.0; 2], |o| { let (e, foot, _) = o.year.print(&self.cloth(o)); [e + 1.0, foot + 1.0] }); let (h, v) = pile(self.wants_it(p).1, &shapes, &own, paper, iw, most); heap = v; ([iw, h], vec![]) }
            (_, Cut::Aside) => { let pw = (iw * 0.56).min(most * shapes[0].max(0.62)).round(); let ph = (pw / shapes[0].max(0.62)).round(); ([iw, ph], vec![[0.0, 0.0, pw, ph]]) }
            _ => { let (mut size, mut v) = lay(&shapes, iw, most, true); if large && lay(&shapes, iw, f32::INFINITY, true).0[1] * KEPT > most { let (z, all) = lay(&shapes, iw, most, false); let dx = ((iw - z[0]) / 2.0).round(); loose = dx >= 1.0; (size, v) = ([iw, z[1]], all); for r in &mut v { r[0] += dx; } }
                if let ([r], Some(o)) = (&mut v[..], own.first().copied().flatten()) { let z = grown([r[2], r[3]], Some(o)); if z[1] < r[3] { r[3] = z[1] + if z[0] < r[2] { 28.0 } else { 0.0 }; size[1] = r[3]; } } (size, v) } };
        let by = if cut == Cut::Aside && let (Some(o), Some(r)) = (s.own, laid.first()) { let q = [side + r[2] + 10.0, top, size[0] - r[2] - 10.0, size[1]]; Some((self.beside_it(pen, o, [&p.text, &p.raw], q), q)) } else { None };
        // what they said is in the frame, under what it is about
        let fw = size[0] + side * 2.0; let cw = room - side.max(6.0) * 2.0; let pad = if large { 16.0 } else { 10.0 }; let look = Look { size: if large { 17.0 } else { 15.5 }, max: cw - pad * 2.0, lead: 1.46, ..Look::default() };
        let mute = words.is_some() || cut == Cut::Aside; let flow = if mute { None } else { self.flow(pen, &p.raw, None, look, false).filter(|f| open || f.0.size[1] <= LINES as f32 * 1.6 * look.size) };
        let t = if flow.is_some() || mute || p.text.is_empty() { None } else if open { Some(p.text.clone()) } else { let t = tight(&p.text); Some(pen.kit.ty.cut(&t, None, look, LINES).unwrap_or(t)) }; let th = t.as_ref().map_or(0.0, |t| pen.kit.ty.measure(t, None, look).1).max(flow.as_ref().map_or(0.0, |f| f.0.size[1]));
        let why = s.k.map_or(0.0, |k| self.waiting_why(pen, About::Post(k), None, look.max)); let h = th + why; let there = if h > 0.0 { h + 7.0 } else { 0.0 }; let h = s.there.map_or(h, |t| there + self.there_high(pen, t, look.max)); let box_h = if h == 0.0 { 0.0 } else { (h + 20.0).round() }; let gap = if box_h > 0.0 { 8.0 } else { 0.0 };
        Hung { cut, top, side, frame: [fw, top + size[1] + gap + box_h + foot], size, loose, laid, heap, words, by, said: Told { t, flow, look, pad, why, there, h }, cw, box_h, gap, large }
    }

    /// Paints it, its corner at `at`: the frame of their cloth with their name on it, and everything in it. What is done about it is for whoever asked for the room at the foot. `when`: what stands beside their name, `line`: how wide that may be where nobody's cloth is; `looked`: it is in front of somebody, and alive.
    pub(super) fn hang_it(&mut self, pen: &mut Pen, s: &Shown, g: &Hung, [fx, y]: [f32; 2], [name, ago]: [&str; 2], line: Option<([f32; 2], i64)>, looked: bool) {
        // from dot to dot: two pieces of cloth that meet in the middle of one leave a line there
        let px = pen.kit.px; let (fx, y) = ((fx * px).round() / px, (y * px).round() / px); let (i, p, own) = (s.who, s.post, s.own); let [fw, fh] = g.frame; let [aw, ah] = g.size; let all = [fx, y, fw, fh]; let area = [fx + g.side, y + g.top, aw, ah]; let round = if own.is_none() && g.large { 14.0 } else { 0.0 }; let first = s.acts.first().copied();
        if let Some(o) = own { let lit = pen.op; pen.op = lit * if s.words == Words::Some { self.lit(all) } else if self.house.quiet == 1 { 0.3 } else { 1.0 }; let mid = self.mount(pen, o, all, [g.top, g.side, fh - g.top - ah], 1.0);
            // and what shows between two photos, or under those thrown on it, or through one that has holes
            let through = g.cut == Cut::Bare && s.pics.first().is_some_and(|q| self.holes(*q)); if !g.heap.is_empty() || g.cut == Cut::Aside || g.words.is_some() || g.loose || through { self.weave(pen, o, mid, all, 1.0, 0.0); }
            for (n, r) in g.laid.iter().enumerate().take(g.laid.len().saturating_sub(1)) { let q = g.laid[n + 1]; let b = if q[0] > r[0] + r[2] - 1.0 { [r[0] + r[2], q[1].min(r[1]), q[0] - r[0] - r[2], if n == 0 { ah } else { r[3] }] } else { [q[0], r[1] + r[3], if n == 0 { aw } else { r[2] }, q[1] - r[1] - r[3]] }; self.weave(pen, o, [area[0] + b[0], area[1] + b[1], b[2], b[3]], all, 1.0, 0.0); } pen.op = lit;
        } else { if let Some(([x, w], when)) = line { self.byline(pen, i, [x, y + 4.0, w], "", when); } if g.loose { let c = self.tone(); pen.flat(area, c.lift, round, 0, 0.0, None); } }
        self.quill.veil = match s.words { Words::Pale => 0.55, Words::Room => 1.0, _ => 0.0 };
        if let Some(b) = &g.words { self.in_words(pen, own, b, area, &p.id); if let Some(a) = first { self.hot(pen, area, a); } }
        for (n, (r, q)) in g.laid.iter().zip(s.pics).enumerate() {
            let r = [area[0] + r[0], area[1] + r[1], r[2], r[3]]; if s.page { let u = self.near_part(pen, i, r); self.covers.push((i, r, u)); if ago.is_empty() { self.near.panes.push((i, r)); } }
            self.one_of(pen, s, g, *q, (r, all), round, n); let more = s.pics.len() - g.laid.len();
            if n + 1 == g.laid.len() && more > 0 { let t = format!("+{more}"); let m = [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]; pen.flat(r, [0.0, 0.0, 0.0, 0.45], round, 0, 0.0, None); pen.text(m[0], m[1] - 18.0, &t, None, Look { size: 26.0, bold: true, side: Side::Centre, ..Look::default() }, WHITE, 1.0); }
        }
        if let Some(o) = own { let clip = held(pen, area); for (n, ((c, half, rot), q)) in g.heap.iter().zip(s.pics).enumerate() { let c = [area[0] + c[0], area[1] + c[1]]; let r = [c[0] - half[0], c[1] - half[1], half[0] * 2.0, half[1] * 2.0]; self.turned_print(pen, o, *q, c, *half, *rot); if let Some(a) = s.acts.get(n) { self.hot(pen, r, *a); } self.says_of(pen, *q, r, self.cloth(o).tone.soft, true); } pen.clip = clip;
            if let Some((b, r)) = &g.by { let r = [fx + r[0], y + r[1], r[2], r[3]]; self.in_words(pen, own, b, r, &p.id); if let Some(a) = first { self.hot(pen, r, a); } } }
        if g.box_h > 0.0 { let r = [fx + g.side.max(6.0), y + g.top + ah + g.gap, g.cw, g.box_h]; self.within(own, |a| { if let Some(o) = own { a.panel(pen, o, r); } let ink = a.tone().ink; a.told_of(pen, s, g, [r[0] + g.said.pad, r[1] + 9.0], ink); }); if let Some(a) = first { self.hot(pen, r, a); } } self.quill.veil = 0.0;
        if looked && let Some(o) = own { self.glints(pen, o, all, self.wants_it(p).1); }
        if let Some(o) = own { let band = if g.cut == Cut::Bare { [fx, y + 7.0, fw, 52.0] } else { [fx, y, fw, g.top] }; let seen = self.tag(pen, o, name, ago, band); if first.is_some() { self.someone(pen, i, seen); } }
    }
    /// Words nobody gave a way, as far as they are to be seen (`Words`).
    pub(super) fn plain_words(&self, pen: &mut Pen, t: &str, face: Option<&str>, look: Look, [x, y]: [f32; 2], ink: [f32; 3]) { let op = 1.0 - self.quill.veil; if op > 0.0 { pen.text(x, y, t, face, look, ink, op); } }
    /// Large words with nothing of them left out, however many lines that is.
    fn all_of(&self, pen: &mut Pen, b: Big, [text, raw]: [&str; 2], room: f32) -> Big {
        let flow = self.flow(pen, raw, b.face, Look { bold: false, ..b.look }, false); let th = flow.as_ref().map_or_else(|| pen.kit.ty.measure(text, b.face, b.look).1, |f| f.0.size[1]); let size = [room, (th + b.pad * 2.0).max(120.0).round()]; Big { t: text.into(), flow, cut: false, size, ..b }
    }
    /// Words beside a photo, `r` the place they have: in the letters of whoever wrote them, as large as there is room for.
    fn beside_it(&self, pen: &mut Pen, o: &Suit, [text, raw]: [&str; 2], r: [f32; 4]) -> Big {
        let face = self.cloth(o).face; let pad = if r[2] > 240.0 { 22.0 } else { 13.0 }; let free = r[3]; let room = free - pad * 2.0; let mut look = Look { size: (r[2] / 9.0).round().clamp(23.0, 36.0), lead: 1.34, max: r[2] - pad * 2.0, ..Look::default() }; let high = |a: &App, pen: &mut Pen, look| a.flow(pen, raw, face, look, false).map_or_else(|| pen.kit.ty.measure(text, face, look).1, |f| f.0.size[1]); while look.size > 13.0 && high(self, pen, look) > room { look.size -= 1.0; }
        let flow = self.flow(pen, raw, face, look, false).filter(|f| f.0.size[1] <= room); let short = if flow.is_some() { None } else { pen.kit.ty.cut(text, face, look, (room / (look.size * look.lead)) as usize) }; let cut = short.is_some(); let t = short.unwrap_or(text.into()); let th = flow.as_ref().map_or_else(|| pen.kit.ty.measure(&t, face, look).1, |f| f.0.size[1]); Big { mid: false, t, flow, face, look, pad, top: ((free - th) * 0.42).round().max(0.0), cut, size: [r[2], r[3]] }
    }
    /// Where the words stand, or would.
    pub(super) fn page_of(&self, pen: &mut Pen, g: &Hung, own: Option<&Suit>) -> Page {
        let cloth = own.map_or(self.tone().ink, |o| self.cloth(o).tone.ink); let large = |pen: &mut Pen, b: &Big, [x, y, w, h]: [f32; 4]| { let left = App::starts_at(pen, b, w); let at = [x + left, y + b.top, (b.look.max + b.pad - left).max(40.0), (h - b.top - b.pad).max(0.0)]; Page { at, hit: [x, y, w, h], look: b.look, face: b.face, ink: cloth } };
        if let Some(b) = &g.words { return large(pen, b, [g.side, g.top, g.size[0], g.size[1]]); } if let Some((b, r)) = &g.by { return large(pen, b, *r); }
        let s = &g.said; let (x, y) = (g.side.max(6.0), g.top + g.size[1] + g.gap); Page { at: [x + s.pad, y + 9.0, s.look.max, s.h], hit: [x, y, g.cw, g.box_h], look: s.look, face: None, ink: cloth }
    }

    /// Where the tags go that lie on it in the feed, from the corner of its frame: one beside the other at the head of what hangs there, under each other where there is no room for that. Words begin under them, so that no tag ever lies on a word.
    pub(super) fn tags_on(&self, pen: &mut Pen, g: &mut Hung, signs: Vec<Sign>) -> Vec<(Sign, [f32; 4])> {
        if signs.is_empty() { return vec![]; } let look = Look { size: 12.5, bold: true, ..Look::default() }; let (mut x, mut y) = (0.0, 0.0); let at = [g.side + 10.0, if g.cut == Cut::Bare { 68.0 } else { g.top + 10.0 }];
        // (what they said beside a photo is not under a tag either: there is only the photo for them)
        let w = match g.laid.first() { Some(r) if g.cut == Cut::Aside => r[2], _ => g.size[0] } - 20.0;
        let v = signs.into_iter().map(|s| { let t = self.fit(pen, &s.t, look, w - 40.0); let tw = self.long(pen, &t, 12.5, true).ceil() + 38.0; if x > 0.0 && x + tw > w { (x, y) = (0.0, y + 34.0); } let r = [at[0] + x, at[1] + y, tw, 28.0]; x += tw + 6.0; (Sign { t, ..s }, r) }).collect();
        if let Some(b) = &mut g.words { let down = (y + 50.0 - b.top).max(0.0); b.top += down; g.size[1] += down; g.frame[1] += down; } v
    }
    /// A tag in the cloth of whoever put it up.
    pub(super) fn hang_tag(&mut self, pen: &mut Pen, own: Option<&Suit>, s: Sign, r: [f32; 4]) {
        self.within(own, |a| { let c = a.tone(); a.tab_to_press(pen, own, r, (c.paper, 14.0), s.act.is_some()); pen.icon([r[0] + 16.0, r[1] + 14.0], s.icon, 15.0, c.ink, 1.0); pen.text(r[0] + 29.0, r[1] + 5.2, &s.t, None, Look { size: 12.5, bold: true, ..Look::default() }, c.ink, 1.0); if let Some(act) = s.act { a.hot(pen, [r[0], r[1] - 3.0, r[2], 34.0], act); } });
    }
    /// What they said about it, from `at` on.
    pub(super) fn told_of(&mut self, pen: &mut Pen, s: &Shown, g: &Hung, [x, y]: [f32; 2], ink: [f32; 3]) {
        let t = &g.said; if let Some(l) = s.there { self.there_said(pen, l, [x, y + t.there, t.look.max]); } if let Some(k) = s.k && t.why > 0.0 { self.waiting_why(pen, About::Post(k), Some([x, y]), t.look.max); } let y = y + t.why; if let Some(w) = &t.t { self.plain_words(pen, w, None, t.look, [x, y], ink); }
        if let Some(f) = &t.flow { self.set_words(pen, f, None, [x, y], ink, s.own.map_or(solid(ink), |o| self.cloth(o).accent), Some(([x - 6.0, y - 3.0, f.0.size[0] + 12.0, f.0.size[1] + 6.0], 6.0)), &s.post.id); }
    }
    /// One of its photos where it lies: `r` in the frame `all`.
    #[allow(clippy::too_many_arguments)]
    fn one_of(&mut self, pen: &mut Pen, s: &Shown, g: &Hung, q: Pic, (r, all): ([f32; 4], [f32; 4]), round: f32, n: usize) {
        let own = s.own; let z = if s.page { [r[2], r[3]] } else { grown([r[2], r[3]], self.own_dots(q)) }; let act = s.acts.get(n).copied(); let ground = own.map_or(self.tone().lift, |o| self.cloth(o).tone.lift);
        if z[0] < r[2] - 1.0 || z[1] < r[3] - 1.0 { match own { Some(o) => { self.weave(pen, o, r, all, 1.0, 0.0); self.turned_print(pen, o, q, [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0], [z[0] / 2.0, z[1] / 2.0], 0.03); } None => { pen.flat(r, ground, round, 0, 0.0, None); pen.art([(r[0] + (r[2] - z[0]) / 2.0).round(), (r[1] + (r[3] - z[1]) / 2.0).round(), z[0], z[1]], q, None, 4.0, Fix::default(), None, None); } } }
        else if g.cut == Cut::Bare { if !self.holes(q) { pen.flat(r, ground, 0.0, 0, 0.0, None); } pen.art(r, q, None, 0.0, Fix::default(), None, None); } else { let u = s.page.then(|| self.near_part(pen, s.who, r)); self.hang_part(pen, own, r, q, u, round); }
        if let Some(a) = act { self.hot(pen, r, a); } let more = n + 1 == g.laid.len() && s.pics.len() > g.laid.len(); if !s.page { self.says_of(pen, q, r, own.map_or(self.tone().soft, |o| self.cloth(o).tone.soft), more); }
    }
    /// Something may show through it: it says it can have holes, or it is still on its way.
    fn holes(&self, q: Pic) -> bool { !self.never_came(q) && (matches!(q, Pic::Photo(n) if self.photos.get(n as usize).is_some_and(|k| { let k = clip::place(k); let k = k.split('?').next().unwrap_or(k); !k.ends_with(".jpg") && !k.ends_with(".jpeg") })) || !self.here.contains(&q)) }
    /// What has to be said about a photo where it hangs: that it moves, that this is only the beginning of it, that it did not come. `turned`: it does not lie straight, or the number of all that come after it lies on it.
    pub(super) fn says_of(&mut self, pen: &mut Pen, q: Pic, r: [f32; 4], ink: [f32; 3], turned: bool) {
        let [x, y, w, h] = r; let m = [x + w / 2.0, y + h / 2.0]; if self.never_came(q) { pen.icon([m[0], m[1] - if h > 90.0 && w > 130.0 { 13.0 } else { 0.0 }], icons::IMAGE, 24.0, ink, 0.8); if h > 90.0 && w > 130.0 { let t = self.tr("รูปนี้ยังไม่มา"); pen.text(m[0], m[1] + 7.0, t, None, Look { size: 13.0, side: Side::Centre, max: w - 16.0, ..Look::default() }, ink, 0.9); } return; }
        // a picture far longer than its place goes on under its edge, and that is where one sees it
        if !turned && h > 120.0 && w > 90.0 && (pen.ratio)(q) / (w / h) < PART { let z = (h * 0.2).min(84.0); pen.fade([x, y + h - z, w, z], [0.0; 3], [0.0, 0.62], [0.0, 1.0], [0.0, 1.0], 0.0); pen.icon([m[0], y + h - 20.0], icons::DOWN, 22.0, WHITE, 0.95); }
        self.reel_sign(pen, q, r, false);
    }
}
