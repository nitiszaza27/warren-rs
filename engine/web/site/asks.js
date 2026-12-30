// What the engine asks of a browser that a browser does its own way: a song, a link passed on, a copy, and whether somebody is a
// person. No looks of the app are here; what these have to show is in index.html.

/** The song of a page. How it goes is told each time it changes: `said(seconds, length (0: unknown), can it be heard)`; seconds
 *  below 0: it cannot be played here, and the engine says so to whoever pressed it. */
export function player(audio, said, find = (u) => u, away = () => false) {
  let url = '', on = false
  const tell = () => said(audio.currentTime || 0, Number.isFinite(audio.duration) ? audio.duration : 0, on && !audio.paused && !audio.ended && audio.readyState > 2)
  for (const e of ['timeupdate', 'playing', 'waiting', 'pause', 'durationchange']) audio.addEventListener(e, () => on && tell())
  const cannot = () => { if (on) { on = false; said(-1, 0, false) } }
  audio.addEventListener('ended', () => { if (on) { on = false; tell() } }); audio.addEventListener('error', cannot)
  return (a) => {
    if (!a.play) { on = false; audio.pause(); return tell() }
    // (a file on another site may not sound on ours: it opens there, and here nothing plays)
    if (away(a.url)) { on = false; audio.pause(); url = ''; return tell() }
    const other = a.url !== url
    const again = other || audio.error, lost = () => a.url === url && cannot()
    url = a.url; on = true
    const start = (src) => {
      if (src) audio.src = src
      if (other || Math.abs(audio.currentTime - a.at) > 0.5) audio.currentTime = a.at
      // (AbortError: another song or a pause came in between, which has told its own story)
      audio.play()?.catch((e) => e.name !== 'AbortError' && lost())
    }
    // (at once whenever it can be: a phone lets a page sing only while somebody's finger is still in the middle of asking for it)
    const src = again ? find(a.url) : ''
    if (src?.then) src.then((s) => a.url === url && on && start(s), lost); else start(src)
  }
}

/** Is this the address of a sound that a browser will not let us play? What may sound is in public/_headers, `media-src`. */
export const foreign = (u, own = globalThis.location?.origin) => /^https?:/i.test(u) && ![own, 'https://ug.coldter.com'].includes(URL.canParse(u) ? new URL(u).origin : '')

/** May this browser tell of what comes in while nobody looks? `said`: 0 there is no such thing (a phone's browser has none for a page; there it takes the app),
 *  1 not asked yet, 2 yes, 3 no. What comes back asks: only in answer to somebody who pressed for it. */
export function mayRing(said, win = globalThis) {
  const N = win.matchMedia?.('(pointer: coarse)').matches ? null : win.Notification, tell = () => said(N ? ({ granted: 2, denied: 3 }[N.permission] ?? 1) : 0)
  tell(); return () => { try { if (N?.permission === 'default') N.requestPermission()?.then?.(tell, tell) } catch {} }
}
/** The system's own notice. Pressing it leads where it is about. */
export function ring({ who, text, path }, go, win = globalThis) {
  if (win.Notification?.permission !== 'granted') return
  try { const n = new win.Notification(who, { body: text, tag: path || who }); n.onclick = () => { win.focus?.(); n.close?.(); if (path) go(path) } } catch {} // (Android: only for a service worker)
}

/** Puts `text` where it can be pasted from; false when the browser would not. */
export async function copy(text, win = globalThis) {
  try { await win.navigator.clipboard.writeText(text); return true } catch {}
  const t = Object.assign(win.document.createElement('textarea'), { value: text, readOnly: true, style: 'position:fixed;top:0;opacity:0;font-size:16px' }), had = win.document.activeElement
  win.document.body.append(t); t.select()
  try { return win.document.execCommand('copy') } catch { return false } finally { t.remove(); had?.focus?.({ preventScroll: true }) }
}

/** The system's own way to pass a link on; where there is none, the link is copied and `say('copied')` tells so. */
export async function share({ url, text }, say, win = globalThis) {
  if (win.navigator.share) {
    try { await win.navigator.share({ url, text }); return } catch (e) { if (e.name === 'AbortError') return } // (closed without sending: that was their answer)
  }
  if (await copy(url, win)) say('copied'); else say('link', url)
}

/** Is it a person? Opens our own /human in `box` (a <dialog>) and always answers, once: a token, or '' when it was closed.
 *  Most people are let in without being asked anything: the box is seen when the page says so, or when it takes very long. */
export function person(box, done, win = globalThis) {
  let frame = null, late = 0
  const seen = () => { clearTimeout(late); box.toggleAttribute('data-unseen', false) }
  const end = (token) => { if (!frame) return; seen(); frame.remove(); frame = null; if (box.open) box.close(); done(token) }
  // only our own page, and only the one opened here: anybody can send this window a message
  win.addEventListener('message', (e) => {
    if (!frame || e.origin !== win.location.origin || e.source !== frame.contentWindow || !['human', 'human-seen'].includes(e.data?.warren)) return
    if (e.data.warren === 'human-seen') return seen()
    end(typeof e.data.token === 'string' ? e.data.token : '')
  })
  box.addEventListener('close', () => end(''))
  return () => {
    if (frame) return
    frame = Object.assign(win.document.createElement('iframe'), { src: '/human', title: box.getAttribute('aria-label') })
    box.toggleAttribute('data-unseen', true); late = setTimeout(seen, 10_000); box.append(frame); box.showModal()
  }
}
