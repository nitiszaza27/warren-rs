// A film or a song on the card of its address, for whoever pressed it (engine/core/src/app/alone.rs): the place's own player as it is, with its own controls, and nobody to be kept in time with.
// Only here because of a press; when the card is gone, so is this. Which players may lie here is decided twice: by our server, which makes the address, and by the list below.
import { SpPlayer, UgPlayer } from '../../../web/src/features/watch/media';
import type { Show, ShowSaid } from './wire';

type On = NonNullable<Show['on']>;
const PLAYERS = /^(?:www\.youtube-nocookie\.com|www\.tiktok\.com|player\.vimeo\.com|open\.spotify\.com|w\.soundcloud\.com|embed\.music\.apple\.com|www\.instagram\.com|www\.threads\.(?:com|net)|(?:player|clips)\.twitch\.tv)$/;
const px = (n: number) => `${Math.round(n * 100) / 100}px`;

/** The address of a player, begun because somebody pressed play. `mute`: for a trial nothing is heard, so what cannot be made silent does not begin by itself */
function begun(id: string, mute: boolean): URL | null {
  let u: URL;
  try {
    u = new URL(id.replaceAll('{parent}', location.hostname));
  } catch {
    return null;
  }
  if (u.protocol !== 'https:' || !PLAYERS.test(u.hostname)) return null;
  const q = u.searchParams;
  // (its `visual` player, as our server asks for it: in the other one a card this narrow has room for one letter of the title)
  if (u.hostname === 'w.soundcloud.com') q.set('auto_play', String(!mute));
  else if (u.hostname === 'open.spotify.com') q.set('utm_source', 'iframe-api');
  else if (mute && u.hostname === 'www.youtube-nocookie.com') q.set('mute', '1');
  else if (mute && q.has('autoplay')) q.set(u.hostname === 'player.vimeo.com' ? 'muted' : 'autoplay', u.hostname === 'player.vimeo.com' ? '1' : u.hostname.endsWith('twitch.tv') ? 'false' : '0');
  return u;
}

export class Alone {
  private box = document.createElement('div');
  private key = '';
  private frame: HTMLIFrameElement | null = null;
  private film: HTMLVideoElement | null = null;
  private song: UgPlayer | null = null;
  private spotify: SpPlayer | null = null;
  /** where the song was last told to be: a new word on it is a jump */
  private told = '';
  private is = '';

  constructor(
    root: HTMLElement,
    private readonly say: (s: ShowSaid) => void,
    private readonly mute: boolean,
  ) {
    this.box.style.cssText = 'position:absolute;overflow:hidden;background:#000;visibility:hidden';
    root.append(this.box);
  }

  want(w: Show): void {
    const s = w.on!;
    if (s.key !== this.key) this.make(s);
    this.lay(w);
    if (this.song) this.follow(this.song, s);
  }
  off(): void {
    if (!this.key) return;
    this.song?.destroy();
    this.spotify?.destroy();
    if (this.film) [this.film.onerror, this.film.onended] = [null, null];
    this.film?.pause();
    this.film?.removeAttribute('src');
    [this.song, this.spotify, this.film, this.frame, this.key, this.told, this.is] = [null, null, null, null, '', '', ''];
    this.box.replaceChildren();
    this.box.style.visibility = 'hidden';
  }
  how(): string | null {
    if (!this.key) return null;
    const f = this.film ?? this.song;
    return `alone: ${this.frame?.src ?? this.film?.src ?? 'a song'}, ${this.is}${f instanceof HTMLVideoElement ? ` at ${f.currentTime.toFixed(1)}` : f ? ` at ${f.now().toFixed(1)}` : ''}`;
  }

  private tell(is: 'loads' | 'plays' | 'waits' | 'broken'): void {
    if (this.is === is) return;
    this.is = is;
    this.say({ t: 'show', key: this.key, is });
  }
  private make(s: On): void {
    this.off();
    this.key = s.key;
    this.tell('loads');
    if (s.src === 'ug') return void (this.song = new UgPlayer(s.id, s.pos, (what) => this.heard(what)));
    const box = 'border:0;position:absolute;left:0;top:0;width:100%;height:100%';
    if (s.src === 'film' || s.src === 'gif') {
      const v = (this.film = document.createElement('video'));
      v.style.cssText = `${box};object-fit:contain;background:#000`;
      [v.playsInline, v.controls, v.loop, v.muted] = [true, s.src === 'film', s.src === 'gif', this.mute || s.src === 'gif'];
      v.onplaying = () => this.tell('plays');
      v.onerror = () => this.tell('broken');
      v.onended = () => this.say({ t: 'show', key: s.key, do: 'ended' });
      v.src = s.id;
      this.box.replaceChildren(v);
      // (a browser that wants another press shows its own controls for it)
      return void v.play().catch(() => this.film === v && !v.error && this.tell('plays'));
    }
    const u = begun(s.id, this.mute);
    if (!u) return this.tell('broken');
    const f = (this.frame = document.createElement('iframe'));
    f.allow = 'autoplay; clipboard-write; encrypted-media; fullscreen; picture-in-picture';
    f.referrerPolicy = 'strict-origin-when-cross-origin';
    f.style.cssText = box;
    f.onload = () => this.frame === f && this.tell('plays');
    // Spotify begins only when it is told to
    if (u.hostname === 'open.spotify.com' && !this.mute) {
      const p = (this.spotify = new SpPlayer(f, s.id, 0, (what) => what === 'ready' && this.spotify === p && p.play()));
    }
    f.src = u.href;
    this.box.replaceChildren(f);
  }
  private lay(w: Show): void {
    const [r, cut] = [w.at, w.cut ?? w.at];
    if (!r || !cut || this.song) return void (this.box.style.visibility = 'hidden');
    const [x, y, wide, high] = r;
    const [cx, cy, cw, ch] = cut;
    const off = [cy - y, x + wide - cx - cw, y + high - cy - ch, cx - x].map((n) => px(Math.max(0, n))).join(' ');
    Object.assign(this.box.style, { visibility: 'visible', left: px(x), top: px(y), width: px(wide), height: px(high), borderRadius: px(w.round), clipPath: `inset(${off})` });
  }

  // ---------- a song of UG COLDTER: the app paints its controls, so it says here what they were set to

  private follow(p: UgPlayer, s: On): void {
    if (this.mute) p.mute(true);
    const told = `${s.status} ${s.pos} ${s.at}`;
    if (told === this.told) return;
    const first = this.told === '';
    this.told = told;
    if (!first && Math.abs(p.now() - s.pos) > 1.5) p.seek(s.pos);
    if (s.status === 'playing') p.play();
    else p.pause();
  }
  private heard(what: 'ready' | 'state' | 'error' | 'info'): void {
    const p = this.song;
    if (!p) return;
    if (what === 'error') return this.tell('broken');
    if (what === 'info') return void (p.duration > 0 && this.say({ t: 'show', key: this.key, do: 'duration', d: p.duration }));
    if (what !== 'state') return;
    // (YouTube's numbers for how a player does: 0 over, 1 plays, 2 stands, 3 loads)
    if (p.state === 0) this.say({ t: 'show', key: this.key, do: 'ended' });
    else if (p.state === 1) {
      this.tell('plays');
      // it began later than it was pressed: the line under it starts from here
      this.say({ t: 'show', key: this.key, do: 'play', pos: p.now() });
    } else if (p.state === 3) this.tell('loads');
  }
}
