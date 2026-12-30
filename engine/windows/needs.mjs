// Which files of Windows' own a program cannot start without:   node windows/needs.mjs <Warren.exe>
// Windows looks for them before the first line of ours runs. One that is not on every Windows means a message nobody understands instead of a
// window, so those are looked for when they are wanted (`player` in win.rs). pack.mjs asks this of every Warren.exe it makes.
import { readFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
/** Not on the N editions, or only there when something else was installed. */
const NOT_EVERYWHERE = /^(mf.*|evr|wmvcore|wmasf|quartz|dxcompiler|dxil|d3dcompiler_4[0-6]|vcruntime.*|msvcp.*|vulkan-1|webview2loader)\.dll$/i
export function needs(file) {
  const b = readFileSync(file), pe = b.readUInt32LE(0x3c); if (b.toString('latin1', pe, pe + 2) !== 'PE') throw new Error(`${file} is no program of Windows'`)
  const many = b.readUInt16LE(pe + 6), head = pe + 24, first = head + b.readUInt16LE(pe + 20), out = new Set()
  const at = (v) => { for (let i = 0; i < many; i++) { const s = first + i * 40, from = b.readUInt32LE(s + 12); if (v >= from && v < from + b.readUInt32LE(s + 16)) return v - from + b.readUInt32LE(s + 20) } throw new Error(`nothing lies at ${v}`) }
  for (let p = at(b.readUInt32LE(head + 120)); b.readUInt32LE(p + 12); p += 20) { const n = at(b.readUInt32LE(p + 12)); out.add(b.toString('latin1', n, b.indexOf(0, n)).toLowerCase()) }
  return { all: [...out].sort(), missing: [...out].filter((n) => NOT_EVERYWHERE.test(n)) }
}
if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) { const { all, missing } = needs(process.argv[2]); console.log(all.join('\n')); if (missing.length) { console.error(`Not on every Windows: ${missing.join(', ')}`); process.exit(1) } }
