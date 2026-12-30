// One player, kept at the moment everybody else is at. No screen and no page in here: what a player is told, when, and what is learned from how it took it (show.ts makes the players and lays them; worker/test tries this
// with players that are made up, by a clock that is).
//
// Round 53, what makes it one moment for everybody:
//   · A player is not told to go at the moment it should be heard, but as much earlier as it takes to begin. That is learned: from where it is a little later one sees when it really began.
//   · It is told by a timer set for that moment, and not at the next look, four times a second.
//   · It has it ready before that: run once without a sound where that can be done, and set back. Then it says so, and what is new begins when everybody's has (shared/watch.ts `gathers`).
//   · Whoever is late does not run after the others: the player is set to where they will be in a moment, and goes when they get there.
//   · While it runs, a few hundredths of a second are played away, a touch faster or slower, where that costs nothing. In Safari's engine it does: every change of speed is a quarter to half a second of silence, and so
//     is every jump (measured: scripts/sync.mjs), and what was meant to bring them together kept them apart. There one that is ahead stands still for as long as it is ahead, one that is behind jumps once, and
//     both only for what could be heard.
import type { Media } from '../../../web/src/features/watch/media';
import { YtState } from '../../../web/src/features/watch/yt';
import type { Show, ShowSaid } from './wire';

export type On = NonNullable<Show['on']>;
type Src = 'yt' | 'sc' | 'sp' | 'ug';
export interface Time {
  /** ms of a clock that only runs */
  t(): number;
  /** ms, as the server has it */
  now(): number;
  later(f: () => void, ms: number): unknown;
  drop(h: unknown): void;
}
export interface Ways {
  time: Time;
  say(s: ShowSaid): void;
  /** nothing of it may be heard now, whatever is said elsewhere */
  hush(on: boolean): void;
  /** nobody sees the page: a browser lets a timer there go off once a second, or once a minute */
  dim?(): boolean;
}

/** What a player of that kind usually needs, in seconds: to begin where it stands (`warm`), at a place it was just set to or for the first time (`cold`), and what a jump and another speed cost while it goes. Measured in
 *  Safari's engine (scripts/sync.mjs); how it is on this machine is learned, and kept. */
type Needs = { warm: number; cold: number; jump: number; turn: number };
let safari = typeof navigator !== 'undefined' && /AppleWebKit/.test(navigator.userAgent ?? '') && !/Chrom/.test(navigator.userAgent ?? '');
const usual = (safari: boolean): Record<Src, Needs> => ({
  ug: safari ? { warm: 0.065, cold: 0.38, jump: 0.45, turn: 0.35 } : { warm: 0.04, cold: 0.1, jump: 0.08, turn: 0 },
  yt: { warm: 0.12, cold: 0.5, jump: 0.55, turn: safari ? 0.35 : 0 },
  sc: { warm: 0.09, cold: 0.25, jump: 0.05, turn: 9 },
  sp: { warm: 0.07, cold: 0.4, jump: 0.5, turn: 9 },
});
/** a change of speed that costs less than this can be made for a trifle */
const FREE = 0.06;
/** `ahead`: how far in front of the others a late one waits for them. `late`: so late it simply goes, and is put right as it goes. `far`: so far off it jumps; `early`: the same in the first moments, when nobody minds.
 *  `rest`: how long after a word to it what it says is not believed. `twice`: how often it has to say where it is for that to be true */
// `hold`: standing, it is set to where the others stand when it is further off than this. (One that ran on for a moment after the word to stop only goes so much later. Spotify's begins far sooner where it stands than anywhere
// it was set to.) `runs`: once set there it is run in without a sound, so that it begins as quickly as one that was only stopped. `near`: set no further than so many seconds from where it stood it has that already, and
// begins as quickly as if it had never been moved (SoundCloud's: 0.02 to 0.2 s, where a place it does not have takes 0.5 to 0.7)
const HOW: Record<Src, { hold: number; ahead: number; late: number; far: number; early: number; rest: number; twice: number; runs: boolean; near: number }> = {
  ug: { hold: 0.07, ahead: 0.3, late: 0.06, far: 0.11, early: 0.08, rest: 280, twice: 0, runs: true, near: 0 },
  yt: { hold: 0.35, ahead: 0.9, late: 0.25, far: 0.25, early: 0.12, rest: 500, twice: 2, runs: true, near: 0 },
  // (never SoundCloud's: stopped in its first tenth of a second it goes on by itself a second later, and takes no word to stop after that)
  sc: { hold: 0.12, ahead: 0.35, late: 0.08, far: 0.1, early: 0.05, rest: 300, twice: 3, runs: false, near: 3 },
  sp: { hold: 1.2, ahead: 0.6, late: 0.05, far: 0.5, early: 0.12, rest: 1000, twice: 2, runs: false, near: 0 },
};
/** Safari's engine says of a player that was just set somewhere that it goes, and counts on, while for three tenths of a second nothing is heard yet; then its count stands still until that is made up for. So for so long
 *  (ms) nothing it says is believed; and run in just so far (seconds, by its own count: a little less the first time) it is ready to be heard, and has not moved from its place. A little more or less, and it is not. */
const LIES = 750;
const RUN = { first: 0.1, then: 0.275 };
/** how far ahead of the others a song is set for whoever comes into the middle of it, seconds: until then it has come over the line, and was made ready */
export const INTO = safari ? 1.7 : 1;
/** …and however soon it is told to go on, it stands still for a fifth of a second: only one that stood for longer than this (ms) says what it takes to begin, and one that is ahead by less than `TRIFLE` (seconds) would be further
 *  off afterwards */
const STOOD = 150;
const TRIFLE = 0.12;
/** Stopped in its first moments and told to go again, now and then it says that it goes, and stands there for good. After so long (ms) without a step it is told once more */
const STUCK = 1100;
/** (should another one of them do it otherwise, it is seen by where it stands afterwards: so often it is tried) */
let runsIn = 3;
const KEPT_AS = 'warren:begins:2';
const learned: Record<Src, Needs> = usual(safari);
try {
  const was = JSON.parse(localStorage.getItem(KEPT_AS) ?? '{}') as Partial<Record<Src, Partial<Needs>>>;
  for (const k of Object.keys(learned) as Src[]) for (const n of ['warm', 'cold', 'jump', 'turn'] as const) if (typeof was[k]?.[n] === 'number') learned[k][n] = Math.max(0, Math.min(2.5, was[k]![n]!));
} catch {
  /* nothing is kept here: it is learned anew */
}
/** the last few times, each: what it took half of them. (One time is held up by whatever else the machine does; whoever runs after the last one is off by twice that the next time) */
let times: Partial<Record<string, number[]>> = {};
/** For a trial: as if nobody had ever played anything here */
export const forget = (asSafari = false): void => void ((safari = asSafari), (runsIn = 3), (times = {}), Object.assign(learned, usual(asSafari)));

const median = (xs: number[]): number => {
  const a = [...xs].sort((x, y) => x - y);
  return a.length % 2 ? a[(a.length - 1) >> 1]! : (a[a.length / 2 - 1]! + a[a.length / 2]!) / 2;
};
/** where it should be at that moment of the server's clock */
export const spot = (s: On, now: number): number => {
  const p = s.pos + (s.status === 'playing' && now > s.at ? (now - s.at) / 1000 : 0);
  return s.duration ? Math.min(p, s.duration) : p;
};
const goes = (p: Media) => p.state === YtState.Playing || p.state === YtState.Buffering;
const fresh = (p: Media) => p.state === YtState.Cued || p.state === YtState.Unstarted;

/** where it stood before, or at a place it was only just set to */
type Begins = 'warm' | 'cold';

export class Keeper {
  private s: On | null = null;
  private key = '';
  private seen = true;
  // ---- what it was told
  /** when we last told the player something, and what it should answer: that is not somebody pressing it */
  asked = -1e9;
  private expect: { st: number; until: number } | null = null;
  /** told to go: when, from where, and whether it had only just been set there */
  private went: { at: number; from: number; how: Begins; tells: boolean } | null = null;
  private stood = -1e9;
  /** told to jump as it goes */
  private leapt: { at: number; to: number } | null = null;
  /** told to go faster or slower: when, and where it was; until it is seen what that cost */
  private turned: { at: number; from: number } | null = null;
  /** set to another place while it stands */
  private still: { at: number; to: number } | null = null;
  private cold = true;
  private cued = 0;
  private rate = 1;
  private tries = 0;
  /** the moment it will be told to go */
  private plan: unknown;
  private planned = '';
  // ---- made ready
  private primed: 'no' | 'goes' | 'stops' | 'yes' = 'no';
  private primedAt = 0;
  /** it came into the middle of it, and nobody has heard it yet */
  private late = false;
  /** the place it was run in for, and up to where */
  private ran = { for: NaN, to: 0 };
  private told = '';
  private toldNeed = 0;
  // ---- how it goes
  /** from then on what it says of itself is believed */
  private sure = 0;
  private began = 0;
  private reads: number[] = [];
  /** how long it took to begin, by each of the first looks at it */
  private offs: number[] = [];
  private leaps = 0;
  /** how often it was set ahead of the others and was not ready when they came */
  private aims = 0;
  private loads = 0;
  private savedAt = -1e9;
  private broken = false;
  private brokeAt = 0;
  private ended = '';
  private dur = '';
  private is = '';
  /** how long a word of the server's takes to get here, ms */
  private way = 80;
  /** how often it was at its end as soon as it began */
  private atOnce = 0;

  constructor(
    readonly p: Media,
    private readonly src: Src,
    private readonly o: Ways,
  ) {}

  /** the first entry this player was made for, and where it was made to stand */
  made(s: On, at: number): void {
    this.fresh();
    [this.key, this.cued] = [s.key, at];
  }
  want(s: On, seen: boolean, way = 80): void {
    this.way = way;
    // (alone, it has begun already when the engine still has it waiting: what was said of that is on its way there)
    if (this.s && s.gathers && !this.s.gathers && s.key === this.s.key && s.alone && this.s.status === 'playing' && s.status === 'playing') s = { ...s, at: this.s.at, gathers: false };
    // (something was pressed: from there it is put right anew)
    if (this.s && (this.s.at !== s.at || this.s.status !== s.status)) this.leaps = 0;
    this.s = s;
    this.seen = seen;
    this.look();
  }
  bye(): void {
    this.unplan();
  }
  /** the player is another one than a moment ago, or has another thing in it */
  private fresh(): void {
    this.unplan();
    [this.expect, this.went, this.leapt, this.still, this.turned, this.ran] = [null, null, null, null, null, { for: NaN, to: 0 }];
    this.late = false;
    [this.reads, this.leaps, this.loads, this.tries, this.rate, this.cold] = [[], 0, 0, 0, 1, true];
    [this.broken, this.brokeAt, this.primed, this.atOnce, this.aims] = [false, 0, 'no', 0, 0];
    this.o.hush(false);
  }
  private get usual(): Needs {
    return learned[this.src];
  }
  private learn(k: keyof Needs, v: number, most: number): void {
    if (!(v > -0.05 && v < most)) return;
    const u = this.usual;
    const last = (times[this.src + k] ??= [u[k]]);
    if (last.push(Math.max(0, v)) > 5) last.shift();
    u[k] = median(last);
    try {
      localStorage.setItem(KEPT_AS, JSON.stringify(learned));
    } catch {
      /* it is learned anew the next time */
    }
  }
  /** Will it have to get that place first? */
  private far(to: number): boolean {
    return Math.abs(this.p.now() - to) >= HOW[this.src].near;
  }
  private get begins(): Begins {
    return this.cold ? 'cold' : 'warm';
  }
  /** what it takes to begin as it stands now, seconds */
  private get takes(): number {
    return this.usual[this.begins];
  }
  /** how long this one needs from the server's word to being heard, ms */
  private need(): number {
    // (and a frame or two of the engine's between them)
    return Math.round(this.way + this.takes * 1000 + 30);
  }

  // ---------- what it is told

  private ask(st: number): void {
    this.asked = this.o.time.t();
    this.expect = { st, until: this.asked + 2500 };
  }
  // (what it says to a word may come before the word is out: all is written down first)
  private stop(): void {
    this.ask(YtState.Paused);
    [this.went, this.leapt, this.turned, this.stood] = [null, null, null, this.asked];
    this.p.pause();
  }
  private speed(r: number): void {
    if (r === this.rate) return;
    this.turned = this.rate === 1 && goes(this.p) ? { at: this.o.time.t(), from: this.p.now() } : null;
    this.rate = r;
    this.p.rate(r);
  }
  private unplan(): void {
    if (this.plan !== undefined) this.o.time.drop(this.plan);
    this.plan = undefined;
    this.planned = '';
  }
  private begin(from: number): void {
    this.unplan();
    const t = this.o.time.t();
    this.ask(YtState.Playing);
    [this.went, this.leapt, this.still, this.reads, this.offs] = [{ at: t, from, how: this.begins, tells: t - this.stood > STOOD }, null, null, [], []];
    this.sure = t + HOW[this.src].rest + (this.cold && safari ? LIES : 0);
    this.p.play();
    if (++this.tries >= 5) this.tell('blocked');
  }
  private leap(want: number): void {
    const t = this.o.time.t();
    const to = want + this.usual.jump;
    if (this.rate !== 1) this.speed(1);
    this.p.seek(to);
    this.asked = t;
    [this.leapt, this.went, this.turned, this.reads, this.sure] = [{ at: t, to }, null, null, [], t + HOW[this.src].rest + this.usual.jump * 1000 + (safari ? LIES / 2 : 0)];
    this.leaps++;
  }

  // ---------- what is said of it

  tell(is: 'loads' | 'plays' | 'waits' | 'short' | 'blocked' | 'broken' | 'dumb'): void {
    if (this.is === this.key + is) return;
    this.is = this.key + is;
    this.o.say({ t: 'show', key: this.key, is });
  }
  /** It has it, and could begin at once */
  private ready(s: On): void {
    const [need, begins] = [this.need(), Math.round(this.takes * 1000)];
    if (this.told === s.key && Math.abs(need - this.toldNeed) < 50) return;
    const first = this.told !== s.key;
    [this.told, this.toldNeed] = [s.key, need];
    // (alone there is nobody to wait for, nor an answer)
    if (first && s.gathers && s.alone && this.seen) {
      // (from where it stands: that is a little further on when it was tried first)
      const from = fresh(this.p) ? 0 : Math.max(0, this.p.now() - s.pos);
      const at = Math.round(this.o.time.now() + (this.takes - from) * 1000);
      this.s = { ...s, at, gathers: false };
      this.o.say({ t: 'show', key: s.key, ready: true, need, begins, at });
      return this.look();
    }
    this.o.say({ t: 'show', key: s.key, ready: true, need, begins });
  }
  /** it is over here: said once, and not by everybody in the same moment */
  private end(s: On): void {
    // (the same one can be played once more, and then its end counts anew)
    const [key, one] = [s.key, `${s.key}:${s.at}`];
    if (s.status !== 'playing' || this.ended === one) return;
    this.ended = one;
    this.o.time.later(() => this.s?.key === key && this.o.say({ t: 'show', key, do: 'ended' }), Math.random() * 500);
  }

  // ---------- at the same moment as everybody

  /** Is it as it should be? Asked whenever something happens, and now and then */
  look(): void {
    const { p, s } = this;
    if (!s || !p.ready) return;
    const t = this.o.time.t();
    const now = this.o.time.now();
    if (this.key !== s.key) {
      // (the next one from the same app goes into the same player)
      this.fresh();
      this.key = s.key;
      this.cued = s.status === 'playing' && now >= s.at ? spot(s, now) + (this.src === 'ug' ? INTO : this.usual.cold) : s.pos;
      p.cue(s.id, this.cued);
      this.asked = t;
      return;
    }
    // (it does move after all: only the way to it was slow)
    if (this.broken && this.brokeAt && (p.provedAt ?? 0) > this.brokeAt) this.broken = false;
    if (this.broken) return s.gathers ? this.ready(s) : undefined; // (nobody waits for one that will not play)
    // (something else than what is on: one of YouTube's own suggestions was pressed. Back to what everybody watches)
    if (this.src === 'yt' && p.videoId && p.videoId !== s.id && t - this.asked > 1500) {
      this.key = '';
      return;
    }
    // (where the player never says that it is over, the clock does)
    if (s.status === 'playing' && s.duration && now > s.at + (s.duration - s.pos) * 1000 + 2500) return this.end(s);
    // (Spotify plays half a minute in an app it is not signed in to, and nobody is signed in to it here: after that the next one comes for everybody)
    if (this.src === 'sp' && p.duration > 0 && p.duration <= 30.5 && s.status === 'playing' && spot(s, now) >= p.duration - 0.4) {
      this.tell('short');
      if (goes(p)) this.stop();
      return this.end(s);
    }
    // (at its end in the moment it began, twice: it cannot be heard here, and there is no use in setting it back for as long as it lasts)
    if (this.src === 'sp' && this.went && t - this.went.at < 1500 && p.duration > 1 && p.now() >= p.duration - 0.3 && this.went.from < p.duration - 3) {
      [this.went, this.atOnce] = [null, this.atOnce + 1];
      if (this.atOnce > 1) {
        [this.broken, this.brokeAt] = [true, 0];
        return this.tell('dumb');
      }
    }
    const waits = !!s.gathers && now < s.at;
    if (s.status === 'playing' && this.seen && !waits) this.go(p, s, now, t);
    else this.stand(p, s, t, waits);
    const long = p.duration;
    if (long > 0 && p.videoId === s.id) {
      if (this.src === 'sp' && long <= 30.5) this.tell('short');
      else if ((s.duration === null || long > s.duration + 1) && this.dur !== `${s.key}:${Math.round(long)}`) {
        this.dur = `${s.key}:${Math.round(long)}`;
        this.o.say({ t: 'show', key: s.key, do: 'duration', d: long });
      }
    }
  }

  /** Still, and at its place: then it begins the moment it is told to */
  private stand(p: Media, s: On, t: number, waits: boolean): void {
    this.unplan();
    this.reads = [];
    if (s.status === 'ended') {
      if (goes(p)) this.stop();
      return this.tell('waits');
    }
    this.speed(1);
    if (this.primed === 'goes' || this.primed === 'stops') {
      if (!this.priming(p, t)) return;
    } else if (goes(p)) {
      // (one that is on its way to another place has not begun there)
      this.cold = p.state !== YtState.Playing || (!!this.leapt && this.far(this.leapt.to));
      this.stop();
    }
    // (out of sight a video stands where it was: when it is seen again it goes to where the others are)
    const pos = s.status === 'playing' && !this.seen ? p.now() : s.pos;
    let there = true;
    if (fresh(p)) {
      if (Math.abs(this.cued - pos) > 0.5 && t - this.asked > 300) {
        p.cue(s.id, pos);
        this.cued = pos;
        this.asked = t;
      } else if (waits && s.alone && this.seen) {
        // (nobody is there who would have to wait until it is ready: it simply begins)
        return this.ready(s);
      } else if (this.primed === 'no' && t - this.asked > 60 && this.runs(p, t, pos)) return this.tell(waits ? 'loads' : 'waits');
      there = Math.abs(this.cued - pos) <= 1;
    } else if (Math.abs(p.now() - pos) > (this.src === 'ug' && this.ran.for === pos ? 0.15 : HOW[this.src].hold)) {
      there = false;
      if (t - (this.still?.at ?? -1e9) > 500) {
        if (this.src === 'ug' && this.ran.for === pos) runsIn--;
        const cold = this.far(pos);
        // (YouTube goes a fifth of a second further before it can be stopped again)
        p.seek(this.src === 'yt' ? Math.max(0, pos - 0.2) : pos);
        this.still = { at: t, to: pos };
        this.asked = t;
        [this.cold, this.primed] = [cold, 'no'];
      }
    } else if (this.still && !this.settled(p, t)) there = false;
    else if (this.still && this.cold && this.primed === 'no' && this.runs(p, t, pos)) return this.tell('waits');
    this.tell('waits');
    if (there && (p.there?.() ?? true)) this.primed = 'yes';
    // (a phone reads nothing of a song before somebody has pressed something: nobody waits for that)
    if (this.primed === 'yes' || (!this.p.playingSince && t - this.asked > 2500)) this.ready(s);
  }
  /** Once through what it takes to begin, without a sound: then it stands there, a video with its picture, and goes the moment it is told */
  private runs(p: Media, t: number, pos: number): boolean {
    // (elsewhere a song that is ours to read begins at once, wherever it was set to)
    if (!HOW[this.src].runs || (this.src === 'ug' && !(safari && runsIn > 0)) || !this.seen || this.o.dim?.() || (p.there && !p.there())) return false;
    [this.primed, this.primedAt, this.ran] = ['goes', t, { for: pos, to: safari ? p.now() + (fresh(p) && pos < 0.5 ? RUN.first : RUN.then) : 0 }];
    this.o.hush(true);
    this.ask(YtState.Playing);
    p.play();
    return true;
  }
  /** True when that is over */
  private priming(p: Media, t: number): boolean {
    if (this.primed === 'goes' && p.state === YtState.Playing) {
      const left = (this.ran.to - p.now()) * 1000;
      if (left > 2) {
        if (this.plan === undefined) this.plan = this.o.time.later(() => ((this.plan = undefined), this.look()), left);
        return false;
      }
      this.primed = 'stops';
      this.stop();
    } else if (this.primed === 'stops' && !goes(p) && t - this.asked > (safari ? 150 : 0)) this.primed = 'yes'; // (…and only a moment after the stop does it say again where it is)
    // (it does not want to, before somebody has pressed something: then it is as ready as it will be)
    else if (t - this.primedAt > (p.there && p.state !== YtState.Buffering ? 900 : 3500)) {
      if (goes(p)) this.stop();
      this.primed = 'yes';
      this.o.hush(false);
      this.still = null;
      return true;
    }
    if (this.primed !== 'yes') return false;
    if (p.now() - this.ran.for < 0.15) runsIn = 3;
    this.o.hush(false);
    [this.cold, this.still, this.late] = [false, null, false];
    return true;
  }
  /** Has it come to rest where it was set to? */
  private settled(p: Media, t: number): boolean {
    if (!this.still) return true;
    const by = t - this.still.at;
    return by > 1500 || (p.there ? by > 30 && p.there() : by > 200 && !goes(p));
  }

  /** The others are on their way, or will be in a moment */
  private go(p: Media, s: On, now: number, t: number): void {
    // (it goes already, and the moment they agreed on is still to come: then it is where it will be there in time for that)
    const before = goes(p) && !this.went && now < s.at ? s.pos - (s.at - now) / 1000 : 0;
    if (before < -0.15) return this.stand(p, s, t, false); // (a hair too early is no reason to stop it)
    const want = before || spot(s, now);
    const how = HOW[this.src];
    const end = !!s.duration && want >= s.duration - 0.3;
    if (this.primed === 'goes' || this.primed === 'stops') {
      // It is just being made ready when it is wanted. If there is time for it until the others get there, it is made ready to the end; if not, that was how it began, and where it is by then is put right as it goes
      const left = s.at + (this.ran.for - s.pos) * 1000 - now;
      if (left > (this.primed === 'goes' ? LIES : STOOD) - (t - this.primedAt)) {
        if (!this.priming(p, t)) return;
      } else if (this.late) {
        // (nobody has heard anything of it yet: it stands still again, and is set further on)
        [this.primed, this.late] = ['yes', false];
        if (goes(p)) this.stop();
        this.o.hush(false);
        this.cold = true;
        return;
      } else {
        this.o.hush(false);
        if (goes(p) && this.primed === 'goes') [this.went, this.sure] = [{ at: this.primedAt, from: this.ran.for, how: 'cold', tells: false }, this.primedAt + how.rest + (safari ? LIES : 0)];
        else if (t - this.asked < (goes(p) ? 600 : safari ? STOOD : 0)) return;
        else if (goes(p)) [this.went, this.sure] = [null, t + how.rest / 2];
        this.primed = 'yes';
      }
    }
    if (p.state === YtState.Buffering) {
      this.loads ||= t;
      this.reads = [];
      if (t - this.loads > 1500) this.tell('loads');
      // it hangs: once more, from where everybody is by now
      if (t - this.loads > 6000 && t - this.savedAt > 8000) {
        this.savedAt = this.asked = t;
        p.seek(want + this.usual.cold);
        p.play();
      }
      return;
    }
    if (p.state === YtState.Playing) {
      if (this.loads) [this.loads, this.sure, this.went] = [0, Math.max(this.sure, t + how.rest / 2), null];
      [this.tries, this.aims] = [0, 0];
      this.unplan();
      // it says that it plays, and never gets any further: a song its owner keeps from other apps
      if (p.provedAt !== undefined && t - Math.max(p.provedAt, p.playingSince) > 5000) {
        [this.broken, this.brokeAt] = [true, t];
        return this.tell('broken');
      }
      if (!this.is.endsWith('short')) this.tell('plays');
      return this.steer(p, s, now, t, want, end);
    }
    if (p.state === YtState.Ended || end) return;
    // (told to go, and not there yet)
    if (this.expect?.st === YtState.Playing && t < this.expect.until) return;
    // (A song of ours that comes in late: it has not got that place yet, and told to go now it would begin whenever it does. As soon as it has it, it is made ready there, and waits for the others)
    if (this.src === 'ug' && fresh(p) && now >= s.at) {
      if (!p.there?.() && t - this.asked < 2500) return;
      if (this.primed === 'no' && s.at + (this.cued - s.pos) * 1000 - now > LIES && this.runs(p, t, this.cued)) return void (this.late = true);
    }
    // It stands. The moment to tell it: when the others get to where it stands, less what it takes to begin
    const from = fresh(p) ? this.cued : p.now();
    const at = s.at + (from - s.pos) * 1000 - this.takes * 1000;
    const late = (now - at) / 1000;
    // (alone there is nobody to be late for)
    if (s.alone && late > -0.003 && late < 1.5) return this.begin(from);
    if (late > how.late || late < -5) {
      if (this.still && t - this.still.at < 250) return;
      // they are past that already. One that has not gone at all yet goes at once (YouTube's and SoundCloud's take a place along; Spotify's does not), and is put right as it goes
      if (fresh(p) && this.src !== 'ug') {
        if (p.wholeSeconds) return this.begin(from);
        const to = want + this.usual.cold;
        p.seek(to);
        this.cold = true;
        return this.begin(to);
      }
      if (this.o.dim?.() && !p.wholeSeconds) {
        p.seek(want + this.usual.cold);
        this.cold = true;
        return this.begin(want + this.usual.cold);
      }
      // any other: to where they will be in a moment, and there it waits for them. (On a slow line it does not have that yet when they get there: then further ahead)
      const near = want + this.usual.cold + how.ahead * Math.min(12, 1.7 ** this.aims++);
      const to = p.wholeSeconds ? Math.ceil(near) : near;
      const cold = this.far(to);
      p.seek(to);
      this.still = { at: t, to };
      [this.asked, this.cued, this.cold] = [t, to, cold];
      return;
    }
    if (late > -0.003) {
      // (it has not got that yet: with the next look it is late, and is set further on)
      if (this.still && p.there && !p.there()) return;
      return this.begin(from);
    }
    // (where no timer goes off in time it does not wait, but comes in a little before the others do, at the place that will be theirs in that moment)
    if (this.o.dim?.() && !p.wholeSeconds) {
      const to = s.pos - (s.at - now) / 1000 + this.usual.cold;
      if (to > 0 && !fresh(p)) (p.seek(to), (this.cold = true));
      return this.begin(to > 0 && !fresh(p) ? to : from);
    }
    const one = `${s.key}:${s.at}:${from.toFixed(3)}`;
    if (this.planned === one) return;
    this.unplan();
    this.planned = one;
    this.plan = this.o.time.later(() => {
      [this.plan, this.planned] = [undefined, ''];
      this.look();
    }, Math.max(0, -late * 1000));
  }

  /** It goes: how far off is it, and is that worth a word? */
  private steer(p: Media, s: On, now: number, t: number, want: number, end: boolean): void {
    const how = HOW[this.src];
    const u = this.usual;
    const at = p.now();
    if (end) return this.speed(1);
    if (t < this.sure || (p.heards !== undefined && p.heards < how.twice)) return;
    // where it is now says when it really began, and how long that took it: the next time it is told so much earlier
    const since = this.went ? at - this.went.from : this.leapt ? at - this.leapt.to : this.turned ? at - this.turned.from : 1;
    if (since < 0.15 && since > -1) {
      // (it does not move yet)
      if (this.src === 'ug' && since < 0.02 && t - (this.went ?? this.leapt ?? this.turned)!.at > STUCK) (this.stop(), (this.cold = true));
      return;
    }
    if (this.went) {
      // (three looks at it: the first may still be a little off)
      const off = (t - this.went.at) / 1000 - (at - this.went.from);
      if (this.offs.push(off) < 3) return void this.reads.push(want - at);
      if (this.went.tells) this.learn(this.went.how, median(this.offs), 2.5);
      [this.went, this.began, this.cold, this.offs] = [null, t, false, []];
    } else if (this.leapt) {
      this.learn('jump', (t - this.leapt.at) / 1000 - (at - this.leapt.to), 2);
      this.leapt = null;
    } else if (this.turned && t - this.turned.at > 500) {
      this.learn('turn', (t - this.turned.at) / 1000 - (at - this.turned.from) / this.rate, 2);
      this.turned = null;
    }
    if (this.reads.push(want - at) > 5) this.reads.shift();
    if (this.reads.length < 3) return;
    const d = median(this.reads);
    const early = t - this.began < 2500 && this.leaps < 2;
    const leans = p.canRate && u.turn < FREE;
    if (Math.abs(d) > (leans ? 0.35 : Math.max(early ? how.early : how.far, d < 0 && this.src === 'ug' ? TRIFLE : 0)) && this.leaps < 40) {
      // One that is ahead stands still for so long, and goes again when the others get to where it stands. (Spotify's also when it is behind: from there it is set to a whole second. SoundCloud's jumps in no time)
      if (p.wholeSeconds || (d < 0 && d > -3 && u.jump > 0.15 && !this.o.dim?.())) {
        [this.cold, this.leaps] = [false, this.leaps + 1];
        return this.stop();
      }
      return this.leap(want);
    }
    if (!leans) return this.speed(1);
    if (this.src === 'yt') {
      // (YouTube takes no other speeds than in steps of a twentieth, and every change of speed costs it a moment: so not for a trifle, never from faster to slower at once, and looked at anew afterwards)
      const r = this.rate !== 1 ? (Math.abs(d) < 0.03 || Math.sign(d) !== Math.sign(this.rate - 1) ? 1 : this.rate) : Math.abs(d) > 0.1 ? 1 + Math.sign(d) * p.nudge : 1;
      if (r !== this.rate) (this.speed(r), (this.reads = []), (this.sure = t + 600));
      return;
    }
    const r = Math.abs(d) < 0.006 ? 1 : 1 + Math.round(Math.max(-p.nudge, Math.min(p.nudge, d / 1.5)) * 200) / 200;
    if (r !== this.rate) (this.speed(r), (this.reads = this.reads.slice(-1)));
  }

  // ---------- what the player says

  /** True: that was us, or it is nothing anybody did */
  heard(st: number): boolean {
    const t = this.o.time.t();
    const ours = !!this.expect && this.expect.st === st && t < this.expect.until;
    if (ours || (this.expect && t >= this.expect.until)) this.expect = null;
    if (st === YtState.Ended && this.s) this.end(this.s);
    return ours;
  }
  wrong(): void {
    this.broken = true;
    this.tell('broken');
  }
  how(): string {
    const { s, p } = this;
    if (!s) return 'nothing on';
    const u = this.usual;
    return `at ${p.now().toFixed(2)}, ${(spot(s, this.o.time.now()) - p.now()).toFixed(3)} behind, state ${p.state}, speed ${this.rate}, begins in ${u.warm.toFixed(3)} or ${u.cold.toFixed(3)}, a jump costs ${u.jump.toFixed(3)}, a word takes ${this.way} ms, ${this.primed}`;
  }
}
