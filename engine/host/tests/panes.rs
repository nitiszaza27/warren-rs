//! Ground glass, on this machine's own graphics card: whatever lies over whatever, the card takes it. (A command it does not take ends the app.)
use warren_core::pen::{BEHIND, FROST, Item, Pic, Quad, Scene};
use warren_paint::{Painter, STILL};
use warren_host::instance;

const WIN: [f32; 2] = [390.0, 844.0];
fn scene(frost: bool) -> Scene {
    let quad = Quad { a: [if frost { FROST } else { 0.0 }, 0.0, 195.0, 40.0], b: [195.0, 40.0, 0.0, 1.0], tint: [1.0; 4], m: [1.0, 0.0, 0.0, 0.0], rect: [0.0; 4], clip: [-1e6, -1e6, 1e6, 1e6] };
    Scene { film: BEHIND, at: [0.0; 2], size: WIN, grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items: vec![Item { quad, pic: Pic::None }] }
}
/// What the card says about these, painted over each other. None: it took them.
fn says(frost: &[bool]) -> Option<String> {
    pollster::block_on(async {
        let i = instance(wgpu::Backends::all()); let a = i.request_adapter(&Default::default()).await.ok()?; let (d, q) = a.request_device(&Default::default()).await.expect("a card");
        let mut p = Painter::new(d, q, STILL); p.film_bytes(u32::MAX, 8, 8, &[[14u8, 14, 17, 255]; 64].concat(), 32, STILL); let watch = p.device.push_error_scope(wgpu::ErrorFilter::Validation);
        p.read(390, 844, WIN, 1.0, 0.0, &frost.iter().map(|f| scene(*f)).collect::<Vec<_>>()); watch.pop().await.map(|e| e.to_string())
    })
}
/// A screen without glass under one that has some: a chat dressed in a year, and the page of a person that slides over it.
#[test] fn a_screen_without_glass_may_lie_under_one_with_it() { for (n, order) in [vec![true], vec![false], vec![false, true], vec![true, false], vec![false, false, true, false, true]].iter().enumerate() { assert_eq!(says(order), None, "{n}: {order:?}"); } }
/// Two screens, a sheet, a menu, a talk's strip and somebody's words may all be there at once.
#[test] fn as_many_panes_as_there_are() { for n in [2, 7, 8, 12] { assert_eq!(says(&vec![true; n]), None, "{n} panes"); } }
/// And if there is ever another command it does not take: that picture is left out, the next one is painted, and the app goes on.
#[test] fn a_refused_command_does_not_end_the_app() {
    let h = pollster::block_on(async { let i = instance(wgpu::Backends::all()); warren_host::Host::new(i, None, serde_json::from_str(include_str!("../../house.json")).expect("the sample"), 390.0, 844.0, 1.0).await }).expect("a card");
    let heard = std::sync::Arc::new(std::sync::Mutex::new(vec![])); let to = heard.clone(); h.forgive(move |e| to.lock().expect("alone").push(e.to_string()));
    let _ = h.painter.device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: 0, height: 1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: STILL, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[], texture_binding_view_dimension: None });
    assert_eq!(heard.lock().expect("alone").len(), 1); assert!(!h.gone(), "the card is still there");
}
