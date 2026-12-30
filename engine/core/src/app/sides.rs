//! More than one page, and one of them worn (docs/api.md §28). In the app they are moods, because that is what somebody has several of in a day: each is
//! a whole page with the face, the name and the lines it is worn with, and what is changed while it is worn belongs to it. What they are called is
//! nobody's but theirs.
//!
//! Putting one on happens here first, in the moment it is pressed: what was worn goes into its place in `House::sides`, the other comes out of it into
//! `rooms[0]`, and every screen that shows you shows that. Then the server is told, once, however often was pressed meanwhile (`owed`). At the times
//! somebody chose the server does it by itself, whether or not any app is open, and says so; this app only follows. Whoever has their hands on the page
//! keeps it until they are done: what they do has the name of its page on it and gets there.
use super::{keep::inward, net::{Want, all, media, plain, s}, *};
use crate::data::{Begins, Side, Sides, Who};
use serde_json::{Value, json};
use warren_page::{Op, Page};
#[path = "sides_drawn.rs"] mod drawn;
pub use drawn::Do;
#[cfg(test)] pub(super) use drawn::Leaf;

/// What was asked of the server.
#[derive(Clone, Debug)]
pub(super) enum Sent { /// how it all is there
    All, /// this one is worn, until then (0: for good)
    Wear(String, i64), /// one that was made here
    Made(String), /// what it is called; it is gone; when they begin; where they are
    Called, Gone, Times, Where }
/// The page everybody starts with.
pub(super) const FIRST: &str = "first";
pub(super) const MOST: usize = 10;
pub(super) const TIMES: usize = 24;
/// The doors from here up are pages of yours that are not worn; and from there up the ones that are ready to be put on (era.rs, `TRIED`).
pub(super) const DOOR: usize = era::TRIED + 512;
pub(super) const READY: usize = era::TRIED + 1024;
/// Moods to begin with: what each is called, its emoji, and the year whose page it is.
pub(super) const MOODS: [(&str, &str, &str); 8] = [("สดใส", "☀️", "2008"), ("อยู่กับเพลง", "🎧", "2016"), ("เหงา", "🌧️", "2014"), ("ออกไปเที่ยว", "🪩", "2009"), ("อยากอยู่เงียบ ๆ", "🌙", "2004"), ("ตั้งใจทำงาน", "📚", "2011"), ("ย้อนวัย", "💾", "1998"), ("จัดเต็ม", "🔥", "2007")];
/// What the page they had is called when there is a second one.
const USUAL: (&str, &str) = ("ปกติ", "🙂");
const DAY: i64 = 86_400_000;
const LATER: &str = "เปลี่ยนในเครื่องนี้แล้ว จะบอกคนอื่นทันทีที่ต่อเน็ตได้";

#[derive(Default)]
pub(super) struct Moods { /// the server knows of them
    pub there: bool, /// which one it is being told of; whether it is asked how it all is, and is to be once more; not before this, on the app's clock; it was said that it does not go
    wearing: Option<String>, asking: bool, again: bool, at: f32, told: bool, /// the clock put this one on while there were hands on the page: it is put on here when they are done
    turn: Option<String>, /// pages came with somebody who has just signed up: whether they are kept is known when the server says whether there is one there
    pub brought: bool, count: u32, /// where the server was told that this machine is. Once: of two that are in different places the one that was opened last is right, and not each in turn
    placed: Option<(String, i32)>, pub sheet: drawn::Sheet }

/// The next one that begins after `now`, by the clock on the wall.
pub(super) fn next_of(times: &[Begins], now: i64, tz: i32) -> Option<(i64, &str)> { begins(times, now, tz, -1..=8).into_iter().find(|b| b.0 > now) }
/// The last one that began by `now`, and after `since`.
fn last_of(times: &[Begins], now: i64, since: i64, tz: i32) -> Option<(i64, &str)> { begins(times, now, tz, -8..=1).into_iter().rev().find(|b| b.0 <= now && b.0 > since) }
fn begins(times: &[Begins], now: i64, tz: i32, days: std::ops::RangeInclusive<i64>) -> Vec<(i64, &str)> {
    let east = i64::from(tz) * 60_000; let today = (now + east).div_euclid(DAY); let mut v: Vec<(i64, &str)> = days.flat_map(|d| { let day = today + d; /* (the first of January 1970 was a Thursday) */ let bit = 1u8 << (day + 3).rem_euclid(7); times.iter().filter(move |t| t.days & bit != 0).map(move |t| (day * DAY + i64::from(t.at) * 60_000 - east, t.side.as_str())) }).collect(); v.sort(); v
}
/// Who somebody is there, as the server says it.
fn who_of(p: &Value) -> Who { Who { name: s(p, "displayName").into(), face: media(s(p, "avatarUrl"), 320, None), line: [s(p, "statusText"), s(p, "mood")].into_iter().map(plain).find(|t| !t.is_empty()).unwrap_or_default(), bio: plain(s(p, "bio")), pronouns: plain(s(p, "pronouns")), ..Who::default() } }
impl Sides {
    fn find(&self, id: &str) -> Option<usize> { self.all.iter().position(|s| s.id == id) }
    /// What happens next, as far as it can be known now.
    fn soon(&self, now: i64, tz: i32) -> Option<(i64, String)> { if self.until == 0 { return next_of(&self.times, now, tz).map(|n| (n.0, n.1.into())); } Some((self.until, last_of(&self.times, self.until, self.since, tz).map(|l| l.1).or(Some(self.back.as_str()).filter(|b| self.find(b).is_some())).unwrap_or(&self.on).into())) }
    /// Is there anything in it that the server does not have?
    pub(super) fn unsent(&self) -> bool { self.owed || self.late || self.all.iter().any(|s| s.new) }
}
impl App {
    /// Has this person more than one?
    pub(super) fn several(&self) -> bool { self.house.sides.all.len() > 1 }
    /// Can they have? (a server from before this round knows nothing of it)
    pub(super) fn may_have_sides(&self) -> bool { !self.net.on() || self.moods.there || self.several() }
    /// The one that is worn here.
    pub(super) fn side_on(&self) -> &str { let s = &self.house.sides; if s.on.is_empty() { FIRST } else { &s.on } }
    pub(super) fn side_at(&self) -> usize { self.house.sides.find(self.side_on()).unwrap_or(0) }
    /// What is said of you goes with the name of the page it is about, once there are several: the clock may be quicker.
    pub(super) fn of_side(&self, mut v: Value) -> Value { if self.several() && !self.house.sides.all[self.side_at()].new { v["side"] = json!(self.side_on()); } v }
    /// The page of one of them, as others see it when it is worn.
    pub(super) fn side_page(&self, side: &str) -> Option<Page> { if side.is_empty() || side == self.side_on() { self.others_see().cloned().or(self.house.rooms[0].era.clone()) } else { self.house.sides.all.iter().find(|s| s.id == side)?.era.clone() } }
    /// The page of one that waits is this one now.
    pub(super) fn rests_as(&mut self, side: &str, page: Option<Page>) { let Some(s) = self.house.sides.all.iter_mut().find(|s| s.id == side) else { return }; s.bare = false; if s.era != page { s.era = page; self.web.tried.clear(); self.web.rev += 1; self.asks.push(Ask::Save); } }

    // ---- which one is worn
    fn who(&self) -> Who { let r = &self.house.rooms[0]; Who { name: r.name.clone(), face: r.face.clone(), line: r.line.clone(), bio: r.bio.clone(), pronouns: r.pronouns.clone(), top: r.top.clone(), chose: r.chose } }
    fn is_who(&mut self, w: Who) { let r = &mut self.house.rooms[0]; if w.name.is_empty() { return; } (r.name, r.face, r.line, r.bio, r.pronouns, r.top, r.chose) = (w.name, w.face, w.line, w.bio, w.pronouns, w.top, w.chose); }
    /// Everything about you that goes with a page is put away with the one that is worn, and comes out with the other.
    fn swap_to(&mut self, id: &str) -> bool {
        if self.side_on() == id { return false; } let Some(k) = self.house.sides.find(id) else { return false }; if self.house.sides.all[k].bare { return false; }
        self.finish(); self.settle_hand(); let was = self.my_page(); let on = self.side_on().to_string(); self.keep_apart(&on); let (era, who, trying) = (self.house.rooms[0].era.clone(), self.who(), self.house.trying.take());
        if let Some(o) = self.house.sides.all.iter_mut().find(|s| s.id == on) { (o.era, o.who, o.trying) = (era, who, trying); }
        let s = &mut self.house.sides.all[k]; let (era, who, trying) = (s.era.clone(), std::mem::take(&mut s.who), s.trying.take()); s.who = who.clone(); self.house.rooms[0].era = era; self.is_who(who); self.house.trying = trying; self.house.sides.on = id.into();
        // nothing that was going on with the page before goes on with this one: not its song, not how far down it was, not the way back to how it was
        if self.web.play.who == Some(0) { self.hush(); } self.web.down.remove(&0); if matches!(self.undoes(), Some(rest::Back::Page(_))) { (self.back, self.notice) = (None, None); }
        self.web.dress.forget(); self.softly(0, was); self.changed(); self.card_later(); true
    }
    /// Are there hands on the page, or on something that goes with it?
    fn at_the_page(&self) -> bool { self.dressing() || self.dress.x > 0.01 || self.web.edit.is_some() || self.mine.face.is_some() || matches!(&self.over, Some(over::Over::Desk(account::Desk::Me))) }
    /// It was put on somewhere else: by the clock, or on another machine.
    fn turns_to(&mut self, id: &str) {
        if id == self.side_on() { self.moods.turn = None; return; } if self.at_the_page() { self.moods.turn = Some(id.into()); return; }
        self.moods.turn = None; /* (where they are chosen it is seen, and nothing is laid over what is pressed there) */ if self.swap_to(id) && !matches!(self.over, Some(over::Over::Moods)) { let t = self.tr("ตอนนี้เป็น {} แล้ว").replace("{}", &self.called_side(self.side_at())); self.tell_as(t); self.asks.push(Ask::Tick); }
    }
    pub(super) fn called_side(&self, k: usize) -> String { self.house.sides.all.get(k).map_or(String::new(), |s| format!("{} {}", s.mark, s.name).trim().to_string()) }
    fn tell_as(&mut self, t: String) { self.notice = Some((t, self.time)); self.back = None; }
    /// Pressed: from this moment on you are that one, for good or until then.
    pub(super) fn put_on(&mut self, id: &str, until: i64) {
        let now = self.now(); let Some(k) = self.house.sides.find(id) else { return }; if self.house.sides.all[k].bare { return self.ask_sides(); } let same = self.side_on() == id; let on = self.side_on().to_string(); self.moods.turn = None;
        // (the same as on the server, worker/sides.ts: for a while on top of for a while goes back to what was there before both)
        let s = &mut self.house.sides; let goes_on = until != 0 && (s.until != 0 || same); if !goes_on { s.since = now; if !same { s.back = on; } } s.until = until;
        self.swap_to(id); self.house.sides.next = self.house.sides.soon(now, self.tz); if self.net.on() { self.house.sides.owed = true; self.moods.at = 0.0; self.sides_go(); } self.asks.extend([Ask::Tick, Ask::Save]);
    }

    // ---- with the server
    pub(super) fn ask_sides(&mut self) { if !self.net.on() { return; } if std::mem::replace(&mut self.moods.asking, true) { self.moods.again = true; } else { self.call(Want::Sides(Sent::All), "GET", "/api/me/sides", None); } }
    /// Something about them is another way there. (What this machine did itself is answered already)
    pub(super) fn sides_moved(&mut self, rev: Option<i64>) { if self.moods.wearing.is_none() && rev.is_none_or(|r| !self.web.keep.rev().is_some_and(|k| k >= r)) { self.ask_sides(); } }
    /// What is still to be told, one thing at a time. (Those that were made here go with the page itself: keep.rs)
    fn sides_go(&mut self) {
        if !self.net.on() || self.moods.wearing.is_some() || self.time < self.moods.at { return; } let s = &self.house.sides; let Some(on) = s.all.get(self.side_at()).filter(|s| !s.new) else { return };
        if s.owed { let (id, until) = (on.id.clone(), s.until); self.moods.wearing = Some(id.clone()); return self.call(Want::Sides(Sent::Wear(id.clone(), until)), "POST", &format!("/api/me/sides/{id}/wear"), Some(json!({ "until": if until == 0 { Value::Null } else { json!(until) } }))); }
        if s.late && !s.all.iter().any(|s| s.new) { let v: Vec<Value> = s.times.iter().map(|t| json!({ "side": t.side, "at": t.at, "days": (0..7).filter(|d| t.days & (1 << d) != 0).map(|d| d + 1).collect::<Vec<u8>>() })).collect(); let mut b = self.where_i_am(); self.moods.placed = Some((self.zone.clone(), self.tz)); b["times"] = json!(v); self.moods.wearing = Some(String::new()); self.call(Want::Sides(Sent::Times), "PUT", "/api/me/sides/times", Some(b)); }
    }
    fn where_i_am(&self) -> Value { if self.zone.is_empty() { json!({ "zone": null, "off": self.tz }) } else { json!({ "zone": self.zone, "off": self.tz }) } }
    /// Every step of the clock.
    pub(super) fn sides_on(&mut self, dt: f32) -> bool {
        if self.house.sides.owed || self.house.sides.late { self.sides_go(); }
        if self.moods.turn.is_some() && !self.at_the_page() && let Some(id) = self.moods.turn.take() { self.turns_to(&id); }
        // nobody is signed in: then it is this app that looks at the clock
        if !self.net.on() && let now = self.now() && now > 0 && self.house.sides.next.as_ref().is_some_and(|n| n.0 <= now) && !self.at_the_page() {
            let to = self.house.sides.next.take().map(|n| n.1).unwrap_or_default(); let s = &mut self.house.sides; (s.until, s.since) = (0, now); let on = self.side_on().to_string(); if on != to { self.house.sides.back = on; } self.turns_to(&to); self.house.sides.next = self.house.sides.soon(now, self.tz); self.asks.push(Ask::Save);
        }
        self.sheet_moves(dt)
    }
    pub(super) fn sides_answer(&mut self, sent: Sent, status: u32, v: &Value) {
        let ok = (200..300).contains(&status); let far = matches!(status, 0 | 408 | 429 | 500..);
        match &sent { Sent::All => { self.moods.asking = false; if std::mem::take(&mut self.moods.again) { self.ask_sides(); } } Sent::Wear(..) | Sent::Times => self.moods.wearing = None, _ => {} }
        match sent {
            Sent::Wear(id, until) => if ok { self.moods.told = false; if self.side_on() == id && self.house.sides.until == until { self.house.sides.owed = false; } } else if far { self.moods.at = self.time + 8.0; if !std::mem::replace(&mut self.moods.told, true) { self.tell(LATER); } } else { self.house.sides.owed = false; self.tell("เปลี่ยนไม่สำเร็จ ลองอีกครั้ง"); self.ask_sides(); },
            Sent::Times => if ok { self.house.sides.late = false; } else if far { self.moods.at = self.time + 8.0; } else { self.house.sides.late = false; self.tell("ตั้งเวลาไม่สำเร็จ ลองอีกครั้ง"); self.ask_sides(); },
            Sent::Made(id) => { self.side_went(&id, ok, far); if ok { self.moods.told = false; if let Some(s) = self.house.sides.all.iter_mut().find(|s| s.id == id) { s.new = false; } } else if !far { self.house.sides.all.retain(|s| s.id != id); if self.house.sides.on == id { let to = self.house.sides.back.clone(); self.house.sides.owed = false; self.back_to(&to); } self.tell(if s(&v["error"], "code") == "too_many" { "มีครบสิบอารมณ์แล้ว ลบอันที่ไม่ใช้ก่อน" } else { "เพิ่มอารมณ์ไม่สำเร็จ ลองอีกครั้ง" }); self.ask_sides(); } else if !std::mem::replace(&mut self.moods.told, true) { self.tell(LATER); } }
            Sent::Called | Sent::Gone if !ok => { self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); self.ask_sides(); }
            _ => {}
        }
        if ok { self.sides_are(v); } self.keep_on();
    }
    /// The one that was worn is not there: whatever was worn before it is.
    fn back_to(&mut self, to: &str) { let to = if self.house.sides.find(to).is_some() { to.to_string() } else { self.house.sides.all.first().map_or(FIRST.into(), |s| s.id.clone()) }; if !self.swap_to(&to) { self.house.sides.on = to; self.changed(); } }
    /// The names of them, with the first screen. The pages are asked for when there is one we do not have.
    pub(super) fn sides_named(&mut self, v: &Value) { if v.is_null() { if !self.several() || self.house.sides.unsent() || self.moods.brought { return; } /* (they were let go on another machine) */ return self.ask_sides(); } self.moods.there = true; self.listed_sides(v); self.ask_sides(); }
    /// Which there are, in their order, and when each begins. What only this machine knows of stays.
    fn listed_sides(&mut self, v: &Value) {
        let mut had = std::mem::take(&mut self.house.sides.all); let first = had.is_empty(); let mut new: Vec<Side> = all(v, "all").iter().map(|d| { let id = s(d, "id"); let mut one = had.iter().position(|h| h.id == id).map_or_else(|| Side { id: id.into(), bare: true, ..Side::default() }, |k| had.remove(k)); (one.name, one.mark, one.new) = (s(d, "name").into(), s(d, "mark").into(), false); one }).collect(); new.extend(had.into_iter().filter(|h| h.new)); let h = &mut self.house.sides; h.all = new;
        if first && let now = s(v, "now") && !now.is_empty() { h.on = now.into(); if let Some(k) = h.find(now) { h.all[k].bare = false; } }
        if !h.late { h.times = all(v, "times").iter().map(|t| Begins { side: s(t, "side").into(), at: t["at"].as_u64().unwrap_or(0).min(1439) as u16, days: all(t, "days").iter().filter_map(Value::as_u64).filter(|d| (1..=7).contains(d)).fold(0, |b, d| b | 1 << (d - 1)) }).collect(); (h.zone, h.off) = (s(v, "zone").into(), v["off"].as_i64().unwrap_or(0) as i32); }
        if !h.owed && !h.late { (h.until, h.back) = (v["until"].as_i64().unwrap_or(0), s(v, "back").into()); h.next = v["next"]["at"].as_i64().map(|at| (at, s(&v["next"], "side").into())); }
        if h.all.len() < 2 && !h.unsent() { *h = Sides::default(); } self.web.rev += 1;
    }
    /// Everything, as the server has it (`SidesRes`, shared/sides.ts). An answer from before something that is known by now says nothing.
    fn sides_are(&mut self, v: &Value) {
        self.moods.there = true; let rev = v["rev"].as_i64().unwrap_or(0); if self.web.keep.rev().is_some_and(|r| r > rev) { return self.ask_sides(); } let list = &v["sides"]; self.listed_sides(list); let now = s(list, "now"); let whole = all(v, "whole");
        // which is worn there is worn here, unless a press here has not got there yet
        if now != self.side_on() && !self.house.sides.owed && self.several() { if let Some(w) = whole.iter().find(|w| s(w, "id") == now) { self.rests_so(now, w); } self.turns_to(now); }
        for w in whole { let id = s(w, "id"); if id != self.side_on() { self.rests_so(id, w); continue; } let w0 = who_of(&w["self"]); let r = &mut self.house.rooms[0];
            if now == id && !w0.name.is_empty() && (&r.name, &r.face, &r.line, &r.bio, &r.pronouns) != (&w0.name, &w0.face, &w0.line, &w0.bio, &w0.pronouns) { (r.name, r.face, r.line, r.bio, r.pronouns) = (w0.name, w0.face, w0.line, w0.bio, w0.pronouns); self.changed(); } self.page_known(rev, (now == id).then_some(v), &w["page"]); }
        // whoever has times has them by the clock of where they are
        let h = &self.house.sides; if !h.times.is_empty() && !h.late && self.now() > 0 && if self.zone.is_empty() { h.zone.is_empty() && h.off != self.tz } else { h.zone != self.zone } { let here = Some((self.zone.clone(), self.tz)); if self.moods.placed != here { let b = self.where_i_am(); self.moods.placed = here; self.call(Want::Sides(Sent::Where), "PUT", "/api/me/sides/zone", Some(b)); } }
        self.asks.push(Ask::Save);
    }
    /// One that waits, as the server has it, with what is still owed done to it.
    fn rests_so(&mut self, id: &str, w: &Value) {
        let page = inward(&w["page"]); let new = who_of(&w["self"]); let Some(k) = self.house.sides.find(id) else { return }; let one = &mut self.house.sides.all[k]; let (top, chose) = (std::mem::take(&mut one.who.top), one.who.chose); let was = std::mem::replace(&mut one.who, Who { top, chose, ..new }); if was.face != self.house.sides.all[k].who.face || was.name != self.house.sides.all[k].who.name { self.web.tried.clear(); }
        if let Some(page) = self.with_owed(id, page.unwrap_or_default()) { self.rests_as(id, Some(page)); }
    }
    /// Somebody said something about you that names the page it is about (your own profile, a change of who you are). True: it is the one that is worn here, and it
    /// can be believed. Else nothing in it is about what is seen here, and it is asked how it all is.
    pub(super) fn of_the_worn(&mut self, side: &Value) -> bool {
        let Some(id) = side.as_str() else { return !self.house.sides.owed }; self.moods.there = true; if self.house.sides.owed || self.moods.turn.is_some() { return false; } if id == self.side_on() { return true; } self.ask_sides(); false
    }
    /// They are another one now, by the word of the server: on another machine, or by the clock.
    pub(super) fn is_worn(&mut self, side: &str, rev: i64) { if self.house.sides.owed || self.web.keep.rev().is_some_and(|r| r >= rev) { return; } if self.house.sides.find(side).is_some_and(|k| !self.house.sides.all[k].bare) { self.turns_to(side); } self.ask_sides(); }

    // ---- making one, naming it, letting it go
    fn new_id(&mut self) -> String { use std::hash::{BuildHasher, Hash, Hasher}; self.moods.count += 1; let mut h = std::hash::RandomState::new().build_hasher(); (self.now(), self.moods.count, self.time.to_bits()).hash(&mut h); let mut n = h.finish(); let mut t = String::from("m"); for _ in 0..10 { t.push(char::from_digit((n % 36) as u32, 36).unwrap_or('0')); n /= 36; } t }
    /// The page of a mood that is ready to be put on: that year's, with their own face in it and nothing else.
    pub(super) fn ready_page(&self, n: usize) -> Page { let mine = self.my_page(); let face = mine.photos.get("me").cloned().or_else(|| Some(self.house.rooms[0].face.clone()).filter(|f| !self.net.on() && !f.is_empty())); let mut ops = vec![Op::Wear { id: MOODS[n.min(MOODS.len() - 1)].2.into(), from: None }]; ops.extend(face.map(|f| Op::Hang { slot: "me".into(), photo: Some(f) })); warren_page::edit_at_home(&Page::default(), &ops).doc }
    /// One more, and it is worn at once. `page`: what it begins with; none: what is worn now, once more.
    pub(super) fn one_more(&mut self, name: String, mark: String, page: Option<Page>) {
        if self.house.sides.all.len() >= MOST { return self.tell("มีครบสิบอารมณ์แล้ว ลบอันที่ไม่ใช้ก่อน"); } if self.at_the_page() { return; }
        if self.house.sides.all.is_empty() { let (name, mark) = (self.tr(USUAL.0).to_string(), USUAL.1.to_string()); let s = &mut self.house.sides; s.all.push(Side { id: FIRST.into(), name, mark, ..Side::default() }); s.on = FIRST.into(); }
        let id = self.new_id(); let era = page.or_else(|| self.side_page(FIRST).filter(|_| self.side_on() == FIRST).or(self.house.rooms[0].era.clone())); let who = self.who(); self.house.sides.all.push(Side { id: id.clone(), name, mark, era, who, new: self.net.on(), ..Side::default() });
        self.put_on(&id, 0); if self.net.on() { self.keep_now(); }
    }
    pub(super) fn call_side(&mut self, k: usize, name: Option<String>, mark: Option<String>) {
        let on = self.net.on(); let Some(s) = self.house.sides.all.get_mut(k) else { return }; let mut b = json!({}); if let Some(n) = name.map(|n| n.trim().chars().take(24).collect::<String>()).filter(|n| !n.is_empty() && *n != s.name) { b["name"] = json!(n); s.name = n; } if let Some(m) = mark.filter(|m| *m != s.mark) { b["mark"] = json!(m); s.mark = m; }
        if b.as_object().is_none_or(|b| b.is_empty()) { return; } let (id, new) = (s.id.clone(), s.new); self.web.rev += 1; self.asks.push(Ask::Save); if on && !new { self.call(Want::Sides(Sent::Called), "PATCH", &format!("/api/me/sides/{id}"), Some(b)); }
    }
    /// It is gone, and its times with it. The last one stays.
    pub(super) fn drop_side(&mut self, k: usize) {
        if self.house.sides.all.len() < 2 { return; } let Some((id, new)) = self.house.sides.all.get(k).map(|s| (s.id.clone(), s.new)) else { return }; let on = self.net.on();
        if self.side_on() == id { let s = &self.house.sides; let to = Some(s.back.clone()).filter(|b| *b != id && s.find(b).is_some()).unwrap_or_else(|| s.all[if k > 0 { k - 1 } else { 1 }].id.clone()); if self.house.sides.all.iter().any(|s| s.id == to && s.bare) { return self.ask_sides(); } self.swap_to(&to); let now = self.now(); let s = &mut self.house.sides; (s.until, s.since, s.owed) = (0, now, on && !new && s.owed); }
        self.no_more(&id); let s = &mut self.house.sides; s.all.retain(|s| s.id != id); s.times.retain(|t| t.side != id); if s.all.len() < 2 { s.times.clear(); } if s.back == id { s.back.clear(); } let now = self.now(); self.house.sides.next = self.house.sides.soon(now, self.tz); if self.house.sides.all.len() < 2 && !on { self.house.sides = Sides::default(); } self.web.tried.clear(); self.web.rev += 1; self.asks.extend([Ask::Save, Ask::Tick]);
        if on && !new { self.call(Want::Sides(Sent::Gone), "DELETE", &format!("/api/me/sides/{id}"), None); }
    }
    /// When each begins, all of it anew.
    pub(super) fn set_times(&mut self, mut times: Vec<Begins>) {
        times.sort_by_key(|t| (t.at, t.days)); times.truncate(TIMES); let now = self.now(); let on = self.net.on(); let s = &mut self.house.sides; s.times = times; if s.until == 0 { s.since = now; } s.late = on; self.house.sides.next = self.house.sides.soon(now, self.tz); self.moods.at = 0.0; self.asks.push(Ask::Save); self.web.rev += 1; self.sides_go();
    }

    // ---- pictures of them
    /// One that waits, or one that is ready to be put on, as it would be: who you are in it, too.
    pub(super) fn try_side(&mut self, k: usize, time: f32) -> Scene {
        let (era, who) = if k >= READY { (Some(self.ready_page(k - READY)), self.who()) } else { match self.house.sides.all.get(k - DOOR) { Some(s) => (s.era.clone(), s.who.clone()), None => (None, self.who()) } };
        let mine = self.who(); let was = std::mem::replace(&mut self.house.rooms[0].era, era); self.is_who(who); let scene = if self.worn(0).is_some() { self.era_door(0, time) } else { self.door(0) }; self.house.rooms[0].era = was; self.is_who(mine); scene
    }

    // ---- moving in and out
    /// Somebody signed up with pages they made before: the one they wear is the one everybody starts with, and the others are made there too. What
    /// was the sample's in them stays with it.
    pub(super) fn sides_brought(&mut self, mut s: Sides, mut clean: impl FnMut(&mut Page)) {
        if s.all.len() < 2 { return; } let on = if s.on.is_empty() { FIRST.to_string() } else { s.on.clone() }; let mut names: Vec<(String, String)> = vec![]; for one in &mut s.all { let id = if one.id == on { FIRST.to_string() } else { self.new_id() }; names.push((std::mem::replace(&mut one.id, id.clone()), id.clone())); one.new = id != FIRST; one.trying = None; one.who = Who::default(); if let Some(e) = &mut one.era { clean(e); } }
        let new = |id: &str| names.iter().find(|n| n.0 == id).map_or(String::new(), |n| n.1.clone()); for t in &mut s.times { t.side = new(&t.side); } if let Some(n) = &mut s.next { n.1 = new(&n.1); } (s.back, s.on, s.late, s.owed) = (new(&s.back), FIRST.into(), !s.times.is_empty(), false); self.house.sides = s; self.moods.brought = true;
    }
    /// The server said whether there is a page there. There is: then what was made before belongs to nobody here.
    pub(super) fn sides_decided(&mut self, theirs: bool) { if !std::mem::take(&mut self.moods.brought) { return; } if theirs { self.house.sides = Sides::default(); } else { let who = self.who(); for s in self.house.sides.all.iter_mut().filter(|s| s.new) { s.who = who.clone(); } self.moods.there = true; } }
    /// The next that was made here and is not there yet, when it may go.
    pub(super) fn side_to_make(&self) -> Option<usize> { if self.moods.brought { return None; } self.house.sides.all.iter().position(|s| s.new) }
    /// What the server is told of it. `page`: as others are to see it.
    pub(super) fn side_as_told(&self, k: usize, page: Value) -> Value { let s = &self.house.sides.all[k]; let first = self.house.sides.all.iter().find(|s| s.id == FIRST); json!({ "id": s.id, "name": s.name, "mark": s.mark, "page": page, "first": first.map(|f| json!({ "name": f.name, "mark": f.mark })) }) }
}
