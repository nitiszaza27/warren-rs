// Blurs the room once a frame, small, so every sheet of glass can look through it for the price of one sample.
// The texture bound is always the previous step; `dir` is one pixel of it: (0, 0) shrinks, else a gaussian along it.
@group(0) @binding(0) var<uniform> dir: vec4f;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var src: texture_2d<f32>;
struct V { @builtin(position) pos: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) k: u32) -> V {
  let p = vec2f(f32((k << 1u) & 2u), f32(k & 2u));
  return V(vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0), p);
}
fn at(uv: vec2f) -> vec3f { return textureSampleLevel(src, smp, uv, 0.0).rgb; }
@fragment fn fs(v: V) -> @location(0) vec4f {
  if (dir.z > 0.5) {
    let e = 1.0 / vec2f(textureDimensions(src));
    return vec4f((at(v.uv + e * vec2f(-1.0, -1.0)) + at(v.uv + e * vec2f(1.0, -1.0)) + at(v.uv + e * vec2f(-1.0, 1.0)) + at(v.uv + e)) * 0.25, 1.0);
  }
  var c = at(v.uv) * 0.1964825501511404;
  c += (at(v.uv + dir.xy * 1.411764705882353) + at(v.uv - dir.xy * 1.411764705882353)) * 0.2969069646728344;
  c += (at(v.uv + dir.xy * 3.2941176470588234) + at(v.uv - dir.xy * 3.2941176470588234)) * 0.09447039785044732;
  c += (at(v.uv + dir.xy * 5.176470588235294) + at(v.uv - dir.xy * 5.176470588235294)) * 0.010381362401148057;
  return vec4f(c, 1.0);
}
