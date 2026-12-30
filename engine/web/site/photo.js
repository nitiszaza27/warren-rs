// A picture somebody chose, before anything else happens to it. A photo carries where it was taken, when and with what; none of that
// leaves this device: every picture is drawn anew, the right way up, and only the drawing is kept and sent.
const KEPT = 2560 // the longest side of what is kept here, as long as any place needs
/** The longest side of what is sent, by what it is for (as `FIT` in web/src/lib/api.ts). */
export const FIT = { attachment: 2048, post: 2048, story: 2048, bg: 2560, icon: 512, avatar: 1024 }

/** What it is, by what is in it (a name says nothing): one of the four kinds the server takes, or ''. */
export async function sort(blob) {
  const t = new TextDecoder('latin1').decode(await blob.slice(0, 12).arrayBuffer())
  return t.startsWith('GIF8') ? 'image/gif' : t.slice(1, 8) === 'PNG\r\n\x1a\n' ? 'image/png' : t.startsWith('\xff\xd8\xff') ? 'image/jpeg' : /^RIFF[^]{4}WEBP/.test(t) ? 'image/webp' : ''
}
const gif = async (blob) => (await sort(blob)) === 'image/gif'

/** How long the longer side of a picture may be where `max` is enough for an ordinary photo. One that is far longer than wide (a
 *  conversation of ten screens) would be a stripe nobody can read: its shorter side keeps 900, as long as a graphics card takes it
 *  (`most`). The same in apple/shell/Clean.swift and windows/src/pics.rs. */
export const longest = (w, h, max, most = 8192) => (max < 1400 ? max : Math.min(most, Math.max(max, (900 * Math.max(w, h)) / Math.max(1, Math.min(w, h)))))

/** `blob` on a canvas, no longer than `max` (`longest`). Fails when the browser cannot read it. */
export async function draw(blob, max, most) {
  const b = await createImageBitmap(blob, { imageOrientation: 'from-image' }), k = Math.min(1, longest(b.width, b.height, max, most) / Math.max(b.width, b.height))
  const c = new OffscreenCanvas(Math.max(1, Math.round(b.width * k)), Math.max(1, Math.round(b.height * k))), x = c.getContext('2d', { willReadFrequently: true })
  x.imageSmoothingQuality = 'high'; x.drawImage(b, 0, 0, c.width, c.height); b.close(); return c
}
const clear = (c) => { const p = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; for (let i = 3; i < p.length; i += 4) if (p[i] < 255) return true; return false }

/** What may be kept and sent of a chosen picture: always a new drawing of it, see-through where it was. A moving picture (GIF) would
 *  stand still as a drawing: it stays as it is, and the server takes out what is written in it. Fails when it cannot be read. */
export async function clean(blob, max = KEPT, by = draw, through = clear) {
  if (await gif(blob)) { await by(blob, 16); return new Blob([blob], { type: 'image/gif' }) }
  const c = await by(blob, max)
  return through(c) ? c.convertToBlob({ type: 'image/webp', quality: 0.9 }) : c.convertToBlob({ type: 'image/jpeg', quality: 0.9 }) // (a browser that cannot write WebP gives PNG)
}

const measure = async (blob, max) => { const b = await createImageBitmap(blob), fits = Math.max(b.width, b.height) <= longest(b.width, b.height, max); b.close(); return fits }
/** A picture of ours or one kept here, as it is sent for `kind`: drawn once more only where its place needs less, or where the server
 *  does not take such a file (our own backgrounds are AVIF). */
export async function fit(blob, kind, by = draw, through = clear, fits = measure) {
  const is = await sort(blob), max = FIT[kind] ?? KEPT
  return is === 'image/gif' || (is && (await fits(blob, max))) ? blob : clean(blob, max, by, through)
}
/** Only this piece of it (from its left, its top, how wide and how high, each 0 to 1), drawn anew. Of one that moves: a piece of its first picture. */
export async function piece(blob, [x, y, w, h], max = FIT.avatar) {
  const b = await createImageBitmap(blob, { imageOrientation: 'from-image' }), [bw, bh] = [Math.max(1, w * b.width), Math.max(1, h * b.height)], k = Math.min(1, max / Math.max(bw, bh))
  const c = new OffscreenCanvas(Math.max(1, Math.round(bw * k)), Math.max(1, Math.round(bh * k))), g = c.getContext('2d', { willReadFrequently: true })
  g.imageSmoothingQuality = 'high'; g.drawImage(b, x * b.width, y * b.height, bw, bh, 0, 0, c.width, c.height); b.close()
  return clear(c) ? c.convertToBlob({ type: 'image/webp', quality: 0.9 }) : c.convertToBlob({ type: 'image/jpeg', quality: 0.9 })
}
/** What such a file is called: the server goes by what is in it, whoever gets it by the name. */
export const called = (blob) => `photo.${{ 'image/png': 'png', 'image/webp': 'webp', 'image/gif': 'gif', 'image/avif': 'avif' }[blob.type] ?? 'jpg'}`
