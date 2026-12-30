// Turns the engine's browser build (engine/build/web) into what the site ships: public/app, which `vite` serves and `vite build`
// copies. Every file is named by its content (f/<name>.<hash>.<ext>), so a browser keeps it for good and asks for a changed one
// by another name; what gets smaller is there squeezed too (.br), as hard as it goes, which no server would do on the fly.
//   node engine/web/pack.mjs [--fast]        --fast: nothing squeezed, for working on it
import { createHash } from 'node:crypto'
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { basename, extname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { brotliCompress, constants as z } from 'node:zlib'
import { promisify } from 'node:util'
import sharp from 'sharp'
import { build } from 'vite'
import { ENGINE, sources } from './sources.mjs'

const fast = process.argv.includes('--fast')
const FROM = join(ENGINE, 'build/web'), KEPT = join(ENGINE, 'build/squeezed'), OUT = fileURLToPath(new URL('../../public/app', import.meta.url))
const wasmOf = existsSync(join(ENGINE, 'build/wasm.txt')) ? readFileSync(join(ENGINE, 'build/wasm.txt'), 'utf8').trim() : 'nobody knows what', hurried = wasmOf.endsWith(' fast')
const old = process.env.WARREN_SOURCES ? false : wasmOf.split(' fast')[0] !== sources(true), from = old ? `a wasm of ${wasmOf}` : process.env.WARREN_SOURCES || sources()
if (old) console.warn('The wasm is older than the code in engine/: only the shell is new here. `npm run engine` builds both, and nothing is shipped before that.')
const squeeze = promisify(brotliCompress), SQUEEZED = ['.wasm', '.ttf', '.bin', '.json', '.js']
const names = {}, sizes = {}

rmSync(OUT, { recursive: true, force: true }); mkdirSync(join(OUT, 'f'), { recursive: true }); mkdirSync(KEPT, { recursive: true })
/** Puts a file out under the name of its content; `name` is what the shell calls it. */
async function put(name, bytes, ext = extname(name)) {
  const hash = createHash('sha256').update(bytes).digest('hex').slice(0, 12), to = `${basename(name, extname(name)).replace(/[^\w-]/g, '-')}.${hash}${ext}`
  writeFileSync(join(OUT, 'f', to), bytes); names[name] = `/app/f/${to}`; sizes[name] = bytes.length
  if (fast || !SQUEEZED.includes(ext)) return
  const kept = join(KEPT, `${hash}.br`)
  if (!existsSync(kept)) writeFileSync(kept, await squeeze(bytes, { params: { [z.BROTLI_PARAM_QUALITY]: 11, [z.BROTLI_PARAM_LGWIN]: 24, [z.BROTLI_PARAM_SIZE_HINT]: bytes.length } }))
  copyFileSync(kept, join(OUT, 'f', `${to}.br`)); sizes[name] = readFileSync(kept).length
}
/** The same pixels in fewer bytes, where there are such. */
async function picture(name, bytes) {
  if (fast || extname(name) !== '.png') return put(name, bytes)
  const hash = createHash('sha256').update(bytes).digest('hex').slice(0, 12), kept = join(KEPT, `${hash}.webp`)
  if (!existsSync(kept)) writeFileSync(kept, await sharp(bytes).webp({ lossless: true, effort: 6 }).toBuffer())
  const small = readFileSync(kept); return small.length < bytes.length ? put(name, small, '.webp') : put(name, bytes)
}
const all = (dir) => (existsSync(join(FROM, dir)) ? readdirSync(join(FROM, dir)).filter((f) => !f.startsWith('.')).map((f) => `${dir}/${f}`) : [])
const jobs = [...['pkg/warren_web_bg.wasm', 'house.json'].map((n) => [put, n]), ...[...all('fonts'), ...all('words'), ...all('song')].map((n) => [put, n]), ...[...all('era'), ...all('still')].map((n) => [picture, n])]
await Promise.all(Array.from({ length: 4 }, async () => { for (let j; (j = jobs.shift()); ) await j[0](j[1], readFileSync(join(FROM, j[1]))) }))

// the scenes' first pictures, a third of what they weigh under /kit
if (!fast) { const KIT = fileURLToPath(new URL('../../public/kit/scenes', import.meta.url)); for (const f of readdirSync(KIT).filter((f) => /^[\w-]+\.jpg$/.test(f))) {
  const bytes = readFileSync(join(KIT, f)), kept = join(KEPT, `scene-${createHash('sha256').update(bytes).digest('hex').slice(0, 12)}.avif`)
  if (!existsSync(kept)) writeFileSync(kept, await sharp(bytes).resize({ width: 1600 }).avif({ quality: 50, effort: 4 }).toBuffer())
  await put(`${f.slice(0, -4)}.avif`, readFileSync(kept)); names[`scene/${f.slice(0, -4)}`] = names[`${f.slice(0, -4)}.avif`]
} }

// talking and watching together (engine/live, with the website's own call engines in it): read when there is somebody to talk to, and each media server's part only when a call goes through it.
// They name each other, so here the builder gives the names, of the same kind as ours
const together = await build({
  configFile: false, publicDir: false, logLevel: 'warn', root: join(ENGINE, '..'), resolve: { alias: { '$lib/api': join(ENGINE, 'live/src/api.ts'), $shared: join(ENGINE, '../shared') } },
  build: { write: false, target: 'es2022', modulePreload: false, rollupOptions: { input: { live: join(ENGINE, 'live/src/web.ts') }, preserveEntrySignatures: 'strict', output: { format: 'es', hashCharacters: 'hex', entryFileNames: '[name].[hash:12].js', chunkFileNames: (c) => `${c.name.replace(/[^\w-]/g, '-')}.[hash:12].js` } } },
})
for (const c of together.output) {
  if (c.type !== 'chunk' || !/^[\w-]+\.[0-9a-f]{12}\.js$/.test(c.fileName)) throw new Error(`a name nobody can be given: ${c.fileName}`)
  const bytes = Buffer.from(c.code); writeFileSync(join(OUT, 'f', c.fileName), bytes); if (c.isEntry) names['live.js'] = `/app/f/${c.fileName}`; sizes[c.fileName] = bytes.length
  if (!fast) writeFileSync(join(OUT, 'f', `${c.fileName}.br`), await squeeze(bytes, { params: { [z.BROTLI_PARAM_QUALITY]: 11 } }))
}

// what makes pictures ready beside the window, a file of its own (site/unpack.js), and how the card paints, for whoever comes first (site/shaders.js)
const { output: aside } = await build({ configFile: false, publicDir: false, logLevel: 'warn', root: FROM, build: { write: false, target: 'es2022', modulePreload: false, rollupOptions: { input: join(FROM, 'unpack.js'), output: { format: 'es', entryFileNames: 'unpack.js' }, preserveEntrySignatures: false } } })
await put('unpack.js', Buffer.from(aside.find((o) => o.type === 'chunk').code)); await put('shaders.json', readFileSync(join(FROM, 'shaders.json')))

// the shell and the engine's own script in one file, which knows every other file's name
const { output } = (await build({
  configFile: false, publicDir: false, logLevel: 'warn', root: FROM,
  plugins: [{ name: 'names', enforce: 'pre', transform(code, id) {
    if (id.endsWith('/files.js')) return `const N = ${JSON.stringify(names)}\nexport const file = (name) => N[name] ?? name\n`
    // (where the wasm is, is told by the shell; the address this script would guess is nobody's)
    if (id.endsWith('/warren_web.js')) return code.replace(/new URL\('warren_web_bg\.wasm', import\.meta\.url\)/, 'undefined')
  } }],
  build: { write: false, target: 'es2022', modulePreload: false, rollupOptions: { input: join(FROM, 'shell.js'), output: { format: 'es', entryFileNames: 'app.js' } } },
}))
await put('app.js', Buffer.from(output.find((o) => o.type === 'chunk').code))

// the page, once in each language: the names of its files, the engine's own icons and words
const missing = (n) => { throw new Error(`the page names ${n}, which was not built`) }
const code = (f, of = 'core') => readFileSync(join(ENGINE, of, 'src', f), 'utf8'), icons = code('icons.rs', 'draw'), says = code('say.rs')
/** A sign as the engine draws it (text::icon): layers, `+` puts something there and `-` cuts it out, `f` is what the path encloses, `s24` a
 *  round line 2.4 wide along it, `b16` both. What is cut out is black in a mask, so whatever lies under the sign is seen there. */
let cuts = 0
const layer = (l, ink) => {
  const [, how, wide, d] = /^[+-]([fsb])(\d*) (.+)$/.exec(l) ?? ['', 'f', '', l]
  return `<path d="${d}" fill="${how === 's' ? 'none' : ink}"${how === 'f' ? '' : ` stroke="${ink}" stroke-width="${wide / 10}" stroke-linecap="round" stroke-linejoin="round"`}/>`
}
const icon = (n) => {
  const all = (icons.match(new RegExp(`pub const ${n}: &str = "([^"]+)"`))?.[1] ?? missing(`the icon ${n}`)).split('|')
  if (!all.some((l) => l[0] === '-')) return all.map((l) => layer(l, 'currentColor')).join('')
  const id = `cut${++cuts}`
  return `<mask id="${id}" maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24">${all.map((l) => layer(l, l[0] === '-' ? '#000' : '#fff')).join('')}</mask><path d="M0 0h24v24H0Z" mask="url(#${id})"/>`
}
const english = (t) => says.match(new RegExp(`\\("${t}", "([^"]+)"\\)`))?.[1] ?? missing(`the word ${t}`)
/** The five as the engine has them (bar.rs), by the names their addresses have */
const PLACES = { Feed: 'feed', Swipe: 'swipe', Crews: 'crews', Chats: 'chat', People: 'friends' }
const five = [...(/const TABS: .+? = \[(.+)\];/.exec(code('app/bar.rs'))?.[1] ?? '').matchAll(/\(Place::(\w+), "([^"]+)", icons::(\w+), icons::(\w+)\)/g)]
if (five.length !== Object.keys(PLACES).length) missing('the five places')
const tabs = (word) => five.map(([, p, t, full, line]) => { const name = PLACES[p] ?? missing(`the place ${p}`), sign = (k, n) => `<svg class="${k}" viewBox="0 0 24 24">${icon(n)}</svg>`; return `<i class="${name}">${sign('full', full)}${sign('line', line)}<b data-t="${word(t)}">${word(t)}</b></i>` }).join('')
for (const lang of ['th', 'en']) {
  const page = readFileSync(join(FROM, 'index.html'), 'utf8').replace(/<!--(?!\/?(front|person|bare)-->).*?-->\n?/gs, '').replace(/\/\*.*?\*\//gs, '').replace(/^\s+/gm, '')
    .replace(/\{\{([^}]+)\}\}/g, (_, n) => n === 'lang' ? lang : n === 'tabs' ? tabs((t) => (lang === 'th' ? t : english(t))) : n.startsWith('icon:') ? icon(n.slice(5)) : n.startsWith('say:') ? (lang === 'th' ? n.slice(4) : english(n.slice(4))) : names[n] ?? missing(n))
    .replace('src="shell.js"', `src="${names['app.js']}"`)
  writeFileSync(join(OUT, `page.${lang}.txt`), page)
}
writeFileSync(join(OUT, 'stamp.json'), JSON.stringify({ from, full: !fast && !hurried }))
const kb = (n) => `${Math.round(sizes[n] / 1000)} KB`
console.log(`public/app: wasm ${kb('pkg/warren_web_bg.wasm')}, script ${kb('app.js')}, ${Object.keys(names).length} files${fast ? ', nothing squeezed (FAST)' : ''}`)
