//! For testing the real window, the same words as the Mac's (`Drive` in apple/mac/main.swift): WARREN_DRIVE="wait 2;click 640 400;type
//! hello;return;drag 1 2 3 4;key left;wheel 400 400 -300;hover 20 20;shot /tmp/a.png;quit". Besides: "ime にほ" composes and "ime" alone
//! gives up, "double x y", "right x y", "keys ctrl+a", "paste words", "go warren://…", "size 900x700", "stats", "frame" says what the window has,
//! "close" and "clock open|menu|<line>" the icon by the clock, "finger x y u v" one that takes the window by its edge, "drop x y <photo>" lets a file go there,
//! "clip <words, or a photo's path>" is what the test's own clipboard holds.
use std::{collections::VecDeque, time::{Duration, Instant}};

pub enum Step { Down(f32, f32, u32), Move(f32, f32), Up, Do(String, String) }
pub struct Drive { steps: VecDeque<(f32, Step)>, at: Instant }
impl Drive {
    pub fn new(s: &str) -> Drive {
        let mut v = VecDeque::new();
        for step in s.split(';').map(str::trim_start).filter(|s| !s.is_empty()) {
            let (a, rest) = step.split_once(' ').unwrap_or((step, "")); let n: Vec<f32> = rest.split(' ').filter_map(|n| n.parse().ok()).collect(); let mut put = |after: f32, s| v.push_back((after, s));
            match (a, n.as_slice()) {
                ("wait", n) => put(n.first().copied().unwrap_or(1.0), Step::Do("wait".into(), String::new())),
                ("click" | "double", [x, y]) => { for k in 1..=if a == "click" { 1 } else { 2 } { put(0.0, Step::Move(*x, *y)); put(0.0, Step::Down(*x, *y, k)); put(0.06, Step::Up); } put(0.12, Step::Do("wait".into(), String::new())); }
                ("drag", [x, y, u, w]) => { put(0.0, Step::Down(*x, *y, 1)); for i in 1..=20 { let f = i as f32 / 20.0; put(0.016, Step::Move(x + (u - x) * f, y + (w - y) * f)); } put(0.0, Step::Up); put(0.12, Step::Do("wait".into(), String::new())); }
                _ => { put(0.0, Step::Do(a.into(), rest.into())); put(0.12, Step::Do("wait".into(), String::new())); }
            }
        }
        Drive { steps: v, at: Instant::now() }
    }
    /// When the next step is due.
    pub fn due(&self) -> Option<Instant> { self.steps.front().map(|s| self.at + Duration::from_secs_f32(s.0)) }
    pub fn next(&mut self, now: Instant) -> Option<Step> { if self.due()? > now { return None; } self.at = now; self.steps.pop_front().map(|s| s.1) }
}
