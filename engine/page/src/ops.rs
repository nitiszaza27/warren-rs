//! Changing a page. Everything a hand does in the app is one of these, and so is everything an AI does. Each is done whole or
//! not at all, and says so.
use crate::{years::{called, free}, *};
use crate::away;
use serde_json::to_value;

/// Something of the year's, or something its owner added.
#[derive(Clone, Debug, PartialEq)] pub enum Which { Part(String), Thing(String) }
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// another year. The words, photos, links and things come along; how the parts were moved waits with the year it was done in
    Wear { id: String, from: Option<String> }, /// None puts back what the year has there
    Say { slot: String, text: Option<String> }, Hang { slot: String, photo: Option<String> },
    /// Whatever is not said stays as it is. For a thing `s` makes it that many times wider, `w` says how wide.
    Move { what: Which, x: Option<f32>, y: Option<f32>, s: Option<f32>, r: Option<f32>, w: Option<f32>, on: Option<String> },
    /// `move` with `size: 'phone'`: the same on the phone's page of this year, and nowhere else
    Phone { what: Which, x: Option<f32>, y: Option<f32>, s: Option<f32>, r: Option<f32>, w: Option<f32>, on: Option<String> },
    Hide { part: String }, Show { part: String }, Front { what: Which }, Behind { what: Which },
    /// fields as in `Thing`; without `x` and `y` it gets a free corner
    Add { thing: Map<String, Value> }, Change { thing: String, to: Map<String, Value> }, Remove { thing: String },
    /// adds one, or gives the one with this address another title
    Link { title: String, url: String }, Unlink { url: String }, /// each named by its place now, its address or its title; those not named come after
    Order { links: Vec<Value> }, Song { song: Option<Song> }, Tint { hue: f32 },
    /// what lies behind the whole page. None: what the year has there
    Ground { photo: Option<String> }, /// which sticker falls over the page when somebody comes by. None: nothing does
    Fall { of: Option<String> }, /// how the photo in a place lies there. Whatever is not said stays as it is; nothing said at all: as it lay before anybody touched it
    Fit { slot: String, x: Option<f32>, y: Option<f32>, s: Option<f32> }, /// which letters the words in a place are set in. None: the year's
    Letters { slot: String, face: Option<String> }, /// whom they show as their friends, in that order. None: whoever they have
    Friends { list: Option<Vec<String>> } }

/// An operation that was done: which of those asked for, what it did, and the name of the thing it made.
#[derive(Clone, Debug, PartialEq, Serialize)] pub struct Did { pub op: usize, pub did: String, #[serde(skip_serializing_if = "Option::is_none")] pub thing: Option<String>, /// for `wear`: the parts that are put away in this year too, with something of theirs in them
    #[serde(skip_serializing_if = "nil")] pub away: Vec<String>, /// for `add`, `move` and `front`: what it lies on when all of this is done, parts and things
    #[serde(skip_serializing_if = "nil")] pub covers: Vec<String> }
/// An operation that was not done, or one (`how`: mended) that was done with something in it put right. `op` is -1 for what was
/// not right about the page itself; `at` says where.
#[derive(Clone, Debug, PartialEq, Serialize)] pub struct Refused { pub op: i32, pub how: How, #[serde(skip_serializing_if = "nil")] pub at: String, pub why: String }
impl Refused { fn no(op: usize, why: impl Into<String>) -> Refused { Refused { op: op as i32, how: How::Refused, at: String::new(), why: why.into() } } }
#[derive(Clone, Debug, PartialEq, Serialize)] pub struct Edited { pub doc: Page, pub done: Vec<Did>, pub wrong: Vec<Refused> }
type Said = Result<String, String>;

const OPS: &str = "wear, say, hang, move, hide, show, front, behind, add, change, remove, link, unlink, order, song, tint, ground, fall, fit, letters, friends";
const PLACE: [&str; 5] = ["on", "x", "y", "w", "r"];
/// The most in one go. Every one after that is told; past `LOT` none is looked at.
const MANY: usize = 200;
const LOT: usize = 2000;

impl Op {
    /// An operation as it is written: `{ "do": "say", "slot": "title", "text": "…" }`.
    pub fn read(v: &Value) -> Result<Op, String> {
        let m = v.as_object().ok_or("an operation is an object: { do: 'say', slot: 'title', text: '…' }")?;
        let word = |k: &str| match m.get(k) { None | Some(Value::Null) => Ok(None), Some(Value::String(s)) => Ok(Some(s.clone())), Some(_) => Err(format!("`{k}` has to be words")) };
        let must = |k: &str| word(k)?.filter(|s| !s.is_empty()).ok_or(format!("`{k}` is missing"));
        let num = |k: &str| match m.get(k) { None | Some(Value::Null) => Ok(None), Some(v) => v.as_f64().map(|n| Some(n as f32)).filter(|n| n.is_some_and(f32::is_finite)).ok_or(format!("`{k}` has to be a number")) };
        let which = || match (word("part")?, word("thing")?) { (Some(p), None) => Ok(Which::Part(p)), (None, Some(t)) => Ok(Which::Thing(t)), _ => Err("say which: `part` or `thing`".to_string()) };
        let but = |keys: &[&str]| m.iter().filter(|(k, _)| !keys.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect::<Map<String, Value>>();
        let name = word("do")?.or(word("op")?).unwrap_or_default();
        Ok(match name.as_str() {
            "wear" => Op::Wear { id: must("id")?, from: word("from")? }, "say" => Op::Say { slot: must("slot")?, text: word("text")? }, "hang" => Op::Hang { slot: must("slot")?, photo: word("photo")?.filter(|p| !p.is_empty()) },
            "move" => { let (what, x, y, s, r, w, on) = (which()?, num("x")?, num("y")?, num("s")?, num("r")?, num("w")?, word("on")?); match word("size")?.as_deref() { None | Some("" | "wide") => Op::Move { what, x, y, s, r, w, on }, Some("phone") => Op::Phone { what, x, y, s, r, w, on }, Some(_) => return Err("`size` is 'phone', or left out for the wide page".into()) } }
            "hide" => Op::Hide { part: must("part")? }, "show" => Op::Show { part: must("part")? }, "front" => Op::Front { what: which()? }, "behind" => Op::Behind { what: which()? },
            "add" => Op::Add { thing: match m.get("thing") { Some(Value::Object(t)) => t.clone(), Some(_) => return Err("`thing` has to be { kind, … }".into()), None => but(&["do", "op"]) } },
            "change" => Op::Change { thing: must("thing")?, to: but(&["do", "op", "thing", "id"]) }, "remove" => Op::Remove { thing: must("thing")? },
            "link" => Op::Link { title: word("title")?.unwrap_or_default(), url: must("url")? }, "unlink" => Op::Unlink { url: must("url")? },
            "order" => Op::Order { links: m.get("links").and_then(Value::as_array).cloned().ok_or("`links` has to be a list")? },
            "song" => { let v = m.get("song").cloned().unwrap_or(Value::Object(but(&["do", "op"]))); if v.is_null() { return Ok(Op::Song { song: None }); } let mut r = Reader { home: true, strict: true, ..Reader::default() }; let song = r.song(&v); if let Some(w) = no(r.wrong, &mut vec![]).first() { return Err(w.why.clone()); } Op::Song { song: song.map(|s| said_as(s, &v)) } }
            "tint" => Op::Tint { hue: num("hue")?.ok_or("`hue` is missing")? },
            "ground" => Op::Ground { photo: word("photo")?.filter(|p| !p.is_empty()) }, "fall" => Op::Fall { of: word("of")?.filter(|p| !p.is_empty()) }, "fit" => Op::Fit { slot: must("slot")?, x: num("x")?, y: num("y")?, s: num("s")? }, "letters" => Op::Letters { slot: must("slot")?, face: word("face")?.filter(|f| !f.is_empty()) },
            "friends" => Op::Friends { list: match m.get("list") { None | Some(Value::Null) => None, Some(Value::Array(l)) => Some(l.iter().map(|f| f.as_str().map(|f| f.trim_start_matches('@').to_string()).ok_or(NOBODY.to_string())).collect::<Result<_, _>>()?), Some(_) => return Err("`list` has to be a list of usernames".into()) } },
            "" => return Err(format!("`do` is missing. It is one of {OPS}")), other => return Err(format!("there is no operation \"{}\". There are {OPS}", cut(other, 20))),
        })
    }
    /// The same, written down: what `read` reads.
    pub fn json(&self) -> Value {
        let at = |o: &mut Value, w: &Which| match w { Which::Part(p) => o["part"] = json!(p), Which::Thing(t) => o["thing"] = json!(t) };
        match self {
            Op::Wear { id, from } => { let mut o = json!({ "do": "wear", "id": id }); if let Some(f) = from { o["from"] = json!(f); } o } Op::Say { slot, text } => json!({ "do": "say", "slot": slot, "text": text }), Op::Hang { slot, photo } => json!({ "do": "hang", "slot": slot, "photo": photo }),
            Op::Move { what, x, y, s, r, w, on } | Op::Phone { what, x, y, s, r, w, on } => { let mut o = json!({ "do": "move" }); at(&mut o, what); for (k, v) in [("x", x), ("y", y), ("s", s), ("r", r), ("w", w)] { if let Some(v) = v { o[k] = json!(v); } } if let Some(p) = on { o["on"] = json!(p); } if matches!(self, Op::Phone { .. }) { o["size"] = json!("phone"); } o }
            Op::Hide { part } => json!({ "do": "hide", "part": part }), Op::Show { part } => json!({ "do": "show", "part": part }), Op::Front { what } => { let mut o = json!({ "do": "front" }); at(&mut o, what); o } Op::Behind { what } => { let mut o = json!({ "do": "behind" }); at(&mut o, what); o }
            Op::Add { thing } => json!({ "do": "add", "thing": thing }), Op::Change { thing, to } => { let mut o = to.clone(); o.insert("do".into(), "change".into()); o.insert("thing".into(), json!(thing)); Value::Object(o) } Op::Remove { thing } => json!({ "do": "remove", "thing": thing }),
            Op::Link { title, url } => json!({ "do": "link", "title": title, "url": url }), Op::Unlink { url } => json!({ "do": "unlink", "url": url }), Op::Order { links } => json!({ "do": "order", "links": links }), Op::Song { song } => json!({ "do": "song", "song": song }), Op::Tint { hue } => json!({ "do": "tint", "hue": hue }),
            Op::Ground { photo } => json!({ "do": "ground", "photo": photo }), Op::Fall { of } => json!({ "do": "fall", "of": of }), Op::Fit { slot, x, y, s } => { let mut o = json!({ "do": "fit", "slot": slot }); for (k, v) in [("x", x), ("y", y), ("s", s)] { if let Some(v) = v { o[k] = json!(v); } } o } Op::Letters { slot, face } => json!({ "do": "letters", "slot": slot, "face": face }), Op::Friends { list } => json!({ "do": "friends", "list": list }),
        }
    }
    /// Something new, from what it is made of.
    pub fn add(t: &Thing) -> Op { let Ok(Value::Object(mut m)) = to_value(t) else { return Op::Add { thing: Map::new() } }; if t.id.is_empty() { m.remove("id"); } if t.w == 0.0 { m.remove("w"); } if t.x == 0.0 && t.y == 0.0 && t.on.is_empty() { m.remove("x"); m.remove("y"); } Op::Add { thing: m } }

    /// What is called `old` in it is called `new`.
    pub fn rename(&mut self, old: &str, new: &str) {
        let to = |t: &mut String| if t == old { *t = new.into(); };
        match self { Op::Move { what: Which::Thing(t), .. } | Op::Phone { what: Which::Thing(t), .. } | Op::Front { what: Which::Thing(t) } | Op::Behind { what: Which::Thing(t) } | Op::Change { thing: t, .. } | Op::Remove { thing: t } => to(t), Op::Add { thing } => if thing.get("id").and_then(Value::as_str) == Some(old) { thing.insert("id".into(), new.into()); }, _ => {} }
    }
    /// What it puts somewhere, and whether on the phone.
    fn lies(&self) -> Option<(Which, bool)> { match self { Op::Add { .. } => Some((Which::Thing(String::new()), false)), Op::Move { what, .. } | Op::Front { what } => Some((what.clone(), false)), Op::Phone { what, .. } => Some((what.clone(), true)), _ => None } }
    /// What something new is called by whoever sent it. They go on calling it that for the rest of their operations.
    fn calls_it(&self) -> Option<String> { match self { Op::Add { thing } => thing.get("id").and_then(Value::as_str).filter(|i| !i.is_empty()).map(String::from), _ => None } }

    fn apply(&self, p: &mut Page, home: bool, right: &mut Vec<Wrong>) -> Result<(String, Option<String>), String> {
        if let Op::Add { thing } = self { return add(p, thing, home, right).map(|(t, id)| (t, Some(id))); }
        self.apply_to(p, home, right).map(|t| (t, None))
    }
    /// `right`: what was put right in it, or went because of it.
    fn apply_to(&self, p: &mut Page, home: bool, right: &mut Vec<Wrong>) -> Said {
        match self {
            Op::Wear { id, from } => {
                let y = year(id).ok_or(format!("there is no year \"{}\". There are {}", cut(id, 20), ids(years().iter().map(|y| y.id))))?;
                if let Some(f) = from { p.from = cut(&clean(f), 64); } else if p.id != *id { p.from.clear(); }
                if p.id != *id { let was = p.id.clone(); away::wear(p, y); put::wear(p, &was, y); } let still = away::parts(p, y);
                Ok(format!("the page wears {} now{}", y.name, if still.is_empty() { String::new() } else { format!(". Still put away, so nobody else sees it: {}. {{ do: 'show', part: '{}' }} brings it back", still.join(", "), still[0]) }))
            }
            Op::Say { slot, text } => {
                let y = worn(p)?; let s = some(slot, y.slot(slot), years().iter().find_map(|y| y.slot(slot)), "place for words", || ids(y.words.iter().map(|w| w.id)), y)?;
                let Some(t) = text else { p.words.remove(slot); away::follow(p); return Ok(format!("{slot} shows the year's own words again")) }; let sent = t; let t = clean(t); if t != *sent { right.push(unseen("text")); } let n = t.chars().count(); if n > LETTERS { return Err(format!("{n} letters; the most is {LETTERS}")); }
                p.words.insert(slot.clone(), t); away::follow(p); Ok(if y.slot(slot).is_none() { format!("written. {} has no \"{slot}\", so it shows when a year that has one is worn", y.name) } else if n > s.most { format!("wrote {slot}: {n} letters where about {} fit, so its end is cut off", s.most) } else { format!("wrote {slot}") })
            }
            Op::Hang { slot, photo } => {
                let y = worn(p)?; some(slot, y.photo(slot), years().iter().find_map(|y| y.photo(slot)), "place for a photo", || ids(y.photos.iter().map(|w| w.id)), y)?;
                let Some(k) = photo else { p.photos.remove(slot); p.fit.remove(slot); away::follow(p); return Ok(format!("{slot} shows the year's own photo again")) }; if !picture(k, home) { return Err(NOT_A_PHOTO.into()); }
                // (how the last one lay there says nothing about this one)
                if p.photos.insert(slot.clone(), k.clone()).as_ref() != Some(k) { p.fit.remove(slot); } away::follow(p); Ok(format!("hung it as {slot}"))
            }
            Op::Move { what: Which::Part(id), x, y, s, r, .. } | Op::Phone { what: Which::Part(id), x, y, s, r, .. } => {
                part(p, id)?; for (k, v, (lo, hi)) in [("x", x, FAR), ("y", y, FAR), ("s", s, SCALE), ("r", r, TURN)] { if let Some(v) = v && (*v < lo || *v > hi) { return Err(format!("`{k}` goes from {lo} to {hi}")); } }
                if matches!(self, Op::Phone { .. }) { put::part(p, id, [*x, *y, *s, *r])?; return Ok(format!("moved {id} on the phone")); }
                let m = p.moved.entry(id.clone()).or_default(); if let Some(v) = x { m.x = round(*v, 10.0); } if let Some(v) = y { m.y = round(*v, 10.0); } if let Some(v) = s { m.s = round(*v, 1000.0); } if let Some(v) = r { m.r = round(*v, 10000.0); } tidy(p, id); Ok(format!("moved {id}"))
            }
            Op::Phone { what: Which::Thing(id), x, y, s, r, w, on } => {
                if p.thing(id).is_none() { return Err(lacks(p, id)); } if let Some(on) = on { part(p, on)?; } let mut new = p.clone(); put::thing(&mut new, id, [*x, *y, *s, *r, *w], on.as_deref())?; let to = new.thing(id).and_then(|t| t.on_phone(&p.id)).cloned().unwrap_or_default();
                for (k, v, (lo, hi)) in [("x", to.x, FAR), ("y", to.y, FAR), ("r", to.r, TURN), ("w", to.w, WIDTH)] { if v < lo || v > hi { return Err(format!("`{k}` goes from {lo} to {hi}")); } } *p = new; Ok(format!("moved {id} on the phone"))
            }
            Op::Move { what: Which::Thing(id), x, y, s, r, w, on } => {
                let t = p.thing(id).ok_or_else(|| lacks(p, id))?; let mut to = Map::new(); for (k, v, n) in [("x", x, 10.0), ("y", y, 10.0), ("r", r, 10000.0), ("w", w, 10.0)] { if let Some(v) = v { to.insert(k.into(), json!(round(*v, n))); } }
                if let Some(s) = s { to.insert("w".into(), json!(round(w.unwrap_or(t.w) * s, 10.0))); } if let Some(o) = on { to.insert("on".into(), json!(o)); } change(p, id, &to, home, right)?; Ok(format!("moved {id}"))
            }
            Op::Hide { part: id } => { part(p, id)?; away::hide(p, worn(p)?, id); Ok(format!("put {id} away")) }
            Op::Show { part: id } => { part(p, id)?; away::show(p, worn(p)?, id); Ok(format!("{id} is there again")) }
            Op::Front { what } => { let z = (p.layers().1 + 1).min(LAYER); layer(p, what, z)?; Ok("it lies on top of everything".into()) } Op::Behind { what } => { let z = (p.layers().0 - 1).max(-LAYER); layer(p, what, z)?; Ok("it lies behind everything".into()) }
            Op::Add { .. } => Err(String::new()),
            Op::Change { thing, to } => { if to.is_empty() { return Err("say what to change".into()); } change(p, thing, to, home, right)?; Ok(format!("{thing} is now {}", p.thing(thing).map_or(String::new(), called))) }
            Op::Remove { thing } => { let n = p.things.iter().position(|t| t.id == *thing).ok_or_else(|| lacks(p, thing))?; p.named = p.count(); let t = p.things.remove(n); if t.kind == Kind::Link && !p.things.iter().any(|o| o.url == t.url) { p.links.retain(|l| l.url != t.url); } Ok(format!("took away {}", called(&t))) }
            Op::Link { title, url } => link(p, title, url, right).map(|new| if new { format!("added the link {url}") } else { format!("the link {url} has another title") }),
            Op::Unlink { url } => { let n = p.links.len() + p.things.len(); p.named = p.count(); p.links.retain(|l| l.url != *url); p.things.retain(|t| t.kind != Kind::Link || t.url != *url); if p.links.len() + p.things.len() == n { Err("no link here has that address".into()) } else { Ok(format!("took away the link {url}")) } }
            Op::Order { links } => {
                let mut left: Vec<Option<Link>> = p.links.iter().cloned().map(Some).collect(); let mut new = vec![];
                for v in links { let n = v.as_u64().map(|n| n as usize).or_else(|| { let s = v.as_str().or(v["url"].as_str())?; p.links.iter().position(|l| l.url == s).or_else(|| p.links.iter().position(|l| l.title == s)) }); match n.and_then(|n| left.get_mut(n)) { Some(l) => new.extend(l.take()), None => return Err(format!("no link here is {v}. There are {}", ids(p.links.iter().map(|l| l.url.as_str())))) } }
                new.extend(left.into_iter().flatten()); p.links = new; Ok("the links are in that order".into())
            }
            Op::Song { song: None } => { p.song = None; Ok("there is no song any more".into()) }
            // the place that says what is playing follows the song, whatever stood there before
            Op::Song { song: Some(s) } => { let v = to_value(s).unwrap_or_default(); let mut r = Reader { home, strict: true, ..Reader::default() }; let s = r.song(&v); if let Some(w) = no(r.wrong, right).first() { return Err(w.why.clone()); } let Some(mut s) = s else { return Err("a song needs at least a title".into()) }; if p.words.remove("song").is_some_and(|t| !t.trim().is_empty()) { right.push(Wrong { at: "words.song".into(), how: How::Dropped, why: "what they had written there is gone: that place says what is playing".into() }); } if let Some(was) = p.song.take().filter(|o| o.url == s.url) { for (k, v) in was.rest { s.rest.entry(k).or_insert(v); } } let t = format!("the song is \"{}\"", s.title); p.song = Some(s); Ok(t) }
            Op::Fall { of: None } => { worn(p)?; p.fall.clear(); Ok("nothing falls over the page any more".into()) }
            Op::Fall { of: Some(k) } => { worn(p)?; let Some(s) = sticker(k).filter(|s| s.falls()) else { return Err(format!("\"{}\" is nothing that can fall. There are {}", cut(k, 24), ids(stickers().iter().filter(|s| s.falls()).map(|s| s.id)))) }; p.fall = k.clone(); Ok(format!("when somebody comes by, it falls over the page for a moment: {}", s.what)) }
            Op::Ground { photo: None } => { let y = worn(p)?; p.ground.clear(); Ok(format!("behind everything lies what {} has there again", y.name)) }
            Op::Ground { photo: Some(k) } => {
                worn(p)?; if !media(k) && !(home && k.starts_with("my-") && picture(k, true)) && ground(k).is_none() { return Err(format!("behind the page there can be a photo that was uploaded (\"/media/…\"), or one of {}", ids(grounds().iter().map(|g| g.id)))); }
                p.ground = k.clone(); Ok(format!("behind everything lies {} now. It is dimmed as far as the words on it need", ground(k).map_or("their photo", |g| g.what)))
            }
            Op::Fit { slot, x, y, s } => {
                let w = worn(p)?; some(slot, w.photo(slot), years().iter().find_map(|y| y.photo(slot)), "place for a photo", || ids(w.photos.iter().map(|w| w.id)), w)?;
                if x.is_none() && y.is_none() && s.is_none() { p.fit.remove(slot); return Ok(format!("{slot} lies as it did at first")); }
                for (k, v, (lo, hi)) in [("x", x, (0.0, 1.0)), ("y", y, (0.0, 1.0)), ("s", s, (1.0, CLOSER))] { if let Some(v) = v && (*v < lo || *v > hi) { return Err(format!("`{k}` goes from {lo} to {hi}")); } }
                let mut f = p.fit.remove(slot).unwrap_or_default(); if let Some(v) = x { f.x = round(*v, 1000.0); } if let Some(v) = y { f.y = round(*v, 1000.0); } if let Some(v) = s { f.s = round(*v, 1000.0); } if f != Fit::default() { p.fit.insert(slot.clone(), f); } Ok(format!("another piece of the photo is seen as {slot}"))
            }
            Op::Letters { slot, face: f } => {
                let y = worn(p)?; some(slot, y.slot(slot), years().iter().find_map(|y| y.slot(slot)), "place for words", || ids(y.words.iter().map(|w| w.id)), y)?;
                let Some(f) = f else { p.letters.remove(slot); return Ok(format!("{slot} is in the year's own letters again")) }; let l = face(f).ok_or_else(|| no_letters(f))?; p.letters.insert(slot.clone(), f.clone()); Ok(format!("{slot} is in {} now", l.what))
            }
            Op::Friends { list: None } => { p.friends = None; Ok("nobody is chosen: the page shows whoever they have".into()) }
            Op::Friends { list: Some(l) } => {
                if l.len() > FRIENDS { return Err(format!("{} friends; the most is {FRIENDS}", l.len())); } if let Some(f) = l.iter().find(|f| !somebody(f)) { return Err(format!("\"{}\": {NOBODY}", cut(f, 24))); } let mut v: Vec<String> = vec![]; for f in l { if !v.contains(f) { v.push(f.clone()); } }
                let n = v.len(); p.friends = Some(v); Ok(match n { 0 => "the page shows no friends".into(), 1 => "one friend is shown".into(), n => format!("{n} friends are shown, in that order") })
            }
            Op::Tint { hue } => { if !(-7.0..=7.0).contains(hue) { return Err("`hue` goes from -7 to 7 radians".into()); } p.hue = round(*hue, 1000.0); Ok(format!("the colours are turned {} degrees", hue.to_degrees().round())) }
        }
    }
}
fn worn(p: &Page) -> Result<&'static Year, String> { if !p.id.is_empty() && year(&p.id).is_none() { return Err(format!("the page wears \"{}\", which this version of Warren does not know yet, so it cannot say what is where in it", cut(&p.id, 20))); } year(&p.id).ok_or_else(|| format!("the page wears no year yet. First {{ do: 'wear', id: '2007' }}; there are {}", ids(years().iter().map(|y| y.id)))) }
/// A place in this year, or at least in another one.
fn some<'a, T>(id: &str, here: Option<&'a T>, else_: Option<&'a T>, what: &str, all: impl Fn() -> String, y: &Year) -> Result<&'a T, String> { if id.starts_with('@') { return Err(format!("{id} is filled in by Warren")); } here.or(else_).ok_or_else(|| format!("{} has no {what} called \"{}\". There are {}", y.name, cut(id, 40), all())) }
fn part(p: &Page, id: &str) -> Result<(), String> { let y = worn(p)?; if y.part(id).is_some() { Ok(()) } else { Err(format!("{} has no part \"{}\". There are {}", y.name, cut(id, 40), ids(y.parts.iter().map(|q| q.id)))) } }
fn lacks(p: &Page, id: &str) -> String { if p.things.is_empty() { "nothing was added to this page yet".into() } else { format!("nothing here is called \"{}\". There are {}", cut(id, 24), ids(p.things.iter().map(|t| t.id.as_str()))) } }
/// A part that is where the year has it is not written down.
fn tidy(p: &mut Page, id: &str) { if p.moved.get(id).is_some_and(|m| *m == Moved::default()) { p.moved.remove(id); } }
fn layer(p: &mut Page, what: &Which, z: i32) -> Result<(), String> { match what { Which::Part(id) => { part(p, id)?; p.moved.entry(id.clone()).or_default().z = z; tidy(p, id); } Which::Thing(id) => { let why = lacks(p, id); p.things.iter_mut().find(|t| t.id == *id).ok_or(why)?.z = z; } } Ok(()) }
/// A song with its words as they were sent, so that what is put right in them is told when it is done.
fn said_as(mut s: Song, v: &Value) -> Song { for (to, k) in [(&mut s.title, "title"), (&mut s.by, "by")] { if let Some(t) = v[k].as_str() { *to = t.into(); } } s }
fn unseen(at: &str) -> Wrong { Wrong { at: at.into(), how: How::Mended, why: UNSEEN.into() } }
/// What is no reason not to do it goes into `right`; the rest comes back.
fn no(wrong: Vec<Wrong>, right: &mut Vec<Wrong>) -> Vec<Wrong> { let (fine, no): (Vec<_>, Vec<_>) = wrong.into_iter().partition(|w| w.why == UNSEEN); right.extend(fine.into_iter().map(|w| unseen(w.at.trim_matches('.')))); no }
/// True when it was not there yet.
fn link(p: &mut Page, title: &str, url: &str, right: &mut Vec<Wrong>) -> Result<bool, String> {
    if !web(url) { return Err(NOT_AN_ADDRESS.into()); } let host = || url.split("//").nth(1).unwrap_or(url).split('/').next().unwrap_or("").trim_start_matches("www.").to_string(); let sent = title.trim(); let title = clean(title).replace('\n', " "); let title = title.trim(); let n = title.chars().count(); if n > TITLE { right.push(Wrong { at: "title".into(), how: How::Mended, why: format!("{n} letters; the most is {TITLE}, so its end is gone") }); } else if title != sent { right.push(unseen("title")); } let title = cut(title, TITLE); let title = if title.is_empty() { host() } else { title };
    if let Some(l) = p.links.iter_mut().find(|l| l.url == url) { l.title = title; return Ok(false); } if p.links.len() >= LINKS { return Err(format!("there are {LINKS} links already, the most there can be")); } p.links.push(Link { title, url: url.into(), ..Link::default() }); Ok(true)
}
/// A thing with every field right, or why it is not.
fn made(v: &Value, home: bool, right: &mut Vec<Wrong>) -> Result<Thing, String> { let mut r = Reader { home, strict: true, ..Reader::default() }; let t = r.thing(v, ""); let wrong = no(r.wrong, right); match t { Some(t) if wrong.is_empty() => Ok(t), _ => Err(why_not(&wrong)) } }
fn why_not(wrong: &[Wrong]) -> String { wrong.iter().map(|w| match w.at.trim_matches('.') { "" => w.why.clone(), at => format!("{at}: {}", w.why) }).collect::<Vec<_>>().join("; ") }
fn add(p: &mut Page, m: &Map<String, Value>, home: bool, right: &mut Vec<Wrong>) -> Result<(String, String), String> {
    worn(p)?; if p.things.len() >= THINGS { return Err(format!("there are {THINGS} things already, the most there can be")); }
    // where it is to be on the wide page may be said with the other places
    let mut m = m.clone(); if let Some(Value::Object(here)) = m.get_mut("at").and_then(|a| a.as_object_mut()).and_then(|a| a.remove(&p.id)) && !m.contains_key("x") && !m.contains_key("y") { for (k, v) in here { m.insert(k, v); } } let along = m.remove("loose") == Some(json!(true)); let m = &m;
    let mut t = made(&Value::Object(m.clone()), home, right)?; if !t.on.is_empty() { part(p, &t.on)?; } 
    // the next number is theirs to give; any other name may have been something else once
    match number_of(&t.id) { Some(n) if n > p.count() && n <= p.count() + 1000 => p.named = n, _ => t.id = p.name_it() }
    // (put somewhere on the phone and nowhere else: on the wide page it goes along, until somebody puts it somewhere there)
    let said = (m.contains_key("x") || m.contains_key("y")) && !(along && t.on_phone(&p.id).is_some()); if !said && t.on_phone(&p.id).is_some() { t.loose = true; }
    if !said && let Some(q) = settle::mirrored(&p.id, &t) { (t.on, t.x, t.y, t.w, t.r) = (q.on, q.x, q.y, q.w, q.r); }
    else if !said && let Some((on, at)) = free(p, &t.on, t.w) { let asked = !t.on.is_empty(); t.on = on.into(); [t.x, t.y] = at; if let Some(q) = settle::new(p, &t, asked) { (t.on, t.x, t.y) = (q.on, round(q.x, 10.0), round(q.y, 10.0)); } }
    if t.kind == Kind::Link { link(p, &t.text, &t.url, right)?; if t.text.trim().is_empty() { t.text = p.links.iter().find(|l| l.url == t.url).map_or(String::new(), |l| l.title.clone()); } }
    // new things lie on whatever is there already
    if !m.contains_key("z") { t.z = p.layers().1; }
    let id = t.id.clone(); let said = format!("added {}{}", called(&t), if t.on.is_empty() { String::new() } else { format!(" on {}", t.on) }); p.things.push(t); Ok((said, id))
}
/// Where things are seen that nobody put there. To know it everything on the page has to be looked at, so it is asked for once in a go.
#[derive(Default)]
struct Seen(Vec<(String, bool, Vec<settle::Place>)>);
impl Seen {
    fn at(&mut self, p: &Page, id: &str, phone: bool) -> Option<settle::Place> {
        if !self.0.iter().any(|s| s.0 == p.id && s.1 == phone) && self.0.len() < 4 { self.0.push((p.id.clone(), phone, settle::on_page(p, phone))); }
        self.0.iter().find(|s| s.0 == p.id && s.1 == phone).and_then(|s| s.2.iter().find(|q| q.id == id)).cloned().or_else(|| settle::plain(p, id, phone))
    }
    /// Whoever takes something in hand that nobody has put there has it from where it is seen.
    fn take(&mut self, p: &mut Page, op: &Op) {
        let (id, phone, both) = match op {
            Op::Phone { what: Which::Thing(t), x, y, .. } => (t, true, x.is_some() && y.is_some()), Op::Move { what: Which::Thing(t), x, y, .. } => (t, false, x.is_some() && y.is_some()),
            Op::Change { thing, to } if PLACE.iter().any(|k| to.contains_key(*k)) => (thing, false, to.contains_key("x") && to.contains_key("y")), _ => return };
        let Some(n) = p.things.iter().position(|t| t.id == *id).filter(|n| if phone { p.things[*n].on_phone(&p.id).is_none() } else { p.things[*n].loose }) else { return };
        let at = if both { settle::plain(p, id, phone) } else { self.at(p, id, phone) }; let year = p.id.clone(); let t = &mut p.things[n]; if !phone { t.loose = false; }
        if let Some(q) = at { let to = Put { on: q.on, x: round(q.x, 10.0), y: round(q.y, 10.0), w: round(q.w, 10.0), r: round(q.r, 10000.0), rest: Map::new() }; if phone { t.at.insert(put::small(&year), to); } else { (t.on, t.x, t.y, t.w, t.r) = (to.on, to.x, to.y, to.w, to.r); } }
    }
}
fn change(p: &mut Page, id: &str, to: &Map<String, Value>, home: bool, right: &mut Vec<Wrong>) -> Result<(), String> {
    let n = p.things.iter().position(|t| t.id == id).ok_or_else(|| lacks(p, id))?;

    let was = p.things[n].clone(); let Ok(Value::Object(mut m)) = to_value(&was) else { return Err("this thing cannot be changed".into()) };
    for (k, v) in to { if v.is_null() { m.remove(k); } else { m.insert(k.clone(), v.clone()); } } m.insert("id".into(), json!(id));
    // what it already had may be from this machine, or from a newer app: only what is changed now has to be right
    let mut r = Reader { home: home || was.photo.starts_with("my-") && !to.contains_key("photo"), later: true, ..Reader::default() }; let t = r.thing(&Value::Object(m.clone()), ""); 
    // (about all of it: the line begins with which field)
    let new = |w: &Wrong| { let k = w.at.trim_matches('.'); let k = if k.is_empty() { w.why.split(':').next().unwrap_or("") } else { k }; to.contains_key(k) || to.contains_key("kind") };
    if was.kind == Kind::Newer && let Some(k) = to.keys().find(|k| !["x", "y", "w", "r", "z", "on"].contains(&k.as_str())) { return Err(format!("{id} was made by a newer version of Warren, so its {} cannot be changed here", cut(k, 24))); }
    let ours: Vec<Wrong> = no(r.wrong, &mut vec![]).into_iter().filter(|w| !w.at.trim_matches('.').is_empty() && new(w)).collect(); if !ours.is_empty() { return Err(why_not(&ours)); } let Some(t) = t else { return Err("this thing cannot be changed".into()) };
    // and within the limits, which `later` leaves alone
    let mut r = Reader { home: true, ..Reader::default() }; r.thing(&Value::Object(m), ""); let ours: Vec<Wrong> = no(r.wrong.into_iter().filter(|w| new(w)).collect(), right); if !ours.is_empty() { return Err(why_not(&ours)); }
     if !t.on.is_empty() && t.on != was.on { part(p, &t.on)?; }
    if t.kind == Kind::Link { if t.url != was.url && !p.things.iter().enumerate().any(|(k, o)| k != n && o.url == was.url) { if let Some(l) = p.links.iter_mut().find(|l| l.url == was.url) { l.url = t.url.clone(); } } link(p, &t.text, &t.url, right)?; }
    p.things[n] = t; Ok(())
}

fn run(page: &Page, ops: impl Iterator<Item = Result<Op, String>>, home: bool) -> Edited {
    let mut e = Edited { doc: page.clone(), done: vec![], wrong: vec![] }; let mut size = Page { v: page.v.max(V), starter: false, ..page.clone() }.json().len(); let mut names: Vec<(String, String)> = vec![]; let mut on: Vec<(usize, Which, bool)> = vec![]; let mut seen = Seen::default();
    for (n, op) in ops.enumerate() {
        if n >= MANY { e.wrong.push(Refused::no(n, format!("the most in one go is {MANY}; send this one after"))); continue; }
        let mut new = e.doc.clone(); let mut called = None; let mut lies = None; let mut right = vec![]; let wears = matches!(op, Ok(Op::Wear { .. })); match op.and_then(|mut op| { called = op.calls_it(); if called.is_none() { for (old, new) in &names { op.rename(old, new); } } lies = op.lies(); seen.take(&mut new, &op); op.apply(&mut new, home, &mut right) }) {
            Err(why) => e.wrong.push(Refused::no(n, why)),
            Ok((did, thing)) => { new.v = new.v.max(V); new.starter = false; let now = new.json().len(); if now > BYTES && now > size { e.wrong.push(Refused::no(n, format!("the page would be over {} KB, so this was left out", BYTES / 1024))); continue; } size = now; if let (Some(old), Some(new)) = (called, &thing) { names.retain(|n| n.0 != old); names.push((old, new.clone())); } let away = if wears { year(&new.id).map_or(vec![], |y| away::parts(&new, y)) } else { vec![] }; e.doc = new; e.wrong.extend(right.into_iter().map(|w| Refused { op: n as i32, how: w.how, at: w.at, why: w.why })); if let Some((mut w, phone)) = lies { if let (Which::Thing(t), Some(id)) = (&mut w, &thing) { *t = id.clone(); } on.push((e.done.len(), w, phone)); } e.done.push(Did { op: n, did, thing, away, covers: vec![] }); }
        }
    }
    // (once, when everything is where it is going to be)
    for phone in [false, true] { if !on.iter().any(|o| o.2 == phone) { continue; } let Some(u) = settle::Under::new(&e.doc, phone) else { continue }; for (n, w, _) in on.iter().filter(|o| o.2 == phone) { e.done[*n].covers = match w { Which::Thing(t) => u.thing(t), Which::Part(q) => u.part(q) }; } }
    e
}
/// Does these one after another. What cannot be done is left out and told; the rest is done.
pub fn edit(page: &Page, ops: &[Op]) -> Edited { run(page, ops.iter().cloned().map(Ok), false) }
/// The same on somebody's own machine, where a photo may still be waiting to be sent.
pub fn edit_at_home(page: &Page, ops: &[Op]) -> Edited { run(page, ops.iter().cloned().map(Ok), true) }
/// The same as text, the answer too. When nothing was done the page comes back letter for letter: whatever the operations were,
/// nobody loses a page here.
pub fn edit_text(doc: &str, ops: &str) -> String {
    let e = edit_json(doc, ops); let same = e.done.is_empty() && parse(doc).is_ok_and(|v| !v.0.is_null());
    if same { format!("{{\"doc\":{doc},\"done\":[],\"wrong\":{}}}", serde_json::to_string(&e.wrong).unwrap_or_default()) } else { serde_json::to_string(&e).unwrap_or_default() }
}
/// A page as text (or nothing, for somebody who has none), and a list of operations.
pub fn edit_json(doc: &str, ops: &str) -> Edited {
    let read = if doc.trim().is_empty() { Ok((Value::Null, vec![])) } else { parse(doc) }; let page = match &read { Ok((v @ Value::Object(_), _)) => Page::read(v, true).0, _ => Page::default() };
    let no = |why: &str| Edited { doc: page.clone(), done: vec![], wrong: vec![Refused::no(0, why)] };
    if !matches!(read, Ok((Value::Object(_) | Value::Null, _))) { return no("this page cannot be read, so nothing was done to it"); } if ops.len() > BYTES * 4 { return no("too much in one go"); } let Ok((v, halves)) = parse(ops) else { return no("the operations are not JSON") };
    let list = match &v { Value::Array(l) => l.as_slice(), Value::Object(_) => std::slice::from_ref(&v), _ => return no("the operations have to be a list") }; if list.len() > LOT { return no("too much in one go"); } let mut e = run(&page, list.iter().map(Op::read), false);
    // half a letter: which operation it was in, or where on the page
    let mended = |op: i32, at: &str| Refused { op, how: How::Mended, at: at.into(), why: HALF.into() }; let single = !v.is_array();
    let mut told: Vec<Refused> = if e.done.is_empty() { vec![] } else { read.into_iter().flat_map(|r| r.1).map(|at| mended(-1, &at)).collect() }; told.extend(halves.iter().map(|at| match at.split_once('.') { _ if single => mended(0, at), Some((n, at)) => mended(n.parse().unwrap_or(0), at), None => mended(at.parse().unwrap_or(0), "") })); e.wrong.splice(0..0, told); e.wrong.sort_by_key(|w| w.op); e
}
