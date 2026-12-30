// Clips and GIFs in a browser: what apple/shell/Reel.swift is on a Mac. The engine says which one is looked at (core/src/app/clip.rs); it goes
// round here, without a sound until somebody asks for it, and its pictures go to where its still hung. Beside it small ones go round that never
// have a sound.

/** A film whose points are not square says it is as wide as it is shown, and Safari then has fewer points than it was asked for and hands over none. */
const uneven = (v) => { try { const f = new VideoFrame(v), r = f.visibleRect; f.close(); return r.width !== v.videoWidth || r.height !== v.videoHeight } catch { return false } }

/** how the engine takes a bitmap (web/src/lib.rs, `clip`) */
const SOFT = { premultiplyAlpha: 'premultiply' }

/** One that goes round. `put(source, w, h)`: its next picture is there. */
function roll(url, where, put, came) {
  let over = false, v = null, fresh = false, picture = null, timer = 0, odd = null
  // (the engine takes a picture with its next frame, not when it is handed over: closed before that, there would be nothing in it)
  const given = [], made = (b) => { picture?.close(); picture = b; fresh = true; came() }, hand = () => { const b = picture; picture = null; put(b, b.width, b.height); if (given.push(b) > 2) given.shift().close() }
  const film = /\.mp4($|[?#])/i.test(url)
  async function film_() {
    const src = await where(url); if (over) return
    v = Object.assign(document.createElement('video'), { muted: true, loop: true, playsInline: true, crossOrigin: 'anonymous', preload: 'auto' })
    const seen = async () => {
      if (over) return; odd ??= uneven(v)
      if (odd) { const b = await createImageBitmap(v, SOFT).catch(() => null); if (over) return b?.close(); if (b) made(b) } else { fresh = true; came() }
      v.requestVideoFrameCallback(seen)
    }
    v.requestVideoFrameCallback ? v.requestVideoFrameCallback(seen) : v.addEventListener('timeupdate', () => { fresh = true; came() })
    v.src = src; if (one.at > 0) v.currentTime = one.at
    one.sound(one.loud); go()
  }
  // (a browser lets nothing be heard by itself before the page was touched: then it goes on without a sound)
  const go = () => v?.play().catch(() => { if (over || v.muted) return; v.muted = true; v.play().catch(() => {}) })
  /** A GIF, where the browser takes them apart itself; where it does not, its first picture stays. */
  async function gif_() {
    if (!globalThis.ImageDecoder) return
    const r = await fetch(await where(url)), d = new ImageDecoder({ data: await r.arrayBuffer(), type: 'image/gif' }); await d.tracks.ready
    const n = d.tracks.selectedTrack?.frameCount ?? 0; if (n < 2) return d.close()
    const next = async (i) => {
      if (over) return d.close()
      const { image } = await d.decode({ frameIndex: i }), stays = Math.max(20, (image.duration ?? 100_000) / 1000), b = await createImageBitmap(image, SOFT); image.close()
      if (over) { b.close(); return d.close() }
      made(b); timer = setTimeout(() => next((i + 1) % n).catch(() => {}), document.hidden ? 1000 : stays)
    }
    next(0).catch(() => {})
  }
  const one = {
    at: 0, loud: false, get due() { return fresh },
    begin() { (film ? film_() : gif_()).catch(() => {}); return one },
    sound(on) { one.loud = on; if (v) { v.muted = !on; if (on) go() } },
    // (a page that was put away and came back: a browser stops what plays in it by itself)
    turn() { if (v?.paused && !document.hidden) go(); if (!fresh) return; if (picture) { fresh = false; hand() } else if (v?.readyState > 1) { fresh = false; put(v, v.videoWidth, v.videoHeight) } },
    end() { over = true; clearTimeout(timer); picture?.close(); picture = null; setTimeout(() => { for (const b of given) b.close() }, 1000); const at = v?.currentTime ?? 0; if (v) { v.pause(); if (v.src.startsWith('blob:')) URL.revokeObjectURL(v.src); v.removeAttribute('src'); v.load() } return at },
  }
  return one
}

/** `put(id, source, w, h)` hands a picture to the engine, `where(url)` says where it is to be had here, `came()` that one is due. */
export function reels(put, where, came = () => {}) {
  let now = null
  const few = new Map(), left = new Map() // how far each was when it was left
  const start = (c, at, loud) => { const r = roll(c.url, where, (s, w, h) => put(c.id, s, w, h), came); r.at = at; r.loud = loud; return r.begin() }
  return {
    take(c, small = []) {
      if (now && now.id === c?.id && now.url === c.url) { if (now.r.loud !== c.loud) now.r.sound(c.loud) }
      else {
        if (now) { if (left.size > 40) left.clear(); left.set(now.url, now.r.end()); now = null }
        if (c) now = { id: c.id, url: c.url, r: start(c, c.at ?? left.get(c.url) ?? 0, c.loud) }
      }
      for (const [id, o] of few) if (!small.some((s) => s.id === id && s.url === o.url)) { o.r.end(); few.delete(id) }
      for (const s of small) if (!few.has(s.id)) few.set(s.id, { url: s.url, r: start(s, 0, false) })
    },
    /** Is there one? */
    due() { return !!now?.r.due || [...few.values()].some((o) => o.r.due) },
    /** Hands over the pictures that are due. */
    turn() { now?.r.turn(); for (const o of few.values()) o.r.turn() },
  }
}
