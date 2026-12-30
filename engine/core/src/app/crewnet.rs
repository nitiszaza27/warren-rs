//! Crews as the server has them (docs/api.md §14): what is asked, what comes back, and what comes in over the line. Who may do what is
//! decided there; here only what it said is kept, and a button is there when it said so.
use super::{crews::{Do, Part}, net::{all, encode, media, n, plain, s, Want}, *};
use crate::data::{Rank, Standing, Talk};
use serde_json::{json, Value};

/// What was asked about crews.
#[derive(Clone, Debug)]
pub(super) enum Letter { Mine, /// those that can be found, for these words
    Find(String), /// one, by the server's name for it or its address; and what is opened when it is here
    One(String, bool), /// by a link somebody sent
    Code(String, String), /// where the link leads that lies in a chat: it is shown among the crews, and one stays where one is
    Asked(String, usize), Made, /// anything whose answer is the crew as it is now. `Part`: where one stands when it worked
    Done(usize, Option<Part>), In(usize), Gone(usize), /// it is over, for everybody; a talk or a rank of it was deleted, and where one stands then
    Over(usize), Dropped(usize, Part), People(usize, bool), Person(usize), /// how they stand in it: whoever wrote what a menu is open about
    Whom(usize, usize), Out(usize, usize), Asks(usize), Let(usize, usize), Bans(usize), Board(usize), /// its stories; one taken out of them
    Tales(usize), Untold, Pin(usize), Link(usize), Links(usize), Log(usize), Face(usize), /// a ban lifted, a link ended: gone from its list before the server said so
    Unbanned(usize), Unlinked(usize) }

fn list(v: &Value) -> Vec<String> { v.as_array().map_or(vec![], |a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()) }
fn some(v: &Value) -> Option<Vec<String>> { v.is_array().then(|| list(v)) }

impl App {
    fn ask_crew(&mut self, l: Letter, how: &str, path: &str, body: Option<Value>) { if self.net.on() { self.call(Want::Crew(l), how, path, body); } }
    /// What a page about a crew could not be told, and why in plain words. No `Part`: its board; no crew either: those that can be found.
    pub(super) fn crew_unread(&self, c: usize, p: Option<Part>) -> Option<&'static str> { self.den.missed.iter().find(|m| (m.0, m.1) == (c, p)).map(|m| m.2) }
    fn asked_anew(&mut self, c: usize, p: Option<Part>) { self.den.missed.retain(|m| (m.0, m.1) != (c, p)); }
    /// Pressed there: it is asked for once more.
    pub(super) fn crew_again(&mut self, c: usize, p: Option<Part>) { self.asks.push(Ask::Tick); match p { Some(p) => self.net_part(c, p), None if c == usize::MAX => self.net_find(), None => { let older = self.den.seen.contains(&c); self.net_board(c, older); } } }
    /// The word of the link you came by: one that is only for whoever has a link is not there for anybody without it.
    fn by_link(&self, c: usize) -> String { self.den.code.as_ref().filter(|a| a.0 == c && self.house.crews[c].me.is_none()).map_or(String::new(), |a| format!("?code={}", encode(&a.1))) }
    fn crew_path(&self, c: usize, rest: &str) -> String { format!("/api/crews/{}{rest}", self.house.crews[c].id) }

    // ---- what comes in
    /// What a crew is called and wears, where only that is told: on a post, on a card.
    pub(super) fn crew_lite(&mut self, v: &Value) -> usize {
        let id = s(v, "id"); let i = self.house.find(id).unwrap_or_else(|| { self.house.rooms.push(Room { id: id.into(), bond: Bond::None, crew: true, ..Room::default() }); self.stale.push(true); self.house.rooms.len() - 1 });
        let (name, face, handle, year, hue) = (plain(s(v, "name")), media(s(v, "iconUrl"), 640, None), s(v, "handle").to_string(), s(v, "year").to_string(), v["hue"].as_f64().unwrap_or(0.0) as f32); let whole = keep::inward(&v["page"]); let r = &mut self.house.rooms[i]; let was = (r.name.clone(), r.face.clone(), r.era.clone()); r.crew = true; (r.name, r.face, r.handle) = (name, face, handle);
        // its whole page comes only with the crew by itself: a list says which year it is, and that is enough to be recognised
        if let Some(w) = whole { r.era = Some(w); } else if r.era.as_ref().is_none_or(|e| e.id != year || (e.hue - hue).abs() > 0.01) { r.era = (!year.is_empty()).then(|| Wear { id: year, hue, ..Wear::default() }); }
        if was != (r.name.clone(), r.face.clone(), r.era.clone()) { self.stale[i] = true; self.web.rev += 1; } i
    }
    /// A crew of the server's: found here, or let in. `whole`: its talks are told too.
    fn crew_is(&mut self, v: &Value, whole: bool) -> Option<usize> {
        let id = s(v, "id").to_string(); if id.is_empty() { return None; } self.crew_lite(v); let c = self.house.crews.iter().position(|c| c.id == id).unwrap_or_else(|| { self.house.crews.push(Crew { id: id.clone(), ..Crew::default() }); self.house.crews.len() - 1 });
        let faces: Vec<String> = all(v, "faces").iter().map(|u| { let i = self.meet(u); self.house.rooms[i].id.clone() }).collect(); let m = &v["me"];
        let me = (!m.is_null()).then(|| Standing { ranks: list(&m["ranks"]), can: list(&m["can"]), owner: m["owner"].as_bool() == Some(true), notify: s(m, "notify").into(), hushed: n(m, "hushedUntil") });
        let ranks = all(v, "ranks").iter().map(|r| Rank { id: s(r, "id").into(), name: plain(s(r, "name")), colour: s(r, "colour").into(), can: list(&r["can"]), base: r["base"].as_bool() == Some(true), n: n(r, "n") as u32 }).collect(); let mut talks = vec![];
        for r in all(v, "rooms") {
            let t = s(r, "id").to_string(); let g = self.house.groups.iter().position(|g| g.id == t).unwrap_or_else(|| { self.house.groups.push(Group { id: t.clone(), crew: id.clone(), ..Group::default() }); self.house.groups.len() - 1 }); let to = To::Many(g);
            let here: Vec<String> = all(r, "here").iter().map(|u| { let i = self.meet(u); self.house.rooms[i].id.clone() }).collect(); let look = self.look_from(to, &r["look"]).filter(|l| !l.is_empty()).unwrap_or_else(|| format!("@{id}"));
            { let k = &mut self.house.groups[g]; (k.name, k.out, k.look, k.crew) = (plain(s(r, "name")), false, look, id.clone()); k.who = here.clone(); } self.net.hushed.insert(t.clone(), r["muted"].as_bool() == Some(true));
            let l = &r["last"]; let (line, at) = if l.is_null() { (String::new(), 0) } else { (format!("{}: {}", if s(l, "by") == self.house.rooms[0].id { self.tr("คุณ") } else { s(l, "name") }, plain(s(l, "text")).replace('\n', " ")), n(l, "at")) }; self.read_to(to, s(r, "lastReadMessageId")); self.latest(to, at);
            let new = r["unread"].as_bool() == Some(true); let u = self.house.unread_mut(to); if !new { *u = 0; } else if *u == 0 { *u = 1; }
            self.call_seen(&t, &r["call"]); self.show_seen(&t, &r["watch"]); self.web_seen(&t, &r["web"]); talks.push(Talk { id: t, see: some(&r["see"]), say: some(&r["say"]), slow: n(r, "slow") as u32, mine: r["maySay"].as_bool() == Some(true), named: n(r, "named") as u32, here, line, at });
        }
        if v["stories"].is_object() { self.tales_said(c, &v["stories"]); } else if whole { self.house.crews[c].tales = [0; 2]; }
        if whole { let there: Vec<String> = talks.iter().map(|t| t.id.clone()).collect(); let old: Vec<usize> = (0..self.house.groups.len()).filter(|g| { let k = &self.house.groups[*g]; k.crew == id && !k.out && !there.contains(&k.id) }).collect(); for g in old { self.lose_talk(g); } }
        let was: [Vec<String>; 2] = { let k = &self.house.crews[c]; [k.ranks.iter().map(|r| r.id.clone()).collect(), k.talks.iter().map(|t| t.id.clone()).collect()] }; let k = &mut self.house.crews[c]; if whole || me.is_none() { k.talks = talks; k.ranks = ranks; }
        (k.about, k.join, k.listed, k.rules, k.owner, k.many, k.here, k.last) = (plain(s(v, "about")), s(v, "join").into(), v["listed"].as_bool() == Some(true), list(&v["rules"]), s(v, "ownerId").into(), n(v, "members") as u32, n(v, "here") as u32, n(v, "lastAt")); if v["faces"].is_array() { k.faces = faces; }
        (k.me, k.asked, k.asks, k.out, k.old) = (me, v["asked"].as_bool() == Some(true), n(v, "asks") as u32, false, false); self.web.rev += 1; self.follow(c, &was[0], &was[1]); Some(c)
    }
    /// A talk that is not there any more, or not for you.
    fn lose_talk(&mut self, g: usize) { let to = To::Many(g); if let Some(id) = self.chat_of(to) { self.call_over(&id); self.show_over(&id); } self.gone(g); }
    /// All that you are in. Missing: a server that does not know of crews yet.
    pub(super) fn crews_are(&mut self, v: &Value) {
        let Some(all) = v.as_array() else { return }; self.den.told.clear(); let there: Vec<usize> = all.iter().filter_map(|c| self.crew_is(c, true)).collect(); self.den.known = true;
        for c in 0..self.house.crews.len() { if self.house.crews[c].me.is_some() && !there.contains(&c) { self.crew_gone(c); } } self.asks.push(Ask::Save);
    }
    /// You are not in it any more, or it is over.
    fn crew_gone(&mut self, c: usize) {
        let id = self.house.crews[c].id.clone(); let open = self.house.crews[c].join == "open" && self.house.crews[c].listed; { let k = &mut self.house.crews[c]; k.me = None; k.asked = false; k.talks.clear(); k.ranks.clear(); k.out = !open; }
        self.no_tales(c); let old: Vec<usize> = (0..self.house.groups.len()).filter(|g| self.house.groups[*g].crew == id && !self.house.groups[*g].out).collect(); for g in old { self.lose_talk(g); }
        if !open { self.posts_go(|p| p.crew == id); } self.forget_ways(|w| matches!(w.place, Place::Keep(k, _) if k == c) || !open && w.place == Place::Crew(c)); self.web.rev += 1; self.asks.push(Ask::Save);
    }
    fn crew_by(&self, id: &str) -> Option<usize> { if id.is_empty() { None } else { self.house.crews.iter().position(|c| c.id == id) } }
    pub(super) fn crew_heard(&mut self, t: &str, d: &Value) {
        if t == "CREW" { self.crew_is(&d["crew"], true); self.asks.push(Ask::Save); return; } let Some(c) = self.crew_by(s(d, if d["crewId"].is_null() { "id" } else { "crewId" })) else { return };
        match t {
            "CREW_CHANGED" => self.house.crews[c].old = true, "CREW_GONE" => { let name = self.crew_name(c); let was = self.house.crews[c].me.is_some() && matches!(self.place, Place::Crew(k) | Place::Keep(k, _) if k == c) && !self.den.left; self.den.left = false; self.crew_gone(c); if was { self.notice = Some((format!("{} {name}", self.tr("คุณไม่ได้อยู่ในแก๊งนี้แล้ว")), self.time)); } }
            "CREW_CALL" => self.call_seen(&s(d, "roomId").to_string(), &d["call"]), "CREW_WATCH" => self.show_seen(&s(d, "roomId").to_string(), &d["watch"]), "CREW_WEB" => self.web_seen(&s(d, "roomId").to_string(), &d["web"]),
            // (it comes with the message, which says so itself when its talk is here)
            "CREW_NAMED" => {}
            "CREW_PERSON" => { self.house.crews[c].many = n(d, "members") as u32; let id = s(d, "userId").to_string(); if self.den.of == Some(c) { let new = (!d["person"].is_null()).then(|| self.member(&d["person"])); let at = self.den.people.iter().position(|p| self.house.rooms[p.who].id == id); match (at, new) { (Some(k), Some(m)) => self.den.people[k] = m, (Some(k), None) => { self.den.people.remove(k); } (None, Some(m)) if self.text("crew-who").is_empty() => self.den.people.push(m), _ => {} } } }
            "CREW_HERE" => { self.house.crews[c].here = n(d, "here") as u32; for k in 0..self.house.crews[c].talks.len() { let id = self.house.crews[c].talks[k].id.clone(); let v = &d["rooms"][&id]; if d["rooms"].is_object() { let here: Vec<String> = v.as_array().map_or(vec![], |a| a.iter().map(|u| { let i = self.meet(u); self.house.rooms[i].id.clone() }).collect()); if let Some(To::Many(g)) = self.where_is(&id) { self.house.groups[g].who = here.clone(); } self.house.crews[c].talks[k].here = here; } } }
            "CREW_POST" => if d["gone"].as_bool() == Some(true) { let id = s(d, "postId"); self.house.posts.retain(|p| p.id != id); } else { self.net_board(c, false); },
            "CREW_STORY" => self.tale_heard(c, &d["story"]), "CREW_STORY_GONE" => self.tale_gone(c, s(d, "storyId")),
            _ => {}
        } self.web.rev += 1;
    }
    fn member(&mut self, v: &Value) -> crews::Member { let who = self.meet(&v["user"]); crews::Member { who, ranks: list(&v["ranks"]), owner: v["owner"].as_bool() == Some(true), hushed: n(v, "hushedUntil"), here: v["here"].as_bool() == Some(true) } }

    // ---- what is asked
    pub(super) fn net_crews(&mut self) { if !self.net.waits_for_crews() { self.ask_crew(Letter::Mine, "GET", "/api/crews", None); } }
    /// One is looked at: all of it, and what hangs on its board.
    pub(super) fn net_crew(&mut self, c: usize) { if self.net.on() { let (id, path) = (self.house.crews[c].id.clone(), self.crew_path(c, &self.by_link(c))); self.ask_crew(Letter::One(id, false), "GET", &path, None); self.net_board(c, false); self.den.told.remove(&c); } }
    pub(super) fn ask_tales(&mut self, c: usize) { let path = self.crew_path(c, "/stories"); self.ask_crew(Letter::Tales(c), "GET", &path, None); }
    /// Out of this crew, and nowhere else.
    pub(super) fn net_untell(&mut self, c: usize, story: &str) { let path = self.crew_path(c, &format!("/stories/{story}")); self.ask_crew(Letter::Untold, "DELETE", &path, None); }
    pub(super) fn net_board(&mut self, c: usize, older: bool) {
        if !self.net.on() || self.den.end.contains(&c) && older { return; } let id = self.house.crews[c].id.clone(); let before = if older { self.house.posts.iter().filter(|p| p.crew == id && net::theirs(&p.id)).min_by_key(|p| p.when).map_or(String::new(), |p| format!("?before={}", p.id)) } else { self.den.end.remove(&c); self.by_link(c) };
        if self.den.reading && older { return; } self.den.reading = true; self.asked_anew(c, None); let path = self.crew_path(c, &format!("/posts{before}")); self.ask_crew(Letter::Board(c), "GET", &path, None);
    }
    /// Somebody said where they want to go: an address of a crew, one of its talks, or a link that lets them in.
    pub(super) fn crew_way(&mut self, a: &str, talk: &str) {
        if let Some(c) = (0..self.house.crews.len()).find(|c| { let k = &self.house.crews[*c]; !k.out && (k.id == a || self.crew_room(*c).is_some_and(|i| self.house.rooms[i].handle.eq_ignore_ascii_case(a))) }) { return match self.where_is(talk) { Some(to) => self.act(Act::Open(to)), None => self.show(Place::Crew(c)) }; }
        self.ask_crew(Letter::Code(a.into(), talk.into()), "GET", &format!("/api/crew-invites/{}", encode(a)), None);
    }
    pub(super) fn crew_seek(&mut self) { self.den.seek = self.now() + 300; }
    pub(super) fn net_find(&mut self) { self.asked_anew(usize::MAX, None); if self.den.found.as_ref().is_some_and(Vec::is_empty) { self.den.found = None; } let q = self.text("crew-find").trim().to_string(); if self.lead_typed(&q) { return; } self.ask_crew(Letter::Find(q.clone()), "GET", &format!("/api/crews/find?q={}", encode(&q)), None); }
    pub(super) fn crew_tick(&mut self, now: i64) {
        self.tale_tick(now);
        if self.den.open.as_ref().is_some_and(|o| self.place != Place::Keep(o.0, o.1)) { self.leave_form(); }
        if self.den.seek > 0 && now >= self.den.seek { self.den.seek = 0; if let Place::Keep(c, Part::People) = self.place { self.net_people(c, false); } else { self.net_find(); } }
        // a page one came back to, when that of another crew was open since: what is known is about the other
        if self.net.on() && let Place::Keep(c, p) = self.place && c < self.house.crews.len() { if matches!(p, Part::Asks | Part::Bans | Part::Log | Part::Invite) && self.den.near != Some(c) { self.net_part(c, p); } if matches!(p, Part::People | Part::Person(_)) && self.den.of != Some(c) { self.net_people(c, false); } }
        // something about the one in front of you is new
        if let Place::Crew(c) | Place::Keep(c, _) = self.place && let Some(k) = self.house.crews.get_mut(c) && std::mem::take(&mut k.old) { let (id, path) = (k.id.clone(), self.crew_path(c, &self.by_link(c))); self.ask_crew(Letter::One(id, false), "GET", &path, None); }
        if self.place == Place::Crews && !std::mem::replace(&mut self.den.looked, true) { self.net_find(); if self.den.known && self.house.crews.iter().any(|c| c.old) { self.net_crews(); } } else if self.place != Place::Crews { (self.den.looked, self.den.finding) = (false, false); }
        // (what was said in the chats comes one after the other, and may be here later than the place)
        if self.place == Place::Crews && self.den.known && self.net.on() { let n = self.house.rooms.iter().map(|r| r.talk.len()).sum::<usize>(); if n != std::mem::replace(&mut self.den.sought, n) && let Some((code, by)) = self.leads_look() && code != self.den.led { self.den.led = code.clone(); let path = format!("/api/crew-invites/{}", encode(&code)); self.ask_crew(Letter::Asked(code, by), "GET", &path, None); } }
        // where there are few they are shown with what hangs on their boards: that is read one after the other, once
        if self.place == Place::Crews && self.den.known && !self.den.reading && self.net.on() { let mine = |c: &&crate::data::Crew| c.me.is_some() && !c.out; if self.house.crews.iter().filter(mine).count() <= crews::FEW && let Some(c) = (0..self.house.crews.len()).find(|c| mine(&&self.house.crews[*c]) && !self.den.seen.contains(c) && self.crew_unread(*c, None).is_none()) { self.net_board(c, false); } }
        // (whoever has nobody here is shown where somebody is)
        if self.net.on() && self.den.known && self.den.found.is_none() && !self.den.greeted && matches!(self.place, Place::Feed | Place::Swipe | Place::Chats | Place::People) && self.friendless() && !self.net.coming() { self.den.greeted = true; self.net_find(); }
    }
    /// How somebody stands in a crew, by the name nobody else has.
    pub(super) fn net_whom(&mut self, c: usize, i: usize) { let path = self.crew_path(c, &format!("/people?q={}", encode(&self.house.rooms[i].handle))); self.ask_crew(Letter::Whom(c, i), "GET", &path, None); }
    pub(super) fn net_people(&mut self, c: usize, more: bool) {
        if !self.net.on() { return; } if self.den.of != Some(c) { self.den.people.clear(); (self.den.of, self.den.met) = (Some(c), false); } self.asked_anew(c, Some(Part::People)); let q = self.text("crew-who").trim().trim_start_matches('@').to_string(); let mut path = format!("/people?q={}", encode(&q)); if more { let Some(a) = self.den.after.clone() else { return }; path.push_str(&format!("&after={}", encode(&a))); } let path = self.crew_path(c, &path); self.ask_crew(Letter::People(c, more), "GET", &path, None);
    }
    /// What a page about a crew needs besides the crew.
    pub(super) fn net_part(&mut self, c: usize, p: Part) {
        if !self.net.on() || c >= self.house.crews.len() { return; }
        self.asked_anew(c, Some(p)); if matches!(p, Part::Asks | Part::Bans | Part::Log | Part::Invite) && self.den.near != Some(c) { (self.den.waiting, self.den.banned, self.den.log, self.den.links, self.den.near) = (None, None, None, None, Some(c)); }
        match p { Part::People | Part::Person(_) => self.net_people(c, false), Part::Asks => { let path = self.crew_path(c, "/asks"); self.den.waiting = None; self.ask_crew(Letter::Asks(c), "GET", &path, None); } Part::Bans => { let path = self.crew_path(c, "/bans"); self.den.banned = None; self.ask_crew(Letter::Bans(c), "GET", &path, None); } Part::Log => { let path = self.crew_path(c, "/log"); self.den.log = None; self.ask_crew(Letter::Log(c), "GET", &path, None); } Part::Invite => { self.den.links = None; self.ask_way_in(); } _ => {} }
    }
    /// A link of the kind that was chosen; the server gives the same one again when it has not been used.
    /// A link that lets anybody in, for as long as the crew is there.
    pub(super) fn net_way_in(&mut self, c: usize) { let path = self.crew_path(c, "/invites"); self.ask_crew(Letter::Link(c), "POST", &path, Some(json!({}))); }
    pub(super) fn ask_way_in(&mut self) { let Place::Keep(c, Part::Invite) = self.place else { return }; self.asked_anew(c, Some(Part::Invite)); if self.den.link.as_ref().is_some_and(|l| l.0 == c) { self.den.link = None; } let (d, u) = self.den.kind; let mut b = json!({}); if d > 0 { b["days"] = json!(d); } if u > 0 { b["uses"] = json!(u); } let path = self.crew_path(c, "/invites"); self.asks.push(Ask::Tick); self.ask_crew(Letter::Link(c), "POST", &path, Some(b)); }
    fn ask_links(&mut self, c: usize) { let path = self.crew_path(c, "/invites"); self.ask_crew(Letter::Links(c), "GET", &path, None); }
    /// Does it: what one can do about a crew, as the server is told of it.
    pub(super) fn net_crew_do(&mut self, d: Do) {
        let id = |a: &App, i: usize| a.house.rooms[i].id.clone();
        match d {
            Do::Join(c) => { let body = self.den.code.clone().filter(|k| k.0 == c).map_or(json!({}), |k| json!({ "code": k.1 })); let path = self.crew_path(c, "/me"); self.ask_crew(Letter::In(c), "PUT", &path, Some(body)); }
            Do::Leave(c) => { let path = self.crew_path(c, "/me"); self.den.left = true; self.ask_crew(Letter::Gone(c), "DELETE", &path, None); }
            Do::End(c) => { let path = self.crew_path(c, ""); self.den.left = true; self.ask_crew(Letter::Over(c), "DELETE", &path, None); }
            Do::Hand(c, i) => { let (path, body) = (self.crew_path(c, "/hand"), json!({ "userId": id(self, i) })); self.ask_crew(Letter::Done(c, Some(Part::People)), "POST", &path, Some(body)); }
            Do::Notify(c, k) => { let path = self.crew_path(c, "/me"); self.ask_crew(Letter::Done(c, None), "PATCH", &path, Some(json!({ "notify": crews::HEARD[k as usize].0 }))); }
            Do::Give(c, i, _) => { let ranks = self.den.people.iter().find(|p| p.who == i).map_or(vec![], |p| p.ranks.clone()); let path = self.crew_path(c, &format!("/people/{}", id(self, i))); self.ask_crew(Letter::Person(c), "PATCH", &path, Some(json!({ "ranks": ranks }))); }
            Do::Hush(c, i, m) => { let path = self.crew_path(c, &format!("/people/{}", id(self, i))); self.ask_crew(Letter::Person(c), "PATCH", &path, Some(json!({ "hushMinutes": m }))); }
            Do::Out(c, i, ban) => { let path = self.crew_path(c, &format!("/people/{}", id(self, i))); self.ask_crew(Letter::Out(c, i), "DELETE", &path, Some(if ban { json!({ "ban": true, "tidy": "day" }) } else { json!({}) })); }
            Do::Let(c, i, yes) => { let path = self.crew_path(c, &format!("/asks/{}", id(self, i))); self.ask_crew(Letter::Let(c, i), if yes { "PUT" } else { "DELETE" }, &path, None); }
            Do::Unban(c, i) => { let path = self.crew_path(c, &format!("/bans/{}", id(self, i))); self.ask_crew(Letter::Unbanned(c), "DELETE", &path, None); }
            Do::Up(c, Part::Rank(k)) if k > 0 => { let mut ids: Vec<String> = self.house.crews[c].ranks.iter().filter(|r| !r.base).map(|r| r.id.clone()).collect(); if k < ids.len() { ids.swap(k, k - 1); let path = self.crew_path(c, "/ranks/order"); self.ask_crew(Letter::Done(c, None), "PUT", &path, Some(json!({ "ranks": ids }))); } }
            Do::Up(c, Part::Talk(k)) if k > 0 => { let mut ids: Vec<String> = self.house.crews[c].talks.iter().map(|t| t.id.clone()).collect(); if k < ids.len() { ids.swap(k, k - 1); let path = self.crew_path(c, "/rooms/order"); self.ask_crew(Letter::Done(c, None), "PUT", &path, Some(json!({ "rooms": ids }))); } }
            Do::Drop(c, Part::Rank(k)) => if let Some(r) = self.house.crews[c].ranks.get(k) { let path = self.crew_path(c, &format!("/ranks/{}", r.id)); self.ask_crew(Letter::Dropped(c, Part::Ranks), "DELETE", &path, None); },
            Do::Drop(c, Part::Talk(k)) => if let Some(t) = self.house.crews[c].talks.get(k) { let path = self.crew_path(c, &format!("/rooms/{}", t.id)); self.ask_crew(Letter::Dropped(c, Part::Menu), "DELETE", &path, None); },
            Do::Unlink(c, n) => if let Some(l) = self.den.links.as_mut().filter(|l| n < l.len()).map(|l| l.remove(n)) { if self.den.link.as_ref().is_some_and(|(_, u)| u.ends_with(&l.code)) { self.den.link = None; } let path = self.crew_path(c, &format!("/invites/{}", encode(&l.code))); self.ask_crew(Letter::Unlinked(c), "DELETE", &path, None); },
            Do::Mute(c, k) => if let Some(t) = self.house.crews[c].talks.get(k) { let id = t.id.clone(); let on = !self.net.hushed.get(&id).copied().unwrap_or(false); self.net.hushed.insert(id.clone(), on); self.call(Want::Quiet, "PATCH", &format!("/api/channels/{id}/mine"), Some(json!({ "muted": on }))); },
            Do::Pin(k) => { let p = &self.house.posts[k]; if let Some(c) = self.crew_by(&p.crew.clone()) { let (path, how) = (self.crew_path(c, &format!("/posts/{}/pin", self.house.posts[k].id)), if self.house.posts[k].pinned { "PUT" } else { "DELETE" }); self.ask_crew(Letter::Pin(c), how, &path, None); } }
            _ => {}
        }
    }
    /// What stands in a form goes out.
    pub(super) fn net_crew_save(&mut self, c: usize, p: Part) {
        let t = |a: &App, id: &str| a.text(id).trim().to_string(); let f = self.den.form.clone(); let who = |v: &Option<Vec<String>>| v.as_ref().map_or(Value::Null, |v| json!(v));
        match p {
            Part::Make => { let id = self.name_it(); let b = json!({ "name": t(self, "crew-name"), "about": t(self, "crew-about"), "join": crews::JOIN[f.join].0, "listed": f.listed, "year": era::ERAS[f.year].0, "lang": if self.lang == crate::say::Lang::Thai { "th" } else { "en" }, "nonce": id }); self.ask_crew(Letter::Made, "POST", "/api/crews", Some(b)); }
            Part::Front => { let rules: Vec<String> = t(self, "crew-rules").lines().map(str::trim).filter(|l| !l.is_empty()).take(8).map(String::from).collect(); let mut b = json!({ "name": t(self, "crew-name"), "about": t(self, "crew-about"), "rules": rules }); let h = t(self, "crew-handle").trim_start_matches('@').to_string(); if !h.is_empty() && self.crew_room(c).is_some_and(|i| self.house.rooms[i].handle != h) { b["handle"] = json!(h); } if self.crew_may(c, "keep") { b["join"] = json!(crews::JOIN[f.join].0); b["listed"] = json!(f.listed); } let path = self.crew_path(c, ""); self.ask_crew(Letter::Done(c, Some(Part::Menu)), "PATCH", &path, Some(b));
                let now = self.crew_room(c).and_then(|i| self.house.rooms[i].era.as_ref()).map(|e| e.id.clone()).unwrap_or_default(); if now != era::ERAS[f.year].0 { let path = self.crew_path(c, "/page"); let id = self.house.crews[c].id.clone(); self.ask_crew(Letter::One(id, true), "PUT", &path, Some(json!({ "ops": [{ "do": "wear", "id": era::ERAS[f.year].0 }] }))); } }
            Part::Rank(k) => { let b = json!({ "name": t(self, "rank-name"), "colour": f.colour, "can": f.can }); let (how, path) = match self.house.crews[c].ranks.get(k) { Some(r) => ("PATCH", self.crew_path(c, &format!("/ranks/{}", r.id))), None => ("POST", self.crew_path(c, "/ranks")) }; self.ask_crew(Letter::Done(c, Some(Part::Ranks)), how, &path, Some(b)); }
            Part::Talk(k) => { let b = json!({ "name": t(self, "talk-name"), "see": who(&f.see), "say": who(&f.say), "slow": f.slow }); let (how, path) = match self.house.crews[c].talks.get(k) { Some(t) => ("PATCH", self.crew_path(c, &format!("/rooms/{}", t.id))), None => ("POST", self.crew_path(c, "/rooms")) }; self.ask_crew(Letter::Done(c, Some(Part::Menu)), how, &path, Some(b)); }
            _ => {}
        }
    }
    /// A picture of the crew was chosen.
    pub(super) fn crew_face(&mut self, c: usize, key: &str, cut: Option<[f32; 4]>) { if self.net.on() { self.den.busy = true; self.put_piece(Want::Crew(Letter::Face(c)), "icon", key, cut); } else if let Some(i) = self.crew_room(c) { self.house.rooms[i].face = key.into(); self.stale[i] = true; } self.asks.push(Ask::Tick); }

    pub(super) fn crew_answer(&mut self, l: Letter, status: u32, v: &Value) {
        let ok = (200..300).contains(&status); self.den.busy = false; self.asks.push(Ask::Tick);
        // what was deleted is done like anything else, and said
        if let Letter::Dropped(c, p) = l { self.crew_answer(Letter::Done(c, Some(p)), status, v); if ok { self.tell("ลบแล้ว"); } return; }
        if let Letter::Board(c) = l { self.den.reading = false; if status == 403 { self.den.seen.insert(c); self.den.end.insert(c); } }
        // what is shown is older than what the server knows: it is asked for again, and what it said is said
        if status == 404 && matches!(l, Letter::Code(..)) { return self.tell("ลิงก์นี้ใช้ไม่ได้แล้ว"); }
        // what a page waits for and does not get, it says itself, with a way to ask again
        let page = match &l { Letter::Asks(c) => Some((*c, Some(Part::Asks))), Letter::Bans(c) => Some((*c, Some(Part::Bans))), Letter::Log(c) => Some((*c, Some(Part::Log))), Letter::Link(c) => Some((*c, Some(Part::Invite))), Letter::People(c, false) => Some((*c, Some(Part::People))), Letter::Board(c) if status != 403 => Some((*c, None)), Letter::Find(q) if q == self.text("crew-find").trim() => Some((usize::MAX, None)), _ => None };
        if !ok && let Some((c, p)) = page { let t = desk::unread(status, v); self.asked_anew(c, p); self.den.missed.push((c, p, t)); if status == 403 && let Some(k) = self.house.crews.get_mut(c) { k.old = true; } if p == Some(Part::People) && !self.den.people.is_empty() { self.tell(t); } }
        if !ok && page.is_none() && !matches!(l, Letter::Mine | Letter::Find(_) | Letter::Asked(..) | Letter::Board(_) | Letter::Tales(_) | Letter::Whom(..)) { let e = &v["error"]; let t = if s(e, "code") == "taken" { Some("ที่อยู่นี้มีแก๊งอื่นใช้แล้ว") } else if e["fields"]["handle"].is_string() { Some("ที่อยู่ใช้ได้แค่ a ถึง z ตัวเลข และ _ อย่างน้อย 3 ตัว") } else { desk::refusal(v) }.unwrap_or(if status == 0 { "ต่อเน็ตไม่ได้ ลองอีกครั้ง" } else { "ทำไม่สำเร็จ ลองอีกครั้ง" }); /* (what was filled in says it itself; anything else is said where one is) */ let form = matches!(l, Letter::Done(..) | Letter::Made) && (self.before_on() || matches!(self.place, Place::Keep(..))); if form { self.den.wrong = Some(t); } else { self.tell(t); } if let Letter::Done(c, _) | Letter::Person(c) | Letter::Out(c, _) | Letter::In(c) | Letter::Pin(c) = l && let Some(k) = self.house.crews.get_mut(c) { k.old = true; if let Letter::Person(c) = l { self.net_people(c, false); } } }
        match l {
            Letter::Mine if ok => self.crews_are(&v["crews"]),
            Letter::Find(q) if ok && q == self.text("crew-find").trim() => { let found: Vec<usize> = all(v, "crews").iter().filter_map(|c| self.crew_is(c, false)).collect(); if q.is_empty() { self.den.doors = Some(found.clone()); } self.den.found = Some(found); }
            Letter::One(id, page) => if ok { if page { if let Some(i) = self.house.find(&id) && let Some(w) = keep::inward(&v["page"]) { self.house.rooms[i].era = Some(w); self.stale[i] = true; self.web.rev += 1; } } else { self.crew_is(&v["crew"], true); } self.asks.push(Ask::Save); } else if status == 404 && let Some(c) = self.crew_by(&id) { self.crew_gone(c); },
            Letter::Asked(code, by) => if ok { let c = &v["crew"]; let known = c["join"].is_string(); if let Some(k) = self.crew_is(c, known) && self.den.code.is_none() { self.den.code = Some((k, code)); self.den.asker = Some(by); } },
            Letter::Code(code, talk) => if ok { let c = &v["crew"]; let known = c["join"].is_string(); if let Some(k) = self.crew_is(c, known) { match self.where_is(&talk).filter(|_| self.house.crews[k].me.is_some()) { Some(to) => self.act(Act::Open(to)), None => { self.den.code = Some((k, code)); self.den.asker = None; self.show(Place::Crew(k)); } } } },
            Letter::Made => if ok && let Some(c) = self.crew_is(&v["crew"], true) { for f in ["crew-name", "crew-about"] { self.texts.remove(f); } self.den.before = None; self.trail.clear(); self.place = Place::Crews; self.show(Place::Crew(c)); self.asks.push(Ask::Save); },
            Letter::Done(c, to) => if ok { if to.is_some() { (self.den.open, self.den.kept) = (None, None); } self.crew_is(&v["crew"], true); self.asks.push(Ask::Save);
                // a talk that was just made is what one wanted to be in: it is open now, and what it was made on is not behind it
                if let Some(to) = v["roomId"].as_str().and_then(|t| self.where_is(t)) && matches!(self.place, Place::Keep(k, _) if k == c) { self.show(Place::Crew(c)); self.trail.retain(|w| !matches!(w.place, Place::Keep(k, _) if k == c)); return self.act(Act::Open(to)); }
                if let Some(p) = to && matches!(self.place, Place::Keep(k, q) if k == c && q != p) { if self.can_back() { self.back(); } else { self.show(Place::Keep(c, p)); } } },
            Letter::In(c) => if ok { self.crew_is(&v["crew"], true); let k = &self.house.crews[c]; if k.me.is_some() { self.den.code = None; self.net_board(c, false); } else { self.tell("ขอเข้าแล้ว มีคนรับเมื่อไหร่จะบอก"); } self.asks.push(Ask::Save); },
            Letter::Gone(c) => if ok { self.crew_gone(c); self.tell("ออกจากแก๊งแล้ว"); } else { self.den.left = false; },
            // (nobody finds it any more, however open it was: there is no front to go back to)
            Letter::Over(c) => if ok { self.house.crews[c].listed = false; self.crew_gone(c); self.tell("เลิกแก๊งแล้ว"); } else { self.den.left = false; },
            Letter::People(c, more) => if ok && self.den.of == Some(c) { self.den.met = true; let new: Vec<crews::Member> = all(v, "people").iter().map(|p| self.member(p)).collect(); if !more { self.den.people.clear(); } for m in new { if !self.den.people.iter().any(|p| p.who == m.who) { self.den.people.push(m); } } self.den.after = v["after"].as_str().map(String::from); },
            Letter::Whom(c, i) => if ok { let list: Vec<crews::Member> = all(v, "people").iter().map(|p| self.member(p)).collect(); self.den.one = list.into_iter().find(|m| m.who == i).map(|m| (c, m)); },
            Letter::Person(c) => if ok { let m = self.member(&v["person"]); self.quieted(c, &m); if self.den.of == Some(c) && let Some(p) = self.den.people.iter_mut().find(|p| p.who == m.who) { *p = m; } },
            Letter::Out(c, i) => if ok { self.den.people.retain(|p| p.who != i); self.forget_ways(|w| w.place == Place::Keep(c, Part::Person(i))); },
            Letter::Asks(c) => if ok && self.den.near == Some(c) { let list = if v["asks"].is_array() { all(v, "asks") } else { all(v, "people") }; let who = list.iter().map(|a| if a["user"].is_null() { self.meet(a) } else { self.meet(&a["user"]) }).collect(); self.den.waiting = Some(who); },
            Letter::Let(c, i) => if ok { if !v["crew"].is_null() { self.crew_is(&v["crew"], true); } if let Some(w) = &mut self.den.waiting { w.retain(|k| *k != i); } if v["crew"].is_null() { let k = &mut self.house.crews[c]; k.asks = k.asks.saturating_sub(1); } } else if status != 0 && self.den.near == Some(c) { self.net_part(c, Part::Asks); },
            Letter::Bans(c) => if ok && self.den.near == Some(c) { let list = if v["bans"].is_array() { all(v, "bans") } else { all(v, "people") }; let who = list.iter().map(|a| if a["user"].is_null() { self.meet(a) } else { self.meet(&a["user"]) }).collect(); self.den.banned = Some(who); },
            Letter::Tales(c) => if ok { self.tales_are(c, v); },
            Letter::Board(c) => if ok { let id = self.house.crews[c].id.clone(); let list = all(v, "posts"); if list.is_empty() || list.len() < 10 { self.den.end.insert(c); } if v["pinned"].is_array() { for p in &mut self.house.posts { if p.crew == id { p.pinned = false; } } } self.posts(all(v, "pinned"), false); self.posts(list, false); for p in all(v, "pinned") { let id = s(p, "id"); if let Some(p) = self.house.posts.iter_mut().find(|p| p.id == id) { p.pinned = true; } } self.den.seen.insert(c); },
            Letter::Link(c) => { if ok { self.den.link = Some((c, s(v, "url").into())); self.ask_links(c); } self.asked_into(c); }
            Letter::Links(c) => if ok && self.den.near == Some(c) { let v = all(v, "invites").iter().map(|l| crews::Entry { code: s(l, "code").into(), by: self.meet(&l["by"]), until: n(l, "until"), uses: l["uses"].as_u64().map(|u| u as u32), used: n(l, "used") as u32 }).collect(); self.den.links = Some(v); },
            // (it is still there: the list says so again)
            Letter::Unbanned(c) => if !ok && self.den.near == Some(c) { self.net_part(c, Part::Bans); }, Letter::Unlinked(c) => if !ok && self.den.near == Some(c) { self.net_part(c, Part::Invite); }, Letter::Pin(c) => if !ok { self.net_board(c, false); },
            Letter::Log(c) => if ok && self.den.near == Some(c) { let mut log = vec![]; for e in all(v, "log") { let who = |a: &mut App, k: &str| if e[k].is_object() { let i = a.meet(&e[k]); a.name(i) } else { a.house.find(s(e, k)).map_or(String::new(), |i| a.name(i)) }; let (by, whom) = (who(self, "by"), who(self, "whom")); let about = ["name", "rank", "room"].iter().find_map(|k| e["about"][k].as_str()).unwrap_or("").to_string(); log.push((by, s(e, "what").to_string(), if whom.is_empty() { about } else { whom }, n(e, "at"))); } self.den.log = Some(log); },
            Letter::Face(c) => if ok { let (path, up) = (self.crew_path(c, ""), s(&v["upload"], "id").to_string()); self.ask_crew(Letter::Done(c, None), "PATCH", &path, Some(json!({ "iconUploadId": up }))); },
            _ => {}
        }
    }
}
