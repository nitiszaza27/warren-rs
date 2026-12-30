// A picture made ready for the painter: read, no larger than it can be seen, its colours carrying their see-through, and every smaller copy of
// itself with it. For a photo that takes longer than a frame, so it is done beside the window: this file is what runs there (`bench` below starts
// it), and what does the same in the window where a browser has no such place.
import { draw } from './photo.js'
import { warm } from './shaders.js'

/** The picture and all it is seen as from further away, one after the other, each half as large, every pixel the mean of four: as `halved` in engine/paint. */
export function levels(px, w, h) {
  let size = 0; for (let [a, b] = [w, h]; ; [a, b] = [Math.max(1, a >> 1), Math.max(1, b >> 1)]) { size += a * b * 4; if (a === 1 && b === 1) break }
  const all = new Uint8Array(size); all.set(px)
  for (let at = 0, a = w, b = h; a > 1 || b > 1; ) {
    const to = at + a * b * 4, nw = Math.max(1, a >> 1), nh = Math.max(1, b >> 1)
    for (let y = 0, o = to; y < nh; y++) {
      const up = at + Math.min(y * 2, b - 1) * a * 4, down = at + Math.min(y * 2 + 1, b - 1) * a * 4
      for (let x = 0; x < nw; x++) { const l = x * 8, r = a === 1 ? l : l + 4; for (let c = 0; c < 4; c++) all[o++] = (all[up + l + c] + all[up + r + c] + all[down + l + c] + all[down + r + c] + 2) >> 2 }
    }
    at = to; a = nw; b = nh
  }
  return all
}
/** Where to cut that, so that each piece is whole rows and takes the card a small part of a frame: [from, to] in bytes. The small copies go together, in the last. */
export function pieces(w, h, most = 1.5e6) {
  const cuts = []; let at = 0, a = w, b = h, all = 0; for (let [x, y] = [w, h]; ; [x, y] = [Math.max(1, x >> 1), Math.max(1, y >> 1)]) { all += x * y * 4; if (x === 1 && y === 1) break }
  while (all - at > most && a * b > 1) { const row = a * 4, end = at + row * b, step = Math.max(1, Math.floor(most / row)) * row; for (let y = at; y < end; y += step) cuts.push([y, Math.min(end, y + step)]); at = end; a = Math.max(1, a >> 1); b = Math.max(1, b >> 1) }
  cuts.push([at, all]); return cuts
}
/** { w, h, px, solid }: `px` with its smaller copies, `solid` when nothing shines through it. */
export async function unpacked(blob, max, by = draw) {
  const c = await by(blob, max, Math.max(4096, max)), p = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
  let solid = true; if (blob.type !== 'image/jpeg') for (let i = 3; i < p.length; i += 4) { const a = p[i]; if (a < 255) { solid = false; p[i - 3] = (p[i - 3] * a) / 255; p[i - 2] = (p[i - 2] * a) / 255; p[i - 1] = (p[i - 1] * a) / 255 } }
  return { w: c.width, h: c.height, px: levels(p, c.width, c.height), solid }
}

/** Hands beside the window, `hands` of them, made when there is something to do. One that cannot be had or breaks is not missed: it is done `here`. */
export function bench({ make, here = unpacked, hands = 2 }) {
  let all = null, n = 0; const open = new Map()
  const itself = (j) => here(j.blob, j.max).then(j.done, j.fail)
  const over = () => { if (all) for (const k of all) k.terminate?.(); all = []; const left = [...open.values()]; open.clear(); left.forEach(itself) }
  const start = () => { all = []; try { for (let i = 0; i < hands; i++) { const k = make(); k.onmessage = ({ data }) => { const j = open.get(data.n); if (!j) return; open.delete(data.n); if (data.px) j.done(data); else j.fail(new Error('no picture')) }; k.onerror = (e) => { e.preventDefault?.(); over() }; all.push(k) } } catch { over() } }
  return (blob, max) => new Promise((done, fail) => { if (!all) start(); const j = { blob, max, done, fail }; if (!all.length) return itself(j); open.set(++n, j); all[n % all.length].postMessage({ n, blob, max }) })
}
if (typeof WorkerGlobalScope !== 'undefined' && globalThis instanceof WorkerGlobalScope) globalThis.onmessage = async ({ data: { n, blob, max, paints } }) => {
  if (paints) { let it; try { it = await warm(paints) } catch {} globalThis.postMessage({ warm: !!it }); try { await it?.all } catch {} return globalThis.close() }
  try { const it = await unpacked(blob, max); globalThis.postMessage({ n, ...it }, [it.px.buffer]) } catch { globalThis.postMessage({ n }) }
}
