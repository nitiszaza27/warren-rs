// The engine's own files, fetched when something on screen needs them: typefaces, lists of words. It asks for each once. One that
// did not come is tried again here, soon and then more and more seldom, and at once when the network is back; until it is there,
// words stand in the app's own type.
const LONGEST = 60_000

/** `get(name)` → bytes, `give(name, bytes)` hands them over, `came()` says that some did: once for all that came together. */
export function bringer({ get, give, came, win = globalThis }) {
  const known = new Set(), late = new Map() // name → { tries, timer } of what did not come
  let under = 0, news = false
  async function fetch(name) {
    under++
    try { give(name, await get(name)); late.delete(name); news = true } catch {
      const tries = (late.get(name)?.tries ?? 0) + 1
      late.set(name, { tries, timer: win.setTimeout(() => fetch(name), Math.min(LONGEST, 1000 * 2 ** tries)) })
    }
    if (!--under && news) { news = false; came() }
  }
  win.addEventListener?.('online', () => { for (const [name, l] of late) { win.clearTimeout(l.timer); fetch(name) } })
  /** Resolves when each of these came or failed for the first time. */
  return (names) => Promise.all(names.filter((n) => !known.has(n) && known.add(n)).map(fetch))
}
