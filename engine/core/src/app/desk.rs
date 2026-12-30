//! What stands between you and Warren itself: the AIs that may dress your page, and what Warren decided about you. Sheets of the account (account.rs).
use super::*;
use super::account::{Desk, Do, Letter};
use super::net::Want;
use super::over::Over;
use serde_json::Value;

/// An AI that may dress your page.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Ai { id: String, name: String, host: String, last: Option<i64>, did: &'static str, when: i64 }
/// Where one reads what was decided and why, and answers.
const WHY: &str = "/api/standing";

/// Why the server will not have what was written, in our words. Nothing for what may work the next time.
pub(super) fn refusal(v: &Value) -> Option<&'static str> {
    let e = &v["error"]; Some(match (e["code"].as_str()?, e["about"].as_str().unwrap_or("")) {
        ("cannot_post", "child") => "เขียนแบบนี้เกี่ยวกับเด็กไม่ได้", ("cannot_post", _) => "มีคำที่ใช้ตรงนี้ไม่ได้ ลองแก้แล้วส่งใหม่",
        ("cannot_link", "lookalike") => "ลิงก์นี้เขียนให้ดูเหมือนเว็บอื่น", ("cannot_link", "number") => "ลิงก์นี้มีแต่ตัวเลข บอกไม่ได้ว่าไปเว็บไหน", ("cannot_link", "title") => "ลิงก์นี้เขียนว่าไปที่หนึ่ง แต่พาไปอีกที่", ("cannot_link", _) => "ลิงก์นี้ไปเว็บที่เราไม่ให้ลิงก์ไป",
        ("not_yet", "crew_link") => "บัญชีของคุณยังใหม่ ยังส่งลิงก์ในแก๊งที่ใครก็เข้าได้ไม่ได้", ("not_yet", "new_link") => "บัญชีของคุณยังใหม่ ยังส่งลิงก์ตรงนี้ไม่ได้", ("not_yet", "new_picture") => "บัญชีของคุณยังใหม่ ยังส่งรูปตรงนี้ไม่ได้", ("not_yet", "new") => "บัญชีของคุณยังใหม่ ตอนนี้เขียนได้แค่กับคนที่รู้จักกัน",
        ("not_yet", _) => "ยังส่งลิงก์ รูป หรือโทรไม่ได้ จนกว่าเขาจะตอบ", ("dm_privacy", _) => "เขารับข้อความจากเพื่อนเท่านั้น", ("friends_only", _) => "ตรงนี้ให้เฉพาะเพื่อนเขียน", ("wall_off", _) => "เขาปิดสมุดเยี่ยมไว้", ("cannot_add", _) => "ส่งคำขอถึงคนนี้ไม่ได้ตอนนี้",
        ("crew_hushed", _) => "คุณถูกให้เงียบในแก๊งนี้อยู่", ("crew_not_in", _) => "คุณไม่ได้อยู่ในแก๊งนี้", ("crew_may_not", _) => "ยศของคุณยังทำอันนี้ไม่ได้", ("crew_above", _) => "ทำได้เฉพาะคนที่ยศสูงกว่า", ("crew_more", _) => "ให้หรือเอาออกไม่ได้ เพราะคุณเองก็ยังไม่มีสิทธิ์นั้น", ("crew_slow", _) => "ห้องนี้คุยช้าๆ รอสักครู่แล้วส่งใหม่", ("crew_owner_only", _) => "ทำได้เฉพาะเจ้าของแก๊ง",
        ("crew_banned", _) => "แก๊งนี้ไม่รับคุณเข้า", ("crew_full", _) => "แก๊งเต็มแล้ว หรือคุณอยู่ครบจำนวนแก๊งที่อยู่ได้", ("crew_invite_only", _) => "แก๊งนี้เข้าได้ด้วยลิงก์จากคนข้างในเท่านั้น", ("crew_too_many", _) => "มีครบจำนวนที่มีได้แล้ว",
        ("too_large", _) => "รูปนี้ใหญ่เกินไป", ("unsupported_type" | "unreadable", _) => "เปิดรูปนี้ไม่ได้ ลองรูปอื่น", ("upload_quota", _) => "วันนี้ส่งรูปครบแล้ว ส่งต่อได้พรุ่งนี้", _ => return None })
}

/// Why something could not be read, for the page that was to show it.
pub(super) fn unread(status: u32, v: &Value) -> &'static str { refusal(v).unwrap_or(match status { 0 => "ต่อเน็ตไม่ได้", 429 => "ลองบ่อยไปหน่อย รอสักครู่แล้วลองใหม่", _ => "เปิดไม่ขึ้นตอนนี้" }) }

impl App {
    /// The server refused, and not because of what was asked: this account is held back for some days, or closed. Not "no network".
    pub(super) fn held(&mut self, status: u32, v: &Value) {
        let shut = match v["error"]["code"].as_str() { Some("held") if status == 403 => false, Some("closed") if status == 403 => true, _ => return };
        if self.mine.shut == Some(shut) && matches!(self.over, Some(Over::Desk(_))) { return; } self.mine.shut = Some(shut); self.open_desk(if shut { Desk::Shut } else { Desk::Held });
    }
    /// Is there something from Warren to read?
    pub(super) fn notice(&mut self, on: bool) { if on && !self.mine.notice { self.tell("มีเรื่องจาก Warren ให้อ่าน อยู่ในตั้งค่า"); } self.mine.notice = on; }
    pub(super) fn read_why(&mut self) { self.mine.notice = false; self.asks.push(Ask::Open { url: WHY.into() }); }

    pub(super) fn ask_ais(&mut self) { if self.net.on() { self.call(Want::Desk(Letter::Ais), "GET", "/api/me/ais", None); } }
    pub(super) fn ais_are(&mut self, v: &Value) {
        let text = |x: &Value| x.as_str().unwrap_or("").to_string();
        let all = v["ais"].as_array().into_iter().flatten().map(|a| Ai { id: text(&a["id"]), name: text(&a["name"]), host: text(&a["host"]), last: a["lastAt"].as_i64(), when: a["didAt"].as_i64().unwrap_or(0), did: match a["did"].as_str() { Some("change") => "แต่งห้องให้", Some("photo") => "เพิ่มรูปให้", Some("undo") => "ย้อนกลับให้", _ => "" } }).collect();
        self.mine.ais = Some((all, text(&v["address"])));
    }
    /// It may not any more. It is gone from the list at once, and back in it when the server could not.
    pub(super) fn cut_off(&mut self, k: usize) { let Some((all, _)) = &mut self.mine.ais else { return }; if k >= all.len() { return; } let a = all.remove(k); self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Cut), "DELETE", &format!("/api/me/ais/{}", a.id), None); }
    pub(super) fn copy_address(&mut self) { if let Some((_, a)) = &self.mine.ais { let text = a.clone(); self.asks.push(Ask::Copy { text }); self.mine.done = Some("คัดลอกแล้ว"); } }
    /// The AIs that may dress your page, and how one gets in.
    pub(super) fn ais(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        // (never "no AI" of a list that could not be read)
        if self.mine.ais.is_none() && self.net.on() { let why = self.mine.unread; return y + self.not_yet(pen, [x, y, w], why, Act::Desk(Do::Again(settings::Set::Ais))); }
        let c = self.tone(); let (list, address) = self.mine.ais.clone().unwrap_or_default(); let mut at = y; let look = Look { size: 13.5, lead: 1.42, max: w - 8.0, ..Look::default() };
        at = self.on_a_card(pen, [x, at, w], &mut |a, pen, [l, y, w]| { let c = a.tone(); let mut at = y; for (k, o) in list.iter().enumerate() {
            if k > 0 { pen.flat([l + 14.0, at - 0.5, w - 28.0, 1.0], c.line, 0.0, 0, 0.0, None); } let t = a.tr("ตัดออก"); let tw = a.long(pen, t, 13.0, true) + 30.0; let lw = w - 36.0 - tw;
            let what = if !o.did.is_empty() { format!("{} {}", a.tr(o.did), a.ago(o.when)) } else if let Some(at) = o.last { format!("{} {}", a.tr("เข้ามาดู"), a.ago(at)) } else { a.tr("ยังไม่เคยทำอะไร").into() };
            a.label(pen, [l + 14.0, at + 10.0, lw], &o.name, 15.0, true, c.ink); a.label(pen, [l + 14.0, at + 32.0, lw], &format!("{what}, {}", o.host), 13.0, false, c.soft); let b = [l + w - tw - 10.0, at + 14.0, tw, 32.0]; pen.flat([b[0], b[1], tw, 32.0], c.paper, 16.0, 0, 0.0, None); a.glow(pen, b, 16.0); pen.text(b[0] + tw / 2.0, b[1] + 6.8, t, None, Look { size: 13.0, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); a.hot(pen, b, Act::Desk(Do::Cut(k))); at += 60.0;
        } at });
        // what it is for and what it may see, before anything is to be done; then one step after another. (Names of the other app stand only where one looks for them there)
        if !list.is_empty() { at += 10.0; } let t = self.tr("ให้ AI ของคุณแต่งห้องให้"); self.label(pen, [x + 4.0, at, w - 8.0], t, 15.0, true, c.ink); at += 27.0; at += pen.text(x + 4.0, at, self.tr("ถ้าคุณใช้ Claude หรือ ChatGPT บอกมันว่าอยากได้ห้องหรือรูปโปรไฟล์แบบไหน แล้วมันทำให้ มันเห็นแค่ห้องของคุณ อ่านแชทไม่ได้ และทุกอย่างที่มันแก้ในห้อง คุณย้อนกลับได้"), None, look, c.soft, 1.0)[1] + 18.0;
        if !self.net.on() { let t = self.tr("ต้องมีบัญชีก่อน"); at += pen.text(x + 4.0, at, t, None, Look { size: 14.5, ..look }, c.ink, 1.0)[1] + 12.0; let t = self.tr("สมัคร"); self.button(pen, [x, at, w, 46.0], t, true, true, Act::Desk(Do::Open(Desk::Up))); return at + 46.0; }
        let step = |a: &App, pen: &mut Pen, at: f32, n: &str, t: &'static str| -> f32 { let c = a.tone(); pen.flat([x + 4.0, at, 24.0, 24.0], bar::solid(c.ink), 12.0, 0, 0.0, None); pen.text(x + 16.0, at + 3.2, n, None, Look { size: 13.0, bold: true, side: Side::Centre, ..Look::default() }, [c.paper[0], c.paper[1], c.paper[2]], 1.0); pen.text(x + 40.0, at + 1.0, a.tr(t), None, Look { size: 15.0, max: w - 48.0, ..Look::default() }, c.ink, 1.0)[1].max(24.0) };
        at += step(self, pen, at, "1", "คัดลอกที่อยู่นี้") + 10.0;
        let r = [x, at, w, 50.0]; pen.flat(r, c.lift, 16.0, 0, 0.0, None); let t = self.tr(self.mine.done.unwrap_or("คัดลอก")); let tw = self.long(pen, t, 14.0, true); self.label(pen, [x + 16.0, at + 14.5, w - tw - 50.0], &address, 14.5, false, c.ink); self.label(pen, [x + w - tw - 16.0, at + 14.5, tw + 2.0], t, 14.0, true, c.ink);
        if !address.is_empty() { self.glow(pen, r, 16.0); self.hot(pen, r, Act::Desk(Do::Address)); } at += 68.0;
        at += step(self, pen, at, "2", "ในแอป AI ของคุณ เปิดเมนูนี้ แล้ววาง") + 6.0; for (n, way) in [("Claude", "Customize → Connectors → Add custom connector"), ("ChatGPT", "Plugins → + → Add custom MCP server")] { pen.text(x + 40.0, at, n, None, Look { size: 13.5, bold: true, ..Look::default() }, c.ink, 1.0); at += 20.0; at += pen.text(x + 40.0, at, way, None, Look { size: 13.5, lead: 1.42, max: w - 48.0, ..Look::default() }, c.soft, 1.0)[1] + 8.0; } at += 10.0;
        at += step(self, pen, at, "3", "กดยอมรับในหน้าที่เปิดขึ้นมา แล้วบอก AI ว่าอยากได้อะไร"); at + 8.0
    }
}
