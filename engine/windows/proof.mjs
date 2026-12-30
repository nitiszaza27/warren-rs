// Takes the pictures of proof/same.txt with the Windows app: node windows/proof.mjs <out folder> [the .exe] [the folder with its things]
// On Windows, WARREN_GPU=warp paints them on the processor. Compare on a Mac: put them in <out>/windows and run proof/same.sh, or
// node proof/compare.mjs (it reads raw pictures).
import { spawn } from 'node:child_process'
import { mkdirSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
const here = fileURLToPath(new URL('..', import.meta.url)), win = process.platform === 'win32'
const [out = 'build/windows/proof', exe = join(here, 'target/fast', win ? 'Warren.exe' : 'Warren'), things = join(here, 'build/Warren.app/Contents/Resources')] = process.argv.slice(2).map((p) => resolve(p))
mkdirSync(out, { recursive: true }); let bad = 0
const runs = readFileSync(join(here, 'proof/same.txt'), 'utf8').split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.trim().split('|'))
await Promise.all(runs.map(([run, w, h, lang, dark, steps]) => new Promise((done) => {
  const home = join(out, `home-${run}`); rmSync(home, { recursive: true, force: true }); mkdirSync(home); const names = []
  const drive = `wait 2;${steps.replace(/shot ([a-z0-9-]+)/g, (_, n) => (names.push(n), `wait 2.2;shot ${join(out, `${n}.png`)}`))};quit`
  const it = spawn(exe, { env: { ...process.env, WARREN_HOME: home, WARREN_THINGS: things, WARREN_NOW: '1798044480000', WARREN_LANG: lang, WARREN_DARK: dark, WARREN_SIZE: `${w}x${h}`, WARREN_SCALE: '2', WARREN_URL: 'http://localhost:9', WARREN_BARE: '1', WARREN_DRIVE: drive } })
  let said = ''; it.stdout.on('data', (d) => (said += d)); it.stderr.on('data', (d) => (said += d)); const late = setTimeout(() => it.kill(), 180_000)
  it.on('error', (e) => { said += e }); it.on('close', (code) => {
    clearTimeout(late); writeFileSync(join(out, `${run}.txt`), said); const missing = names.filter((n) => !existsSync(join(out, `${n}.png`)))
    if (code || missing.length) { bad = 1; console.log(`${run}: exit ${code}, missing ${missing.join(' ') || 'nothing'}\n${said}`) } else console.log(`${run}: ${names.length} pictures`); done()
  })
})))
process.exit(bad)
