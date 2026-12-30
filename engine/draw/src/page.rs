//! A page is data: a world, and the things standing in it. This file is the whole format.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Page {
    #[serde(default)] pub world: String,
    #[serde(default)] pub things: Vec<Thing>,
    /// the name is in one colour, and this is theirs: what they chose in the app before this one, or white where nobody chose anything
    #[serde(default, skip_serializing_if = "Option::is_none")] pub old: Option<Old>,
}
/// What somebody chose in the app before this one: the colour of their name, and the one that ran through their page.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Old { pub ink: [f32; 3], pub own: [f32; 3] }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Thing {
    pub id: u32,
    #[serde(flatten)]
    pub what: What,
    /// on a phone: a sheet 390 wide, from the top edge down
    pub tall: Spot,
    /// on a wide window: a sheet 810 x 700. Without one, the phone's arrangement stands in the middle
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wide: Option<Spot>,
}

/// Where a thing's centre is, how wide it is, how far it is turned (radians).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    #[serde(default)]
    pub r: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum What {
    Word { text: String, font: String, of: Stuff, #[serde(default)] colour: u8 },
    Photo { key: String, of: Stuff },
    Note { title: String, text: String, of: Stuff },
    Song { title: String, by: String, key: String },
}

/// What a thing is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stuff { Glass, Chrome, Gold, Pearl, Neon, Foil, Paper, Round, Smoke, Milk }

impl Stuff {
    pub fn name(self) -> &'static str {
        match self {
            Stuff::Glass => "กระจก", Stuff::Chrome => "โครเมียม", Stuff::Gold => "ทอง", Stuff::Pearl => "มุก", Stuff::Neon => "นีออน",
            Stuff::Foil => "ฟอยล์", Stuff::Paper => "ภาพพิมพ์", Stuff::Round => "วงกลม", Stuff::Smoke => "ควัน", Stuff::Milk => "น้ำนม",
        }
    }
}

impl What {
    pub fn can_be(&self) -> &'static [Stuff] {
        use Stuff::*;
        match self {
            What::Word { .. } => &[Glass, Chrome, Gold, Pearl, Neon, Foil],
            What::Photo { .. } => &[Paper, Glass, Round, Chrome, Gold],
            What::Note { .. } => &[Glass, Smoke, Milk],
            What::Song { .. } => &[],
        }
    }
    pub fn of(&self) -> Option<Stuff> {
        match self { What::Word { of, .. } | What::Photo { of, .. } | What::Note { of, .. } => Some(*of), What::Song { .. } => None }
    }
    pub fn make(&mut self, s: Stuff) {
        if !self.can_be().contains(&s) { return; }
        match self {
            // the same lamp again: the next colour of gas
            What::Word { of, colour, .. } if s == Stuff::Neon && *of == s => *colour = (*colour + 1) % NEON.len() as u8,
            What::Word { of, .. } | What::Photo { of, .. } | What::Note { of, .. } => *of = s,
            What::Song { .. } => {}
        }
    }
}

pub const NEON: [[f32; 3]; 5] = [[1.0, 0.24, 0.5], [0.24, 1.0, 0.55], [0.3, 0.65, 1.0], [1.0, 0.55, 0.15], [0.75, 0.35, 1.0]];
pub const FONTS: [&str; 10] = ["pirata", "greatvibes", "sniglet", "bodoni", "anton", "marker", "unifraktur", "monoton", "silkscreen", "kanit"];

/// A place: which footage, how it is graded, how much rain lies on glass there.
pub struct World { pub id: &'static str, pub name: &'static str, pub exposure: f32, pub contrast: f32, pub colour: f32, pub focus: f32, pub water: f32, pub mine: [f32; 3] }
const fn world(id: &'static str, name: &'static str, exposure: f32, contrast: f32, colour: f32, focus: f32, water: f32, mine: [f32; 3]) -> World { World { id, name, exposure, contrast, colour, focus, water, mine } }
/// So many of them are given to somebody, or offered. The rest are drawn, not filmed, and stand only behind whoever chose one in the app before this.
pub const PLACES: usize = 10;
pub const WORLDS: [World; 14] = [
    world("tokyo-rain", "โตเกียว ฝนตก", 0.92, 1.12, 1.18, 0.43, 0.8, [0.78, 0.12, 0.24]),
    world("candles", "แสงเทียน", 0.95, 1.05, 1.05, 0.42, 0.0, [0.69, 0.19, 0.05]),
    world("sunset-waves", "ทะเลหกโมงเย็น", 1.0, 1.05, 1.25, 0.55, 0.0, [0.82, 0.33, 0.48]),
    world("pine-fog", "ป่าหมอก", 0.62, 1.05, 0.9, 0.62, 0.25, [0.12, 0.56, 0.33]),
    world("milky-way", "ทางช้างเผือก", 1.25, 1.1, 1.25, 0.62, 0.0, [0.23, 0.37, 0.77]),
    world("snow-city", "เมืองหิมะ", 1.1, 1.05, 1.1, 0.86, 0.3, [0.76, 0.16, 0.39]),
    world("rain-window", "ฝนที่หน้าต่าง", 1.0, 1.05, 1.15, 0.5, 0.9, [0.2, 0.36, 0.7]),
    world("campfire", "กองไฟ", 1.0, 1.05, 1.1, 0.5, 0.0, [0.7, 0.3, 0.08]),
    world("fireplace", "เตาผิง", 0.8, 1.05, 1.0, 0.45, 0.0, [0.66, 0.24, 0.12]),
    world("autumn-leaves", "ใบไม้ร่วง", 0.85, 1.05, 1.15, 0.7, 0.0, [0.75, 0.45, 0.1]),
    world("palm-pink", "ถนนต้นปาล์ม", 0.95, 1.05, 1.0, 0.5, 0.0, [0.62, 0.3, 0.55]),
    world("metro-pop", "ป๊อป", 0.9, 1.0, 1.0, 0.5, 0.0, [0.85, 0.1, 0.42]),
    world("aero-sea", "ทะเลกับฟองสบู่", 0.9, 1.0, 1.0, 0.5, 0.0, [0.08, 0.45, 0.78]),
    world("plain", "", 1.0, 1.0, 1.0, 0.5, 0.0, [0.2, 0.38, 0.92]),
];
/// No footage at all: one dark ground. This is where somebody stands who never chose anything, in plain letters: no taste is picked for them.
/// It is the last of them, and no file goes with it (host/src/lib.rs paints it).
pub const PLAIN: usize = WORLDS.len() - 1;
/// What is theirs there: the colour people tell them apart by. worker/door/person.ts (`OWN`) says the same.
pub const OWN: [[f32; 3]; 6] = [[0.2, 0.38, 0.92], [0.44, 0.32, 0.88], [0.05, 0.48, 0.45], [0.8, 0.26, 0.2], [0.76, 0.2, 0.48], [0.12, 0.48, 0.28]];
/// The number a machine makes of who somebody is, so that every one of them shows them in the same.
pub fn lot(id: &str) -> usize { id.bytes().fold(7usize, |a, b| (a * 31 + b as usize) % 99_991) }
pub fn world_of(id: &str) -> &'static World { WORLDS.iter().find(|w| w.id == id).unwrap_or(&WORLDS[PLAIN]) }
