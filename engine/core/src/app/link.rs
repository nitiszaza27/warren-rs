//! What somebody sees who has only the link to your page (docs/api.md §4): the picture other apps show for it ("The card"), and the page
//! itself, for a phone, in pieces ("The print"). It is the page, so the app paints it.
use super::{net::Want, *};
use crate::board;
use serde_json::{Value, json};

/// How big the picture is.
pub const CARD: [u32; 2] = [1200, 630];
/// The page as it is on a phone: how wide, how many pixels one point is, how high a piece is and how many there are at most.
const PHONE: f32 = 390.0;
const PIECE: f32 = 800.0;
const PIECES: u32 = 8;
/// How long everything has been left alone before it is asked for, and how long it waits for a photo that does not come.
const CALM: i64 = 6_000;
const PATIENCE: i64 = 20_000;

#[derive(Clone, Copy, Debug)]
pub(super) enum Shown { /// is one wanted
    Wanted, /// it went up, this good
    Up(u32), /// all its pieces are there: that is the page now
    All }
/// Something to paint and read back: how large it is, in points and in pixels. `twice`: every pixel of it counts for two by two, as on
/// the pages of one-pixel letters.
pub struct Shot { pub scene: Scene, pub win: [f32; 2], pub size: [u32; 2], pub twice: bool }
/// What is being painted for the server: of which page, how good, since when, and what is still to come (0 is the card, 1 the first piece).
#[derive(Clone)]
struct Job { rev: i64, good: u32, since: i64, left: Vec<u32>, print: bool, /// not looked at again before: a whole page is laid out for it
    next: i64 }
#[derive(Default)]
pub(super) struct Link { /// by the clock on the wall: the app's own time all but stands still while nobody looks
    due: Option<i64>, /// whoever dressed it is done, or is sending the link to somebody: nothing is waited for
    soon: bool, busy: bool, job: Option<Job>, /// the pictures on it: nobody throws them away before it is painted
    pub needs: Vec<Pic>, /// how much of the page is on the card, in points
    close: [f32; 2], /// it is being painted: what is so only now is not said on it
    pub still: bool }

impl App {
    /// Your page, your name or your face is another one, or the app has just opened.
    pub(super) fn card_later(&mut self) { self.link.due = Some(self.now() + if self.link.soon { 400 } else { CALM }); }
    /// Somebody is about to open the link: what is still to be painted is painted now.
    pub(super) fn card_now(&mut self) { self.link.soon = true; if self.link.due.is_some() || !self.web.keep.calm() { self.card_later(); } }
    /// Your page as somebody sees it who has only the link and is not signed in, and nobody else on it: a friend, or whoever wrote in
    /// the guestbook, may leave without this page changing, and would still stand on the picture. So it is painted as the page of one
    /// more person, by an app nobody is signed in to: nothing only you see can get on it, whatever the pages learn to show.
    pub(super) fn from_outside<T>(&mut self, f: impl FnOnce(&mut App, usize) -> T) -> T {
        let me = &self.house.rooms[0]; let them = Room { top: vec![], book: vec![], many: 0, here: false, bond: Bond::None, talk: vec![], unread: 0, chat: None, ..me.clone() }; let i = self.house.rooms.len(); self.house.rooms.push(them); let mine = self.net.aside.take(); self.link.still = true;
        let t = f(self, i); (self.net.aside, self.link.still) = (mine, false); self.house.rooms.truncate(i); t
    }
    /// The top of it, for other apps: as close as can be with their name and their own photo both on it. It is seen as small as a hand, and it is the name and the face one knows them by.
    pub fn my_card(&mut self) -> Scene {
        self.from_outside(|a, i| {
            // as wide as the page itself goes and a little air: a wider window has room for a chat window, and nobody is there to talk to
            let w = a.house.rooms[i].era.as_ref().and_then(|e| crate::board::of(&e.id)).map_or(1200.0, Self::far_enough); let mut s = a.page_as_it_is(i, [w, w * CARD[1] as f32 / CARD[0] as f32]); let [x, y, cw] = a.close_up(i, s.size); a.link.close = [cw, cw * CARD[1] as f32 / CARD[0] as f32]; s.at = [-x, -y]; s
        })
    }
    /// How wide a page has to be painted for its face to be on that picture: a year that begins with a name as large as a poster has it further down.
    fn far_enough(b: &board::Board) -> f32 {
        let (w, k) = (b.reach + 34.0, CARD[0] as f32 / CARD[1] as f32); let low = b.draw.iter().filter(|d| d.g == 0 && matches!(&d.what, board::What::Art { id: Some(k), .. } if k == "me")).filter_map(|d| d.at).find(|r| r[1] >= w / k * 0.7); low.map_or(w, |r| ((r[1] + r[3] + 26.0) * k).clamp(w, 1500.0).round())
    }
    /// Which part of the top of the page that is: from where, and how wide.
    fn close_up(&self, i: usize, [w, h]: [f32; 2]) -> [f32; 3] {
        // (the same board as is painted, and not the one that fits the window which happens to be open)
        let Some(b) = self.house.rooms[i].era.as_ref().and_then(|e| board::of(&e.id)) else { return [0.0, 0.0, w] }; let at = |g: usize, r: board::Rect| { let o = b.off(g, [w, h], 0.0, &[]); [r[0] + o[0], r[1] + o[1], r[0] + r[2] + o[0], r[1] + r[3] + o[1]] };
        // (on the page itself: in a window that lies over it their face is there too, and as small as a letter)
        let page = |g: &usize| g.checked_sub(1).and_then(|g| b.groups.get(g).map(|p| b.column(g) && !p.chat)).unwrap_or(*g == 0);
        let name = b.words.iter().filter(|t| t.id == "title" && page(&t.g)).map(|t| at(t.g, t.at)); let face = b.draw.iter().filter(|d| matches!(&d.what, board::What::Art { id: Some(k), .. } if k == "me") && page(&d.g)).filter_map(|d| d.at.map(|r| at(d.g, r)));
        // (what lies further down than the picture would reach is not on it anyway)
        let Some(all) = name.chain(face).filter(|r| r[1] < h * 0.7 && r[2] > 0.0 && r[0] < w).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]) else { return [0.0, 0.0, w] };
        let air = 26.0; let cw = (all[2] - all[0] + air * 2.0).max((all[3].min(h) + air) * w / h).clamp(w * 0.62, w).round(); let x = ((all[0] + all[2] - cw) / 2.0).clamp(0.0, w - cw).round(); [x, 0.0, cw]
    }
    /// All of it on a phone, and what can be pressed there: [x, y, w, h], the address, and whether that is the song.
    fn my_print(&mut self) -> Option<(Scene, bool, Vec<([f32; 4], String, bool)>)> {
        let (w, h, full) = (std::mem::replace(&mut self.w, PHONE), std::mem::replace(&mut self.h, PIECE), std::mem::replace(&mut self.full, PIECE)); let p = self.from_outside(|a, i| a.page_on_a_phone(i, [PHONE, PIECE * PIECES as f32])); (self.w, self.h, self.full) = (w, h, full); p
    }
    /// One of them, ready to be painted. 0 is the card, 1 the first piece of the page.
    pub fn shot(&mut self, n: u32) -> Option<Shot> {
        if n == 0 { let scene = self.my_card(); return Some(Shot { win: self.link.close, size: CARD, scene, twice: false }); }
        let (mut scene, twice, _) = self.my_print()?; let from = (n - 1) as f32 * PIECE; let high = (scene.size[1] - from).min(PIECE); if high < 1.0 { return None; } scene.at = [0.0, -from]; let k = if twice { 1.0 } else { 2.0 };
        Some(Shot { scene, win: [PHONE, high], size: [(PHONE * k) as u32, (high * k) as u32], twice })
    }
    pub(super) fn card_tick(&mut self) {
        // (a page that wears no year has a film behind it, which is not in a picture: the server makes one for those)
        if !self.net.on() || self.worn(0).is_none() { return; }
        // while hands are on the page nothing is painted, and what was asked for is asked again afterwards
        if self.dressing() { self.link.soon = false; if self.link.job.take().is_some() { self.link.busy = false; self.card_later(); } if self.link.due.is_some() { self.card_later(); } return; }
        if !self.link.busy && let Some(job) = self.link.job.clone() { return self.card_goes(job); }
        if !self.link.busy && self.link.job.is_none() && self.link.due.is_some_and(|d| self.now() >= d) && self.web.keep.calm() { self.link.due = None; self.link.busy = true; self.call(Want::Card(Shown::Wanted), "GET", "/api/me/page/card", None); }
    }
    /// The next one of them, as soon as every photo on it is here.
    fn card_goes(&mut self, mut job: Job) {
        if self.web.keep.rev().is_some_and(|r| r != job.rev) { self.link.job = None; return; } // another page by now: whoever changed it asks again
        if self.now() < job.next { return; }
        let Some(n) = job.left.first().copied() else {
            self.link.job = None; self.link.needs.clear(); if !job.print { return; } let Some((s, _, hits)) = self.my_print() else { return }; let hits: Vec<Value> = hits.into_iter().map(|([x, y, w, h], url, song)| { let mut v = json!({ "x": x.round(), "y": y.round(), "w": w.round(), "h": h.round(), "url": url }); if song { v["kind"] = json!("song"); } v }).collect();
            self.link.busy = true; return self.call(Want::Card(Shown::All), "PUT", "/api/me/page/print", Some(json!({ "rev": job.rev, "w": PHONE as u32, "h": s.size[1], "of": (s.size[1] / PIECE).ceil() as u32, "hits": hits })));
        };
        let s = if n == 0 { Some(self.my_card()) } else { self.my_print().map(|p| p.0) }; let Some(s) = s else { self.link.job = None; return };
        // Every picture on it has to be in the shell's hands: one that scrolled out of sight may have been thrown away since. Not all of
        // them in time: then there is none, and the server shows its own page until it is tried again.
        self.link.needs = s.items.iter().map(|i| i.pic).filter(|p| matches!(p, Pic::Photo(n) if *n < EMOJI)).collect(); self.wish(&s.items);
        if !self.link.needs.iter().all(|p| self.is_here(*p)) { if self.now() - job.since < PATIENCE { let next = self.now() + 500; if let Some(j) = &mut self.link.job { j.next = next; } } else { self.card_again(); } return; }
        // how many pieces it has is known once all of it is here
        if n == 1 { let of = (s.size[1] / PIECE).ceil() as u32; job.left = (1..=of).collect(); }
        let Some([w, h]) = (if n == 0 { Some(CARD) } else { let high = (s.size[1] - (n - 1) as f32 * PIECE).min(PIECE); (high >= 1.0).then_some([(PHONE * 2.0) as u32, (high * 2.0) as u32]) }) else { self.link.job = None; return };
        let (rev, good) = (job.rev, job.good); let id = self.numbered(Want::Card(Shown::Up(good))); self.link.busy = true; self.link.job = Some(job); let path = if n == 0 { "/api/me/page/card".into() } else { format!("/api/me/page/print/{n}") }; self.asks.push(Ask::Card { id, rev, good, n, path, w, h });
    }
    fn card_again(&mut self) { self.link.job = None; self.link.needs.clear(); self.link.due = Some(self.now() + 60_000); }
    /// A page with a calendar says another month by now.
    fn last_month(&self, at: Option<i64>) -> bool { let (Some(at), Some((b, _))) = (at, self.laid(0)) else { return false }; let (a, n) = (when::wall(at, self.tz), when::wall(self.now(), self.tz)); b.cal.is_some() && (a.y, a.m) != (n.y, n.m) }
    /// Nobody has to hear of it when it goes wrong: the next change, or the next start, tries again.
    pub(super) fn card_answer(&mut self, was: Shown, status: u32, v: &Value) {
        self.link.busy = false; let now = self.now();
        match (was, status) {
            // (a server that knows nothing of pieces does not name them)
            (Shown::Wanted, 200) => if let Some(rev) = v["rev"].as_i64() { let print = v.get("print").is_some_and(|p| p.is_null() || self.last_month(p["at"].as_i64())); let mut left = vec![]; if v["card"].is_null() { left.push(0); } if print { left.push(1); } if !left.is_empty() { self.link.job = Some(Job { rev, good: 85, since: now, left, print, next: 0 }); } },
            (Shown::Up(_), 200..=299) => if let Some(j) = &mut self.link.job { let n = j.left.remove(0); j.since = now; if n == 0 && j.print { j.good = 80; } },
            // no line, or a picture was gone in the moment it was to be painted
            (_, 0) => self.card_again(),
            (Shown::Up(good), 413) if good > 60 => if let Some(j) = &mut self.link.job { j.good = good - 15; },
            (_, 409) => { self.link.job = None; self.card_later(); }
            _ => self.link.job = None
        }
    }
}
