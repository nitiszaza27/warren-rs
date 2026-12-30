//! The light of a room that has one: its remote lies on the page, and whoever is there may press it. A visitor turns the light in their own window
//! and nowhere else, and finds it as its owner left it when they come again; in your own room the colour you press is the room's.
use super::{era, *};
use warren_page::Op;

/// The colour the room of 2020 was lit in, round the wheel.
const MADE_IN: f32 = 312.0;
/// The seven a remote goes through by itself.
const ROUND: [f32; 7] = [0.0, 30.0, 56.0, 125.0, 180.0, 232.0, 284.0];
/// How long the eye of the remote is lit when a key goes down.
const BEAM: f32 = 0.28;

/// A key of the remote.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key { /// back as it was
    On, Off, Up, Down, White, /// so many degrees round the wheel
    Turn(u16), /// by itself: one colour after another, bright and dim, slowly round, faster round
    Flash, Strobe, Fade, Smooth, /// as its owner has it
    Back }
impl Key {
    pub fn of(t: &str) -> Option<Key> { Some(match t { "on" => Key::On, "off" => Key::Off, "up" => Key::Up, "down" => Key::Down, "white" => Key::White, "flash" => Key::Flash, "strobe" => Key::Strobe, "fade" => Key::Fade, "smooth" => Key::Smooth, "back" => Key::Back, n => Key::Turn(n.parse().ok()?) }) }
    /// What it is called for whoever listens.
    pub fn called(self) -> &'static str { match self {
        Key::On => "เปิดไฟ", Key::Off => "ปิดไฟ", Key::Up => "ไฟสว่างขึ้น", Key::Down => "หรี่ไฟ", Key::White => "ไฟสีขาว", Key::Flash => "ไฟเปลี่ยนสีทีละสี", Key::Strobe => "ไฟกะพริบช้าๆ", Key::Fade => "ไฟไล่สีช้าๆ", Key::Smooth => "ไฟไล่สี", Key::Back => "สีเดิม",
        Key::Turn(d) => match d { 0..12 | 345.. => "ไฟสีแดง", 12..48 => "ไฟสีส้ม", 48..75 => "ไฟสีเหลือง", 75..165 => "ไฟสีเขียว", 165..205 => "ไฟสีฟ้า", 205..245 => "ไฟสีน้ำเงิน", 245..300 => "ไฟสีม่วง", _ => "ไฟสีชมพู" },
    } }
}
/// What somebody did to the light of the room they are in. It is not kept.
#[derive(Clone, Copy, Debug)]
pub struct Lamp { who: usize, hue: Option<f32>, /// 0 bright, 1 half, 2 dark
    low: u8, runs: Option<(Key, f32)>, pressed: f32 }

/// A colour of the wheel as a turn from the one the room was made in.
fn turn(to: f32) -> f32 { (to - MADE_IN + 540.0).rem_euclid(360.0).to_radians() - std::f32::consts::PI }
impl App {
    fn turned_here(&self, i: usize) -> Option<&Lamp> { self.web.lamp.as_ref().filter(|l| l.who == i) }
    /// Whoever comes in finds the light as its owner has it.
    pub(super) fn lamp_as_it_was(&mut self) { self.web.lamp = None; }
    pub(super) fn lamp_key(&mut self, i: usize, key: Key) {
        let own = self.house.rooms[i].era.as_ref().map_or(0.0, |e| e.hue); let now = self.light_of(i, own); let time = self.time;
        let mut l = self.turned_here(i).copied().unwrap_or(Lamp { who: i, hue: None, low: 0, runs: None, pressed: time }); l.pressed = time;
        match key {
            // (what was dark comes on as it was; what is on goes back to what it was before anybody touched it)
            Key::On => if l.low == 2 { l.low = 0; } else { (l.hue, l.runs, l.low) = (None, None, 0); }, Key::Back => (l.hue, l.runs, l.low) = (None, None, 0),
            Key::Off => l.low = 2, Key::Up => l.low = 0, Key::Down => l.low = 1, Key::White => (l.hue, l.runs, l.low) = (Some(era::WHITE), None, 0),
            Key::Turn(d) if i == 0 => { (l.hue, l.runs, l.low) = (None, None, 0); self.does_to_page(vec![Op::Tint { hue: turn(d as f32) }]); }
            Key::Turn(d) => (l.hue, l.runs, l.low) = (Some(turn(d as f32)), None, 0),
            // whoever asked for less that moves gets the next colour, and the one after that when they press again
            _ if self.still => { let at = (now.to_degrees() + MADE_IN).rem_euclid(360.0); let next = ROUND.into_iter().find(|c| *c > at + 4.0).unwrap_or(ROUND[0]); (l.hue, l.runs, l.low) = (Some(turn(next)), None, 0); }
            _ => { l.hue = Some(if now > era::WHITE / 2.0 { own } else { now }); (l.runs, l.low) = (Some((key, time)), 0); }
        }
        self.web.lamp = Some(l); self.web.rev += 1; self.asks.push(Ask::Tick);
    }
    /// The colour a room is lit in for whoever looks at it now, where its owner has it in `own`.
    pub(super) fn light_of(&self, i: usize, own: f32) -> f32 {
        let Some(l) = self.turned_here(i) else { return own }; let from = l.hue.unwrap_or(own); let Some((key, since)) = l.runs else { return from }; let t = (self.time - since).max(0.0);
        match key { Key::Flash => turn(ROUND[t as usize % ROUND.len()]), Key::Fade => from + t / 40.0 * std::f32::consts::TAU, Key::Smooth => from + t / 12.0 * std::f32::consts::TAU, _ => from }
    }
    /// The colour a page like this one is put on in: the one that is seen, where that is one a page can have.
    pub(super) fn light_to_wear(&self, i: usize, own: f32) -> f32 { let h = self.light_of(i, own); if h > era::WHITE / 2.0 { own } else { turn((h.to_degrees() + MADE_IN).rem_euclid(360.0)) } }
    /// The words of `data-if` that are about it: touched at all, half, dark, a key just went down.
    pub(super) fn lamp_is(&self, i: usize, w: &str) -> bool {
        let Some(l) = self.turned_here(i) else { return false }; let dim = l.low == 1 || matches!(l.runs, Some((Key::Strobe, t)) if ((self.time - t) / 0.9) as u32 % 2 == 1);
        match w { "half" => dim, "off" => l.low == 2, "beam" => self.time - l.pressed < BEAM, _ => l.hue.is_some() || l.low > 0 }
    }
    /// Does it move, on the page that is open?
    pub(super) fn lamp_on(&self) -> bool { self.web.lamp.as_ref().is_some_and(|l| self.place == Place::Page(l.who) && (l.runs.is_some() || self.time - l.pressed < BEAM + 0.1)) }
}
