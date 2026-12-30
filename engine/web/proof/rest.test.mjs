// When a browser paints the window, and when it rests (engine/web/site/rest.js):   node --test engine/web/proof/rest.test.mjs
import assert from 'node:assert/strict'
import { describe, it } from 'node:test'
import { heard, resting } from '../site/rest.js'

/** A window on a screen of `hz`, whose engine says `now()` of itself. */
function screen({ hz = 120, moving = () => false, due = () => false, held = () => false } = {}) {
  let t = 0, quiet = 0, id = 0; const jobs = new Map(), said = { paint: [], look: [], past: [] }
  const win = { requestAnimationFrame: (f) => jobs.set(++id, { at: (Math.floor((t * hz) / 1000 + 1e-6) + 1) * (1000 / hz), f }), setTimeout: (f, ms) => (jobs.set(++id, { at: t + ms, f }), id), clearTimeout: (n) => jobs.delete(n) }
  let last = 0; const state = () => { quiet = moving(t) ? 0 : quiet + (t - last) / 1000; last = t; return { moving: moving(t), quiet } }
  const rest = resting({ win, now: () => t, due, held, paint: () => (said.paint.push(t), state()), look: () => (said.look.push(t), state()), past: () => said.past.push(t) })
  /** until `ms` */
  const go = (ms) => { for (;;) { const next = [...jobs].filter(([, j]) => j.at <= ms).sort((a, b) => a[1].at - b[1].at)[0]; if (!next) break; jobs.delete(next[0]); t = next[1].at; next[1].f() } t = ms }
  rest.begin(); return { rest, go, said, between: (a, b, what = 'paint') => said[what].filter((x) => x > a && x <= b).length }
}

describe('a window in a browser', () => {
  it('goes as fast as the screen while something moves, and rests soon after', () => {
    const s = screen({ moving: (t) => t < 1000 }); s.go(1000)
    assert.ok(s.between(0, 1000) > 115)
    s.go(60_000); assert.equal(s.rest.asleep, true); assert.equal(s.between(2000, 60_000), 0)
    assert.ok(s.between(5000, 60_000, 'look') < 60)
  })
  it('paints what goes on by itself some thirty times a second', () => {
    const s = screen(); s.go(300); assert.ok(s.between(0, 300) > 6); assert.ok(s.between(0, 300) < 12)
  })
  it('shows every picture of a film', () => {
    const s = screen({ due: () => true }); s.go(300); assert.ok(s.between(0, 300) > 30)
  })
  it('is there with the next picture of the screen when it is touched, and has let the time before that go by', () => {
    const s = screen(); s.go(20_000); assert.equal(s.rest.asleep, true); s.go(20_003); s.rest.stir()
    assert.deepEqual(s.said.past, [20_003]); s.go(20_020); assert.equal(s.between(20_003, 20_020), 2)
    s.go(40_000); assert.equal(s.rest.asleep, true)
  })
  it('wakes by itself when something begins', () => {
    const s = screen({ moving: (t) => t > 30_000 && t < 31_000 }); s.go(29_000); assert.equal(s.rest.asleep, true)
    s.go(31_000); assert.ok(s.between(30_000, 31_000) > 1); assert.equal(s.between(29_000, 30_000), 0)
  })
  it('does not rest before the first picture is all there', () => {
    let first = true; const s = screen({ held: () => first }); s.go(10_000); assert.equal(s.rest.asleep, false)
    first = false; s.go(20_000); assert.equal(s.rest.asleep, true)
  })
})

describe('the engine, listened to', () => {
  it('stirs before it is told something, and not when it is only asked', () => {
    const all = []; class Engine { #n = 1; down(x) { all.push(['down', x]); return this.#n } at() { return `/${this.#n}` } }
    const w = heard(new Engine(), ['at'], () => all.push('stir'))
    assert.equal(w.at(), '/1'); assert.deepEqual(all, []); assert.equal(w.down(4), 1); assert.deepEqual(all, ['stir', ['down', 4]]); assert.equal(w.nothing, undefined)
  })
})
