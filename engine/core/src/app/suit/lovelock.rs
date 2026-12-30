//! love lock: a chain from one side to the other, and the lock two people hung on it, with both their names written on it, as on the railing of a bridge.
use super::*;

const INK: u32 = 0x2a1446;
const SILVER: [u32; 4] = [0xffffff, 0xeae4f6, 0xcfc4e6, 0xf3eefb];
const VIOLET: [u32; 4] = [0xeed9ff, 0xd3b0fa, 0xb98dee, 0xdcc0ff];
fn three(c: u32) -> [f32; 3] { let c = hex(c); [c[0], c[1], c[2]] }
pub struct LoveLock;
impl Cut for LoveLock {
    fn least(&self) -> &'static Least { &Least { id: "lovelock", called: "love lock", page: [""; 2], paper: 0xf4edfc, ink: INK, accent: 0xb98dee, letters: "marker", cloth: Some(("era/w_lovelock.jpg", [420.0, 420.0])) } }
    fn cloth(&self, _: &App, s: &Suit) -> Cloth { let i = three(INK); Cloth { tone: Tone { paper: s.dye(0xf4edfc), ink: i, soft: [0.36, 0.27, 0.47], line: [i[0], i[1], i[2], 0.2], lift: s.dye(0xe5d8f6) }, accent: s.dye(0xc9a2f4), mine: i, theirs: i, face: Some("thai-400"), size: 15.0, pad: [14.0, 9.0], round: 13.0 } }
    fn bare(&self) -> bool { false }
    fn air(&self) -> bool { true }
    fn ground(&self, a: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { filled(a, pen, r, "era/w_lovelock.jpg", 0xb79ada); }
    fn wall(&self, a: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4]) {
        let [x, y, z] = filled(a, pen, r, "era/w_lovelock.jpg", 0xb79ada); let t = a.breath();
        // one on each chain, at the place where it hangs lowest, and each swings from there in its own time; whatever is said, one of them can be seen
        let p = a.pic("era/v_lock.png"); let one = Some([0.0, 0.0, 1.0, 1.0]); let k = (z * 0.125).clamp(88.0, 124.0); let tall = k * 138.0 / 108.0; let names = (s.who != 0).then(|| [a.name(0), "♥".into(), a.name(s.who)]);
        for (n, (u, v)) in [(0.5, 0.238), (0.57, 0.702), (0.42, 0.946)].into_iter().enumerate() {
            let top = [x + z * u, y + z * v]; if top[1] > r[1] + r[3] { continue; } let turn = (t * (1.1 - n as f32 * 0.13) + n as f32 * 1.9).sin() * 0.055; let at = [top[0] - k / 2.0, top[1] - k * 0.1, k, tall]; let spin = Some([top[0], top[1], turn]);
            pen.art([at[0] + 5.0, at[1] + 9.0, k, tall], p, one, 0.0, Fix::default(), Some([0.2, 0.08, 0.35, 0.28]), spin); pen.art(at, p, one, 0.0, Fix { sat: 0.9, ..Fix::default() }, None, spin);
            // (written on it with a pen that goes on metal, over the keyhole)
            let Some(names) = &names else { continue }; let body = [at[0] + k * 0.12, at[1] + tall * 0.42, k * 0.76, tall * 0.48]; pen.flat(body, [0.97, 0.94, 1.0, 0.9], k * 0.05, 0, 0.0, spin); let size = (k * 0.145).round();
            for (n, t) in names.iter().enumerate() { let look = Look { size: if n == 1 { size * 0.8 } else { size }, bold: true, ..Look::default() }; let face = if thai(t) { "mali" } else { "marker" }; let look = Look { size: fitted(pen, t, face, look, body[2] - 8.0).size.max(size * 0.7), ..look }; let t = pen.kit.ty.cut(t, Some(face), Look { max: body[2] - 8.0, ..look }, 1).unwrap_or(t.clone()); let tw = pen.kit.ty.measure(&t, Some(face), look).0; pen.line(top[0] - tw / 2.0, body[1] + body[3] * (0.31 + n as f32 * 0.29), &t, face, look, if n == 1 { hex(0xd13a7a) } else { hex(0x33155c) }, [0.0; 2], None, spin); }
        }
    }
    fn head(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4]) { pen.ramp(r, SILVER.map(three), [0.0, 0.45, 0.62, 1.0], [0.0, 1.0], 0.0, None); pen.flat([r[0], r[1] + r[3] - 1.0, r[2], 1.0], hex(0x8d6fb8), 0.0, 0, 0.0, None); }
    fn foot(&self, _: &mut App, pen: &mut Pen, s: &Suit, r: [f32; 4], f: [f32; 4]) { pen.flat(r, s.dye(0xf4edfc), 0.0, 0, 0.0, None); pen.flat([r[0], r[1], r[2], 1.0], hex(0x8d6fb8), 0.0, 0, 0.0, None); pen.flat(f, [1.0; 4], 14.0, 0, 0.0, None); pen.flat(f, hex(0xb79ada), 14.0, 0, 1.0, None); }
    /// Polished: light, a dark band where the room is mirrored in it, light again.
    fn bubble(&self, _: &mut App, pen: &mut Pen, _: &Suit, r: [f32; 4], me: bool, _: bool, _: bool) { let round = 13f32.min(r[3] / 2.0); pen.flat(r, hex(if me { 0x7447ad } else { 0x7d7296 }), round, 0, 0.0, None); let q = inside(r, 1.2); pen.ramp(q, (if me { VIOLET } else { SILVER }).map(three), [0.0, 0.46, 0.6, 1.0], [0.0, 1.0], round - 1.2, None); pen.flat(q, [1.0, 1.0, 1.0, 0.8], round - 1.2, 0, 1.0, None); }
    fn inside(&self, r: [f32; 4], _: bool, _: bool, _: bool) -> hands::Plate { covers(r, 2.2, 13.0, 0) }
    fn corners(&self) -> [(f32, u32); 2] { [(13.0, 0), (9.0, 0)] }
}
