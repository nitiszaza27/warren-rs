//! Being together out loud: a call. In a talk of a crew nobody is rung (docs/api.md §17): whoever is in it is seen there, and the others come in. Between friends and in a group it rings (ring.rs).
//! Sound and moving pictures are carried by a page the shell keeps (engine/live); here is only who is in a call, what is wanted of that page
//! (`App::live`, whole, every time it is another) and what it says (`App::live_said`). Both are written down in engine/live/src/wire.ts.
use super::{bar::{solid, Tone}, era::hex, icons, net::{all, n, s}, suit::Suit, *};
use serde_json::Value;

/// In somebody's browser, where the system's settings are not ours to open.
const WEB: bool = cfg!(target_arch = "wasm32");

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Do { /// come in, and go
    In(To), Out, Mic, /// your camera, and the other one a phone has
    Cam, Turn, /// what is on your own screen, and by what you are heard and hear: what there is, and one of them (0: microphones, 1: loudspeakers)
    Share, /// show something else of it instead
    Swap, Gear, By(u8, usize), /// one plays or sings, and nothing of it is noise
    Plays, /// hear nobody, and everybody again; try the microphone, in the place where it is chosen
    Deaf, Try, /// one picture larger than the rest, or not any more
    Big(usize, bool), /// back to where they are
    There, /// the system does not let us: to where that is changed
    Allow(&'static str), /// the same place on the website, in their browser
    Web(To), /// what went wrong was read
    Read, /// not now, to whoever rings
    No, /// what was done together one after the other in a chat, one by one (from the first of them on), or as one line again
    Each(To, usize) }

/// How somebody is in a call, as the call says.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct How { pub muted: bool, pub listens: bool, /// they hear nobody just now
    pub deaf: bool, /// their camera is on, and what is on their screen
    pub cam: bool, pub screen: bool, /// nothing new comes of their screen just now
    pub held: bool }
/// What one shows of one's screen, as far as the system says it (wire.ts, `Shows`).
#[derive(Clone, Debug, Default, PartialEq)]
struct Shown { /// it was chosen
    got: bool, what: String, name: String, still: bool, held: bool }
/// A call that is on: how many, since when, who (all of them only for whoever is in it), and the server's word on it for the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Call { pub n: usize, pub since: i64, pub who: Vec<String>, /// who is being rung and has not come yet
    pub rings: Vec<String>, pub how: HashMap<String, How>, /// whose screens each of them has before them. Nobody is in it whose app does not say
    pub sees: HashMap<String, Vec<String>>, raw: Option<Value> }
impl Call { /// who shows theirs, but for oneself
    fn screens(&self, me: &str) -> Vec<String> { self.who.iter().filter(|w| *w != me && self.how.get(*w).is_some_and(|h| h.screen)).cloned().collect() } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum On { #[default] Coming, Here, Again }
/// What became of the microphone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Mic { #[default] Off, Asking, On, Denied, Missing, Listen }
/// What became of the camera. It is off when one comes in, always.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Cam { #[default] Off, Asking, On, Denied, Missing }
/// The one you are in. `turn` counts each coming in: the page does not begin one again by itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Mine { pub id: String, turn: u32, /// somebody else was in it with you
    met: bool, /// how long the other one of a call of two has been gone: it is over for both then
    gone: f32, pub on: On, pub mic: Mic, /// you hear nobody, until you want to again
    pub deaf: bool, /// it should be on, and the one at the back; and how it is
    pub show: bool, pub back: bool, pub cam: Cam, /// the same of your screen
    pub share: bool, pub screen: Cam, /// how often another thing was wanted instead; what it is that is shown
    swap: u32, shows: Shown }
#[derive(Default)]
pub(super) struct Together { /// this shell can carry sound. Where none can there is no button for it
    pub can: bool, /// this machine can show others its own screen; the microphones and loudspeakers it has; and whether one is looking at those
    pub screens: bool, gear: [Vec<String>; 2], geared: bool, /// the microphone is being tried: how loud it hears, and whether it heard anything yet
    pub tries: bool, pub hear: f32, heard: bool, /// one plays or sings: the sound goes out as it is, with nothing taken for noise. For this call only
    pub plays: bool, /// by the server's name for the conversation
    pub calls: HashMap<String, Call>, /// it rings for you (ring.rs)
    pub(super) ring: Option<super::ring::Rung>, pub mine: Option<Mine>, turn: u32, /// the page has not been told how it should be now
    pub(super) new: bool, pub loud: Vec<String>, /// how far each sticker has grown, for whoever is heard right now
    swell: HashMap<String, f32>, /// how each moving picture is shaped, "<who>:video", as far as something of it came
    shapes: HashMap<String, f32>, /// where they lie in this frame, and where the page was told they do
    pub panes: Vec<Pict>, laid: Vec<Pict>, big: Option<(usize, bool)>, /// somebody's screen is large by itself, unless it was put down
    flat: bool, /// where it did not work, and why
    why: Option<(String, &'static str)>, /// what was done together in a chat and is shown one by one: the first of each run
    pub(super) each: HashSet<String>, /// how high the window's own top is, and how much of the strip under it is out
    pub roof: f32, strip: f32, /// the page is there, or is being made; since when nothing moves; the system asked for its memory back
    pub page: bool, pub still: f32, short: bool, at: (Place, Option<To>, Option<To>), /// what lies under a screen that is swept aside is drawn without it
    pub bare: bool }

/// What the page is told.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Live { /// it is wanted, or will be in a moment. Making it stops the window for a while, so it is asked for while nothing moves (`page_on`)
    page: bool, /// "in": it rings here; "out": it rings there; "": nothing does
    ring: &'static str, call: Option<InCall>, /// the browser one is in with others
    tab: Option<super::browse::Tab>, panes: Vec<Pict>, /// the app is in front of everything (one's own whole screen is not shown live in it then)
    front: bool }
/// A place for a moving picture, in points of the window; `cut`: only this much of it is to be seen; `whole`: nothing of it is cut off its sides.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pict { pub who: String, pub kind: &'static str, pub at: [f32; 4], cut: [f32; 4], round: f32, whole: bool }
impl Together { /// something of that picture is here
    pub(super) fn comes(&self, key: &str) -> bool { self.shapes.contains_key(key) } }
impl Pict { /// the browser one is in with others: nobody's
    pub(super) fn tab(at: [f32; 4], cut: [f32; 4], round: f32) -> Pict { Pict { who: String::new(), kind: "tab", at, cut, round, whole: true } } }
#[derive(Clone, Debug, PartialEq, Serialize)]
struct InCall { id: String, turn: u32, me: String, crew: bool, mic: bool, deaf: bool, tries: bool, plays: bool, cam: &'static str, screen: bool, swap: u32, by: By, hush: Vec<String>, state: Option<Value> }
#[derive(Clone, Debug, PartialEq, Serialize)]
struct By { mic: String, out: String }

const STRIP: f32 = 44.0; /// how high it is where it says what you show
const SHARED: f32 = 54.0;
/// The pill beside the microphones by which one is tried, and how many bars it has.
const TRY: usize = usize::MAX; const PLAYS: usize = usize::MAX - 1; const BARS: usize = 12;
/// The frame round somebody's picture: at its top and sides, and at its foot, where their name is.
pub(super) const RIM: f32 = 5.0;
pub(super) const SILL: f32 = 28.0;
const TILT: [f32; 5] = [-0.05, 0.06, -0.03, 0.04, -0.06];
/// In words, whatever the page or the server said.
fn reason(code: &str) -> &'static str {
    match code { "calls_resting" => "เดือนนี้คุยกันจนครบแล้ว อีกไม่กี่วันเปิดใหม่", "call_full" => "ในนี้เต็มแล้ว เข้าได้ทีละ 25 คน", "gone" => "สัญญาณหายไปนาน เลยหลุดออกมา", "replaced" => "คุณเข้าจากอีกเครื่องแล้ว", "calls_not_configured" => "ตรงนี้ยังคุยเสียงไม่ได้", "rate_limited" => "ถี่ไปหน่อย รอแป๊บแล้วลองใหม่", "not_found" | "forbidden" => "ห้องนี้เข้าไม่ได้แล้ว", _ => "ต่อเน็ตไม่ติด เลยเข้าไม่ได้" }
}

impl App {
    // ---- between here and the page
    /// The shell has the page that carries sound.
    pub fn carries(&mut self, on: bool) { self.together.can = on; }
    /// How the page should be now; None: as it was last told.
    pub fn live(&mut self) -> Option<Live> {
        if !std::mem::take(&mut self.together.new) && self.together.panes == self.together.laid { return None; } let panes = self.together.panes.clone(); self.together.laid = panes.clone(); let me = self.house.rooms[0].id.clone(); let mic = !self.house.mum; let [heard, out] = self.house.by.clone();
        let k = self.enlarged(); let panes = panes.into_iter().map(|p| Pict { at: p.at.map(|v| v * k), cut: p.cut.map(|v| v * k), round: p.round * k, ..p }).collect();
        Some(Live { front: self.front, page: self.together.page, ring: self.rings(), panes, tab: self.tab_wanted().filter(|_| self.together.page), call: self.together.mine.as_ref().filter(|_| self.together.page).map(|m| InCall { id: m.id.clone(), turn: m.turn, me, crew: self.where_is(&m.id).is_none_or(|t| self.crew_of(t).is_some()), mic, deaf: m.deaf, tries: self.together.tries, plays: self.together.plays, cam: if !m.show { "" } else if m.back { "back" } else { "front" }, screen: m.share, swap: m.swap, by: By { mic: heard, out }, hush: vec![], state: self.together.calls.get(&m.id).and_then(|c| c.raw.clone()) }) })
    }
    /// What the page said.
    pub fn live_said(&mut self, text: &str) {
        let Ok(v) = serde_json::from_str::<Value>(text) else { return }; let id = s(&v, "id");
        match s(&v, "t") {
            // it began (once more): it knows nothing yet
            "up" => { self.together.new = true; self.together.screens = v["screen"].as_bool() == Some(true) && !cfg!(target_os = "ios"); } // (a page on iOS 27 says that it can, and in the simulator not one picture came of it, with "others see your screen" written there: an iPhone shows its screen by an extension of the app, and we have none)
            "gear" => { let of = |k: &str| -> Vec<String> { all(&v, k).iter().filter_map(|n| n.as_str().map(|n| net::plain(n).trim().to_string())).filter(|n| !n.is_empty()).take(12).collect() }; self.together.gear = [of("mics"), of("outs")]; }
            "call" => { let Some(m) = self.together.mine.as_mut().filter(|m| m.id == id) else { return }; match s(&v, "status") { "joining" => m.on = On::Coming, "on" => m.on = On::Here, "again" => m.on = On::Again, _ => { let why = s(&v, "why").to_string(); let id = id.to_string(); self.call_lost(&id, (!why.is_empty()).then(|| reason(&why))); } } }
            "state" => self.call_is(&v["state"]),
            "mine" => if let Some(m) = &mut self.together.mine { let was = m.screen; m.mic = match s(&v, "mic") { "asking" => Mic::Asking, "on" => Mic::On, "denied" => Mic::Denied, "none" => Mic::Missing, "listen" => Mic::Listen, _ => Mic::Off }; m.cam = match s(&v, "cam") { "asking" => Cam::Asking, "on" => Cam::On, "denied" => Cam::Denied, "none" => Cam::Missing, _ => Cam::Off }; m.screen = match s(&v, "screen") { "asking" => Cam::Asking, "on" => Cam::On, "denied" => Cam::Denied, _ => Cam::Off }; let w = &v["shows"]; let yes = |k: &str| w[k].as_bool() == Some(true); m.shows = Shown { got: w.is_object(), what: s(w, "as").chars().take(8).collect(), name: net::plain(s(w, "name")).trim().chars().take(80).collect(), still: yes("still"), held: yes("held") };
                let (now, had) = (m.screen, m.share); if now == Cam::Off && had { m.share = false; self.together.new = true; /* (by the system's own button, or what was shown is gone. Whoever only closed the question knows) */ if was == Cam::On { self.tell("หยุดแชร์แล้ว"); } } },
            "tab" => self.web_said(&v),
            "short" => if self.together.mine.is_none() { self.together.short = true; if self.together.page { self.together.page = false; self.together.new = true; } },
            "pics" => self.together.shapes = v["shapes"].as_object().map_or(HashMap::new(), |o| o.iter().filter_map(|(k, r)| Some((k.clone(), r.as_f64()? as f32))).collect()),
            "hears" => if self.together.tries { let v = v["v"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0) as f32; let t = &mut self.together; t.hear = v.max(t.hear * 0.8); t.heard |= v > 0.3; self.web.rev += 1; self.asks.push(Ask::Tick); },
            "loud" => self.together.loud = all(&v, "who").iter().filter_map(|w| w.as_str().map(String::from)).collect(),
            _ => {}
        }
    }
    /// Out of it without having wanted to be.
    fn call_lost(&mut self, id: &str, why: Option<&'static str>) {
        if self.together.mine.as_ref().is_none_or(|m| m.id != id) { return; } let there = self.at_call(); self.call_left(); let Some(why) = why else { return };
        self.together.why = Some((id.into(), why)); if !there { self.tell(why); }
    }
    /// You are not in it any more: it is said here before the server says it.
    fn call_left(&mut self) { self.try_over();
        let Some(m) = self.together.mine.take() else { return }; let me = self.house.rooms[0].id.clone(); self.together.new = true; self.together.loud.clear(); self.together.panes.clear(); self.together.shapes.clear(); self.together.big = None; self.together.flat = false; self.together.geared = false; self.together.plays = false;
        if let Some(c) = self.together.calls.get_mut(&m.id) { c.raw = None; c.how.clear(); if c.who.contains(&me) { c.who.retain(|w| *w != me); c.n = c.n.saturating_sub(1); } if c.n == 0 { self.together.calls.remove(&m.id); } }
    }
    /// Whoever was signed in is gone, and the call with them.
    pub(super) fn call_nobody(&mut self) { let t = &mut self.together; (t.mine, t.why, t.ring, t.new) = (None, None, None, true); t.calls.clear(); t.loud.clear(); t.panes.clear(); self.show_nobody(); self.web_nobody(); }

    // ---- what the server says
    /// A call you are in, or one of a chat: all of it.
    pub(super) fn call_is(&mut self, d: &Value) {
        let id = s(d, "channelId").to_string(); if id.is_empty() { return; } for u in all(d, "people") { self.meet(u); } let who: Vec<String> = all(d, "participants").iter().filter_map(|p| p.as_str().map(String::from)).collect();
        let me = &self.house.rooms[0].id; let others = who.iter().any(|w| w != me); if let Some(m) = self.together.mine.as_mut().filter(|m| m.id == id) { m.met |= others; self.together.new = true; } let rings: Vec<String> = all(d, "ringing").iter().filter_map(|p| p.as_str().map(String::from)).collect(); self.rung_by(&id, &who, &rings); if who.is_empty() { self.together.calls.remove(&id); return; }
        let how = all(d, "media").iter().map(|m| (s(m, "userId").to_string(), How { muted: m["muted"].as_bool() == Some(true), listens: m["listens"].as_bool() == Some(true), deaf: m["deafened"].as_bool() == Some(true), cam: m["video"].as_bool() == Some(true), screen: m["screen"].as_bool() == Some(true), held: m["held"].as_bool() == Some(true) })).collect(); let sees = all(d, "media").iter().filter_map(|m| Some((s(m, "userId").to_string(), m["watches"].as_array()?.iter().filter_map(|w| w.as_str().map(String::from)).collect()))).collect();
        let me = self.house.rooms[0].id.clone(); let old = self.together.calls.get(&id).map_or(vec![], |c| c.screens(&me)); let mine = self.together.mine.as_ref().is_some_and(|m| m.id == id); let call = Call { n: who.len(), since: n(d, "startedAt"), who, rings, how, sees, raw: Some(d.clone()) }; let new = call.screens(&me); self.together.calls.insert(id, call); /* (a second one does not push the first aside) */ if mine && !new.iter().any(|w| old.contains(w)) && !self.shares_now() && let Some(i) = new.first().and_then(|w| self.house.find(w)) { self.screen_begins(i); }
    }
    /// The same for a talk of a crew whose call you are not in: only who is there. Null: nobody.
    pub(super) fn call_seen(&mut self, id: &str, v: &Value) {
        // (whoever is in it is told more than this, by the call itself)
        if self.together.mine.as_ref().is_some_and(|m| m.id == id) && self.together.calls.get(id).is_some_and(|c| c.raw.is_some()) { return; } if v.is_null() { self.together.calls.remove(id); return; }
        let who: Vec<String> = all(v, "who").iter().map(|u| { let i = self.meet(u); self.house.rooms[i].id.clone() }).collect(); self.together.calls.insert(id.into(), Call { n: n(v, "n") as usize, since: n(v, "since"), who, ..Call::default() });
    }
    pub(super) fn call_over(&mut self, id: &str) { self.together.calls.remove(id); self.ring_over(id); let alone = self.together.mine.as_ref().is_some_and(|m| m.id == id && !m.met) && self.where_is(id).is_some_and(|t| self.crew_of(t).is_none()); self.call_lost(id, Some(if alone { "ไม่มีคนรับ" } else { "จบแล้ว ไม่มีใครอยู่ในนี้" })); }
    /// All the calls there are in your chats, when the line is new.
    pub(super) fn calls_are(&mut self, v: &[Value]) { self.together.ring = None; let old: Vec<String> = self.together.calls.keys().filter(|id| !self.where_is(id).is_some_and(|t| self.crew_of(t).is_some())).cloned().collect(); for id in old { self.together.calls.remove(&id); } for c in v { self.call_is(c); } }

    // ---- who and where
    pub(super) fn call_at(&self, to: To) -> Option<&Call> { self.together.calls.get(&self.chat_of(to)?) }
    pub(super) fn call_to(&self) -> Option<To> { self.where_is(&self.together.mine.as_ref()?.id) }
    pub(super) fn in_call(&self, to: To) -> bool { self.together.mine.is_some() && self.call_to() == Some(to) }
    /// They are on the window already: the talk they are in is open.
    fn at_call(&self) -> bool { let Some(to) = self.call_to() else { return false }; self.place.talks() && self.chat == Some(to) || self.pop == Some(to) }
    fn away(&self) -> bool { self.together.mine.is_some() && !self.at_call() || self.show_away() || self.web_away() }
    /// You may say something there; else you would only listen.
    fn may_talk(&self, to: To) -> bool { self.crew_of(to).is_none_or(|_| self.crew_silent(to).is_none()) }
    /// Where nobody is yet: there is a button to begin.
    pub(super) fn can_begin(&self, to: To) -> bool { self.together.can && self.net.on() && self.call_at(to).is_none() && !self.in_call(to) && if self.crew_of(to).is_some() { self.may_talk(to) } else { self.close(to) } }
    /// Everybody there, the others first, you at the end.
    pub(super) fn there(&self, to: To) -> Vec<usize> { let mut v: Vec<usize> = self.call_at(to).map_or(vec![], |c| c.who.iter().filter_map(|w| self.house.find(w)).filter(|i| self.house.rooms[*i].bond != Bond::Blocked).collect()); let mine = self.in_call(to); v.retain(|i| *i != 0); if mine || self.call_at(to).is_some_and(|c| c.who.contains(&self.house.rooms[0].id)) { v.push(0); } v }
    fn swell(&self, i: usize) -> f32 { self.together.swell.get(&self.house.rooms[i].id).copied().unwrap_or(0.0) }
    /// "แป้ง โจ้ กับอีก 2 คน"
    fn who_there(&self, to: To) -> String { self.few(&self.there(to), self.call_at(to).map_or(0, |c| c.n)) }
    pub(super) fn few(&self, who: &[usize], n: usize) -> String {
        let n = n.max(who.len()); let name = |i: usize| if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) };
        match (who, n) { ([], n) => format!("{n} {}", self.tr("คน")), ([a], 1) => name(*a), ([a, b], 2) => format!("{} {} {}", name(*a), self.tr("กับ"), name(*b)), ([a], n) => format!("{} {}", name(*a), self.tr("กับอีก {} คน").replace("{}", &(n - 1).to_string())), ([a, b, ..], n) => format!("{} {} {}", name(*a), name(*b), self.tr("กับอีก {} คน").replace("{}", &(n - 2).to_string())) }
    }
    fn how_long(&self, to: To) -> String { let m = self.call_at(to).map_or(0, |c| (self.now() - c.since).max(0) / 60_000); if m < 1 { self.tr("เพิ่งเริ่มคุยกัน").into() } else if m < 60 { self.tr("คุยกันมา {} นาที").replace("{}", &m.to_string()) } else { self.tr("คุยกันมา {} ชั่วโมง").replace("{}", &(m / 60).to_string()) } }

    // ---- doing things
    pub(super) fn be(&mut self, d: Do) {
        match d {
            Do::In(to) => { if self.together.ring.as_ref().is_some_and(|r| self.chat_of(to).as_deref() == Some(r.id.as_str())) { self.together.ring = None; self.together.new = true; } let Some(id) = self.chat_of(to).filter(|_| self.together.can) else { return self.ready_for(to) }; if !self.at_call() || !self.in_call(to) { if self.pop != Some(to) && !(self.place.talks() && self.chat == Some(to)) { self.act(Act::Open(to)); } } if self.in_call(to) { return; }
                // what plays would be heard by everybody
                self.call_left(); self.hush(); self.clip_hushed(); let t = &mut self.together; t.turn += 1; (t.mine, t.why, t.new) = (Some(Mine { id, turn: t.turn, ..Mine::default() }), None, true); }
            Do::Out => self.call_left(),
            Do::Mic => { let Some(m) = &mut self.together.mine else { return }; if m.mic == Mic::Listen { return; } self.house.mum ^= true; m.mic = if self.house.mum { Mic::Off } else { Mic::Asking }; self.together.new = true; self.asks.push(Ask::Save); }
            Do::Cam => { let Some(m) = &mut self.together.mine else { return }; m.show ^= true; m.cam = if m.show { Cam::Asking } else { Cam::Off }; self.together.new = true; }
            Do::Turn => { let Some(m) = &mut self.together.mine else { return }; m.back ^= true; self.together.new = true; }
            Do::Share => { let Some(m) = &mut self.together.mine else { return }; m.share ^= true; (m.screen, m.shows) = (if m.share { Cam::Asking } else { Cam::Off }, Shown::default()); let on = m.share; self.together.new = true; if on { self.screen_begins(0); } }
            Do::Swap => { let Some(m) = self.together.mine.as_mut().filter(|m| m.share) else { return }; m.swap += 1; self.together.new = true; }
            Do::Gear => if cfg!(target_os = "ios") { self.asks.push(Ask::Route); } else { self.together.geared ^= true; self.try_over(); },
            Do::Deaf => { let Some(m) = &mut self.together.mine else { return }; m.deaf ^= true; self.together.new = true; }
            Do::Plays => { let t = &mut self.together; t.plays ^= true; t.new = true; if t.plays { self.tell("เสียงไปครบทุกอย่างแล้ว ใส่หูฟังด้วย จะได้ไม่มีเสียงสะท้อน"); } }
            Do::Try => if self.together.tries { self.try_over(); } else { let t = &mut self.together; (t.tries, t.heard, t.hear, t.new) = (true, false, 0.0, true); },
            Do::By(k, n) => { let k = usize::from(k.min(1)); let Some(name) = self.together.gear[k].get(n).cloned() else { return }; self.house.by[k] = if self.house.by[k] == name { String::new() } else { name }; self.together.new = true; self.asks.push(Ask::Save); }
            // (one screen alone is as wide as an upright phone already: it is larger when the phone lies on its side)
            Do::Big(_, true) if self.turns_for_it() && self.call_to().is_some_and(|t| self.pictures(t).len() == 1) => self.tell("หมุนเครื่องเป็นแนวนอน แล้วจะเห็นเต็มจอ"),
            Do::Big(i, s) => { let on = self.is_big(i, s); let t = &mut self.together; (t.big, t.flat) = if on { (None, true) } else { (Some((i, s)), false) }; }
            Do::There => if let Some(to) = self.call_to() { self.over = None; self.act(Act::Open(to)); },
            Do::Allow(what) => self.asks.push(Ask::Allow { what }), Do::Web(to) => self.asks.push(Ask::Open { url: format!("{}/app{}", more::SITE, self.way_to(to)) }), Do::Read => self.together.why = None, Do::No => self.not_now(), Do::Each(to, k) => if let Some(id) = self.house.talk(to).get(k).map(|m| m.id.clone()) && !self.together.each.remove(&id) { self.together.each.insert(id); },
        } self.asks.push(Ask::Tick);
    }
    pub(super) fn being(&self, d: Do) -> Option<String> {
        Some(match d { Do::In(to) => format!("{} {}", self.tr(if self.rung_in(to) { "รับสาย" } else if self.crew_of(to).is_none() && self.call_at(to).is_none() { "โทรหา" } else if self.may_talk(to) { "คุยเสียงใน" } else { "เข้าไปฟังใน" }), self.title(to)), Do::Out => self.tr(if self.call_to().is_some_and(|t| self.crew_of(t).is_none()) { "วางสาย" } else { "ออกจากวงคุย" }).into(), Do::Mic => self.tr(if self.house.mum { "เปิดไมค์" } else { "ปิดไมค์" }).into(), Do::Cam => self.tr(if self.cam_on() { "ปิดกล้อง" } else { "เปิดกล้อง" }).into(), Do::Turn => self.tr("สลับกล้องหน้าหลัง").into(), Do::Deaf => self.tr(if self.deafened() { "กลับมาฟัง" } else { "ไม่ฟังเสียงตอนนี้" }).into(), Do::Plays => self.tr("เล่นดนตรี").into(), Do::Try => self.tr(if self.together.tries { "เลิกลองไมค์" } else { "ลองไมค์" }).into(), Do::Share => self.tr(if self.sharing() { "หยุดแชร์หน้าจอ" } else { "แชร์หน้าจอ" }).into(), Do::Swap => self.tr("แชร์อย่างอื่นแทน").into(), Do::Gear => self.tr("เลือกไมค์และลำโพง").into(), Do::By(k, n) => self.together.gear[usize::from(k.min(1))].get(n).cloned().unwrap_or_default(), Do::Big(i, screen) => { let n = if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) }; format!("{} {n}", self.tr(match (self.is_big(i, screen), screen) { (true, false) => "ย่อภาพของ", (false, false) => "ขยายภาพของ", (true, true) => "ย่อหน้าจอของ", (false, true) => "ขยายหน้าจอของ" })) + &self.screen_note(i).or(self.screen_live(i).then_some("สด")).filter(|_| screen).map_or(String::new(), |t| format!(", {}", self.tr(t))) }, Do::There => format!("{} {}", self.tr("กลับไปที่"), self.call_to().map_or(String::new(), |t| self.title(t))), Do::Allow(_) => self.tr(if WEB { "ลองอีกครั้ง" } else { "เปิดให้ใช้ไมค์" }).into(), Do::Web(to) => format!("{} {}", self.tr("เข้าไปทางเว็บ"), self.title(to)), Do::Read => self.tr("ปิด").into(), Do::No => self.tr("ไม่รับ").into(), Do::Each(to, k) => self.tr(if self.house.talk(to).get(k).is_some_and(|m| self.together.each.contains(&m.id)) { "ย่อเป็นบรรทัดเดียว" } else { "ดูทีละอย่าง" }).into() })
    }
    /// Is the microphone on? (what somebody who listens to the window is told of its button)
    pub(super) fn mic_on(&self) -> bool { self.together.mine.is_some() && !self.house.mum }
    pub(super) fn is_big(&self, i: usize, screen: bool) -> bool { self.call_to().is_some_and(|t| self.biggest(&self.pictures(t)) == Some((i, screen))) }
    pub(super) fn sharing(&self) -> bool { self.together.mine.as_ref().is_some_and(|m| m.share) }
    /// The others can see it, or will in a moment: it was chosen what it is.
    fn shares_now(&self) -> bool { self.together.mine.as_ref().is_some_and(|m| m.share && (m.screen == Cam::On || m.screen == Cam::Asking && m.shows.got)) }
    /// From the press on there is a place for it, also while the system still asks which window it should be.
    fn shares_soon(&self) -> bool { self.together.mine.as_ref().is_some_and(|m| m.share && matches!(m.screen, Cam::On | Cam::Asking)) }
    /// Somebody began to show their screen, and nobody did before: that is what everybody is here for now.
    fn screen_begins(&mut self, i: usize) { let first = i != 0 || self.together.mine.as_ref().and_then(|m| self.together.calls.get(&m.id)).is_none_or(|c| c.screens(&self.house.rooms[0].id).is_empty()); if first { (self.together.big, self.together.flat) = (Some((i, true)), false); } }
    /// Is this the one by which one is heard, or hears?
    pub(super) fn is_by(&self, k: u8, n: usize) -> bool { let k = usize::from(k.min(1)); self.together.gear[k].get(n).is_some_and(|g| *g == self.house.by[k]) }
    /// There is something to choose here: a phone asks its own system.
    fn chooses(&self) -> bool { cfg!(target_os = "ios") || self.together.gear.iter().any(|g| !g.is_empty()) }
    pub(super) fn deafened(&self) -> bool { self.together.mine.as_ref().is_some_and(|m| m.deaf) }
    fn try_over(&mut self) { let t = &mut self.together; if t.tries { (t.tries, t.hear, t.new) = (false, 0.0, true); } }
    pub(super) fn cam_on(&self) -> bool { self.together.mine.as_ref().is_some_and(|m| m.show && !matches!(m.cam, Cam::Denied | Cam::Missing)) }
    /// Somebody can be seen, or will be in a moment.
    fn shows(&self, to: To, i: usize) -> bool { if i == 0 { self.cam_on() } else { self.how(to, i).cam } }
    fn how(&self, to: To, i: usize) -> How { self.call_at(to).and_then(|c| c.how.get(&self.house.rooms[i].id).copied()).unwrap_or_default() }
    /// Everything there is to be seen in it: whose, and whether it is their screen. Yourself at the end. (One's own screen stands where the others see it: round 53, whoever showed one saw nothing at all of it.)
    fn pictures(&self, to: To) -> Vec<(usize, bool)> { let who = self.there(to); let screens = who.iter().filter(|i| **i != 0 && self.how(to, **i).screen).map(|i| (*i, true)).chain((who.contains(&0) && self.shares_soon()).then_some((0, true))); screens.chain(who.iter().filter(|i| self.shows(to, **i)).map(|i| (*i, false))).collect() }
    pub(super) fn together_on(&mut self, dt: f32) -> bool {
        let mut on = self.other_gone(dt); let to = if self.away() && !self.wide() { 1.0 } else { 0.0 }; let t = &mut self.together;
        if t.strip != to { t.strip += (to - t.strip) * (dt * 16.0).min(1.0); if (to - t.strip).abs() < 0.01 { t.strip = to; } on = true; self.safe[0] = self.together.roof + self.strip_high(); self.measure_up(); self.web.rev += 1; }
        let t = &mut self.together; for w in &t.loud { t.swell.entry(w.clone()).or_insert(0.001); } let loud = &t.loud; t.swell.retain(|w, x| { let to = if loud.contains(w) { 1.0 } else { 0.0 }; *x += (to - *x) * (dt * 18.0).min(1.0); *x > 0.01 }); on || !t.swell.is_empty()
    }
    /// Two were talking and one of them hung up: nobody sits on alone at a receiver. A moment is left to whoever only loaded their page once more.
    fn other_gone(&mut self, dt: f32) -> bool {
        let gone = self.hung_up(); let Some(m) = self.together.mine.as_mut() else { return false }; if !gone { m.gone = 0.0; return false; } m.gone += dt; if m.gone > 4.0 { self.call_left(); } true
    }
    /// The other one was here, and is not any more.
    fn hung_up(&self) -> bool { let Some(m) = &self.together.mine else { return false }; m.met && self.call_to().is_some_and(|to| matches!(to, To::One(_)) && self.call_at(to).is_some_and(|c| c.n < 2 && c.rings.is_empty())) }
    /// Whether the page should be there. A web view takes its time the first time (seconds, on a phone that has much to do), so whoever has a crew or a friend has it made once, when the app has come to rest, and it stays; if the
    /// system is short of memory it goes (`"short"`), and is made again where people talk or could begin to. Never while something moves: the window stands still for a moment.
    pub(super) fn page_on(&mut self, moves: bool) {
        let now = self.time; let at = (self.place, self.chat, self.pop); if at != self.together.at || moves || self.touch.moves() || self.press.is_some() { self.together.still = now; self.together.at = at; } if self.together.page { return; } let calm = now - self.together.still;
        let wait = if self.together.mine.is_some() || self.in_any_web() { 0.05 } else if !self.together.can || !self.net.on() { return } else { let here = self.pop.or(self.chat.filter(|_| self.place.talks())); if self.together.ring.is_some() { 0.05 } else if here.is_some_and(|to| self.call_at(to).is_some()) || self.heard_here() { 0.35 } else if here.is_some_and(|to| self.crew_of(to).is_some() && self.can_begin(to)) { 1.5 } else if !self.together.short && (self.house.crews.iter().any(|c| c.me.is_some()) || self.house.rooms.iter().any(|r| r.bond == Bond::Friend)) { 4.0 } else { return } };
        if calm >= wait { self.together.page = true; self.together.new = true; }
    }
    /// The front of a crew is open, and somebody talks in one of its talks.
    fn heard_here(&self) -> bool { matches!(self.place, Place::Crew(k) if self.house.crews.get(k).is_some_and(|c| c.me.is_some() && c.talks.iter().any(|t| self.together.calls.contains_key(&t.id)))) }
    pub(super) fn strip_high(&self) -> f32 { (STRIP * self.together.strip).round() }

    // ---- how it looks
    /// Somebody as they are where people talk: their sticker, and while they are heard it grows and will not stand still.
    pub(super) fn sticker(&mut self, pen: &mut Pen, i: usize, k: usize, c: [f32; 2], z: f32) {
        let up = self.swell(i); let z = z * (1.0 + 0.14 * up); let turn = TILT[k % 5] + (self.time * 13.0 + k as f32).sin() * 0.05 * up;
        match self.dressy(i) { Some(o) => { let a = self.cloth(&o).accent; if up > 0.0 { pen.dot(c, z * (0.5 + 0.17 * up), [a[0], a[1], a[2]], 0.55 * up); } self.stamp(pen, &o, c, z, turn); } None => { let k = self.tone().ink; if up > 0.0 { pen.dot(c, z * (0.5 + 0.12 * up), k, 0.35 * up); } self.portrait(pen, i, [c[0] - z / 2.0, c[1] - z / 2.0], z, None); } }
    }
    /// The first few of them, one behind the other. Gives back how wide that is.
    fn bunch(&mut self, pen: &mut Pen, to: To, [x, cy]: [f32; 2], z: f32, most: usize) -> f32 { let who: Vec<usize> = self.there(to).into_iter().take(most).collect(); let step = z * 0.74; for (k, i) in who.iter().enumerate().rev() { self.sticker(pen, *i, k, [x + z / 2.0 + k as f32 * step, cy], z); } z + who.len().saturating_sub(1) as f32 * step }
    /// A round button with a sign on it. `on`: filled.
    pub(super) fn round_key(&mut self, pen: &mut Pen, at: [f32; 2], r: f32, path: &'static str, on: [f32; 4], ink: [f32; 3], act: Act) { let q = [at[0] - r, at[1] - r, r * 2.0, r * 2.0]; pen.flat(q, on, r, 0, 0.0, None); self.glow(pen, q, r); pen.icon(at, path, r * 0.98, ink, 1.0); let e = (22.0 - r).max(0.0); self.hot(pen, [q[0] - e, q[1] - e, q[2] + e * 2.0, q[3] + e * 2.0], act); }
    /// The microphone, the camera and the way out, from the right end of a line. Gives back where they begin.
    fn keys_of(&mut self, pen: &mut Pen, [end, cy]: [f32; 2], r: f32, c: &Tone) -> f32 {
        let red = hex(bar::RED); let sign = if self.call_to().is_some_and(|t| self.crew_of(t).is_none()) { icons::HANG } else { icons::OUT }; self.round_key(pen, [end - r, cy], r, sign, red, WHITE, Act::Be(Do::Out)); let mut x = end - r * 2.0 - 8.0; if self.together.mine.as_ref().is_some_and(|m| m.mic == Mic::Listen) { return x; }
        let off = self.house.mum || self.together.mine.as_ref().is_some_and(|m| matches!(m.mic, Mic::Denied | Mic::Missing)); let p = [c.paper[0], c.paper[1], c.paper[2]]; let dim = |k: usize| p[k] * 0.78 + c.ink[k] * 0.22; let (on, ink) = if off { ([dim(0), dim(1), dim(2), 1.0], c.ink) } else { (solid(c.ink), p) }; self.round_key(pen, [x - r, cy], r, if off { icons::MIC_OFF } else { icons::MIC }, on, ink, Act::Be(Do::Mic)); x -= r * 2.0;
        // (in a small place there is only the way to turn it off)
        let shown = self.cam_on(); if r < 20.0 && !shown && !self.shares_now() { return x; } if r >= 20.0 || shown { x -= 8.0; let (on, ink) = if shown { (solid(c.ink), p) } else { ([dim(0), dim(1), dim(2), 1.0], c.ink) }; self.round_key(pen, [x - r, cy], r, if shown { icons::CAM } else { icons::CAM_OFF }, on, ink, Act::Be(Do::Cam)); x -= r * 2.0; }
        if r >= 20.0 && shown && (cfg!(target_os = "ios") || WEB && self.touch.on) { x -= 8.0; self.round_key(pen, [x - r, cy], r, icons::FLIP, [dim(0), dim(1), dim(2), 1.0], c.ink, Act::Be(Do::Turn)); x -= r * 2.0; }
        if r >= 20.0 && self.together.screens { x -= 8.0; let on = self.sharing(); let (ground, ink) = if on { (solid(c.ink), p) } else { ([dim(0), dim(1), dim(2), 1.0], c.ink) }; self.round_key(pen, [x - r, cy], r, icons::SHARE, ground, ink, Act::Be(Do::Share)); x -= r * 2.0; }
        if r < 20.0 && self.shares_now() { x -= 8.0; self.round_key(pen, [x - r, cy], r, icons::SHARE, solid(c.ink), p, Act::Be(Do::Share)); x -= r * 2.0; }
        if r >= 20.0 { x -= 8.0; let deaf = self.deafened(); let (ground, ink) = if deaf { (solid(c.ink), p) } else { ([dim(0), dim(1), dim(2), 1.0], c.ink) }; self.round_key(pen, [x - r, cy], r, if deaf { icons::MUTE } else { icons::SOUND }, ground, ink, Act::Be(Do::Deaf)); x -= r * 2.0; }
        if r >= 20.0 && self.chooses() { x -= 8.0; let on = self.together.geared; let (ground, ink) = if on { (solid(c.ink), p) } else { ([dim(0), dim(1), dim(2), 1.0], c.ink) }; self.round_key(pen, [x - r, cy], r, icons::SET, ground, ink, Act::Be(Do::Gear)); x -= r * 2.0; } x
    }
    /// In a talk, under its head: who is talking there. Gives back how high it is; 0 where nobody is.
    pub(super) fn voices(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w]: [f32; 3], room: f32) -> f32 {
        if self.together.why.as_ref().is_some_and(|k| Some(k.0.as_str()) == self.chat_of(to).as_deref()) { let why = self.together.why.as_ref().map_or("", |w| w.1); return self.went_wrong(pen, s, why, [x, y, w], Some(Act::Be(Do::In(to))), Act::Be(Do::Read)); } if !self.in_call(to) { if self.call_at(to).is_none() { return 0.0; } let h = self.joins_high(false) + 16.0; self.under_them(pen, s, [x, y, w, h]); self.come_in(pen, to, s, [x + 8.0, y + 8.0, w - 16.0], w < 560.0, false); return h; }
        let c = self.tone(); /* (somebody writes on a phone: what is said needs the room more) */ let small = room < 430.0 || w < 560.0 && self.keys > self.foot; let z = if small { 38.0 } else { 58.0 }; let line = self.call_line(to); let seen = self.pictures(to); let mut who = self.there(to); who.retain(|i| !seen.contains(&(*i, false))); /* (whoever is being rung stands there already, faintly) */ let under = !small && w < 560.0; if under && !seen.is_empty() && who == [0] { who.clear(); } let came = who.len(); who.extend(self.awaited(to));
        // (on a phone the keys have a line to themselves, where a thumb is, and everybody who cannot be seen stands over them)
        let row = if small { 54.0 } else if !under { if who.is_empty() { 60.0 } else { 104.0 } } else if who.is_empty() { 0.0 } else { 100.0 }; let keys = if under { 62.0 } else { 0.0 }; let gear = if self.together.geared && !small { self.gear_high(pen, w) } else { 0.0 }; let h = row + keys + gear + if line.is_some() { 38.0 } else { 0.0 }; let tall = self.wall_high(&seen, w, room, small); let sill = if self.shares_soon() { SHARED } else { 0.0 }; let r = [x, y, w, h + tall + sill]; self.under_them(pen, s, r); if tall > 0.0 { self.faces(pen, to, &seen, [x, y, w, tall], small); } if sill > 0.0 { /* (as wide as the picture it belongs to, as far as the words have room in that) */ let all = w - 16.0; let k = self.large(&seen, all, tall - 14.0, small).map_or_else(|| self.tiles(&seen, all, tall - 14.0).2[0], |l| l.1[0]).max(440.0).min(all).round(); self.shared(pen, to, s, [(x + (w - k) / 2.0).round(), y + tall, k, SHARED - 6.0]); } let tall = tall + sill; let y = y + tall; let mid = y + if small { 27.0 } else { 42.0 };
        let end = if under { let n = pen.items.len(); let hits = self.hits.len(); let from = self.keys_of(pen, [x + w - 14.0, -200.0], 23.0, &c); pen.items.truncate(n); self.hits.truncate(hits); let all = x + w - 14.0 - from; self.keys_of(pen, [x + (w + all) / 2.0, y + row + keys / 2.0 - 1.0], 23.0, &c); x + w - 6.0 } else { self.keys_of(pen, [x + w - 14.0, y + row / 2.0], 22.0, &c) };
        // a few stand closer together, so that everybody is seen; of many the row goes on
        let step = if small { z + 8.0 } else { ((end - x - 26.0) / who.len().max(1) as f32).clamp(56.0, z + 18.0) }; let z = if small { z } else { (step - 14.0).min(z) }; let q = [x, y, end - x - 6.0, row]; self.hot(pen, q, Act::Pane(Pane::Circle)); let slid = self.roll(Pane::Circle, who.len() as f32 * step + 20.0 - q[2]); let clip = suit::held(pen, q);
        for (k, i) in who.iter().enumerate() {
            let at = [x + 12.0 + step * (k as f32 + 0.5) - slid, mid]; if at[0] + step < x || at[0] - step > q[0] + q[2] { continue; } let whole = pen.op; if k >= came { pen.op *= 0.42 + 0.14 * (self.time * 3.4).sin(); } self.sticker(pen, *i, k, at, z); let id = self.house.rooms[*i].id.clone(); let how = self.call_at(to).and_then(|c| c.how.get(&id).copied()).unwrap_or_default(); let mine = self.together.mine.as_ref().map(|m| m.mic);
            let quiet = if *i == 0 { !matches!(mine, Some(Mic::On)) && self.together.mine.as_ref().is_some_and(|m| m.on == On::Here) } else { how.muted }; let hears = if *i == 0 { mine == Some(Mic::Listen) } else { how.listens }; let deaf = if *i == 0 { self.deafened() } else { how.deaf };
            if (quiet || hears || deaf) && k < came { let b = [at[0] + z * 0.36, at[1] + z * 0.32]; let e = if small { 8.0 } else { 11.0 }; pen.dot(b, e + 1.5, [c.paper[0], c.paper[1], c.paper[2]], 1.0); pen.dot(b, e, c.ink, 1.0); pen.icon(b, if deaf { icons::MUTE } else if hears { icons::SOUND } else { icons::MIC_OFF }, e * 1.35, [c.paper[0], c.paper[1], c.paper[2]], 1.0); }
            if !small { let look = Look { size: 12.0, bold: true, ..Look::default() }; let n = if *i == 0 { self.tr("คุณ").to_string() } else { self.name(*i) }; let n = self.fit(pen, &n, look, step - 12.0); let nw = pen.kit.ty.measure(&n, None, look).0.ceil(); let r = [at[0] - nw / 2.0 - 6.0, y + 77.0, nw + 12.0, 20.0]; let lit = self.swell(*i) > 0.3; if lit { pen.flat(r, solid(c.ink), if s.is_some() { 0.0 } else { 10.0 }, 0, 0.0, None); } else if let Some(s) = s { self.tab(pen, s, r); } pen.text(r[0] + 6.0, r[1] + 2.0, &n, None, look, if lit { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); }
            let r = [at[0] - step / 2.0, y, step, row]; pen.op = whole; if *i != 0 { self.someone(pen, *i, r); }
        }
        pen.clip = clip; let mut at = y + row + keys; if gear > 0.0 { self.gear_shown(pen, s, [x, at, w]); at += gear; } if let Some((t, go)) = line { self.say_there(pen, s, t, go.map(|g| (g.0, Act::Be(g.1))), [x, at - 2.0, w]); } h + tall
    }
    /// What you show, who sees it, and the way to show something else or nothing: under the pictures, for as long as you do.
    fn shared(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, r: [f32; 4]) {
        let Some(m) = self.together.mine.clone() else { return }; let on = self.shares_now(); let c = self.tone(); let [x, y, w, h] = r; let cy = y + h / 2.0; self.slab(pen, s, r); pen.icon([x + 24.0, cy], icons::SHARE, 21.0, c.ink, 1.0); let mut end = x + w - 6.0;
        let keys: &[(&'static str, bool, Do)] = if on { &[("หยุดแชร์", true, Do::Share), ("เปลี่ยน", false, Do::Swap)] } else { &[("ยกเลิก", false, Do::Share)] }; for (t, strong, d) in keys { let t = self.tr(t); let bw = self.long(pen, t, 13.5, true) + 26.0; self.button(pen, [end - bw, cy - 16.0, bw, 32.0], t, *strong, true, Act::Be(*d)); end -= bw + 6.0; } let l = x + 44.0; let room = end - l - 6.0;
        if !on { self.label(pen, [l, cy - 10.0, room], self.tr("เลือกว่าจะให้คนอื่นเห็นอะไร"), 14.0, true, c.ink); return; }
        let what = if !m.shows.name.is_empty() { self.tr("คุณแชร์ “{}” อยู่").replace("{}", &m.shows.name) } else { self.tr(match m.shows.what.as_str() { "screen" => "คุณแชร์ทั้งหน้าจออยู่", "window" => "คุณแชร์หน้าต่างหนึ่งอยู่", "tab" => "คุณแชร์แท็บหนึ่งอยู่", _ => "คุณแชร์หน้าจออยู่" }).into() }; let who = if m.screen != Cam::On { self.tr("กำลังส่งภาพไป...").into() } else if m.shows.held { self.tr("ภาพหยุดอยู่ คนอื่นเห็นภาพล่าสุด").into() } else { self.who_sees(to) };
        self.label(pen, [l, cy - 20.0, room], &what, 14.0, true, c.ink); self.label(pen, [l, cy + 0.5, room], &who, 12.5, false, c.soft);
    }
    /// That what is seen of a screen is not what is on it this very moment.
    fn screen_note(&self, i: usize) -> Option<&'static str> { if i == 0 { self.together.mine.as_ref().is_some_and(|m| m.shows.still).then_some("ภาพนิ่ง คนอื่นเห็นสด") } else { self.call_to().is_some_and(|t| self.how(t, i).held).then_some("หยุดนิ่งอยู่") } }
    /// Its picture really comes: not a still, not one that stands, not one on its way, and not over a line that is broken.
    fn screen_live(&self, i: usize) -> bool { self.shape((i, true)).is_some() && self.screen_note(i).is_none() && self.together.mine.as_ref().is_some_and(|m| m.on == On::Here && !(i == 0 && m.shows.held)) }
    /// Who has your screen before them right now. An app from before round 53 does not say: of those nothing is claimed.
    fn who_sees(&self, to: To) -> String {
        let me = &self.house.rooms[0].id; let Some(c) = self.call_at(to) else { return String::new() }; let others: Vec<&String> = c.who.iter().filter(|w| *w != me).collect(); let see: Vec<&String> = others.iter().copied().filter(|w| c.sees.get(*w).is_some_and(|v| v.contains(me))).collect(); let known: Vec<usize> = see.iter().filter_map(|w| self.house.find(w)).filter(|i| self.house.rooms[*i].bond != Bond::Blocked).collect();
        if others.is_empty() { self.tr("ยังไม่มีใครเข้ามาดู").into() } else if !see.is_empty() { self.tr("{} เห็นอยู่").replace("{}", &self.few(&known, see.len())) } else if others.iter().any(|w| !c.sees.contains_key(*w)) { self.tr("คนในสายเห็นได้").into() } else { self.tr("ตอนนี้ยังไม่มีใครเปิดดู").into() }
    }
    /// The microphones and the loudspeakers there are, each on a pill, the used one filled. Where each lies, from `x`, in a place `w` wide: which kind, which one, [x, y, w].
    fn gear_lies(&self, pen: &mut Pen, w: f32) -> (Vec<(u8, usize, [f32; 3])>, f32) {
        let mut v = vec![]; let mut y = 6.0; for (k, all) in self.together.gear.iter().enumerate() { if all.is_empty() { continue; } let mut x = 48.0; for (n, name) in all.iter().enumerate() { let t = self.fit(pen, name, Look { size: 13.0, bold: true, ..Look::default() }, (w - 90.0).min(240.0)); let tw = self.long(pen, &t, 13.0, true).ceil() + 26.0; if x + tw > w - 12.0 && x > 48.0 { x = 48.0; y += 38.0; } v.push((k as u8, n, [x, y, tw])); x += tw + 6.0; } if k == 0 { let tw = self.try_wide(pen); if x + tw > w - 12.0 && x > 48.0 { x = 48.0; y += 38.0; } v.push((0, TRY, [x, y, tw])); x += tw + 6.0; let tw = self.long(pen, self.tr("เล่นดนตรี"), 13.0, true).ceil() + 46.0; if x + tw > w - 12.0 && x > 48.0 { x = 48.0; y += 38.0; } v.push((0, PLAYS, [x, y, tw])); } y += 42.0; } (v, y + 2.0)
    }
    fn gear_high(&self, pen: &mut Pen, w: f32) -> f32 { self.gear_lies(pen, w).1 }
    fn gear_shown(&mut self, pen: &mut Pen, s: Option<&Suit>, [x, y, w]: [f32; 3]) {
        let c = self.tone(); let (v, _) = self.gear_lies(pen, w); let mut last = None; for (k, n, [l, t, tw]) in v { let r = [x + l, y + t, tw, 32.0]; if last != Some(k) { last = Some(k); pen.icon([x + 26.0, r[1] + 16.0], if k == 0 { icons::MIC } else { icons::SOUND }, 20.0, c.ink, 1.0); } if n == TRY { self.try_shown(pen, s, r); continue; }
            if n == PLAYS { let on = self.together.plays; let ink = if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }; if on { pen.flat(r, solid(c.ink), 16.0, 0, 0.0, None); } else if let Some(s) = s { self.tab(pen, s, r); } else { pen.flat(r, c.lift, 16.0, 0, 0.0, None); } self.glow(pen, r, 16.0); pen.icon([r[0] + 19.0, r[1] + 16.0], icons::MUSIC, 16.0, ink, 1.0); let t = self.tr("เล่นดนตรี"); self.label(pen, [r[0] + 32.0, r[1] + 6.8, tw - 34.0], t, 13.0, true, ink); self.hot(pen, r, Act::Be(Do::Plays)); continue; }
            // (nothing chosen: the system's own, which is the first it names)
            let k2 = usize::from(k); let on = self.is_by(k, n) || n == 0 && !self.together.gear[k2].contains(&self.house.by[k2]); let name = self.fit(pen, &self.together.gear[k2][n].clone(), Look { size: 13.0, bold: true, ..Look::default() }, tw - 24.0); if on { pen.flat(r, solid(c.ink), 16.0, 0, 0.0, None); } else if let Some(s) = s { self.tab(pen, s, r); } else { pen.flat(r, c.lift, 16.0, 0, 0.0, None); } self.glow(pen, r, 16.0); self.label(pen, [r[0] + 13.0, r[1] + 6.8, tw - 22.0], &name, 13.0, true, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }); self.hot(pen, r, Act::Be(Do::By(k, n))); }
    }
    fn try_word(&self) -> &'static str { self.tr(if !self.together.tries { "ลองไมค์" } else if self.together.heard { "ได้ยินแล้ว" } else { "พูดอะไรสักคำ" }) }
    fn try_wide(&self, pen: &mut Pen) -> f32 { let of = |t: &str, pen: &mut Pen| pen.kit.ty.measure(t, None, Look { size: 13.0, bold: true, ..Look::default() }).0.ceil(); if self.together.tries { of(self.tr("พูดอะไรสักคำ"), pen).max(of(self.tr("ได้ยินแล้ว"), pen)) + 40.0 + BARS as f32 * 7.0 } else { of(self.tr("ลองไมค์"), pen) + 26.0 } }
    /// Trying the microphone: a row of bars that go up as one speaks, and in words whether it heard. Nobody else hears it because of this.
    fn try_shown(&mut self, pen: &mut Pen, s: Option<&Suit>, r: [f32; 4]) {
        let c = self.tone(); if let Some(s) = s { self.tab(pen, s, r); } else { pen.flat(r, c.lift, 16.0, 0, 0.0, None); } self.glow(pen, r, 16.0); self.hot(pen, r, Act::Be(Do::Try)); let t = self.try_word(); let look = Look { size: 13.0, bold: true, ..Look::default() }; pen.text(r[0] + 13.0, r[1] + 6.8, t, None, look, c.ink, 1.0); if !self.together.tries { return; }
        let l = r[0] + r[2] - 14.0 - BARS as f32 * 7.0; for k in 0..BARS { let on = self.together.hear * BARS as f32 > k as f32 + 0.3; let h = 6.0 + 10.0 * (k as f32 / BARS as f32); pen.flat([l + k as f32 * 7.0, r[1] + 16.0 - h / 2.0, 4.0, h], [c.ink[0], c.ink[1], c.ink[2], if on { 1.0 } else { 0.22 }], 2.0, 0, 0.0, None); }
    }
    /// How high the pictures stand together: as much of the talk as they may have, or as they need.
    fn wall_high(&self, seen: &[(usize, bool)], w: f32, room: f32, small: bool) -> f32 { if seen.is_empty() { return 0.0; } if let Some((_, [_, h], foot)) = self.large(seen, w - 16.0, (room * /* (what is one's own one has seen already) */ if self.biggest(seen) == Some((0, true)) { 0.5 } else { 0.64 }).clamp(200.0, 640.0), small) { return (h + foot + 22.0).round(); }
        // (nobody looks at themselves for long: where only you are seen, that is a small picture)
        let most = if small { (room * 0.34).clamp(84.0, 150.0) } else if matches!(seen, [(0, false)]) { (room * 0.26).clamp(120.0, 190.0) } else { (room * 0.44).clamp(150.0, 420.0) }; let (_, _, [_, h]) = self.tiles(seen, w - 16.0, most); (h + 14.0).round() }
    /// How many beside each other, how large each is, and how much all of them take.
    fn tiles(&self, seen: &[(usize, bool)], w: f32, h: f32) -> (usize, [f32; 2], [f32; 2]) {
        let n = seen.len(); let gap = 8.0; let k = if n == 1 { self.shape(seen[0]).unwrap_or(4.0 / 3.0).clamp(0.62, 1.9) } else { 4.0 / 3.0 };
        let of = |cols: usize| { let rows = n.div_ceil(cols); let (cw, ch) = ((w - gap * (cols - 1) as f32) / cols as f32, (h - gap * (rows - 1) as f32) / rows as f32); let inner = (cw - RIM * 2.0).min((ch - RIM - SILL) * k).min(if n == 1 && self.shape(seen[0]).is_none() { 230.0 } else { f32::MAX }).max(20.0); let t = [(inner + RIM * 2.0).floor(), (inner / k + RIM + SILL).floor()]; (cols, t, [t[0] * cols as f32 + gap * (cols - 1) as f32, t[1] * rows as f32 + gap * (rows - 1) as f32]) };
        // beside each other rather than under each other: that leaves more of what is said
        let area = |t: &(usize, [f32; 2], [f32; 2])| t.1[0] * t.1[1]; let best = (1..=n).map(of).map(|t| area(&t)).fold(0.0, f32::max); (1..=n).rev().map(of).find(|t| area(t) >= best * 0.72).unwrap_or_else(|| of(1))
    }
    /// The one that was made large, how large it is in a place `w` by `h`, and how high the others stand under it.
    fn large(&self, seen: &[(usize, bool)], w: f32, h: f32, small: bool) -> Option<((usize, bool), [f32; 2], f32)> {
        let big = self.biggest(seen).filter(|b| !small && (b.1 || seen.len() > 1))?; let foot = if seen.len() > 1 { (h * 0.2).clamp(64.0, 110.0) } else { -8.0 }; let k = self.shape(big).unwrap_or(if big.1 { 1.6 } else { 4.0 / 3.0 }).clamp(0.62, 1.9); let inner = (w - RIM * 2.0).min((h - foot - 8.0 - RIM - SILL) * k); Some((big, [(inner + RIM * 2.0).floor(), (inner / k + RIM + SILL).floor()], foot))
    }
    /// Which of them is the large one: the one somebody chose, or else the first screen that is shown, unless it was put down.
    fn biggest(&self, seen: &[(usize, bool)]) -> Option<(usize, bool)> { /* (a screen of which nothing came yet would be a large black box) */ let here = |b: &(usize, bool)| !b.1 || b.0 == 0 || self.shape(*b).is_some(); self.together.big.filter(|b| seen.contains(b) && here(b)).or_else(|| seen.iter().copied().find(|p| p.1 && here(p)).filter(|_| !self.together.flat)) }
    fn shape(&self, (i, screen): (usize, bool)) -> Option<f32> { self.together.shapes.get(&format!("{}:{}", self.house.rooms[i].id, if screen { "screen" } else { "video" })).copied() }
    /// Whoever can be seen, each in the frame of their own cloth. One of them can be made large, with the others along its foot.
    fn faces(&mut self, pen: &mut Pen, to: To, seen: &[(usize, bool)], [x, y, w, h]: [f32; 4], small: bool) {
        let (l, t, w, h) = (x + 8.0, y + 8.0, w - 16.0, h - 14.0); if let Some((big, size, foot)) = self.large(seen, w, h, small) {
            self.shown(pen, to, big, [(l + (w - size[0]) / 2.0).round(), t, size[0], size[1]]);
            let rest: Vec<_> = seen.iter().copied().filter(|p| *p != big).collect(); if rest.is_empty() { return; } let fw = (((foot - RIM - SILL) * 4.0 / 3.0 + RIM * 2.0).min((w + 8.0) / rest.len() as f32 - 8.0)).floor(); let all = fw * rest.len() as f32 + 8.0 * (rest.len() - 1) as f32; for (k, p) in rest.into_iter().enumerate() { self.shown(pen, to, p, [(l + (w - all) / 2.0 + k as f32 * (fw + 8.0)).round(), t + h - foot, fw, foot]); } return;
        }
        let (cols, [tw, th], [_, all]) = self.tiles(seen, w, h); let y0 = t + ((h - all) / 2.0).max(0.0); for (r, row) in seen.chunks(cols).enumerate() { let rw = tw * row.len() as f32 + 8.0 * (row.len() - 1) as f32; for (k, p) in row.iter().enumerate() { self.shown(pen, to, *p, [(l + (w - rw) / 2.0 + k as f32 * (tw + 8.0)).round(), (y0 + r as f32 * (th + 8.0)).round(), tw, th]); } }
    }
    /// One of them. The picture itself is the page's and lies over everything here, so their sticker and their name stand on the frame, where nothing hides them.
    fn shown(&mut self, pen: &mut Pen, to: To, (i, screen): (usize, bool), r: [f32; 4]) {
        let [x, y, w, h] = r; let c = self.tone(); let up = if screen { 0.0 } else { self.swell(i) }; let own = self.dressy(i); if up > 0.0 { let a = own.as_ref().map_or(c.ink, |o| { let a = self.cloth(o).accent; [a[0], a[1], a[2]] }); let e = 4.0 * up; pen.flat([x - e, y - e, w + e * 2.0, h + e * 2.0], [a[0], a[1], a[2], 0.9 * up], if own.is_some() { 0.0 } else { 14.0 }, 0, 0.0, None); }
        let q = match &own { Some(o) => self.mount(pen, o, r, [RIM, RIM, SILL], 0.62), None => { pen.flat(r, c.lift, 12.0, 0, 0.0, None); [x + RIM, y + RIM, w - RIM * 2.0, h - RIM - SILL] } }; let round = if own.is_some() { 0.0 } else { 8.0 };
        // (yours, and the others see it: a rim in your own colour)
        if screen && i == 0 { let a = self.accent(To::One(0)); pen.flat([q[0] - 3.0, q[1] - 3.0, q[2] + 6.0, q[3] + 6.0], [a[0], a[1], a[2], 1.0], if round > 0.0 { round + 3.0 } else { 0.0 }, 0, 0.0, None); }
        // until it comes, and while something else lies here: who it will be
        pen.flat(q, [0.05, 0.05, 0.06, 1.0], round, 0, 0.0, None); let z = (q[3] * 0.44).clamp(26.0, 92.0); let waits = q[3] > 96.0 && (i != 0 || screen) && self.shape((i, screen)).is_none(); let up = if waits { 13.0 } else { 0.0 }; let at = [q[0] + q[2] / 2.0, q[1] + q[3] / 2.0 - up]; /* (a screen has no voice: that is seen on whoever it is) */ match self.dressy(i) { _ if !screen => self.sticker(pen, i, i, at, z), Some(o) => self.stamp(pen, &o, at, z, TILT[i % 5]), None => self.portrait(pen, i, [at[0] - z / 2.0, at[1] - z / 2.0], z, None) } if waits { pen.text(at[0], at[1] + if screen { z / 2.0 + 7.0 } else { z * 0.7 + 3.0 }, self.tr(if screen && i == 0 { "กำลังเริ่มแชร์..." } else if screen { "หน้าจอกำลังมา" } else { "ภาพกำลังมา" }), None, Look { size: 12.5, side: Side::Centre, ..Look::default() }, [0.82; 3], 1.0); }
        let look = Look { size: 12.5, bold: true, ..Look::default() }; let who = if i == 0 { self.tr("คุณ").to_string() } else { self.name(i) }; let mine = screen && i == 0; /* (in a small one there is room for whose it is, beside the sign of a screen) */ let faced = w >= 128.0; let who = if !screen || !faced { who } else { let t = if mine { self.tr("หน้าจอของคุณ").to_string() } else { self.tr("หน้าจอของ {}").replace("{}", &who) }; self.screen_note(i).map_or(t.clone(), |n| format!("{t}, {}", self.tr(n))) }; let quiet = !screen && if i == 0 { !self.mic_on() } else { self.how(to, i).muted }; let sign = if quiet { Some(icons::MIC_OFF) } else if screen && !faced { Some(icons::SHARE) } else { None }; let e = if sign.is_some() { 16.0 } else { 0.0 };
        let nx = x + if faced { SILL + 8.0 } else { RIM }; let room = x + w - nx - RIM - 14.0 - e; let n = self.fit(pen, &who, look, room); let nw = pen.kit.ty.measure(&n, None, look).0.ceil(); let b = [nx, y + h - SILL + 4.0, nw + 12.0 + e, SILL - 8.0]; if let Some(o) = &own { self.tab(pen, o, b); } let ink = own.as_ref().map_or(c.ink, |o| self.cloth(o).tone.ink); pen.text(b[0] + 6.0, b[1] + b[3] / 2.0 - 8.4, &n, None, look, ink, 1.0); if let Some(sign) = sign { pen.icon([b[0] + nw + 14.0, b[1] + b[3] / 2.0], sign, 14.0, ink, 1.0); }
        // (whose it is comes first: this only where there is room beside it)
        if screen && faced && self.screen_live(i) { let small = Look { size: 11.0, bold: true, ..Look::default() }; let t = self.tr("สด"); let tw = pen.kit.ty.measure(t, None, small).0.ceil(); let z = [tw + 20.0, 18.0]; if nw + 6.0 + z[0] <= room { let [px, cy] = [b[0] + b[2] + 4.0, b[1] + b[3] / 2.0]; pen.flat([px, cy - z[1] / 2.0, z[0], z[1]], hex(bar::RED), 5.0, 0, 0.0, None); pen.dot([px + 8.5, cy], 2.5, [1.0; 3], 1.0); pen.text(px + 14.0, cy - 7.4, t, None, small, [1.0; 3], 1.0); } }
        if faced { match &own { Some(o) => self.stamp(pen, o, [x + SILL / 2.0 + 5.0, y + h - SILL / 2.0], SILL + 2.0, -0.07), None => self.portrait(pen, i, [x + RIM + 2.0, y + h - SILL + 4.0], SILL - 8.0, None) } }
        if self.pictures(to).len() > 1 || screen { self.glow(pen, r, round); self.hot(pen, r, Act::Be(Do::Big(i, screen))); } self.together.panes.push(Pict { who: self.house.rooms[i].id.clone(), kind: if screen { "screen" } else { "video" }, at: q, cut: q, round, whole: screen });
    }
    /// A phone that stands upright, and could be turned.
    fn turns_for_it(&self) -> bool { self.touch.on && !self.wide() && self.w < 520.0 }
    /// The screen that somebody shows, for a phone on its side: in which talk, whose, and how wide it is for its height. The one that was made large comes before the first.
    pub(super) fn screen_on_its_side(&self) -> Option<(To, usize, f32)> {
        if !self.low_window() || self.keys > self.foot || self.typing { return None; } let to = self.call_to()?; let all = self.pictures(to); let one = self.together.big.filter(|b| b.1 && b.0 != 0 && all.contains(b) && self.shape(*b).is_some()).or_else(|| all.iter().copied().find(|p| p.1 && p.0 != 0 && self.shape(*p).is_some()))?; Some((to, one.0, self.shape(one)?))
    }
    /// It fills the window, with one line under it: who is there, and the keys of the call.
    pub(super) fn screen_filling(&mut self, pen: &mut Pen, to: To, (i, k): (usize, f32), s: Option<&Suit>) {
        let c = self.tone(); let (w, h) = (self.w, self.full); let row = 54.0; let high = h - row - self.safe[1] * 0.5; let iw = (high * k).min(w); let ih = iw / k; let q = [((w - iw) / 2.0).round(), ((high - ih) / 2.0).round(), iw.floor(), ih.floor()]; self.under_them(pen, s, [0.0, 0.0, w, h]); pen.flat([0.0, 0.0, w, high], [0.0, 0.0, 0.0, 1.0], 0.0, 0, 0.0, None);
        self.together.panes.push(Pict { who: self.house.rooms[i].id.clone(), kind: "screen", at: q, cut: q, round: 0.0, whole: true }); let cy = high + row / 2.0; let end = self.keys_of(pen, [w - 50.0, cy], 21.0, &c);
        for (k, i) in self.there(to).into_iter().enumerate() { let x = 69.0 + k as f32 * 42.0; if x + 24.0 > end { break; } self.sticker(pen, i, k, [x, cy], 38.0); if i != 0 { self.someone(pen, i, [x - 19.0, cy - 19.0, 38.0, 38.0]); } }
    }
    /// The frame is done. Where something lies over the talk, or it is on its way across the window, the pictures step aside: they would lie over that too.
    pub(super) fn panes_done(&mut self, over: bool) { if over || self.touch.moves() || !(self.at_call() && (self.pop.is_none() || self.pop == self.call_to())) { let tab = !over && !self.touch.moves() && self.at_web(); self.together.panes.retain(|p| tab && p.kind == "tab"); } }
    /// What there is to know about being in it, when it is not simply going well; and what can be done about that.
    fn call_line(&self, to: To) -> Option<(&'static str, Option<(&'static str, Do)>)> {
        if self.hung_up() { return Some(("อีกคนวางสายแล้ว", None)); } let m = self.together.mine.as_ref()?; Some(match (m.on, m.mic) { (On::Coming, _) => ("กำลังเข้าไป...", None), (On::Again, _) => ("สัญญาณหลุด กำลังต่อให้ใหม่...", None), (_, Mic::Denied) if WEB => ("เบราว์เซอร์ยังไม่ให้ใช้ไมค์ คนอื่นเลยไม่ได้ยินคุณ", Some(("ลองอีกครั้ง", Do::Allow("mic")))), _ if WEB && m.show && m.cam == Cam::Denied => ("เบราว์เซอร์ยังไม่ให้ใช้กล้อง", Some(("ลองอีกครั้ง", Do::Allow("cam")))), _ if WEB && m.share && m.screen == Cam::Denied => ("เครื่องนี้ยังไม่ให้เบราว์เซอร์บันทึกหน้าจอ", None), (_, Mic::Denied) => ("ยังไม่ได้เปิดให้ Warren ใช้ไมค์ คนอื่นเลยไม่ได้ยินคุณ", Some(("เปิดให้ใช้", Do::Allow("mic")))), (_, Mic::Missing) => ("เครื่องนี้ไม่มีไมค์ คุณฟังได้อย่างเดียว", None), (_, Mic::Listen) => ("ในห้องนี้คุณฟังได้อย่างเดียว", None), _ if m.deaf => ("คุณปิดเสียงไว้ เลยไม่ได้ยินใคร", Some(("กลับมาฟัง", Do::Deaf))), _ if m.share && m.screen == Cam::Denied => ("ยังไม่ได้เปิดให้ Warren บันทึกหน้าจอ", Some(("เปิดให้ใช้", Do::Allow("screen")))), _ if m.show && m.cam == Cam::Denied => ("ยังไม่ได้เปิดให้ Warren ใช้กล้อง", Some(("เปิดให้ใช้", Do::Allow("cam")))), _ if m.show && m.cam == Cam::Missing => ("เครื่องนี้ไม่มีกล้อง", None), (_, Mic::Asking) => ("กำลังเปิดไมค์...", None), (_, Mic::Off) if !self.house.mum => ("กำลังเปิดไมค์...", None), _ if self.crew_of(to).is_none() && self.there(to).len() < 2 => (if self.awaited(to).is_empty() { "ยังไม่มีใครเข้ามา" } else { "กำลังเรียก..." }, None), _ if self.there(to).len() < 2 => ("ในแก๊งเห็นแล้วว่าคุณอยู่ตรงนี้ ใครว่างก็เข้ามา", None), _ => return None })
    }
    pub(super) fn say_there(&mut self, pen: &mut Pen, s: Option<&Suit>, t: &'static str, go: Option<(&'static str, Act)>, at: [f32; 3]) { let t = self.tr(t).to_string(); self.say_words(pen, s, &t, go, at); }
    /// The same with words that have a name or a number in them.
    pub(super) fn say_words(&mut self, pen: &mut Pen, s: Option<&Suit>, t: &str, go: Option<(&'static str, Act)>, [x, y, w]: [f32; 3]) {
        let c = self.tone(); let look = Look { size: 13.0, ..Look::default() }; let bw = go.map_or(0.0, |g| self.long(pen, self.tr(g.0), 13.0, true) + 28.0); let t = self.fit(pen, t, look, w - bw - 52.0); let tw = pen.kit.ty.measure(&t, None, look).0.ceil(); let r = [x + 14.0, y + 3.0, tw + 20.0, 28.0]; if let Some(s) = s { self.tab(pen, s, r); } pen.text(r[0] + if s.is_some() { 10.0 } else { 4.0 }, r[1] + 5.2, &t, None, look, c.ink, 1.0); if let Some((t, act)) = go { self.button(pen, [x + w - bw - 14.0, y + 2.0, bw, 30.0], self.tr(t), true, true, act); }
    }
    /// It did not work, and why. It stays until it was read, or until it works.
    pub(super) fn went_wrong(&mut self, pen: &mut Pen, s: Option<&Suit>, why: &'static str, [x, y, w]: [f32; 3], again: Option<Act>, read: Act) -> f32 {
        self.under_them(pen, s, [x, y, w, 68.0]); let r = [x + 8.0, y + 8.0, w - 16.0, 52.0]; self.slab(pen, s, r); let c = self.tone(); let t = self.tr("ลองอีกครั้ง"); let bw = if again.is_some() { self.long(pen, t, 13.0, true) + 28.0 } else { 0.0 }; let end = r[0] + r[2] - 36.0; self.knob(pen, [end + 14.0, r[1] + 26.0], icons::CLOSE, 17.0, c.soft, read); if let Some(act) = again { self.button(pen, [end - bw - 6.0, r[1] + 10.0, bw, 32.0], t, true, true, act); }
        let look = Look { size: 13.5, max: end - bw - 20.0 - r[0] - 14.0, lead: 1.2, ..Look::default() }; let t = self.tr(why); let t = pen.kit.ty.cut(t, None, look, 2).unwrap_or(t.into()); let th = pen.kit.ty.measure(&t, None, look).1; pen.text(r[0] + 14.0, r[1] + 26.0 - th / 2.0, &t, None, look, c.ink, 1.0); 68.0
    }
    /// Where they stand: the cloth of whoever the place belongs to.
    pub(super) fn under_them(&mut self, pen: &mut Pen, s: Option<&Suit>, r: [f32; 4]) { let c = self.tone(); match s { Some(s) => self.ground(pen, s, r), None => pen.flat(r, c.paper, 0.0, 0, 0.0, None) } pen.flat([r[0], r[1] + r[3] - 1.0, r[2], 1.0], c.line, 0.0, 0, 0.0, None); self.hot(pen, r, Act::Panel); }
    pub(super) fn slab(&mut self, pen: &mut Pen, s: Option<&Suit>, r: [f32; 4]) { let c = self.tone(); match s { Some(s) => self.panel(pen, s, r), None => pen.flat(r, c.lift, 18.0, 0, 0.0, None) } }
    /// Others are talking: who, for how long, and the door to them. `front`: on the crew's own front, where it says in which talk. Gives back how high it is.
    /// How high such a card is. Where the app cannot carry sound and pictures (a browser, Windows) it says in the talk itself where one can come in: a card with no door and no word looks broken.
    pub(super) fn joins_high(&self, _front: bool) -> f32 { 66.0 }
    /// The button that lets one in. Where this app carries no sound yet, it leads to the same place on the website, which does; and where a browser cannot, there is none, and `cannot` says so.
    pub(super) fn door_to(&self, to: To, word: &'static str, act: Act) -> Option<(&'static str, Act)> { if !self.net.on() { None } else if self.together.can { Some((word, act)) } else if WEB { None } else { Some(("เข้าไปทางเว็บ", Act::Be(Do::Web(to)))) } }
    pub(super) fn cannot(&self) -> Option<&'static str> { (WEB && !self.together.can).then(|| self.tr("เบราว์เซอร์นี้เข้าไปไม่ได้")) }
    fn come_in(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w]: [f32; 3], tight: bool, front: bool) -> f32 {
        let h = self.joins_high(front); let r = [x, y, w, h]; if front { self.box_to_press(pen, s, r, 18.0); self.hot(pen, r, Act::Open(to)); } else { self.slab(pen, s, r); } let c = self.tone(); let cy = y + 33.0;
        let inn = self.in_call(to); let mut end = x + w - 12.0; let word = if self.there(to).contains(&0) { "ย้ายมาเครื่องนี้" } else if self.rung_in(to) { "รับสาย" } else if self.may_talk(to) { "เข้าไปคุย" } else { "เข้าไปฟัง" }; if let Some((t, act)) = self.door_to(to, word, Act::Be(Do::In(to))).filter(|_| !inn) { let t = self.tr(t); if w < 300.0 { self.round_key(pen, [end - 19.0, cy], 19.0, icons::MIC, solid(c.ink), [c.paper[0], c.paper[1], c.paper[2]], act); end -= 38.0; } else { let bw = self.long(pen, t, 13.5, true) + 28.0; self.button(pen, [end - bw, cy - 18.0, bw, 36.0], t, true, true, act); end -= bw; } }
        let bw = self.bunch(pen, to, [x + 12.0, cy], if tight { 38.0 } else { 44.0 }, if tight { 3 } else { 5 }); let l = x + 12.0 + bw + 12.0; let room = end - 10.0 - l; let (one, two) = if front { (self.title(to), self.who_there(to)) } else { (self.who_there(to), self.how_long(to)) }; let two = self.cannot().map_or(two, String::from);
        self.label(pen, [l, cy - 21.0, room], &one, 15.0, true, c.ink); self.label(pen, [l, cy + 1.0, room], &two, 13.0, false, c.soft); h
    }
    /// On the front of a crew, under its head: every talk where somebody can be heard right now. Gives back how high they are, with the gap under them; 0 when nobody is together.
    pub(super) fn together(&mut self, pen: &mut Pen, k: usize, s: Option<&Suit>, [x, y, w]: [f32; 3], small: bool) -> f32 {
        if self.house.crews[k].me.is_none() { return 0.0; } let on: Vec<To> = self.house.crews[k].talks.iter().filter(|t| self.together.calls.contains_key(&t.id)).filter_map(|t| self.where_is(&t.id)).collect(); let mut at = y; for to in on { at += self.come_in(pen, to, s, [x, at, w], small || w < 400.0, true) + 10.0; }
        let on: Vec<To> = self.house.crews[k].talks.iter().filter_map(|t| self.where_is(&t.id)).filter(|t| self.on_sign(*t).is_some()).collect(); for to in on { at += self.come_watch(pen, to, s, [x, at, w], true) + 10.0; }
        let on: Vec<To> = self.house.crews[k].talks.iter().filter_map(|t| self.where_is(&t.id)).filter(|t| self.web_open(*t)).collect(); for to in on { at += self.come_browse(pen, to, s, [x, at, w], true) + 10.0; } at - y
    }
    /// Of a whole crew, for where it is one of many: who can be heard in it.
    pub(super) fn heard_in(&self, k: usize) -> Option<(String, &'static str)> { self.talked_in(k).map(|t| (t, icons::MIC)).or_else(|| self.on_in(k)).or_else(|| self.web_in(k)) }
    fn talked_in(&self, k: usize) -> Option<String> { let to = self.house.crews[k].talks.iter().filter(|t| self.together.calls.contains_key(&t.id)).max_by_key(|t| self.together.calls[&t.id].n)?; let to = self.where_is(&to.id)?; Some(format!("{} {}", self.who_there(to), self.tr(if self.call_at(to).is_some_and(|c| c.n > 1) { "คุยเสียงกันอยู่" } else { "รอคุยอยู่" }))) }

    /// While you are in a call and look at something else: where it is, who is heard, the microphone and the way out.
    fn elsewhere(&mut self, pen: &mut Pen, r: [f32; 4]) {
        if self.together.mine.is_none() || self.at_call() { return if self.web_away() { self.web_piece(pen, r) } else { self.show_piece(pen, r) }; } let Some(to) = self.call_to() else { return }; let c = self.tone(); let [x, y, w, h] = r; let cy = y + h / 2.0; let on = Tone { ink: [c.paper[0], c.paper[1], c.paper[2]], paper: solid(c.ink), ..c }; pen.flat(r, solid(c.ink), h / 2.0, 0, 0.0, None); self.hot(pen, r, Act::Be(Do::There));
        let end = self.keys_of(pen, [x + w - 4.0, cy], h / 2.0 - 4.0, &on); let heard = self.there(to).into_iter().filter(|i| *i != 0 && self.together.loud.contains(&self.house.rooms[*i].id)).collect::<Vec<_>>(); let mut l = x + 6.0; let z = h - 12.0;
        let who: Vec<usize> = heard.iter().copied().chain(self.there(to).into_iter().filter(|i| *i != 0 && !heard.contains(i))).take(3).collect(); for (k, i) in who.iter().enumerate().rev() { let up = self.swell(*i); let at = [l + k as f32 * z * 0.7, cy - z / 2.0]; if up > 0.0 { pen.dot([at[0] + z / 2.0, cy], z / 2.0 + 3.0 * up, [0.12, 0.75, 0.36], up); } self.portrait(pen, *i, at, z, None); } if !who.is_empty() { l += z + (who.len() - 1) as f32 * z * 0.7 + 8.0; } else { l += 8.0; }
        let line = if self.together.mine.as_ref().is_some_and(|m| m.on == On::Again) { self.tr("สัญญาณหลุด กำลังต่อให้ใหม่...").into() } else if self.shares_now() { self.tr("กำลังแชร์อยู่").into() } else if let Some(i) = heard.first() { format!("{} {}", self.name(*i), self.tr("กำลังพูด")) } else { let n = self.call_at(to).map_or(1, |c| c.n.max(1)); format!("{}, {n} {}", self.title(to), self.tr("คน")) }; self.label(pen, [l, cy - 9.6, end - l - 8.0], &line, 13.5, true, on.ink);
    }
    /// The same on a phone: a strip of its own under the clock, over whatever is open.
    pub(super) fn call_strip(&mut self) -> Option<Scene> {
        if self.together.bare || self.together.strip <= 0.01 || self.together.mine.is_none() && !self.show_away() && !self.web_away() { return None; } let k = self.together.strip; let x = if self.together.roof < 1.0 && cfg!(target_os = "macos") { self.corner[0] } else { 10.0 }; let r = [x, (self.together.roof + 4.0 - (1.0 - k) * 30.0).round(), self.w - x - 10.0 - self.corner[1], STRIP - 8.0]; let brow = self.touch.brow; let items = self.pen(|a, pen| { pen.op = k; a.shade(pen, r, 18.0); a.elsewhere(pen, r); }); self.touch.brow = brow; self.wish(&items); Some(Scene { film: DARK, at: [0.0; 2], size: [self.w, self.full], grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items })
    }
    /// The same in the bar of a wide window, up to `r`. Gives back where it begins.
    pub(super) fn call_piece(&mut self, pen: &mut Pen, r: f32, y: f32, room: f32) -> f32 { if !self.away() || room < 150.0 { return r; } let w = room.min(268.0); self.elsewhere(pen, [r - w, y - 17.0, w, 34.0]); r - w - 14.0 }
}
