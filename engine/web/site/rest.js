// When the window is painted again, and when it rests: as often as the screen goes while something moves or somebody is at it, some thirty times a
// second for what goes on by itself (a wall that drifts, a sign that blinks), and not at all while nothing does. Then the window is only looked at
// now and then, for whatever begins by itself. A phone does the same (apple/ios/App/Room.swift).
const REST = 0.4, HANDS = 400, SLOW = 1000 / 34, NAP = 250, LONG = 1000

/** `paint()` paints and says { moving, quiet }: whether anything is on its way, and for how many seconds nothing changed. `look()` does the same for a window at
 *  rest, however long that was; `past()` lets the time go by that it was, before something new happens. `due()`: is there a new picture of a film to be shown?
 *  `held()`: may it not rest yet? */
export function resting({ paint, look, past, due = () => false, held = () => false, win = globalThis, now = () => performance.now() }) {
  let asleep = false, timer = 0, at = -1e9, hands = -1e9, moving = true, naps = 0
  function tick() {
    if (asleep) return
    win.requestAnimationFrame(tick)
    const t = now(), calm = !moving && t - hands > HANDS && !held()
    if (calm && t - at < SLOW && !due()) return
    at = t; const s = paint(); if (!s) return; moving = s.moving
    if (calm && !moving && s.quiet > REST) { asleep = true; naps = 0; doze() }
  }
  function doze() { timer = win.setTimeout(() => { naps++; const s = look(); if (!asleep) return; if (s && (s.moving || s.quiet < 0.1)) wake(); else doze() }, naps * NAP < 3000 ? NAP : LONG) }
  /** Frames again, for something that goes on by itself: a film that has its next picture. */
  function wake() { if (!asleep) return; asleep = false; win.clearTimeout(timer); win.requestAnimationFrame(tick) }
  return {
    get asleep() { return asleep },
    begin() { win.requestAnimationFrame(tick) },
    wake,
    /** Something happened: a touch, a key, an answer. */
    stir() { hands = now(); if (asleep) { past(); wake() } },
  }
}

/** The engine, with `stir` said before whatever is told to it, but for what `asks` names: that only asks it something, or belongs to a frame. */
export function heard(engine, asks, stir) {
  const all = new Map()
  return new Proxy(engine, { get(e, name) {
    const f = e[name]; if (typeof f !== 'function') return f
    if (!all.has(name)) all.set(name, asks.includes(name) ? f.bind(e) : (...a) => { stir(); return f.apply(e, a) })
    return all.get(name)
  } })
}
