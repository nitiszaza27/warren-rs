// What time the server has it, to a few milliseconds, whatever this machine's own clock says. Everything that is on together hangs on this: "it is at 61 s when the server's clock says so and so" is only as true as the
// clock it is read by. It used to be told by the engine, out of the answers to what was pressed: those come after a look into the database or five, and the engine's own idea of what time it is stands still
// while a frame takes long or the window is not seen. Two people were a second and more apart by that, for as long as it lasted.
// Here it is asked for, bare, a few times over; the answer that was the quickest there and back is the one that cannot be far off (by half of that way, at the very most). An older one counts less: clocks drift.

/** an answer: how far ahead of `performance.now()` the server's clock is by it, how long it took, and when that was */
interface Told {
  off: number;
  trip: number;
  at: number;
}
/** how much worse an answer gets with its age, in ms a ms: a poor clock runs away by that much */
const DRIFT = 0.00005;
const KEPT = 24;

export class Clock {
  private all: Told[] = [];
  private off: number | null = null;
  /** how far the wall's clock is ahead of the one that only runs. It changes at once when the machine slept, or when somebody put the clock right */
  private gap = Date.now() - performance.now();
  private timer: ReturnType<typeof setTimeout> | undefined;
  private left = 0;
  private asks = 0;
  private said = NaN;
  private saidWay = NaN;
  private going = false;

  /** `where`: what answers with the time in ms. `say`: how far it is ahead of `Date.now()`, and how long a word takes, whenever that is known better */
  constructor(
    private readonly where: string,
    private readonly say: (ahead: number, way: number) => void,
  ) {}

  /** While somebody is at something, or about to be */
  run(on: boolean): void {
    if (on === this.going) return;
    this.going = on;
    clearTimeout(this.timer);
    if (on) this.anew();
  }
  /** (a line that was gone, a window that comes back: a few times quickly, and then now and then) */
  anew(): void {
    this.left = 6;
    clearTimeout(this.timer);
    if (this.going) void this.ask();
  }
  get known(): boolean {
    return this.off !== null;
  }
  /** `ahead`: what to go by until the first answer is here */
  now(ahead = 0): number {
    this.slept();
    return this.off === null ? Date.now() + ahead : performance.now() + this.off;
  }
  /** half of the quickest way there and back, of late */
  get way(): number {
    return Math.min(...this.all.slice(-8).map((x) => x.trip)) / 2;
  }

  /** The clock that only runs stands still while a laptop sleeps, and the wall's does not: what is missing is put on at once, and then it is asked anew. */
  private slept(): void {
    const gap = Date.now() - performance.now();
    const by = gap - this.gap;
    this.gap = gap;
    if (Math.abs(by) < 60 || this.off === null) return;
    this.off += by;
    this.all = [];
    this.anew();
  }
  private async ask(): Promise<void> {
    const n = ++this.asks;
    const a = performance.now();
    try {
      const r = await fetch(this.where, { cache: 'no-store', credentials: 'omit' });
      const b = performance.now();
      const t = r.ok ? Number(await r.text()) : NaN;
      this.slept();
      // (one that took this long says nothing: the machine slept over it, or the line stood still)
      if (Number.isFinite(t) && t > 1e12 && b - a < 4000) this.take({ off: t - (a + b) / 2, trip: b - a, at: b });
    } catch {
      /* the line is gone: what is known goes on being true */
    }
    if (!this.going || n !== this.asks) return;
    this.left--;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.ask(), this.left > 0 ? 70 : 15_000);
  }
  private take(x: Told): void {
    this.all.push(x);
    if (this.all.length > KEPT) this.all.shift();
    const now = performance.now();
    const worth = (o: Told) => o.trip / 2 + (now - o.at) * DRIFT;
    this.off = this.all.reduce((a, b) => (worth(b) < worth(a) ? b : a)).off;
    const ahead = Math.round(performance.now() + this.off - Date.now());
    const way = Math.round(this.way);
    if (Math.abs(ahead - this.said) < 3 && Math.abs(way - this.saidWay) < 25) return;
    [this.said, this.saidWay] = [ahead, way];
    this.say(ahead, way);
  }
}
