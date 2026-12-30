// Round 21 — listen together: one shape for every player the host drives. YouTube (yt.ts) set the shape; the three
// song players below speak it too, so WatchHost's loop keeps any of them on the shared clock the same way:
//   SoundCloud — its widget (w.soundcloud.com/player), driven by postMessage the way its api.js does it
//                ({ method, value } as JSON); no SoundCloud script in Warren's page (CSP: frame-src only).
//   Spotify    — its embed (open.spotify.com/embed/track/…), driven by postMessage the way its iFrame API does it
//                ({ command } out, { type, payload } in). It has no volume of its own to set, seeks in whole
//                seconds, and plays a 30-second preview to whoever isn't signed in to Spotify in that browser.
//   UG COLDTER — Warren's sister app: its stream is an ordinary audio file (ranges, public), so it is a plain
//                <audio> element — exact time, real playback rate, our own look around it.
// SoundCloud's and Spotify's players stay visible and as they come (their terms: no hiding, no altering); our
// controls sit beside them, never on them.
import { ugStream } from '$shared/watch';
import { YtState } from './yt';

export type MediaEvent = 'ready' | 'state' | 'error' | 'info';
export type OnMedia = (what: MediaEvent, code?: number) => void;

export interface Media {
  ready: boolean;
  /** YtState values (-1 unstarted, 0 ended, 1 playing, 2 paused, 3 buffering, 5 cued) */
  state: number;
  /** seconds, 0 until known */
  duration: number;
  /** what is loaded */
  videoId: string;
  muted: boolean;
  playingSince: number;
  speed: number;
  /** can play a touch faster / slower to catch up instead of jumping */
  readonly canRate: boolean;
  /** when the player last said where it is, as proof that it really plays (performance.now(); only SoundCloud's, which says "play" also for a song it may not play here) */
  readonly provedAt?: number;
  /** round 53: when it last said by itself where it is (performance.now()), and how often it has since it began to play: between two of those `now()` only counts on. Not there: `now()` is read off it each time */
  readonly heardAt?: number;
  readonly heards?: number;
  /** round 53: standing at a new place, could it begin there at once? Not there: it does not say */
  there?(): boolean;
  /** has a volume we can set (Spotify's embed has none) */
  readonly canVolume: boolean;
  /** jump when off by more than this (s); smaller drifts are played away (canRate) or left alone */
  readonly driftS: number;
  /** the most faster / slower it plays to catch up (canRate) — the host leans in proportion to the drift */
  readonly nudge: number;
  /** held still (paused, waiting to start): move it to the shared spot when it is further off than this (s) */
  readonly holdS: number;
  /** seeks land on whole seconds only (Spotify): the host waits at the next whole second and starts on the clock */
  readonly wholeSeconds: boolean;
  now(): number;
  play(): void;
  pause(): void;
  seek(t: number): void;
  /** load and play */
  load(id: string, start: number): void;
  /** load and wait at `start` */
  cue(id: string, start: number): void;
  volume(v: number): void;
  mute(on: boolean): void;
  rate(r: number): void;
  destroy(): void;
}

// ---------- SoundCloud

export const SC_ORIGIN = 'https://w.soundcloud.com';

/** the widget for track number `id`: the classic player (artwork, waveform, the uploader's name — their credit) */
export function scEmbed(id: string, color = 'ff5500'): string {
  const q = new URLSearchParams({
    // its track number (what the server looked up) — or a song page address (the DEV fixtures can't look up)
    url: /^\d+$/.test(id) ? `https://api.soundcloud.com/tracks/${id}` : id,
    auto_play: 'false',
    visual: 'false',
    show_artwork: 'true',
    show_user: 'true',
    show_comments: 'false',
    show_playcount: 'false',
    show_teaser: 'false',
    hide_related: 'true',
    buying: 'false',
    sharing: 'false',
    download: 'false',
    single_active: 'false',
    color: `#${color}`,
  });
  return `${SC_ORIGIN}/player/?${q}`;
}

export class ScPlayer implements Media {
  /** the colour of what was played, six figures */
  color = 'ff5500';
  ready = false;
  state: number = YtState.Unstarted;
  duration = 0;
  videoId: string;
  muted = false;
  playingSince = 0;
  speed = 1;
  readonly canRate = false;
  readonly canVolume = true;
  /** it can't play faster / slower, but its seeks while playing land within ~10 ms (measured) and it reports its
   *  time ~50 times a second — so a small drift is jumped away (two widgets started from a pause ~200 ms apart) */
  readonly driftS = 0.15;
  readonly nudge = 0;
  readonly holdS = 0.25;
  readonly wholeSeconds = false;
  heardAt = 0;
  heards = 0;
  private time = 0;
  private timeAt = 0;
  private vol = 100;
  /** where to be once the sound is going (the widget may ignore a seek before its first play) */
  private want: number | null = null;
  private playWanted = false;
  private poke: ReturnType<typeof setInterval> | null = null;
  /** the widget said pause / finish (and not play since): a progress then is a seek's echo, not playing */
  private stopped = false;

  constructor(
    private frame: HTMLIFrameElement,
    id: string,
    start: number,
    private on: OnMedia,
  ) {
    this.videoId = id;
    this.time = start;
    this.want = start > 0.5 ? start : null;
    addEventListener('message', this.onMessage);
    this.knock();
  }

  destroy() {
    removeEventListener('message', this.onMessage);
    if (this.poke) clearInterval(this.poke);
    this.poke = null;
  }

  now(): number {
    return this.state === YtState.Playing ? this.time + (performance.now() - this.timeAt) / 1000 : this.time;
  }
  play() {
    this.playWanted = true;
    if (this.want !== null) this.cmd('seekTo', Math.round(this.want * 1000));
    this.cmd('play');
  }
  pause() {
    this.playWanted = false;
    this.cmd('pause');
  }
  seek(t: number) {
    this.time = t;
    this.timeAt = performance.now();
    if (this.state === YtState.Unstarted || this.state === YtState.Cued) this.want = t;
    this.cmd('seekTo', Math.round(t * 1000));
  }
  load(id: string, start: number) {
    this.reload(id, start, true);
  }
  cue(id: string, start: number) {
    if (id === this.videoId && this.ready) {
      this.time = start;
      this.want = start;
      this.cmd('seekTo', Math.round(start * 1000));
      return;
    }
    this.reload(id, start, false);
  }
  volume(v: number) {
    this.vol = Math.round(Math.max(0, Math.min(100, v)));
    if (!this.muted) this.cmd('setVolume', this.vol);
  }
  mute(on: boolean) {
    this.muted = on;
    this.cmd('setVolume', on ? 0 : this.vol);
  }
  rate() {
    /* the widget has no playback rate */
  }

  private reload(id: string, start: number, play: boolean) {
    this.videoId = id;
    this.ready = false;
    this.duration = 0;
    this.time = start;
    this.timeAt = performance.now();
    this.want = start > 0.5 ? start : null;
    this.playWanted = play;
    this.stopped = false;
    this.state = YtState.Unstarted;
    this.frame.src = scEmbed(id, this.color);
    this.knock();
  }

  /** the widget says "ready" by itself once loaded; if that happened before we listened, a question gets an answer */
  private knock() {
    if (this.poke) clearInterval(this.poke);
    let n = 0;
    this.poke = setInterval(() => {
      if (this.ready || ++n > 60) {
        if (this.poke) clearInterval(this.poke);
        this.poke = null;
        return;
      }
      this.cmd('getDuration');
    }, 500);
  }

  private cmd(method: string, value: unknown = null) {
    try {
      this.frame.contentWindow?.postMessage(JSON.stringify({ method, value }), SC_ORIGIN);
    } catch {
      /* the frame is going away */
    }
  }

  provedAt = 0;
  private becomeReady() {
    if (this.ready) return;
    this.ready = true;
    for (const ev of ['play', 'pause', 'finish', 'seek', 'playProgress', 'error']) this.cmd('addEventListener', ev);
    this.cmd('getDuration');
    this.cmd('setVolume', this.muted ? 0 : this.vol);
    if (this.state === YtState.Unstarted) this.state = YtState.Cued;
    this.on('ready');
    if (this.playWanted) this.play();
  }

  private onMessage = (e: MessageEvent) => {
    if (e.origin !== SC_ORIGIN || e.source !== this.frame.contentWindow) return;
    let d: { method?: unknown; value?: unknown };
    try {
      d = typeof e.data === 'string' ? JSON.parse(e.data) : e.data;
    } catch {
      return;
    }
    if (!d || typeof d !== 'object') return;
    const v = d.value as Record<string, unknown> | number | null | undefined;
    switch (d.method) {
      case 'ready':
        this.becomeReady();
        break;
      case 'getDuration':
        this.becomeReady();
        if (typeof v === 'number' && v > 0) {
          this.duration = v / 1000;
          this.on('info');
        }
        break;
      case 'playProgress':
      case 'seek': {
        const ms = v && typeof v === 'object' ? v.currentPosition : null;
        if (typeof ms === 'number' && Number.isFinite(ms)) {
          this.time = ms / 1000;
          this.timeAt = this.heardAt = performance.now();
          if (this.state === YtState.Playing) this.heards++;
        }
        if (d.method === 'playProgress') {
          this.provedAt = performance.now();
          // the first progress after a start: be where we meant to be (a seek before the first play may be ignored)
          if (this.want !== null) {
            const w = this.want;
            this.want = null;
            if (Math.abs(this.time - w) > 1) this.cmd('seekTo', Math.round(w * 1000));
          }
          // (a seek while paused sends one progress too — measured — so only a widget that never said "pause"
          // counts a progress as playing: older widgets may not say "play")
          if (!this.stopped && this.state !== YtState.Playing) this.setState(YtState.Playing);
        }
        break;
      }
      case 'play':
        this.stopped = false;
        this.setState(YtState.Playing);
        break;
      case 'pause':
        this.stopped = true;
        this.setState(YtState.Paused);
        break;
      case 'finish':
        this.stopped = true;
        this.setState(YtState.Ended);
        break;
      case 'error':
        this.on('error', 0);
        break;
    }
  };

  private setState(st: number) {
    if (st === this.state) return;
    this.state = st;
    if (st === YtState.Playing) {
      this.timeAt = performance.now();
      this.playingSince = performance.now();
      this.heards = 0;
    }
    this.on('state');
  }
}

// ---------- Spotify

export const SP_ORIGIN = 'https://open.spotify.com';

/** Spotify's embed for a track, dark, starting at `start` (whole seconds) — the address its iFrame API builds */
export function spEmbed(id: string, start: number): string {
  const q = new URLSearchParams({ utm_source: 'iframe-api', theme: '0' });
  if (start >= 1) q.set('t', String(Math.floor(start)));
  return `${SP_ORIGIN}/embed/track/${id}?${q}`;
}

export class SpPlayer implements Media {
  ready = false;
  state: number = YtState.Unstarted;
  duration = 0;
  videoId: string;
  muted = false;
  playingSince = 0;
  speed = 1;
  readonly canRate = false;
  readonly canVolume = false;
  /** it reports its time once a second and seeks in whole seconds: a correction is a stop and a timed start on the
   *  clock (up to a second of quiet, then within ~30 ms — measured). Its first start can't be timed that well (a
   *  fresh embed says "playing" before it buffers), so a start ~200 ms off gets one correction early on. */
  readonly driftS = 0.2;
  readonly nudge = 0;
  readonly holdS = 0.05;
  readonly wholeSeconds = true;
  heardAt = 0;
  heards = 0;
  private time = 0;
  private timeAt = 0;
  private playWanted = false;
  private started = false;

  constructor(
    private frame: HTMLIFrameElement,
    id: string,
    start: number,
    private on: OnMedia,
  ) {
    this.videoId = id;
    this.time = start;
    addEventListener('message', this.onMessage);
  }

  destroy() {
    removeEventListener('message', this.onMessage);
  }

  now(): number {
    return this.state === YtState.Playing ? this.time + (performance.now() - this.timeAt) / 1000 : this.time;
  }
  play() {
    this.playWanted = true;
    // "resume" starts it when it hasn't started, and carries on where it is otherwise ("play" may start over)
    this.cmd({ command: 'resume' });
  }
  pause() {
    this.playWanted = false;
    this.cmd({ command: 'pause' });
  }
  seek(t: number) {
    const s = Math.max(0, Math.round(t));
    this.time = s;
    this.timeAt = performance.now();
    this.cmd({ command: 'seek', timestamp: s });
  }
  load(id: string, start: number) {
    this.reload(id, start, true);
  }
  cue(id: string, start: number) {
    if (id === this.videoId && this.ready && this.started) {
      this.seek(start);
      return;
    }
    if (id === this.videoId && this.ready && Math.abs(start - this.time) < 1) return;
    this.reload(id, start, false);
  }
  volume() {
    /* Spotify's embed has no volume of its own */
  }
  mute() {
    /* nor a mute */
  }
  rate() {
    /* nor a playback rate */
  }

  private reload(id: string, start: number, play: boolean) {
    this.videoId = id;
    this.ready = false;
    this.started = false;
    this.duration = 0;
    this.time = Math.floor(start);
    this.timeAt = performance.now();
    this.playWanted = play;
    this.state = YtState.Unstarted;
    this.frame.src = spEmbed(id, start);
  }

  private cmd(m: object) {
    if (!this.ready) return;
    try {
      this.frame.contentWindow?.postMessage(m, SP_ORIGIN);
    } catch {
      /* the frame is going away */
    }
  }

  private onMessage = (e: MessageEvent) => {
    if (e.source !== this.frame.contentWindow || e.origin !== SP_ORIGIN) return;
    const d = e.data as { type?: unknown; payload?: Record<string, unknown> } | null;
    if (!d || typeof d !== 'object') return;
    if (d.type === 'ready') {
      if (this.ready) return;
      this.ready = true;
      try {
        this.frame.contentWindow?.postMessage({ command: 'load_complete_ack' }, SP_ORIGIN);
      } catch {
        /* going away */
      }
      if (this.state === YtState.Unstarted) this.state = YtState.Cued;
      this.on('ready');
      if (this.playWanted) this.play();
      return;
    }
    if (d.type === 'error') {
      this.on('error', 0);
      return;
    }
    if (d.type !== 'playback_update' && d.type !== 'playback_started') return;
    const p = d.payload ?? {};
    if (d.type === 'playback_started') this.started = true;
    const was = this.time;
    if (typeof p.position === 'number' && Number.isFinite(p.position)) {
      this.time = p.position / 1000;
      this.timeAt = this.heardAt = performance.now();
      if (this.state === YtState.Playing) this.heards++;
    }
    if (typeof p.duration === 'number' && p.duration > 0 && Math.abs(p.duration / 1000 - this.duration) > 0.5) {
      this.duration = p.duration / 1000;
      this.on('info');
    }
    if (d.type === 'playback_started') return;
    if (p.isBuffering === true) return this.setState(YtState.Buffering);
    if (p.isPaused === false) {
      this.started = true;
      return this.setState(YtState.Playing);
    }
    // paused at (or snapped back from) the end after playing: that is the end
    const end = this.duration > 0 && (this.time >= this.duration - 0.6 || (this.time === 0 && was >= this.duration - 1.5));
    if (this.state === YtState.Playing && end) {
      this.time = this.duration;
      return this.setState(YtState.Ended);
    }
    if (this.state !== YtState.Ended || !end) this.setState(this.started ? YtState.Paused : YtState.Cued);
  };

  private setState(st: number) {
    if (st === this.state) return;
    this.state = st;
    if (st === YtState.Playing) {
      this.timeAt = performance.now();
      this.playingSince = performance.now();
      this.heards = 0;
    }
    this.on('state');
  }
}

// ---------- UG COLDTER

export class UgPlayer implements Media {
  ready = true;
  state: number = YtState.Cued;
  duration = 0;
  videoId: string;
  muted = false;
  playingSince = 0;
  speed = 1;
  readonly canRate = true;
  readonly canVolume = true;
  readonly driftS = 0.6;
  /** music: at most 4 % faster / slower while catching up (more and you hear the tempo) */
  readonly nudge = 0.04;
  /** its seeks are exact and instant (the file is ours to read): hold it exactly where everyone is */
  readonly holdS = 0.06;
  readonly wholeSeconds = false;
  private a: HTMLAudioElement;
  private want: number | null = null;

  constructor(
    id: string,
    start: number,
    private on: OnMedia,
  ) {
    this.videoId = id;
    const a = (this.a = new Audio());
    a.preload = 'auto';
    a.crossOrigin = null;
    (a as HTMLAudioElement & { preservesPitch?: boolean }).preservesPitch = true;
    const ev: [string, () => void][] = [
      ['playing', () => this.setState(YtState.Playing)],
      ['pause', () => this.setState(a.ended ? YtState.Ended : YtState.Paused)],
      ['waiting', () => !a.paused && this.setState(YtState.Buffering)],
      ['ended', () => this.setState(YtState.Ended)],
      ['loadedmetadata', () => this.meta()],
      ['durationchange', () => this.meta()],
      ['error', () => this.on('error', a.error?.code ?? 0)],
    ];
    for (const [n, f] of ev) a.addEventListener(n, f);
    this.off = () => ev.forEach(([n, f]) => a.removeEventListener(n, f));
    this.set(id, start);
    queueMicrotask(() => this.on('ready'));
  }
  private off: () => void;

  destroy() {
    this.off();
    this.a.pause();
    this.a.removeAttribute('src');
    this.a.load();
  }

  now(): number {
    return this.want ?? this.a.currentTime;
  }
  there(): boolean {
    return this.want === null && !this.a.seeking && this.a.readyState >= 3;
  }
  play() {
    void this.a.play().catch(() => {
      /* the browser wants a tap first — the host notices it didn't start and offers the sound */
    });
  }
  pause() {
    this.a.pause();
  }
  seek(t: number) {
    if (this.a.readyState >= 1) this.a.currentTime = Math.max(0, t);
    else this.want = t;
  }
  load(id: string, start: number) {
    this.set(id, start);
    this.play();
  }
  cue(id: string, start: number) {
    if (id === this.videoId) this.seek(start);
    else this.set(id, start);
  }
  volume(v: number) {
    this.a.volume = Math.max(0, Math.min(1, v / 100));
  }
  mute(on: boolean) {
    this.muted = on;
    this.a.muted = on;
  }
  rate(r: number) {
    this.speed = r;
    this.a.playbackRate = r;
  }

  private set(id: string, start: number) {
    this.videoId = id;
    this.duration = 0;
    this.want = start > 0 ? start : null;
    this.a.src = ugStream(id);
    this.state = YtState.Cued;
    this.a.load();
  }

  private meta() {
    const d = this.a.duration;
    if (Number.isFinite(d) && d > 0 && Math.abs(d - this.duration) > 0.2) {
      this.duration = d;
      this.on('info');
    }
    if (this.want !== null && this.a.readyState >= 1) {
      this.a.currentTime = this.want;
      this.want = null;
    }
  }

  private setState(st: number) {
    if (st === this.state) return;
    this.state = st;
    if (st === YtState.Playing) this.playingSince = performance.now();
    this.on('state');
  }
}
