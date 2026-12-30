// How far apart are two systems' pictures: node compare.mjs <width> <a.rgba> <b.rgba> …pairs
// same: not one level of 255 apart. unseen: 3 levels or fewer, which no eye tells apart. seen: more than 16, and where the most of it lies.
import { readFileSync } from 'node:fs'
const [W, ...f] = process.argv.slice(2), pc = (k, n) => ((k / n) * 100).toFixed(2).padStart(6) + '%'
for (let k = 0; k < f.length; k += 2) {
  const a = readFileSync(f[k]), b = readFileSync(f[k + 1]), n = a.length / 4, name = f[k + 1].split('/').slice(-2).join('/').replace('.rgba', '').padEnd(22)
  if (a.length !== b.length) { console.log(name, `another size: ${a.length} and ${b.length}`); continue }
  let same = 0, near = 0, seen = 0, worst = 0; const at = {}
  for (let i = 0; i < a.length; i += 4) {
    const d = Math.max(Math.abs(a[i] - b[i]), Math.abs(a[i + 1] - b[i + 1]), Math.abs(a[i + 2] - b[i + 2]))
    if (!d) same++; if (d <= 3) near++; if (d > worst) worst = d
    if (d > 16) { seen++; const p = i / 4, t = `${Math.floor((p % W) / 120) * 60},${Math.floor(p / W / 120) * 60}`; at[t] = (at[t] ?? 0) + 1 }
  }
  console.log(name, `same ${pc(same, n)}  unseen ${pc(near, n)}  seen ${pc(seen, n)}  worst ${worst}`.padEnd(66), Object.entries(at).sort((x, y) => y[1] - x[1]).slice(0, 4).map(([t, c]) => `${t}:${c}`).join('  '))
}
