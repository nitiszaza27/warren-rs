// Fetches the sample pictures from Warren's site: node engine/art.mjs             about 20 MB, enough for a window
//                                                 node engine/art.mjs --films      and the films behind pages, for the Mac and iPhone apps: 50 MB more
// They are not under the licences of this repository (NOTICE.md), so they are not in it. art.json says what there is.
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const top = fileURLToPath(new URL('..', import.meta.url)), from = process.env.WARREN_URL ?? 'https://warren.watsocial.net'
const all = JSON.parse(readFileSync(new URL('art.json', import.meta.url), 'utf8')).filter((a) => process.argv.includes('--films') || !a.file.endsWith('.mp4'))
const sum = (b) => createHash('sha256').update(b).digest('hex')
const due = all.filter((a) => { const f = join(top, a.file); return !existsSync(f) || sum(readFileSync(f)) !== a.sha256 })
const missed = []
const one = async (a) => {
  for (let n = 1; ; n++) {
    try {
      const r = await fetch(from + a.url, { signal: AbortSignal.timeout(120_000) })
      if (!r.ok) throw new Error(`answered ${r.status}`)
      const b = Buffer.from(await r.arrayBuffer())
      if (sum(b) !== a.sha256) throw new Error('is another picture by now: get the newest version of this repository')
      const f = join(top, a.file)
      mkdirSync(dirname(f), { recursive: true })
      writeFileSync(f, b)
      return
    } catch (e) {
      if (n === 3) return void missed.push(`${a.url} ${e.message}`)
      await new Promise((r) => setTimeout(r, 1000 * n))
    }
  }
}
const queue = [...due]
await Promise.all(Array.from({ length: 8 }, async () => { for (let a; (a = queue.shift()); ) await one(a) }))
console.log(`${all.length - missed.length} of ${all.length} pictures are here, ${due.length - missed.length} of them new`)
if (missed.length) { console.error(missed.join('\n')); process.exitCode = 1 }
