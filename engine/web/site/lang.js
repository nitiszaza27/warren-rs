// The language Warren is in: the one somebody picked on this device, else the one the page came in. The server decides that, by where the
// browser is and what it reads (worker/shell.ts, readsThai). A pick is kept here as well as in the cookie: where only the cookie was lost, the page is put right.
export const reads = (picked, came) => (picked === 'th' || picked === 'en' ? picked : came === 'th' ? 'th' : 'en')
export const TABS = { th: { feed: 'หน้าแรก', swipe: 'ปัดดู', crews: 'แก๊ง', chat: 'แชท', friends: 'เพื่อน', find: 'หาใคร' }, en: { feed: 'Home', swipe: 'Discover', crews: 'Crews', chat: 'Chat', friends: 'Friends', find: 'Find someone' } }
const REST = { th: { p: 'โพสต์', notes: 'แจ้งเตือน', settings: 'ตั้งค่า' }, en: { p: 'Post', notes: 'Notifications', settings: 'Settings' } }

/** What a place is called, for the tab of the browser and for whoever listens: `path` as the engine says it, `house` as it keeps it. */
export function placeName(path, house, lang) {
  const names = { ...TABS[lang], ...REST[lang], app: TABS[lang].feed }, [, , a = 'app', b, c] = path.split('/'), { rooms = [], groups = [] } = house.account ?? house
  // (a crew is kept as a room of its own name, and a talk in it as a group)
  if (a === 'crew') return (c && groups.find((g) => g.id === c)?.name) || rooms.find((r) => r.handle === b)?.name || names.crews
  if ((!b && !a.startsWith('@')) || a in REST[lang]) return names[a] ?? ''
  const to = rooms.find((r) => (b ? (a === 'sample' ? r.id : r.chat) === b : r.handle === a.slice(1) || r.id === a.slice(1))) ?? groups.find((g) => g.id === b)
  return to?.name ?? (b ? names[a] ?? '' : a)
}

/** Settles on one, leaves it for the next page, and puts right what this one says. */
export function settle({ doc = document, picked }) {
  const lang = reads(picked, doc.documentElement.lang)
  try { if (!new RegExp(`(?:^|;\\s*)warren_lang=${lang}(?:;|$)`).test(doc.cookie)) doc.cookie = `warren_lang=${lang}; path=/; max-age=31536000; samesite=lax` } catch {}
  if (doc.documentElement.lang !== lang) {
    doc.documentElement.lang = lang
    for (const b of doc.querySelectorAll('#first nav b')) { const t = TABS[lang][b.parentElement.classList[0]]; if (t) b.textContent = b.dataset.t = t }
    const find = doc.querySelector('#first header span'); if (find) find.textContent = TABS[lang].find
  }
  return lang
}
