//! The smallest shell around Warren: a window, a mouse, a keyboard, and the sample house in it. No server, no sound.
//!
//!     cargo run --profile fast -p warren-shell
//!
//! A shell does four things, and they are in this order below:
//!
//! 1. it hands over what the app was made with: letters, posters, a house
//! 2. it passes on what a person does, in points, not pixels
//! 3. it brings the pictures the app wants (`App::wants`) and does what the app asks for (`App::asks`)
//! 4. it says how much time went by and has a frame painted (`Host::frame`)
//!
//! What a whole one does besides is in docs/porting.md.
use std::{
    fs,
    path::Path,
    sync::Arc,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use warren_core::app::Ask;
use warren_host::{Host, instance};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

/// `engine/`, wherever this was built.
const HERE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

struct Shell {
    window: Option<Arc<Window>>,
    host: Option<Host>,
    /// where the pointer is, in points
    at: (f32, f32),
    last: Instant,
}

/// A picture as the painter wants it: eight bits a colour, and what is see-through carries less of it.
fn picture(path: &str) -> Option<(u32, u32, Vec<u8>)> {
    // (by what is in it, not by what it is called)
    let mut p = image::load_from_memory(&fs::read(path).ok()?).ok()?.to_rgba8();
    for px in p.pixels_mut() {
        let a = u16::from(px.0[3]);
        for c in &mut px.0[..3] {
            *c = ((u16::from(*c) * a + 127) / 255) as u8;
        }
    }
    Some((p.width(), p.height(), p.into_raw()))
}

/// Which file a picture is, by the name the app has for it. A whole shell fetches `/media/…` from the server here as well.
fn file(name: &str) -> String {
    let name = name.split(['#', '?']).next().unwrap_or_default();
    if let Some(f) = name.strip_prefix("era/") {
        format!("{HERE}/eras/art/{f}")
    } else if let Some(f) = name.strip_prefix("scene/") {
        format!("{HERE}/../public/kit/scenes/{f}.jpg")
    } else if let Some(f) = name.strip_prefix("/kit/") {
        format!("{HERE}/../public/kit/{f}")
    } else {
        format!("{HERE}/../public/kit/pfp/{name}.jpg")
    }
}

impl Shell {
    /// 1. The window, and everything the app was made with.
    fn open(&mut self, lp: &ActiveEventLoop) {
        let look = Window::default_attributes().with_title("Warren").with_inner_size(LogicalSize::new(1200.0, 800.0));
        let window = Arc::new(lp.create_window(look).expect("a window"));
        let (gpu, px) = (instance(wgpu::Backends::PRIMARY), window.scale_factor());
        let surface = gpu.create_surface(window.clone()).expect("a window that can be painted");
        let size = window.inner_size().to_logical::<f32>(px);
        let house = fs::read_to_string(format!("{HERE}/house.json")).expect("engine/house.json");
        let house = serde_json::from_str(&house).expect("a house");
        let mut host = pollster::block_on(Host::new(gpu, Some(surface), house, size.width, size.height, px as f32)).expect("a graphics card");
        for f in fs::read_dir(format!("{HERE}/fonts")).expect("engine/fonts").flatten().map(|f| f.path()) {
            if f.extension().is_some_and(|e| e == "ttf") {
                let name = f.file_stem().and_then(|n| n.to_str()).unwrap_or_default().to_string();
                host.font(&name, fs::read(&f).expect("a typeface"));
            }
        }
        for (i, world) in Host::worlds().iter().enumerate() {
            if let Some((w, h, px)) = picture(&file(&format!("scene/{world}"))) {
                host.poster(i as u32, w, h, &px);
            }
        }
        // unix milliseconds, and how many minutes the clock on the wall is ahead of Greenwich
        host.app.clock(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64), 0);
        host.app.manner("en", true);
        // this shell has no text field of its own: the engine draws the caret and what is selected, and takes the keys
        host.app.words_own(0.53, [0.4, 0.6, 1.0]);
        (self.window, self.host) = (Some(window), Some(host));
    }

    /// 3. What the app wants to have, and what it wants done.
    fn serve(&mut self) {
        let Some(host) = &mut self.host else { return };
        for (id, name) in host.app.wants() {
            match picture(&file(&name)) {
                Some((w, h, px)) => host.photo(id, w, h, &px),
                None => host.app.missed(id),
            }
        }
        for ask in host.app.asks() {
            match ask {
                Ask::Focus => host.app.is_typing(true),
                Ask::Blur => host.app.is_typing(false),
                // a whole shell sends these to the server and gives the answer to `App::answer`, or status 0 when none came
                Ask::Call { id, .. } => host.app.answer(id, 0, ""),
                other => println!("asked for: {other:?}"),
            }
        }
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, lp: &ActiveEventLoop) {
        if self.window.is_none() {
            self.open(lp);
        }
    }

    /// 2. What a person does.
    fn window_event(&mut self, lp: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let (Some(window), Some(host)) = (self.window.clone(), &mut self.host) else { return };
        let px = window.scale_factor();
        let points = |p: PhysicalPosition<f64>| p.to_logical::<f32>(px).into();
        match e {
            WindowEvent::CloseRequested => lp.exit(),
            WindowEvent::Resized(size) => {
                let s = size.to_logical::<f32>(px);
                host.resize(s.width, s.height, px as f32, [0.0; 2]);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.at = points(position);
                host.app.moved(self.at.0, self.at.1);
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => match state {
                ElementState::Pressed => host.app.down(self.at.0, self.at.1),
                ElementState::Released => host.app.up(),
            },
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x * 40.0, y * 40.0),
                    MouseScrollDelta::PixelDelta(p) => points(p),
                };
                host.app.wheel(self.at.0, self.at.1, x, y, 0);
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let named = match event.logical_key {
                    Key::Named(NamedKey::Enter) => "return",
                    Key::Named(NamedKey::Backspace) => "back",
                    Key::Named(NamedKey::Escape) => "escape",
                    Key::Named(NamedKey::Tab) => "tab",
                    Key::Named(NamedKey::ArrowLeft) => "left",
                    Key::Named(NamedKey::ArrowRight) => "right",
                    Key::Named(NamedKey::ArrowUp) => "up",
                    Key::Named(NamedKey::ArrowDown) => "down",
                    _ => "",
                };
                match event.text.as_deref() {
                    _ if !named.is_empty() => host.app.words_key(named, false, false),
                    Some(letters) if host.app.words_held() => host.app.words_in(letters),
                    Some(letters) => host.app.key(letters),
                    None => {}
                }
            }
            // 4. time goes by
            WindowEvent::RedrawRequested => {
                let dt = self.last.elapsed().as_secs_f32().min(0.05);
                self.last = Instant::now();
                host.frame(dt);
                self.serve();
                window.request_redraw();
            }
            _ => {}
        }
    }
}

fn main() {
    if !Path::new(&file("era/boots.png")).exists() {
        println!("The pictures are not here yet, so there will be gaps: node engine/art.mjs");
    }
    let events = EventLoop::new().expect("a system with windows");
    events.set_control_flow(ControlFlow::Poll);
    let mut shell = Shell { window: None, host: None, at: (0.0, 0.0), last: Instant::now() };
    events.run_app(&mut shell).expect("it runs until it is closed");
}
