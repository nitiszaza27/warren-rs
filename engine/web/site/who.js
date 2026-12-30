// Who is here. The browser keeps the whole house of whoever signed in, locked (keep.js). On a computer other people use, a login can end
// while nobody is looking (ended from another phone, too old, closed, or somebody else signed in), so nothing of it is opened or shown
// before the server has said who is there now. It says so in the page itself (worker/routes/engine.ts): an id and the key to what is
// kept of them, 'out', or nothing when it could not tell.
import { TAB, THEIRS } from './keep.js'

/** Whose house is it? */
export const holder = (house) => { try { return JSON.parse(house ?? '{}').account?.rooms?.[0]?.id } catch { return undefined } }

/** The line to the server closed, or the tab was away: is it still whoever's window this is? 'yes', 'ended', 'other' (somebody else
 *  signed in meanwhile), or 'unknown' when nobody could say (no network: the line is tried again as always). */
export async function stillThere(mine, ask) {
  const r = await ask().catch(() => null)
  if (r?.status === 401 || r?.status === 403) return 'ended'
  const id = r?.ok ? (await r.json().catch(() => null))?.me?.id : null
  return !id ? 'unknown' : id === mine ? 'yes' : 'other'
}
/** Was the line closed for a reason that no new try will change? It never opened (a browser does not say why), or the server ended it. */
export const forGood = (opened, code) => !opened || (code >= 4001 && code <= 4009)

/** Who is here, and their house as it is kept, or none. `page` what the page says ({ who, key }), `ask` asks for the same again, `wait(n)`
 *  before the next try: as long as nobody can say, nothing opens. `tab()` the key of somebody who only looks. `opened()` once theirs can be read.
 *  `ended`: a login has ended here since somebody left. */
export async function atHome({ page, ask, kept, tab, wait, opened }) {
  let now = page
  for (let n = 1; !now?.who; n++) { now = await ask().catch(() => null); if (!now?.who) await wait(n) }
  const { who, key } = now, house = async () => (await kept.get('house'))?.blob.text()
  if (who === 'out') {
    const ended = await kept.has(THEIRS); kept.gone(THEIRS); await kept.open(TAB, tab())
    return { who: null, house: await house(), ended }
  }
  await kept.open(THEIRS, key); opened()
  const mine = await house(), theirs = holder(mine) === who; kept.gone(TAB)
  if (!theirs && key) kept.gone(THEIRS) // (kept under a login that is over)
  return { who, house: theirs ? mine : undefined, ended: false }
}
