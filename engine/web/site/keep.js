// What this browser keeps of whoever is here, so that they are at home at once the next time: the house (their feed, the last messages
// of every chat), the window as they left it, the photos they picked. On a computer other people use it has to be worth nothing once
// the login has ended, also when nobody opens Warren there again. So everything is locked (AES-GCM) with a key the server makes out of
// the login (worker/auth/keep.ts): the page brings it along while the login lives, and it is never written down here. A browser that
// cannot lock keeps nothing.
const text = new TextEncoder(), words = new TextDecoder()
const raw = (s) => Uint8Array.from(atob(s.replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0))
/** A key for somebody who has no login: made here, and gone with the tab. */
export const fresh = () => btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(32)))).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')

/** `about` (where, how large) is locked in with it, and so is the name: one thing cannot be passed off as another. */
export async function seal(key, name, body, about = {}) {
  const data = typeof body === 'string' ? text.encode(body) : new Uint8Array(await body.arrayBuffer()), head = text.encode(JSON.stringify({ ...about, type: body.type }))
  const all = new Uint8Array(4 + head.length + data.length); new DataView(all.buffer).setUint32(0, head.length); all.set(head, 4); all.set(data, 4 + head.length)
  const iv = crypto.getRandomValues(new Uint8Array(12))
  return new Blob([iv, await crypto.subtle.encrypt({ name: 'AES-GCM', iv, additionalData: text.encode(name) }, key, all)])
}
/** Throws when it was locked with another key. */
export async function unseal(key, name, sealed) {
  const b = new Uint8Array(await sealed.arrayBuffer()), all = new Uint8Array(await crypto.subtle.decrypt({ name: 'AES-GCM', iv: b.subarray(0, 12), additionalData: text.encode(name) }, key, b.subarray(12)))
  const n = 4 + new DataView(all.buffer).getUint32(0), about = JSON.parse(words.decode(all.subarray(4, n)))
  return { about, blob: new Blob([all.subarray(n)], { type: about.type ?? '' }) }
}

/** One place at a time: `THEIRS` for whoever is signed in, `TAB` for somebody who is only looking. Each is thrown away as a whole. */
export const THEIRS = 'warren-kept', TAB = 'warren-tab'
export function keeper(store = globalThis.caches, subtle = globalThis.crypto?.subtle) {
  let key = null, place = '', last = Promise.resolve()
  const can = !!(store && subtle)
  // (in turn: what is written before everything is thrown away must not arrive after it)
  const turn = (f) => (last = last.then(f).catch(() => {}))
  const read = async (k, at, name) => { const r = await (await store.open(at)).match('/' + name); return r && unseal(k, name, await r.blob()) }
  const write = async (k, at, name, body, about) => (await store.open(at)).put('/' + name, new Response(await seal(k, name, body, about)))
  return {
    /** Is anything kept there? (Whose it is only its key can tell.) */
    has: async (at) => can && store.has(at).catch(() => false),
    async open(at, k) { let new_ = null; try { if (can && k) new_ = await subtle.importKey('raw', raw(k), 'AES-GCM', false, ['encrypt', 'decrypt']) } catch {} key = new_; place = key ? at : '' },
    get place() { return place },
    /** Which login it is kept for: another one is another object. */
    get key() { return key },
    /** `{ about, blob }`; undefined when there is none, or the key is another. */
    get(name) { const [k, at] = [key, place]; return last.then(() => (k ? read(k, at, name) : undefined)).catch(() => undefined) },
    put(name, body, about) { const [k, at] = [key, place]; return turn(() => k && write(k, at, name, body, about)) },
    drop(name) { const at = place; return turn(async () => at && (await store.open(at)).delete('/' + name)) },
    /** All of it, whoever it belonged to. */
    gone: (at) => turn(() => can && store.delete(at)),
    /** Nothing more is kept from now on, and nothing stays. */
    forget() { key = null; place = ''; for (const at of [THEIRS, TAB]) this.gone(at); return last },
    /** Somebody has signed in: what they had here goes along under their own key. */
    async move(at, k) {
      const [was, from] = [key, place]; await this.open(at, k); const [now, to] = [key, place]
      return turn(async () => {
        await store?.delete(at); if (!was || !now) return
        for (const { url } of await (await store.open(from)).keys()) { const name = new URL(url).pathname.slice(1), x = await read(was, from, name).catch(() => null); if (x) await write(now, to, name, x.blob, x.about) }
        await store.delete(from)
      })
    },
  }
}
