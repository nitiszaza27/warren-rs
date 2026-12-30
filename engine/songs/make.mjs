// The songs of the sample house. Tunes nobody owns any more (their composers died before 1926), played here by sums the way
// the sound cards, game machines and telephones of those years did: nothing was recorded, sampled or downloaded.
//   node make.mjs            -> moonlight, canon, dido, elise, king, prelude, kirakira, rain, gymnopedie, slowed .m4a (needs ffmpeg); node make.mjs dido: that one
import { execFileSync } from 'node:child_process'
import { rmSync, writeFileSync } from 'node:fs'
const R = 44100, TAU = Math.PI * 2, hz = n => 440 * 2 ** ((n - 69) / 12)
/** "C#4" -> 61 */
const key = s => { const m = /^([A-G])(#|b)?(-?\d)$/.exec(s); return { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 }[m[1]] + (m[2] === '#' ? 1 : m[2] === 'b' ? -1 : 0) + 12 * (+m[3] + 1) }
const track = s => [new Float32Array(Math.ceil(s * R)), new Float32Array(Math.ceil(s * R))]
const put = ([l, r], at, long, pan, f) => { const a = Math.round(at * R), n = Math.round(long * R), gl = Math.cos((pan + 1) * Math.PI / 4), gr = Math.sin((pan + 1) * Math.PI / 4); for (let i = 0; i < n && a + i < l.length; i++) { const v = f(i / R, i); l[a + i] += v * gl; r[a + i] += v * gr } }
// ---- instruments
/** two sines, one bending the other: the piano of a cheap sound card */
const fm = (n, long, loud, { ratio = 1, bend = 1.7, dull = 3, die = 1.5 } = {}) => { const f = hz(n), keep = die * (1.25 - n / 160); return t => { const e = Math.min(t / .004, 1) * Math.exp(-t / keep) * (t > long ? Math.exp(-(t - long) * 9) : 1); return loud * e * Math.sin(TAU * f * t + bend * Math.exp(-t * dull) * Math.sin(TAU * f * ratio * t)) } }
const saw = p => 2 * (p - Math.floor(p + .5))
/** many saws a little out of tune, through a filter that opens */
const supersaw = (n, long, loud, open) => { const f = hz(n), d = [-.012, -.007, 0, .006, .011]; let y = 0, z = 0; return t => { let v = 0; d.forEach((k, i) => { v += saw(f * (1 + k) * t + i * .37) }); const c = Math.min(.95, open(t)); y += c * (v / 5 - y); z += c * (y - z); return loud * z * Math.min(t / .006, 1) * (t > long ? Math.exp(-(t - long) * 30) : 1) } }
const square = (n, long, loud, duty = .5, slide = 0) => { const f = hz(n); return t => { const p = f * t * (1 + slide * t) % 1; return loud * (p < duty ? 1 : -1) * Math.min(t / .002, 1) * Math.exp(-t * 2.2) * (t > long ? 0 : 1) } }
let seed = 7; const noise = () => (seed = (seed * 16807) % 2147483647) / 1073741823.5 - 1
const kick = loud => t => loud * Math.sin(TAU * (48 * t + 9 * (1 - Math.exp(-t * 32)))) * Math.exp(-t * 9)
const hat = (loud, die) => { let last = 0; return t => { const n = noise(), v = n - last; last = n; return loud * v * Math.exp(-t * die) } }
const clap = loud => { let a = 0; return t => { const n = noise(); a += .35 * (n - a); return loud * (n - a) * (t < .03 ? (t * 100 % 1 < .5 ? 1 : .3) : Math.exp(-(t - .03) * 16)) } }
// ---- the room it is in
const room = (tr, mix, long, damp = .3) => { for (const [c, d] of tr.entries()) { const out = new Float32Array(d.length); for (const [k, ms] of [29.7, 37.1, 41.1, 43.7].entries()) { const n = Math.round((ms + c * 1.3) * R / 1000), buf = new Float32Array(n), g = 10 ** (-3 * ms / 1000 / long); let i = 0, lp = 0; for (let s = 0; s < d.length; s++) { const y = buf[i]; lp += (1 - damp) * (y - lp); buf[i] = d[s] + lp * g; i = (i + 1) % n; out[s] += y / 4 } } for (const ms of [5, 1.7]) { const n = Math.round(ms * R / 1000), buf = new Float32Array(n); let i = 0; for (let s = 0; s < d.length; s++) { const b = buf[i], x = out[s] + b * .7; buf[i] = x; out[s] = b - x * .7; i = (i + 1) % n } } for (let s = 0; s < d.length; s++) d[s] = d[s] * (1 - mix) + out[s] * mix } }
const write = (name, tr, tags, { crush = 0, rate = '112k', top = .82 } = {}) => {
  if (process.argv[2] && process.argv[2] !== name) return
  let m = 0; for (const d of tr) for (const v of d) m = Math.max(m, Math.abs(v)); const n = tr[0].length, b = Buffer.alloc(44 + n * 4); b.write('RIFF', 0); b.writeUInt32LE(36 + n * 4, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(2, 22); b.writeUInt32LE(R, 24); b.writeUInt32LE(R * 4, 28); b.writeUInt16LE(4, 32); b.writeUInt16LE(16, 34); b.write('data', 36); b.writeUInt32LE(n * 4, 40)
  const g = top / m, fade = 1.6 * R; for (let i = 0; i < n; i++) for (let c = 0; c < 2; c++) { let v = tr[c][i] * g * Math.min(1, (n - i) / fade); if (crush) v = Math.round(v * crush) / crush; b.writeInt16LE(Math.round(Math.max(-1, Math.min(1, v)) * 32767), 44 + i * 4 + c * 2) }
  writeFileSync(`${name}.wav`, b); execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', `${name}.wav`, '-c:a', 'aac', '-b:a', rate, '-movflags', '+faststart', ...Object.entries(tags).flatMap(([k, v]) => ['-metadata', `${k}=${v}`]), `${name}.m4a`]); rmSync(`${name}.wav`); console.log(name, (n / R).toFixed(1) + ' s')
}

// ---- 1998: Beethoven, op. 27 no. 2, first movement, bars 1 to 10, as a .mid sounded
{
  const q = 60 / 54, bar = q * 4, third = q / 3
  const low = [['C#2 C#3', 4], ['B1 B2', 4], ['A1 A2', 2, 'F#1 F#2', 2], ['G#1 G#2', 2, 'G#1 G#2', 2], ['C#2 G#2 C#3', 4], ['C2 G#2 C3', 4], ['C#2 G#2 C#3', 4], ['F#1 F#2', 2, 'B1 B2', 2], ['B1 B2', 4], ['E2 B2 E3', 4]]
  const mid = ['G#3 C#4 E4|G#3 C#4 E4|G#3 C#4 E4|G#3 C#4 E4', 'G#3 C#4 E4|G#3 C#4 E4|G#3 C#4 E4|G#3 C#4 E4', 'A3 C#4 E4|A3 C#4 E4|A3 D4 F#4|A3 D4 F#4', 'G#3 C4 F#4|G#3 C#4 E4|G#3 C#4 D#4|F#3 C4 D#4', 'E3 G#3 C#4|G#3 C#4 E4|G#3 C#4 E4|G#3 C#4 E4', 'G#3 D#4 F#4|G#3 D#4 F#4|G#3 D#4 F#4|G#3 D#4 F#4', 'G#3 C#4 E4|G#3 C#4 E4|G#3 C#4 E4|G#3 C#4 E4', 'A3 C#4 F#4|A3 C#4 F#4|G#3 B3 E4|G#3 B3 E4', 'A3 B3 D#4|A3 B3 D#4|A3 B3 D#4|A3 B3 D#4', 'G#3 B3 E4|G#3 B3 E4|G#3 B3 E4|G#3 B3 E4']
  const top = { 4: [['G#4', 3, .75], ['G#4', 3.75, .25]], 5: [['G#4', 0, 3], ['G#4', 3, .75], ['G#4', 3.75, .25]], 6: [['G#4', 0, 4]], 7: [['A4', 0, 2], ['G#4', 2, 2]], 8: [['F#4', 0, 2], ['B4', 2, 2]], 9: [['E4', 0, 4]] }
  const tr = track(bar * 20 + 4); for (let turn = 0; turn < 2; turn++) for (let b = 0; b < 10; b++) {
    const at = (turn * 10 + b) * bar; let p = 0; for (let k = 0; k < low[b].length; k += 2) { for (const n of low[b][k].split(' ')) put(tr, at + p * q, low[b][k + 1] * q + .8, -.25, fm(key(n), low[b][k + 1] * q, .3, { bend: 1.2, die: 3 })); p += low[b][k + 1] }
    mid[b].split('|').forEach((g, k) => g.split(' ').forEach((n, j) => put(tr, at + (k * 3 + j) * third, third * 3 + .9, .1, fm(key(n), third * 2.2, j ? .15 : .18, { bend: 1.4 }))))
    for (const [n, w, d] of top[b] || []) put(tr, at + w * q, d * q + 1, .3, fm(key(n), d * q, .34, { ratio: 2, bend: 1.1, die: 2.6 }))
  }
  room(tr, .24, 1.9); write('moonlight', tr, { title: 'moonlight_sonata.mid', artist: 'L. van Beethoven (1801), played by Warren' })
}
// ---- 2001: Pachelbel's canon on its night out
let nite = null
{
  const q = 60 / 138, bar = q * 4, chords = ['D3 F#3 A3', 'A2 C#3 E3', 'B2 D3 F#3', 'F#2 A2 C#3', 'G2 B2 D3', 'D3 F#3 A3', 'G2 B2 D3', 'A2 C#3 E3'], up = 'F#5 E5 D5 C#5 B4 A4 B4 C#5'.split(' '), second = 'D5 C#5 B4 A4 G4 F#4 G4 E4'.split(' ')
  const bars = 48, tr = track(bars * bar + 2), pad = track(bars * bar + 2); for (let b = 0; b < bars; b++) {
    const at = b * bar, c = chords[b % 8].split(' ').map(key), part = b >> 3, drums = part > 0 && part !== 3, open = part === 3 ? .08 + (b % 8) * .05 : part ? .42 : .1 + b * .03
    if (drums) for (let k = 0; k < 4; k++) { put(tr, at + k * q, .32, 0, kick(.9)); put(tr, at + (k + .5) * q, .2, .15, hat(.11, 26)); if (k % 2 && part > 1) put(tr, at + k * q, .3, -.05, clap(.3)) }
    if (part === 3 && b % 8 > 5) for (let k = 0; k < 16; k++) put(tr, at + k * q / 4, .1, 0, clap(.06 + k * .01 + (b % 8 - 6) * .12))
    for (let k = 0; k < 16; k++) { const n = [0, 2, 1, 2, 0, 1, 2, 1][k % 8]; if (part) put(tr, at + k * q / 4, q / 4 + .12, k % 2 ? .45 : -.45, supersaw(c[n] + 24, q / 5, .17, () => open)); if (drums && k % 4) put(tr, at + k * q / 4, q / 4, 0, supersaw(c[0] - 12, q / 5, .5, t => .09 * Math.exp(-t * 9) + .03)) }
    for (const n of c) put(pad, at, bar + .3, n % 2 ? .5 : -.5, supersaw(n + 12, bar, .13, () => .1 + open * .15))
    const tune = part === 0 || part === 5 ? null : part === 1 || part === 3 ? up : second; if (tune) { const n = key(tune[b % 8]); for (const [w, d, k] of part === 4 ? [[0, .7, 0], [.75, .7, 12], [1.5, .9, 0], [2.5, .4, 7], [3, .9, 12]] : [[0, 1.4, 0], [1.5, .9, 0], [2.5, 1.4, 0]]) put(tr, at + w * q, d * q + .3, 0, supersaw(n + (k === 7 ? 0 : k), d * q, .34, () => open + .2)) }
  }
  for (const c of [0, 1]) { const e = Math.round(q * .75 * R); for (let i = e; i < pad[c].length; i++) pad[c][i] += pad[1 - c][i - e] * .4; for (let i = 0; i < tr[c].length; i++) { const beat = (i / R) % q / q, part = Math.floor(i / R / bar) >> 3; tr[c][i] = Math.tanh((tr[c][i] + pad[c][i] * (part && part !== 3 ? .25 + .75 * Math.min(1, beat * 1.6) : 1)) * 1.1) } }
  room(tr, .14, 1.4); write('canon', tr, { title: 'canon @ 138 (nite bus mix)', artist: 'after J. Pachelbel (c. 1690), played by Warren' }); nite = { tr, from: bar * 8, to: bar * 40 }
}
// ---- 2004: the ground Purcell wrote for Dido to die on, five bars that only ever go down, with the drum machine of a club under them
{
  const q = 60 / 124, half = q * 2, ground = [['G2', 3, 'G3 Bb3 D4'], ['F#2', 2, 'F#3 A3 D4'], ['F2', 1, 'F3 A3 D4'], ['E2', 2, 'E3 G3 C4'], ['Eb2', 1, 'Eb3 G3 C4'], ['D2', 2, 'D3 G3 Bb3'], ['Bb1', 1, 'Bb2 G3 D4'], ['C2', 1, 'C3 Eb3 G3'], ['D2', 2, 'D3 F#3 A3']], turns = 6, long = 15 * half
  const tune = [['D5', 3, 2.6], ['C5', 5.6, .4], ['Bb4', 6, 2], ['A4', 8, 1], ['G4', 9, 1.6], ['A4', 11, .5], ['Bb4', 11.5, .5], ['C5', 12, 1], ['A4', 13, 1.8]], over = [['G5', 0, 2.7], ['F#5', 3, 1.8], ['D5', 5, 1], ['E5', 6, 1.8], ['G5', 8, 1], ['F5', 9, .8], ['D5', 10, 1.7], ['Eb5', 12, .9], ['D5', 13, 1.8]]
  const organ = (n, d, loud) => t => loud * Math.min(t / .5, 1) * (t > d ? Math.exp(-(t - d) * 3) : 1) * [1, 2, 3, 4].reduce((v, k) => v + Math.sin(TAU * hz(n) * k * t + Math.sin(TAU * (.21 + k * .07) * t) * .5) / k ** 1.5, 0), wire = (n, d, loud) => supersaw(n, d, loud, t => .16 * Math.exp(-t * 7) + .045)
  const tr = track(long * turns + 5), pad = track(long * turns + 5); for (let turn = 0; turn < turns; turn++) { let at = turn * long; const beat = turn > 0 && turn < 5
    for (const [low, n, c] of ground) { const notes = c.split(' ').map(key), root = key(low); put(tr, at, n * half + .6, 0, organ(root, n * half - .1, .16)); for (const [k, x] of notes.entries()) put(pad, at, n * half + 1, (k - 1) * .5, organ(x, n * half - .1, .055)); if (turn) for (let k = 0; k < n * 4; k++) put(tr, at + k * q / 2, q / 2 + .1, k % 2 ? .18 : -.18, wire(root + (k % 4 === 3 ? 24 : 12), q * .36, .62)); at += n * half }
    if (beat) for (let k = 0; k < 30; k++) { const w = turn * long + k * q; put(tr, w, .32, 0, kick(k % 2 ? .42 : .85)); if (k % 2) put(tr, w, .4, .05, clap(.34)); if (turn > 1) for (const h of [0, .5]) put(tr, w + h * q, .08, .35, hat(h ? .1 : .05, 40)) }
    for (const [n, w, d] of turn === 0 || turn === 3 ? [] : turn > 3 ? over : tune) { put(tr, turn * long + w * half, d * half + 1.6, .1, fm(key(n), d * half, .3, { ratio: 2, bend: .9, dull: 1.2, die: 2.4 })); put(pad, turn * long + w * half, d * half + 1, -.2, organ(key(n), d * half - .1, .05)) } }
  put(tr, long * turns, 4, 0, organ(key('G2'), 2.6, .2)); for (const n of ['G3', 'Bb3', 'D4', 'G4']) put(pad, long * turns, 4, 0, organ(key(n), 2.6, .06))
  for (const c of [0, 1]) for (let i = 0; i < tr[c].length; i++) tr[c][i] = Math.tanh((tr[c][i] + pad[c][i]) * 1.15); room(tr, .3, 2.8, .4); write('dido', tr, { title: "dido's lament (coat check edit)", artist: 'after H. Purcell (1689), played by Warren' }, { rate: '96k' })
}
// ---- 2016: what everybody who ever had piano lessons can play, off somebody's mother's record, slow, and under it the drum machine every bedroom had that year
{
  const q = 60 / 70, bar = q * 4, bars = 28, tr = track(bars * bar + 3), old = track(bars * bar + 3)
  // eight bars of eighths: the right hand, a note that stays written long; the left hand walks up under it
  const tune = ['E5 D#5 E5 D#5 E5 B4 D5 C5', 'A4 - - - . C4 E4 A4', 'B4 - - - . E4 G#4 B4', 'C5 - - - - - . E4', 'E5 D#5 E5 D#5 E5 B4 D5 C5', 'A4 - - - . C4 E4 A4', 'B4 - - - . E4 C5 B4', 'A4 - - - - - - .'], left = ['E2 . . . . . . .', 'A2 E3 A3 . A2 . . .', 'E2 E3 G#3 . E2 . . .', 'A2 E3 A3 . A2 E3 . .', 'E2 . . . . . . .', 'A2 E3 A3 . F2 . . .', 'E2 E3 G#3 . E2 . . .', 'A2 E3 A3 . E3 . A2 .'], bass = ['E1', 'A1', 'E1', 'A1', 'E1', 'F1', 'E1', 'A1']
  const boom = (n, loud) => { const f = hz(n); return t => loud * Math.tanh(2.4 * Math.sin(TAU * (f * t + 1.6 * (1 - Math.exp(-t * 30))))) * Math.min(t / .003, 1) * Math.exp(-t * 1.25) }
  for (let b = 0; b < bars; b++) {
    const at = b * bar, k = b % 8, drums = (b >= 4 && b < 16) || (b >= 18 && b < 26), full = b >= 8 && b < 16 || b >= 18 && b < 26
    for (const [hand, pan] of [[tune[k], .2], [left[k], -.25]]) hand.split(' ').forEach((n, e, all) => { if (n === '-' || n === '.') return; let on = 1; while (all[e + on] === '-') on++; const long = q / 2 * (on > 1 ? on : pan > 0 ? 1.1 : 1.6); put(old, at + e * q / 2 + .006 * Math.sin(b * 5 + e * 3), long + .9, pan, fm(key(n), long, pan > 0 ? .25 : .17, { ratio: 2, bend: .8, die: on > 1 ? 2.8 : 1.9 })) })
    if (!drums) continue
    put(tr, at, q * 2.4, 0, boom(key(bass[k]) + 12, .62)); put(tr, at, .3, 0, kick(.8)); if (k % 2) { put(tr, at + q * 2.5, q * 1.4, 0, boom(key(bass[k]) + 12, .5)); put(tr, at + q * 2.5, .3, 0, kick(.6)) }
    put(tr, at + q * 2, .4, .05, clap(.34)); if (k === 7) put(tr, at + q * 3.75, .3, .1, clap(.18))
    for (let e = 0; e < 16; e++) if (e % 2 === 0 || full && [3, 11].includes(e)) put(tr, at + e * q / 4, .1, .3, hat(e % 4 ? .07 : .1, 48)); if (full && k % 4 === 3) for (let e = 0; e < 9; e++) put(tr, at + q * 3 + e * q / 9, .06, -.3 + e * .07, hat(.045 + e * .005, 60))
  }
  // a record that has been played: it turns a little unevenly, has lost its top, and crackles
  let low = [0, 0]; for (const c of [0, 1]) { const from = old[c].slice(); for (let i = 0; i < from.length; i++) { const p = i + 70 * Math.sin(TAU * .55 * i / R) + 71, a = Math.floor(p), v = (from[a] || 0) + ((from[a + 1] || 0) - (from[a] || 0)) * (p - a); low[c] += .19 * (v - low[c]); old[c][i] = low[c] * 2.0 + (noise() > .99988 ? noise() * .05 : 0) + noise() * .0016 } }
  room(old, .3, 1.9)
  // 1:12, his mother at the door: three knocks on wood, and the handle
  for (const [k, at] of [0, .21, .43].entries()) put(old, 72 + at, .2, .55, t => (.5 + k * .06) * (Math.sin(TAU * 172 * t) + .5 * Math.sin(TAU * 291 * t)) * Math.exp(-t * 42) + .12 * noise() * Math.exp(-t * 160)); for (const at of [1.15, 1.31]) put(old, 72 + at, .06, .55, t => .16 * noise() * Math.exp(-t * 95))
  // and it makes way for the drum each time
  for (const c of [0, 1]) for (let i = 0; i < tr[c].length; i++) { const b = i / R / bar, on = (b >= 4 && b < 16) || (b >= 18 && b < 26); tr[c][i] += old[c][i] * (on ? 1 - .5 * Math.exp(-(b % 1) * bar * 5) : 1) }
  write('elise', tr, { title: 'fur elise (cant sleep flip)', artist: 'after L. van Beethoven (1810), played by Warren' })
}
// ---- 2007: the mountain king, on a game machine with a drum kit
{
  const e = 60 / 150 / 2, line = ['B3 C#4 D4 E4 F#4 D4 F#4 -', 'F4 C#4 F4 - E4 C4 E4 -', 'B3 C#4 D4 E4 F#4 D4 F#4 B4', 'A4 F#4 D4 F#4 A4 - - -'], high = ['F#4 G#4 A#4 B4 C#5 A#4 C#5 -', 'D5 A#4 D5 - C#5 A#4 C#5 -', 'F#4 G#4 A#4 B4 C#5 A#4 C#5 -', 'D5 A#4 D5 - C#5 - - -'], low = ['B1 F#2', 'B1 F#2', 'B1 F#2', 'D2 A2'], lowh = ['F#1 C#2', 'F#1 C#2', 'F#1 C#2', 'F#1 C#2']
  const blocks = [line, line, high, high, line, line, high, line]; let at = 0; const tr = track(62); let speed = 1
  blocks.forEach((b, n) => { for (let k = 0; k < 4; k++) { const E = e * speed, bass = (b === high ? lowh : low)[k].split(' '); b[k].split(' ').forEach((t, j) => { if (t !== '-') { const long = E * .9 * (b[k].split(' ')[j + 1] === '-' ? 2 : 1); put(tr, at + j * E, long, -.15, square(key(t), long, .2, n % 2 ? .25 : .5)); if (n > 3) put(tr, at + j * E, long, .3, square(key(t) + 12, long, .09, .125)) }
      put(tr, at + j * E, E * .8, .1, square(key(bass[j % 2]) + (n > 5 && j % 2 ? 12 : 0), E * .7, .26, .5)); if (n) { if (n < 6 ? j % 4 === 0 : j % 2 === 0) put(tr, at + j * E, .3, 0, kick(.8)); if (j % 4 === 2) put(tr, at + j * E, .25, 0, clap(.4)); put(tr, at + j * E, .06, .3, hat(.08, 60)) } }); at += 8 * E } speed *= .94 })
  const cut = Math.ceil((at + .8) * R); put(tr, at, .5, 0, kick(1)); for (const n of ['B2', 'F#3', 'B3', 'D4', 'B4']) put(tr, at, .5, 0, square(key(n), .42, .16)); const out = tr.map(d => d.slice(0, cut + R)); for (const d of out) for (let i = 0; i < d.length; i++) d[i] = Math.tanh(d[i] * 1.5); write('king', out, { title: 'mountain king (8bit rmx)', artist: 'after E. Grieg (1875), played by Warren' }, { crush: 48, top: .54 }) // (square waves are loud all the time: as high as the others they are twice as loud, and past full once they are packed)
}
// ---- 2008: Bach's first prelude, on bells of glass at the bottom of a tank
{
  const q = 60 / 63, s = q / 4, bar = q * 4, B = ['C4 E4 G4 C5 E5', 'C4 D4 A4 D5 F5', 'B3 D4 G4 D5 F5', 'C4 E4 G4 C5 E5', 'C4 E4 A4 E5 A5', 'C4 D4 F#4 A4 D5', 'B3 D4 G4 D5 G5', 'B3 C4 E4 G4 C5', 'A3 C4 E4 G4 C5', 'D3 A3 D4 F#4 C5', 'G3 B3 D4 G4 B4', 'G3 A#3 E4 G4 C#5', 'F3 A3 D4 A4 D5', 'F3 G#3 D4 F4 B4', 'E3 G3 C4 G4 C5', 'E3 F3 A3 C4 F4', 'D3 F3 A3 C4 F4', 'G2 D3 G3 B3 F4', 'C3 E3 G3 C4 E4', 'C3 G3 C4 E4 C5']
  const glass = (n, long, loud) => { const f = hz(n), die = 1.9 * (1.3 - n / 140); return t => { const e = Math.min(t / .003, 1) * Math.exp(-t / die); return loud * e * (Math.sin(TAU * f * t + .9 * Math.exp(-t * 7) * Math.sin(TAU * f * 3 * t)) + .22 * Math.exp(-t * 3) * Math.sin(TAU * f * 4.02 * t)) } }
  const breath = (n, long, loud) => { const f = hz(n), d = [-.0042, .0009, .0051]; let y = 0; return t => { let v = 0; d.forEach((k, i) => { v += saw(f * (1 + k) * t + i * .31) }); y += (.035 + .02 * Math.sin(t * .8)) * (v / 3 - y); return loud * y * Math.min(t / 1.4, 1) * Math.min(Math.max((long - t) / 1.6, 0), 1) } }
  const tr = track(bar * B.length + 6), pad = track(bar * B.length + 6); B.forEach((c, b) => { const n = c.split(' ').map(key), at = b * bar, last = b === B.length - 1
    if (last) n.forEach((k, i) => put(tr, at + i * s * 1.5, 5, -.5 + i * .25, glass(k + 12, 2, .3))); else for (let half = 0; half < 2; half++) [0, 1, 2, 3, 4, 2, 3, 4].forEach((k, i) => { const long = k < 2 ? q * 1.6 : s * 2.4; put(tr, at + (half * 8 + i) * s + Math.sin(b * 7 + i) * .004, long + 1.8, -.55 + k * .28, glass(n[k] + 12, long, (k === 4 ? .30 : k < 2 ? .25 : .19) * (half ? .86 : 1))) })
    for (const k of [n[0] - 12, n[0], n[2], n[3]]) put(pad, at, bar + 1.6, k % 2 ? .6 : -.6, breath(k, bar + 1.5, .5))
    put(tr, at, bar + .6, 0, fm(n[0] - 12, bar, .26, { bend: .4, die: 3.2 })) })
  // every bell once more from the other side of the glass, and the pump
  for (const c of [0, 1]) { const e = Math.round(q * .75 * R), dry = tr.map(d => d.slice()); for (let i = e; i < tr[c].length; i++) tr[c][i] += dry[1 - c][i - e] * .30 + (i > e * 2 ? dry[c][i - e * 2] * .13 : 0); let lp = 0; for (let i = 0; i < tr[c].length; i++) { lp += .02 * (noise() - lp); tr[c][i] += pad[c][i] * .9 + lp * .012 } }
  for (let k = 0; k < 44; k++) { const at = (k * 1.7 + 2.3 * Math.abs(Math.sin(k * 3.1))) % (bar * B.length), f0 = 380 + 500 * Math.abs(Math.sin(k * 1.9)); put(tr, at, .12, Math.sin(k * 2.3) * .8, t => .035 * Math.sin(TAU * f0 * (t + t * t * 5)) * Math.exp(-t * 34) * Math.min(t / .002, 1)) }
  room(tr, .34, 3.2, .35); write('prelude', tr, { title: 'prelude in C (night tank mix)', artist: 'after J.S. Bach (1722), played by Warren' })
}
// ---- 2009: a ringtone with as many voices as the telephone had
{
  const q = 60 / 132, tune = 'C5 C5 G5 G5 A5 A5 G5 -|F5 F5 E5 E5 D5 D5 C5 -|G5 G5 F5 F5 E5 E5 D5 -|G5 G5 F5 F5 E5 E5 D5 -|C5 C5 G5 G5 A5 A5 G5 -|F5 F5 E5 E5 D5 D5 C5 -'.split('|'), chord = ['C E G,C E G,F A C,C E G', 'F A C,C E G,G B D,C E G', 'C E G,F A C,C E G,G B D', 'C E G,F A C,C E G,G B D', 'C E G,C E G,F A C,C E G', 'F A C,C E G,G B D,C E G']
  const bell = (n, long, loud) => fm(n, long, loud, { ratio: 3.5, bend: 1.5, dull: 7, die: .7 }), tr = track(q * 8 * 13 + 2)
  for (let turn = 0; turn < 2; turn++) tune.forEach((l, b) => { const at = (turn * 6 + b) * 8 * q; l.split(' ').forEach((t, j) => { if (t === '-') { for (let k = 0; k < 4; k++) put(tr, at + (j + k / 4) * q, .5, .5, bell(key('C6') + [0, 4, 7, 12][k], .1, .1)); return } const n = key(t), long = q * (l.split(' ')[j + 1] === '-' ? 1.8 : .85); put(tr, at + j * q, long + .5, 0, bell(n + 12, long, .26)); put(tr, at + j * q, long, -.2, square(n, long * .8, .05, .25)); if (turn) put(tr, at + (j + .5) * q, .5, .45, bell(n + 16, .1, .08)) })
    chord[b].split(',').forEach((c, k) => { const n = c.split(' ').map(x => key(x + '4')); put(tr, at + k * 2 * q, q, 0, fm(n[0] - 24, q * .8, .24, { bend: .8, die: .5 })); for (const s of [.5, 1.5]) for (const x of n) put(tr, at + (k * 2 + s) * q, q * .4, x % 2 ? .35 : -.35, square(x, q * .22, .035, .25)); put(tr, at + (k * 2 + 1) * q, q, 0, fm(n[0] - 17, q * .7, .16, { bend: .8, die: .4 })); for (let h = 0; h < 4; h++) put(tr, at + (k * 2 + h / 2) * q, .04, .2, hat(.045, 90)) }) })
  for (let k = 0; k < 8; k++) put(tr, q * 96 + k * q / 4, 1.2, 0, bell(key('C5') + [0, 4, 7, 12, 16, 19, 24, 28][k], .4, .18)); write('kirakira', tr, { title: 'きらきら星 ♡ 着メロ', artist: 'French tune (1761), played by Warren' }, { top: .52 })
}
// ---- 2011: Chopin on a cheap electric piano, a slow kick under it, rain on the roof and dust in the groove
{
  const q = 60 / 92, H = 'G3 B3 E4,F#3 B3 E4|F#3 A3 E4,F3 A3 E4|F3 A3 D#4,E3 A3 D#4|E3 G#3 D4,E3 G3 D4|E3 G3 C#4,E3 F#3 C4|D#3 F#3 C4,D3 F#3 C4|D3 F3 B3,D3 E3 B3|C3 E3 A3,B2 D#3 A3|B2 E3 G3,B2 D#3 F#3|E3 G3 B3,E3 G3 B3'.split('|').map(b => b.split(',').map(c => c.split(' ').map(key)))
  const M = 'B4:3 C5:1|B4:3 C5:1|B4:3 C5:1|B4:3 A#4:1|A4:3 B4:1|A4:3 B4:1|A4:3 B4:1|A4:2 F#4:2|G4:2 F#4:2|E4:4'.split('|'), bars = H.length, tr = track((bars * 2 + 1) * 4 * q + 3), low = track((bars * 2 + 1) * 4 * q + 3)
  const reed = (n, long, loud) => { const f = hz(n); return t => loud * Math.min(t / .006, 1) * Math.exp(-t / 1.1) * (t > long ? Math.exp(-(t - long) * 14) : 1) * (Math.sin(TAU * f * t + 1.1 * Math.exp(-t * 5) * Math.sin(TAU * f * t)) + .16 * Math.exp(-t * 9) * Math.sin(TAU * f * 7 * t)) * (1 + .12 * Math.sin(t * 27)) }
  for (let turn = 0; turn < 2; turn++) for (let b = 0; b < bars; b++) { const at = (turn * bars + b + 1) * 4 * q
    H[b].forEach((c, half) => { for (let k = 0; k < 4; k++) if (turn || k % 2 === 0) for (const n of c) put(tr, at + (half * 2 + k / 2) * q + .004 * Math.sin(n + k), q, n % 2 ? .4 : -.4, reed(n + 12, q * .42, .15 * (k % 2 ? .7 : 1))); put(low, at + half * 2 * q, q * 2, 0, t => .62 * Math.sin(TAU * hz(c[0] - 12) * t) * Math.min(t / .03, 1) * Math.min(Math.max((q * 1.9 - t) / .1, 0), 1)) })
    let on = 0; for (const w of M[b].split(' ')) { const [n, long] = w.split(':'); put(tr, at + on * q, long * q + 1, .06, reed(key(n) + 12, long * q * .96, .4)); on += +long }
    if (turn || b > 3) for (let k = 0; k < 4; k++) { put(low, at + k * q, .5, 0, kick(.8)); put(tr, at + (k + .5) * q, .1, .3, hat(.11, 60)); if (k % 2) put(tr, at + k * q, .25, -.1, clap(.2)) } }
  for (let k = 0; k < 4; k++) put(low, k * q, .5, 0, kick(.5 + k * .1))
  // what is low gives way whenever the kick comes; over all of it the rain, and a click where the dust is, once every turn of the record
  const turn = 60 / 33.3; for (const c of [0, 1]) { let a = 0, y = 0; for (let i = 0; i < tr[c].length; i++) { const t = i / R, duck = 1 - .45 * Math.exp(-((t / q) % 1) * 5) * (t > 20 * q ? 1 : .3); const n = noise(); a += .22 * (n - a); y += .004 * (a - y); tr[c][i] = tr[c][i] * duck + low[c][i] + (a - y) * .028 * (1 + .5 * Math.sin(t * .37 + c)); const g = (t % turn) * R | 0; if (g < 40) tr[c][i] += .14 * (1 - g / 40) * (n > 0 ? 1 : -1) } }
  for (let k = 0; k < 90; k++) { const at = 97.3 * k % ((bars * 2 + 1) * 4 * q), f0 = 900 + 700 * Math.abs(Math.sin(k * 2.7)); put(tr, at, .06, Math.sin(k * 1.3), t => .03 * Math.sin(TAU * f0 * t) * Math.exp(-t * 80)) }
  room(tr, .2, 2.2, .4); write('rain', tr, { title: 'prelude in e minor (rain on side b)', artist: 'after F. Chopin (1839), played by Warren' })
}
// ---- 2014: Satie at three in the morning, slowed, with the fan on
{
  const q = 60 / 58, bar = q * 3, G = [['G2', 'B3 D4 F#4'], ['D2', 'A3 C#4 F#4']], tune = [[], [], [], [], [['F#5', 1, 1], ['A5', 2, 1]], [['G5', 0, 1], ['F#5', 1, 1], ['C#5', 2, 1]], [['B4', 0, 1], ['C#5', 1, 1], ['D5', 2, 1]], [['A4', 0, 3]], [['F#4', 0, 3]], [], [], [], [['F#5', 1, 1], ['A5', 2, 1]], [['G5', 0, 1], ['F#5', 1, 1], ['C#5', 2, 1]], [['B4', 0, 1], ['C#5', 1, 1], ['D5', 2, 1]], [['A4', 0, 3]], [['C#5', 0, 3]], [['F#5', 0, 3]], [['E4', 0, 3]], []]
  const soft = (n, long, loud) => fm(n, long, loud, { bend: .55, dull: 5, die: 2.8 }), tr = track(bar * 24 + 5); for (let b = 0; b < 24; b++) { const at = b * bar + Math.sin(b * 5) * .02, [l, c] = G[b % 2]; put(tr, at, bar + 1.5, -.2, soft(key(l), bar, .34)); for (const [k, n] of c.split(' ').entries()) put(tr, at + q + k * .012, q * 2 + 1.4, -.05 + k * .1, soft(key(n), q * 2, .12)); for (const [n, w, d] of tune[b % 20] || []) put(tr, at + w * q + .015, d * q + 1.6, .2, soft(key(n), d * q, .3)) }
  room(tr, .38, 3.4, .5); // a tape: it wavers, it hisses, its top is gone
  let hum = [0, 0]; const old = tr.map(d => d.slice()); for (const c of [0, 1]) { let lp = 0, m = 0; for (const v of old[c]) m = Math.max(m, Math.abs(v)); for (let i = 0; i < tr[c].length; i++) { const w = i + (Math.sin(i / R * TAU * .55) * .0011 + Math.sin(i / R * TAU * 6.1) * .00006) * R + 60, a = Math.floor(w), f = w - a, v = (old[c][a] || 0) * (1 - f) + (old[c][a + 1] || 0) * f; lp += .33 * (v - lp); hum[c] += .06 * (noise() - hum[c]); tr[c][i] = lp + hum[c] * m * .045 } }
  write('gymnopedie', tr, { title: 'gymnopedie no. 1 (slowed)', artist: 'after E. Satie (1888), played by Warren' })
}
// ---- 2020: the same record, the way everybody put it under a video then: played too slowly, so that it is lower and sadder, in a larger room
{
  const slow = .77, tr = track((nite.to - nite.from) / slow + 3); for (const [c, d] of nite.tr.entries()) { let y = 0, z = 0; for (let i = 0; i < (nite.to - nite.from) / slow * R; i++) { const at = nite.from * R + i * slow, k = Math.floor(at), v = d[k] + (d[k + 1] - d[k]) * (at - k); y += .2 * (v - y); z += .5 * (y - z); tr[c][i] = (z * 1.15 + v * .12) * Math.min(1, i / R / 2.5) } }
  room(tr, .5, 4.2, .45); write('slowed', tr, { title: 'canon (slowed + reverb)', artist: 'after J. Pachelbel (c. 1690), played by Warren' }, { rate: '96k' })
}
