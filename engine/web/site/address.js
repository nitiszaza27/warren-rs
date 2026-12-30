// The address bar follows the engine, and Back follows the address bar. The engine says where it is ("/app/@name", "/app/chat/12")
// and takes any of those back; whatever it says is kept under /app, because every other address belongs to somebody else.
const HOME = '/app'
const ours = (p) => p === HOME || p.startsWith(`${HOME}/`)

/** Where the engine is → its address. */
export function address(path) {
  const p = `/${path}`.replace(/^\/+/, '/').split(/[?#]/)[0].replace(/\/+$/, '')
  return ours(p) ? p : HOME + p
}

/**
 * `go(address, back)` takes the engine somewhere; `back`: it is where it just came from. Gives back what the shell calls:
 *   at(path)    the engine says it is somewhere else now
 *   hand(how)   somebody touched something: 'tap', or 'slide' for a flick, a wheel, an arrow key
 * What Back should do decides whether a move is a new entry. A tap goes somewhere, so Back comes back from it. A flick through what
 * lies side by side is one place. What nobody's hand did only corrects the address. And going to where Back would lead is Back, or
 * two pages visited in turn would pile up.
 */
export function follow(go, win = globalThis) {
  const { history, location } = win
  if (typeof go !== 'function' || !ours(location.pathname)) return { at() {}, hand() {} }
  const here = () => address(location.pathname), entry = () => history.state?.warren ?? { n: 0, before: null }
  let how = null, n = entry().n, backing = false, late = null
  // the address asked for something the engine must first hear about from the server (somebody new, a chat before it is signed in):
  // where it waits meanwhile is not the answer, and must not take the address away from whoever reloads now
  let owed = 0
  const settled = () => { win.clearTimeout(owed); owed = 0; const l = late; late = null; return l }
  const visit = (back) => { how = null; settled(); owed = win.setTimeout(() => { const l = settled(); if (l !== null) at(l) }, 6000); go(here(), back) }
  function at(path) {
    const to = new URL(address(path), location.origin).pathname
    if (backing) { late = path; return }
    if (to === here()) { settled(); return }
    if (owed && !how) { late = path; return }
    settled(); const tapped = how === 'tap', { before } = entry(); how = null
    if (tapped && before === to) { backing = true; history.back(); return }
    if (tapped) history.pushState({ warren: { n: ++n, before: here() } }, '', to)
    else history.replaceState(history.state, '', to)
  }
  win.addEventListener('popstate', () => {
    const was = n; n = entry().n
    if (backing) { backing = false; const l = late; late = null; if (l !== null) at(l); return }
    visit(n === was - 1)
  })
  if (here() !== HOME) visit(false)
  return { at, hand: (h) => { how = h } }
}
