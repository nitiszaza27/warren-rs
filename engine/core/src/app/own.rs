//! A conversation the way somebody made it themselves: a picture behind what is said, and a colour for what you say. Everything else stays the app's own.
//! It is a look like any other (`Room::look`, "own <colour or -> <picture or nothing>"): everybody in it sees it, and the website has the same thing as a
//! theme with a wallpaper (shared/chatTheme.ts).
use super::{bar::solid, chats::hex3, net::{media, s}, *};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { /// this conversation is to have one of its own; a picture for it; none; one of the colours, or the one it had
    Open(To), Pick(To), Bare(To), Hue(To, Option<usize>) }
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Own { pub hue: Option<u32>, pub pic: String }

/// What bubbles are made of: the colours somebody finds in every chat app, a little louder.
pub(super) const HUES: [u32; 12] = [0xff5fa2, 0xff2a4d, 0xff7a00, 0xffd60a, 0xb8ff3c, 0x2fb344, 0x00c2b2, 0x2fa8ff, 0x3a5bff, 0x8a5cff, 0xc061ff, 0x8c6a5a];
const KEY: &str = "own ";
/// Its picture is asked for this wide.
const WIDE: u32 = 1280;

pub(super) fn own(look: &str) -> Option<Own> { let (hue, pic) = look.strip_prefix(KEY)?.split_once(' ')?; Some(Own { hue: u32::from_str_radix(hue, 16).ok(), pic: pic.into() }) }
/// The address its picture is asked for by.
pub(super) fn shown(pic: &str) -> String { if pic.starts_with("/media/") { media(pic, WIDE, None) } else { pic.into() } }
impl Own {
    pub(super) fn look(&self) -> String { if *self == Own::default() { "plain".into() } else { format!("{KEY}{} {}", self.hue.map_or("-".into(), |h| format!("{h:06x}")), self.pic) } }
    /// As the website has it, from the plain one of its looks. A picture that is still only here is not in it.
    pub(super) fn theme(&self, mut t: Value) -> Value {
        t["preset"] = json!("own"); let w = &mut t["wallpaper"]; w["fit"] = json!("cover"); w["dim"] = json!(0.25);
        if let Some(id) = self.pic.strip_prefix("scene/") { w["video"] = json!(format!("/kit/scenes/{id}.mp4")); } else if self.pic.starts_with('/') { w["image"] = json!(self.pic); }
        if let Some(h) = self.hue { let c = json!(format!("#{h:06x}")); t["palette"]["mine"] = c.clone(); t["palette"]["accent"] = c; } t
    }
    /// What somebody made on the website, as far as it goes here: its picture, and the colour of what one says. (A small pattern laid out again and again
    /// is nothing to look at when it is one picture: that stays there.)
    pub(super) fn of_theme(t: &Value) -> Own {
        let w = &t["wallpaper"]; let film = s(w, "video").strip_prefix("/kit/scenes/").and_then(|v| v.strip_suffix(".mp4")).filter(|v| WORLDS.iter().any(|w| w.id == *v)); let image = s(w, "image");
        let pic = match film { Some(id) => format!("scene/{id}"), None if !image.is_empty() && (s(w, "fit") == "cover" || image.starts_with("/media/")) => image.into(), None => String::new() };
        let mine = s(&t["palette"], "mine").trim_start_matches('#'); Own { hue: u32::from_str_radix(mine, 16).ok().filter(|_| mine.len() == 6 && mine != PLAIN), pic }
    }
}
/// What one says there in the plain look of the website: no colour of anybody's (looks.json).
const PLAIN: &str = "f5f5f5";

impl App {
    pub(super) fn own_of(&self, to: To) -> Option<Own> { if self.house.quiet == 2 { return None; } own(self.look_of(to)) }
    /// The colour of what you say there.
    pub(super) fn says_in(&self, to: To) -> [f32; 4] { match self.own_of(to).and_then(|o| o.hue) { Some(h) => era::hex(h), None => self.accent(to) } }
    pub(super) fn own_deed(&mut self, d: Do) {
        match d {
            Do::Open(to) => self.owning = if self.owning == Some(to) { None } else { Some(to) },
            Do::Pick(to) => { self.owning = Some(to); self.quill.goal = Some(write::Goal::Wall(to)); self.asks.push(Ask::Pick { most: 1, from: "any", files: false }); }
            Do::Bare(to) => { let o = own(self.look_of(to)).unwrap_or_default(); self.wear_own(to, Own { pic: String::new(), ..o }); }
            Do::Hue(to, k) => { let o = own(self.look_of(to)).unwrap_or_default(); self.wear_own(to, Own { hue: k.and_then(|k| HUES.get(k)).copied(), ..o }); }
        }
        self.asks.push(Ask::Tick);
    }
    /// The picture somebody chose for it.
    pub(super) fn own_picture(&mut self, to: To, key: &str) { let o = own(self.look_of(to)).unwrap_or_default(); self.wear_own(to, Own { pic: key.into(), ..o }); }
    fn wear_own(&mut self, to: To, o: Own) { let look = o.look(); if look == self.look_of(to) { return; } let t = self.tr("คุณเปลี่ยนหน้าตาแชทนี้").to_string(); self.wear(to, look, t); }

    // ---- how it looks
    /// Behind everything that was said there. It hangs still from the head down to `end`, whatever is laid over its foot meanwhile (a keyboard, a shelf).
    pub(super) fn own_wall(&mut self, pen: &mut Pen, to: To, r: [f32; 4], end: f32) -> bool {
        let Some(o) = self.own_of(to).filter(|o| !o.pic.is_empty()) else { return false }; let p = self.own_pic(&o); let c = self.tone(); let clip = suit::held(pen, r); pen.flat(r, c.lift, 0.0, 0, 0.0, None); pen.art([r[0], r[1], r[2], (end - r[1]).max(r[3])], p, None, 0.0, Fix::default(), None, None); pen.clip = clip;
        // (in the dark a bright picture is a lamp in the face; and quieter is quieter here too)
        let k = if self.house.quiet == 1 { 0.6 } else if c.ink[0] > 0.5 { 0.24 } else { 0.0 }; if k > 0.0 { pen.flat(r, [c.paper[0], c.paper[1], c.paper[2], k], 0.0, 0, 0.0, None); } true
    }
    fn own_pic(&mut self, o: &Own) -> Pic { match o.pic.strip_prefix("scene/").and_then(|id| WORLDS.iter().position(|w| w.id == id)) { Some(n) => Pic::Poster(n as u32), None => self.pic(&shown(&o.pic)) } }
    /// Small words that lie on the ground there and not on a bubble get something to lie on, when the ground is somebody's picture.
    pub(super) fn laid_under(&self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) { if self.papered { let c = self.tone(); pen.flat([x - 9.0, y - 3.5, w + 18.0, h + 7.0], [c.paper[0], c.paper[1], c.paper[2], 0.86], (h / 2.0 + 3.5).min(13.0), 0, 0.0, None); } }
    /// The same under several lines that belong together, around `mid`: one ground, as wide as the longest of them.
    pub(super) fn laid_under_all(&self, pen: &mut Pen, mid: f32, [y, h]: [f32; 2], w: f32) { if self.papered { let c = self.tone(); pen.flat([mid - w / 2.0 - 20.0, y - 14.0, w + 40.0, h + 28.0], [c.paper[0], c.paper[1], c.paper[2], 0.86], 22.0, 0, 0.0, None); } }
    /// The first of the looks to choose from: what one makes oneself.
    pub(super) fn own_sample(&mut self, pen: &mut Pen, to: To, r: [f32; 4]) {
        let c = self.tone(); let o = own(self.look_of(to)); let [x, y, w, h] = r; pen.flat(r, c.lift, 10.0, 0, 0.0, None);
        match &o { Some(o) => { if !o.pic.is_empty() { let p = self.own_pic(o); pen.art(r, p, None, 10.0, Fix::default(), None, None); } let a = self.says_in(to); pen.flat([x + 11.0, y + 11.0, 42.0, 16.0], c.paper, 8.0, 0, 0.0, None); pen.flat([x + w - 45.0, y + h - 27.0, 34.0, 16.0], a, 8.0, 0, 0.0, None); }
            None => pen.icon([x + w / 2.0, y + h / 2.0], icons::IMAGE, 22.0, c.ink, 1.0) }
        pen.flat(r, c.line, 10.0, 0, 1.0, None);
    }
    /// What there is to choose for it, on one line under the looks: a picture, and a colour.
    pub(super) fn own_row(&mut self, pen: &mut Pen, to: To, [x, y, w]: [f32; 3]) {
        let c = self.tone(); let o = own(self.look_of(to)).unwrap_or_default(); const D: f32 = 34.0; const STEP: f32 = 44.0;
        let look = Look { size: 13.5, bold: true, ..Look::default() }; let mut words: Vec<(&'static str, Do)> = vec![(self.tr(if o.pic.is_empty() { "เลือกรูปพื้นหลัง" } else { "เปลี่ยนรูป" }), Do::Pick(to))]; if !o.pic.is_empty() { words.push((self.tr("เอารูปออก"), Do::Bare(to))); }
        let wide: Vec<f32> = words.iter().map(|t| pen.kit.ty.measure(t.0, None, look).0 + 28.0).collect(); let all = wide.iter().sum::<f32>() + words.len() as f32 * 8.0 + 8.0 + (HUES.len() + 1) as f32 * STEP;
        self.hot(pen, [x, y, w, STEP], Act::Pane(Pane::Hands(5))); let slid = self.roll(Pane::Hands(5), all + 30.0 - w); let mut at = x + 18.0 - slid;
        for ((t, act), tw) in words.into_iter().zip(wide) { let r = [at, y + 4.0, tw, 36.0]; pen.flat(r, c.lift, 18.0, 0, 0.0, None); self.glow(pen, r, 18.0); pen.text(at + 14.0, y + 12.5, t, None, look, c.ink, 1.0); self.hot(pen, r, Act::Own(act)); at += tw + 8.0; } at += 8.0;
        for k in 0..=HUES.len() {
            let r = [at, y + 5.0, D, D]; at += STEP; if r[0] > x + w || r[0] + D < x { continue; } let i = k.checked_sub(1); let on = o.hue == i.map(|i| HUES[i]); let fill = i.map_or_else(|| self.accent(to), |i| solid(hex3(HUES[i])));
            pen.flat(r, fill, D / 2.0, 0, 0.0, None); pen.flat(r, c.line, D / 2.0, 0, 1.0, None); if on { pen.flat([r[0] - 3.5, r[1] - 3.5, D + 7.0, D + 7.0], solid(c.ink), D / 2.0 + 3.5, 0, 2.0, None); } self.hot(pen, [r[0] - 5.0, y, STEP, STEP], Act::Own(Do::Hue(to, i)));
        }
    }
    pub(super) fn own_said(&self, d: Do) -> String { match d { Do::Open(_) => self.tr("แต่งเอง").into(), Do::Pick(_) => self.tr("เลือกรูปพื้นหลัง").into(), Do::Bare(_) => self.tr("เอารูปออก").into(), Do::Hue(_, None) => self.tr("สีเดิม").into(), Do::Hue(_, Some(k)) => format!("{} #{:06x}", self.tr("สี"), HUES[k.min(HUES.len() - 1)]) } }
}
