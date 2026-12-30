// What a browser has to do for the engine: hand in touches, keys, words, photos and films. No layout, no looks.
import init, { Warren, tape, worlds } from './pkg/warren_web.js'
import { follow } from './address.js'
import { aloud } from './aloud.js'
import { copy, foreign, mayRing, person as human, player, ring, share } from './asks.js'
import { bringer } from './bring.js'
import { reels } from './clips.js'
import { heard, resting } from './rest.js'
import { ending, fetched, what } from './send.js'
import { file } from './files.js'
import { last as lastWindow, opening, plain } from './first.js'
import { fresh, keeper, THEIRS } from './keep.js'
import { placeName, settle } from './lang.js'
import { atHome, forGood, holder, stillThere } from './who.js'
import { carries, together, trial } from './together.js'
import { called, clean, draw, FIT, fit as fitted, piece } from './photo.js'
import { bench, pieces } from './unpack.js'
import { blinded, breath, hint, instead, keyboard, lost, mayStartAgain, opener, orStops, paints, seekKeys, seeks, small, steady, twice } from './phone.js'
const trying = trial() // (read before the address is another)

const $ = (s) => document.querySelector(s)
let canvas = $('canvas') // (another one when it does not open on this: `twice`)
const fields = { one: $('input[type=text]'), lines: $('textarea'), secret: $('input[type=password]') }, picked = $('input[type=file]')
let typing = fields.one
const kit = new URL(document.body?.dataset.kit ?? '/kit/', location.href).href
// what the app itself is written in, and where Thai may break a line. Every other typeface and list comes when a page needs it (bring.js)
const FIRST = ['inter-400', 'inter-700', 'thai-400', 'thai-700', 'words/thaidict']
const px = () => Math.min(devicePixelRatio || 1, 2.5)

/** Pictures are made ready beside the window (unpack.js), and handed to the engine one or two in a frame (`take`): ten that come at once are ten frames, not one that lasts as long. */
const helper = () => new Worker(file('unpack.js'), { type: 'module' }), unpack = bench({ make: helper })
let calm = false // what is asked for now can wait
const get = (u) => fetch(u, calm ? { priority: 'low' } : undefined).then((r) => (r.ok ? r : Promise.reject(new Error(`${r.status} ${u}`))))
const warmed = get(file('shaders.json')).then((r) => r.json()).then((paints) => new Promise((done) => { const k = helper(); k.onmessage = done; k.onerror = done; setTimeout(done, 4000); k.postMessage({ paints }) })).catch(() => {}) // (shaders.js: how the card paints, made while the engine is on its way)

// ---- who is here (who.js), and what is kept of them (keep.js). Somebody who came in by our sign-in page (/login) has a session and no
// house in this browser yet, so it is given an empty one of theirs, and fills it from the server
const askMe = () => fetch('/api/me', { credentials: 'same-origin' }), askWho = () => fetch('/app/who', { credentials: 'same-origin' }).then((r) => r.json())
const html = document.documentElement, page = { who: html.dataset.who, key: html.dataset.key }; delete html.dataset.key
/** A browser told to keep nothing throws as soon as one looks. */
const notes = (which) => { try { return globalThis[which] } catch { return {} } }, local = notes('localStorage'), tab = notes('sessionStorage')
const TH = settle({ picked: local['warren:lang'] }) === 'th'
for (const k of ['house', 'last', 'houseBeforeEras']) delete local[k] // (where it lay open, before it was locked)
const store = (() => { try { return globalThis.caches } catch {} })(); store?.delete('warren-photos').catch(() => {})
const kept = keeper(store ?? null), photos = new Map() // photos picked since this page was opened: a browser that keeps nothing still shows and sends them
for (const i of document.querySelectorAll('#first .under img')) { const none = () => i.remove(); if (i.complete && !i.naturalWidth) none(); else i.addEventListener('error', none) } // (nobody by that name, or a page without any picture)
const box = $('#first') ?? document.createElement('div'), tone = matchMedia('(prefers-color-scheme: dark)'), left = lastWindow({ kept, box })
const about = (at) => ({ at, w: innerWidth, h: innerHeight, dark: tone.matches })
let shut = false // it cannot be opened here (`stuck`): what is said about that stays
const wait = (n) => { if (n > 1 && !shut) { const o = $('#note'); o.textContent = TH ? 'ยังติดต่อ Warren ไม่ได้ กำลังลองอีกครั้ง' : 'Warren cannot be reached yet. Trying again'; o.hidden = false } return new Promise((r) => setTimeout(r, Math.min(15_000, 1000 * 2 ** (n - 1)))) }
const someone = atHome({ page, kept, ask: askWho, tab: () => (tab.tab ??= fresh()), opened: () => left.show(about(location.pathname)), wait }).then(async (it) => {
  if (it.who) delete tab.tab
  if (it.who && !it.house && !(it.me = await named())) { it.ended = true; kept.forget() } // (it ended in this very moment)
  if (!shut) $('#note').hidden = true
  return it
})
/** What they are called, for the empty house. */
async function named() { for (let n = 1; ; n++) { const r = await askMe().catch(() => null); if (r?.status === 401 || r?.status === 403) return null; const me = r?.ok ? (await r.json().catch(() => null))?.me : null; if (me) return me; await wait(n) } }
const empty = (me) => JSON.stringify({ ...JSON.parse(sample), account: { rooms: [{ id: me.id, name: me.displayName || me.username, handle: me.username }] } })

let w = null
const early = [] // came before the engine was open
const ROOM = { 'inter-400': 'room', 'thai-400': 'roomth' } // the same two in the fields of the browser's own
const give = (name, bytes) => { if (ROOM[name]) document.fonts.add(new FontFace(ROOM[name], bytes)); if (!w) early.push([name, bytes]); else if (name.startsWith('words/')) w.words(name.slice(6), bytes); else w.font(name, bytes) }
const bring = bringer({ get: (name) => get(file(name.startsWith('words/') ? `${name}.bin` : `fonts/${name}.ttf`)).then(async (r) => new Uint8Array(await r.arrayBuffer())), give, came: () => w?.came() })
/** It cannot be opened here: that is said, with the way there is instead, and nothing below this happens. */
function stuck(why) {
  const s = instead(why === 'paint' ? why : 'open', location.pathname, TH, navigator.userAgent), o = $('#note'), b = document.createElement('button')
  shut = true; if (why !== 'paint') console.error(why); b.type = 'button'; b.textContent = s.press; b.onclick = () => (s.to ? location.assign(s.to) : location.reload()); o.replaceChildren(s.text, b); o.hidden = false
  return new Promise(() => {})
}
steady($('meta[name=viewport]'))
if (!paints() && (await breath(), !paints())) await stuck('paint')
const [, sample, home] = await Promise.all([init({ module_or_path: fetch(file('pkg/warren_web_bg.wasm')) }), get(file('house.json')).then((r) => r.text()), someone, bring(FIRST)]).catch(stuck)
const size = () => [document.body.clientWidth, innerHeight, px()]
const ended = home.ended
await warmed
const opened = await twice(canvas, (c) => orStops(() => Warren.open(c, ...size(), home.house ?? (home.me ? empty(home.me) : ''), sample))).catch(stuck); canvas = opened[0]
w = heard(opened[1], ['frame', 'idle', 'quiet', 'news', 'need', 'at', 'spoken', 'top_dark', 'names', 'house', 'film_long', 'card', 'clock', 'film', 'clip'], () => rest?.stir())
let rest = null // when it is painted (rest.js)
for (const f of early.splice(0)) give(...f)

const inset = document.body.appendChild(Object.assign(document.createElement('i'), { style: 'position:fixed;visibility:hidden;padding:env(safe-area-inset-top) 0 env(safe-area-inset-bottom)' }))
// (a phone on its side: what is beside the notch stays free, see `body` in index.html. The engine counts from where its window begins)
let fits = '', side = 0
const seen = () => `${innerWidth} ${innerHeight} ${devicePixelRatio}`, spot = (e) => [e.clientX - side, e.clientY]
function fit() {
  const [a, b, k] = size(); fits = seen(); side = document.body.getBoundingClientRect().left
  const s = getComputedStyle(inset)
  canvas.width = Math.round(a * k); canvas.height = Math.round(b * k)
  w.resize(a, b, k, parseFloat(s.paddingTop) || 0, parseFloat(s.paddingBottom) || 0)
}
addEventListener('resize', fit); fit()
const dark = matchMedia('(prefers-color-scheme: dark)'), manner = () => w.manner(TH ? 'th' : 'en', dark.matches)
dark.addEventListener('change', manner); manner()
const less = matchMedia('(prefers-reduced-motion: reduce)'), hush = () => w.still(less.matches)
less.addEventListener('change', hush); hush()
const front = () => w.front(!document.hidden && document.hasFocus())
for (const e of ['focus', 'blur']) addEventListener(e, front); document.addEventListener('visibilitychange', front)
keyboard((h) => w.keyboard(h))

const WORLDS = JSON.parse(worlds()), films = new Map()
function film(i) {
  let f = films.get(i)
  if (!f) {
    const v = Object.assign(document.createElement('video'), { muted: true, loop: true, playsInline: true, src: `${kit}scenes/${WORLDS[i]}.mp4` })
    films.set(i, (f = { v, new: false }))
    const next = () => { f.new = true; rest?.wake() }, seen = () => { next(); v.requestVideoFrameCallback(seen) }
    v.requestVideoFrameCallback ? v.requestVideoFrameCallback(seen) : v.addEventListener('timeupdate', next)
  }
  return f
}
// (what was made here is only in this browser; the rest is where its address says)
const clips = reels((id, v, wide, high) => w.clip(id, v, wide, high), async (u) => (u.startsWith('my-') ? URL.createObjectURL(await picture(u)) : place(u)), () => rest?.wake())

// ---- the address bar. Going back is the engine's own Back when that leads to the same place, so both keep one trail
if (ended && !location.pathname.startsWith('/app/@')) history.replaceState(null, '', '/app/login')
const bar = follow((path, back) => { if (back) { w.key('back'); if (w.at() === path) return } w.go(path) })
let from = null // where the finger came down: moved further than the engine calls a tap, it is a slide

// ---- the way to the server: it carries what the engine asks for and understands none of it
let line = null
let waits = 0 // how many answers are on their way
const answer = (id, r) => { waits++; return r.then(async (r) => w.answer(id, r.status, await r.text()), () => w.answer(id, 0, '')).finally(() => waits--) }
// (what somebody wrote goes on its way also when they close the page in the same moment: `keepalive`, which has room for 64 KB)
const call = (a) => answer(a.id, fetch(a.path, { method: a.method, credentials: 'same-origin', keepalive: a.method !== 'GET' && (a.body?.length ?? 0) < 10_000, headers: { 'X-Warren': '1', ...(a.body ? { 'Content-Type': 'application/json' } : {}) }, body: a.body ?? undefined }))
// (a film, a song and a file go as they are)
const upload = (a) => answer(a.id, picture(a.key).then((b) => (a.name || a.kind === 'song' || a.key.endsWith('.mp4') ? b : a.cut ? piece(b, a.cut, FIT[a.kind]) : fitted(b, a.kind))).then((b) => { const f = new FormData(); f.append('kind', a.kind); f.append('file', b, a.name ?? (a.kind === 'song' ? 'song' : a.key.endsWith('.mp4') ? 'clip.mp4' : called(b))); return fetch('/api/uploads', { method: 'POST', credentials: 'same-origin', headers: { 'X-Warren': '1' }, body: f }) }))
/** A file somebody sent. A browser puts it with its downloads and shows that itself; one from another place it would only open, so that is fetched first. */
async function paper(a) {
  const own = a.url.startsWith('my-'), far = /^https:/.test(a.url)
  try { const u = own || far ? URL.createObjectURL(own ? await picture(a.url) : await (await get(a.url)).blob()) : a.url; fetched(a.name, u); if (u !== a.url) setTimeout(() => URL.revokeObjectURL(u), 60_000); w.paper_is(2) } catch { w.paper_is(0) }
  serve()
}
/** The picture for links to your page (docs/api.md §4, "The card"): bare, with the number of the page it was painted from. */
const card = (a) => answer(a.id, (async () => {
  while (!alone(4000)) await new Promise((r) => setTimeout(r, 1000)) // (it takes a tenth of a second and more, all in one go: not while somebody scrolls)
  const px = w.card(a.n); if (px.length !== a.w * a.h * 4) throw new Error('nothing was painted')
  const c = document.createElement('canvas'); [c.width, c.height] = [a.w, a.h]; c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(px.buffer, px.byteOffset, px.length), a.w, a.h), 0, 0)
  const b = await new Promise((y) => c.toBlob(y, 'image/jpeg', a.good / 100)); if (!b) throw new Error('nothing was written')
  return fetch(a.path, { method: 'PUT', credentials: 'same-origin', headers: { 'X-Warren': '1', 'Content-Type': 'image/jpeg', 'X-Warren-Page': String(a.rev) }, body: b })
})())
function socket(on) {
  const old = line; line = null; old?.close()
  if (!on) return
  const s = (line = new WebSocket(`${location.origin.replace('http', 'ws')}/gateway`))
  let opened = false
  // (ENDED is said before a line is closed for good: the close itself can take ten seconds to arrive)
  s.onopen = () => { opened = true; if (s === line) w.socket(true) }; s.onmessage = (e) => { if (s === line) { came = performance.now(); if (e.data.startsWith('{"t":"ENDED"')) return whose(); w.heard(e.data); idle() } }; s.onclose = (e) => { if (s === line) { line = null; w.socket(false); if (forGood(opened, e.code)) whose() } }
}
/** Whose window is it now? (Also when the tab comes back after a while: a login can have ended meanwhile.) */
async function whose() {
  const mine = holder(w.house()); if (!mine) return
  const now = await stillThere(mine, askMe); if (holder(w.house()) !== mine) return
  if (now === 'ended') { w.ended(); serve() } // (it asks to forget them)
  if (now === 'other') location.reload() // (what is kept here opens for nobody else)
}
let away = 0
addEventListener('visibilitychange', () => { if (document.hidden) away = Date.now(); else if (away && Date.now() - away > 30_000) whose() })
addEventListener('pageshow', (e) => e.persisted && whose())
// ---- pictures: on this machine, among the app's own, or the server's. A name may end in "#" and how it is shaped
const place = (key) => (key.startsWith('scene/') ? (file(key) !== key ? file(key) : `${kit}scenes/${key.slice(6)}.jpg`) : key.startsWith('era/') || /^(\/|https:)/.test(key) ? file(key.split('#')[0]) : `${kit}pfp/${key}.jpg`)
// (how it is shaped, behind the #, is not part of its name)
const picture = async (all, key = all.split('#')[0]) => (key.startsWith('my-') ? (photos.get(key) ?? (await kept.get(key))?.blob ?? Promise.reject(key)) : (await get(place(all))).blob())
/** One emoji, or ("=ゆ", in bold "=!ゆ") a letter the app's own fonts lack, in white: the engine gives it the colour of the words. */
function emoji(e, n = 96) {
  const x = new OffscreenCanvas(n, n).getContext('2d', { willReadFrequently: true })
  if (e.length > 1 && e[0] === '=') {
    const bold = e[1] === '!' && e.length > 2; x.font = `${bold ? 700 : 400} ${n / 1.1}px system-ui, "Hiragino Sans", "Noto Sans CJK JP", sans-serif`; x.fillStyle = '#fff'; x.textAlign = 'center'
    x.fillText(e.slice(bold ? 2 : 1), n / 2, n * 0.8, n)
    const p = new Uint8Array(x.getImageData(0, 0, n, n).data.buffer); for (let i = 0; i < p.length; i += 4) p[i] = p[i + 1] = p[i + 2] = p[i + 3]
    return { w: n, h: n, px: p }
  }
  x.font = `${n * 0.75}px "Apple Color Emoji","Segoe UI Emoji","Noto Color Emoji",sans-serif`
  const m = x.measureText(e), bw = m.actualBoundingBoxLeft + m.actualBoundingBoxRight, bh = m.actualBoundingBoxAscent + m.actualBoundingBoxDescent, k = Math.min(1, (n - 2) / Math.max(bw, bh, 1))
  x.translate(n / 2, n / 2); x.scale(k, k); x.fillText(e, (m.actualBoundingBoxLeft - m.actualBoundingBoxRight) / 2, (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2)
  const p = new Uint8Array(x.getImageData(0, 0, n, n).data.buffer); for (let i = 0; i < p.length; i += 4) if (p[i + 3] < 255) for (let j = i; j < i + 3; j++) p[j] = (p[j] * p[i + 3]) / 255
  return { w: n, h: n, px: p }
}
/** Emoji still to be drawn. The system takes two ms for one, and a feed has sixty: so each frame draws the few it has room for. */
const signs = [], sign = (e, n) => new Promise((done, fail) => { signs.push(() => { try { done(emoji(e, n)) } catch (x) { fail(x) } }); rest?.wake() })
function draws(most = first.on ? 12 : 4) { for (const t = performance.now(); signs.length && performance.now() - t < most; ) signs.shift()() }
const want = async (key) => (key.startsWith('emoji:') ? sign(key.slice(6)) : key.startsWith('emoji+:') ? sign(key.slice(7), 320) : unpack(await picture(key), key.startsWith('era/') ? 8192 : 1400))

const arrived = []
/** What has come is given to the engine, no more than a frame has room for: a large photo in pieces. (Behind what stands there until the engine does, nobody
 *  sees a frame; and the first picture of a film, from this number up, goes in whole) */
const FILM = 1 << 26
function take(most = first.on ? 8e6 : 2e6) {
  for (let n = 0; arrived.length && n < most; ) {
    const a = arrived[0], [id, p] = a
    if (p.solid === undefined || id >= FILM) { n += p.px.length; w.photo(id, p.w, p.h, p.solid === undefined ? p.px : p.px.subarray(0, p.w * p.h * 4)) }
    else { a[2] ??= pieces(p.w, p.h); const [from, to] = a[2].shift(); n += to - from; w.photo_part(id, p.w, p.h, from, p.px.subarray(from, to), p.solid); if (a[2].length) continue }
    arrived.shift(); under--
  }
}

const faces = new Set(['page-sarabun']); new FontFace('page-sarabun', `url(${file('fonts/sarabun.ttf')})`).load().then((x) => document.fonts.add(x), () => {})
// ---- what stands here until the engine does (first.js)
let under = 0, came = 0 // how much of what is on the screen is still on its way; when something last came over the line
const later = [], asked = location.pathname, person = asked.startsWith('/app/@')
const first = opening({ box, press(x, y) { bar.hand('tap'); w.down(x - side, y); w.up(); serve() }, gone() { const rest = () => { calm = true; bring(later.splice(0)); calm = false }; if (navigator.connection?.saveData) addEventListener('pointerdown', rest, { once: true }); else rest() } })
// (kept once a place has settled, and when leaving; not where somebody has scrolled: it opens at its top again, and the picture would slide away)
const rolled = new Set(), tried = {}, roll = () => rolled.add(w.at())
for (const e of ['wheel', 'touchmove']) addEventListener(e, roll, { passive: true }); addEventListener('keydown', (e) => /^(Page|Arrow|Home|End| )/.test(e.key) && roll())
function keep() { if (kept.place !== THEIRS) return; const at = w.at(), quiet = performance.now() - came; if (first.on || rolled.has(at) || quiet < 6000 || !plain(JSON.parse(w.spoken()), quiet)) return; fit(); w.frame(0); left.keep(canvas, about(at)); tried[at] = 9 }
setInterval(() => { const at = w.at(); if (document.hidden || first.on || !alone(2000) || performance.now() - came < 6000 || (tried[at] ??= 0) > 4) return; tried[at]++; keep() }, 2500)
addEventListener('visibilitychange', () => document.hidden && keep())
// ---- what a browser does its own way (asks.js)
const NOTES = { ended: TH ? 'ออกจากระบบแล้ว เข้าใหม่อีกครั้งได้เลย' : 'You have been signed out. You can sign in again', copied: TH ? 'คัดลอกลิงก์แล้ว' : 'Link copied', link: '', bell: TH ? 'เบราว์เซอร์ปิดการแจ้งเตือนของ Warren ไว้ เปิดได้ที่สัญลักษณ์หน้าที่อยู่เว็บ' : 'Your browser blocks notifications from Warren. You can allow them at the sign before the address', unread: TH ? 'เปิดรูปนี้ไม่ได้ เลยยังไม่ได้ใส่ให้ ลองใช้รูป JPEG หรือ PNG' : 'This picture could not be opened, so it was not added. Try a JPEG or PNG' }
let noted = 0
function note(what, text = NOTES[what]) { const n = $('#note'); n.textContent = text; n.hidden = false; clearTimeout(noted); noted = setTimeout(() => (n.hidden = true), what === 'link' ? 15000 : what === 'copied' ? 4000 : 8000) }
if (ended) note('ended')
// a song that came with the app, one picked on this device, or an address
const tune = (u) => (u.startsWith('song/') ? file(u) : u.startsWith('my-') ? picture(u).then((b) => URL.createObjectURL(b)) : u)
const song = player(new Audio(), (at, length, on) => w.song(at, length, on), tune, (u) => foreign(u) && (leave(u), true))
let due = false // a field was asked for that is not drawn yet. (Known before anything is served: whoever was signed out begins at one)
const askToRing = mayRing((may) => { w.bell(may); serve() }), leave = opener()
const check = human($('dialog'), (token) => { w.human(token); serve() })

// ---- talking, and what is on together. (Asked for in the same moment as something was pressed: only then does a browser ask which window is to be shown)
const us = together({ pics: $('#pics'), box: $('#show'), read: () => import(/* @vite-ignore */ file('live.js')), said: (t) => { w.live_said(t); idle() }, showed: (t) => { w.show_said(t); idle() }, tone: trying })
w.carries(carries())

// ---- where one is, in words: the title, and what the window in words is called
let here = '', unread = 0
const where = (path) => placeName(path, JSON.parse(w.house()), TH ? 'th' : 'en')
const title = () => { document.title = `${unread ? `(${unread}) ` : ''}${here ? `${here} | ` : ''}Warren` }
// ---- the window in words (aloud.js), for whoever listens or uses only the keys
const voice = aloud({
  box: $('main'), log: $('#log'), list: () => JSON.parse(w.spoken()), say: TH ? { up: 'เลื่อนขึ้น', down: 'เลื่อนลง' } : { up: 'Scroll up', down: 'Scroll down' },
  press(x, y) { bar.hand('tap'); w.down(x, y); w.up(); serve() }, field: () => (typing.hidden ? null : typing),
  scroll(by) { bar.hand('slide'); const x = innerWidth / 2, y = innerHeight / 2; for (let i = 0; i < 10; i++) w.wheel(x, y, 0, (-by * innerHeight) / 10, 1); w.wheel(0, 0, 0, 0, 2) },
})
const listen = $('#listen')
function speak() { if (voice.on) return; local.aloud = '1'; listen.hidden = true; voice.start() }
if (!TH) listen.textContent = 'Read this page aloud'
listen.addEventListener('click', () => { speak(); $('main').focus() })

// ---- keeping: a moment after anything has changed, and before the page goes away
let over = false, saving = Promise.resolve()
function keepSoon() { clearTimeout(save); save = 0; saving = saving.then(keepHouse, keepHouse) }
async function keepHouse() {
  const who = holder(w.house())
  // somebody has just signed in here: from now on it is kept for them, with the key of their login (none to be had: at the next change)
  if (who && kept.place !== THEIRS) { const now = await askWho().catch(() => null); if (now?.who !== who || holder(w.house()) !== who) return; delete tab.tab; await kept.move(THEIRS, now.key); over = false }
  if (who || !over) kept.put('house', w.house())
}
/** Whoever was here has left. What stands on the window now is what was there before they came, and it is not kept again. */
function forget() { over = true; clearTimeout(save); save = 0; photos.clear(); left.forget(); w.left(); kept.forget() }
// (words that were typed and not sent are no change the engine speaks of: they are kept when the window is put away, not at every letter)
let wrote = false
addEventListener('visibilitychange', () => { if (document.hidden && (save || wrote)) { wrote = false; keepSoon() } })
// (seen: a page that closes takes a locked write with it that is only just beginning, so the last quarter of a second is missing here the
// next time. What was written in it is on the server: see `call`)
addEventListener('pagehide', () => { if (save) keepSoon() })

let written = false // the field is a page that is written on
let save = 0, minute = -1
/** Everything the engine wants, done at once: a phone only opens its keyboard inside the touch that asked for it. */
let touched = 0; for (const e of ['pointerdown', 'pointermove', 'wheel', 'keydown']) addEventListener(e, () => { touched = performance.now() }, { passive: true, capture: true })
/** Nobody has been at it for so long. */
const alone = (ms) => performance.now() - touched > ms
let grew = false; document.addEventListener('fullscreenchange', () => { if (grew && !document.fullscreenElement) { grew = false; w.key('small'); serve() } })
function serve() {
  const n = JSON.parse(w.news()), f = n.field, now = f ? (f.secret ? fields.secret : f.lines ? fields.lines : fields.one) : typing
  if (now !== typing) { const had = document.activeElement === typing; typing.hidden = true; typing.value = ''; typing = now; if (had && f) { typing.hidden = false; typing.focus() } }
  typing.hidden = !f
  if (f) {
    const face = f.face && `page-${f.face}`
    if (face && !faces.has(face)) { faces.add(face); /* (without the emoji some of them have drawn: those are the coloured ones, as they will be when it is sent) */ new FontFace(face, `url(${file(`fonts/${f.face}.ttf`)})`, { unicodeRange: 'U+0-1EFFF' }).load().then((x) => document.fonts.add(x), () => faces.delete(face)) }
    const ink = `rgb(${f.ink.map((c) => Math.round(c * 255)).join(' ')})`
    // on a phone nothing is typed smaller than 16: an iPhone zooms into it
    const touch = matchMedia('(pointer: coarse)').matches; Object.assign(typing.style, { fontFamily: face ? `"${face}", page-sarabun, roomth` : '', fontSize: (touch && !f.page && (!face || f.lines) ? Math.max(16, f.size) : f.size) + 'px', fontWeight: f.bold ? 700 : 400, lineHeight: f.page || (f.lines && f.lead > 0) ? Math.round(f.size * f.lead * devicePixelRatio) / devicePixelRatio + 'px' : f.lines ? '1.4' : f.h + 'px', color: ink, caretColor: ink, left: f.x - (f.page ? 10 : 0) + 'px', top: f.y - (f.page ? 18 : 0) + 'px', width: f.w + 'px', height: f.h + 'px',
      // a page is as high as its lines, and seen as far as there is room for it: a finger or a wheel over it moves what it lies on. (Some letters reach out of their line: there is a little more of it on every side)
      clipPath: f.page ? `inset(${Math.max(0, f.band[0] - f.y + 18)}px 0 ${Math.max(0, f.y + f.h + 18 - f.band[1])}px)` : f.band[1] > f.band[0] ? `inset(${Math.max(0, f.band[0] - f.y)}px 0 ${Math.max(0, f.y + f.h - f.band[1])}px)` : '', padding: f.page ? '18px 10px' : '', overflow: f.page ? 'hidden' : '', touchAction: f.page ? 'none' : '' }); written = f.page
    if (typing.value !== f.text && !composing) typing.value = f.text
    typing.dataset.id = f.id; hint(typing, f.id)
  } else if (document.activeElement === typing) typing.blur()
  for (const [id, key] of n.wants) { under++; want(key).then((p) => { arrived.push([id, p]); rest?.wake() }, () => { under--; w.missed(id) }) }
  // (until the window is all there, these are only for the small pages inside its pictures, and can wait: see `frame`)
  const more = n.files.concat(n.ahead ?? []); if (more.length) { if (first.on) later.push(...more); else bring(more) }
  for (const a of n.asks) {
    if (a.do === 'focus') due = true
    if (a.do === 'blur') { due = false; typing.blur() }
    if (a.do === 'pick' && a.from === 'song') $('#tune').click()
    else if (a.do === 'pick') { picked.multiple = a.most > 1; picked.accept = a.files ? '' : 'image/*,video/mp4,video/quicktime'; most = a.most; picked.click() }
    if (a.do === 'paper') paper(a)
    // (the same choice the website's own pages go by: lang.js; the window's few words follow the next time it is opened)
    if (a.do === 'lang') a.lang ? (local['warren:lang'] = a.lang) : delete local['warren:lang']
    if (a.do === 'tick') navigator.vibrate?.(8)
    // (a film has the whole screen. Where a browser does not let it, it has the whole window)
    if (a.do === 'whole') { if (a.on) { if (!document.fullscreenElement) { grew = true; document.documentElement.requestFullscreen?.().catch(() => { grew = false }) } } else if (grew) { grew = false; if (document.fullscreenElement) document.exitFullscreen().catch(() => {}) } }
    if (a.do === 'save') { save ||= setTimeout(keepSoon, 250) } // (never put off by what comes after)
    if (a.do === 'forget') forget()
    if (a.do === 'call') call(a)
    if (a.do === 'upload') upload(a)
    if (a.do === 'socket') socket(a.on)
    if (a.do === 'tell' && line?.readyState === 1) line.send(a.text)
    if (a.do === 'at') { bar.at(a.path); here = where(a.path); voice.at(here); title() }
    if (a.do === 'song') song(a)
    if (a.do === 'share') share(a, note)
    if (a.do === 'copy') copy(a.text).then((ok) => { if (!ok) note('link', a.text) }) // (the engine has said that it is copied)
    if (a.do === 'human') check()
    if (a.do === 'allow') a.what === 'bell' ? note('bell') : us.again()
    if (a.do === 'hand') us.hand(a.text)
    if (a.do === 'card') card(a)
    if (a.do === 'open') leave(a.url)
    if (a.do === 'badge') { unread = a.n; title(); navigator.setAppBadge?.(a.n).catch(() => {}) }
    if (a.do === 'ring') ring(a, (path) => { w.go(path); serve() })
    if (a.do === 'notify') askToRing()
  }
  if (n.live) us.want(n.live)
  if (n.show) us.show(n.show)
  if (due && f) { due = false; typing.focus(); f.id === 'word' ? typing.select() : typing.setSelectionRange(1e6, 1e6); w.typing(true); caret() }
  for (const i of n.films) { const { v } = film(i); if (v.paused && !document.hidden) v.play().catch(() => {}) }
  for (const [i, { v }] of films) if (!n.films.includes(i) && !v.paused) v.pause()
  clips.take(n.clip, n.flicks)
}

let composing = false
/** Where the caret is on a page: the engine keeps that line in sight. */
const caret = () => { if (written && document.activeElement === typing) w.caret_on(typing.selectionEnd ?? typing.value.length) }
addEventListener('selectionchange', caret); document.addEventListener('selectionchange', caret)
for (const t of Object.values(fields)) {
  t.addEventListener('compositionstart', () => (composing = true))
  t.addEventListener('compositionend', () => { composing = false; w.typed(t.value, false) })
  t.addEventListener('input', () => { if (t === typing) { wrote = true; w.typed(t.value, false); caret() } })
  t.addEventListener('blur', () => { if (t !== typing) return; done(); w.typing(false); if (!voice.on) canvas.focus({ preventScroll: true }) })
  t.addEventListener('focus', () => { if (voice.on && t === typing) w.typing(true) }) // (reached with the keys)
  t.addEventListener('keydown', (e) => {
    if (e.isComposing) return
    // (names are being offered for an @: these keys choose among them)
    const k = w.names() && { ArrowUp: 'up', ArrowDown: 'down', Tab: 'tab', Escape: 'escape' }[e.key]; if (k) { e.preventDefault(); e.stopPropagation(); w.key(k); return serve() }
    if (e.key === 'ArrowUp' && !t.value && w.mend_last()) { e.preventDefault(); e.stopPropagation(); return serve() }
    if (written && t === typing) { if (e.key === 'Enter') { if (e.metaKey || e.ctrlKey) { e.preventDefault(); w.key('send'); serve() } e.stopPropagation(); return voice.stir() } }
    else if (e.key === 'Enter' && !e.shiftKey && !(t === fields.lines && t.dataset.id === 'word' && matchMedia('(pointer: coarse)').matches)) { e.preventDefault(); bar.hand('tap'); w.typed(t.value, true); serve() } if (e.key === 'Escape') { w.key('escape'); serve() } if (e.key !== 'Tab') e.stopPropagation(); voice.stir()
  })
}
// a finger that goes over a page moves it, as it does beside the words; one that only presses puts the caret there
{ let at = null, goes = false; const t = fields.lines
  t.addEventListener('pointerdown', (e) => { at = written && e.pointerType !== 'mouse' && e.isPrimary ? spot(e) : null; goes = false })
  t.addEventListener('pointermove', (e) => { if (!at) return; const p = spot(e); if (!goes && Math.hypot(p[0] - at[0], p[1] - at[1]) > 9) { goes = true; bar.hand('slide'); t.setPointerCapture(e.pointerId); w.down(...at) } if (goes) w.move(...p) })
  t.addEventListener('pointerup', () => { if (goes) { w.up(); serve() } at = null; goes = false })
  t.addEventListener('pointercancel', () => { if (goes) w.cancel(); at = null; goes = false }) }
canvas.addEventListener('contextmenu', (e) => { e.preventDefault(); w.second(...spot(e)); serve() })
// a second finger: what is on the page goes with both (`both`), else the first goes on alone
// a finger or a mouse: some machines have both, and it is whichever was last put down
let finger = matchMedia('(pointer: coarse)').matches; w.fingers(finger); if (!finger) w.keyed(seekKeys())
const hand = (e) => { const f = e.pointerType !== 'mouse'; if (f !== finger) w.fingers((finger = f)) }
if (small()) { w.room(96 << 20); addEventListener('visibilitychange', () => document.hidden && w.ease()) } // (a phone ends a page that takes up too much, most of all one nobody looks at)
/** On a phone Enter begins a new line, also at the very end, where somebody only meant to be done: that one is not kept. */
const done = () => { if (typing.hidden || typing.dataset.id !== 'word' || !/\n\s*$/.test(typing.value)) return; typing.value = typing.value.trimEnd(); w.typed(typing.value, false) }
let one = null, two = null, both = false; const pinch = () => { both = w.pinch(...one.at, ...two.at) }
canvas.addEventListener('pointerdown', (e) => {
  if (e.button) return
  e.preventDefault(); hand(e); done(); canvas.setPointerCapture(e.pointerId); const it = { id: e.pointerId, at: spot(e) }
  if (one && !e.isPrimary) { if (!two) { two = it; pinch(); serve() } return }
  one = it; from = it.at; bar.hand('tap'); w.down(...it.at); serve()
})
canvas.addEventListener('pointermove', (e) => {
  if (!e.buttons) return (canvas.style.cursor = w.points(...spot(e)) ? 'pointer' : '')
  const it = one?.id === e.pointerId ? one : two?.id === e.pointerId ? two : null; if (!it) return
  it.at = spot(e); if (two) return pinch()
  if (from && Math.hypot(it.at[0] - from[0], it.at[1] - from[1]) > 7) { from = null; bar.hand('slide') }
  w.move(...it.at)
})
const lift = (e, end) => { const last = two?.id === e.pointerId; if (one?.id !== e.pointerId && !(last && both)) { if (last) two = null; return } one = two = null; both = false; end(); serve() }
canvas.addEventListener('pointerup', (e) => lift(e, () => w.up()))
// (the system took the touch: a call that comes in, its own gesture from the edge. Nothing was pressed)
canvas.addEventListener('pointercancel', (e) => lift(e, () => w.cancel()))
let still = 0
for (const v of [canvas, fields.lines]) v.addEventListener('wheel', (e) => {
  if (v !== canvas && !written) return
  e.preventDefault()
  // (two fingers spread on a trackpad come as a wheel with Ctrl)
  if (e.ctrlKey && w.closer(Math.exp(Math.max(-20, Math.min(20, -e.deltaY)) * 0.01))) return serve()
  bar.hand('slide'); w.wheel(...spot(e), -e.deltaX, -e.deltaY, 1)
  clearTimeout(still); still = setTimeout(() => w.wheel(0, 0, 0, 0, 2), 90) // a browser never says when the fingers lift
}, { passive: false })
// Cmd or Ctrl and K: to somebody, or to some talk, by typing. Whatever one writes in just now (by its place on the keyboard: on a Thai one it is another letter)
addEventListener('keydown', (e) => { if (seeks(e)) { e.preventDefault(); e.stopPropagation(); w.key('find'); serve(); voice.stir() } }, true)
addEventListener('keydown', (e) => {
  if (e.key === 'Tab') return speak()
  if (e.key === 'PageDown' || e.key === 'PageUp') { e.preventDefault(); return voice.scroll(e.key === 'PageUp' ? 'up' : 'down') }
  if ($('main').contains(e.target) && !/^(Arrow|Escape)/.test(e.key)) return // (Enter and Space press what has the focus)
  const k = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', Escape: 'escape', Backspace: 'delete', Delete: 'delete' }[e.key] ?? ((e.metaKey || e.ctrlKey) && typing.hidden && e.key.toLowerCase() === 'z' ? (e.shiftKey ? 'redo' : 'undo') : undefined)
  bar.hand(k && k !== 'escape' ? 'slide' : 'tap')
  if (k) w.key(k)
  else if (e.key.length === 1 && !e.metaKey && !e.ctrlKey && !typing.hidden && typing.dataset.id !== 'word') { typing.focus(); w.typing(true) }
  serve(); voice.stir()
})
/** Pictures somebody chose, dropped or pasted. What is kept, and later sent, is a new drawing of each (photo.js), never the file itself. */
async function all(files) {
  const some = [...files].slice(0, Math.max(1, most)); most = 10; w.photos_coming(some.length); serve()
  // one after the other, also when more are chosen before these are done: the engine holds their places in that order
  await (making = making.then(async () => {
    for (const f of some) {
      if (/^video\//.test(f.type)) { w.clip_coming(); serve() }
      const it = await what(f, w.film_long()).catch(() => null); if (!it) { w.no_photo(); continue }
      if (it.is === 'large') { w.paper_too_large(); continue } if (it.is === 'long') { w.clip_too_long(); continue }
      if (it.is === 'clip') { const key = `my-${fresh()}`; for (const [k, b] of [[key, it.still], [`${key}.mp4`, it.film]]) { photos.set(k, b); kept.put(k, b) } w.add_clip(key, it.shape, it.seconds, `${key}.mp4`); continue }
      if (it.is === 'paper') { const key = `my-${fresh()}.${ending(it.name)}`; photos.set(key, f); kept.put(key, f); w.add_paper(key, it.name, it.kind, it.size); continue }
      const b = await clean(f).catch(() => null), s = b && (await shape(b)); if (!b) { w.no_photo(); continue }
      const key = `my-${fresh()}`; if (b.type === 'image/gif') w.photo_moves(key)
      photos.set(key, b); kept.put(key, b); w.add_photo(key + s)
    }
  }))
}
let making = Promise.resolve(), most = 10
/** How it is shaped, for its place to be right before it is painted: "#1.3333". */
const shape = (b) => createImageBitmap(b).then((i) => { const s = `#${(i.width / i.height).toFixed(4)}`; i.close(); return s }, () => '')
picked.addEventListener('change', async () => { const some = [...picked.files]; picked.value = ''; await all(some) })
picked.addEventListener('cancel', () => { most = 10; w.photos_coming(0) })
/** The song of their page. What is kept and sent has only the sound in it (engine/core/src/tape.rs). */
$('#tune').addEventListener('change', async ({ target }) => {
  const f = target.files[0]; target.value = ''; if (!f) return
  if (f.size > 60 << 20) { w.add_song('long', '', ''); return serve() } // (a page cannot hold everything)
  w.add_song('coming', '', ''); serve()
  const t = await f.arrayBuffer().then((b) => tape(new Uint8Array(b), f.name)).catch(() => null), b = t && new Blob([t.data()], { type: { mp3: 'audio/mpeg', m4a: 'audio/mp4', wav: 'audio/wav' }[t.kind()] })
  if (!b) w.add_song('bad', '', '')
  else if (b.size > 20 << 20) w.add_song('long', '', '')
  else { const key = `my-${fresh()}`; photos.set(key, b); kept.put(key, b); w.add_song(key, t.title(), t.by()) }
  serve()
})
const held = (e) => [...(e.dataTransfer?.types ?? [])].includes('Files')
addEventListener('dragenter', (e) => { if (held(e)) w.drags(true) })
addEventListener('dragleave', (e) => { if (!e.relatedTarget) w.drags(false) })
addEventListener('dragover', (e) => e.preventDefault())
addEventListener('drop', (e) => { e.preventDefault(); w.drags(false); if (e.dataTransfer.files.length) { w.dropped(e.clientX, e.clientY); all(e.dataTransfer.files) } })
// (a program that copies words often lays a picture of them beside them: words are words)
addEventListener('paste', (e) => { const c = e.clipboardData; if (c?.files.length && !c.getData('text/plain')) { e.preventDefault(); all(c.files) } })

let last = performance.now(), dusk
/** On its side a phone shows the page's own paper beside the engine: as light or as dark as what stands next to it. */
function beside() { const d = w.top_dark(); if (d !== dusk) document.documentElement.style.background = (dusk = d) ? '#000' : '#fff' }
const times = (globalThis.warrenTimes = [])
const since = (most = 0.1) => { const now = performance.now(), dt = Math.min(most, (now - last) / 1000), d = new Date(); last = now; if (d.getMinutes() !== minute) { minute = d.getMinutes(); w.zone(Intl.DateTimeFormat().resolvedOptions().timeZone ?? ''); w.clock(d.getTime(), -d.getTimezoneOffset()) } return dt }
// (the graphics were taken away: everything there is to keep is kept, and the page starts anew, from the window as it was left)
let blind = false
lost(canvas, async () => { keepSoon(); await saving; await kept.get('house'); if (mayStartAgain(tab)) location.reload(); else stuck('open') })
canvas.addEventListener('webglcontextlost', () => (blind = true)); blind ||= blinded(canvas)
/** `rested`: the seconds that went by while nothing was painted. */
function frame(rested = 0) {
  if (blind) return null
  // (a phone that is turned says so before it has the new measures)
  if (fits !== seen()) fit()
  const t = performance.now()
  for (const [i, f] of films) if (f.new && f.v.readyState > 1) { f.new = false; w.film(i, f.v) }
  clips.turn(); take(); draws()
  if (first.on) { const need = JSON.parse(w.need()); if (need.length) { under++; bring(need).finally(() => under--) } }
  if (rested) w.idle(rested)
  const moving = w.frame(rested ? 0 : since()); serve(); beside(); first.frame(under, !w.nothing_yet() && (!person || w.at() !== '/app' || !waits)); voice.tick(moving, performance.now())
  times.push(performance.now() - t); if (times.length > 300) times.shift()
  return arrived.length || signs.length ? { moving: true, quiet: 0 } : { moving, quiet: w.quiet() }
}
rest = resting({ paint: () => frame(), look: () => (document.hidden ? null : frame(since(2))), past: () => w.idle(since(2)), due: () => clips.due() || [...films.values()].some((f) => f.new), held: () => first.on })
rest.begin()
// a page nobody sees gets no frames (and does not always know that it is hidden), but somebody may write to it: it listens on, and rings
function idle() { if (document.hidden || (!rest.asleep && performance.now() - last > 500)) { draws(1e3); take(1e8); w.idle(since()); serve(); voice.tick(true, performance.now()) } }
setInterval(idle, 1000); w.idle(0); serve(); if (local.aloud) speak() // (what it needs is asked for now, not with the first frame)
globalThis.warren = w
