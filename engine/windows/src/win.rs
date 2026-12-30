//! What only Windows has. Written on a Mac and checked by the compiler, function by function the twin of `here.rs`; kept small for that reason.
use crate::{Back, Clock, note, pics::Pic, place::Place, say, shell::Row};
use std::{ffi::c_void, path::{Path, PathBuf}, sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}}, thread::{JoinHandle, Thread}, time::{Duration, Instant}};
use warren_core::app::{bar::TOP, caption::{EACH, Knob}};
use windows::{
    ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager}, Data::Xml::Dom::XmlDocument, Foundation::{TypedEventHandler, Uri}, System::UserProfile::GlobalizationPreferences,
    UI::{Notifications::{ToastNotification, ToastNotificationManager}, ViewManagement::{InputPane, UISettings}},
    Win32::{
        Foundation::{COLORREF, GlobalFree, HGLOBAL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{Direct2D::{Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT}, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_RENDER_TARGET_PROPERTIES, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, D2D1CreateFactory, ID2D1Factory, ID2D1RenderTarget},
            DirectWrite::{DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory, IDWriteFactory},
            Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute}, Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, Gdi::{BITMAPINFO, BITMAPINFOHEADER, COLOR_HIGHLIGHT, CreateBitmap, CreateDIBSection, CreateSolidBrush, DIB_RGB_COLORS, DeleteObject, FillRect, GetDC, GetSysColor, HDC, MONITOR_DEFAULTTONEAREST, MonitorFromRect, ReleaseDC, ScreenToClient},
            Imaging::{CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, GUID_WICPixelFormat32bppRGBA, IWICImagingFactory, WICBitmapCacheOnDemand, WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand}},
        Media::MediaFoundation::{IMF2DBuffer, IMFAttributes, IMFMediaType, IMFSourceReader, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, MF_SOURCE_READER_ALL_STREAMS, MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, MF_SOURCE_READER_FIRST_VIDEO_STREAM, MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED, MF_SOURCE_READERF_ENDOFSTREAM, MF_VERSION, MFMediaType_Video, MFSTARTUP_LITE, MFVideoFormat_RGB32},
        Networking::WinHttp::{WINHTTP_ACCESS_TYPE_NO_PROXY, WINHTTP_AUTOPROXY_CONFIG_URL, WINHTTP_AUTOPROXY_OPTIONS, WINHTTP_CURRENT_USER_IE_PROXY_CONFIG, WINHTTP_PROXY_INFO, WinHttpCloseHandle, WinHttpGetIEProxyConfigForCurrentUser, WinHttpGetProxyForUrl, WinHttpOpen},
        Security::Credentials::{CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW, CredWriteW},
        Storage::Packaging::Appx::GetCurrentPackageFullName,
        System::{Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode}, LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW}, Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, StructuredStorage::PROPVARIANT}, Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW}, Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION}, WinRT::IInputPaneInterop},
        UI::{Controls::WM_MOUSELEAVE, HiDpi::{GetDpiForMonitor, GetDpiForWindow, GetSystemMetricsForDpi, MDT_EFFECTIVE_DPI}, Input::KeyboardAndMouse::{TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent}, Shell::{ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETAUTOHIDEBAR, APPBARDATA, IDataTransferManagerInterop, ITaskbarList3, NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, FOLDERID_Downloads, KF_FLAG_DEFAULT, SHAppBarMessage, SHGetKnownFolderPath, SetCurrentProcessExplicitAppUserModelID, ShellExecuteW, Shell_NotifyIconW, TaskbarList},
            WindowsAndMessaging::*},
    },
    core::{BOOL, HRESULT, HSTRING, Interface, PCWSTR, PWSTR, Result, factory, s, w},
};
use windows_numerics::{Matrix3x2, Vector2};
use winit::{event_loop::{EventLoopBuilder, EventLoopProxy}, platform::windows::{IconExtWindows, WindowAttributesExtWindows}, raw_window_handle::{HasWindowHandle, RawWindowHandle}, window::{Icon, Window, WindowAttributes}};

pub const SAFE: bool = true;
/// What Windows knows this app by: its notifications, its place on the taskbar.
const NAME: PCWSTR = w!("WatSocial.Warren");

fn hwnd(w: &Window) -> HWND { match w.window_handle().map(|h| h.as_raw()) { Ok(RawWindowHandle::Win32(h)) => HWND(h.hwnd.get() as *mut c_void), _ => HWND::default() } }
/// Pictures, letters and films need this once on every thread that touches them.
fn com() { thread_local! { static ON: () = unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }; } ON.with(|()| {}); }
fn tried<T>(what: &str, r: Result<T>) -> Option<T> { match r { Ok(v) => Some(v), Err(e) => { note(&format!("{what}: {e}")); None } } }

pub fn home() -> PathBuf { std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("Warren") }
pub fn things() -> PathBuf { std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("things"))).unwrap_or_default() }
/// Windows is in Thai, or is set to Thailand and has Thai under its first language.
pub fn reads_thai() -> bool {
    let all: Vec<bool> = GlobalizationPreferences::Languages().map(|l| l.into_iter().map(|l| l.to_string_lossy().starts_with("th")).collect()).unwrap_or_default(); let here = || GlobalizationPreferences::HomeGeographicRegion().is_ok_and(|r| r.to_string_lossy() == "TH");
    all.first() == Some(&true) || (all.contains(&true) && here())
}
/// Where that is, by the name everybody has for it ("Asia/Bangkok"); empty: Windows does not say.
pub fn zone() -> String { windows::Globalization::Calendar::new().and_then(|c| c.GetTimeZone()).map(|t| t.to_string()).unwrap_or_default() }
pub fn minutes_ahead() -> i32 { let mut t = TIME_ZONE_INFORMATION::default(); let now = unsafe { GetTimeZoneInformation(&mut t) }; -(t.Bias + if now == 2 { t.DaylightBias } else { t.StandardBias }) }
/// (Installed as a package it has its name from there, and may not give itself another.)
pub fn before(_: &mut EventLoopBuilder<Back>) { if !packaged() { let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(NAME) }; } }
/// What reads pictures may fall without Windows telling anybody.
pub fn unheard() { unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) }; }
/// Which Windows this is, for the notes.
pub fn system() -> String { let (mut b, mut n) = ([0u16; 32], 64u32); let e = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), w!("CurrentBuildNumber"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr().cast()), Some(&mut n)) }; let t = if e.is_ok() { String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1).min(31)]) } else { "?".into() }; format!("Windows, build {t}{}", if packaged() { ", as a package" } else { "" }) }
pub fn attributes(a: WindowAttributes, _: bool) -> WindowAttributes { let i = Icon::from_resource(1, None).ok(); a.with_class_name("Warren").with_window_icon(i.clone()).with_taskbar_icon(i) }
/// D3D12 on a real card, Vulkan on one whose driver has no D3D12, and Windows' own painter on the processor (WARP) when there is no card.
pub fn ways() -> Vec<(wgpu::Backends, bool)> { let all = [(wgpu::Backends::DX12, false), (wgpu::Backends::VULKAN, false), (wgpu::Backends::DX12, true)]; match std::env::var("WARREN_GPU").as_deref() { Ok("dx12") => vec![all[0]], Ok("vulkan") => vec![all[1]], Ok("warp") => vec![all[2]], _ => all.to_vec() } }
pub fn blink() -> f32 { match unsafe { GetCaretBlinkTime() } { 0 | u32::MAX => 0.0, ms => ms as f32 / 1000.0 } }
pub fn accent() -> [f32; 3] { let c = COLORREF(unsafe { GetSysColor(COLOR_HIGHLIGHT) }).0; [c & 255, c >> 8 & 255, c >> 16 & 255].map(|v| v as f32 / 255.0) }
/// How far one notch of the wheel goes, as set in Windows: three lines, unless somebody wants it otherwise.
pub fn wheel_step() -> f32 { let mut n = 3u32; let _ = unsafe { SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, Some((&raw mut n).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) }; if n > 60 { 600.0 } else { n as f32 * 100.0 / 3.0 } }
pub fn say_so(t: &str) { unsafe { MessageBoxW(None, &HSTRING::from(t), w!("Warren"), MB_OK | MB_ICONERROR | MB_SETFOREGROUND) }; }
/// Where this person has their downloads, wherever they put that folder.
pub fn downloads() -> PathBuf {
    let there = unsafe { SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None) }.ok().and_then(|p| { let s = unsafe { p.to_string() }.ok(); unsafe { CoTaskMemFree(Some(p.0.cast())) }; s });
    there.map_or_else(|| std::env::home_dir().unwrap_or_default().join("Downloads"), PathBuf::from)
}
pub fn open(u: &str) { unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(u), None, None, SW_SHOWNORMAL) }; }
pub fn let_others_come_forward() { let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) }; }
pub fn come_forward(w: &Window) { let h = hwnd(w); unsafe { if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); } let _ = SetForegroundWindow(h); } }
/// Minimised, on another desktop, or behind other windows in every one of nine places: nobody can see it.
pub fn unseen(w: &Window) -> bool {
    let h = hwnd(w); let (mut c, mut r) = (0u32, RECT::default()); unsafe {
        if !IsWindowVisible(h).as_bool() { return false; } if IsIconic(h).as_bool() || (DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut c).cast(), 4).is_ok() && c != 0) { return true; }
        GetWindowRect(h, &mut r).is_ok() && (0..9).all(|i| { let o = WindowFromPoint(POINT { x: r.left + 12 + (r.right - r.left - 24) * (i % 3) / 2, y: r.top + 12 + (r.bottom - r.top - 24) * (i / 3) / 2 }); o != h && GetAncestor(o, GA_ROOT) != h })
    }
}

// ---- the frame: Windows' own, without its title bar. The engine draws the three buttons; the system is told which is where, so
// that the middle one opens its layouts, and everything else about a window stays the system's
static OVER: AtomicU32 = AtomicU32::new(0);
static HELD: AtomicU32 = AtomicU32::new(0);
/// What Windows says when the window's button is on the taskbar (again, after the taskbar itself fell over). Before that nothing can stand on it.
static BUTTON: OnceLock<u32> = OnceLock::new();
static THERE: AtomicBool = AtomicBool::new(false);
const BUTTONS: [u32; 3] = [HTCLOSE, HTMAXBUTTON, HTMINBUTTON];
pub fn knobs() -> Option<(Option<Knob>, bool)> { let o = OVER.load(Relaxed); Some((match o { HTCLOSE => Some(Knob::Shut), HTMAXBUTTON => Some(Knob::Full), HTMINBUTTON => Some(Knob::Low), _ => None }, o != 0 && HELD.load(Relaxed) == o)) }
/// winit's own way with the window, which everything goes to that is not answered here.
static FIRST: OnceLock<(isize, EventLoopProxy<Back>)> = OnceLock::new();
pub fn dress(w: &Window, back: &EventLoopProxy<Back>, bare: bool) {
    if bare || FIRST.get().is_some() { return; } let h = hwnd(w);
    unsafe { let _ = FIRST.set((GetWindowLongPtrW(h, GWLP_WNDPROC), back.clone())); SetWindowLongPtrW(h, GWLP_WNDPROC, frame as *const () as isize); let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); }
}
fn first(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT { let Some(f) = FIRST.get() else { return LRESULT(0) }; unsafe { let f = std::mem::transmute::<isize, WNDPROC>(f.0); CallWindowProcW(f, h, m, wp, lp) } }
/// Is the taskbar one that hides, on this side of the screen? Then a window that fills it leaves the taskbar an edge to come out of.
fn hides(side: u32) -> bool { let mut b = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, uEdge: side, ..Default::default() }; unsafe { SHAppBarMessage(ABM_GETAUTOHIDEBAR, &mut b) != 0 } }
unsafe extern "system" fn frame(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let on = |o: u32, d: Option<u32>| { let was = (OVER.swap(o, Relaxed), d.map_or(0, |d| HELD.swap(d, Relaxed))); if was != (o, d.unwrap_or(0)) && let Some(f) = FIRST.get() { let _ = f.1.send_event(Back::Wake); } };
    unsafe {
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32; let dpi = GetDpiForWindow(h).max(96); let thick = GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi); let full = IsZoomed(h).as_bool();
        match m {
            CLOCK => { let what = match (lp.0 as u32) & 0xffff { NIN_SELECT | NIN_KEY => Some(Clock::Open), WM_CONTEXTMENU => Some(Clock::Menu), _ => None }; if let (Some(c), Some(f)) = (what, FIRST.get()) { let _ = f.1.send_event(Back::Clock(c)); } return LRESULT(0); }
            // the button on the taskbar goes with the window, and comes anew with it
            WM_SHOWWINDOW if wp.0 == 0 => THERE.store(false, Relaxed),
            WM_ERASEBKGND if GROUND.load(Relaxed) != 0 => { fill(h, HDC(wp.0 as *mut c_void)); return LRESULT(1); }
            _ => {}
        }
        if m != 0 && m == *TASKBAR.get_or_init(|| RegisterWindowMessageW(w!("TaskbarCreated"))) { BY_CLOCK.store(false, Relaxed); if let Some(f) = FIRST.get() { let _ = f.1.send_event(Back::Clock(Clock::Again)); } }
        // a window without its frame (over the whole screen) has nothing of this
        if m != 0 && m == *BUTTON.get_or_init(|| RegisterWindowMessageW(w!("TaskbarButtonCreated"))) { THERE.store(true, Relaxed); if let Some(f) = FIRST.get() { let _ = f.1.send_event(Back::Button); } }
        if style & WS_CAPTION.0 == WS_CAPTION.0 { match m {
            // onto a screen with another density: winit counts a title bar that this window does not have, and it would grow by one each time
            WM_DPICHANGED if !full => { let r = *(lp.0 as *const RECT); let done = first(h, m, wp, lp); let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); return done; }
            WM_NCCALCSIZE if wp.0 != 0 => {
                let r = &raw mut (*(lp.0 as *mut NCCALCSIZE_PARAMS)).rgrc[0]; let top = (*r).top; let done = first(h, m, wp, lp); if done.0 != 0 { return done; }
                (*r).top = top; if full { (*r).top += thick; if hides(ABE_TOP) { (*r).top += 2; } else if hides(ABE_BOTTOM) { (*r).bottom -= 2; } else if hides(ABE_LEFT) { (*r).left += 2; } else if hides(ABE_RIGHT) { (*r).right -= 2; } }
                return LRESULT(0);
            }
            WM_NCHITTEST => {
                let done = first(h, m, wp, lp); if done.0 != HTCLIENT as isize { return done; }
                let (mut p, mut c) = (POINT { x: i32::from(lp.0 as i16), y: i32::from((lp.0 >> 16) as i16) }, RECT::default()); let _ = (ScreenToClient(h, &mut p), GetClientRect(h, &mut c)); let k = dpi as f32 / 96.0;
                let i = ((c.right - p.x) as f32 / (EACH * k)).floor(); let button = (p.x < c.right && (p.y as f32) < TOP * k && (0.0..3.0).contains(&i)).then(|| BUTTONS[i as usize]);
                // the upper edge of the window is inside it now
                if !full && p.y < if button.is_some() { thick / 2 } else { thick } { return LRESULT(HTTOP as isize); } return LRESULT(button.unwrap_or(HTCLIENT) as isize);
            }
            // Alt and the space bar: the window's own menu. winit keeps every key to itself
            WM_SYSCHAR if wp.0 == 0x20 => { let done = first(h, m, wp, lp); DefWindowProcW(h, m, wp, lp); return done; }
            WM_NCMOUSEMOVE => { let o = wp.0 as u32; let o = if BUTTONS.contains(&o) { o } else { 0 }; on(o, Some(if HELD.load(Relaxed) == o { o } else { 0 })); let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: h, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); }
            WM_NCMOUSELEAVE | WM_MOUSEMOVE | WM_MOUSELEAVE => if OVER.load(Relaxed) != 0 { on(0, Some(0)); },
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if BUTTONS.contains(&(wp.0 as u32)) => { on(wp.0 as u32, Some(wp.0 as u32)); return LRESULT(0); }
            WM_NCLBUTTONUP if BUTTONS.contains(&(wp.0 as u32)) => {
                let o = wp.0 as u32; let same = HELD.load(Relaxed) == o; on(0, Some(0)); if same { let c = match o { HTCLOSE => SC_CLOSE, HTMINBUTTON => SC_MINIMIZE, _ if full => SC_RESTORE, _ => SC_MAXIMIZE }; let _ = PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(c as usize), lp); } return LRESULT(0);
            }
            _ => {}
        } }
    }
    first(h, m, wp, lp)
}
/// Where the mouse is on the window, in its points: while a file is let go over it nothing else says so.
pub fn pointer(w: &Window) -> Option<[f32; 2]> { let mut p = POINT::default(); unsafe { GetCursorPos(&mut p) }.ok()?; unsafe { ScreenToClient(hwnd(w), &mut p) }.as_bool().then(|| { let k = w.scale_factor() as f32; [p.x as f32 / k, p.y as f32 / k] }) }
/// What the window is while nothing has been painted on it: a colour, and a bit that says there is one.
static GROUND: AtomicU32 = AtomicU32::new(0);
unsafe fn fill(h: HWND, to: HDC) { unsafe { let mut r = RECT::default(); let _ = GetClientRect(h, &mut r); let b = CreateSolidBrush(COLORREF(GROUND.load(Relaxed) & 0xff_ffff)); FillRect(to, &r, b); let _ = DeleteObject(b.into()); } }
/// Did whoever uses the machine switch its animations off?
pub fn still() -> bool { UISettings::new().and_then(|s| s.AnimationsEnabled()).is_ok_and(|on| !on) }
pub fn ground(w: &Window, c: Option<[f32; 3]>) { GROUND.store(c.map_or(0, |c| 1 << 31 | c.iter().rev().fold(0, |a, v| a << 8 | (v * 255.0).round() as u32)), Relaxed); if c.is_some() { let h = hwnd(w); unsafe { let d = GetDC(Some(h)); fill(h, d); ReleaseDC(Some(h), d); } } }

// ---- by the clock: where Warren is while its window is closed
const CLOCK: u32 = WM_APP + 7;
/// NIN_SELECT by the keyboard.
const NIN_KEY: u32 = NIN_SELECT | 1;
/// What Windows says when the taskbar has fallen over and stands again: every icon by the clock has to be put there anew.
static TASKBAR: OnceLock<u32> = OnceLock::new();
static BY_CLOCK: AtomicBool = AtomicBool::new(false);
/// The icon with how many are waiting on it; `None` takes it away. Is it there?
pub fn clock(w: &Window, n: Option<u32>) -> bool {
    // (a window that is compared with a Mac's does not hear of the icon)
    if FIRST.get().is_none() { return false; } let h = hwnd(w); let mut d = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, ..Default::default() }; let Some(n) = n else { if BY_CLOCK.swap(false, Relaxed) { let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &d) }; } return false };
    let tip = match n { 0 => "Warren".into(), n => format!("Warren: {n} {}", say("ข้อความใหม่", if n == 1 { "new message" } else { "new messages" })) }; for (to, c) in d.szTip.iter_mut().take(127).zip(tip.encode_utf16()) { *to = c; }
    (d.uCallbackMessage, d.uFlags) = (CLOCK, NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP); if let Some(i) = tried("the icon by the clock", face(h, n)) { d.hIcon = i; d.uFlags |= NIF_ICON; }
    unsafe {
        let there = if BY_CLOCK.load(Relaxed) && Shell_NotifyIconW(NIM_MODIFY, &d).as_bool() { true } else { let new = Shell_NotifyIconW(NIM_ADD, &d).as_bool(); if new { d.Anonymous.uVersion = NOTIFYICON_VERSION_4; let _ = Shell_NotifyIconW(NIM_SETVERSION, &d); } new };
        if !d.hIcon.is_invalid() { let _ = DestroyIcon(d.hIcon); } BY_CLOCK.store(there, Relaxed); there
    }
}
/// Warren's face as small as it is there, and in its corner how many.
fn face(h: HWND, n: u32) -> Result<HICON> {
    let px = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(h).max(96)) }.clamp(16, 64) as u32; let own = std::fs::read(things().join("warren.png")).ok().and_then(|d| crate::pics::read(&d, Some(px))).filter(|p| (p.w, p.h) == (px, px)).ok_or_else(windows::core::Error::empty)?; let mut own = own.px; for p in own.chunks_exact_mut(4) { p.swap(0, 2); }
    if n > 0 {
        let k = px as f32; let r = k * 0.34; let t = if n > 9 { "9+".to_string() } else { n.to_string() }; let dot = canvas((r * 2.0).ceil() as u32, |c, letters| unsafe { red(c, r)?; let white = c.CreateSolidColorBrush(&D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, None)?; centred(c, letters, &t, w!("Segoe UI"), 700, r * 1.5, r * 1.6, &white) })?;
        let s = (r * 2.0).ceil() as usize; let (px, at) = (px as usize, px as usize - s); for y in 0..s { for x in 0..s { let (f, t) = ((y * s + x) * 4, ((y + at) * px + x + at) * 4); let a = 255 - u32::from(dot[f + 3]); for i in 0..4 { own[t + i] = (u32::from(dot[f + i]) + u32::from(own[t + i]) * a / 255).min(255) as u8; } } }
    }
    unsafe { icon(&own, px as i32) }
}
unsafe fn red(c: &ID2D1RenderTarget, r: f32) -> Result<()> { unsafe { let b = c.CreateSolidColorBrush(&D2D1_COLOR_F { r: 0.898, g: 0.098, b: 0.247, a: 1.0 }, None)?; c.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: r, Y: r }, radiusX: r, radiusY: r }, &b); Ok(()) } }
/// Where the window is when it is neither minimised nor filling the screen, and whether it fills it.
pub fn place(w: &Window) -> Option<Place> { let h = hwnd(w); let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; unsafe { GetWindowPlacement(h, &mut p) }.ok()?; let r = p.rcNormalPosition; Some(Place { at: [r.left, r.top, r.right, r.bottom], full: p.showCmd == SW_SHOWMAXIMIZED.0 as u32 || p.flags.contains(WPF_RESTORETOMAXIMIZED), per: unsafe { GetDpiForWindow(h) } }) }
/// Puts it back there. (Windows itself brings a window back onto a screen when the one it was on is gone.) Twice: a window that comes onto a
/// screen with another density is made larger or smaller on the way, by Windows and by winit; the second time it is there already.
pub fn put(w: &Window, p: Place) {
    let h = hwnd(w); let r = |p: Place| RECT { left: p.at[0], top: p.at[1], right: p.at[2], bottom: p.at[3] }; let (mut per, mut y) = (0u32, 0u32); let _ = unsafe { GetDpiForMonitor(MonitorFromRect(&r(p), MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut per, &mut y) }; let r = r(p.on(per));
    let show = if unsafe { IsWindowVisible(h) }.as_bool() { SW_SHOWNA } else { SW_HIDE }; for _ in 0..2 { let _ = unsafe { SetWindowPlacement(h, &WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, showCmd: show.0 as u32, rcNormalPosition: r, ..Default::default() }) }; }
}
/// `far`: it is asked for outside the window (by the clock). It goes away when somebody presses elsewhere only if the window has been called forward before.
pub fn menu(w: &Window, all: &[Row], far: bool) -> Option<usize> {
    unsafe {
        let m = CreatePopupMenu().ok()?; for (i, r) in all.iter().enumerate() { let _ = AppendMenuW(m, MF_STRING | if r.on { MF_ENABLED } else { MF_GRAYED } | if r.tick { MF_CHECKED } else { MF_UNCHECKED }, i + 1, &HSTRING::from(r.t.as_str())); } if far { let _ = SetForegroundWindow(hwnd(w)); }
        let mut p = POINT::default(); let _ = GetCursorPos(&mut p); let k = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, hwnd(w), None); let _ = DestroyMenu(m); if far { let _ = PostMessageW(Some(hwnd(w)), WM_NULL, WPARAM(0), LPARAM(0)); } (k.0 as usize).checked_sub(1)
    }
}
/// A finger on the words: the keyboard on the screen comes, and goes when they are let go.
pub fn touch_keys(w: &Window, on: bool) { let _ = (|| -> Result<()> { let p: InputPane = unsafe { factory::<InputPane, IInputPaneInterop>()?.GetForWindow(hwnd(w))? }; if on { p.TryShow()?; } else { p.TryHide()?; } Ok(()) })(); }

// ---- who is signed in: the Credential Manager, for this person on this machine
fn target(who: &str) -> HSTRING { HSTRING::from(format!("Warren/{who}")) }
pub fn safe_look(who: &str) -> Option<String> { unsafe { let mut c: *mut CREDENTIALW = std::ptr::null_mut(); CredReadW(&target(who), CRED_TYPE_GENERIC, None, &mut c).ok()?; let b = std::slice::from_raw_parts((*c).CredentialBlob, (*c).CredentialBlobSize as usize).to_vec(); CredFree(c.cast()); String::from_utf8(b).ok() } }
pub fn safe_keep(who: &str, t: &str) {
    let name = target(who); let mut b = t.as_bytes().to_vec(); if serde_json::from_str::<serde_json::Value>(t).is_ok_and(|v| v["token"] == "" && v["cookie"] == "") { let _ = unsafe { CredDeleteW(&name, CRED_TYPE_GENERIC, None) }; return; }
    let c = CREDENTIALW { Type: CRED_TYPE_GENERIC, TargetName: PWSTR(name.as_ptr().cast_mut()), CredentialBlobSize: b.len() as u32, CredentialBlob: b.as_mut_ptr(), Persist: CRED_PERSIST_LOCAL_MACHINE, ..Default::default() }; tried("who is signed in was not kept", unsafe { CredWriteW(&c, 0) });
}

// ---- what Windows is told about the app
/// Installed as a package, Windows has all this from its manifest.
fn packaged() -> bool { let mut n = 0u32; unsafe { GetCurrentPackageFullName(&mut n, None) }.0 != 15700 }
/// `warren://` leads here, and notifications have a name and a face. For this person only: nothing that needs an administrator.
pub fn register() {
    if packaged() { return; } std::thread::spawn(|| {
        let Some(exe) = std::env::current_exe().ok().and_then(|e| e.to_str().map(str::to_string)) else { return };
        let put = |key: &str, name: &str, v: &str| { let v = HSTRING::from(v); let e = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(format!("Software\\Classes\\{key}")), &HSTRING::from(name), REG_SZ.0, Some(v.as_ptr().cast()), (v.len() as u32 + 1) * 2) }; if e.is_err() { note(&format!("registry: {e:?}")); } };
        put("warren", "", "URL:Warren"); put("warren", "URL Protocol", ""); put("warren\\DefaultIcon", "", &format!("\"{exe}\",0")); put("warren\\shell\\open\\command", "", &format!("\"{exe}\" \"%1\""));
        put("AppUserModelId\\WatSocial.Warren", "DisplayName", "Warren"); let face = things().join("warren.png"); if let Some(f) = face.to_str() { put("AppUserModelId\\WatSocial.Warren", "IconUri", f); }
    });
}
fn plain(t: &str) -> String { t.chars().filter(|c| !c.is_control() || *c == '\n').flat_map(|c| match c { '&' => "&amp;".chars().collect(), '<' => "&lt;".chars().collect(), '>' => "&gt;".chars().collect(), '"' => "&quot;".chars().collect(), '\'' => "&apos;".chars().collect(), c => vec![c] }).collect() }
/// Somebody wrote. Pressed, it opens `to` (one of our own addresses), also when Warren was closed meanwhile.
pub fn toast(who: &str, text: &str, to: &str) {
    tried("a notification", (|| -> Result<()> {
        let x = XmlDocument::new()?; x.LoadXml(&HSTRING::from(format!("<toast activationType=\"protocol\" launch=\"{}\"><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual><audio src=\"ms-winsoundevent:Notification.IM\"/></toast>", plain(to), plain(who), plain(text))))?;
        let t = ToastNotification::CreateToastNotification(&x)?; t.SetGroup(&HSTRING::from("chat"))?; t.SetTag(&HSTRING::from(to.chars().rev().take(60).collect::<String>()))?; if packaged() { ToastNotificationManager::CreateToastNotifier()? } else { ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from("WatSocial.Warren"))? }.Show(&t)
    })());
}
/// They are looking now: what was announced has been seen.
pub fn hush() { let _ = (|| -> Result<()> { let h = ToastNotificationManager::History()?; if packaged() { h.Clear() } else { h.ClearWithId(&HSTRING::from("WatSocial.Warren")) } })(); }
/// How many are waiting, on the taskbar.
pub fn badge(w: &Window, n: u32) {
    if !THERE.load(Relaxed) { return; }
    tried("the badge", (|| -> Result<()> { unsafe {
        let bar: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)?; bar.HrInit()?; if n == 0 { return bar.SetOverlayIcon(hwnd(w), HICON::default(), None); }
        let t = if n > 99 { "99".to_string() } else { n.to_string() }; let px = canvas(32, |c, letters| {
            red(c, 16.0)?; let white = c.CreateSolidColorBrush(&D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, None)?; centred(c, letters, &t, w!("Segoe UI"), 700, if t.len() > 1 { 18.0 } else { 23.0 }, 30.0, &white)
        })?;
        let i = icon(&px, 32)?; let done = bar.SetOverlayIcon(hwnd(w), i, &HSTRING::from(t)); let _ = DestroyIcon(i); done
    } })());
}
/// (An icon's colours do not carry their see-through, as everything painted does.)
unsafe fn icon(bgra: &[u8], n: i32) -> Result<HICON> { unsafe {
    let mut bgra = bgra.to_vec(); for p in bgra.chunks_exact_mut(4) { let a = u32::from(p[3]); if a > 0 { for c in &mut p[..3] { *c = (u32::from(*c) * 255 / a).min(255) as u8; } } }
    let head = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
    let mut to: *mut c_void = std::ptr::null_mut(); let colour = CreateDIBSection(None, &head, DIB_RGB_COLORS, &mut to, None, 0)?; std::ptr::copy_nonoverlapping(bgra.as_ptr(), to.cast(), bgra.len()); let mask = CreateBitmap(n, n, 1, 1, None);
    let i = CreateIconIndirect(&ICONINFO { fIcon: BOOL(1), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: colour }); let _ = (DeleteObject(colour.into()), DeleteObject(mask.into())); i
} }
/// The system's own way to pass a link on.
pub fn share(w: &Window, url: &str, text: &str) -> bool {
    static LAST: Mutex<Option<i64>> = Mutex::new(None); let (u, t) = (HSTRING::from(url), HSTRING::from(if text.is_empty() { "Warren" } else { text }));
    tried("sharing", (|| -> Result<()> { unsafe {
        let way = factory::<DataTransferManager, IDataTransferManagerInterop>()?; let m: DataTransferManager = way.GetForWindow(hwnd(w))?; let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner()); if let Some(k) = last.take() { let _ = m.RemoveDataRequested(k); }
        *last = Some(m.DataRequested(&TypedEventHandler::new(move |_, a: windows::core::Ref<DataRequestedEventArgs>| { let d = a.ok()?.Request()?.Data()?; d.Properties()?.SetTitle(&t)?; d.SetWebLink(&Uri::CreateUri(&u)?) }))?); way.ShowShareUIForWindow(hwnd(w))
    } })()).is_some()
}
/// The address of the script a network names its proxies with, where one is set in Windows' settings.
fn script() -> Option<HSTRING> {
    unsafe { let mut c = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default(); WinHttpGetIEProxyConfigForCurrentUser(&mut c).ok()?; let t = (!c.lpszAutoConfigUrl.is_null()).then(|| c.lpszAutoConfigUrl.to_hstring()); for p in [c.lpszAutoConfigUrl, c.lpszProxy, c.lpszProxyBypass] { if !p.is_null() { GlobalFree(Some(HGLOBAL(p.0.cast()))).ok(); } } t.filter(|t| !t.is_empty()) }
}
pub fn scripted() -> bool { script().is_some() }
/// What that script says for an address (`PROXY host:port`); none is straight there.
pub fn proxy(url: &str) -> Option<String> {
    let at = script()?; unsafe {
        let s = WinHttpOpen(None, WINHTTP_ACCESS_TYPE_NO_PROXY, None, None, 0); if s.is_null() { return None; } let mut o = WINHTTP_AUTOPROXY_OPTIONS { dwFlags: WINHTTP_AUTOPROXY_CONFIG_URL, lpszAutoConfigUrl: PCWSTR(at.as_ptr()), fAutoLogonIfChallenged: BOOL(1), ..Default::default() };
        let mut i = WINHTTP_PROXY_INFO::default(); let found = WinHttpGetProxyForUrl(s, &HSTRING::from(url), &mut o, &mut i); let _ = WinHttpCloseHandle(s); found.ok()?; if i.lpszProxy.is_null() { return None; } let t = i.lpszProxy.to_string().ok()?; for p in [i.lpszProxy, i.lpszProxyBypass] { if !p.is_null() { GlobalFree(Some(HGLOBAL(p.0.cast()))).ok(); } }
        let p = t.split([';', ' ']).find(|p| !p.is_empty())?; Some(if p.contains("://") { p.to_string() } else { format!("http://{}", p.trim_start_matches("http=").trim_start_matches("https=")) })
    }
}

// ---- pictures the rest of the shell cannot read (an iPhone's HEIC, AVIF, TIFF), if this Windows has what it takes; and emoji
fn wic() -> Result<IWICImagingFactory> { com(); unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) } }
pub fn decode(b: &[u8]) -> Option<image::RgbaImage> {
    (|| -> Result<Option<image::RgbaImage>> { unsafe {
        let f = wic()?; let s = f.CreateStream()?; s.InitializeFromMemory(b)?; let d = f.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?; let one = d.GetFrame(0)?; let to = f.CreateFormatConverter()?;
        to.Initialize(&one, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?; let (mut w, mut h) = (0, 0); to.GetSize(&mut w, &mut h)?; if u64::from(w) * u64::from(h) > 120_000_000 { return Ok(None); }
        let mut px = vec![0u8; w as usize * h as usize * 4]; to.CopyPixels(std::ptr::null(), w * 4, &mut px)?; Ok(image::RgbaImage::from_raw(w, h, px))
    } })().ok().flatten()
}
/// A small picture made with Windows' own letters: BGRA, its colours carrying their see-through.
fn canvas(n: u32, draw: impl FnOnce(&ID2D1RenderTarget, &IDWriteFactory) -> Result<()>) -> Result<Vec<u8>> {
    unsafe {
        let b = wic()?.CreateBitmap(n, n, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand)?; let f: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?; let letters: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let c = f.CreateWicBitmapRenderTarget(&b, &D2D1_RENDER_TARGET_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() })?;
        c.BeginDraw(); c.Clear(Some(&D2D1_COLOR_F::default())); c.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE); let done = draw(&c, &letters); c.EndDraw(None, None)?; done?; let mut px = vec![0u8; (n * n * 4) as usize]; b.CopyPixels(std::ptr::null(), n * 4, &mut px)?; Ok(px)
    }
}
/// Words in the middle of a canvas by their ink, made smaller until they are at most `room` wide and high.
unsafe fn centred(c: &ID2D1RenderTarget, letters: &IDWriteFactory, t: &str, face: PCWSTR, weight: i32, size: f32, room: f32, ink: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush) -> Result<()> { unsafe {
    const BOX: f32 = 400.0; let f = letters.CreateTextFormat(face, None, DWRITE_FONT_WEIGHT(weight), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("en-us"))?; f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?; let t: Vec<u16> = t.encode_utf16().collect(); let l = letters.CreateTextLayout(&t, &f, BOX, BOX)?;
    let o = l.GetOverhangMetrics()?; let (x, y, w, h) = (-o.left, -o.top, BOX + o.right + o.left, BOX + o.bottom + o.top); let k = (room / w.max(h).max(1.0)).min(1.0); let s = c.GetSize(); let m = Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: s.width / 2.0 - (x + w / 2.0) * k, M32: s.height / 2.0 - (y + h / 2.0) * k };
    c.SetTransform(&m); c.DrawTextLayout(Vector2::default(), &l, ink, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); Ok(())
} }
/// An emoji as this Windows draws it (Segoe UI Emoji, in colour).
pub fn emoji(e: &str, n: u32) -> Option<Pic> {
    let mut px = tried("an emoji", canvas(n, |c, l| unsafe { let black = c.CreateSolidColorBrush(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, None)?; centred(c, l, e, w!("Segoe UI Emoji"), 400, n as f32 * 0.75, n as f32 - 2.0, &black) }))?; for p in px.chunks_exact_mut(4) { p.swap(0, 2); } Some(Pic { w: n, h: n, px })
}

// ---- films: Media Foundation, on a thread that sleeps while nobody looks
/// Some Windows cannot play films (the N editions, sold in Europe and Korea, come without). A program that names these files as its own does not
/// even start there; so they are looked for when the first film is wanted, and without them its first picture stays.
struct Player { start: unsafe extern "system" fn(u32, u32) -> HRESULT, notes: unsafe extern "system" fn(*mut *mut c_void, u32) -> HRESULT, kind: unsafe extern "system" fn(*mut *mut c_void) -> HRESULT, reader: unsafe extern "system" fn(PCWSTR, *mut c_void, *mut *mut c_void) -> HRESULT }
fn player() -> Option<&'static Player> {
    static P: OnceLock<Option<Player>> = OnceLock::new(); P.get_or_init(|| unsafe {
        let all = (|| { let (plat, read) = (LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?, LoadLibraryExW(w!("mfreadwrite.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?);
            Some(Player { start: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(plat, s!("MFStartup"))?), notes: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(plat, s!("MFCreateAttributes"))?), kind: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(plat, s!("MFCreateMediaType"))?), reader: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(read, s!("MFCreateSourceReaderFromURL"))?) }) })();
        if all.is_none() { note("this Windows has nothing to play films with: their first pictures stay"); } all
    }).as_ref()
}
unsafe fn made<T: Interface>(f: impl FnOnce(*mut *mut c_void) -> HRESULT) -> Result<T> { let mut p = std::ptr::null_mut(); f(&mut p).ok()?; if p.is_null() { return Err(windows::core::Error::empty()); } Ok(unsafe { T::from_raw(p) }) }
struct Frame { w: u32, h: u32, px: Vec<u8> }
pub struct Film { on: Arc<AtomicBool>, over: Arc<AtomicBool>, /// how far it is, in thousandths of a second
    at: Arc<AtomicU32>, slot: Arc<Mutex<Option<Frame>>>, hand: Thread, _run: JoinHandle<()> }
impl Film {
    /// `from`: where it begins, in seconds.
    pub fn open(p: &Path, back: &EventLoopProxy<Back>, from: f32) -> Option<Film> {
        let with = player()?;
        let (on, over, slot) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None))); let far = Arc::new(AtomicU32::new((from.max(0.0) * 1000.0) as u32)); let (p, back, a, b, c, d) = (HSTRING::from(p.as_os_str()), back.clone(), on.clone(), over.clone(), slot.clone(), far.clone());
        let run = std::thread::Builder::new().name("film".into()).spawn(move || { tried("a film", play(with, &p, &back, &a, &b, &c, &d)); }).ok()?; Some(Film { on, over, at: far, slot, hand: run.thread().clone(), _run: run })
    }
    pub fn at(&self) -> f32 { self.at.load(Relaxed) as f32 / 1000.0 }
    pub fn run(&mut self, on: bool) { if self.on.swap(on, Relaxed) != on && on { self.hand.unpark(); } }
    /// The newest picture, if there is one that has not been taken.
    pub fn take(&mut self, f: impl FnOnce(u32, u32, u32, &[u8])) { if let Some(p) = self.slot.lock().unwrap_or_else(|e| e.into_inner()).take() { f(p.w, p.h, p.w * 4, &p.px); } }
}
impl Drop for Film { fn drop(&mut self) { self.over.store(true, Relaxed); self.hand.unpark(); } }
fn play(with: &Player, p: &HSTRING, back: &EventLoopProxy<Back>, on: &AtomicBool, over: &AtomicBool, slot: &Mutex<Option<Frame>>, far: &AtomicU32) -> Result<()> {
    unsafe {
        com(); (with.start)(MF_VERSION, MFSTARTUP_LITE).ok()?; let a: IMFAttributes = made(|to| (with.notes)(to, 2))?; a.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?; a.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
        let r: IMFSourceReader = made(|to| (with.reader)(PCWSTR(p.as_ptr()), a.as_raw(), to))?; let film = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32; r.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?; r.SetStreamSelection(film, true)?;
        let t: IMFMediaType = made(|to| (with.kind)(to))?; t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?; t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?; r.SetCurrentMediaType(film, None, &t)?; let shape = || -> Result<(u32, u32, i32)> { let t = r.GetCurrentMediaType(film)?; let s = t.GetUINT64(&MF_MT_FRAME_SIZE)?; Ok(((s >> 32) as u32, s as u32, t.GetUINT32(&MF_MT_DEFAULT_STRIDE).map_or((s >> 32) as i32 * 4, |v| v as i32))) }; let (mut w, mut h, mut row) = shape()?;
        let mut from: Option<(Instant, i64)> = None; let first = far.load(Relaxed); if first > 0 { r.SetCurrentPosition(&windows::core::GUID::zeroed(), &PROPVARIANT::from(i64::from(first) * 10_000))?; }
        while !over.load(Relaxed) {
            if !on.load(Relaxed) { from = None; std::thread::park(); continue; } let (mut flags, mut at, mut one) = (0u32, 0i64, None); r.ReadSample(film, 0, None, Some(&mut flags), Some(&mut at), Some(&mut one))?;
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 { r.SetCurrentPosition(&windows::core::GUID::zeroed(), &PROPVARIANT::from(0i64))?; from = None; continue; } let Some(one) = one else { continue };
            // each picture at its time, not as fast as they can be read
            let (t0, a0) = *from.get_or_insert((Instant::now(), at)); let due = t0 + Duration::from_nanos((at - a0).max(0) as u64 * 100); let now = Instant::now(); if due > now { std::thread::sleep(due - now); } else if now - due > Duration::from_millis(500) { from = None; } far.store((at / 10_000).max(0) as u32, Relaxed);
            if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 { (w, h, row) = shape()?; } let n = w as usize * 4; let mut px = vec![0u8; n * h as usize]; let mut copy = |line: *const u8, row: i32| for y in 0..h as usize { std::ptr::copy_nonoverlapping(line.offset(y as isize * row as isize), px.as_mut_ptr().add(y * n), n); };
            let mut line = std::ptr::null_mut::<u8>(); if let Ok(b) = one.GetBufferByIndex(0)?.cast::<IMF2DBuffer>() { let mut row = 0i32; b.Lock2D(&mut line, &mut row)?; copy(line, row); b.Unlock2D()?; }
            // plain memory: from the bottom up when its row counts backwards
            else { let b = one.ConvertToContiguousBuffer()?; let mut long = 0u32; b.Lock(&mut line, None, Some(&mut long))?; if long as usize >= row.unsigned_abs() as usize * h as usize { copy(if row < 0 { line.add(row.unsigned_abs() as usize * (h as usize - 1)) } else { line }, row); } b.Unlock()?; }
            for p in px.chunks_exact_mut(4) { p[3] = 255; }
            if slot.lock().unwrap_or_else(|e| e.into_inner()).replace(Frame { w, h, px }).is_none() { let _ = back.send_event(Back::Wake); }
        }
        Ok(())
    }
}
pub fn compose(_: &Window, _: &str) -> bool { false }
pub fn commit(_: &Window, _: &str) -> bool { false }
/// (On a Mac a test listens to the window from inside. Here Narrator does, or Accessibility Insights.)
pub fn hear(_: &Window, _: &str) {}
pub fn press(_: &Window, _: u16, _: usize, _: &str) -> bool { false }
