// What is different in a phone's browser, and in the ones inside other apps: most people come to somebody's page from a link in TikTok,
// Instagram or LINE. Everything here is handed what it needs, so that it can be tried without a phone (worker/test/r45-s1-phone.test.ts).

/** Is this a browser inside another app? */
export const inside = (ua) => /\b(FBAN|FBAV|FB_IAB|Instagram|Line\/|musical_ly|BytedanceWebview|TikTok|trill|Snapchat|MicroMessenger|Twitter|Threads|Barcelona)/i.test(ua)
/** Is it a phone, and not only something with a screen to touch? */
export const small = (win = globalThis) => win.matchMedia('(pointer: coarse)').matches && Math.min(win.screen.width, win.screen.height) < 500
export const apple = (n) => /iPhone|iPad|iPod/.test(n.userAgent) || (/Mac/.test(n.userAgent) && n.maxTouchPoints > 1)

/** Opens what somebody else linked to. The browsers inside other apps often have no second window and do nothing at all when asked for one:
 *  there it opens in this one, and Back leads here again. */
export const opener = (win = globalThis) => (url) => {
  if (!/^(https?|mailto|tel):/i.test(url)) return
  if (inside(win.navigator.userAgent)) win.location.assign(url); else win.open(url, '_blank', 'noopener')
}

/** An iPhone comes closer when somebody types in small letters, and stays there. (Two fingers still do what they did: it only heeds this for that.) */
export function steady(meta, nav = navigator) { if (meta && apple(nav) && !/maximum-scale/.test(meta.content)) meta.content += ',maximum-scale=1' }

/** `said(h)`: how much of the window the keyboard covers. */
export function keyboard(said, win = globalThis) {
  const v = win.visualViewport; if (!v) return
  let was = 0
  const look = () => {
    // (what is seen is small as well when somebody has come closer with two fingers: that is no keyboard)
    const h = Math.max(0, Math.round(win.innerHeight - v.height * v.scale)), up = h > 2 ? h : 0
    if (up !== was) said((was = up))
    // the engine moves what is written in above the keyboard. An iPhone pushes the window up for the same reason, and it would be twice
    if (up && v.scale < 1.01 && v.offsetTop > 0) win.scrollTo(0, 0)
  }
  for (const e of ['resize', 'scroll']) v.addEventListener(e, look)
}

/** What a phone's keyboard should know about a field of the engine's, by its name there. */
const NAMES = { autocapitalize: 'none', autocorrect: 'off', spellcheck: 'false' }
const FIELDS = {
  'a-user': { ...NAMES, autocomplete: 'username', enterkeyhint: 'next' }, 'a-mail': { ...NAMES, autocomplete: 'email', inputmode: 'email', enterkeyhint: 'next' }, 'a-name': { autocomplete: 'nickname', enterkeyhint: 'next' },
  'a-born': { autocomplete: 'bday', enterkeyhint: 'next' }, 'room-code': { ...NAMES, inputmode: 'numeric', enterkeyhint: 'go' }, find: { ...NAMES, enterkeyhint: 'search' }, link: { ...NAMES, inputmode: 'url', enterkeyhint: 'done' }, word: { enterkeyhint: 'done' },
}
const PLAIN = { autocapitalize: 'sentences', autocorrect: 'on', spellcheck: 'true', autocomplete: 'off', inputmode: 'text', enterkeyhint: 'send' }
export function hint(field, id) {
  if (field.type === 'password' || field.dataset.for === id) return
  field.dataset.for = id; for (const [k, v] of Object.entries({ ...PLAIN, ...FIELDS[id] })) if (field.getAttribute(k) !== v) field.setAttribute(k, v)
}

const CMD = /^(Mac|iP)/
/** Are these the keys that go to somebody? Cmd and K where there is a Cmd (Ctrl and K cuts a line there), Ctrl and K elsewhere. */
export const seeks = (e, on = navigator.platform) => (e.code === 'KeyK' || e.key?.toLowerCase() === 'k') && !e.altKey && !e.shiftKey && !e.isComposing && (CMD.test(on) ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey)
/** How they are called there. */
export const seekKeys = (on = navigator.platform) => (CMD.test(on) ? '⌘K' : 'Ctrl K')

/** A phone takes the graphics away from what nobody has looked at for a while, and it does not come back by itself: the window would stay
 *  empty. `again()` once somebody looks. */
export function lost(canvas, again, doc = document) {
  let gone = blinded(canvas) // (it may have happened while everything else was being got ready, and is not told a second time)
  const go = () => { if (gone && !doc.hidden) { gone = false; again() } }
  canvas.addEventListener('webglcontextlost', () => { gone = true; go() }); doc.addEventListener('visibilitychange', go); go()
}
/** Were its graphics taken away? */
export const blinded = (canvas) => { try { return !!canvas.getContext('webgl2')?.isContextLost() } catch { return false } }
/** A moment for the graphics to come back, and until somebody looks: a phone gives none to a page nobody sees. */
export const breath = (doc = document, ms = 600) => new Promise((done) => setTimeout(() => {
  const go = () => { if (doc.hidden) return; doc.removeEventListener('visibilitychange', go); done() }
  doc.addEventListener('visibilitychange', go); go()
}, ms))
/** What `open` gives; or that the engine stopped on the way there. Then nothing ever comes of it, and only the window hears why: the page would stand there
 *  as a picture of itself, and nothing in it could be pressed. (So it goes when the graphics were gone before the engine first asked what they can do.) */
export const orStops = (open, win = globalThis) => new Promise((done, fail) => {
  const bad = (e) => { const why = e.error ?? e.reason; if (why instanceof WebAssembly.RuntimeError) over(fail, why) }, on = ['error', 'unhandledrejection']
  const over = (tell, what) => { for (const t of on) win.removeEventListener(t, bad); tell(what) }
  for (const t of on) win.addEventListener(t, bad)
  ;(async () => open())().then((it) => over(done, it), (e) => over(fail, e))
})
/**
 * Opens it on this canvas, and when that fails once more on a new one in its place: one whose graphics were taken away while it was being got ready
 * never gets them back, and all the engine hears is that a shader did not link, without a reason. Gives the canvas it went well on, and what came of it.
 */
export async function twice(canvas, open, rest = breath) {
  try { return [canvas, await open(canvas)] } catch (e) { console.warn('It did not open, and is tried once more.', e) }
  await rest(); const next = canvas.cloneNode(false); canvas.replaceWith(next); return [next, await open(next)]
}
/** May the page be started anew by itself? Not twice within half a minute: then something else is wrong, and it would go on for ever. */
export function mayStartAgain(tab, now = Date.now()) { const was = Number(tab.again) || 0; try { tab.again = String(now) } catch {} return now - was > 30_000 }

/** Can this browser paint at all? */
export const paints = (doc = document) => { try { return !!doc.createElement('canvas').getContext('webgl2') } catch { return false } }
/** What is said when the app cannot be opened here, and where else to go: somebody's page is there without it, and so is Warren as it was. */
export function instead(why, path, th, ua = '') {
  const at = /^\/app(\/@[\w.]{1,40})(?:\/(?:look|h\/[\w-]{1,40}))?$/.exec(path)?.[1]
  if (why !== 'paint') return { text: th ? 'เปิด Warren ไม่สำเร็จ' : 'Warren could not be opened', press: th ? 'ลองอีกครั้ง' : 'Try again', to: '' }
  return {
    text: inside(ua) ? (th ? 'เบราว์เซอร์ในแอปนี้วาด Warren ไม่ได้ ลองเปิดลิงก์นี้ใน Safari หรือ Chrome' : 'The browser in this app cannot paint Warren. Open the link in Safari or Chrome') : th ? 'เบราว์เซอร์นี้วาด Warren ไม่ได้' : 'This browser cannot paint Warren',
    press: at ? (th ? 'ดูห้องนี้แบบง่าย' : 'See this page without it') : th ? 'ใช้ Warren แบบเดิม' : 'Use Warren as it was', to: at ?? '/channels/@me?old=1', // (without that word the old address leads here again: worker/door/old.ts)
  }
}
