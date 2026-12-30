// Round 53: three people at the same thing, by a clock that is made up: each with a line of their own, a player that takes its own time to begin, and an idea of what time it is that is a little wrong. The server between them is
// the real machine (shared/watch.ts), what keeps each player is the real keeper (engine/live/src/keep.ts). What is asked of them is what the people at it would hear. (The same with real players: scripts/sync.mjs)
import { beforeEach, describe, expect, it } from 'vitest';
import { publicWatch, reduceWatch, type FoundVideo, type WatchBody, type WatchRecord, type WatchState } from '$shared/watch';
import type { Media } from '../../../web/src/features/watch/media';
import { YtState } from '../../../web/src/features/watch/yt';
import { forget, INTO, Keeper, spot, type On } from './keep';
import type { ShowSaid } from './wire';

/** Time that goes when it is told to */
class World {
  t = 1000;
  private q: { at: number; n: number; f: () => void }[] = [];
  private n = 0;
  later = (f: () => void, ms: number) => {
    const x = { at: this.t + Math.max(0, ms), n: ++this.n, f };
    this.q.push(x);
    return x;
  };
  drop = (h: unknown) => void (this.q = this.q.filter((x) => x !== h));
  every(f: () => void, ms: number) {
    this.later(() => (f(), this.every(f, ms)), ms);
  }
  run(ms: number) {
    const end = this.t + ms;
    for (;;) {
      this.q.sort((a, b) => a.at - b.at || a.n - b.n);
      if (!this.q.length || this.q[0]!.at > end) break;
      const x = this.q.shift()!;
      this.t = x.at;
      x.f();
    }
    this.t = end;
  }
}
const SERVER = 1_790_000_000_000;

interface Kind {
  src: 'ug' | 'yt' | 'sc' | 'sp';
  begins: number;
  cold: number;
  loads: number;
  jump: number;
  /** how often it says where it is; 0: it is read off it */
  says: number;
  rate: boolean;
  whole: boolean;
  /** what another speed costs it, ms */
  turn: number;
  /** begun where it was only just set to, it counts three tenths of a second that are not heard, and stopped in them it stands where it stood; told to go on at once after that, it freezes now and then. And however short it
   *  is stopped, it stands for a fifth of a second */
  lies?: boolean;
  /** set no further than so many seconds from where it stands, it begins as quickly as if it had stayed there */
  near?: number;
}
const UG: Kind = { src: 'ug', begins: 35, cold: 60, loads: 300, jump: 40, says: 0, rate: true, whole: false, turn: 0 };
/** as Safari's engine has it: a change of speed and a jump cost half a second each */
const UG_SAFARI: Kind = { src: 'ug', begins: 65, cold: 375, loads: 300, jump: 445, says: 0, rate: true, whole: false, turn: 400, lies: true };
const YT: Kind = { src: 'yt', begins: 130, cold: 600, loads: 900, jump: 350, says: 250, rate: true, whole: false, turn: 0 };
const SC: Kind = { src: 'sc', begins: 80, cold: 600, loads: 900, jump: 60, says: 20, rate: false, whole: false, turn: 0, near: 3 };
const SP: Kind = { src: 'sp', begins: 70, cold: 420, loads: 700, jump: 600, says: 500, rate: false, whole: true, turn: 0 };

class Player implements Media {
  ready = false;
  state: number = YtState.Cued;
  duration = 200;
  videoId = '';
  muted = false;
  playingSince = 0;
  speed = 1;
  readonly canVolume = true;
  readonly driftS = 0.3;
  readonly holdS = 0.1;
  readonly nudge: number;
  readonly canRate: boolean;
  readonly wholeSeconds: boolean;
  heardAt?: number;
  heards?: number;
  /** what is heard: where it was at a moment, and whether it goes */
  private from = { t: 0, p: 0, goes: false };
  private said = { t: 0, p: 0 };
  private turn = 0;
  private went = false;
  /** every jump and every stop while it went */
  breaks = 0;
  on: (st: number) => void = () => {};
  constructor(
    private w: World,
    private k: Kind,
  ) {
    [this.nudge, this.canRate, this.wholeSeconds] = [k.src === 'yt' ? 0.05 : 0.04, k.rate, k.whole];
    if (k.says) [this.heardAt, this.heards] = [0, 0];
    this.has = w.t + k.loads * 1.5;
    if (k.src === 'ug') this.there = () => w.t >= this.has;
    w.later(() => ((this.ready = true), this.on(this.state)), k.loads);
    if (k.says)
      w.every(() => {
        if (!this.from.goes) return;
        this.said = { t: this.w.t, p: this.real() };
        this.heards!++;
      }, k.says);
  }
  real(t = this.w.t): number {
    return this.from.p + (this.from.goes ? (Math.max(0, t - this.from.t) / 1000) * this.speed : 0);
  }
  /** made ready without a sound: that is not going, to anybody's ears */
  hushed = false;
  get goes(): boolean {
    return this.from.goes && !this.hushed;
  }
  private asked = 0;
  private lying = false;
  private frail = false;
  private stopped = -1e9;
  now(): number {
    if (this.lying && this.from.goes && this.from.t - this.w.t < 1e6) return Math.max(this.real(), this.from.p + Math.min(0.292, (this.w.t - this.asked) / 1000));
    return this.k.says && this.from.goes ? this.said.p + ((this.w.t - this.said.t) / 1000) * this.speed : this.real();
  }
  private set(st: number): void {
    this.state = st;
    this.on(st);
  }
  play(): void {
    if (this.from.goes) return;
    const n = ++this.turn;
    if (this.k.lies) {
      [this.asked, this.playingSince, this.lying] = [this.w.t, this.w.t, !this.went];
      const takes = this.frail && this.w.t - this.stopped < 250 && Math.random() < 0.3 ? 1e9 : this.went ? Math.max(this.k.begins, 186 - (this.w.t - this.stopped)) : this.k.cold;
      this.from = { t: this.w.t + takes * (0.97 + Math.random() * 0.06), p: this.from.p, goes: true };
      return this.set(YtState.Playing);
    }
    this.w.later(
      () => {
        if (n !== this.turn) return;
        [this.from, this.said, this.heards, this.playingSince, this.went] = [{ t: this.w.t, p: this.from.p, goes: true }, { t: this.w.t, p: this.from.p }, this.k.says ? 0 : undefined, this.w.t, true];
        this.set(YtState.Playing);
      },
      (this.went ? this.k.begins : this.k.cold) * (0.9 + Math.random() * 0.2),
    );
  }
  pause(): void {
    this.turn++;
    const was = this.from.goes;
    let p = this.real();
    const counted = this.now() - this.from.p;
    if (was) [this.stopped, this.frail] = [this.w.t, !!this.k.lies && counted < 0.2 && this.from.t - this.w.t < 1e6];
    if (this.lying && was) {
      this.went = counted > 0.26;
      if (p < this.from.p + 0.38) p = this.from.p + Math.max(0, p - this.from.p - 0.292);
    }
    this.from = { t: this.w.t, p, goes: false };
    if (was) this.set(YtState.Paused);
  }
  private has = 0;
  there?: () => boolean;
  seek(to: number): void {
    const p = this.k.whole ? Math.round(to) : to;
    const n = ++this.turn;
    const goes = this.from.goes;
    if (goes) this.breaks++;
    const near = this.went && Math.abs(p - this.real()) < (this.k.near ?? 0);
    this.from = { t: this.w.t, p, goes: false };
    this.said = { t: this.w.t, p };
    this.went = !goes ? near : this.went;
    this.has = this.w.t + this.k.loads / 3;
    if (goes) this.w.later(() => n === this.turn && ((this.from = { t: this.w.t, p, goes: true }), (this.said = { t: this.w.t, p }), (this.heards = this.k.says ? 0 : undefined)), this.k.jump * (0.9 + Math.random() * 0.2));
  }
  load(): void {}
  cue(id: string, p: number): void {
    this.pause();
    [this.videoId, this.from, this.went, this.has] = [id, { t: this.w.t, p, goes: false }, false, this.w.t + this.k.loads * 1.5];
    this.w.later(() => this.set(YtState.Cued), this.k.loads / 2);
  }
  volume(): void {}
  mute(): void {}
  rate(r: number): void {
    this.from = { ...this.from, t: this.w.t + (this.from.goes ? this.k.turn : 0), p: this.real() };
    this.said = { t: this.w.t, p: this.from.p };
    if (this.k.turn && this.from.goes) this.breaks++;
    this.speed = r;
  }
  destroy(): void {}
}

const FOUND: FoundVideo = { id: 'abc', title: 'a song', by: null, start: 0, src: 'ug', duration: 200 };

/** The server, and the people at it */
class Room {
  rec: WatchRecord | null = null;
  people: Person[] = [];
  private n = 0;
  constructor(readonly w: World) {}
  get now() {
    return SERVER + this.w.t;
  }
  do(p: Person, body: WatchBody, found?: FoundVideo) {
    this.w.later(() => {
      const was = this.rec;
      const r = reduceWatch(was, { channelId: 'c', userId: p.id, memberIds: ['a', 'b', 'c'], body, now: this.now, newId: () => `k${++this.n}`, crewId: 'cr', ...(found ? { found } : {}) });
      if (!r.ok) return;
      this.rec = r.rec;
      if (!r.changed || !this.rec) return;
      const [state, now] = [publicWatch(this.rec), this.now];
      for (const q of this.people) if (this.rec.viewers.includes(q.id)) this.w.later(() => q.hears(state, now), q.line());
    }, p.line());
  }
}
class Person {
  st: WatchState | null = null;
  k: Keeper | null = null;
  p: Player | null = null;
  private ways: number[] = [];
  private rev = 0;
  constructor(
    readonly room: Room,
    readonly id: string,
    readonly rtt: number,
    /** how far off their idea of the server's clock is, ms */
    readonly off: number,
    readonly kind: Kind,
  ) {
    room.people.push(this);
    room.w.every(() => this.k?.look(), 100);
  }
  line = () => this.rtt / 2 + Math.random() * this.rtt * 0.1;
  get now() {
    return this.room.now + this.off;
  }
  hears(s: WatchState, now: number) {
    this.ways.push(this.now - now);
    if (s.rev <= this.rev) return;
    this.rev = s.rev;
    // (what was pressed here stands until the server has had its say about it)
    if (this.deed && this.room.w.t < this.deed.until && s.at < this.deed.st.at) return void (this.st = { ...this.deed.st, peers: s.peers, viewers: s.viewers, rev: s.rev });
    this.deed = null;
    this.tell(s);
  }
  private deed: { st: WatchState; until: number } | null = null;
  private get way() {
    return this.ways.length ? [...this.ways].sort((a, b) => a - b)[Math.floor(this.ways.length * 0.8)]! : 80;
  }
  tell(s: WatchState) {
    this.st = s;
    const on: On = { key: s.video.key, id: s.video.id, src: this.kind.src, status: s.status as On['status'], pos: s.pos, at: s.at, duration: s.video.duration, may: true, gathers: !!s.gathers, alone: s.viewers.length < 2 };
    if (!this.k) {
      this.p = new Player(this.room.w, this.kind);
      const w = this.room.w;
      this.k = new Keeper(this.p, this.kind.src, { time: { t: () => w.t, now: () => this.now, later: w.later, drop: w.drop }, say: (x) => this.said(x), hush: (on) => void (this.p!.hushed = on) });
      this.p.on = (st) => {
        if (st !== YtState.Cued) this.k!.heard(st);
        this.k!.look();
      };
      this.p.videoId = on.id;
      // (as show.ts makes it)
      const at = on.status === 'playing' && this.now >= on.at && !on.gathers ? spot(on, this.now) + (on.src === 'ug' ? INTO : 2) : on.pos;
      this.p.cue(on.id, at);
      this.k.made(on, at);
    }
    this.k.want(on, true, this.way);
  }
  private said(x: ShowSaid) {
    if ('ready' in x) this.room.do(this, { op: 'me', ready: x.key, need: x.need, ...(x.at ? { at: x.at } : {}) });
  }
  /** as engine/core/src/app/show.rs does it */
  press(op: 'play' | 'pause' | 'seek', pos?: number) {
    const s = this.st!;
    const others = s.viewers.filter((v) => v !== this.id).map((v) => s.peers[v]?.need ?? 450);
    const at = Math.round(this.now + (op === 'play' && others.length ? Math.min(1100, this.way + Math.max(...others)) : 0));
    const p = pos ?? (s.status === 'playing' ? s.pos + Math.max(0, this.now - s.at) / 1000 : s.pos);
    const body = { op, at, pos: p, rev: s.rev, key: s.video.key } as WatchBody;
    this.deed = { st: { ...s, status: op === 'play' ? 'playing' : op === 'pause' ? 'paused' : s.status, pos: p, at, gathers: false }, until: this.room.w.t + this.rtt * 2 };
    this.tell(this.deed.st);
    this.room.do(this, body);
    return this.room.w.t;
  }
}
const apart = (v: Person[]) => (Math.max(...v.map((p) => p.p!.real())) - Math.min(...v.map((p) => p.p!.real()))) * 1000;
/** how long until that is so, ms */
function until(w: World, f: () => boolean, most = 12_000): number {
  const t = w.t;
  while (!f()) {
    if (w.t - t > most) throw new Error('never');
    w.run(5);
  }
  return w.t - t;
}
function three(kind: Kind) {
  const w = new World();
  const room = new Room(w);
  const [a, b, c] = [new Person(room, 'a', 50, 2, kind), new Person(room, 'b', 150, -5, kind), new Person(room, 'c', 400, 8, kind)];
  room.do(a, { op: 'start', url: 'x' }, { ...FOUND, src: kind.src });
  return { w, room, a, b, c, all: [a, b, c] };
}

beforeEach(() => forget());

describe('three at the same thing', () => {
  it.each([
    ['UG COLDTER', UG, 60, 30],
    ['UG COLDTER in Safari', UG_SAFARI, 130, 80],
    ['YouTube', YT, 300, 130],
    ['SoundCloud', SC, 130, 110],
    ['Spotify', SP, 0, 260],
  ])('%s: they begin together, stop at once, and go on together', (_n, kind, begins, runs) => {
    forget(kind === UG_SAFARI);
    const { w, room, a, b, c, all } = three(kind);
    // alone it plays as soon as the player has it: nobody is waited for
    const first = until(w, () => !!a.p?.goes && a.p.real() > 0.02);
    expect(first).toBeLessThan(kind.loads + kind.cold * 2 + 500);
    room.do(b, { op: 'lock' });
    room.do(c, { op: 'lock' });
    w.run(6000);
    // (Spotify's is put right by standing still for a moment, and that may be this one)
    const together = () => all.every((p) => p.p!.goes) && apart(all) < runs;
    until(w, together, kind.whole ? 6000 : 1000);
    for (const who of [a, b, c, a, b, c]) {
      who.press('pause');
      w.run(20);
      expect(who.p!.goes).toBe(false); // theirs has stopped before anybody else heard of it
      until(w, () => all.every((p) => !p.p!.goes), 500); // and everybody's as soon as the line has told them
      w.run(1200);
      const t = who.press('play');
      until(w, () => all.every((p) => p.p!.goes), 2500);
      expect(w.t - t).toBeLessThan(kind.whole ? 2600 : 1100);
      w.run(50);
      if (kind !== SP) expect(apart(all)).toBeLessThan(begins);
      w.run(3000);
      until(w, together, kind.whole ? 4000 : 500);
    }
    w.run(4000);
    // while nobody does anything, nothing is heard of it being kept in time
    const was = all.map((p) => p.p!.breaks);
    w.run(20_000);
    expect(all.map((p) => p.p!.breaks)).toEqual(was);
    expect(together()).toBe(true);
  });

  it('one that was only set back a little begins as soon as one that was not touched, and nobody waits for it as if it had to be fetched', () => {
    const { w, room, a, b, c, all } = three(SC);
    w.run(1500);
    room.do(b, { op: 'lock' });
    room.do(c, { op: 'lock' });
    w.run(6000);
    for (const who of [a, b, c, a]) {
      who.press('pause');
      w.run(1700);
      const t = who.press('play');
      const began: number[] = [];
      until(w, () => (all.forEach((p, i) => p.p!.goes && (began[i] ??= w.t - t)), all.every((_, i) => began[i] !== undefined)), 2500);
      expect(Math.max(...began) - Math.min(...began)).toBeLessThan(150);
      expect(Math.max(...began)).toBeLessThan(620); // (the slowest line alone takes 225 and more)
      w.run(4000);
    }
  });

  it('something new begins for all of them together, as soon as the last one has it', () => {
    const { w, room, a, b, c, all } = three(UG);
    w.run(1500);
    room.do(b, { op: 'lock' });
    room.do(c, { op: 'lock' });
    w.run(5000);
    room.do(a, { op: 'video', url: 'x', mode: 'now' }, { ...FOUND, id: 'other', src: 'ug' });
    until(w, () => all.every((p) => p.p!.videoId === 'other'));
    const t = until(w, () => all.every((p) => p.p!.goes && p.p!.real() > 0.03));
    expect(t).toBeLessThan(1500); // (it was four seconds, whoever had it)
    expect(apart(all)).toBeLessThan(90);
  });

  it('two who press at once end in one state, and nobody hears it turn twice', () => {
    const { w, room, a, b, c, all } = three(UG);
    w.run(1500);
    room.do(b, { op: 'lock' });
    room.do(c, { op: 'lock' });
    w.run(5000);
    a.press('pause');
    w.run(60);
    c.press('pause');
    w.run(2000);
    expect(all.every((p) => !p.p!.goes)).toBe(true);
    expect(apart(all)).toBeLessThan(120);
    b.press('play');
    w.run(40);
    c.press('play');
    w.run(3000);
    expect(all.every((p) => p.p!.goes)).toBe(true);
    expect(apart(all)).toBeLessThan(90);
  });
});
