// The browser everybody in a conversation looks at together (docs/portal.md, "Round 36"): it runs on Warren's own server, its picture and sound come through a room on the media server beside it, and what
// people do to it goes back the same way. Everybody in it is a guest; nobody's own machine is the browser. The engine asks our server for the pass, lays the picture and paints all that stands round it;
// this carries the picture, the sound, and what is said both ways. The old website does the same in web/src/features/portal/cloud.svelte.ts.
import { DisconnectReason, LogLevel, Room, RoomEvent, Track, setLogLevel, type RemoteParticipant, type RemoteTrack } from 'livekit-client';
import { CLOUD, type HostCursors, type HostMsg } from '$shared/portal';
import type { Point } from './pics';
import type { Say, TabWant } from './wire';

setLogLevel(LogLevel.warn);
const CONNECT = { websocketTimeout: 6_000, peerConnectionTimeout: 10_000, maxRetries: 1 };
const [enc, dec] = [new TextEncoder(), new TextDecoder()];

export interface TabTools {
  say: Say;
  picture: (track: MediaStreamTrack | null) => void;
  /** where the others point */
  hands: (all: Point[]) => void;
  mute: boolean;
}
export class Tab {
  private room: Room | null = null;
  private sound = new Map<RemoteTrack, HTMLAudioElement>();
  private is = '';
  private over = false;
  private live = false;
  /** what was said last is on its way */
  private last: Promise<void> = Promise.resolve();
  private tries = 0;
  private count = 0;
  private at: HostCursors['c'] = [];
  private timers = new Map<string, ReturnType<typeof setTimeout>>();

  constructor(private w: TabWant, private readonly t: TabTools) {
    void this.begin();
  }
  get turn(): number {
    return this.w.turn;
  }
  want(w: TabWant): void {
    this.w = w;
    for (const el of this.sound.values()) this.loud(el);
    this.point();
  }
  private loud(el: HTMLAudioElement): void {
    el.muted = this.t.mute || this.w.vol === 0;
    el.volume = Math.min(1, Math.max(0, this.w.vol / 100));
  }
  private tell(is: 'coming' | 'on' | 'again' | 'off', why?: string): void {
    if (this.is === is && !why) return;
    this.is = is;
    this.t.say({ t: 'tab', turn: this.w.turn, is, ...(why ? { why } : {}) });
  }
  private in(name: string, ms: number, f: () => void): void {
    clearTimeout(this.timers.get(name));
    this.timers.set(name, setTimeout(f, ms));
  }
  private not(name: string): void {
    clearTimeout(this.timers.get(name));
    this.timers.delete(name);
  }

  private async begin(): Promise<void> {
    this.tell('coming');
    if (this.w.open && this.w.ticket) {
      const no = await this.knock(this.w.open, this.w.ticket);
      if (this.over) return;
      if (no) return this.end(no);
    }
    void this.connect();
  }
  /** Whoever opens one hands their ticket in at the server's door. '' = one is starting; else the server's no */
  private async knock(at: string, ticket: string): Promise<string> {
    try {
      // (plain text: the browser sends it without asking first whether it may, one way there and back less)
      const r = await fetch(at, { method: 'POST', headers: { 'Content-Type': 'text/plain' }, body: ticket, credentials: 'omit' });
      const said = (await r.json().catch(() => null)) as { ok?: boolean; error?: string } | null;
      return said?.ok ? '' : said?.error === 'full' || said?.error === 'one' ? said.error : 'failed';
    } catch {
      return 'far';
    }
  }
  private async connect(): Promise<void> {
    this.drop();
    const room = (this.room = new Room({ adaptiveStream: false, dynacast: true }));
    const mine = () => this.room === room && !this.over;
    const browser = (who?: RemoteParticipant) => who?.identity === CLOUD.identity;
    room
      .on(RoomEvent.TrackSubscribed, (track: RemoteTrack, _pub, who) => {
        if (!mine() || !browser(who)) return;
        try {
          // as little waiting as the net allows: this is something people press on
          (track.receiver as (RTCRtpReceiver & { jitterBufferTarget?: number }) | undefined)!.jitterBufferTarget = 0;
        } catch {
          /* an older browser */
        }
        if (track.kind === Track.Kind.Video) return this.t.picture(track.mediaStreamTrack);
        const el = document.createElement('audio');
        el.autoplay = true;
        el.srcObject = new MediaStream([track.mediaStreamTrack]);
        this.loud(el);
        document.body.append(el);
        void el.play().catch(() => {});
        this.sound.set(track, el);
      })
      .on(RoomEvent.TrackUnsubscribed, (track: RemoteTrack) => {
        if (track.kind === Track.Kind.Video && mine()) this.t.picture(null);
        this.sound.get(track)?.remove();
        this.sound.delete(track);
      })
      .on(RoomEvent.DataReceived, (bytes, who, _kind, topic) => mine() && browser(who) && this.heard(topic === 'ptr', dec.decode(bytes)))
      .on(RoomEvent.ParticipantConnected, (who) => {
        if (!mine() || !browser(who)) return;
        this.not('gone');
        this.greet();
      })
      .on(RoomEvent.ParticipantDisconnected, (who) => {
        // its own line broke: it is back within a few seconds, or says goodbye
        if (!mine() || !browser(who) || this.timers.has('gone')) return;
        this.live = false;
        this.tell('again');
        this.in('gone', 15_000, () => this.end('lost'));
      })
      .on(RoomEvent.Reconnecting, () => mine() && this.live && this.tell('again'))
      .on(RoomEvent.Reconnected, () => mine() && this.live && this.tell('on'))
      .on(RoomEvent.Disconnected, (why) => {
        if (!mine()) return;
        // (you came to it on another machine)
        if (why === DisconnectReason.DUPLICATE_IDENTITY) return this.end('replaced');
        this.retry();
      });
    try {
      await room.connect(this.w.url, this.w.token, { autoSubscribe: true, ...CONNECT });
    } catch (e) {
      console.warn('tab', e);
      if (mine()) this.retry();
      return;
    }
    if (!mine()) return void room.disconnect();
    this.greet();
    // (a new one takes a few seconds to start. One that is said to be open is there already, or somebody opened it this moment)
    this.in('hello', this.w.open ? 30_000 : 15_000, () => this.live || this.end('lost'));
  }
  /** "Tell me how it is", until the answer is there: the room hands over what somebody says before it has said who they are, and what nobody says is not believed */
  private greet(): void {
    if (this.over || this.live) return;
    if (this.room?.state === 'connected' && this.room.remoteParticipants.has(CLOUD.identity)) this.send({ t: 'hi' });
    this.in('greet', 700, () => this.greet());
  }
  private retry(): void {
    if (this.over) return;
    this.live = false;
    if (++this.tries > 3) return this.end('far');
    this.tell('again');
    this.in('retry', 900 * this.tries, () => void this.connect());
  }

  private heard(moves: boolean, text: string): void {
    let m: HostMsg | HostCursors;
    try {
      m = JSON.parse(text) as HostMsg | HostCursors;
    } catch {
      return;
    }
    if (moves) {
      if (m.t !== 'c' || !Array.isArray(m.c)) return;
      this.at = m.c;
      return this.point();
    }
    if (m.t === 's' && m.s?.v === 1) {
      this.t.say({ t: 'tab', turn: this.w.turn, state: m.s });
      if (this.live || this.timers.has('gone')) return;
      this.live = true;
      this.tries = 0;
      this.tell('on');
    } else if (m.t === 'no') this.t.say({ t: 'tab', turn: this.w.turn, no: m.why });
    else if (m.t === 'clip' && typeof m.text === 'string') this.t.say({ t: 'tab', turn: this.w.turn, clip: m.text });
    else if (m.t === 'bye') this.end(m.why);
  }
  /** the others' pointers, as far as it is known whose they are (my own is the one I see) */
  private point(): void {
    this.t.hands(this.at.flatMap(([n, x, y]) => {
      const who = this.w.who?.find((w) => w.n === n);
      return who && x >= 0 && x <= 1 && y >= 0 && y <= 1 ? [{ ...who, x, y }] : [];
    }));
  }
  /** what somebody does to the page, in the order they did it */
  hand(m: { t: string }): void {
    if (!this.live) return;
    const p = m.t === 'p';
    this.send(p || m.t === 'm' || m.t === 'w' ? { ...m, q: ++this.count } : m, p);
  }
  private send(m: object, may = false): void {
    if (this.room?.state !== 'connected') return;
    this.last = this.room.localParticipant.publishData(enc.encode(JSON.stringify(m)), { reliable: !may, topic: may ? 'ptr' : 'ctl', destinationIdentities: [CLOUD.identity] }).catch(() => {});
  }

  private drop(): void {
    for (const t of this.timers.values()) clearTimeout(t);
    this.timers.clear();
    const room = this.room;
    this.room = null;
    for (const el of this.sound.values()) {
      el.srcObject = null;
      el.remove();
    }
    this.sound.clear();
    this.t.picture(null);
    this.at = [];
    this.t.hands([]);
    // (the last word has to have left before the line goes: that it is over for everybody would else be known only when the browser itself finds nobody in it, most of a minute later)
    const gone = () => setTimeout(() => void room?.disconnect(), this.over ? 300 : 0);
    if (room) void Promise.race([this.last, new Promise((r) => setTimeout(r, 1500))]).then(gone);
  }
  /** it is over, and not because you left */
  private end(why: string): void {
    if (this.over) return;
    this.tell('off', why);
    this.bye();
  }
  bye(): void {
    this.over = true;
    this.drop();
  }
}
