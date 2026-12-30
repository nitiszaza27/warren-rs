// The server's clock, as a page of players has it (clock.ts): on a slow, uneven line, by a machine whose own clock is wrong, and by a laptop that slept.
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { Clock } from './clock';

/** the server's time is `AHEAD` ms further than this machine thinks */
const AHEAD = 1730;
let [mono, wall] = [0, 0];
let line = () => 20;
const real = () => wall + AHEAD;
const goes = async (ms: number) => {
  for (let k = 0; k < ms; k++) {
    mono++;
    wall++;
    await vi.advanceTimersByTimeAsync(1);
  }
};
beforeEach(() => {
  [mono, wall] = [5000, 1_790_000_000_000];
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });
  vi.spyOn(performance, 'now').mockImplementation(() => mono);
  vi.spyOn(Date, 'now').mockImplementation(() => wall);
  vi.stubGlobal('fetch', async () => {
    await new Promise((r) => setTimeout(r, line()));
    const t = String(real());
    await new Promise((r) => setTimeout(r, line()));
    return { ok: true, text: async () => t };
  });
});
afterEach(() => (vi.useRealTimers(), vi.unstubAllGlobals(), vi.restoreAllMocks()));

it('goes by the answer that was the quickest, and says how far it is ahead', async () => {
  let n = 0;
  // (there and back never take the same: one way of 40 ms, and up to 160 more now and then)
  line = () => 20 + [160, 90, 2, 1, 40, 3, 120, 0][n++ % 8]!;
  const said: number[] = [];
  let way = 0;
  const c = new Clock('/api/clock', (k, w) => void (said.push(k), (way = w)));
  expect(c.now(500)).toBe(wall + 500);
  c.run(true);
  await goes(2500);
  expect(Math.abs(c.now() - real())).toBeLessThan(4);
  expect(Math.abs(said.at(-1)! - AHEAD)).toBeLessThan(4);
  // (and how long a word takes, when nothing holds it up)
  expect(way).toBeGreaterThan(18);
  expect(way).toBeLessThan(24);
  // and it stays so while the wall's clock is put right by an hour: that is seen at once, and asked about anew
  wall += 3_600_000;
  await goes(1500);
  expect(Math.abs(c.now() - real())).toBeLessThan(4);
});

it('a laptop that slept has the right time from its first moment awake', async () => {
  line = () => 25;
  const c = new Clock('/api/clock', () => {});
  c.run(true);
  await goes(1500);
  // (the clock that only runs stood still for ten minutes)
  wall += 600_000;
  expect(Math.abs(c.now() - real())).toBeLessThan(4);
  c.run(false);
});

it('a line that is gone changes nothing', async () => {
  line = () => 25;
  const c = new Clock('/api/clock', () => {});
  c.run(true);
  await goes(1000);
  vi.stubGlobal('fetch', async () => Promise.reject(new Error('offline')));
  c.anew();
  await goes(1000);
  expect(Math.abs(c.now() - real())).toBeLessThan(4);
  c.run(false);
});
