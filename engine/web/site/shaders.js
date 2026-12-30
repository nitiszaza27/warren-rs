// How the card paints is written in its own language and has to be made into its commands first, and once more into its own form when it first paints with them.
// The engine asks for one after the other and waits for each: on the first visit the window stood still for one to four seconds, and once more where the first
// glass or metal was. So all of it is asked for early, side by side and beside the window (unpack.js runs this too), with the very same words and the same way of
// painting (shaders.json, written by scripts/gen-shaders.mjs), while the engine is still on its way. When it asks, they are there: the browser keeps them.
const LONGEST = 6000

/** `programs`: [[vertex, fragment, how it paints], …], the most urgent first. Done when the first `need` are made; `all`: when every one has painted. Null where nothing can be painted. */
export async function warm({ words, programs, need }, { context = () => new OffscreenCanvas(4, 4).getContext('webgl2'), rest = (ms) => new Promise((r) => setTimeout(r, ms)), now = () => performance.now() } = {}) {
  const gl = context(); if (!gl) return null
  const side = gl.getExtension('KHR_parallel_shader_compile')
  const shader = [], part = (n) => (shader[n] ??= (() => { const [kind, text] = words[n], s = gl.createShader(kind === 'v' ? gl.VERTEX_SHADER : gl.FRAGMENT_SHADER); gl.shaderSource(s, text); gl.compileShader(s); return s })())
  const linked = ([v, f]) => { const p = gl.createProgram(); gl.attachShader(p, part(v)); gl.attachShader(p, part(f)); gl.linkProgram(p); return p }
  const all = programs.slice(0, need).map(linked)
  const none = gl.createBuffer(); gl.bindBuffer(gl.UNIFORM_BUFFER, none); gl.bufferData(gl.UNIFORM_BUFFER, 1 << 16, gl.STATIC_DRAW)
  const t = now(), there = async (p) => { while (side && !gl.isContextLost() && !gl.getProgramParameter(p, side.COMPLETION_STATUS_KHR) && now() - t < LONGEST) await rest(8) }
  for (const p of all) await there(p)
  all.push(...programs.slice(need).map(linked)) // (the large ones only now: they would take turns with those that are waited for)
  return { all: (async () => {
    for (const [i, p] of all.entries()) { await there(p); once(gl, p, none, programs[i][2]); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4)); await rest(0) } // (read back: only then has it painted. One at a time, so that the engine gets its turn between them)
  })() }
}
/** Paints nothing with it, the way the engine does: `at` numbers of four to each piece, `count` corners, over what is there or in its place, on `deep` paper or plain. */
function once(gl, p, none, { at, count, blocks, over, deep }) {
  const r = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, r); gl.renderbufferStorage(gl.RENDERBUFFER, deep ? gl.RGB10_A2 : gl.RGBA8, 4, 4)
  gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer()); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, r); gl.viewport(0, 0, 4, 4)
  gl.useProgram(p); for (let i = 0; i < blocks; i++) { gl.uniformBlockBinding(p, i, i); gl.bindBufferBase(gl.UNIFORM_BUFFER, i, none) }
  gl.bindVertexArray(gl.createVertexArray()); gl.bindBuffer(gl.ARRAY_BUFFER, none)
  for (let i = 0; i < at; i++) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 4, gl.FLOAT, false, at * 16, i * 16); gl.vertexAttribDivisor(i, 1) }
  if (over) { gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA) } else gl.disable(gl.BLEND)
  gl.drawArraysInstanced(gl.TRIANGLES, 0, count, 1)
}
