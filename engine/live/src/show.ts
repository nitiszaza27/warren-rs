// Watching and listening together: one player, laid where the engine says and kept at the moment everybody else is at. The players are the website's (web/src/features/watch: YouTube's, SoundCloud's and Spotify's own,
// a plain audio element for UG COLDTER); how one is kept in time is keep.ts, and by which clock, clock.ts. Here is what has to do with the page they are on.
// The state never says "it is at 61 s". It says where it was at a moment of the server's clock, and everybody works out the rest.
import { ScPlayer, SpPlayer, UgPlayer, scEmbed, spEmbed, type Media } from '../../../web/src/features/watch/media';
import { YtPlayer, YtState, embedUrl } from '../../../web/src/features/watch/yt';
import { Alone } from './alone';
import { Clock } from './clock';
import { INTO, Keeper, spot, type On, type Time } from './keep';
import type { Show, ShowSaid } from './wire';

const px = (n: number) => `${Math.round(n * 100) / 100}px`;
/** how often one looks whether it is as it should be. (What has its moment has a timer of its own) */
const LOOK = 100;

export class Shows {
  private w: Show | null = null;
  private p: Media | null = null;
  private k: Keeper | null = null;
  private app = '';
  private box = document.createElement('div');
  private frame: HTMLIFrameElement | null = null;
  private loop: ReturnType<typeof setInterval> | undefined;
  private readonly clock: Clock;
  private readonly time: Time;
  private hushed = false;
  private was: number = YtState.Unstarted;
  private touchedAt = -1e9;
  /** what somebody just did on the player itself, until the answer to it is here: so long the player is left as they put it */
  private given: { was: On['status']; until: number } | null = null;
  private vol = -1;
  private name = '';

  /** what somebody plays for themselves, where it stands: never both */
  private readonly alone: Alone;
  /** `home`: where our own server is, for a cover */
  constructor(root: HTMLElement, private readonly say: (s: ShowSaid) => void, private readonly mute: boolean, private readonly home = '') {
    this.alone = new Alone(root, say, mute);
    // (an app's page of players has the website's address, whichever server the app itself talks to)
    this.clock = new Clock(new URL('/api/clock', home || location.href).href, (skew, line) => say({ t: 'show', skew, line }));
    this.time = { t: () => performance.now(), now: () => this.clock.now(this.w?.skew ?? 0), later: (f, ms) => setTimeout(f, ms), drop: (h) => clearTimeout(h as number) };
    // (a line that was gone, a window that comes back: what was known of the time is looked at anew, and the player at once)
    for (const e of ['online', 'pageshow', 'focus'] as const) addEventListener(e, () => this.clock.anew());
    document.addEventListener('visibilitychange', () => (document.hidden || this.clock.anew(), this.k?.look()));
    this.box.style.cssText = 'position:absolute;overflow:hidden;background:#000;visibility:hidden';
    root.append(this.box);
  }

  want(w: Show): void {
    this.w = w;
    // (from the moment somebody is choosing something: by the time it is on, what time it is is known)
    this.clock.run(!!w.page && !w.on?.key.startsWith('alone:'));
    if (w.on?.key.startsWith('alone:')) return (this.off(), this.alone.want(w));
    this.alone.off();
    if (!w.on) return this.off();
    if (w.on.src !== this.app) this.make(w.on, w);
    this.lay();
    this.loud();
    this.named(w.on);
    // (pressed on the player itself: until the engine has it so as well, what it says is what was before)
    if (this.given && (w.on.status !== this.given.was || performance.now() >= this.given.until)) this.given = null;
    if (!this.given) this.k?.want(w.on, this.seen(w), w.way);
  }
  private seen(w: Show): boolean {
    return !!w.at || this.app === 'ug';
  }
  /** On a locked phone, and wherever else a machine says what it plays: a song of ours by its name, and one can stop it there. (YouTube and the others say it for themselves.) */
  private named(s: On | null): void {
    const m = 'mediaSession' in navigator ? navigator.mediaSession : null;
    const one = s?.src === 'ug' ? `${s.key} ${s.may}` : '';
    if (!m || one === this.name) return;
    this.name = one;
    m.metadata = s && one ? new MediaMetadata({ title: s.title ?? '', artist: s.by ?? '', artwork: s.art && this.home ? [{ src: new URL(s.art, this.home).href, sizes: '512x512' }] : [] }) : null;
    for (const does of ['play', 'pause'] as const) m.setActionHandler(does, one && s?.may ? () => this.w?.on && this.give(this.w.on, does, this.p?.now() ?? this.w.on.pos) : null);
  }
  /** somebody pressed on the player (the shell knows; what happens in another page is not seen from this one) */
  touched(): void {
    this.touchedAt = performance.now();
  }
  /** For a trial: how far it is from where everybody should be, in seconds (behind is more than nothing) */
  how(): string {
    return this.k && this.w?.on ? this.k.how() : (this.alone.how() ?? 'nothing on');
  }
  private off(): void {
    this.named(null);
    clearInterval(this.loop);
    this.k?.bye();
    this.p?.destroy();
    [this.p, this.k, this.given] = [null, null, null];
    this.frame?.remove();
    this.frame = null;
    this.box.style.visibility = 'hidden';
    [this.app, this.vol, this.hushed] = ['', -1, false];
  }
  /** a player of that app; the next one from the same app is loaded into it */
  private make(s: On, w: Show): void {
    this.off();
    this.w = w;
    this.app = s.src;
    // (one that comes late begins further on, where the others will be when it is there: then it waits for them, and does not run after them)
    const now = this.time.now();
    const at = s.status === 'playing' && now >= s.at && !s.gathers ? spot(s, now) + (s.src === 'ug' ? INTO : 2) : s.pos;
    const heard = (what: 'ready' | 'state' | 'error' | 'info') => this.heard(what);
    if (s.src === 'ug') this.p = new UgPlayer(s.id, at, heard);
    else {
      const f = (this.frame = document.createElement('iframe'));
      f.allow = 'autoplay; encrypted-media; fullscreen';
      f.style.cssText = 'border:0;position:absolute;left:0;top:0;transform-origin:0 0';
      f.src = s.src === 'yt' ? embedUrl(s.id, at) : s.src === 'sc' ? scEmbed(s.id, s.tint ?? undefined) : spEmbed(s.id, at);
      this.box.replaceChildren(f);
      const p = s.src === 'yt' ? new YtPlayer(f, heard) : s.src === 'sc' ? new ScPlayer(f, s.id, at, heard) : new SpPlayer(f, s.id, at, heard);
      if (p instanceof ScPlayer && s.tint) p.color = s.tint;
      this.p = p;
    }
    this.k = new Keeper(this.p, s.src as 'yt', { time: this.time, say: this.say, hush: (on) => ((this.hushed = on), this.loud()), dim: () => document.hidden });
    // (an address takes only whole seconds)
    this.k.made(s, s.src === 'yt' || s.src === 'sp' ? Math.floor(at) : at);
    this.loop = setInterval(() => (this.loud(), this.given || this.k?.look()), LOOK);
  }
  // ---------- where it lies, and how loud it is

  private lay(): void {
    const w = this.w!;
    const [r, cut] = [w.at, w.cut ?? w.at];
    const f = this.frame;
    if (!r || !cut || !f) return void (this.box.style.visibility = 'hidden');
    const [x, y, wide, high] = r;
    const [cx, cy, cw, ch] = cut;
    Object.assign(this.box.style, { visibility: 'visible', left: px(x), top: px(y), width: px(wide), height: px(high), borderRadius: px(w.round), clipPath: `inset(${[cy - y, x + wide - cx - cw, y + high - cy - ch, cx - x].map((n) => px(Math.max(0, n))).join(' ')})` });
    // YouTube chooses how sharp it is by how large it is laid out: so it is laid out for the glass it is seen on, and drawn smaller
    const k = this.app === 'yt' ? Math.max(1, (innerWidth > 700 ? 1080 : 720) / devicePixelRatio / high) : 1;
    Object.assign(f.style, { width: px(wide * k), height: px(high * k), transform: `scale(${1 / k})` });
  }
  private loud(): void {
    const p = this.p;
    const w = this.w!;
    if (!p?.ready) return;
    const v = this.mute || this.hushed ? 0 : Math.round(w.vol * (w.low ? 0.3 : 1));
    if (v === this.vol) return;
    this.vol = v;
    p.mute(v === 0);
    if (v) p.volume(v);
  }

  // ---------- what the player says

  private give(s: On, what: 'play' | 'pause', pos: number): void {
    this.given = { was: s.status, until: performance.now() + 2500 };
    this.say({ t: 'show', key: s.key, do: what, pos });
  }
  private heard(what: 'ready' | 'state' | 'error' | 'info'): void {
    const p = this.p;
    const k = this.k;
    const s = this.w?.on;
    if (!p || !k || !s) return;
    if (what === 'ready') {
      this.vol = -1;
      this.loud();
      return k.look();
    }
    if (what === 'error') return k.wrong();
    if (what !== 'state') return;
    const t = performance.now();
    const was = this.was;
    this.was = p.state;
    const ours = k.heard(p.state);
    if (p.state === YtState.Ended) return;
    // Pressed on the player itself: that counts for everybody. Only when somebody did press there a moment ago: a player also stops by itself, when a microphone is opened, a telephone rings or the net is slow,
    // and then it goes on by itself and nobody else is stopped
    if (!ours && s.may && this.w?.at && t - k.asked > 700 && t - this.touchedAt < 2000) {
      const stood = was === YtState.Paused || was === YtState.Cued || was === YtState.Ended || was === YtState.Unstarted;
      if (p.state === YtState.Paused && was === YtState.Playing && s.status === 'playing' && this.time.now() >= s.at && t - p.playingSince > 400) return this.give(s, 'pause', p.now());
      if ((p.state === YtState.Playing || p.state === YtState.Buffering) && stood && s.status !== 'playing') return this.give(s, 'play', p.now());
    }
    if (!this.given) k.look();
  }
}
