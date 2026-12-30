//! What stands in for Windows on the machine this is written on (a Mac), so that the rest of the shell can be run and driven here.
//! Every function has its twin in `win.rs`.
use crate::{Back, pics::Pic, place::Place, shell::Row};
use objc2::{class, msg_send, runtime::AnyObject};
use objc2_core_foundation::{CFAttributedString, CFDictionary, CFString, CFType, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGBitmapContextCreate, CGColorSpace, CGContext, CGImageAlphaInfo, kCGColorSpaceSRGB};
use objc2_core_text::{CTFont, CTLine, kCTFontAttributeName};
use objc2_foundation::{NSNotFound, NSRange, NSString};
use std::{path::{Path, PathBuf}, process::{Command, Stdio}};
use warren_core::app::caption::Knob;
use winit::{event_loop::{EventLoopBuilder, EventLoopProxy}, platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS, WindowAttributesExtMacOS}, raw_window_handle::{HasWindowHandle, RawWindowHandle}, window::{Window, WindowAttributes, WindowLevel}};

pub const SAFE: bool = false;
/// Beside the real Mac app's home, never in it.
pub fn home() -> PathBuf { std::env::home_dir().unwrap_or_default().join("Library/Application Support/Warren for Windows") }
pub fn things() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../build/Warren.app/Contents/Resources") }
pub fn reads_thai() -> bool { let said = |k: &str| Command::new("defaults").args(["read", "-g", k]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default(); let l = said("AppleLanguages"); l.split('"').nth(1).is_some_and(|l| l.starts_with("th")) || (l.contains("\"th") && said("AppleLocale").contains("_TH")) }
#[allow(clippy::cast_possible_truncation)]
pub fn zone() -> String { String::new() }
pub fn minutes_ahead() -> i32 { unsafe { let t = libc::time(std::ptr::null_mut()); let mut l: libc::tm = std::mem::zeroed(); libc::localtime_r(&t, &mut l); (l.tm_gmtoff / 60) as i32 } }
/// Nobody can see the window (winit says so itself here).
pub fn unseen(_: &Window) -> bool { false }
pub fn touch_keys(_: &Window, _: bool) {}
pub fn scripted() -> bool { false }
pub fn proxy(_: &str) -> Option<String> { None }
pub fn hush() {}
/// A window that is being tested, or only looked at with WARREN_QUIET=1, stays under the others and takes the keys from nobody.
fn quiet() -> bool { std::env::var_os("WARREN_DRIVE").is_some() || std::env::var_os("WARREN_QUIET").is_some() }
pub fn before(b: &mut EventLoopBuilder<Back>) { if quiet() { b.with_activation_policy(ActivationPolicy::Accessory).with_activate_ignoring_other_apps(false); } }
pub fn attributes(a: WindowAttributes, _: bool) -> WindowAttributes { let a = a.with_titlebar_transparent(true).with_title_hidden(true).with_titlebar_buttons_hidden(true).with_fullsize_content_view(true); if quiet() { a.with_active(false).with_window_level(WindowLevel::AlwaysOnBottom) } else { a } }
pub fn dress(_: &Window, _: &EventLoopProxy<Back>, _: bool) {}
pub fn knobs() -> Option<(Option<Knob>, bool)> { None }
pub fn ways() -> Vec<(wgpu::Backends, bool)> { vec![(wgpu::Backends::METAL, false)] }
pub fn blink() -> f32 { 0.53 }
pub fn accent() -> [f32; 3] { [0.0, 0.47, 0.84] }
pub fn wheel_step() -> f32 { 100.0 }
pub fn say_so(t: &str) { eprintln!("{t}"); }
pub fn downloads() -> PathBuf { std::env::home_dir().unwrap_or_default().join("Downloads") }
pub fn open(u: &str) { let _ = Command::new("open").arg(u).stdin(Stdio::null()).spawn(); }
pub fn register() {}
pub fn let_others_come_forward() {}
pub fn come_forward(w: &Window) { if !quiet() { w.focus_window(); } }
pub fn toast(who: &str, text: &str, path: &str) { println!("toast {who}: {text} ({path})"); }
pub fn badge(_: &Window, n: u32) { println!("badge {n}"); }
pub fn share(_: &Window, _: &str, _: &str) -> bool { false }
pub fn menu(_: &Window, all: &[Row], _: bool) -> Option<usize> { for r in all { println!("{}{}{}", if r.tick { "* " } else { "  " }, r.t, if r.on { "" } else { " (grey)" }); } None }
/// There is no place by the clock here: only a test goes on without its window.
pub fn clock(_: &Window, n: Option<u32>) -> bool { let on = std::env::var_os("WARREN_DRIVE").is_some(); if on { println!("by the clock: {n:?}"); } on }
pub fn ground(w: &Window, c: Option<[f32; 3]>) { if let Some(c) = c { hand(w, "", |v, _, _| unsafe { let [r, g, b] = c.map(f64::from); let c: *mut AnyObject = msg_send![class!(NSColor), colorWithSRGBRed: r, green: g, blue: b, alpha: 1.0f64]; let w: *mut AnyObject = msg_send![v, window]; let _: () = msg_send![w, setBackgroundColor: c]; }); } }
pub fn still() -> bool { false }
pub fn unheard() {}
pub fn pointer(w: &Window) -> Option<[f32; 2]> { let mut at = None; hand(w, "", |v, _, _| unsafe { let w: *mut AnyObject = msg_send![v, window]; let p: CGPoint = msg_send![w, mouseLocationOutsideOfEventStream]; let r: CGRect = msg_send![v, bounds]; at = Some([p.x as f32, (r.size.height - p.y) as f32]); }); at }
pub fn system() -> String { "a Mac".into() }
pub fn safe_look(_: &str) -> Option<String> { None }
pub fn safe_keep(_: &str, _: &str) {}
pub fn decode(_: &[u8]) -> Option<image::RgbaImage> { None }
pub fn place(w: &Window) -> Option<Place> { let (p, s, k) = (w.outer_position().ok()?, w.inner_size(), w.scale_factor()); Some(Place { at: [p.x, p.y, p.x + s.width as i32, p.y + s.height as i32], full: false, per: (k * 96.0).round() as u32 }) }
pub fn put(w: &Window, p: Place) { let p = p.on((w.scale_factor() * 96.0).round() as u32); let [l, t, r, b] = p.at; let _ = w.request_inner_size(winit::dpi::PhysicalSize::new((r - l) as u32, (b - t) as u32)); w.set_outer_position(winit::dpi::PhysicalPosition::new(l, t)); }
/// Hands words to the window the way a Mac's own input methods do, so that they come back by the same road as somebody's Japanese.
fn hand(w: &Window, t: &str, f: impl FnOnce(&AnyObject, &NSString, NSRange)) -> bool { let Ok(RawWindowHandle::AppKit(h)) = w.window_handle().map(|h| h.as_raw()) else { return false }; f(unsafe { h.ns_view.cast::<AnyObject>().as_ref() }, &NSString::from_str(t), NSRange::new(NSNotFound as usize, 0)); true }
pub fn compose(w: &Window, t: &str) -> bool { hand(w, t, |v, t, none| unsafe { let _: () = msg_send![v, setMarkedText: t, selectedRange: NSRange::new(t.length(), 0), replacementRange: none]; }) }
pub fn commit(w: &Window, t: &str) -> bool { hand(w, t, |v, t, none| unsafe { let _: () = msg_send![v, insertText: t, replacementRange: none]; }) }

/// A key of a Mac's keyboard, pressed and let go: its number, what is held with it, what it writes.
pub fn press(w: &Window, code: u16, held: usize, t: &str) -> bool {
    hand(w, t, |v, t, _| unsafe { for kind in [10usize, 11] {
        let e: *mut AnyObject = msg_send![class!(NSEvent), keyEventWithType: kind, location: CGPoint::new(0.0, 0.0), modifierFlags: held, timestamp: 0.0f64, windowNumber: 0isize, context: std::ptr::null_mut::<AnyObject>(), characters: t, charactersIgnoringModifiers: t, isARepeat: false, keyCode: code];
        if kind == 10 { let _: () = msg_send![v, keyDown: e]; } else { let _: () = msg_send![v, keyUp: e]; }
    } })
}

/// What a screen reader hears of the window, asked the way VoiceOver asks; `what`: press the first thing whose words begin with it.
pub fn hear(w: &Window, what: &str) {
    unsafe fn walk(o: *mut AnyObject, deep: usize, what: &str, done: &mut bool) { unsafe {
        let text = |o: *mut AnyObject| if o.is_null() { String::new() } else { let t: *mut NSString = msg_send![o, description]; t.as_ref().map_or(String::new(), NSString::to_string) };
        let (role, name, value, r): (*mut AnyObject, *mut AnyObject, *mut AnyObject, CGRect) = (msg_send![o, accessibilityRole], msg_send![o, accessibilityLabel], msg_send![o, accessibilityValue], msg_send![o, accessibilityFrame]); let title: *mut AnyObject = msg_send![o, accessibilityTitle]; let (name, value) = (text(name) + &text(title), text(value));
        if what.is_empty() { println!("{}{} [{}] ({}) {:.0}x{:.0}", "  ".repeat(deep), text(role), name, value, r.size.width, r.size.height); } else if !*done && name.starts_with(what) { *done = true; let ok: bool = msg_send![o, accessibilityPerformPress]; println!("pressed [{name}]: {ok}"); return; }
        let kids: *mut AnyObject = msg_send![o, accessibilityChildren]; if kids.is_null() { return; } let n: usize = msg_send![kids, count]; for i in 0..n { let k: *mut AnyObject = msg_send![kids, objectAtIndex: i]; walk(k, deep + 1, what, done); }
    } }
    hand(w, "", |v, _, _| unsafe { walk(std::ptr::from_ref(v).cast_mut(), 0, what, &mut false) });
}

/// Films are Windows' to play (Media Foundation); here a world stays the picture it begins with.
pub struct Film;
impl Film { pub fn open(_: &Path, _: &EventLoopProxy<Back>, _: f32) -> Option<Film> { None } pub fn at(&self) -> f32 { 0.0 } pub fn run(&mut self, _: bool) {} pub fn take(&mut self, _: impl FnOnce(u32, u32, u32, &[u8])) {} }

/// An emoji as this machine draws it, the same way as the Mac app's (`emoji` in apple/shell/Engine.swift).
pub fn emoji(e: &str, n: u32) -> Option<Pic> {
    #[allow(non_snake_case)] let N = n as usize; let mut px = vec![0u8; N * N * 4];
    unsafe {
        let font = CTFont::with_name(&CFString::from_static_str("AppleColorEmoji"), N as f64 * 0.79, std::ptr::null()); let look = CFDictionary::<CFString, CFType>::from_slices(&[kCTFontAttributeName], &[font.as_ref()]);
        let words = CFAttributedString::new(None, Some(&CFString::from_str(e)), Some(look.as_opaque()))?; let line = CTLine::with_attributed_string(&words); let space = CGColorSpace::with_name(Some(kCGColorSpaceSRGB))?;
        let c = CGBitmapContextCreate(px.as_mut_ptr().cast(), N, N, 8, N * 4, Some(&space), CGImageAlphaInfo::PremultipliedLast.0)?; let c = Some(&*c);
        let r: CGRect = line.image_bounds(c); let CGSize { width, height } = r.size; let k = ((N - 2) as f64 / width.max(height).max(1.0)).min(1.0); let mid = CGPoint::new(r.origin.x + width / 2.0, r.origin.y + height / 2.0);
        CGContext::translate_ctm(c, N as f64 / 2.0, N as f64 / 2.0); CGContext::scale_ctm(c, k, k); CGContext::set_text_position(c, -mid.x, -mid.y); line.draw(c?);
    }
    Some(Pic { w: n, h: n, px })
}
