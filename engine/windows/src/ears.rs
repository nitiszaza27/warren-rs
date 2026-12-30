//! The window for whoever listens to it instead of looking: Narrator, and every other screen reader, through AccessKit. What is on it comes
//! from the engine in words (`App::spoken`), which costs about as much as painting it: nothing is made until somebody asks, and then only
//! when something changed.
use crate::Back;
use accesskit::{Action, ActionData, ActionRequest, Affine, Live, Node, NodeId, Rect, Role, TextPosition, TextSelection, TreeId, TreeInfo, TreeUpdate};
use accesskit_winit::{Adapter, WindowEvent as Asked};
use std::{collections::HashSet, time::{Duration, Instant}};
use warren_core::app::{App, Said};
use winit::{event::WindowEvent, event_loop::{ActiveEventLoop, EventLoopProxy}, window::Window};

const ROOT: NodeId = NodeId(0);
/// Something that moves is told about this often at most.
const PACE: Duration = Duration::from_millis(300);

/// What somebody wants who cannot use the mouse for it: places in the window's points.
pub enum Wish { Press([f32; 2]), Write([f32; 2], String), Roll([f32; 2], f32) }
/// `due`: something was painted since it was last told.
pub struct Ears { to: Adapter, on: bool, due: bool, told: Instant, all: Vec<Said>, px: f64, /// the last thing somebody wrote: it is read out when it comes, and not when a whole chat opens
    news: String }

/// The same thing keeps its number for as long as it is there.
fn number(id: &str) -> NodeId { NodeId(id.bytes().fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)).max(1)) }
fn mid(a: [f32; 4]) -> [f32; 2] { [a[0] + a[2] / 2.0, a[1] + a[3] / 2.0] }
fn rect(a: [f32; 4]) -> Rect { let [x, y, w, h] = a.map(f64::from); Rect::new(x, y, x + w, y + h) }

impl Ears {
    pub fn new(lp: &ActiveEventLoop, w: &Window, back: &EventLoopProxy<Back>) -> Ears { Ears { to: Adapter::with_event_loop_proxy(lp, w, back.clone()), on: false, due: false, told: Instant::now(), all: vec![], px: 1.0, news: String::new() } }
    pub fn see(&mut self, w: &Window, e: &WindowEvent) { self.to.process_event(w, e); }
    pub fn asked(&mut self, e: Asked) -> Option<Wish> {
        match e {
            Asked::InitialTreeRequested => { (self.on, self.due, self.told) = (true, true, Instant::now() - PACE); self.all.clear(); None }
            Asked::AccessibilityDeactivated => { self.on = false; self.all.clear(); None }
            Asked::ActionRequested(ActionRequest { action, target_node, data, .. }) => {
                if let (Action::ScrollUp | Action::ScrollDown, true) = (action, target_node == ROOT) { let far = self.all.iter().map(|s| s.at[1] + s.at[3]).fold(0.0, f32::max); return Some(Wish::Roll([self.all.first().map_or(200.0, |s| s.at[0] + 200.0), far / 2.0], if action == Action::ScrollUp { far * 0.7 } else { -far * 0.7 })); }
                let s = self.all.iter().find(|s| number(&s.id) == target_node)?; let at = mid(s.at);
                match (action, data) { (Action::Click | Action::Focus, _) => Some(Wish::Press(at)), (Action::SetValue, Some(ActionData::Value(t))) if s.kind == "field" => Some(Wish::Write(at, t.into())), _ => None }
            }
        }
    }
    /// After a picture was painted: says what is on the window now, if somebody listens and it is not what was there before.
    pub fn tell(&mut self, app: &mut App, painted: bool, px: f64) {
        self.due |= painted; if !self.on || !self.due || self.told.elapsed() < PACE { return; } (self.due, self.told) = (false, Instant::now());
        let all = app.spoken(); let typing = app.words_read(); let last = all.iter().rev().find(|s| s.kind == "message").map(|s| s.id.clone()).unwrap_or_default();
        // one more, under those that were there already
        if self.all.iter().any(|s| s.kind == "message") && !self.all.iter().any(|s| s.id == last) && all.iter().rev().filter(|s| s.kind == "message").nth(1).is_some_and(|b| self.all.iter().any(|s| s.id == b.id)) { self.news.clone_from(&last); }
        self.px = px; self.all = all; let t = tree(&self.all, &self.news, app.field().map(|f| (format!("field-{}", f.id), f.text, f.secret, f.lines)), typing.as_ref(), px); self.to.update_if_active(|| t);
    }
}
type Typing = (Vec<warren_core::app::Row>, [(usize, usize); 2]);
fn tree(all: &[Said], news: &str, field: Option<(String, String, bool, bool)>, typing: Option<&Typing>, px: f64) -> TreeUpdate {
    let mut root = Node::new(Role::Window); root.set_label("Warren"); root.set_transform(Affine::scale(px)); root.add_action(Action::ScrollUp); root.add_action(Action::ScrollDown); let (mut nodes, mut kids, mut focus) = (vec![], vec![], ROOT); let mut seen = HashSet::new();
    for s in all {
        let id = number(&s.id); if !seen.insert(id) { continue; } kids.push(id); let mut n = Node::new(match s.kind { "button" => Role::Button, "tab" => Role::Tab, "message" => Role::ListItem, "field" => match &field { Some((i, _, true, _)) if *i == s.id => Role::PasswordInput, Some((i, _, _, true)) if *i == s.id => Role::MultilineTextInput, _ => Role::TextInput }, _ => Role::Label }); n.set_bounds(rect(s.at));
        match s.kind {
            "button" | "tab" => { n.set_label(s.words.as_str()); n.add_action(Action::Click); n.add_action(Action::Focus); if s.kind == "tab" { n.set_selected(s.on); } }
            "message" => { n.set_label(s.words.as_str()); if s.id == news { n.set_live(Live::Polite); } }
            "field" => {
                // (of a field nobody writes in only its name is known, with what stands in it)
                let (_, t, secret, _) = field.clone().filter(|f| f.0 == s.id).unwrap_or_default(); for a in [Action::Click, Action::Focus, Action::SetValue] { n.add_action(a); } let name = s.words.strip_suffix(t.as_str()).unwrap_or(&s.words).trim_end_matches([' ', ',', ':']); if !name.is_empty() { n.set_label(name); } if !t.is_empty() { n.set_value(if secret { "\u{2022}".repeat(t.chars().count()) } else { t }); }
                if let Some((rows, ends)) = typing.filter(|_| s.on) {
                    focus = id; let of = |k: usize| number(&format!("{}/{k}", s.id)); n.set_children((0..rows.len()).map(of).collect::<Vec<_>>());
                    for (k, r) in rows.iter().enumerate() { let mut w = Node::new(Role::TextRun); w.set_bounds(rect(r.at)); w.set_value(r.text.as_str()); w.set_character_lengths(r.long.as_slice()); w.set_character_positions(r.x.as_slice()); w.set_character_widths(r.wide.as_slice()); w.set_word_starts(r.words.as_slice()); nodes.push((of(k), w)); }
                    let [anchor, caret] = ends.map(|(k, i)| TextPosition { node: of(k), character_index: i }); n.set_text_selection(TextSelection { anchor, focus: caret });
                }
            }
            _ => n.set_value(s.words.as_str()),
        }
        nodes.push((id, n));
    }
    root.set_children(kids); nodes.push((ROOT, root)); let mut t = TreeInfo::new(ROOT); t.toolkit_name = Some("Warren".into()); TreeUpdate { nodes, tree: Some(t), tree_id: TreeId::ROOT, focus }
}
