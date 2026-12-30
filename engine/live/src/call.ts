// Being in a call: come in, send one's own voice and picture, hear and see the others, stay in it when a line breaks, go. The website does the same
// in web/src/lib/realtime/callControls.svelte.ts, with its own buttons; here the engine says what is wanted (`want`) and is told how it is.
import type { IceServer } from '$shared/types';
import type { CallStateWithMedia, CallTrackKind, CallVia } from '../../../web/src/lib/realtime/callTypes';
import type { CallEngine, EngineHooks, EngineState, PushItem } from '../../../web/src/lib/realtime/engine';
import { ApiError, request } from './api';
import { Levels, sound } from './level';
import { shown, type Screen } from './shown';
import type { Pane, Say, Status, Want } from './wire';

type Wanted = NonNullable<Want['call']>;
const BEAT_MS = 15_000;
const TRIES = 4;
/** this machine did not reach the Thai server: for so long it goes by Cloudflare without finding that out anew */
const TH_OFF_MS = 30 * 60_000;
const CAMERA: MediaTrackConstraints = { width: { ideal: 1280 }, height: { ideal: 720 }, frameRate: { ideal: 30, max: 30 } };
const CAMERA_BPS = 1_200_000;
const MUSIC_BPS = 96_000;
/** What a system does to a voice, and must not do to a guitar: whatever holds on is noise to it, and what is quiet is made loud. */
const ears = (plays: boolean): MediaTrackConstraints => ({ echoCancellation: !plays, noiseSuppression: !plays, autoGainControl: !plays });
const SCREEN_BPS = 2_500_000;
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const why = (e: unknown): string => (e instanceof ApiError ? e.code : 'net');
/** refused by the system, or by nobody: there is none */
const refusal = (e: unknown): 'denied' | 'none' => (e instanceof DOMException && (e.name === 'NotAllowedError' || e.name === 'SecurityError') ? 'denied' : 'none');

export interface Tools {
  say: Say;
  /** a picture began (a track) or ended (null). `stands`: one's own whole screen, which is not shown live to oneself */
  picture: (who: string, kind: 'video' | 'screen', track: MediaStreamTrack | null, mine: boolean, stands?: boolean) => void;
  /** for tests: a voice and a face that nobody's microphone or camera is asked for */
  stand: { mic: () => MediaStreamTrack; cam: () => MediaStreamTrack; screen: () => Screen } | null;
  /** for tests: nothing comes out of the loudspeaker */
  mute: boolean;
}

/** One call, from coming in to going. After `end` nothing of it does anything any more. */
class Call {
  private engine: CallEngine | null = null;
  private state: CallStateWithMedia | null = null;
  private ice: IceServer[] = [];
  private over = false;
  private round = 0;
  private broke = 0;
  /** the line to the media server stands; and what the others send was asked for. Both, and they are heard */
  private linked = false;
  private got = false;
  private status: Status = 'off';
  private mine: Record<CallTrackKind, MediaStreamTrack | null> = { audio: null, video: null, screen: null };
  private mic: 'off' | 'asking' | 'on' | 'denied' | 'none' | 'listen' = 'off';
  private cam: 'off' | 'asking' | 'on' | 'denied' | 'none' = 'off';
  private screen: 'off' | 'asking' | 'on' | 'denied' = 'off';
  /** the system's question which window it should be is open */
  private picks = false;
  private side: '' | 'front' | 'back' = '';
  /** how often in a row it could not be made as it should be */
  private misses = 0;
  /** the microphone that is used, as it was asked for */
  private by = '';
  /** as `Want.plays` was when that microphone was asked for */
  private plays = false;
  private gear = new Map<string, string>();
  private readonly geared = () => void this.count();
  private sent = new Set<CallTrackKind>();
  private voices = new Map<string, { who: string; el: HTMLAudioElement }>();
  private pics = new Map<string, { who: string; kind: 'video' | 'screen' }>();
  private levels: Levels;
  private beat: ReturnType<typeof setInterval> | null = null;
  /** when the server was told last that we are here */
  private beaten = 0;
  private told = '';
  /** one thing at a time: what comes in while something is being done is looked at when that is done */
  private busy: Promise<void> | null = null;
  private again = false;
  private retry: ReturnType<typeof setTimeout> | null = null;

  constructor(private w: Wanted, private shown: string[], private readonly t: Tools, private readonly ended: () => void) {
    this.levels = new Levels((who) => this.t.say({ t: 'loud', who }), (v) => this.t.say({ t: 'hears', v: Math.round(v * 100) / 100 }));
    void this.start();
  }
  get turn(): number {
    return this.w.turn;
  }
  private say(status: Status, reason?: string): void {
    this.status = status;
    this.t.say({ t: 'call', id: this.w.id, status, ...(reason ? { why: reason } : {}) });
  }
  private sayMine(): void {
    const v = this.mine.screen;
    const what = v ? shown(v) : null;
    this.t.say({ t: 'mine', mic: this.mic, cam: this.cam, screen: this.screen, ...(what ? { shows: { ...what, held: v!.muted } } : {}) });
  }
  private at(path: string): string {
    return `/calls/${encodeURIComponent(this.w.id)}/${path}`;
  }

  // ---------- coming in ----------

  private async start(): Promise<void> {
    this.say('joining');
    sound(); // (while it may: a browser lets sound begin only shortly after somebody pressed something)
    try {
      if (!this.w.crew && !this.w.state?.participants.length) await request('POST', this.at('ring'), { th: this.th() });
      const r = await request<{ call: CallStateWithMedia; iceServers: IceServer[] }>('POST', this.at('join'), { th: this.th() });
      if (this.over) return void request('POST', this.at('leave')).catch(() => {});
      this.ice = r.iceServers;
      this.heard(r.call);
      this.beat = setInterval(() => this.still(), BEAT_MS);
      navigator.mediaDevices?.addEventListener?.('devicechange', this.geared);
      await this.connect();
    } catch (e) {
      this.fail(why(e));
    }
  }
  /** gone, and not because somebody wanted to */
  private fail(reason: string): void {
    if (this.over) return;
    const came = !!this.beat;
    this.end(false);
    if (came) void request('POST', this.at('leave')).catch(() => {});
    this.say('off', reason);
    this.ended();
  }
  /** Everything stops. `goodbye`: the server is told (not when it was the server that said so) */
  end(goodbye: boolean): void {
    if (this.over) return;
    this.over = true;
    void this.tried();
    if (this.beat) clearInterval(this.beat);
    if (this.retry) clearTimeout(this.retry);
    this.unplug();
    navigator.mediaDevices?.removeEventListener?.('devicechange', this.geared);
    for (const k of ['audio', 'video', 'screen'] as const) {
      this.mine[k]?.stop();
      this.mine[k] = null;
    }
    this.levels.drop('me');
    this.t.picture(this.w.me, 'video', null, true);
    this.t.picture(this.w.me, 'screen', null, true);
    if (goodbye) {
      void request('POST', this.at('leave')).catch(() => {});
      this.say('off');
    }
  }

  // ---------- the media server ----------

  private th(): boolean {
    try {
      return Date.now() - Number(sessionStorage.getItem('th-off') ?? 0) > TH_OFF_MS;
    } catch {
      return true;
    }
  }
  private via(): CallVia {
    return this.state?.via ?? 'cf';
  }
  private async make(via: CallVia, hooks: EngineHooks): Promise<CallEngine> {
    if (via === 'th') return new (await import('../../../web/src/lib/realtime/engine-th')).ThEngine(this.w.id, hooks);
    // (a call that began on the Thai server came without Cloudflare's relays)
    if (!this.ice.length) this.ice = (await request<{ iceServers: IceServer[] }>('GET', '/calls/ice-servers')).iceServers;
    return new (await import('../../../web/src/lib/realtime/engine-cf')).CfEngine(this.w.id, this.ice, hooks);
  }
  private unplug(): void {
    this.linked = this.got = false;
    this.engine?.destroy();
    this.engine = null;
    this.sent.clear();
    for (const [key, v] of this.voices) {
      this.levels.drop(key);
      v.el.srcObject = null;
      v.el.remove();
    }
    this.voices.clear();
    for (const p of this.pics.values()) this.t.picture(p.who, p.kind, null, false);
    this.pics.clear();
  }
  /** Reach the server the call goes through, and everything that follows. It may be there already, or somewhere else than before. */
  private async connect(): Promise<void> {
    const mine = ++this.round;
    const stale = () => this.over || mine !== this.round;
    const via = this.via();
    this.unplug();
    let e: CallEngine | null = null;
    const made = await this.make(via, {
      state: (st) => e && e === this.engine && this.turned(st),
      remote: (key, who, kind, track) => e && e === this.engine && this.arrives(key, who, kind, track),
    });
    if (stale()) return made.destroy();
    e = this.engine = made;
    try {
      await e.connect();
    } catch (err) {
      if (stale()) return;
      e.destroy();
      this.engine = null;
      if (via !== 'th') throw err;
      // out of reach from here: it says so, and the call goes to Cloudflare for everybody in it
      if (!(err instanceof ApiError && err.code === 'call_moved')) {
        try {
          sessionStorage.setItem('th-off', String(Date.now()));
        } catch {
          /* it finds out again next time */
        }
      }
      const r = await request<{ call: CallStateWithMedia }>('POST', this.at('th/unreachable'));
      if (stale()) return;
      this.heard(r.call);
      if (this.via() === 'th') throw err;
      return this.connect();
    }
    if (stale()) return;
    await this.settle();
  }
  private turned(st: EngineState): void {
    if (st === 'connected') {
      this.broke = 0;
      this.linked = true;
      this.hears();
    } else if (st === 'unsteady') this.say('again');
    else if (st === 'replaced') this.fail('replaced');
    else void this.mend();
  }
  /** The line is gone for good: a new one, a few times, a little later every time */
  private async mend(): Promise<void> {
    if (this.over) return;
    const mine = this.round;
    this.say('again');
    if (++this.broke > TRIES) return this.fail('net');
    await wait(this.broke === 1 ? 200 : 1500 * this.broke);
    if (this.over || mine !== this.round) return;
    try {
      const r = await request<{ inCall: boolean; call?: CallStateWithMedia }>('POST', `${this.at('heartbeat')}?state=1`);
      if (this.over || mine !== this.round) return;
      // (away for longer than the server waits: in again, as if for the first time)
      const now = r.inCall ? r.call : (await request<{ call: CallStateWithMedia }>('POST', this.at('join'), { th: this.th() })).call;
      if (this.over || mine !== this.round) return;
      if (now) this.heard(now);
      await this.connect();
    } catch (e) {
      if (this.over) return;
      if (e instanceof ApiError && e.status >= 400 && e.status < 500 && e.status !== 429 && e.status !== 408) return this.fail(e.code);
      if (mine === this.round || !this.engine) void this.mend();
    }
  }
  /**
   * The app says that time went by. A page nobody sees has its own clock slowed down, by a minute and more, and the server takes whoever says nothing for 45 s out of the call:
   * somebody who only listens, with the microphone off and a game over the window, was out of it before the first round was over.
   */
  still(): void {
    if (this.beat && Date.now() - this.beaten > BEAT_MS - 2000) void this.alive();
  }
  private async alive(): Promise<void> {
    this.beaten = Date.now();
    try {
      const r = await request<{ inCall: boolean; call?: CallStateWithMedia }>('POST', `${this.at('heartbeat')}?state=1`);
      if (this.over) return;
      if (!r.inCall) return void (this.status === 'on' ? this.fail('gone') : 0);
      if (r.call) this.takes(r.call);
    } catch {
      /* away for a moment: the server waits 45 s */
    }
  }

  // ---------- how it should be ----------

  /** the server's word, from an answer: the engine is told */
  private heard(s: CallStateWithMedia): void {
    this.takes(s);
    this.t.say({ t: 'state', state: s });
  }
  private takes(s: CallStateWithMedia): void {
    const moved = !!this.engine && (s.via ?? 'cf') !== this.engine.via;
    this.state = s;
    if (moved) {
      this.say('again');
      void this.connect().catch((e: unknown) => this.fail(why(e)));
    } else if (this.engine) this.look();
  }
  want(w: Wanted, shown: string[]): void {
    const news = w.state && JSON.stringify(w.state) !== JSON.stringify(this.w.state) ? w.state : null;
    this.w = w;
    this.shown = shown;
    for (const v of this.voices.values()) {
      v.el.muted = this.t.mute || w.deaf || w.hush.includes(v.who);
      this.out(v.el);
    }
    void this.tried();
    // (not one from before I was in it, or of a call before this one)
    if (news && news.participants.includes(w.me)) this.takes(news);
    else this.look();
  }
  /** Looks at everything once more, soon, and never twice at the same time */
  private look(): void {
    if (!this.engine || this.over) return;
    if (this.busy) {
      this.again = true;
      return;
    }
    void this.settle();
  }
  private settle(): Promise<void> {
    this.busy ??= (async () => {
      do {
        this.again = false;
        await this.once().then(
          () => (this.misses = 0),
          (e: unknown) => {
            console.warn('call', e);
            // (a connection that refuses the same thing again and again will not come round: a new one)
            if (++this.misses < 4) return this.later();
            this.misses = 0;
            void this.mend();
          },
        );
      } while (this.again && this.engine);
    })().finally(() => (this.busy = null));
    return this.busy;
  }
  private later(): void {
    this.retry ??= setTimeout(() => ((this.retry = null), this.look()), 1500);
  }
  private async once(): Promise<void> {
    const e = this.engine;
    if (!e) return;
    const listens = this.state?.media?.find((m) => m.userId === this.w.me)?.listens === true;
    // hearing first: it is there before anybody is asked for a microphone
    if (await e.receive(this.state?.media ?? [], this.w.me, new Set(this.shown))) this.later();
    if (e !== this.engine) return;
    this.got = true;
    this.hears();
    await this.voice(e, listens);
    if (e !== this.engine) return;
    await this.face(e, listens);
    if (e !== this.engine) return;
    await this.shows(e, listens);
    if (e === this.engine) this.flags();
  }
  /** In it: from now on whoever speaks is heard. (Where nobody sends anything there is no line yet, and nothing to wait for) */
  private hears(): void {
    if (this.over || !this.got || this.status === 'on') return;
    if (this.linked || !this.state?.media?.some((m) => m.userId !== this.w.me && m.tracks.some((t) => t.kind === 'audio'))) this.say('on');
  }
  /** One tries one's microphone: how loud it hears, also while it is off for the others (theirs is another track, or none) */
  private trial: { by: string; plays: boolean; track: MediaStreamTrack | null } | null = null;
  private async tried(): Promise<void> {
    const by = this.w.by.mic;
    if (!this.w.tries || this.over) {
      this.trial?.track?.stop();
      if (this.trial) this.levels.drop('try');
      this.trial = null;
      return;
    }
    const plays = !!this.w.plays;
    if (this.trial?.by === by && this.trial.plays === plays) return;
    this.trial?.track?.stop();
    const t = (this.trial = { by, plays, track: null as MediaStreamTrack | null });
    const id = this.gear.get(`mic:${by}`);
    try {
      t.track = this.mine.audio && this.by === by && this.plays === plays ? this.mine.audio.clone() : this.t.stand ? this.t.stand.mic() : ((await navigator.mediaDevices.getUserMedia({ audio: { ...ears(plays), ...(id ? { deviceId: id } : {}) } })).getAudioTracks()[0] ?? null);
    } catch (e) {
      console.warn('trying the microphone', e);
      return;
    }
    if (this.trial !== t || this.over) return t.track?.stop();
    if (!t.track) return;
    t.track.enabled = true;
    this.levels.hear('try', '', t.track);
  }
  private async voice(e: CallEngine, listens: boolean): Promise<void> {
    if (listens) {
      if (this.mine.audio) await this.drop(e, 'audio');
      this.levels.drop('me');
      return this.now('mic', 'listen');
    }
    let a = this.mine.audio;
    if (a && a.readyState === 'ended') a = this.mine.audio = null;
    // (another one: it is put in the place of the first without a word being lost. Only music on the Thai server is sent in another way)
    let fresh = false;
    if (a && (this.by !== this.w.by.mic || this.plays !== !!this.w.plays)) {
      if (e.via === 'th' && this.plays !== !!this.w.plays && this.sent.delete('audio')) await e.unpublish('audio');
      a.onended = null;
      a.stop();
      a = this.mine.audio = null;
    }
    if (!a && this.w.mic) {
      // (once refused it is not asked for again by itself: only when somebody turns it on anew)
      if (this.mic === 'denied' || this.mic === 'none') return;
      this.now('mic', 'asking');
      this.by = this.w.by.mic;
      this.plays = !!this.w.plays;
      const id = this.gear.get(`mic:${this.by}`);
      try {
        a = this.t.stand ? this.t.stand.mic() : ((await navigator.mediaDevices.getUserMedia({ audio: { ...ears(this.plays), ...(id ? { deviceId: id } : {}) } })).getAudioTracks()[0] ?? null);
      } catch (err) {
        return this.now('mic', refusal(err));
      }
      if (this.over) return a?.stop();
      if (!a) return this.now('mic', 'none');
      a.onended = () => this.look();
      fresh = true;
      this.mine.audio = a;
      this.levels.hear('me', this.w.me, a);
      // (only now does a browser say what they are called)
      void this.count();
    }
    if (!a) return this.now('mic', this.w.mic ? this.mic : this.mic === 'denied' || this.mic === 'none' ? this.mic : 'off');
    a.enabled = this.w.mic;
    if (fresh && this.sent.has('audio') && e === this.engine) await e.replace('audio', a);
    if (!this.sent.has('audio') && e === this.engine) await this.send(e, { track: a, kind: 'audio', ...(this.plays ? { maxBitrate: MUSIC_BPS } : {}) });
    this.now('mic', this.w.mic ? 'on' : 'off');
  }
  private async face(e: CallEngine, listens: boolean): Promise<void> {
    const side = listens ? '' : this.w.cam;
    let v = this.mine.video;
    if (v && (!side || v.readyState === 'ended' || side !== this.side)) {
      await this.drop(e, 'video');
      v = null;
    }
    if (!side) return this.now('cam', 'off');
    if (!v) {
      if ((this.cam === 'denied' || this.cam === 'none') && side === this.side) return;
      this.side = side;
      this.now('cam', 'asking');
      try {
        v = this.t.stand ? this.t.stand.cam() : ((await navigator.mediaDevices.getUserMedia({ video: { ...CAMERA, facingMode: side === 'back' ? 'environment' : 'user' } })).getVideoTracks()[0] ?? null);
      } catch (err) {
        return this.now('cam', refusal(err));
      }
      if (this.over) return v?.stop();
      if (!v) return this.now('cam', 'none');
      v.onended = () => this.look();
      this.mine.video = v;
      this.t.picture(this.w.me, 'video', v, true);
    }
    if (!this.sent.has('video') && e === this.engine) await this.send(e, { track: v, kind: 'video', maxBitrate: CAMERA_BPS });
    this.now('cam', 'on');
  }
  /** What there is to be heard by and to hear with. (Two of the same name are one) */
  private async count(): Promise<void> {
    const all = await navigator.mediaDevices?.enumerateDevices().catch(() => []);
    if (this.over || !all) return;
    const can = 'setSinkId' in HTMLMediaElement.prototype;
    if (this.t.stand) return this.t.say({ t: 'gear', mics: ['MacBook Pro Microphone', 'AirPods Pro'], outs: ['MacBook Pro Speakers', 'AirPods Pro', 'LG UltraFine Display Audio'] });
    this.gear.clear();
    for (const d of all) if (d.label && !['default', 'communications', ''].includes(d.deviceId) && d.kind !== 'videoinput') this.gear.set(`${d.kind === 'audioinput' ? 'mic' : 'out'}:${d.label}`, d.deviceId);
    const of = (k: string) => [...this.gear.keys()].filter((g) => g.startsWith(k)).map((g) => g.slice(4));
    this.t.say({ t: 'gear', mics: of('mic:'), outs: can ? of('out:') : [] });
    for (const v of this.voices.values()) this.out(v.el);
  }
  /** Hear them there */
  private out(el: HTMLAudioElement): void {
    const at = el as HTMLAudioElement & { sinkId?: string; setSinkId?: (id: string) => Promise<void> };
    const id = this.gear.get(`out:${this.w.by.out}`) ?? '';
    if (at.setSinkId && (at.sinkId ?? '') !== id) void at.setSinkId(id).catch((e: unknown) => console.warn('loudspeaker', e));
  }
  /** One's own screen. Asked for at once, while the press on the button still counts: later no browser asks which window it should be. With one shown already it is asked what to show instead of it;
   *  whoever closes that question goes on showing the first */
  share(): void {
    if (this.picks) return;
    this.picks = true;
    const had = this.mine.screen;
    if (!had) this.now('screen', 'asking');
    // (Warren's own tab is not among what there is to choose: it would show itself in itself. `surfaceSwitching`: Chrome's own button for another tab)
    const ask = { video: { frameRate: { ideal: 15, max: 30 } }, audio: false, selfBrowserSurface: 'exclude', surfaceSwitching: 'include' } as DisplayMediaStreamOptions;
    const asked = this.t.stand ? Promise.resolve(new MediaStream([this.t.stand.screen()])) : navigator.mediaDevices.getDisplayMedia(ask);
    asked
      .then(
        async (s) => {
          const v = s.getVideoTracks()[0];
          if (!v || this.over || !this.w.screen) return (v?.stop(), this.now('screen', 'off'));
          v.contentHint = 'detail';
          const old = this.mine.screen;
          if (old) old.onended = null;
          // (stopped by the system's own button)
          v.onended = () => {
            this.mine.screen = null;
            this.t.picture(this.w.me, 'screen', null, true);
            this.now('screen', 'off');
            this.look();
          };
          v.onmute = v.onunmute = () => (this.sayMine(), this.look());
          v.addEventListener('configurationchange', () => (this.preview(v), this.sayMine()));
          this.mine.screen = v;
          this.preview(v);
          if (old && this.engine && this.sent.has('screen')) await this.engine.replace('screen', v).catch((e: unknown) => (console.warn('another screen', e), this.sent.delete('screen')));
          old?.stop();
          this.sayMine();
          this.look();
        },
        // (whoever closes that question without an answer has not refused anything, and a browser calls both the same. Only of the system it says so)
        (e: unknown) => this.mine.screen || this.now('screen', refusal(e) === 'denied' && /system/i.test(String(e)) ? 'denied' : 'off'),
      )
      .finally(() => (this.picks = false));
  }
  /** Whoever shows it sees it where the others do */
  private preview(v: Screen): void {
    this.t.picture(this.w.me, 'screen', v, true, shown(v).still);
  }
  private async shows(e: CallEngine, listens: boolean): Promise<void> {
    const v = this.mine.screen;
    if (!v || !this.w.screen || listens) {
      if (v || this.sent.has('screen')) {
        if (v) v.onended = null;
        await this.drop(e, 'screen');
        this.now('screen', 'off');
      }
      return;
    }
    if (!this.sent.has('screen') && e === this.engine) await this.send(e, { track: v, kind: 'screen', maxBitrate: SCREEN_BPS });
    this.now('screen', 'on');
  }
  /** Turned on once more after it was refused: asked for once more */
  retryMine(): void {
    if (this.mic === 'denied' || this.mic === 'none') this.mic = 'off';
    if (this.cam === 'denied' || this.cam === 'none') this.cam = 'off';
    this.look();
  }
  private now(k: 'mic', v: Call['mic']): void;
  private now(k: 'cam', v: Call['cam']): void;
  private now(k: 'screen', v: Call['screen']): void;
  private now(k: 'mic' | 'cam' | 'screen', v: string): void {
    if (this[k] === v) return;
    Object.assign(this, { [k]: v });
    this.sayMine();
  }
  private async send(e: CallEngine, i: PushItem): Promise<void> {
    const took = await e.publish([i]);
    if (e === this.engine) for (const k of took) this.sent.add(k);
    if (!took.length) throw new Error('not taken');
  }
  private async drop(e: CallEngine, kind: CallTrackKind): Promise<void> {
    this.mine[kind]?.stop();
    this.mine[kind] = null;
    if (kind !== 'audio') this.t.picture(this.w.me, kind, null, true);
    if (this.sent.delete(kind)) await e.unpublish(kind);
  }
  /** The pictures of which something can be seen, "<who>:screen" */
  private here: string[] = [];
  came(here: string[]): void {
    this.here = here;
    this.look();
  }
  /** What the others are shown about me: told when it is another than last time */
  private flags(): void {
    // (`watches`: of whose screen something is here, not only on its way, and has a place on the window, so that whoever shows it knows who sees it. `held`: nothing new comes of mine)
    const watches = [...this.pics.values()].filter((p) => p.kind === 'screen' && [this.shown, this.here].every((l) => l.includes(`${p.who}:screen`))).map((p) => p.who).sort();
    const now = { muted: this.mic !== 'on', deafened: this.w.deaf, video: this.sent.has('video'), screen: this.sent.has('screen'), held: this.sent.has('screen') && !!this.mine.screen?.muted, watches };
    const key = `${this.round} ${JSON.stringify(now)}`;
    if (key === this.told) return;
    this.told = key;
    request('PUT', this.at('sfu/media'), now).catch(() => {
      this.told = '';
    });
  }

  // ---------- the others ----------

  private arrives(key: string, who: string, kind: CallTrackKind, track: MediaStreamTrack | null): void {
    const v = this.voices.get(key);
    if (v) {
      this.levels.drop(key);
      v.el.srcObject = null;
      v.el.remove();
      this.voices.delete(key);
    }
    const p = this.pics.get(key);
    if (p) {
      this.pics.delete(key);
      this.t.picture(p.who, p.kind, null, false);
    }
    if (!track) return;
    if (kind !== 'audio') {
      this.pics.set(key, { who, kind });
      return this.t.picture(who, kind, track, false);
    }
    const el = document.createElement('audio');
    el.autoplay = true;
    el.muted = this.t.mute || this.w.deaf || this.w.hush.includes(who);
    el.srcObject = new MediaStream([track]);
    this.out(el);
    document.body.append(el);
    void el.play().catch((e: unknown) => console.warn('voice', e));
    this.voices.set(key, { who, el });
    this.levels.hear(key, who, track);
  }
}

/** A picture that is not looked at goes on coming for so long */
const UNSEEN_MS = 10_000;
/** The call there should be, and the one there is */
export class Calls {
  private now: Call | null = null;
  /** the last one that began here. One that is over is not begun again by whatever else the engine has to say meanwhile */
  private turn = 0;
  private mic = false;
  private cam = '';
  private screen = false;
  private swap = 0;
  constructor(private readonly t: Tools) {}
  /** when each picture was last seen: one that something lies over for a moment goes on coming, one that nobody looks at does not */
  private seen = new Map<string, number>();
  private again: ReturnType<typeof setTimeout> | undefined;
  private shown(panes: Pane[]): string[] {
    const now = Date.now();
    for (const p of panes) this.seen.set(`${p.who}:${p.kind}`, now);
    for (const [k, at] of this.seen) if (now - at > UNSEEN_MS) this.seen.delete(k);
    return [...this.seen.keys()];
  }
  want(w: Want): void {
    const shown = this.shown(w.panes);
    clearTimeout(this.again);
    if (shown.length > w.panes.length) this.again = setTimeout(() => this.want(w), UNSEEN_MS + 100);
    if (this.now && this.now.turn !== w.call?.turn) this.bye();
    if (!w.call) return;
    if (this.now) {
      if ((w.call.mic && !this.mic) || (w.call.cam && w.call.cam !== this.cam)) this.now.retryMine();
      this.now.want(w.call, shown);
      if (w.call.screen && (!this.screen || (w.call.swap ?? 0) !== this.swap)) this.now.share();
    } else if (w.call.turn !== this.turn) {
      this.turn = w.call.turn;
      const c: Call = new Call(w.call, shown, this.t, () => {
        if (this.now === c) this.now = null;
      });
      this.now = c;
    }
    this.mic = w.call.mic;
    this.cam = w.call.cam;
    this.screen = w.call.screen;
    this.swap = w.call.swap ?? 0;
  }
  came(here: string[]): void {
    this.now?.came(here);
  }
  anew(): void {
    this.now?.retryMine();
  }
  still(): void {
    this.now?.still();
  }
  /** Out of it: somebody wants to be, or the app is closing */
  bye(): void {
    this.now?.end(true);
    this.now = null;
  }
}
