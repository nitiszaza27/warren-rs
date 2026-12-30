// The painter: every material a room can be made of, written once, for Metal, Direct3D 12, WebGPU and WebGL 2.
//
// The rule that makes things look real: no material shines by itself. Whatever glints, bends or glows is a sample of the
// room's own footage, so a thing is lit by the place it stands in.
//
// The footage comes in four sharpnesses, made once a frame (blur.wgsl): 0 as filmed, then blurred to about 4, 16 and 64
// pixels. `room(p, level)` slides between them; levels keep the scale of a picture pyramid (2 = quarter size, 4, 6).

struct Room { size: vec4f, foot: vec4f, grade: vec4f, view: vec4f }
@group(0) @binding(0) var<uniform> R: Room;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var t0: texture_2d<f32>;
@group(0) @binding(3) var t1: texture_2d<f32>;
@group(0) @binding(4) var t2: texture_2d<f32>;
@group(0) @binding(5) var t3: texture_2d<f32>;
@group(1) @binding(0) var t_ink: texture_2d<f32>;
@group(1) @binding(1) var t_form: texture_2d<f32>;
@group(2) @binding(0) var t_pic: texture_2d<f32>;

struct Thing {
  @location(0) a: vec4f, @location(1) b: vec4f, @location(2) tint: vec4f, @location(3) m: vec4f, @location(4) rect: vec4f, @location(5) clip: vec4f,
}
struct V {
  @builtin(position) pos: vec4f, @location(0) p: vec2f,
  @location(1) @interpolate(flat) a: vec4f, @location(2) @interpolate(flat) b: vec4f, @location(3) @interpolate(flat) tint: vec4f,
  @location(4) @interpolate(flat) m: vec4f, @location(5) @interpolate(flat) rect: vec4f, @location(6) @interpolate(flat) clip: vec4f, @location(7) @interpolate(flat) light: vec3f,
}

fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn sat3(x: vec3f) -> vec3f { return clamp(x, vec3f(0.0), vec3f(1.0)); }
fn ramp(a: f32, b: f32, x: f32) -> f32 { let t = sat((x - a) / (b - a)); return t * t * (3.0 - 2.0 * t); }
fn hash(p: vec2f) -> f32 { var q = fract(vec3f(p.x, p.y, p.x) * 0.1031); q = q + dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
fn lin(c: vec3f) -> vec3f { return c * c; }
fn screen(c: vec3f) -> vec3f { return sqrt(max(c, vec3f(0.0))); }
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn turn(p: vec2f, a: f32) -> vec2f { let c = cos(a); let s = sin(a); return vec2f(c * p.x + s * p.y, c * p.y - s * p.x); }
fn box_dist(p: vec2f, h: vec2f, r: f32) -> f32 { let q = abs(p) - h + r; return min(max(q.x, q.y), 0.0) + length(max(q, vec2f(0.0))) - r; }
fn box_out(p: vec2f, h: vec2f, r: f32) -> vec2f {
  let e = 0.35;
  let g = vec2f(box_dist(p + vec2f(e, 0.0), h, r) - box_dist(p - vec2f(e, 0.0), h, r), box_dist(p + vec2f(0.0, e), h, r) - box_dist(p - vec2f(0.0, e), h, r));
  return g / max(length(g), 0.0001);
}
fn film(ph: f32) -> vec3f { return 0.5 + 0.5 * cos(6.2832 * (vec3f(ph) + vec3f(0.0, 0.33, 0.67))); }
fn edge(d: f32) -> f32 { return sat(0.5 - d * R.size.z); }
// a surface over its own shadow. On the outline a pixel is part of each, so they are mixed: deciding "in" or "out" there
// makes two graphics cards disagree about a whole line of pixels
fn over(col: vec3f, inside: f32, shade: f32) -> vec4f { return vec4f(screen(col) * inside, inside + (1.0 - inside) * shade); }

fn grade(s: vec3f) -> vec3f {
  let c = lin(s) * R.grade.x;
  let g = mix(vec3f(lum(c)), c, R.grade.z);
  return max(mix(vec3f(0.16), g, R.grade.y), vec3f(0.0));
}
fn soft(uv: vec2f, i: i32) -> vec3f {
  if (i <= 0) { return textureSampleLevel(t0, smp, uv, 0.0).rgb; }
  if (i == 1) { return textureSampleLevel(t1, smp, uv, 0.0).rgb; }
  if (i == 2) { return textureSampleLevel(t2, smp, uv, 0.0).rgb; }
  return textureSampleLevel(t3, smp, uv, 0.0).rgb;
}
fn room(p: vec2f, level: f32) -> vec3f {
  var uv = p * R.foot.xy + R.foot.zw;
  uv = 1.0 - abs(1.0 - fract(uv * 0.5) * 2.0); // past the edge the room is mirrored, never smeared
  let l = clamp(level * 0.5, 0.0, 3.0);
  let i = i32(floor(l));
  if (l - floor(l) < 0.01) { return grade(soft(uv, i)); }
  return grade(mix(soft(uv, i), soft(uv, i + 1), l - floor(l)));
}

// ---- glass: a slab with a rounded rim. The rim bends what is behind it, splits its colours, catches the lights around it
fn glass(p: vec2f, v: V) -> vec4f {
  let h = v.b.xy; let r = v.b.z; let m = v.m;
  let q = turn(p - v.a.yz, v.a.w);
  let d = box_dist(q, h, r);
  let shade = 0.42 * exp(-max(box_dist(q - vec2f(0.0, 10.0), h, r), 0.0) / 17.0) * m.w;
  let inside = edge(d);
  if (inside <= 0.0) { return vec4f(0.0, 0.0, 0.0, shade); }
  let n = turn(box_out(q, h, r), -v.a.w);
  let rim = min(m.y, min(h.x, h.y));
  let t = sat(-d / rim);
  var col: vec3f;
  if (t < 1.0) {
    let slope = min((1.0 - t) / sqrt(max(1.0 - (1.0 - t) * (1.0 - t), 0.03)), 3.2);
    let bend = n * slope * rim * -1.15;
    let lv = m.x * mix(0.55, 1.0, t);
    col = vec3f(room(p + bend * 0.93, lv).r, room(p + bend, lv).g, room(p + bend * 1.07, lv).b);
  } else { col = room(p, m.x); }
  // water on it: each drop is a tiny lens that shows the room upside down
  if (m.z > 0.0) {
    for (var k = 0; k < 2; k++) {
      let cell = select(6.5, 15.0, k == 0);
      let g = floor(q / cell);
      let here = step(1.0 - m.z * select(0.5, 0.55, k == 0), hash(g + 5.5));
      if (here > 0.0) {
        let j = vec2f(hash(g + 3.7), hash(g + 9.1 + f32(k) * 17.0));
        let size = cell * (0.10 + 0.27 * hash(g + 21.3));
        var o = q - (g + 0.32 + 0.36 * j) * cell;
        o.y = o.y * select(1.0, 0.78, o.y < 0.0);
        let dr = length(o);
        if (dr < size) {
          let u = o / size; let z = sqrt(max(1.0 - dot(u, u), 0.0));
          let lens = room(p - u * (26.0 + cell * 3.0), 1.6) * (0.75 + 0.8 * sat(u.y)) + 0.7 * pow(sat(dot(normalize(vec3f(u, z)), normalize(vec3f(-0.45, -0.7, 0.62)))), 40.0);
          col = mix(col, lens, sat((size - dr) * R.size.z));
        }
      }
    }
  }
  col = mix(col, lin(v.tint.rgb), v.tint.a);
  let around = room(p + n * 90.0, 5.0) * 1.5 + room(p + n * 260.0, 6.0);
  let face = dot(n, normalize(vec2f(-0.55, -0.83)));
  let line = exp(-pow((d + 0.9) * 1.25, 2.0));
  col = col + around * line * (0.35 + 1.5 * face * face) + vec3f(0.9) * line * (0.10 + 0.5 * pow(sat(face), 3.0) + 0.22 * pow(sat(-face), 4.0));
  col = col + around * 0.16 * exp(d / (rim * 0.55));
  col = col + (0.018 + 0.03 * v.light) * ramp(1.0, -1.0, q.y / h.y);
  return over(col, inside, shade);
}

// ---- metal: what a polished surface facing `N` sees. The room, and the lamps a photographer would have put in it
fn studio(D: vec3f) -> vec3f {
  let at = vec2f(R.size.x * 0.5, R.size.y * 0.42) + vec2f(-D.x * R.size.x * 0.75, D.y * R.size.y * 0.5);
  let place = room(at, 2.6);
  let wide = room(at, 5.2);
  let up = -D.y;
  let sky = wide * 1.6 + vec3f(0.55) * ramp(0.02, 0.95, up) * ramp(1.0, 0.72, up);
  let ground = wide * 0.32 + vec3f(0.05) * ramp(-0.2, -1.0, up);
  let strip = ramp(0.42, 0.52, up) * ramp(0.80, 0.70, up) * ramp(0.95, 0.2, abs(D.x + 0.15));
  let side = ramp(0.62, 0.74, D.x) * ramp(0.95, 0.85, D.x) * ramp(0.7, 0.1, abs(up));
  return mix(ground, sky, ramp(-0.06, 0.05, up)) + pow(place * 1.7, vec3f(1.35)) + vec3f(1.35) * strip + vec3f(0.55) * side;
}
fn mirror(N: vec3f) -> vec3f { return vec3f(2.0 * N.z * N.x, 2.0 * N.z * N.y, 2.0 * N.z * N.z - 1.0); }
fn tone(c: vec3f) -> vec3f { return c / (1.0 + c * 0.28); }

struct At { u: vec2f, f: vec4f, on: bool }
fn form(p: vec2f, v: V) -> At {
  var o: At;
  o.u = turn(p - v.a.yz, v.a.w) / v.b.xy * 0.5 + 0.5;
  o.on = all(o.u >= vec2f(0.0)) && all(o.u <= vec2f(1.0));
  o.f = textureSampleLevel(t_form, smp, v.rect.xy + clamp(o.u, vec2f(0.0), vec2f(1.0)) * v.rect.zw, 0.0);
  return o;
}
fn facing(f: vec4f, a: f32) -> vec3f {
  let k = max(sat(f.w), 0.2);
  let n = turn(f.xy / k, -a);
  return normalize(vec3f(n, max(f.z / k, 0.04)));
}
fn metal(p: vec2f, v: V) -> vec4f {
  let s = form(p, v); let cov = sat(s.f.w);
  if (!s.on || cov <= 0.002) { return vec4f(0.0); }
  let N = facing(s.f, v.a.w);
  var D = mirror(N);
  D.x += (s.u.x - 0.5) * 0.35; D.y += (s.u.y - 0.5) * 0.18;
  var col = studio(D) * mix(lin(v.tint.rgb), vec3f(1.0), pow(1.0 - N.z, 4.0) * 0.6);
  if (v.m.x > 0.0) { // a film of oil on it: its colour comes from how steep the surface is
    let c = film((1.0 - N.z) * 1.9 + 0.22 * D.x + 0.16 * D.y + v.m.y);
    col = mix(col, col * (0.35 + 1.5 * c) + c * c * 0.16, v.m.x);
  }
  return vec4f(screen(tone(col)), 1.0) * cov;
}
// ---- glass letters: a thick lens. The middle magnifies, the sides throw the room about
fn lens(p: vec2f, v: V) -> vec4f {
  let s = form(p, v); let cov = sat(s.f.w);
  if (!s.on || cov <= 0.002) { return vec4f(0.0); }
  let N = facing(s.f, v.a.w);
  let steep = 1.0 - N.z;
  let bend = -N.xy * (16.0 + 70.0 * steep);
  let lv = 0.9 + steep;
  var col = vec3f(room(p + bend * 0.92, lv).r, room(p + bend, lv).g, room(p + bend * 1.08, lv).b);
  let D = mirror(N);
  let f = 0.05 + 0.95 * pow(steep, 3.0);
  col = col * mix(vec3f(1.12), vec3f(0.72), steep) + studio(D) * f * 0.8 + vec3f(0.045);
  col += vec3f(1.5) * pow(sat(dot(N, normalize(vec3f(-0.42, -0.62, 0.66)))), 42.0) + vec3f(0.35) * pow(sat(dot(N, normalize(vec3f(0.5, 0.66, 0.5)))), 14.0);
  return vec4f(screen(tone(col)), 1.0) * cov;
}
fn thrown(p: vec2f, v: V) -> vec4f {
  let s = form(p, v);
  if (!s.on) { return vec4f(0.0); }
  return vec4f(v.tint.rgb, 1.0) * sat(s.f.y * 0.45 + s.f.z * 0.55) * v.tint.a;
}
// ---- neon: gas in a glass tube. It is a lamp, so it adds light, and the air and whatever is behind it carry the colour
fn neon(p: vec2f, v: V) -> vec4f {
  let s = form(p, v); let f = s.f;
  if (!s.on) { return vec4f(0.0); }
  let gas = lin(v.tint.rgb);
  let glow = gas * (f.y * 0.55 + f.z * 0.85 + f.w * 1.25 * v.m.x) * (0.45 + 1.5 * room(p, 2.0));
  let heart = ramp(0.55, 0.98, f.y * 1.25) * f.x;
  let tube = mix(gas * 1.35 + 0.05, vec3f(1.05, 1.0, 0.98), heart * 0.88);
  return vec4f(mix(screen(glow) * 0.92, screen(tube), sat(f.x)), sat(f.x));
}
// ---- a photo print: paper (or a metal frame), a photo in it, a gloss that mirrors the room, a corner that lifts
fn print(p: vec2f, v: V) -> vec4f {
  let h = v.b.xy; let c = v.a.yz; let q = turn(p - c, v.a.w);
  let d = box_dist(q, h, 2.2);
  let lift = 5.0 + 9.0 * sat((q.x / h.x + q.y / h.y) * 0.5 + 0.2);
  let ds = box_dist(turn(p - c - vec2f(lift * 0.35, lift), v.a.w), h - 1.0, 3.0);
  let shade = min(0.62 * (1.0 - ramp(-lift, lift * 1.9, ds)) + 0.25 * exp(-max(d, 0.0) / 1.6), 0.8);
  let inside = edge(d);
  if (inside <= 0.0) { return vec4f(0.0, 0.0, 0.0, shade); }
  let bord = v.m.x; let foot = select(v.m.y, v.m.x, v.m.w > 0.5);
  let ph = vec2f(h.x - bord, h.y - (bord + foot) * 0.5); let pc = vec2f(0.0, (bord - foot) * 0.5);
  let u = (q - pc) / ph;
  let fibre = hash(floor(q * R.size.z)) - 0.5 + (hash(floor(q * 1.3)) - 0.5) * 0.7;
  let lamp = mix(vec3f(1.0), v.light / max(lum(v.light), 0.02), 0.17);
  var col = lin(vec3f(0.955, 0.945, 0.92)) * (1.0 + fibre * 0.03);
  let pd = box_dist(q - pc, ph, 1.0);
  if (v.m.w > 0.5) {
    let n = turn(box_out(q, h, 2.2), -v.a.w); let k = sat(-d / bord) * 2.0 - 1.0; // a half-round moulding
    let N = normalize(vec3f(n * -k * 0.95, sqrt(max(1.0 - k * k * 0.9, 0.06))));
    col = tone(studio(mirror(N))) * select(vec3f(1.0), vec3f(1.0, 0.656, 0.23), v.m.w > 1.5);
  }
  if (pd < 0.6) {
    var photo = lin(textureSampleLevel(t_pic, smp, v.rect.xy + (u * 0.5 + 0.5) * v.rect.zw, log2(max(f32(textureDimensions(t_pic).x) * v.rect.z / v.m.z, 1.0))).rgb);
    photo = mix(photo, vec3f(lum(photo)), 0.08) * 0.94 + 0.012;
    col = mix(col, photo, sat(0.5 - pd * R.size.z));
    col = col * (1.0 - 0.35 * exp(-abs(pd) / 0.7) * step(pd, 0.0));
    col += room(c + vec2f(-u.x, u.y) * vec2f(220.0, 160.0), 4.6) * (0.05 + 0.16 * pow(sat(1.0 - abs(u.x * 0.8 + u.y * 0.55 + 0.35) * 1.6), 2.0));
  }
  let curl = q.x / h.x * 0.45 + q.y / h.y * 0.55;
  if (v.m.w < 0.5) { col = col * lamp * (0.90 - 0.13 * curl + 0.10 * pow(sat(curl), 3.0)); }
  col += 0.25 * exp(-abs(d + 0.4) * 2.4) * sat(dot(box_out(q, h, 2.2), vec2f(-0.6, -0.8)));
  return over(col, inside, shade);
}
// ---- a vinyl sticker: die-cut edge, printed letters, foil face that shifts as time (or a hand) tilts it
fn sticker(p: vec2f, v: V) -> vec4f {
  let s = form(p, v); let q = (s.u * 2.0 - 1.0) * v.b.xy; let f = s.f;
  if (!s.on) { return vec4f(0.0); }
  let px = vec2f(1.6) / vec2f(textureDimensions(t_form)); let at = v.rect.xy + s.u * v.rect.zw;
  let sl = vec2f(f.w - textureSampleLevel(t_form, smp, at + vec2f(px.x, 0.0), 0.0).w, f.w - textureSampleLevel(t_form, smp, at + vec2f(0.0, px.y), 0.0).w);
  let lamp = mix(vec3f(1.0), v.light / max(lum(v.light), 0.02), 0.18);
  let grain = hash(floor(q * 1.4)) * 0.5 + hash(floor(q * 3.1)) * 0.5;
  let ph = q.x * 0.021 + (q.y * 0.021 + q.x * 0.004) * 1.7 + 0.35 * sin(q.x * 0.045 + q.y * 0.03) + grain * 0.10 + v.m.y + R.size.w * 0.06;
  let back = room(vec2f(R.size.x - p.x, R.size.y * 0.8 - p.y), 4.0);
  let foil = (vec3f(0.42) + film(ph) * 0.62) * (0.55 + 0.275 * grain) + back * 0.55 + pow(sat(0.5 + 0.5 * sin(ph * 6.2832 + 1.0)), 10.0) * 0.35;
  var col = mix(mix(vec3f(0.91), foil, v.m.x), lin(v.tint.rgb), sat(f.y));
  col = col * lamp * (0.86 + 0.08 * (1.0 - q.y / v.b.y)) + dot(sl, vec2f(-0.6, -0.8)) * 1.1 + back * 0.05;
  return vec4f(screen(col), 1.0) * sat(f.x);
}
fn picture(p: vec2f, v: V) -> vec4f {
  let h = v.b.xy; let q = turn(p - v.a.yz, v.a.w); let d = box_dist(q, h, v.b.z); let inside = edge(d);
  let shade = v.m.w * 0.5 * exp(-max(box_dist(q - vec2f(0.0, 5.0), h, v.b.z), 0.0) / 9.0);
  if (inside <= 0.0) { return vec4f(0.0, 0.0, 0.0, shade); }
  var col = lin(textureSampleLevel(t_pic, smp, v.rect.xy + (q / h * 0.5 + 0.5) * v.rect.zw, log2(max(f32(textureDimensions(t_pic).x) * v.rect.z / v.m.z, 1.0))).rgb) * v.m.x;
  let n = turn(box_out(q, h, v.b.z), -v.a.w); let face = dot(n, vec2f(-0.55, -0.83));
  col += (room(p + n * 120.0, 5.0) + 0.35) * exp(-pow((d + 0.8) * 1.2, 2.0)) * v.m.y * (0.25 + face * face);
  return over(col, inside, shade);
}
fn ink(p: vec2f, v: V) -> vec4f {
  let u = (p - v.a.yz) / v.b.xy * 0.5 + 0.5;
  if (any(u < vec2f(0.0)) || any(u > vec2f(1.0))) { return vec4f(0.0); }
  return vec4f(v.tint.rgb, 1.0) * textureSampleLevel(t_ink, smp, v.rect.xy + u * v.rect.zw, 0.0).r * v.tint.a;
}
fn veil(p: vec2f, v: V) -> vec4f {
  let y = sat((p.y - (v.a.z - v.b.y)) / (2.0 * v.b.y));
  var a = 1.0;
  if (v.m.x > 0.0) { a = pow(y, v.m.x); }
  if (v.m.x < 0.0) { a = pow(1.0 - y, -v.m.x); }
  return vec4f(v.tint.rgb, 1.0) * edge(box_dist(p - v.a.yz, v.b.xy, v.b.z)) * a * v.tint.a;
}

// ---- old pages: nothing here is lit. Boxes, borders, tiles and letters as a browser of the time put them down
fn corner(q: vec2f, r: f32, sq: f32) -> f32 {
  let i = select(select(3u, 2u, q.x > 0.0), select(0u, 1u, q.x > 0.0), q.y < 0.0);
  return select(r, 0.0, ((u32(sq + 0.5) >> i) & 1u) == 1u);
}
// where that is on the thing itself, which may lie turned: how far is worked out once for all of it (`vs_plain`)
fn lie(p: vec2f, v: V) -> vec2f { let d = p - v.a.yz; return vec2f(v.light.x * d.x + v.light.y * d.y, v.light.x * d.y - v.light.y * d.x); }
fn flat_box(p: vec2f, v: V) -> vec4f {
  let q = lie(p, v); let r = corner(q, v.b.z, v.m.y);
  var a = edge(box_dist(q, v.b.xy, r));
  if (v.m.z > 0.0) { let t = sat(-box_dist(q, v.b.xy, r) / v.m.z); a = t * t * (3.0 - 2.0 * t); } // a shadow: nothing at its edge, all of it so far in
  if (v.m.x > 0.0) { a = a * (1.0 - edge(box_dist(q, v.b.xy - v.m.x, max(r - v.m.x, 0.0)))); }
  return vec4f(v.tint.rgb, 1.0) * a * v.tint.a;
}
// a bar the place shows through: what lies behind it, blurred, under a thin coat of the tint. `m.x`: how strong its colours are, `m.y`: which corners are square
fn frost(p: vec2f, v: V) -> vec4f {
  let q = p - v.a.yz; let r = corner(q, v.b.z, v.m.y); let a = edge(box_dist(q, v.b.xy, r));
  var c = screen(room(p, 4.6)); let l = dot(c, vec3f(0.299, 0.587, 0.114)); c = clamp(vec3f(l) + (c - vec3f(l)) * v.m.x, vec3f(0.0), vec3f(1.0));
  return vec4f(mix(c, v.tint.rgb, v.tint.a), 1.0) * a;
}
fn unpack(c: f32) -> vec3f { let i = u32(c); return vec3f(f32((i >> 16u) & 255u), f32((i >> 8u) & 255u), f32(i & 255u)) / 255.0; }
fn ramp4(p: vec2f, v: V) -> vec4f {
  let q = lie(p, v); let d = v.tint.xy;
  let t = dot(q, d) / max(abs(v.b.x * d.x) + abs(v.b.y * d.y), 0.001) * 0.5 + 0.5;
  var c = unpack(v.rect.x);
  c = mix(c, unpack(v.rect.y), sat((t - v.m.x) / max(v.m.y - v.m.x, 0.0001)));
  c = mix(c, unpack(v.rect.z), sat((t - v.m.y) / max(v.m.z - v.m.y, 0.0001)));
  c = mix(c, unpack(v.rect.w), sat((t - v.m.z) / max(v.m.w - v.m.z, 0.0001)));
  return vec4f(c, 1.0) * edge(box_dist(q, v.b.xy, corner(q, v.b.z, v.tint.z)));
}
fn hue(c: vec3f, a: f32) -> vec3f { if (a > 500.0) { return vec3f(0.45 * dot(c, vec3f(0.3, 0.59, 0.11)) + 0.55 * max(c.r, max(c.g, c.b))); } let k = vec3f(0.57735); return clamp(c * cos(a) + cross(k, c) * sin(a) + k * dot(k, c) * (1.0 - cos(a)), vec3f(0.0), vec3f(1.0)); }
fn cloth_at(q: vec2f, z: vec4f, reel: vec2f, soft: bool) -> vec4f {
  let dim = vec2f(textureDimensions(t_pic)); var u = fract((q - z.zw) / z.xy); u.y = (u.y + reel.y) / reel.x; let k = dim.x / (z.x * R.size.z);
  if (k < 1.05 && !soft) { return textureLoad(t_pic, vec2i(min(floor(u * dim), dim - 1.0)), 0); }
  return textureSampleLevel(t_pic, smp, u, log2(max(k, 1.0)));
}
fn tile(p: vec2f, v: V) -> vec4f {
  let q = lie(p, v); var s = q + v.b.xy; if (v.m.x > 0.5 && v.m.x < 1.5) { s.y = 2.0 * v.b.y - s.y; }
  var c = cloth_at(s, v.rect, vec2f(max(v.m.z, 1.0), v.m.w), v.m.x > 1.5); if (v.m.y != 0.0) { c = vec4f(hue(c.rgb, v.m.y), c.a); }
  return c * edge(box_dist(q, v.b.xy, v.b.z));
}
fn art(p: vec2f, v: V) -> vec4f {
  let q = lie(p, v); let inside = edge(box_dist(q, v.b.xy, v.b.z)); if (inside <= 0.0) { return vec4f(0.0); }
  let dim = vec2f(textureDimensions(t_pic)); let u = v.rect.xy + clamp(q / v.b.xy * 0.5 + 0.5, vec2f(0.0), vec2f(1.0)) * v.rect.zw;
  let k = dim.x * abs(v.rect.z) / (2.0 * v.b.x * R.size.z);
  var c: vec4f;
  if (abs(k - 1.0) < 0.004) { c = textureLoad(t_pic, vec2i(clamp(floor(u * dim), vec2f(0.0), dim - 1.0)), 0); } else { c = textureSampleLevel(t_pic, smp, u, log2(max(k, 1.0))); }
  if (v.m.w > 0.5) { return vec4f(v.tint.rgb, 1.0) * c.a * v.tint.a * inside; }
  var rgb = c.rgb / max(c.a, 0.004);
  rgb = mix(vec3f(lum(rgb)), rgb, v.m.x); rgb = clamp((rgb - 0.5) * v.m.y + 0.5, vec3f(0.0), vec3f(1.0)); rgb = clamp(rgb * v.m.z, vec3f(0.0), vec3f(1.0)) * v.tint.rgb;
  return vec4f(rgb, 1.0) * c.a * inside;
}
fn letters(p: vec2f, v: V, cloth: bool) -> vec4f {
  let q = lie(p, v); let u = q / v.b.xy * 0.5 + 0.5;
  if (any(u < vec2f(0.0)) || any(u > vec2f(1.0))) { return vec4f(0.0); }
  let a = textureSampleLevel(t_ink, smp, v.rect.xy + u * v.rect.zw, 0.0).r;
  if (cloth) { return cloth_at(q + v.b.xy, v.m, vec2f(1.0, 0.0), false) * a; }
  if (v.m.w > 1.5) { let h = fract(v.m.x + q.x * v.m.y); let c = sat3(abs(fract(vec3f(h) + vec3f(0.0, 0.6666667, 0.3333333)) * 6.0 - 3.0) - 1.0); return vec4f(mix(c, vec3f(1.0), 0.16), 1.0) * a * v.tint.a; }
  if (v.m.w > 0.5) { let k = u.x * 2.0; return vec4f(mix(mix(unpack(v.m.x), unpack(v.m.y), sat(k)), unpack(v.m.z), sat(k - 1.0)), 1.0) * a * v.tint.a; }
  return vec4f(v.tint.rgb, 1.0) * a * v.tint.a;
}
// one colour thinning out along `m.xy`: from `rect.x` at its start to `rect.y` at its end, all between `rect.z` and `rect.w` of the way
fn fade(p: vec2f, v: V) -> vec4f {
  let q = lie(p, v); let d = v.m.xy; let t = dot(q, d) / max(abs(v.b.x * d.x) + abs(v.b.y * d.y), 0.001) * 0.5 + 0.5;
  let a = mix(v.rect.x, v.rect.y, smoothstep(v.rect.z, max(v.rect.w, v.rect.z + 0.0001), t));
  return vec4f(v.tint.rgb, 1.0) * a * edge(box_dist(q, v.b.xy, v.b.z));
}
fn board(p: vec2f, v: V) -> vec4f {
  let u = (p - v.a.yz) / v.b.xy * 0.5 + 0.5; if (any(u < vec2f(0.0)) || any(u > vec2f(1.0))) { return vec4f(0.0); }
  let dim = vec2f(textureDimensions(t_pic));
  if (v.m.x > 0.5) { return textureLoad(t_pic, vec2i(min(floor(u * dim), dim - 1.0)), 0); }
  // pixels that do not come out even (a phone 402 wide): each keeps its hard edge, only the one between two is mixed
  let t = u * dim; let s = max(2.0 * v.b.xy * R.size.z / dim, vec2f(1.0)); let d = fract(t) - 0.5; let flat = 0.5 - 0.5 / s;
  return textureSampleLevel(t_pic, smp, (floor(t) + 0.5 + (d - clamp(d, -flat, flat)) * s) / dim, 0.0);
}

fn cut(c: vec4f, kind: i32, p: vec2f, v: V) -> vec4f {
  if (kind > 10) { return c * v.b.w * step(v.clip.x, p.x) * step(p.x, v.clip.z) * step(v.clip.y, p.y) * step(p.y, v.clip.w); }
  // cut to the sheet it lies in: hard at the sides, a soft fade at the top and bottom
  return c * v.b.w * (sat((p.y - v.clip.y) / 16.0) * sat((v.clip.w - p.y) / 16.0) * step(v.clip.x, p.x) * step(p.x, v.clip.z));
}
// the footage itself
fn behind(p: vec2f) -> vec4f {
  let u = p / R.size.xy - 0.5;
  let back = room(p, 0.0) * (1.0 - R.grade.w * ramp(0.25, 0.95, length(u * vec2f(1.05, 1.0)) * 1.25));
  return vec4f(screen(back) + (hash(p * R.size.z) - 0.5) / 160.0, 1.0);
}
@fragment fn fs(v: V) -> @location(0) vec4f {
  let p = v.p; let kind = i32(v.a.x + 0.5); var c: vec4f;
  switch (kind) {
    case 1: { c = glass(p, v); }
    case 2: { c = print(p, v); }
    case 4: { c = metal(p, v); }
    case 5: { c = thrown(p, v); }
    case 6: { c = neon(p, v); }
    case 7: { c = sticker(p, v); }
    case 8: { c = picture(p, v); }
    case 10: { c = lens(p, v); }
    default: { c = vec4f(0.0); }
  }
  return cut(c, kind, p, v);
}
// The middle of this pixel in the scene, from which one it is and not from where the corners of the thing are: the middle can fall on the very line between two pixels of a picture, and
// which of them is shown must not change with how much of the thing is cut away while others pass over it
fn middle(v: V) -> vec2f { return v.pos.xy * R.view.zw / round(R.view.zw * R.size.z) - R.view.xy; }
// The same without the materials the room shines on. A card keeps room for the largest thing a shader could turn out to do, in every pixel: a chat
// of flat boxes and letters costs half as much where nothing larger can come (`class` in lib.rs says which paints what)
@fragment fn fs_flat(v: V) -> @location(0) vec4f { let p = middle(v); let kind = i32(v.a.x + 0.5); var c: vec4f; switch (kind) { case 11: { c = flat_box(p, v); } case 14: { c = ramp4(p, v); } case 18: { c = fade(p, v); } default: { c = veil(p, v); } } return cut(c, kind, p, v); }
@fragment fn fs_words(v: V) -> @location(0) vec4f { let p = middle(v); let kind = i32(v.a.x + 0.5); var c: vec4f; if (kind == 3) { c = ink(p, v); } else { c = letters(p, v, false); } return cut(c, kind, p, v); }
@fragment fn fs_pics(v: V) -> @location(0) vec4f { let p = middle(v); let kind = i32(v.a.x + 0.5); if (kind == 0) { return behind(p); } var c: vec4f; switch (kind) { case 12: { c = tile(p, v); } case 13: { c = art(p, v); } case 15: { c = letters(p, v, true); } case 17: { c = board(p, v); } default: { c = frost(p, v); } } return cut(c, kind, p, v); }

// where a thing may paint: its box, turned, plus room for its shadow, and of that only what it is not cut off from (half a pixel more: the last word is the cut's)
fn stand(k: u32, t: Thing) -> V {
  var o: V;
  let s = vec2f(select(-1.0, 1.0, k == 1u || k == 2u || k == 4u), select(-1.0, 1.0, k == 2u || k == 4u || k == 5u));
  if (t.a.x < 0.5) { o.p = (s * 0.5 + 0.5) * R.size.xy; } else {
    let pad = select(1.0, 70.0, t.a.x < 2.5 || (t.a.x > 7.5 && t.a.x < 8.5));
    let cs = abs(cos(t.a.w)); let sn = abs(sin(t.a.w)); let more = 0.5 / R.size.z;
    o.p = t.a.yz + s * (vec2f(t.b.x * cs + t.b.y * sn, t.b.x * sn + t.b.y * cs) + pad);
    o.p = min(max(o.p, t.clip.xy - more), t.clip.zw + more);
  }
  let at = (o.p + R.view.xy) / R.view.zw;
  o.pos = vec4f(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0);
  o.a = t.a; o.b = t.b; o.tint = t.tint; o.m = t.m; o.rect = t.rect; o.clip = t.clip; o.light = vec3f(0.0);
  return o;
}
@vertex fn vs_plain(@builtin(vertex_index) k: u32, t: Thing) -> V { var o = stand(k, t); o.light = vec3f(cos(t.a.w), sin(t.a.w), 0.0); return o; }
@vertex fn vs(@builtin(vertex_index) k: u32, t: Thing) -> V {
  var o = stand(k, t);
  var l = vec3f(0.0);
  for (var i = 0; i < 9; i++) { l += grade(textureSampleLevel(t3, smp, vec2f(f32(i % 3) + 0.5, f32(i / 3) + 0.5) / 3.0, 0.0).rgb); }
  o.light = l / 9.0;
  return o;
}
