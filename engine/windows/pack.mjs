// What people get: node windows/pack.mjs        (from engine/; build/windows/)
//   Warren/                     the app as it lies on a disk: Warren.exe and its things
//   Warren-<version>-x64.zip    the same, to try: unpack, open Warren.exe
//   Warren-<version>-x64.msix   the package: installs without an administrator, updates itself, leaves nothing behind when it goes
//   Warren.appinstaller         what the package asks for a newer one
// Only Windows can make the .exe and the .msix (Visual Studio's build tools and the Windows SDK). Elsewhere it lays the folders out, and says so.
//   ARCH=arm64                  for a PC with an ARM chip
//   PUBLISHER="CN=…"            exactly the certificate's subject, or what the Store gives. SIGN="…" are signtool's own words for the certificate
//   FROM=https://…              the folder on the web the .appinstaller and the .msix are put in
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { needs } from './needs.mjs'
const engine = fileURLToPath(new URL('..', import.meta.url)), win = process.platform === 'win32', { ARCH = 'x64', PUBLISHER = 'CN=WatSocial', FROM = 'https://warren.watsocial.net/windows', SIGN } = process.env
const target = { x64: 'x86_64-pc-windows-msvc', arm64: 'aarch64-pc-windows-msvc' }[ARCH], version = readFileSync(join(engine, 'Cargo.toml'), 'utf8').match(/^version = "(.+)"/m)[1], four = `${version}.0`
if (version.startsWith('0.')) throw new Error(`the Store takes nothing before 1.0.0, and this is ${version}`)
const out = join(engine, 'build/windows'), app = join(out, 'Warren'), pkg = join(out, 'package'), name = `Warren-${version}-${ARCH}`, run = (c, a, o = {}) => execFileSync(c, a, { stdio: 'inherit', cwd: engine, ...o })
const readdirSafe = (d) => { try { return readdirSync(d) } catch { return null } }
// (makepri writes it in UTF-8 or in UTF-16, as its version is)
const whole = (b) => { const t = b[0] === 0xff && b[1] === 0xfe ? b.toString('utf16le').slice(1) : b.toString('utf8').replace(/^\ufeff/, ''), w = t.replace(/<!--[\s\S]*?-->/g, '').replace(/<packaging>[\s\S]*?<\/packaging>|<packaging\s*\/>/, '').replace(/encoding="[^"]*"/i, 'encoding="UTF-8"'); if (/packaging/.test(w)) throw new Error('pri.xml is not as it was'); return w }
const copy = (from, to, which) => { mkdirSync(to, { recursive: true }); for (const f of readdirSync(from)) if (which(f)) copyFileSync(join(from, f), join(to, f)) }

// the app: the C runtime inside the .exe, so that nobody has to install one first
const exe = join(engine, 'target', target, 'windows/Warren.exe')
// (where something went wrong is written into the program, and with it whose machine built it: that is nobody's business)
if (win) run('cargo', ['build', '--profile', 'windows', '-p', 'warren-windows', '--target', target], { env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: ['-Ctarget-feature=+crt-static', `--remap-path-prefix=${homedir()}=.`, `--remap-path-prefix=${engine}=engine`].join('\x1f') } })
rmSync(app, { recursive: true, force: true }); rmSync(pkg, { recursive: true, force: true }); mkdirSync(join(app, 'things'), { recursive: true })
const kit = join(engine, '../public/kit'), worlds = [...readFileSync(join(engine, 'draw/src/page.rs'), 'utf8').matchAll(/ world\("([a-z0-9-]+)"/g)].map((m) => m[1])
const stills = [...readFileSync(join(engine, 'house.json'), 'utf8').matchAll(/"scene\/([a-z0-9-]+)"/g)].map((m) => m[1])
copyFileSync(join(engine, 'house.json'), join(app, 'things/house.json')); copyFileSync(join(engine, 'windows/face/warren.png'), join(app, 'things/warren.png'))
copy(join(engine, 'fonts'), join(app, 'things/fonts'), (f) => f.endsWith('.ttf') || f === 'licences.json'); copy(join(kit, 'pfp'), join(app, 'things/photos'), (f) => f.endsWith('.jpg')); copy(join(engine, 'eras/art'), join(app, 'things/era'), (f) => /\.(png|jpg)$/.test(f)); copy(join(engine, 'songs'), join(app, 'things/songs'), (f) => f.endsWith('.m4a'))
copy(join(kit, 'scenes'), join(app, 'things/worlds'), (f) => { const [w, k] = f.split('.'); return worlds.includes(w) ? k === 'mp4' || k === 'jpg' : k === 'jpg' && stills.includes(w) })
// whose work is in it, and on what terms: each text once, under the names of everybody who uses it
const all = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--filter-platform', target], { cwd: engine, maxBuffer: 1 << 28 })), by = new Map(all.packages.map((p) => [p.id, p])), used = new Set(), ask = (id) => { if (used.has(id)) return; used.add(id); for (const d of all.resolve.nodes.find((n) => n.id === id).deps) if (d.dep_kinds.some((k) => !k.kind)) ask(d.pkg) }
ask(all.packages.find((p) => p.name === 'warren-windows').id); const terms = new Map()
for (const p of [...used].map((id) => by.get(id)).filter((p) => p.source)) {
  const dir = dirname(p.manifest_path), files = readdirSync(dir).filter((f) => /^(licen[cs]e|copying|notice)/i.test(f) && !readdirSafe(join(dir, f))), text = files.map((f) => readFileSync(join(dir, f), 'utf8').trim()).join('\n\n') || `${p.license} (its text is not in the package: ${p.repository ?? 'crates.io'})`
  terms.set(text, [...(terms.get(text) ?? []), `${p.name} ${p.version} (${p.license})`])
}
writeFileSync(join(app, 'things/licences.txt'), [...terms].map(([t, who]) => `${who.join(', ')}\n\n${t}`).join(`\n\n${'-'.repeat(80)}\n\n`))
if (existsSync(exe)) { const { missing } = needs(exe); if (missing.length) throw new Error(`Warren.exe would not start on every Windows, it wants ${missing.join(', ')}`); copyFileSync(exe, join(app, 'Warren.exe')) } else console.log('No Warren.exe: that needs Windows. The folders are laid out without it.')

// the package: the same folder, what Windows is told about it, and its faces
const xml = `<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10" xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10" xmlns:uap3="http://schemas.microsoft.com/appx/manifest/uap/windows10/3" xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities" IgnorableNamespaces="uap uap3 rescap">
  <Identity Name="WatSocial.Warren" Publisher="${PUBLISHER}" Version="${four}" ProcessorArchitecture="${ARCH}"/>
  <Properties><DisplayName>Warren</DisplayName><PublisherDisplayName>WatSocial</PublisherDisplayName><Logo>face\\tile-50.png</Logo></Properties>
  <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
  <Resources><Resource Language="en-us"/><Resource Language="th-th"/></Resources>
  <Applications><Application Id="Warren" Executable="Warren.exe" EntryPoint="Windows.FullTrustApplication">
    <uap:VisualElements DisplayName="Warren" Description="Warren" BackgroundColor="transparent" Square150x150Logo="face\\tile-150.png" Square44x44Logo="face\\tile-44.png"/>
    <Extensions><uap3:Extension Category="windows.protocol"><uap3:Protocol Name="warren" Parameters="&quot;%1&quot;"><uap:DisplayName>Warren</uap:DisplayName></uap3:Protocol></uap3:Extension></Extensions>
  </Application></Applications>
  <Capabilities><Capability Name="internetClient"/><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
`
const walk = (from, to) => { mkdirSync(to, { recursive: true }); for (const f of readdirSync(from, { withFileTypes: true })) f.isDirectory() ? walk(join(from, f.name), join(to, f.name)) : copyFileSync(join(from, f.name), join(to, f.name)) }
walk(app, pkg); writeFileSync(join(pkg, 'AppxManifest.xml'), xml); copy(join(engine, 'windows/face'), join(pkg, 'face'), (f) => f.startsWith('tile-'))
writeFileSync(join(out, 'Warren.appinstaller'), `<?xml version="1.0" encoding="utf-8"?>
<AppInstaller xmlns="http://schemas.microsoft.com/appx/appinstaller/2018" Version="${four}" Uri="${FROM}/Warren.appinstaller">
  <MainPackage Name="WatSocial.Warren" Publisher="${PUBLISHER}" Version="${four}" ProcessorArchitecture="${ARCH}" Uri="${FROM}/${name}.msix"/>
  <UpdateSettings><OnLaunch HoursBetweenUpdateChecks="8"/><AutomaticBackgroundTask/></UpdateSettings>
</AppInstaller>
`)
if (win) {
  // (Windows' own tar, which can write a .zip: Git Bash and others bring one that cannot)
  run(join(process.env.SystemRoot ?? 'C:\\Windows', 'System32/tar.exe'), ['-a', '-c', '-f', join(out, `${name}.zip`), '-C', out, 'Warren'])
  const kits = 'C:/Program Files (x86)/Windows Kits/10/bin', sdk = (readdirSafe(kits) ?? []).filter((d) => d.startsWith('10.') && existsSync(join(kits, d, 'x64/makeappx.exe'))).sort((a, b) => a.localeCompare(b, 'en', { numeric: true })).at(-1), tool = (t) => join(kits, sdk, 'x64', t)
  if (!sdk) { console.log(`No Windows SDK in ${kits}: the .zip is there, the .msix needs it.`); process.exit(0) }
  // one list of what is in it: left as it is made, `packaging` splits the tiles off by their size, for packages of their own that there are not
  // (learn.microsoft.com, "MakePri.exe configuration file": the packaging element defines how it is split; it may be left out)
  const pri = join(out, 'pri.xml'); run(tool('makepri.exe'), ['createconfig', '/cf', pri, '/dq', 'en-us', '/o']); writeFileSync(pri, whole(readFileSync(pri)))
  run(tool('makepri.exe'), ['new', '/pr', pkg, '/cf', pri, '/of', join(pkg, 'resources.pri'), '/o'])
  const more = readdirSync(pkg).filter((f) => f.endsWith('.pri') && f !== 'resources.pri'); if (more.length) throw new Error(`Windows would not find what is in ${more.join(', ')}`)
  run(tool('makeappx.exe'), ['pack', '/d', pkg, '/p', join(out, `${name}.msix`), '/o'])
  if (SIGN) run(tool('signtool.exe'), ['sign', '/fd', 'SHA256', '/tr', 'http://timestamp.digicert.com', '/td', 'SHA256', ...SIGN.match(/"[^"]+"|\S+/g).map((w) => w.replace(/"/g, '')), join(out, `${name}.msix`)]); else console.log('Not signed: Windows will not install the .msix like this (the .zip runs). The Store signs what it is given.')
}
console.log(`${out}: ${readdirSync(out).join(', ')}; worlds ${worlds.length}`)
