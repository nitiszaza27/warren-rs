//! Where you are, and how you got there. Five places are roots: nothing lies behind them, so nothing leads back from them.
//! Whatever is opened from one lies on top of it, and goes away the way it came: by the arrow, or by a finger from the left
//! edge. Choosing a place at the foot (or in the bar) starts there anew. Something that already lies behind you is gone back
//! to, never put on top once more: that is what keeps going back from going round in circles.
use super::*;

/// The five, in the order they stand.
pub(super) const ROOTS: [Place; 5] = [Place::Feed, Place::Swipe, Place::Crews, Place::Chats, Place::People];

/// One step: the place, and on a phone the conversation that covers it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Way { pub place: Place, pub chat: Option<To> }

impl App {
    pub(super) fn way(&self) -> Way { Way { place: self.place, chat: if self.place.talks() { self.chat } else { None } } }
    /// Beside a list a conversation is no step of its own; over it, it is.
    fn same(&self, a: Way, b: Way) -> bool { a.place == b.place && (self.wide() || a.chat == b.chat) }
    /// Which of the five you are in.
    pub(super) fn root(&self) -> Place { if ROOTS.contains(&self.place) && (self.wide() || self.trail.is_empty()) { self.place } else { self.trail.first().map_or(Place::Feed, |w| w.place) } }
    /// Which of the five is lit in the bar of a wide window. There it says where you are and not where you came from: a crew is among the crews, and your own page and the settings are none of them.
    pub(super) fn stands_at(&self) -> Option<Place> { match self.place { Place::Crew(_) | Place::Keep(..) => Some(Place::Crews), Place::Page(0) | Place::Settings(_) => None, _ => Some(self.root()) } }
    /// Is there somewhere to go back to?
    pub(super) fn can_back(&self) -> bool { !self.trail.is_empty() }
    /// On a phone, something lies over one of the five: it has the whole window, and the way back is in it.
    pub(super) fn deep(&self) -> bool { !self.wide() && !self.trail.is_empty() }

    /// Goes to a place. A page grows out of the picture of it that was pressed, when there is one.
    pub(super) fn show(&mut self, to: Place) { self.walk(Way { place: to, chat: None }); }
    pub(super) fn walk(&mut self, to: Way) {
        if let Place::Page(i) = to.place && self.house.rooms.get(i).is_some_and(|r| r.bond == Bond::Blocked) { return self.tell("คุณบล็อกคนนี้ไว้"); }
        let story = self.in_story().cloned(); self.clear_off(); let (here, n) = (self.way(), self.trail.len()); self.mine.left.retain(|l| l.0 <= n);
        if ROOTS.contains(&to.place) && to.chat.is_none() { self.trail.clear(); }
        else if !self.same(here, to) {
            if let Some(k) = self.trail.iter().position(|w| self.same(*w, to)) { self.trail.truncate(k); }
            // from one conversation to another: the list is behind both
            else if !(here.chat.is_some() && to.chat.is_some() && here.place == to.place) { self.trail.push(here); if self.trail.len() > 40 { self.trail.remove(1); } }
        }
        // (gone on from a story, the way back leads into it again)
        let now = self.trail.len(); self.mine.left.retain(|l| l.0 <= now); if let Some(r) = story && now > n { self.mine.left.push((now, here.place, r)); }
        self.land(to);
    }
    /// What was open where you were is put away.
    fn clear_off(&mut self) {
        if self.dress.to > 0.0 { self.hands_off(false); } self.put_by();
        self.menu = None; self.pick_shut(); self.unmend(); self.dyeing = false; self.shelf.open = false; self.asks.push(Ask::Blur); self.live = ""; self.card_away();
        if self.over.is_some() { self.over = None; self.lift.set(0.0); }
    }
    pub(super) fn back(&mut self) {
        let story = self.story_behind(); let Some(w) = self.trail.pop() else { return }; let n = self.trail.len(); self.mine.left.retain(|l| l.0 <= n); self.clear_off(); self.land(w);
        // (where the page slides off it, it is there already)
        if let Some(r) = story { self.lift_up(over::Over::Story(r)); if !self.wide() { self.lift.set(1.0); } }
    }
    /// To the place itself, whatever lies on it.
    pub(super) fn to_root(&mut self) { let Some(w) = self.trail.first().copied() else { return }; self.trail.clear(); self.clear_off(); self.land(w); }
    /// Some of what was behind you is no longer there; you do not stay in it either.
    pub(super) fn forget_ways(&mut self, gone: impl Fn(Way) -> bool) {
        self.trail.retain(|w| !gone(*w)); if !gone(self.way()) { return; }
        if self.wide() && self.place.talks() && !gone(Way { place: self.place, chat: None }) { self.chat = None; } else if self.trail.is_empty() { self.show(Place::Feed); } else { self.back(); }
    }
    fn land(&mut self, to: Way) {
        // going past a page and being in it are one page: if it can stay where it is, it does, and only what lay over it goes
        let lay = self.lies_as(self.cur()); let (seen, rests) = (self.cur(), (self.go.x - self.go.to).abs() < 0.02 && self.cover.to == 0.0 && !self.far_down(self.cur()));
        let from = std::mem::replace(&mut self.place, to.place); let wide = self.wide();
        // (beside a list what was open stays open, but a crew begins at its front, and its talks are not among your chats)
        if to.place.talks() { if to.chat.is_some() || !wide || matches!(to.place, Place::Crew(_)) || self.chat.is_some_and(|t| self.crew_of(t).is_some()) { self.chat = to.chat; } }
        // a small window somebody closed on a page is there again the next time they come
        if let Place::Page(i) = to.place && from != to.place { self.web.shut.retain(|w| w.0 != i); }
        // (a crew's pages are one scroll: the next one begins at its top, wherever the one before was left)
        if matches!(to.place, Place::Keep(..)) && from != to.place { self.rolls.remove(&Pane::Keep); }
        match to.place {
            Place::Page(i) => {
                // where there is room it grows out of the picture of it; a phone has one way in, for a page as for everything else: from the right (touch.rs)
                let grows = wide && !from.paged() && self.worn(i).is_some() && self.covers.iter().any(|c| c.0 == i); self.deck = vec![i]; self.go.set(0.0); if grows { self.cover.to = 0.0; } else { self.cover.set(0.0); }
                if from == Place::Swipe && seen == i && rests && self.lies_as(i) == lay { self.out.to = 1.0; } else { self.out.set(1.0); }
                if self.pop == Some(To::One(i)) { self.pop = None; } self.web.down.remove(&i); self.net_visit(i); }
            Place::Swipe => { let at = if from == to.place { 0 } else { self.swipe_from() }; self.deck = self.strangers_and_friends(at); self.go.set(0.0); self.cover.set(0.0); if from == Place::Page(self.cur()) && rests && self.lies_as(self.cur()) == lay { self.out.to = 0.0; } else { self.out.set(0.0); } }
            _ => { self.under = to.place; if wide && matches!(from, Place::Page(i) if self.worn(i).is_some()) { self.cover.to = 1.0; } else { self.cover.set(1.0); } if to.place == Place::Feed { self.net_again(); }
                if let Place::Settings(s) = to.place { if s == settings::Set::List && let Some(r) = self.mine.list.take() && !wide && matches!(from, Place::Settings(_)) { self.rolls.insert(Pane::Settings, r); } self.set_needs(s); }
                if let Place::Crew(c) = to.place { self.net_crew(c); if let Some(t) = self.chat { self.live = "talk"; self.net_open(t); } }
                if to.place == Place::Chats { self.pop = None; if wide && self.chat.is_none() && self.mine.later.is_none() { self.chat = self.talks().first().copied(); } if wide && let Some(to) = self.chat { self.live = "talk"; self.asks.retain(|a| *a != Ask::Blur); self.asks.push(Ask::Focus); self.net_open(to); } } }
        }
        // whoever asked their machine for less movement is there at once
        if self.still { self.cover.set(self.cover.to); self.out.set(self.out.to); } self.measure_up(); self.see();
    }
    /// How much of the window the bars leave, here: it depends on where you are. (On a phone what lies over a place has all of it.)
    pub(super) fn measure_up(&mut self) {
        let wide = self.wide(); let deep = self.deep(); self.top = if deep && !self.place.paged() { self.safe[0].max(self.corner_top()) } else { bar::TOP + self.safe[0] };
        self.foot = if wide { 0.0 } else if deep { self.safe[1] } else { bar::FOOT + self.safe[1] }; self.h = (self.full - self.top - self.foot).max(60.0);
    }
    /// Where the window's own buttons lie in it, nothing else does.
    fn corner_top(&self) -> f32 { if self.corner[1] > 0.0 { bar::TOP } else { 0.0 } }
    /// The window became wide, or stopped being it: a list and what lay on it stand beside each other, or on each other.
    pub(super) fn mend_ways(&mut self, was: bool) {
        let wide = self.wide(); if was == wide { return; }
        if let Place::Crew(_) = self.place && !wide && self.chat.is_some() && self.trail.last().is_none_or(|w| w.place != self.place) { self.trail.push(Way { place: self.place, chat: None }); }
        // an open post is a sheet where there is room for one, and has the window to itself where there is not
        if let Some(over::Over::Post(id)) = self.over.clone() { if !wide { self.over = None; self.lift.set(0.0); self.go_to_post(id); } } else if let Place::Post(n) = self.place && wide && self.over.is_none() { let id = self.house.known.get(n as usize).cloned(); if self.can_back() { self.back(); } else { self.show(Place::Feed); } if let Some(id) = id { self.go_to_post(id); } }
        // a subject beside the list of them, or on it
        if let Place::Settings(s) = self.place { let list = Way { place: Place::Settings(settings::Set::List), chat: None }; if wide { self.trail.retain(|w| !matches!(w.place, Place::Settings(_))); } else if s != settings::Set::List { self.trail.push(list); } }
        if wide { self.trail.retain(|w| !(w.place.talks() && w.chat.is_none() && w.place == self.place)); } else if self.place.talks() && self.chat.is_some() && self.trail.is_empty() { self.trail.push(Way { place: self.place, chat: None }); }
    }
    /// Where a page lies in the window: under the bar where there is one that stays, else all of it, and what the app has to say lies over it.
    pub(super) fn view(&self) -> [f32; 2] { if self.wide() { [self.top, self.h] } else { [0.0, self.full] } }
    /// How far down a page begins, in the window's points: under a phone's clock and what floats over the page there.
    pub(super) fn roof_of_page(&self) -> f32 { if self.wide() { 0.0 } else { self.safe[0] + bar::TOP + 6.0 } }

    /// What the last place looks like, without going there.
    pub(super) fn behind(&mut self) -> Vec<Scene> {
        let trail = self.trail.clone(); let was = (self.place, self.under, self.cover, self.deck.clone(), self.go, self.chat, self.live, self.mouse, self.pop, self.out); self.mouse = [-1.0; 2]; let over = (self.over.take(), self.lift);
        if let Some(r) = self.story_behind() { self.over = Some(over::Over::Story(r)); self.lift.set(1.0); }
        if let Some(w) = self.trail.pop() { self.place = w.place; if w.place.talks() { self.chat = w.chat; } match w.place { Place::Page(i) => { self.deck = vec![i]; self.go.set(0.0); self.cover.set(0.0); self.out.set(1.0); } Place::Swipe => { self.deck = self.strangers_and_friends(self.swipe_from()); self.go.set(0.0); self.cover.set(0.0); self.out.set(0.0); } p => { self.under = p; self.cover.set(1.0); } } }
        self.measure_up(); let brow = (self.touch.brow, self.touch.light.top); let still = self.frame_as_it_is(); (self.touch.brow, self.touch.light.top) = brow; self.trail = trail; (self.place, self.under, self.cover, self.deck, self.go, self.chat, self.live, self.mouse, self.pop, self.out) = was; (self.over, self.lift) = over; self.measure_up(); still
    }
}
