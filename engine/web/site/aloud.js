// The window in words. The app is one picture; for whoever listens to it, or goes through it with the keys, real elements that cannot
// be seen lie over it, made from the engine's own list of what is written and what can be pressed (core/src/app/spoken.rs). It costs
// the engine a look at everything, so it is there only once somebody needs it: the first Tab key, or the button that opens the page.
const SOON = 120, MOVING = 500, ALWAYS = 2000 // ms: how soon after a change it is made again, while things move, and in any case

/** The bar is the tabs that stand in one row. Somebody's page can have a button that leads to the same place ("friends"): that is a button,
 *  and the bar is not read in the middle of their page because of it. */
export function barred(list) {
  const row = (s) => Math.round((s.at[1] + s.at[3] / 2) / 8), rows = new Map()
  for (const s of list) if (s.kind === 'tab') rows.set(row(s), (rows.get(row(s)) ?? 0) + 1)
  const bar = [...rows].sort((a, b) => b[1] - a[1])[0]?.[0]
  return list.map((s) => (s.kind === 'tab' && row(s) !== bar ? { ...s, kind: 'button', id: `page ${s.id}` } : s))
}

/** The engine may call two things the same: the second is told apart by its number. */
export function named(list) {
  const seen = new Map()
  return list.map((s) => { const n = (seen.get(s.id) ?? 0) + 1; seen.set(s.id, n); return { ...s, key: n > 1 ? `${s.id}#${n}` : s.id } })
}

/** What to say aloud by itself: messages that came at the end of the chat that was open already, or, when all else stayed as it was, a
 *  word or two that appeared (what went wrong, that something was copied). Not a chat that was only just opened, nor older messages. */
export function news(before, now) {
  const had = new Set(before.map((s) => s.id)), fresh = now.filter((s) => !had.has(s.id))
  if (!before.length || now.length - fresh.length < 0.7 * before.length) return []
  const lines = now.filter((s) => s.kind === 'message'), end = lines.findLastIndex((s) => had.has(s.id))
  if (end >= 0 || lines.length === 1) { const came = lines.slice(end + 1); if (came.length) return came }
  return fresh.length <= 2 ? fresh.filter((s) => s.kind === 'words') : []
}

/**
 * `list()` the engine's list; `press(x, y)`; `scroll(by)` in windows, down is positive; `field()` the browser's own field while
 * something can be typed, or null; `say` = { up, down }: what the two buttons for scrolling are called.
 */
export function aloud({ box, log, list, press, scroll, field, say, doc = globalThis.document }) {
  let on = false, dirty = false, made = 0, now = 0, all = [], place = '', tried = null, held = false
  const els = new Map(), pressed = [], names = new Map(), wrote = new Map(), told = new Map(), stuck = new Set()
  const bar = doc.createElement('div'); bar.setAttribute('role', 'tablist')

  // is it in here that somebody goes about with the keys? (a field that goes takes the focus with it before anybody can ask)
  doc.addEventListener('focusin', (e) => (held = box.contains(e.target)))

  const act = (s) => { pressed.push(s.key); if (pressed.length > 12) pressed.shift(); dirty = true; press(s.at[0] + s.at[2] / 2, s.at[1] + s.at[3] / 2) }
  const marks = () => all.map((s) => `${s.id} ${Math.round(s.at[1])}`).join()
  const further = (way) => { stuck.clear(); tried = { way, was: marks(), left: 3 }; dirty = true; scroll(way === 'up' ? -0.7 : 0.7) }

  function make({ kind, key }) {
    const e = doc.createElement(kind === 'button' || kind === 'tab' ? 'button' : kind === 'field' ? 'input' : 'p'), said = () => els.get(key)?.said
    if (kind === 'tab') e.setAttribute('role', 'tab')
    // one of several fields, not the one being typed in: the engine puts the browser's own there as soon as it is gone to
    if (kind === 'field') { e.readOnly = true; e.addEventListener('focus', () => said() && act(said())) }
    if (e.localName === 'button') { e.type = 'button'; e.addEventListener('click', () => { const s = said(); if (s) s.way ? further(s.way) : act(s) }) }
    return e
  }
  function wear(e, s, was) {
    if (was?.words !== s.words) { if (s.kind === 'field') e.setAttribute('aria-label', s.words); else e.textContent = s.words }
    if (s.kind === 'tab' && was?.on !== s.on) e.setAttribute('aria-selected', String(s.on))
    if (!was || s.at.some((v, i) => Math.abs(v - was.at[i]) > 0.5)) ['left', 'top', 'width', 'height'].forEach((k, i) => (e.style[k] = `${s.at[i]}px`))
    return e
  }
  /** `want` in this order inside `into` (the browser's own fields are always in here). The one that has the focus is not moved, the others are moved round it: moved, it would lose it. */
  function order(into, want) {
    const i = want.findIndex((e) => e.parentNode === into && e.contains(doc.activeElement)), put = (some, at, end) => { for (const e of some) if (e === at) at = at.nextSibling; else into.insertBefore(e, at ?? end) }
    if (i < 0) return put(want, into.firstChild, null)
    put(want.slice(0, i), into.firstChild === want[i] ? null : into.firstChild, want[i]); put(want.slice(i + 1), want[i].nextSibling, null)
  }

  function update() {
    const before = all, real = field()
    all = named(barred(list())); if (real) wrote.set(real.dataset.id, real.value)
    if (tried && (marks() !== tried.was || !--tried.left)) { if (!tried.left) stuck.add(tried.way); tried = null }
    const more = ['up', 'down'].filter((way) => all.length && !stuck.has(way)).map((way) => ({ id: way, key: `scroll ${way}`, kind: 'button', words: say[way], at: [0, 0, 1, 1], way }))
    const want = [], tabs = [], here = new Set()
    for (const s of [...all, ...more]) {
      let e
      if (s.kind === 'field' && real && s.id === `field-${real.dataset.id}`) {
        // what stands in it is read by itself; what it is for is written there only while it is empty
        if (!real.value) names.set(s.id, s.words); real.setAttribute('aria-label', names.get(s.id) ?? ''); e = real
      } else { const was = els.get(s.key), same = was?.said.kind === s.kind; e = wear(same ? was.e : make(s), s, same ? was.said : null); els.set(s.key, { e, said: s }); here.add(s.key) }
      if (s.kind !== 'tab') want.push(e); else { if (!tabs.length) want.push(bar); tabs.push(e) }
    }
    for (const [key, { e }] of els) if (!here.has(key)) { els.delete(key); e.remove() }
    order(bar, tabs); order(box, want)
    for (const e of [...box.children]) if (!want.includes(e) && !e.matches('.t')) e.remove() // (the browser's own fields stay, unseen)
    // what had the focus is gone: back to what was pressed before it, if that is there, or to the top of what has come
    if (held && !box.contains(doc.activeElement)) { let key; do key = pressed.pop(); while (key && !els.has(key)); (key ? els.get(key).e : box).focus({ preventScroll: true }) }
    for (const s of news(before, all)) {
      if ([...wrote.values()].includes(s.words)) continue // what somebody just typed into a field is theirs, and may not be for the room to hear
      // (a message gets another id once the server has it: the same words are not said twice)
      const words = s.words.split(', ')[0]; if (now - (told.get(words) ?? -Infinity) < 15000) continue
      told.set(words, now); const p = doc.createElement('p'); p.textContent = s.words; log.append(p); while (log.children.length > 6) log.firstChild.remove()
    }
  }

  return {
    get on() { return on },
    /** Makes it, now. */
    start() { if (!on) { on = true; update() } },
    /** Something may have changed. */
    stir() { dirty = true },
    /** Called with every frame; `moving`: something is on its way somewhere. */
    tick(moving, ms) {
      if (!on) return
      now = ms; dirty ||= moving; const age = now - made
      if (age > ALWAYS || (dirty && age > (moving ? MOVING : SOON))) { dirty = moving || !!tried; made = now; update() }
    },
    /** Where one is, in words. */
    at(name) { if (name !== place) { place = name; stuck.clear(); all = []; box.setAttribute('aria-label', name); dirty = true } },
    scroll: further,
  }
}
