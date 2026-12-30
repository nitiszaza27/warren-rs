//! The app and the painter, joined. Every shell talks to this and nothing else.
// (but for the simulator of an iPhone, which wants its Metal asked for by hand: `instance`)
#![cfg_attr(not(target_abi = "sim"), forbid(unsafe_code))]
use warren_paint::{Painter, STILL};
use std::{collections::HashMap, sync::{Arc, atomic::{AtomicBool, AtomicU32, Ordering}}};
use warren_core::{app::{App, House}, page::{PLAIN, WORLDS}, pen::{EMOJI, POSTER, Pic, STAGE, Scene, stands}};

/// How much the pictures nobody is looking at may take up, unless the shell says otherwise (`Host::room`).
const ROOM: u64 = 256 << 20;

pub struct Host { pub app: App, pub painter: Painter, last: Vec<Scene>, used: HashMap<Pic, f32>, staged: HashMap<u32, f32>, room: u64, quiet: f32, shown: u32, surface: Option<(wgpu::Surface<'static>, wgpu::SurfaceConfiguration)>, win: [f32; 2], px: f32, time: f32, gone: Arc<AtomicBool>, /// how many pictures the card would not take
    spoilt: Arc<AtomicU32> }

/// A painter for a window, without the app yet: what takes long (a card's shaders) may be made on another thread, while the window already stands there.
pub struct Brush { painter: Painter, surface: Option<(wgpu::Surface<'static>, wgpu::SurfaceConfiguration)>, gone: Arc<AtomicBool> }

pub fn instance(backends: wgpu::Backends) -> wgpu::Instance {
    let mut d = wgpu::InstanceDescriptor::new_without_display_handle(); d.backends = backends;
    // wgpu tries out a way of drawing that an iPhone's simulator does not have, and the simulator stops the app for it. Its strict
    // manner leaves the try out, but asked for from above it refuses the simulator's graphics card as a whole: so, from below
    #[cfg(all(target_vendor = "apple", target_abi = "sim"))] {
        use wgpu::hal::{Instance as _, InstanceDescriptor, api::Metal, metal};
        let it = InstanceDescriptor { name: "warren", flags: wgpu::InstanceFlags::STRICT_WEBGPU_COMPLIANCE, memory_budget_thresholds: d.memory_budget_thresholds, backend_options: d.backend_options.clone(), telemetry: None, display: None };
        if let Ok(i) = unsafe { metal::Instance::init(&it) } { return unsafe { wgpu::Instance::from_hal::<Metal>(i) }; }
    }
    wgpu::Instance::new(d)
}

fn watch(d: &wgpu::Device) -> [wgpu::ErrorScopeGuard; 3] { [wgpu::ErrorFilter::Internal, wgpu::ErrorFilter::OutOfMemory, wgpu::ErrorFilter::Validation].map(|f| d.push_error_scope(f)) }
async fn right(watch: [wgpu::ErrorScopeGuard; 3], gone: &AtomicBool) -> Result<(), String> { let mut wrong = None; for w in watch.into_iter().rev() { wrong = wrong.or(w.pop().await); } if let Some(e) = wrong { return Err(e.to_string()); } if gone.load(Ordering::Relaxed) { return Err("this card has just gone away".into()); } Ok(()) }
impl Brush {
    /// The second half, on the window's own thread: Windows talks to the window while it is given its pictures.
    pub async fn take_up(self, app: impl FnOnce() -> App, w: f32, h: f32, px: f32) -> Result<Host, String> {
        let Brush { painter, mut surface, gone } = self; let watch = watch(&painter.device); if let Some((s, c)) = &mut surface { (c.width, c.height) = (((w * px).round() as u32).max(1), ((h * px).round() as u32).max(1)); s.configure(&painter.device, c); } right(watch, &gone).await?;
        let mut app = app(); app.afresh(); let mut host = Host { app, painter, last: vec![], used: HashMap::new(), staged: HashMap::new(), room: ROOM, quiet: 0.0, shown: 0, surface, win: [w, h], px, time: 0.0, gone, spoilt: Arc::default() }; host.forgive(|e| eprintln!("warren: {e}"));
        host.painter.film_bytes(warren_core::app::DARK, 8, 8, &[[14u8, 14, 17, 255]; 64].concat(), 32, STILL); // what stands behind a page that has no footage
        host.poster(PLAIN as u32, 16, 9, &[[14u8, 14, 17, 255]; 144].concat()); // the same as a still, for whoever chose nothing (core/src/page.rs)
        host.resize(w, h, px, [0.0; 2]);
        Ok(host)
    }
}

impl Host {
    /// `surface` is the window to paint; without one, only `pixels` works.
    pub async fn new(instance: wgpu::Instance, surface: Option<wgpu::Surface<'static>>, house: House, w: f32, h: f32, px: f32) -> Result<Host, String> {
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: surface.as_ref(), ..Default::default() }).await.map_err(|e| e.to_string())?;
        Host::on(adapter, surface, || App::new(house), w, h, px).await
    }
    /// The same on a graphics card the shell chose, and with an app that may have been running already: when its card went away (a new
    /// driver, a laptop changing from one to the other) the shell takes `app` out, and hands the posters in once more. The app is only asked for
    /// when there is something to paint it with.
    pub async fn on(adapter: wgpu::Adapter, surface: Option<wgpu::Surface<'static>>, app: impl FnOnce() -> App, w: f32, h: f32, px: f32) -> Result<Host, String> { Host::brush(adapter, surface, w, h, px).await?.take_up(app, w, h, px).await }
    /// The first half of it, on any thread.
    pub async fn brush(adapter: wgpu::Adapter, surface: Option<wgpu::Surface<'static>>, w: f32, h: f32, px: f32) -> Result<Brush, String> {
        let web = adapter.get_info().backend == wgpu::Backend::Gl;
        // never more than this machine has: an iPhone passes 15 values between the two halves of a shader where a Mac passes 16, and
        // asking for one too many is a window that never opens
        let limits = if web { wgpu::Limits::downlevel_webgl2_defaults() } else { wgpu::Limits::default() }.using_resolution(adapter.limits()).or_worse_values_from(&adapter.limits());
        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor { required_limits: limits, ..Default::default() }).await.map_err(|e| e.to_string())?;
        let gone = Arc::new(AtomicBool::new(false)); let tell = gone.clone(); device.set_device_lost_callback(move |why, _| if why != wgpu::DeviceLostReason::Destroyed { tell.store(true, Ordering::Relaxed) });
        let surface = match surface { None => None, Some(s) => {
            let caps = s.get_capabilities(&adapter); let Some(any) = caps.formats.first() else { return Err("this window cannot be painted".into()) };
            let format = caps.formats.iter().copied().find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm)).unwrap_or(*any);
            let Some(mut c) = s.get_default_config(&adapter, ((w * px).round() as u32).max(1), ((h * px).round() as u32).max(1)) else { return Err("this window cannot be painted".into()) };
            c.format = format; c.present_mode = wgpu::PresentMode::AutoVsync; c.desired_maximum_frame_latency = 2;
            Some((s, c))
        } };
        // what the driver does not take is an answer, not the end of the app: the shell has other cards to try, or the same one a little later
        let watch = watch(&device); let format = surface.as_ref().map_or(STILL, |s| s.1.format); let painter = Painter::new(device, queue, format); right(watch, &gone).await?;
        Ok(Brush { painter, surface, gone })
    }
    /// The graphics card went away: nothing is painted until there is a new `Host`.
    pub fn gone(&self) -> bool { self.gone.load(Ordering::Relaxed) }
    /// What goes wrong while painting never ends the app. A command the card does not take spoils one picture: the last good one stays on the window. Anything else counts as
    /// a card that went away. `tell` hears of both; until a shell brings its own, it is only printed.
    pub fn forgive(&self, tell: impl Fn(&str) + Send + Sync + 'static) { let (gone, spoilt) = (self.gone.clone(), self.spoilt.clone()); self.painter.device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| { tell(&e.to_string()); if let wgpu::Error::Validation { .. } = e { spoilt.fetch_add(1, Ordering::Relaxed); } else { gone.store(true, Ordering::Relaxed); } })); }
    /// The app alone. All that painted it is gone when this returns, the window's side of it first: Windows lets a window have one chain of
    /// pictures at a time, and hands out the same broken card for as long as anybody holds on to it.
    pub fn end(self) -> App { let Host { app, painter, surface, .. } = self; drop(surface); drop(painter); app }
    pub fn resize(&mut self, w: f32, h: f32, px: f32, safe: [f32; 2]) {
        (self.win, self.px) = ([w, h], px); self.last.clear();
        self.app.resize(w, h, px, safe);
        if let Some((s, c)) = &mut self.surface { (c.width, c.height) = (((w * px).round() as u32).max(1), ((h * px).round() as u32).max(1)); s.configure(&self.painter.device, c); }
    }
    /// `bytes` may be a file the system keeps on the disk until it is read: typefaces are large, and most of each is never looked at.
    pub fn font(&mut self, id: &str, bytes: impl AsRef<[u8]> + Send + Sync + 'static) { self.app.kit().ty.add(id, bytes); }
    /// How many bytes the pictures nobody is looking at may take up here.
    pub fn room(&mut self, bytes: u64) { self.room = bytes; }
    pub fn photo(&mut self, id: u32, w: u32, h: u32, rgba: &[u8]) {
        // a world's first picture, asked for by a number of its own
        if id >= STAGE { return if !self.painter.has_film(id - STAGE) { self.stage(id - STAGE, w, h, rgba); }; }
        let id = if id >= POSTER { Pic::Poster(id - POSTER) } else { Pic::Photo(id) }; self.painter.picture(id, w, h, rgba); self.used.insert(id, self.time); self.app.how_light_is(id, w, h, rgba); self.app.got(id, w as f32, h as f32);
    }
    /// The same with its smaller copies behind it (`Painter::picture_ready`).
    pub fn photo_part(&mut self, id: u32, w: u32, h: u32, from: usize, px: &[u8], solid: bool) {
        let id = if id >= POSTER { Pic::Poster(id - POSTER) } else { Pic::Photo(id) }; if !self.painter.picture_part(id, w, h, from, px, solid) { return; }
        // how light it is, is seen as well in the first of the copies that came whole in this last piece
        let (mut s, mut start) = ([w, h], 0); while start < from { start += s[0] as usize * s[1] as usize * 4; s = [(s[0] / 2).max(1), (s[1] / 2).max(1)]; }
        if let Some(seen) = px.get(start - from..).and_then(|p| p.get(..s[0] as usize * s[1] as usize * 4)) { self.app.how_light_is(id, s[0], s[1], seen); } self.used.insert(id, self.time); self.app.got(id, w as f32, h as f32);
    }
    /// The next picture of a clip that plays where photo `id` hangs (`App::clip`, `App::flicks`).
    pub fn clip(&mut self, id: u32, w: u32, h: u32, px: &[u8], row: u32, format: wgpu::TextureFormat) { self.clip_with(id, w, h, |p, id| p.moving(id, w, h, px, row, format)); }
    /// The same for a shell that has a quicker way than bytes: `f` puts it into the painter (`Painter::reel`).
    pub fn clip_with(&mut self, id: u32, w: u32, h: u32, f: impl FnOnce(&mut Painter, Pic)) { let p = Pic::Photo(id); let new = !self.painter.weigh.contains_key(&p); f(&mut self.painter, p); self.used.insert(p, self.time); self.app.clip_goes(id); if new { self.app.got(p, w as f32, h as f32); } }
    fn stage(&mut self, world: u32, w: u32, h: u32, rgba: &[u8]) { self.app.how_light_is(Pic::Poster(world), w, h, rgba); self.painter.film_bytes(world, w, h, rgba, w * 4, STILL); self.staged.insert(world, self.time); self.app.film_started(world as usize); }
    /// A world's first picture: its button, and what stands there until the film runs.
    pub fn poster(&mut self, world: u32, w: u32, h: u32, rgba: &[u8]) {
        self.painter.picture(Pic::Poster(world), w, h, rgba); self.app.how_light_is(Pic::Poster(world), w, h, rgba); self.app.got(Pic::Poster(world), w as f32, h as f32);
        if !self.painter.has_film(world) { self.stage(world, w, h, rgba); }
    }
    fn prepare(&mut self, stills: usize) -> Vec<Scene> {
        for _ in 0..stills {
            if self.app.kit().full { self.app.kit().clear(); }
            let painter = &self.painter;
            let doors = self.app.stills(|w| painter.has_film(w as u32));
            self.painter.put(std::mem::take(&mut self.app.kit().puts));
            for (id, scene) in doors { let px = if scene.film == warren_core::app::DARK { 1.0 } else { 1.5 }; self.painter.still(id, scene.size, px, scene); }
        }
        let mut scenes = self.app.frame();
        if self.app.kit().full { scenes = self.app.frame(); } // a sheet ran out while drawing: start it again, clean
        self.painter.put(std::mem::take(&mut self.app.kit().puts));
        // the window shows it by its name, which stays the same: that it looks different now has to be said
        for (room, px, scene) in self.app.boards() { self.painter.board(Pic::Board(room), scene.size, px, scene); self.painter.touched = true; }
        scenes
    }
    /// Moves on by `dt` seconds and paints the window. False when only the film is moving.
    pub fn frame(&mut self, dt: f32) -> bool {
        self.time += dt;
        let moving = self.app.tick(dt);
        let scenes = self.prepare(1); self.tidy(&scenes); if moving { self.quiet = 0.0; } else { self.quiet += dt; if self.quiet > 0.3 { self.painter.ready(); } }
        // the same picture as before is still on the window. (Water and film move by themselves.)
        if !std::mem::take(&mut self.painter.touched) && scenes == self.last && scenes.iter().all(|s| stands(s.film)) { return moving; }
        self.last = scenes; self.quiet = 0.0; let scenes = &self.last;
        let Some((s, c)) = &self.surface else { return moving };
        let t = match s.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => { s.configure(&self.painter.device, c); self.painter.touched = true; return true; }
            _ => { self.painter.touched = true; return true; }
        };
        let format = c.format; let was = self.spoilt.load(Ordering::Relaxed);
        let (win, px) = self.app.laid_out(self.win, self.px); self.painter.draw(&t.texture.create_view(&Default::default()), format, win, px, self.time, scenes);
        if self.spoilt.load(Ordering::Relaxed) == was { self.painter.queue.present(t); self.shown += 1; }
        moving
    }
    /// How many pictures have reached the window. None, although frames were asked for: something is wrong with it.
    pub fn shown(&self) -> u32 { self.shown }
    /// For how many seconds nothing has moved and nothing new was painted. A shell that sees this grow can stop asking for frames
    /// until something happens (a touch, an answer, a picture), and look in a few times a second.
    pub fn quiet(&self) -> f32 { self.quiet }
    /// Time goes by and nobody sees it: however long it was, everything that waits for a moment gets its moment.
    pub fn idle(&mut self, dt: f32) { let mut left = dt.min(2.0); while left > 0.0 { self.app.tick(left.min(0.05)); left -= 0.05; } }
    /// What somebody sees who has only the link (`App::shot`): the picture, or a piece of the page. RGBA, or nothing.
pub fn card(&mut self, n: u32) -> Vec<u8> {
        let Some(k) = self.app.shot(n) else { return vec![] };
        // nothing goes out with an empty frame on it
        let gone: Vec<Pic> = k.scene.items.iter().map(|i| i.pic).filter(|p| matches!(p, Pic::Photo(n) if *n < EMOJI) && !self.painter.weigh.contains_key(p)).collect(); if !gone.is_empty() { for p in gone { self.app.lost(p); } return vec![]; }
        self.painter.put(std::mem::take(&mut self.app.kit().puts)); let [w, h] = k.size; let px = self.painter.read(w, h, k.win, w as f32 / k.win[0], 0.0, &[k.scene]); if !k.twice { return px; }
        let row = w as usize * 4; if px.len() != row * h as usize { return vec![]; } let mut out = Vec::with_capacity(px.len() * 4); for r in px.chunks_exact(row) { let wide: Vec<u8> = r.chunks_exact(4).flat_map(|p| [p, p].concat()).collect(); out.extend_from_slice(&wide); out.extend_from_slice(&wide); } out
    }
    /// The system is short of memory, or nobody is looking: everything that is not on the window now is let go.
    pub fn ease(&mut self) {
        let mut keep: std::collections::HashSet<Pic> = self.last.iter().flat_map(|s| s.items.iter().map(|i| i.pic)).collect(); keep.extend(self.app.in_use()); let films: Vec<u32> = self.last.iter().map(|s| s.film).collect();
        let gone: Vec<Pic> = self.painter.weigh.keys().copied().filter(|p| !keep.contains(p)).collect(); for p in gone { self.painter.drop_pic(p); self.app.lost(p); }
        for f in self.painter.drop_films(|f| stands(f) || films.contains(&f)) { self.app.lost_stage(f); } self.app.kit().ty.forget();
    }
    /// Pictures not seen for a while are let go when there are too many, footage as soon as nobody stands in it. The app asks for them again.
    fn tidy(&mut self, scenes: &[Scene]) {
        let now = self.time; for s in scenes { self.staged.insert(s.film, now); for i in &s.items { if i.pic != Pic::None { self.used.insert(i.pic, now); } } }
        let staged = &self.staged; for f in self.painter.drop_films(|f| stands(f) || staged.get(&f).is_some_and(|t| now - t < 10.0)) { self.app.lost_stage(f); }
        let mut sum: u64 = self.painter.weigh.values().sum(); if sum < self.room { return; } for p in self.app.in_use() { self.used.insert(p, now); }
        let mut old: Vec<(Pic, f32)> = self.painter.weigh.keys().map(|p| (*p, self.used.get(p).copied().unwrap_or(0.0))).filter(|p| self.time - p.1 > if sum > self.room * 2 { 1.0 } else { 15.0 }).collect(); old.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (p, _) in old { if sum < self.room * 3 / 4 { break; } sum -= self.painter.weigh.get(&p).copied().unwrap_or(0); self.painter.drop_pic(p); self.app.lost(p); }
    }
    /// The same picture as bytes, with time standing still: for comparing one machine with another.
    pub fn pixels(&mut self) -> (u32, u32, Vec<u8>) { self.shot(Some(0.0)) }
    /// As it is on the window at this moment, the caret and what is chosen of the words with it.
    pub fn moment(&mut self) -> (u32, u32, Vec<u8>) { self.shot(None) }
    fn shot(&mut self, stand: Option<f32>) -> (u32, u32, Vec<u8>) {
        self.app.stand = stand; let scenes = self.prepare(8); self.app.stand = None;
        let (w, h) = ((self.win[0] * self.px).round() as u32, (self.win[1] * self.px).round() as u32);
        let (win, px) = self.app.laid_out(self.win, self.px); (w, h, self.painter.read(w, h, win, px, 0.0, &scenes))
    }
    /// Any scenes as bytes (examples/suits.rs).
    #[cfg(feature = "sheet")] pub fn paint(&mut self, scenes: Vec<Scene>) -> (u32, u32, Vec<u8>) {
        self.painter.put(std::mem::take(&mut self.app.kit().puts)); let (w, h) = ((self.win[0] * self.px).round() as u32, (self.win[1] * self.px).round() as u32); let (win, px) = self.app.laid_out(self.win, self.px); (w, h, self.painter.read(w, h, win, px, 0.0, &scenes))
    }
    pub fn worlds() -> Vec<&'static str> { WORLDS[..PLAIN].iter().map(|w| w.id).collect() }
}
