//! Puts a list of things on the graphics card. Knows nothing about pages, people or screens (host.rs joins the two).
#![forbid(unsafe_code)]
use std::collections::{HashMap, HashSet};
use warren_draw::pen::{BEHIND, FORM, FROST, GLASS, INK, Pic, Put, Quad, Scene, stands};

/// One scene on its way to the card: what it stands on, what it is cut to, and which of the things are its, by the picture they need and the way they are painted (`class`).
type Run = (wgpu::BindGroup, Option<[f32; 4]>, Vec<(Pic, u8, u32, u32)>);
/// Which of the four ways to paint this kind of thing takes: 0 flat colours, 1 letters, 2 pictures, or 3, the large one, for what the room shines on or through.
/// A card makes room in every pixel for the largest thing a shader could turn out to do, so each knows only its own (painter.wgsl, `fs_flat`).
fn class(kind: f32) -> u8 { match kind as i32 { 1 | 2 | 4..=8 | 10 => 3, 3 | 16 => 1, 0 | 12 | 13 | 15 | 17 | 19 => 2, _ => 0 } }
/// The four, for one kind of picture to paint into. An app makes them all at the start: a driver that does not take one of them says so before there is a window to leave empty.
/// In a browser, where somebody waits for the first picture, the large one is made in a quiet moment after it, or when there is something to paint with it (`ready`).
struct Pipes { format: wgpu::TextureFormat, ways: Vec<wgpu::RenderPipeline> }
const WAYS: [[&str; 2]; 4] = [["vs_plain", "fs_flat"], ["vs_plain", "fs_words"], ["vs_plain", "fs_pics"], ["vs", "fs"]];

struct Film { size: [u32; 2], format: wgpu::TextureFormat, sharp: wgpu::Texture, steps: Vec<(wgpu::TextureView, wgpu::BindGroup)>, views: [wgpu::TextureView; 4], fresh: bool }

pub struct Painter {
    pub device: wgpu::Device, pub queue: wgpu::Queue, pipes: Vec<Pipes>, code: wgpu::ShaderModule, blur: wgpu::RenderPipeline,
    g_room: wgpu::BindGroupLayout, g_pic: wgpu::BindGroupLayout, g_blur: wgpu::BindGroupLayout, smp: wgpu::Sampler,
    ink: wgpu::Texture, /// letters with depth and light (gold, neon, foil). Large, and most people never open a page that has them: made when the first one is
    form: Option<wgpu::Texture>, g_sheets: wgpu::BindGroupLayout, sheets: wgpu::BindGroup, films: HashMap<u32, Film>, boards: HashMap<Pic, wgpu::Texture>, /// what the clips that play now play into
    reels: HashMap<Pic, wgpu::Texture>, /// photos of which a part is here (`picture_part`)
    coming: HashMap<Pic, wgpu::Texture>, pics: HashMap<Pic, wgpu::BindGroup>, /// those nothing shows through, anywhere
    solid: HashSet<Pic>, none: wgpu::BindGroup, /// bytes each picture takes up here
    pub weigh: HashMap<Pic, u64>, /// how many things were painted since somebody set this back, and how many times over what they were painted into (examples/cost.rs)
    pub work: [f32; 2], /// something changed that the list of things to paint does not say
    pub touched: bool,
}

const SOFT: wgpu::TextureFormat = wgpu::TextureFormat::Rgb10a2Unorm; // ten bits: a dark room blurred in eight shows steps
pub const STILL: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
fn tex(i: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, count: None, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false } }
}
fn uniform(i: u32) -> wgpu::BindGroupLayoutEntry { wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, count: None, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None } } }
fn sampler(i: u32) -> wgpu::BindGroupLayoutEntry { wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, count: None, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering) } }
/// A picture half as large each way, every pixel the mean of four. Photos come while somebody scrolls, and nothing else happens while one is made smaller: so it goes by whole
/// rows, which a processor does many pixels of at once.
fn halved(px: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1)); let mut n = vec![0u8; nw * nh * 4]; let row = |y: usize| &px[y.min(h - 1) * w * 4..][..w * 4];
    for (y, out) in n.chunks_exact_mut(nw * 4).enumerate() {
        let (a, b) = (row(y * 2), row(y * 2 + 1)); if w == 1 { for c in 0..4 { out[c] = ((a[c] as u32 * 2 + b[c] as u32 * 2 + 2) / 4) as u8; } continue; }
        for ((o, a), b) in out.chunks_exact_mut(4).zip(a.chunks_exact(8)).zip(b.chunks_exact(8)) { for c in 0..4 { o[c] = ((a[c] as u16 + a[c + 4] as u16 + b[c] as u16 + b[c + 4] as u16 + 2) / 4) as u8; } }
    }
    n
}
// boxes of whole pixels: the first and the last across and down
fn both(a: [f32; 4], b: [f32; 4]) -> [f32; 4] { [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])] }
fn none(r: &[f32; 4]) -> bool { r[0] > r[2] || r[1] > r[3] }
fn area(r: &[f32; 4]) -> f32 { (r[2] - r[0] + 1.0) * (r[3] - r[1] + 1.0) }
/// What is left of `parts` without `o`. One that goes to pieces by it does so only when `worth` pixels are saved, and never into many.
fn without(parts: &mut Vec<[f32; 4]>, o: [f32; 4], worth: f32) {
    let mut n = 0; while n < parts.len() {
        let p = parts[n]; let c = both(p, o); if none(&c) { n += 1; continue; }
        let mut rest = [[p[0], p[1], p[2], c[1] - 1.0], [p[0], c[3] + 1.0, p[2], p[3]], [p[0], c[1], c[0] - 1.0, c[3]], [c[2] + 1.0, c[1], p[2], c[3]]].into_iter().filter(|r| !none(r)); let Some(one) = rest.next() else { parts.swap_remove(n); continue };
        let more = rest.clone().count(); if more > 0 && (area(&c) < worth || parts.len() + more > 8) { n += 1; continue; } parts[n] = one; parts.extend(rest); n += 1;
    }
}
/// The middles of pixels a hard cut lets through: `step` counts its own edge in.
fn whole_clip(r: [f32; 4], k: [f32; 2]) -> [f32; 4] { [(r[0] * k[0] - 0.49).ceil(), (r[1] * k[1] - 0.49).ceil(), (r[2] * k[0] - 0.51).floor(), (r[3] * k[1] - 0.51).floor()] }
fn view(t: &wgpu::Texture) -> wgpu::TextureView { t.create_view(&Default::default()) }

impl Painter {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat) -> Painter {
        let layout = |e: &[wgpu::BindGroupLayoutEntry]| device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: e });
        let g_room = layout(&[uniform(0), sampler(1), tex(2), tex(3), tex(4), tex(5)]);
        let g_sheets = layout(&[tex(0), tex(1)]);
        let g_pic = layout(&[tex(0)]);
        let g_blur = layout(&[uniform(0), sampler(1), tex(2)]);
        let smp = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::MipmapFilterMode::Linear, ..Default::default() });
        let blank = |size: [u32; 2], f, usage| device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: f, usage, view_formats: &[], texture_binding_view_dimension: None });
        let sheet = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        let ink = blank([INK, INK], wgpu::TextureFormat::R8Unorm, sheet);
        let sheets = Self::sheets(&device, &g_sheets, &ink, &blank([1, 1], wgpu::TextureFormat::Rgba16Float, sheet));
        let none = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &g_pic, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view(&blank([1, 1], STILL, sheet))) }] });
        let read = |code: &str| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(code.into()) }); let code = read(include_str!("painter.wgsl"));
        let mut pipes = vec![]; for f in [format, STILL] { if !pipes.iter().any(|p: &Pipes| p.format == f) { pipes.push(Pipes { format: f, ways: WAYS[..if cfg!(target_arch = "wasm32") { 3 } else { 4 }].iter().map(|w| Self::pipeline(&device, &[&g_room, &g_sheets, &g_pic], &code, *w, f, true)).collect() }); } }
        let blur = Self::pipeline(&device, &[&g_blur], &read(include_str!("blur.wgsl")), ["vs", "fs"], SOFT, false);
        Painter { pipes, code, blur, solid: HashSet::new(), g_room, g_pic, g_blur, smp, ink, form: None, g_sheets, sheets, films: HashMap::new(), reels: HashMap::new(), coming: HashMap::new(), boards: HashMap::new(), pics: HashMap::new(), none, weigh: HashMap::new(), work: [0.0; 2], touched: true, device, queue }
    }

    fn sheets(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, ink: &wgpu::Texture, form: &wgpu::Texture) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view(ink)) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view(form)) }] })
    }
    /// The rest of the ways to paint, if they are not there yet.
    pub fn ready(&mut self) { for k in 0..self.pipes.len() { while let Some(w) = WAYS.get(self.pipes[k].ways.len()) { let p = Self::pipeline(&self.device, &[&self.g_room, &self.g_sheets, &self.g_pic], &self.code, *w, self.pipes[k].format, true); self.pipes[k].ways.push(p); } } }
    fn pipeline(device: &wgpu::Device, groups: &[&wgpu::BindGroupLayout], module: &wgpu::ShaderModule, [vs, fs]: [&str; 2], format: wgpu::TextureFormat, things: bool) -> wgpu::RenderPipeline {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &groups.iter().map(|g| Some(*g)).collect::<Vec<_>>(), immediate_size: 0 });
        let attrs: Vec<_> = (0..6).map(|i| wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: i * 16, shader_location: i as u32 }).collect();
        let buffer = [Some(wgpu::VertexBufferLayout { array_stride: 96, step_mode: wgpu::VertexStepMode::Instance, attributes: &attrs })];
        let blend = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None, layout: Some(&layout), primitive: Default::default(), depth_stencil: None, multisample: Default::default(), multiview_mask: None, cache: None,
            vertex: wgpu::VertexState { module, entry_point: Some(vs), compilation_options: Default::default(), buffers: if things { &buffer } else { &[] } },
            fragment: Some(wgpu::FragmentState { module, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format, blend: things.then_some(blend), write_mask: wgpu::ColorWrites::ALL })] }),
        })
    }

    fn blank(&self, size: [u32; 2], format: wgpu::TextureFormat, mips: u32, more: wgpu::TextureUsages) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: mips, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | more, view_formats: &[], texture_binding_view_dimension: None })
    }
    fn fill(&self, t: &wgpu::Texture, mip: u32, at: [u32; 2], size: [u32; 2], bytes: &[u8], row: u32) {
        self.queue.write_texture(wgpu::TexelCopyTextureInfo { texture: t, mip_level: mip, origin: wgpu::Origin3d { x: at[0], y: at[1], z: 0 }, aspect: wgpu::TextureAspect::All }, bytes, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None }, wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 });
    }

    pub fn put(&mut self, puts: Vec<Put>) {
        if puts.iter().any(|p| !p.early()) { self.touched = true; }
        for p in puts {
            match p {
                Put::Ink { x, y, w, h, px, .. } => self.fill(&self.ink, 0, [x, y], [w, h], &px, w),
                Put::Form { x, y, w, h, px, .. } => {
                    if self.form.is_none() { let f = self.blank([FORM, FORM], wgpu::TextureFormat::Rgba16Float, 1, wgpu::TextureUsages::empty()); self.sheets = Self::sheets(&self.device, &self.g_sheets, &self.ink, &f); self.form = Some(f); }
                    if let Some(f) = &self.form { self.fill(f, 0, [x, y], [w, h], bytemuck::cast_slice(&px), w * 8); }
                }
            }
        }
    }

    /// A photo, with smaller copies of itself so a face in the strip does not sparkle.
    pub fn picture(&mut self, id: Pic, w: u32, h: u32, rgba: &[u8]) {
        self.reels.remove(&id);
        let mips = 32 - w.max(h).leading_zeros();
        let t = self.blank([w, h], STILL, mips, wgpu::TextureUsages::empty());
        self.fill(&t, 0, [0, 0], [w, h], rgba, w * 4);
        let (mut px, mut lw, mut lh) = (vec![], w as usize, h as usize);
        for l in 1..mips { let n = halved(if l == 1 { rgba } else { &px }, lw, lh); (lw, lh) = ((lw / 2).max(1), (lh / 2).max(1)); self.fill(&t, l, [0, 0], [lw as u32, lh as u32], &n, lw as u32 * 4); px = n; }
        self.bind_pic(id, &t); self.weigh.insert(id, w as u64 * h as u64 * 16 / 3); if rgba.chunks(4096).all(|c| c.chunks_exact(4).fold(255, |a, p| a & p[3]) == 255) { self.solid.insert(id); }
    }
    /// The same, made ready beside the window (web/site/unpack.js) and handed over a piece at a time, as one large photo takes the card longer than a frame has. `px` are whole
    /// rows of the picture followed by every smaller one, each half as large, down to a single pixel; `from`: where in all of that they lie. True once all of it is there.
    pub fn picture_part(&mut self, id: Pic, w: u32, h: u32, from: usize, px: &[u8], solid: bool) -> bool {
        let mips = 32 - w.max(h).leading_zeros(); if from == 0 { let t = self.blank([w, h], STILL, mips, wgpu::TextureUsages::empty()); self.coming.insert(id, t); }
        let Some(t) = self.coming.get(&id).cloned() else { return false }; let (mut at, mut start) = (from, 0);
        for l in 0..mips {
            let s = [(w >> l).max(1), (h >> l).max(1)]; let row = s[0] as usize * 4; let end = start + row * s[1] as usize; let left = &px[(at - from).min(px.len())..];
            if at < end { let y = (at - start) / row; let rows = (left.len() / row).min(s[1] as usize - y); if rows > 0 { self.fill(&t, l, [0, y as u32], [s[0], rows as u32], &left[..rows * row], row as u32); at += rows * row; } if at < end { return false; } } start = end;
        }
        self.coming.remove(&id); self.reels.remove(&id); self.bind_pic(id, &t); self.weigh.insert(id, w as u64 * h as u64 * 16 / 3); if solid { self.solid.insert(id); } true
    }
    /// What a clip plays into, in the place of the still that hung there: made again when it has another size. Fill it, then say `reel_ready`.
    pub fn reel(&mut self, id: Pic, w: u32, h: u32, format: wgpu::TextureFormat) -> &wgpu::Texture {
        if self.reels.get(&id).is_none_or(|t| t.width() != w || t.height() != h || t.format() != format) { let t = self.blank([w, h], format, 1, wgpu::TextureUsages::RENDER_ATTACHMENT); self.bind_pic(id, &t); self.weigh.insert(id, w as u64 * h as u64 * 4); self.reels.insert(id, t); }
        &self.reels[&id]
    }
    pub fn reel_ready(&mut self) { self.touched = true; }
    /// The next picture of a clip: the last one it gave stays when it stops.
    pub fn moving(&mut self, id: Pic, w: u32, h: u32, px: &[u8], row: u32, format: wgpu::TextureFormat) { self.reel(id, w, h, format); self.fill(&self.reels[&id], 0, [0, 0], [w, h], px, row); self.reel_ready(); }
    /// Lets go of a picture.
    pub fn drop_pic(&mut self, id: Pic) { self.solid.remove(&id); self.reels.remove(&id); self.coming.remove(&id); self.pics.remove(&id); self.boards.remove(&id); self.weigh.remove(&id); }
    /// Lets go of the footage `keep` does not want, and says whose it was.
    pub fn drop_films(&mut self, keep: impl Fn(u32) -> bool) -> Vec<u32> { let gone: Vec<u32> = self.films.keys().copied().filter(|f| !keep(*f)).collect(); for f in &gone { self.films.remove(f); } gone }
    fn bind_pic(&mut self, id: Pic, t: &wgpu::Texture) {
        self.touched = true; self.solid.remove(&id);
        let g = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.g_pic, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view(t)) }] });
        self.pics.insert(id, g);
    }

    /// The texture a room's footage goes into; made again when the clip has another size. Fill it, then call `film_ready`.
    pub fn film(&mut self, id: u32, w: u32, h: u32, format: wgpu::TextureFormat) -> &wgpu::Texture {
        if self.films.get(&id).is_none_or(|f| f.size != [w, h] || f.format != format) { let f = self.stage(w, h, format); self.films.insert(id, f); }
        &self.films[&id].sharp
    }
    pub fn film_ready(&mut self, id: u32) { if let Some(f) = self.films.get_mut(&id) { f.fresh = true; self.touched = true; } }
    pub fn film_bytes(&mut self, id: u32, w: u32, h: u32, px: &[u8], row: u32, format: wgpu::TextureFormat) { self.film(id, w, h, format); self.fill(&self.films[&id].sharp, 0, [0, 0], [w, h], px, row); self.film_ready(id); }
    pub fn has_film(&self, id: u32) -> bool { self.films.contains_key(&id) }

    fn stage(&self, w: u32, h: u32, format: wgpu::TextureFormat) -> Film {
        let target = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let sharp = self.blank([w, h], format, 1, target);
        let small = |d: u32| [(w / d).max(8), (h / d).max(8)];
        // shrink by 2 each time; the last two are then blurred both ways
        let plan: Vec<([u32; 2], usize, [f32; 2])> = vec![(small(2), 0, [0.0; 2]), (small(4), 1, [0.0; 2]), (small(8), 2, [0.0; 2]), (small(8), 3, [1.35, 0.0]), (small(8), 4, [0.0, 1.35]), (small(16), 5, [0.0; 2]), (small(16), 6, [2.7, 0.0]), (small(16), 7, [0.0, 2.7])];
        let mut all = vec![view(&sharp)];
        let mut steps = vec![];
        for (size, from, dir) in plan {
            let s = self.blank(size, SOFT, 1, target);
            let shrink = dir == [0.0; 2];
            let u = self.uniform(&[dir[0] / size[0] as f32, dir[1] / size[1] as f32, f32::from(shrink), 0.0]);
            let g = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.g_blur, entries: &[wgpu::BindGroupEntry { binding: 0, resource: u.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.smp) }, wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&all[from]) }] });
            steps.push((view(&s), g));
            all.push(view(&s));
        }
        let pick = |i: usize| all[i].clone();
        Film { size: [w, h], format, sharp, views: [pick(0), pick(2), pick(5), pick(8)], steps, fresh: true }
    }
    fn uniform(&self, v: &[f32]) -> wgpu::Buffer {
        let b = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: v.len() as u64 * 4, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        self.queue.write_buffer(&b, 0, bytemuck::cast_slice(v));
        b
    }

    /// Paints rooms side by side into `target`, `win` points large.
    pub fn draw(&mut self, target: &wgpu::TextureView, format: wgpu::TextureFormat, win: [f32; 2], px: f32, time: f32, scenes: &[Scene]) {
        // what lies behind ground glass is painted first, small, and blurred like footage
        let panes: Vec<usize> = (0..scenes.len()).filter(|k| scenes[*k].film == BEHIND && scenes[*k].items.iter().any(|i| i.quad.a[0] == FROST)).collect(); 
        // (each has a picture of its own, and one without glass has none: a picture that is read while it is painted ends everything)
        let film = |k: usize| panes.iter().position(|p| *p == k).map_or(u32::MAX, |p| BEHIND - p.min(62) as u32);
        let half = (px / 2.0).clamp(0.5, 1.5); for k in &panes { let s = scenes[*k].size; self.film(film(*k), ((s[0] * half).round() as u32).max(8), ((s[1] * half).round() as u32).max(8), STILL); }
        let mut enc = self.device.create_command_encoder(&Default::default());
        for s in scenes { if s.film == u32::MAX || !stands(s.film) { self.soften(&mut enc, s.film); } }
        let mut quads: Vec<Quad> = vec![]; let mut all: Vec<Vec<Run>> = vec![]; let mut work = [0.0; 2];
        for k in &panes { let o = &scenes[*k]; let see = self.seen(&scenes[..*k], o.at, o.size, half, &mut work); let runs = scenes[..*k].iter().enumerate().filter_map(|(n, s)| self.lay(&mut quads, s, &see[n], film(n), [s.at[0] - o.at[0], s.at[1] - o.at[1]], o.size, half, time)).collect(); all.push(runs); }
        let see = self.seen(scenes, [0.0; 2], win, px, &mut work); for n in 0..2 { self.work[n] += work[n]; } all.push(scenes.iter().enumerate().filter_map(|(n, s)| self.lay(&mut quads, s, &see[n], film(n), s.at, win, px, time)).collect());
        if all.iter().flatten().any(|r| r.2.iter().any(|p| p.1 == 3)) { self.ready(); }
        if quads.is_empty() { self.queue.submit([enc.finish()]); return; }
        let vb = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: quads.len() as u64 * 96, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        // SAFETY: Quad is repr(C), 24 plain floats, no padding
        self.queue.write_buffer(&vb, 0, bytemuck::cast_slice(&quads));
        for (n, runs) in all.iter().enumerate() {
            let pane = panes.get(n).map(|k| (film(*k), scenes[*k].size)); let sharp = pane.and_then(|(f, _)| self.films.get(&f)).map(|f| view(&f.sharp)); let (to, win, px, format) = match (&sharp, pane) { (Some(v), Some((_, s))) => (v, s, half, STILL), _ => (target, win, px, format) };
            {
                let none = if scenes.first().is_some_and(|s| s.film == GLASS) { wgpu::Color::TRANSPARENT } else { wgpu::Color::BLACK };
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(none), store: wgpu::StoreOp::Store } })], ..Default::default() });
                let pipes = self.pipes.iter().find(|p| p.format == format).unwrap_or(&self.pipes[0]); let mut now = 9;
                pass.set_bind_group(1, &self.sheets, &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                let full = [(win[0] * px).round() as u32, (win[1] * px).round() as u32];
                for (g, cut, parts) in runs {
                    let c = cut.unwrap_or([0.0, 0.0, win[0], win[1]]).map(|v| (v * px).round().max(0.0) as u32);
                    let (x, y) = (c[0].min(full[0]), c[1].min(full[1]));
                    let (w, h) = (c[2].min(full[0]).saturating_sub(x), c[3].min(full[1]).saturating_sub(y));
                    if w == 0 || h == 0 { continue; }
                    pass.set_scissor_rect(x, y, w, h);
                    pass.set_bind_group(0, g, &[]);
                    for (pic, way, a, b) in parts { if *way != now { now = *way; pass.set_pipeline(&pipes.ways[now as usize]); } pass.set_bind_group(2, self.pics.get(pic).unwrap_or(&self.none), &[]); pass.draw(0..6, *a..*b); }
                }
            }
            if let Some((f, _)) = pane { if let Some(f) = self.films.get_mut(&f) { f.fresh = true; } self.soften(&mut enc, f); }
        }
        self.queue.submit([enc.finish()]);
    }
    /// New footage is blurred, step by step.
    fn soften(&mut self, enc: &mut wgpu::CommandEncoder, film: u32) {
        let Some(f) = self.films.get_mut(&film).filter(|f| f.fresh) else { return }; f.fresh = false;
        for (to, g) in &f.steps {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })], ..Default::default() });
            pass.set_pipeline(&self.blur); pass.set_bind_group(0, g, &[]); pass.draw(0..3, 0..1);
        }
    }
    /// What can be seen of the things in these scenes, painted in a window that begins at `from`: for each scene which thing, and what it is cut to. Nothing of one that lies outside,
    /// or under something nobody sees through; and one that is hidden in its middle is painted as the frame round that. A wall lies on the paper of the app, a photo on the colour
    /// that stood there before it came, a window of 2008 on its own shadow: painting what is under them was half of all the work.
    fn seen(&self, scenes: &[Scene], from: [f32; 2], win: [f32; 2], px: f32, work: &mut [f32; 2]) -> Vec<Vec<(usize, [f32; 4])>> {
        // counted in the middles of pixels, which is where the card looks: from the first one to the last
        let full = win.map(|v| (v * px).round().max(1.0)); let k = [full[0] / win[0], full[1] / win[1]]; let mut over: Vec<[f32; 4]> = vec![]; const EVEN: f32 = 0.003; // (as even as edges are after a few sums)
        let whole = |r: [f32; 4]| [(r[0] * k[0] - EVEN).ceil(), (r[1] * k[1] - EVEN).ceil(), (r[2] * k[0] + EVEN).floor() - 1.0, (r[3] * k[1] + EVEN).floor() - 1.0]; let touched = |r: [f32; 4]| [(r[0] * k[0]).floor() - 1.0, (r[1] * k[1]).floor() - 1.0, (r[2] * k[0]).ceil(), (r[3] * k[1]).ceil()];
        let window = [0.0, 0.0, full[0] - 1.0, full[1] - 1.0]; let all = full[0] * full[1]; let mut left: Vec<[f32; 4]> = vec![];
        let mut seen: Vec<Vec<(usize, [f32; 4])>> = scenes.iter().rev().map(|s| {
            let at = [s.at[0] - from[0], s.at[1] - from[1]]; let off = |r: [f32; 4]| [r[0] + at[0], r[1] + at[1], r[2] + at[0], r[3] + at[1]]; let cut = s.cut.map(|c| [c[0] - from[0], c[1] - from[1], c[2] - from[0], c[3] - from[1]]); let mut v = Vec::with_capacity(s.items.len());
            for (n, i) in s.items.iter().enumerate().rev() {
                let q = &i.quad; let kind = q.a[0] as i32; if i.pic != Pic::None && !self.pics.contains_key(&i.pic) { continue; }
                // (`d` smaller on every side; a box with round corners has one with square ones in it, 0.293 of their radius smaller)
                let lies = |d: f32| off([q.a[1] - q.b[0] + d, q.a[2] - q.b[1] + d, q.a[1] + q.b[0] - d, q.a[2] + q.b[1] - d]); let even = q.a[3] == 0.0;
                let (r, clip) = if kind == 0 { (off([0.0, 0.0, s.size[0], s.size[1]]), window) } else { let far = if matches!(kind, 1 | 2 | 8) { 70.0 } else { 0.0 }; (if even { lies(-far) } else { let (n, c) = (q.a[3].sin().abs(), q.a[3].cos().abs()); let h = [q.b[0] * c + q.b[1] * n + far, q.b[0] * n + q.b[1] * c + far]; off([q.a[1] - h[0], q.a[2] - h[1], q.a[1] + h[0], q.a[2] + h[1]]) }, touched(off(q.clip))) };
                let mut first = both(both(touched(r), clip), window); if let Some(c) = cut { first = both(first, touched(c)); } if none(&first) { continue; } left.clear(); left.push(first);
                // a line round something has nothing in it
                if kind == 11 && even && q.m[0] > 0.0 { without(&mut left, whole(lies(q.m[0] + 0.293 * (q.b[2] - q.m[0]).max(0.0))), all * 0.005); }
                for o in over.iter().rev() { without(&mut left, *o, all * 0.005); if left.is_empty() { break; } }
                if left.is_empty() { continue; }
                // a soft cut (what is lit, and letters of the app) is not moved: it fades
                if kind <= 10 { left.clear(); left.push(first); }
                for p in &left { let mut c = q.clip; for n in 0..4 { if p[n] != first[n] { let d = n % 2; c[n] = (p[n] + if n < 2 { 0.25 } else { 0.75 }) / k[d] - at[d]; } } v.push((n, c)); work[0] += 1.0; work[1] += area(p) / all; }
                let solid = kind == 0 || even && q.b[3] >= 1.0 && match kind { 11 => q.m[0] == 0.0 && q.m[2] == 0.0 && q.tint[3] >= 1.0, 12 | 17 => self.solid.contains(&i.pic), 13 => q.m[3] < 0.5 && self.solid.contains(&i.pic), 14 | 19 => true, _ => false };
                if solid && over.len() < 24 { let mut o = both(whole(if kind == 0 { r } else { lies(0.293 * q.b[2].max(0.0)) }), window); if kind != 0 { o = both(o, whole_clip(off(q.clip), k)); } if let Some(c) = cut { o = both(o, whole(c)); } if !none(&o) && area(&o) > all * 0.01 { over.push(o); } }
            }
            v.reverse(); v
        }).collect(); seen.reverse(); seen
    }
    /// One scene, ready to be painted at `at` in a window `win` points large: where its things are among all of them. `behind`: what it stands on when that is what was painted before it; `see`: what can be seen of each (`seen`).
    #[allow(clippy::too_many_arguments)]
    fn lay(&self, quads: &mut Vec<Quad>, s: &Scene, see: &[(usize, [f32; 4])], behind: u32, at: [f32; 2], win: [f32; 2], px: f32, time: f32) -> Option<Run> {
        let f = self.films.get(&if s.film == BEHIND { behind } else { s.film }).or_else(|| self.films.get(&u32::MAX))?;
        let (fw, fh) = (f.size[0] as f32, f.size[1] as f32);
        let k = (s.size[0] / fw).max(s.size[1] / fh);
        let part = [s.size[0] / (fw * k), s.size[1] / (fh * k)];
        let u = self.uniform(&[s.size[0], s.size[1], px, time, part[0] / s.size[0], part[1] / s.size[1], (1.0 - part[0]) * s.focus, (1.0 - part[1]) * 0.5, s.grade[0], s.grade[1], s.grade[2], s.grade[3], at[0], at[1], win[0], win[1]]);
        let mut e = vec![wgpu::BindGroupEntry { binding: 0, resource: u.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.smp) }];
        e.extend(f.views.iter().enumerate().map(|(i, v)| wgpu::BindGroupEntry { binding: i as u32 + 2, resource: wgpu::BindingResource::TextureView(v) }));
        let g = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.g_room, entries: &e });
        let mut parts: Vec<(Pic, u8, u32, u32)> = vec![];
        for (i, clip) in see.iter().map(|(n, c)| (&s.items[*n], *c)) {
            let n = quads.len() as u32; let way = class(i.quad.a[0]);
            quads.push(Quad { clip, ..i.quad });
            // things without a picture can ride along with whichever one is bound, and one with a picture takes along those without that came before it
            match parts.last_mut() { Some(p) if p.1 == way && (i.pic == Pic::None || p.0 == i.pic || p.0 == Pic::None) => { p.3 = n + 1; if p.0 == Pic::None { p.0 = i.pic; } } _ => parts.push((i.pic, way, n, n + 1)) }
        }
        let off = [at[0] - s.at[0], at[1] - s.at[1]]; Some((g, s.cut.map(|c| [c[0] + off[0], c[1] + off[1], c[2] + off[0], c[3] + off[1]]), parts))
    }

    /// Paints a page of an older web once, at the density it was made for; the window then shows that picture until something in it changes.
    pub fn board(&mut self, id: Pic, size: [f32; 2], px: f32, scene: Scene) {
        let dim = [((size[0] * px).round() as u32).max(1), ((size[1] * px).round() as u32).max(1)];
        let t = match self.boards.get(&id) { Some(t) if t.width() == dim[0] && t.height() == dim[1] => t.clone(), _ => {
            let t = self.blank(dim, STILL, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
            self.bind_pic(id, &t); self.weigh.insert(id, dim[0] as u64 * dim[1] as u64 * 4); self.boards.insert(id, t.clone()); t
        } };
        if scene.film == GLASS { self.solid.remove(&id); } else { self.solid.insert(id); }
        self.draw(&view(&t), STILL, size, px, 0.0, &[scene]);
    }

    /// Paints a room into a picture other rooms can show: the doors, and later the link preview.
    pub fn still(&mut self, id: u32, size: [f32; 2], px: f32, scene: Scene) {
        let t = self.blank([(size[0] * px).round() as u32, (size[1] * px).round() as u32], STILL, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let whole = scene.film != GLASS; self.draw(&view(&t), STILL, size, px, 0.0, &[scene]);
        self.bind_pic(Pic::Still(id), &t); if whole { self.solid.insert(Pic::Still(id)); } self.weigh.insert(Pic::Still(id), t.width() as u64 * t.height() as u64 * 4);
    }

    /// The painted pixels, for comparing machines (native only).
    pub fn read(&mut self, w: u32, h: u32, win: [f32; 2], px: f32, time: f32, scenes: &[Scene]) -> Vec<u8> {
        let t = self.blank([w, h], STILL, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        self.draw(&view(&t), STILL, win, px, time, scenes);
        let row = (w * 4).div_ceil(256) * 256;
        let b = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(t.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &b, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
        self.queue.submit([enc.finish()]);
        b.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let Ok(data) = b.slice(..).get_mapped_range() else { return vec![] };
        data.chunks(row as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Numbers that look like chance and are the same every time.
    struct Dice(u32); impl Dice { fn to(&mut self, n: u32) -> u32 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); (self.0 >> 8) % n } fn cut(&mut self, n: u32) -> [f32; 4] { let (x, y) = (self.to(n), self.to(n)); [x, y, x + self.to(n - x), y + self.to(n - y)].map(|v| v as f32) } }
    #[test] fn what_is_left_is_all_that_is_seen_and_nothing_twice() {
        let mut d = Dice(7); let mut frames = 0; for round in 0..400 {
            let first = d.cut(40); let over: Vec<[f32; 4]> = (0..1 + round % 6).map(|_| d.cut(40)).collect(); let mut parts = vec![first]; for o in &over { without(&mut parts, *o, 0.0); } frames += usize::from(parts.len() > 1); assert!(parts.len() <= 8);
            let on = |r: &[f32; 4], x: f32, y: f32| x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3];
            for y in 0..40 { for x in 0..40 { let (x, y) = (x as f32, y as f32); let n = parts.iter().filter(|p| on(p, x, y)).count(); let hidden = over.iter().any(|o| on(o, x, y)); assert!(n <= 1, "painted twice at {x},{y}"); if on(&first, x, y) { assert!(n == 1 || hidden, "a hole at {x},{y}"); } else { assert_eq!(n, 0); } } }
        } assert!(frames > 100);
        // nothing goes to pieces for a few pixels
        let mut parts = vec![[0.0, 0.0, 99.0, 99.0]]; without(&mut parts, [10.0, 10.0, 19.0, 19.0], 101.0); assert_eq!(parts, [[0.0, 0.0, 99.0, 99.0]]); without(&mut parts, [10.0, 10.0, 19.0, 19.0], 100.0); assert_eq!((parts.len(), parts.iter().map(area).sum::<f32>()), (4, 9900.0)); without(&mut parts, [0.0, 0.0, 99.0, 99.0], 1e9); assert!(parts.is_empty());
    }
    #[test] fn a_picture_half_as_large_is_the_mean_of_every_four() {
        let mut d = Dice(3); for (w, h) in [(37usize, 5usize), (1, 9), (6, 1), (1, 1), (2, 3), (64, 48)] {
            let px: Vec<u8> = (0..w * h * 4).map(|_| d.to(256) as u8).collect(); let (nw, nh) = ((w / 2).max(1), (h / 2).max(1)); let at = |x: usize, y: usize, c: usize| px[(y.min(h - 1) * w + x.min(w - 1)) * 4 + c] as u32;
            let want: Vec<u8> = (0..nw * nh * 4).map(|i| { let (x, y, c) = (i / 4 % nw * 2, i / 4 / nw * 2, i % 4); ((at(x, y, c) + at(x + 1, y, c) + at(x, y + 1, c) + at(x + 1, y + 1, c) + 2) / 4) as u8 }).collect(); assert!(halved(&px, w, h) == want, "{w} x {h}");
        }
    }
}
