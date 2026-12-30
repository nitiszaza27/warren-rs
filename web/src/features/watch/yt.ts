// Round 15 — the YouTube player, driven through postMessage. YouTube's own IFrame API would load youtube.com's script
// into Warren's page (and need it in script-src); this speaks the same messages that script speaks to the player
// iframe instead, so the only thing from YouTube on the page is the iframe itself (CSP: frame-src only).
//
// The conversation: we say "listening" until the player answers; it then sends onReady, initialDelivery and an
// infoDelivery whenever something changes (currentTime included, a few times a second while playing), plus
// onStateChange / onError. We send commands: { event: 'command', func: 'playVideo', args: [] }.
// Player states: -1 unstarted, 0 ended, 1 playing, 2 paused, 3 buffering, 5 cued.

export const YT_ORIGIN = 'https://www.youtube-nocookie.com';

// Picture quality: YouTube picks it when a video LOADS, from the size the iframe is laid out at (setPlaybackQuality
// does nothing any more, and a player that grows later does not go up). So the host lays the iframe out at the size
// of the quality wanted and scales it to the screen (WatchHost `fit`), and reloads the video when you pick another.

/** the iframe's address: our controls, not YouTube's (no seek bar to drift away with, no keyboard shortcuts) */
export function embedUrl(id: string, start: number): string {
  const q = new URLSearchParams({
    enablejsapi: '1',
    origin: location.origin,
    widgetid: '1',
    controls: '0',
    disablekb: '1',
    playsinline: '1',
    rel: '0',
    iv_load_policy: '3',
    fs: '0',
    autoplay: '0',
    start: String(Math.max(0, Math.floor(start))),
  });
  return `${YT_ORIGIN}/embed/${id}?${q}`;
}

export const YtState = {
  Unstarted: -1,
  Ended: 0,
  Playing: 1,
  Paused: 2,
  Buffering: 3,
  Cued: 5,
} as const;

type Info = {
  currentTime?: unknown;
  duration?: unknown;
  playerState?: unknown;
  muted?: unknown;
  volume?: unknown;
  videoData?: { video_id?: unknown } | null;
  /** round 27: when `currentTime` was read, in seconds of Date.now() — the time itself can arrive a good while later */
  currentTimeLastUpdated_?: unknown;
  playbackRate?: unknown;
  playbackQuality?: unknown;
  availableQualityLevels?: unknown;
};

export class YtPlayer {
  // round 21: the shape every player has (features/watch/media.ts)
  readonly canRate = true;
  readonly canVolume = true;
  // round 27: catching up used to mean 1.25× (YouTube's menu speeds) whenever a reading said 70 ms off — you heard
  // it race and slow down all the time. The embed takes any speed (measured: 1.05 plays at 1.049), so the host now
  // leans at most 5 % (unheard) and only jumps when it is really off.
  readonly driftS = 0.8;
  readonly nudge = 0.05;
  readonly holdS = 0.3;
  readonly wholeSeconds = false;
  ready = false;
  state: number = YtState.Unstarted;
  duration = 0;
  videoId = '';
  muted = false;
  /** what it plays ('hd720'…) and what this video has */
  quality = '';
  levels: string[] = [];
  /** when the player last said it was playing (performance.now) — a real play, not a flicker */
  playingSince = 0;
  /** round 53 (media.ts) */
  heardAt = 0;
  heards = 0;
  private time = 0;
  private timeAt = 0;
  private hello: ReturnType<typeof setInterval> | null = null;

  constructor(
    private frame: HTMLIFrameElement,
    private on: (what: 'ready' | 'state' | 'error' | 'info', code?: number) => void,
  ) {
    addEventListener('message', this.onMessage);
    frame.addEventListener('load', this.greet);
    this.greet();
  }

  destroy() {
    removeEventListener('message', this.onMessage);
    this.frame.removeEventListener('load', this.greet);
    if (this.hello) clearInterval(this.hello);
    this.hello = null;
  }

  /** playback speed (the host nudges it a touch to catch up instead of jumping) */
  speed = 1;

  /** seconds into the video; between deliveries it runs on from the last one while playing */
  now(): number {
    return this.state === YtState.Playing ? this.time + ((performance.now() - this.timeAt) / 1000) * this.speed : this.time;
  }

  rate(r: number) {
    this.time = this.now();
    this.timeAt = performance.now();
    this.speed = r;
    this.cmd('setPlaybackRate', [r]);
  }

  play() {
    this.cmd('playVideo');
  }
  pause() {
    this.cmd('pauseVideo');
  }
  /** (a cued video would START playing on seekTo — callers cue instead there) */
  seek(t: number) {
    this.time = t;
    this.timeAt = performance.now();
    this.cmd('seekTo', [t, true]);
  }
  load(id: string, start: number) {
    this.videoId = id;
    this.duration = 0;
    this.time = start;
    this.timeAt = performance.now();
    this.cmd('loadVideoById', [{ videoId: id, startSeconds: start }]);
  }
  cue(id: string, start: number) {
    this.videoId = id;
    this.duration = 0;
    this.time = start;
    this.timeAt = performance.now();
    this.cmd('cueVideoById', [{ videoId: id, startSeconds: start }]);
  }
  volume(v: number) {
    this.cmd('setVolume', [Math.round(Math.max(0, Math.min(100, v)))]);
  }
  mute(on: boolean) {
    this.muted = on;
    this.cmd(on ? 'mute' : 'unMute');
  }

  // ---- wire

  private greet = () => {
    if (this.hello) clearInterval(this.hello);
    let n = 0;
    this.hello = setInterval(() => {
      if (this.ready || ++n > 120) {
        if (this.hello) clearInterval(this.hello);
        this.hello = null;
        return;
      }
      this.post({ event: 'listening', id: 1, channel: 'widget' });
    }, 250);
  };

  private post(m: object) {
    try {
      this.frame.contentWindow?.postMessage(JSON.stringify(m), YT_ORIGIN);
    } catch {
      /* the frame is going away */
    }
  }

  private cmd(func: string, args: unknown[] = []) {
    this.post({ event: 'command', func, args, id: 1, channel: 'widget' });
  }

  private onMessage = (e: MessageEvent) => {
    if (e.origin !== YT_ORIGIN || e.source !== this.frame.contentWindow) return;
    let d: { event?: unknown; info?: unknown };
    try {
      d = typeof e.data === 'string' ? JSON.parse(e.data) : e.data;
    } catch {
      return;
    }
    if (!d || typeof d !== 'object') return;
    switch (d.event) {
      case 'onReady':
        this.becomeReady();
        break;
      case 'initialDelivery':
      case 'infoDelivery':
        this.take(d.info as Info);
        break;
      case 'onStateChange':
        if (typeof d.info === 'number') this.setState(d.info);
        break;
      case 'onError':
        this.on('error', Number(d.info));
        break;
    }
  };

  private becomeReady() {
    if (this.ready) return;
    this.ready = true;
    for (const ev of ['onReady', 'onStateChange', 'onError']) this.cmd('addEventListener', [ev]);
    this.on('ready');
  }

  private take(i: Info | null | undefined) {
    if (!i || typeof i !== 'object') return;
    if (typeof i.currentTime === 'number' && Number.isFinite(i.currentTime)) {
      this.time = i.currentTime;
      // round 27: YouTube says when it read that time; the message itself can come half a second later (it rides
      // along with other news) — counting from its arrival put the player "behind" when it wasn't
      const read = typeof i.currentTimeLastUpdated_ === 'number' ? Date.now() - i.currentTimeLastUpdated_ * 1000 : 0;
      this.timeAt = performance.now() - (read > 0 && read < 2000 ? read : 0);
      this.heardAt = performance.now();
      if (this.state === YtState.Playing) this.heards++;
    }
    if (typeof i.playbackRate === 'number' && i.playbackRate > 0) this.speed = i.playbackRate;
    if (typeof i.duration === 'number' && i.duration > 0) this.duration = i.duration;
    if (typeof i.muted === 'boolean') this.muted = i.muted;
    if (typeof i.playbackQuality === 'string' && i.playbackQuality !== 'unknown') this.quality = i.playbackQuality;
    if (Array.isArray(i.availableQualityLevels)) this.levels = i.availableQualityLevels.filter((x): x is string => typeof x === 'string');
    const v = i.videoData?.video_id;
    if (typeof v === 'string' && v) this.videoId = v;
    if (typeof i.playerState === 'number') this.setState(i.playerState);
    this.on('info');
  }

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
