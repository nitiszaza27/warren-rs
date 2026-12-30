// What somebody chose to send that is no picture. A film goes as it is, with a still taken from it here: a browser has nothing to make it smaller with. What
// is written in it beside its pictures the server takes out (worker/img/clean.ts). Any other file goes under its own name.
import { sort } from './photo.js'

export const MOST = 25 << 20 // (shared/limits.ts, "attachment")
const ENDS = { mp3: 'audio/mpeg', m4a: 'audio/mp4', wav: 'audio/wav', flac: 'audio/flac', ogg: 'audio/ogg', mp4: 'video/mp4', webm: 'video/webm', pdf: 'application/pdf', txt: 'text/plain', zip: 'application/zip' }
export const ending = (name) => /\.([a-z0-9]{1,8})$/i.exec(name)?.[1].toLowerCase() ?? 'bin'

const words = async (f, from, to) => new TextDecoder('latin1').decode(await f.slice(from, to).arrayBuffer())
/** The film as an MP4, or null when it is none. What an iPhone hands a browser calls itself QuickTime's and is the same inside; where its pictures are of the
 *  kind everybody can show (H.264), it is called what it is. */
export async function mp4(f) {
  const head = await words(f, 0, 16); if (head.slice(4, 8) !== 'ftyp') return null
  if (head.slice(8, 12) !== 'qt  ') return f
  const both = (await words(f, 0, 1 << 20)) + (await words(f, Math.max(0, f.size - (1 << 20))))
  return both.includes('avc1') ? new Blob([f.slice(0, 8), 'mp42', f.slice(12)], { type: 'video/mp4' }) : null
}
const until = (v, what, most = 8000) => new Promise((yes, no) => { const t = setTimeout(() => no(new Error('it takes too long')), most); v.addEventListener(what, () => { clearTimeout(t); yes() }, { once: true }); v.addEventListener('error', () => { clearTimeout(t); no(new Error('it cannot be read')) }, { once: true }) })
const light = (x, w, h) => { const p = x.getImageData(0, 0, w, h).data; let n = 0, all = 0; for (let i = 0; i < p.length; i += 4 * 97) { all += p[i] + p[i + 1] + p[i + 2]; n += 3 } return all / n > 14 }
/** `{ still, shape, seconds }`: the first picture of it on which there is something to be seen. Fails where this browser cannot show it. */
export async function look(f, doc = document) {
  const url = URL.createObjectURL(f), v = Object.assign(doc.createElement('video'), { muted: true, playsInline: true, preload: 'auto' })
  try {
    const there = until(v, 'loadeddata'); v.src = url; await there; const [w, h] = [v.videoWidth, v.videoHeight]; if (!w || !h || !Number.isFinite(v.duration)) throw new Error('no picture in it')
    const k = Math.min(1, 1280 / Math.max(w, h)), c = Object.assign(doc.createElement('canvas'), { width: Math.round(w * k), height: Math.round(h * k) }), x = c.getContext('2d', { willReadFrequently: true })
    for (const at of [0.01, 0.4, 1, 2, 4]) { if (at >= v.duration) break; const seen = until(v, 'seeked', 4000); v.currentTime = at; await seen; x.drawImage(v, 0, 0, c.width, c.height); if (light(x, c.width, c.height)) break }
    const still = await new Promise((y) => c.toBlob(y, 'image/jpeg', 0.88)); if (!still) throw new Error('nothing was written')
    return { still, shape: w / h, seconds: v.duration }
  } finally { v.removeAttribute('src'); v.load(); URL.revokeObjectURL(url) }
}
/** What it is: `{ is: 'photo' }`, `{ is: 'clip', film, still, shape, seconds }`, `{ is: 'paper', name, kind, size }`, `{ is: 'large' }` or `{ is: 'long' }`.
 *  `long`: so many seconds may a clip run where it goes; more than 30 is a talk, where it may be any length. */
export async function what(f, long, see = look) {
  if ((f.type ?? '').startsWith('image/') || (await sort(f))) return { is: 'photo' }
  if (f.size > MOST) return { is: 'large' }
  const film = await mp4(f); if (film) { const s = await see(film).catch(() => null); if (s) return long <= 30 && s.seconds > 30.5 ? { is: 'long' } : { is: 'clip', film, ...s } }
  return f.size ? { is: 'paper', name: f.name || 'file', kind: ENDS[ending(f.name ?? '')] ?? (/^[\w.+-]+\/[\w.+-]+$/.test(f.type ?? '') ? f.type : 'application/octet-stream'), size: f.size } : null
}
/** A file of theirs, put where this browser keeps what it fetched. */
export async function fetched(name, from, doc = document) {
  const a = Object.assign(doc.createElement('a'), { href: from, download: name, hidden: true }); doc.body.append(a); a.click(); a.remove()
}
