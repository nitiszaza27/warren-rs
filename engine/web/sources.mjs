// What the engine's browser build is made from, as one number: engine/web/pack.mjs writes it beside the build, and `vite build`
// (vite.config.ts) compares, so that a site never goes out with an engine older than its code.
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

export const ENGINE = fileURLToPath(new URL('..', import.meta.url))
const FROM = ['Cargo.toml', 'Cargo.lock', 'house.json', 'draw', 'core', 'paint', 'host', 'page', 'web', 'eras', 'fonts', 'songs', 'live/src', ...['lib/realtime/engine', 'lib/realtime/engine-cf', 'lib/realtime/engine-th', 'lib/realtime/sfu', 'lib/realtime/audio', 'features/watch/media', 'features/watch/yt'].map((f) => `../web/src/${f}.ts`)]
// (what is only for tests, for other systems, or for making the eras does not end up in the browser)
const NOT = /(^|\/)(tests?|examples|target|build|\.DS_Store)(\/|$)|\/tests[\w]*\.rs$|eras\/(compile|make|seamless)|\.(md|sh)$/

function* files(path) {
  if (NOT.test(path)) return
  const at = join(ENGINE, path)
  if (!existsSync(at)) return
  if (statSync(at).isDirectory()) for (const f of readdirSync(at).sort()) yield* files(`${path}/${f}`)
  else yield path
}
/** All of it, or only what the wasm itself is made from: the shell around it can be packed again without a new build. */
export function sources(wasm = false) {
  const h = createHash('sha256')
  for (const top of FROM) for (const f of files(top)) if (!wasm || !/^(web\/(site|proof)|live|\.\.)\/|\.mjs$/.test(f)) h.update(`${f}\0`).update(readFileSync(join(ENGINE, f)))
  return h.digest('hex').slice(0, 16)
}
if (process.argv[1] === fileURLToPath(import.meta.url)) console.log(sources(process.argv[2] === '--wasm'))
