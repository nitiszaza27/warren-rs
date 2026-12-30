//! Where the window was when it was closed, for the next time it is opened.

/// `at`: left, top, right and bottom as the system counts them, in pixels. `per`: how many of those went to an inch on the screen it was on
/// (0: nobody wrote it down). `full`: it filled the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place { pub at: [i32; 4], pub full: bool, pub per: u32 }
impl Place {
    pub fn read(t: &str) -> Option<Place> {
        let n: Vec<i32> = t.split_whitespace().map_while(|n| n.parse().ok()).collect(); let [l, t, r, b, full, ref more @ ..] = n[..] else { return None }; let p = Place { at: [l, t, r, b], full: full == 1, per: more.first().map_or(0, |p| (*p).max(0) as u32) };
        // nonsense from a file somebody else wrote does not become a window nobody finds
        ((200..20_000).contains(&(i64::from(r) - i64::from(l))) && (200..20_000).contains(&(i64::from(b) - i64::from(t)))).then_some(p)
    }
    pub fn write(&self) -> String { let [l, t, r, b] = self.at; format!("{l} {t} {r} {b} {} {}", u32::from(self.full), self.per) }
    /// The same window on a screen that has `per` pixels to an inch now: as large to the eye as it was, from the same corner.
    pub fn on(self, per: u32) -> Place { if self.per == 0 || per == 0 || per == self.per { return self; } let [l, t, r, b] = self.at; let k = |v: i32| (f64::from(v) * f64::from(per) / f64::from(self.per)).round() as i32; Place { at: [l, t, l + k(r - l), t + k(b - t)], per, ..self } }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn a_window_comes_back_as_large_as_it_was() {
        let p = Place { at: [1920, 40, 3720, 1240], full: false, per: 144 }; assert_eq!(Place::read(&p.write()), Some(p)); assert_eq!(p.on(144), p, "however often"); let mut q = p; for _ in 0..5 { q = Place::read(&q.write()).unwrap().on(144); } assert_eq!(q, p);
        assert_eq!(p.on(96).at, [1920, 40, 3120, 840], "its screen is set to 100 % now"); assert_eq!(p.on(96).on(144), p); assert_eq!(Place::read("10 20 1290 820 1"), Some(Place { at: [10, 20, 1290, 820], full: true, per: 0 }), "as it was written before"); assert_eq!(Place::read("10 20 1290 820 1").unwrap().on(192).at, [10, 20, 1290, 820]);
        for no in ["", "1 2 3", "0 0 100 100 0 96", "0 0 -5 900 0 96", "a b c d e", "0 0 99999999 900 0 96", "-2147483648 0 2147483647 900 0"] { assert_eq!(Place::read(no), None, "{no}"); }
    }
}
