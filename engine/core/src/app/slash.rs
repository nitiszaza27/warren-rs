//! What begins with "/": what somebody does instead of says, and the three faces nobody can type (shared/slash.ts has the same words). Anything else that
//! begins so is a message like any other, and nothing is ever swallowed.
use super::*;

/// What is typed, and what comes of it. The faces are written the way the marks in a message need them: a backslash before what would be read as one.
pub(super) const SLASH: [(&str, &str); 4] = [("me", ""), ("shrug", "¯\\\\\\_(ツ)\\_/¯"), ("tableflip", "(╯°□°)╯︵ ┻━┻"), ("unflip", "┬─┬ ノ( ゜-゜ノ)")];
pub(super) const ME: &str = "/me ";

/// What somebody did, if that is what the message says.
pub(super) fn deed(t: &str) -> Option<&str> { t.strip_prefix(ME).map(str::trim).filter(|d| !d.is_empty() && !d.contains('\n')) }
/// The words with the face behind them, when that was asked for.
pub(super) fn faced(t: &str) -> Option<String> { let r = t.strip_prefix('/')?; let (word, rest) = r.split_once([' ', '\t', '\n']).unwrap_or((r, "")); let f = SLASH.iter().find(|s| s.0 == word && !s.1.is_empty())?.1; let rest = rest.trim(); Some(if rest.is_empty() { f.into() } else { format!("{rest} {f}") }) }

impl App {
    /// As it goes out: a deed stays "/me …" for whoever else reads it, in the letters one writes in.
    pub(super) fn as_sent(&self, to: To, t: &str) -> String { if matches!(to, To::Under(_)) { return self.in_hand(to, t); } match (deed(t), faced(t)) { (Some(d), _) => format!("{ME}{}", self.in_hand(to, d)), (_, Some(f)) => f, _ => self.in_hand(to, t) } }
    /// The same as it is read: who does it, and what.
    pub(super) fn done_by(&self, to: To, m: &Msg) -> Option<String> { let d = deed(&m.text)?; let who = if m.me { self.name(0) } else if let To::One(i) = to { self.name(i) } else { self.house.find(&m.by).map_or(String::new(), |i| self.name(i)) }; Some(format!("{who} {d}")) }
    /// Which of them are offered for what stands in the field, while nothing else does.
    pub(super) fn slashes(&self, id: &str) -> Vec<usize> {
        if !matches!(self.whom(id), Some(To::One(_) | To::Many(_))) || self.mends.is_some() { return vec![]; } let t = self.text(id); let Some(q) = t.strip_prefix('/') else { return vec![] }; if q.contains(char::is_whitespace) || SLASH.iter().any(|s| s.0 == q && !s.1.is_empty()) { return vec![]; }
        (0..SLASH.len()).filter(|k| SLASH[*k].0.starts_with(&q.to_lowercase())).collect()
    }
    /// One of them is taken. A face goes out by itself with whatever is written after it, so one goes on writing either way.
    pub(super) fn slash_in(&mut self, k: usize) { let id = self.field_now(); let (Some(to), Some(s)) = (self.whom(id), SLASH.get(k)) else { return }; self.drafts.insert(to, format!("/{} ", s.0)); self.scribbled = Some(self.time); self.live = id; self.asks.push(Ask::Focus); }
    pub(super) fn slash_says(&self, k: usize) -> String { if SLASH[k].1.is_empty() { format!("{} {}", self.name(0), self.tr("โบกมือ")) } else { crate::words::plain(SLASH[k].1) } }
}
