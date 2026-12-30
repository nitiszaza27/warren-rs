// Round 15 — Watch together. A YouTube video (or a queue of them) that everyone in a conversation plays at the same
// moment: one presses play, it plays for all; one pauses, it pauses for all; a skip moves everyone.
//
// How the time stays shared: the state never says "it is at 61.2 s now". It says "it was at `pos` seconds at the
// server's clock `at`, and it is playing (or not)". Every client works out where the video should be with its own
// estimate of the server clock (watchPos) and nudges its player there. A start or a resume puts `at` a moment in the
// future, so the event reaches everyone BEFORE the moment it describes and they all start together — the 3-2-1 after
// everyone locked in is that same trick with a longer lead.
//
// Round 53 — nobody waits for the server, and everybody only for each other:
//   · whoever presses says when, by the server's clock (`at` in play / pause / seek). Their own player is told in the same moment, and the server takes that moment over instead of choosing one of its own, so
//     nothing is put right at theirs afterwards. How far ahead it lies is what the slowest of the others needs (`need`, which every player says of itself); for somebody alone it is now;
//   · something new begins when everybody's player has it (`gathers`, `ready`), and not after so many seconds: `at` is then only the last moment it is waited for;
//   · what was pressed while something else had just happened (`rev`) does not undo that: two who press at once end in one state.
//
// Lock in: starting a watch opens a lobby. The video waits until everyone in the conversation has locked in (or
// someone who has presses Start now); then it plays for all.
//
// This file is pure (no I/O): the types, link parsing, the position maths and the whole state machine
// (reduceWatch / sweepWatch). The server's WatchDO keeps the record and tells people; the DEV fixtures backend runs
// the same machine in the page.
//
// Round 21 — listen together. The same session plays songs too: every entry says which app it comes from (`src`):
// YouTube (watch), SoundCloud, Spotify or UG COLDTER (listen). One session plays ONE app: up next only takes that
// app's links, and putting on another app's song switches the whole session (up next is cleared). SoundCloud's
// terms forbid "any playback experience which aggregates and streams User Content with content from other services"
// and Spotify's widget terms forbid integrating with other streaming services — a mixed queue would be exactly that.
// Each person plays the song from the app's own player in their own browser (their own stream, their own account);
// Warren only keeps everyone's players on the same clock.
import type { PortalRes } from './portal';
import type { ID, UserLite } from './types';

export type WatchStatus = 'lobby' | 'playing' | 'paused' | 'ended';

/** what the last change was — the player shows "Ravyn paused" for a moment */
export type WatchOpName =
  | 'start'
  | 'lock'
  | 'go'
  | 'play'
  | 'pause'
  | 'seek'
  | 'video'
  | 'queue'
  | 'next'
  | 'join'
  | 'leave'
  | 'remove'
  /** a switch (Play now / Skip) taken back before it started */
  | 'undo';

/** how a viewer hears it — everyone sees everyone's (round 15, second pass) */
export interface WatchPeer {
  muted: boolean;
  /** 0..100 */
  vol: number;
  /** their player is loading / stuck (an ad, a slow connection) */
  loading: boolean;
  /** round 53: the entry their player has loaded and could begin at once (its key) */
  ready?: string;
  /** …and how many ms go by from the server saying "go" until it is heard there: their line, and how long their player takes to begin */
  need?: number;
}

/** which app an entry plays from. Absent on records from before round 21 = YouTube. */
export type WatchSrc = 'yt' | 'sc' | 'sp' | 'ug';
export const SRCS: readonly WatchSrc[] = ['yt', 'sc', 'sp', 'ug'];
export const SRC_NAME: Record<WatchSrc, string> = { yt: 'YouTube', sc: 'SoundCloud', sp: 'Spotify', ug: 'UG COLDTER' };
export const srcOf = (v: { src?: WatchSrc | null } | null | undefined): WatchSrc => v?.src ?? 'yt';
/** a song (listen together) rather than a video (watch together) */
export const isListen = (v: { src?: WatchSrc | null } | null | undefined): boolean => srcOf(v) !== 'yt';

export interface WatchVideo {
  /** this entry (the same video queued twice is two entries) */
  key: string;
  /** the app's id: YouTube video id · SoundCloud track number · Spotify track id · UG track id */
  id: string;
  title: string;
  /** the YouTube channel / the artist */
  by: string | null;
  /** seconds; null until someone's player knows it */
  duration: number | null;
  addedBy: ID;
  /** round 21: the app (absent = YouTube) */
  src?: WatchSrc;
  /** round 21: cover art (through Warren's picture proxy) — songs */
  art?: string | null;
  /** round 21: the song's page on its app (SoundCloud has no page address in its track number) */
  link?: string | null;
}

export interface WatchState {
  channelId: ID;
  /** this watch (a new one after everyone left) */
  id: string;
  /** who started it */
  hostId: ID;
  video: WatchVideo;
  /** up next, in order */
  queue: WatchVideo[];
  status: WatchStatus;
  /** seconds into the video at server time `at` */
  pos: number;
  /** server ms. Playing: the video is at pos + (now - at) / 1000 once now ≥ at; before that it waits at pos */
  at: number;
  /** locked in (lobby), watching (after) — in the order they came */
  viewers: ID[];
  /** +1 on every change; a client keeps the highest it has seen */
  rev: number;
  /** who made the last change (null = the watch itself: the next video came up) */
  by: ID | null;
  op: WatchOpName | null;
  startedAt: number;
  /** viewer → how they hear it (absent until their player says) */
  peers: Record<ID, WatchPeer>;
  /** somebody just put something on / skipped: what was on before, while it can still be taken back (until `at`) */
  undo: { title: string; /** round 53: server ms. It plays already by then, more often than not */ until: number } | null;
  /** round 53: something new is on, and it waits until everybody's player has it: at the latest until `at` */
  gathers?: boolean;
  /** round 47: in a talk of a crew. It begins at once (nobody waits for 2,000 people), and whoever wants to comes */
  crewId?: ID;
  /** …who is at it: an app does not know everybody in a crew */
  people?: UserLite[];
}

export interface Pressed {
  at?: number;
  rev?: number;
  key?: string;
}
export type WatchBody =
  /** open a lobby with this link (someone already watching here: put it on now) */
  | { op: 'start'; url: string }
  /** put a link on now, or add it to the queue */
  | { op: 'video'; url: string; mode: 'now' | 'queue' }
  /** lobby: lock in. After the start: join */
  | { op: 'lock' }
  /** lobby: start now, without waiting for everyone */
  | { op: 'go' }
  /** round 53, for these three: `at`: the moment it was meant for, by the server's clock (whoever pressed has it so already); `rev`: the newest change they had heard of; `key`: what was on for them */
  | ({ op: 'play'; pos?: number } & Pressed)
  | ({ op: 'pause'; pos?: number } & Pressed)
  | ({ op: 'seek'; pos: number } & Pressed)
  /** the next one in the queue (none: the watch ends). `key` (round 53): what was on for whoever pressed: two who skip the same one at once skip one */
  | { op: 'next'; key?: string }
  /** my player reached the end of entry `key` (everyone's does — only the first counts) */
  | { op: 'ended'; key: string }
  | { op: 'remove'; key: string }
  /** my player knows how long entry `key` is */
  | { op: 'duration'; key: string; d: number }
  /** stop watching (the last one out ends it) */
  | { op: 'leave' }
  /** stop it for everyone */
  | { op: 'end' }
  /** still here (every WATCH.heartbeatMs while my player is open) */
  | { op: 'here' }
  /** how I hear it (mute / volume / my player is loading) — shown to the others. Round 53: what my player has loaded and how long it needs (WatchPeer); `at`: I am alone, and it began then */
  | { op: 'me'; muted?: boolean; vol?: number; loading?: boolean; ready?: string; need?: number; at?: number }
  /** take back the switch that is counting down (the video that was on comes back where it was) */
  | { op: 'undo' };

export type WatchOp = WatchBody['op'];

/** GET / POST /channels/:id/watch. `now` = server clock (the client times the request to read its offset). */
export interface WatchRes {
  state: WatchState | null;
  now: number;
  /** POST: am I one of the viewers after this */
  inside?: boolean;
  /** round 49, GET: the browser that is open here (null: none is), and whether one could be opened: both are asked for when somebody comes to a conversation */
  web?: PortalRes;
}

/** a video / song the server looked up (YouTube / SoundCloud / Spotify oEmbed, UG's own API) */
export interface FoundVideo {
  id: string;
  title: string;
  by: string | null;
  /** start position from the link's t= */
  start: number;
  /** round 21 (absent = YouTube) */
  src?: WatchSrc;
  art?: string | null;
  link?: string | null;
  /** seconds, when the app says (UG does) */
  duration?: number | null;
}

/** a video for the picker's shelves: watched here, lately in my other chats, sent in this chat, search results */
export interface ShelfVideo {
  id: string;
  title: string;
  by: string | null;
  /** round 21 (absent = YouTube) */
  src?: WatchSrc;
  art?: string | null;
  link?: string | null;
  duration?: number | null;
  /** who put it on (history) / sent it (chat links) */
  who?: ID | null;
  /** when (ms) */
  at?: number;
  /** watched in this other conversation */
  channelId?: ID;
  /** how many times it was put on here */
  times?: number;
}

/** GET /channels/:id/watch/shelf */
export interface WatchShelf {
  here: ShelfVideo[];
  lately: ShelfVideo[];
  /** the ids asked for (links sent in the chat), with their titles */
  sent: ShelfVideo[];
  /** this server can search YouTube (a YOUTUBE_API_KEY is set) */
  search: boolean;
}

/** GET /listen/ug — UG COLDTER's songs for the listen picker: hot right now + just out, or (q) what the words find */
export interface UgShelf {
  hot: ShelfVideo[];
  fresh: ShelfVideo[];
  results: ShelfVideo[];
}

export const WATCH = {
  /** round 53: something new is on: so long everybody's player is waited for, and not a moment longer than they need. (It was a countdown of 3 s, 2 s for the next one, 4 s for one somebody picked: too long for
   *  a song that was there after half a second, too short for a video on a phone) */
  gatherMs: 4000,
  /** somebody put something on / skipped: so long it is offered to take that back (whether it plays already or not) */
  pickMs: 4000,
  /** play: the moment everyone starts, a little after the press (long enough to reach everyone first). Round 53: every player says how long that is for it (WatchPeer.need); this is for one that does not */
  leadMs: 450,
  /** …and nobody is waited for longer than this: whoever is further away comes in where everybody is by then */
  leadMax: 1200,
  /** a moment somebody names lies no further back than this: their line stood still for a while */
  pastMax: 5000,
  /** whoever was not heard of for so long is not waited for (a "here" comes every 20 s) */
  presentMs: 45_000,
  queueMax: 25,
  heartbeatMs: 20_000,
  /** a viewer who has not said "here" for this long is gone — generous: a tab in the background may only wake its
   *  timers once a minute (Chrome's intensive throttling), and that must not throw a listener out */
  staleMs: 150_000,
  /** seconds a player may be off before it JUMPS (smaller drifts are played away a touch faster / slower). Each
   *  player has its own (features/watch: YouTube 0.8 since round 27) — this is the default */
  driftS: 0.8,
  titleMax: 200,
} as const;

/** so many at one screen in a crew */
export const CREW_WATCHERS = 50;
/** …and only the app comes there, whose clock does not fall asleep in a tab: whoever has closed it is gone after three missed "here"s, and not still sitting there for minutes */
export const CREW_STALE = 65_000;
export const staleOf = (w: { crewId?: ID }): number => (w.crewId ? CREW_STALE : WATCH.staleMs);

/** what somebody may do who only watches along (a talk of a crew where they may not write) */
export const GUEST_OPS: readonly WatchOp[] = ['lock', 'leave', 'here', 'me', 'ended'];
/** round 53: what goes over the line that is open already (events.ts, WATCH). The others need something looked up, or somebody asked */
export const LINE_OPS: readonly WatchOp[] = ['go', 'play', 'pause', 'seek', 'next', 'ended', 'remove', 'duration', 'leave', 'me', 'undo'];
const OPS: readonly WatchOp[] = ['start', 'video', 'lock', 'go', 'play', 'pause', 'seek', 'next', 'ended', 'remove', 'duration', 'leave', 'end', 'here', 'me', 'undo'];

// ---------- links

const HOSTS = new Set(['youtube.com', 'www.youtube.com', 'm.youtube.com', 'music.youtube.com', 'youtu.be', 'www.youtube-nocookie.com', 'youtube-nocookie.com']);
const VID = /^[A-Za-z0-9_-]{11}$/;

/** "90", "90s", "1m30s", "1h2m3s" → seconds */
function readTime(v: string | null): number {
  if (!v) return 0;
  if (/^\d+(\.\d+)?s?$/.test(v)) return Math.floor(parseFloat(v));
  const m = /^(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s)?$/.exec(v);
  return m && m[0] ? (+(m[1] ?? 0) * 3600 + +(m[2] ?? 0) * 60 + +(m[3] ?? 0)) : 0;
}

/** A YouTube link (watch, youtu.be, shorts, embed, live, music) or a bare video id → the id and its t= start. */
export function parseYouTube(input: string): { id: string; start: number } | null {
  const s = input.trim();
  if (VID.test(s)) return { id: s, start: 0 };
  let u: URL;
  try {
    u = new URL(/^https?:\/\//i.test(s) ? s : `https://${s}`);
  } catch {
    return null;
  }
  if (!HOSTS.has(u.hostname.toLowerCase())) return null;
  const parts = u.pathname.split('/').filter(Boolean);
  let id: string | null = null;
  if (u.hostname.toLowerCase() === 'youtu.be') id = parts[0] ?? null;
  else if (parts[0] === 'watch') id = u.searchParams.get('v');
  else if (parts[0] && ['shorts', 'embed', 'live', 'v', 'e'].includes(parts[0])) id = parts[1] ?? null;
  if (!id || !VID.test(id)) return null;
  return { id, start: readTime(u.searchParams.get('t') ?? u.searchParams.get('start')) };
}

/** every YouTube link in a text, in order, without repeats (the picker's "from this chat") */
export function youTubeLinks(text: string): string[] {
  const out: string[] = [];
  for (const m of text.matchAll(/https?:\/\/[^\s<>"'\]]+/g)) {
    const p = parseYouTube(m[0]);
    if (p && !out.includes(p.id)) out.push(p.id);
  }
  return out;
}

export const ytThumb = (id: string): string => `https://i.ytimg.com/vi/${id}/mqdefault.jpg`;
export const ytLink = (id: string, t = 0): string => `https://www.youtube.com/watch?v=${id}${t >= 1 ? `&t=${Math.floor(t)}s` : ''}`;

// ---------- round 21: song links (SoundCloud, Spotify, UG COLDTER)

/** UG COLDTER — Warren's sister app (the Thai underground scene's music). Its songs play straight from its stream. */
export const UG = { origin: 'https://ug.coldter.com', name: 'UG COLDTER' } as const;
export const ugStream = (id: string): string => `${UG.origin}/api/tracks/${encodeURIComponent(id)}/stream`;
export const ugLink = (id: string): string => `${UG.origin}/track/${encodeURIComponent(id)}`;
export const spLink = (id: string): string => `https://open.spotify.com/track/${id}`;

/** What a pasted song link points at (shape only — the server looks it up). `short`: a short link to follow first. */
export type SongLink =
  | { src: 'sc'; url: string }
  | { src: 'sc'; short: string }
  | { src: 'sp'; id: string }
  | { src: 'sp'; short: string }
  | { src: 'ug'; id: string };

/** a link to something that is not one song (a playlist, an album, an artist, a podcast) — said back in words */
export type NotSong = { notSong: string };

const SC_HOST = /^(?:www\.|m\.)?soundcloud\.com$/i;
const SC_RESERVED = new Set(['discover', 'search', 'stream', 'you', 'upload', 'pages', 'settings', 'charts', 'feed', 'messages', 'notifications', 'people', 'tags', 'terms-of-use', 'mobile', 'pro', 'popular', 'signin', 'logout']);
const SP_ID = /^[A-Za-z0-9]{22}$/;
const UG_ID = /^[A-Za-z0-9_-]{4,64}$/;

function asUrl(s: string): URL | null {
  try {
    return new URL(/^https?:\/\//i.test(s) ? s : `https://${s}`);
  } catch {
    return null;
  }
}

/** A SoundCloud / Spotify / UG link to one song → what to look up; a link to a playlist / album → NotSong; else null. */
export function parseSong(input: string): SongLink | NotSong | null {
  const s = input.trim();
  const uri = /^spotify:(track|album|playlist|artist|episode|show):([A-Za-z0-9]{22})$/i.exec(s);
  if (uri) return uri[1]!.toLowerCase() === 'track' ? { src: 'sp', id: uri[2]! } : { notSong: 'Spotify' };
  if (!/[./]/.test(s) || /\s/.test(s)) return null;
  const u = asUrl(s);
  if (!u) return null;
  const host = u.hostname.toLowerCase();
  const parts = u.pathname.split('/').filter(Boolean);
  if (host === 'on.soundcloud.com' && parts[0]) return { src: 'sc', short: `https://on.soundcloud.com/${parts[0]}` };
  if (SC_HOST.test(host)) {
    if (parts.length < 2 || SC_RESERVED.has(parts[0]!.toLowerCase())) return null;
    if (parts[1] === 'sets' || ['likes', 'reposts', 'tracks', 'albums', 'popular-tracks', 'followers', 'following', 'comments'].includes(parts[1]!)) return { notSong: 'SoundCloud' };
    return { src: 'sc', url: `https://soundcloud.com/${parts[0]}/${parts[1]}` };
  }
  if (host === 'spotify.link' || host === 'spotify.app.link') return parts[0] ? { src: 'sp', short: `https://${host}/${parts[0]}` } : null;
  if (host === 'open.spotify.com' || host === 'play.spotify.com') {
    const p = parts[0]?.startsWith('intl-') ? parts.slice(1) : parts;
    const q = p[0] === 'embed' ? p.slice(1) : p;
    if (q[0] === 'track' && q[1] && SP_ID.test(q[1])) return { src: 'sp', id: q[1] };
    return ['album', 'playlist', 'artist', 'episode', 'show'].includes(q[0] ?? '') ? { notSong: 'Spotify' } : null;
  }
  if (host === 'ug.coldter.com' || host === 'www.ug.coldter.com') {
    if (parts[0] === 'track' && parts[1] && UG_ID.test(parts[1])) return { src: 'ug', id: parts[1] };
    return ['album', 'playlist', 'mix', 'profile'].includes(parts[0] ?? '') ? { notSong: UG.name } : null;
  }
  return null;
}

/** every song link in a text (the listen picker's "sent in this chat"), in order, once each */
export function songLinks(text: string): string[] {
  const out: string[] = [];
  for (const m of text.matchAll(/(?:https?:\/\/[^\s<>"'\]]+|spotify:track:[A-Za-z0-9]{22})/g)) {
    const p = parseSong(m[0]);
    if (p && !('notSong' in p) && !out.includes(m[0])) out.push(m[0]);
  }
  return out;
}

/** the entry's page on its own app (the cards' "Open on …") */
export function pageLink(v: { src?: WatchSrc | null; id: string; link?: string | null }): string {
  switch (srcOf(v)) {
    case 'yt':
      return ytLink(v.id);
    case 'sp':
      return spLink(v.id);
    case 'ug':
      return ugLink(v.id);
    case 'sc':
      return v.link ?? `https://soundcloud.com`;
  }
}

/** a picture for the entry: YouTube's still, or the song's cover */
export const artOf = (v: { src?: WatchSrc | null; id: string; art?: string | null }): string | null => (isListen(v) ? (v.art ?? null) : ytThumb(v.id));

/** 61 → "1:01", 3725 → "1:02:05" */
export function clock(sec: number): string {
  const t = Math.max(0, Math.floor(sec));
  const h = Math.floor(t / 3600);
  const m = Math.floor((t % 3600) / 60);
  const s = String(t % 60).padStart(2, '0');
  return h ? `${h}:${String(m).padStart(2, '0')}:${s}` : `${m}:${s}`;
}

// ---------- time

/** where the video should be at server time `now` (seconds) */
export function watchPos(s: Pick<WatchState, 'status' | 'pos' | 'at' | 'video'>, now: number): number {
  let p = s.pos;
  if (s.status === 'playing' && now > s.at) p += (now - s.at) / 1000;
  const d = s.video.duration;
  return d ? Math.min(p, d) : p;
}

// ---------- the machine

/** what the server keeps: the state everyone sees + who is still around */
export interface WatchRecord extends WatchState {
  /** viewer → last time they said anything (ms) */
  seen: Record<ID, number>;
  /** the conversation's members at the last change (alarm-driven changes are told to them) */
  memberIds: ID[];
  /** what was on before the switch somebody just made (Play now / Skip by a person) — `undo` brings it back */
  prev?: { video: WatchVideo; pos: number; status: WatchStatus; /** when that was */ at: number } | null;
  /** round 53: the change (`rev`) that last moved it, and whose that was */
  moved?: { rev: number; by: ID | null };
  /** round 53: those who only watch along, as they were when they came or last said "here" */
  guests?: ID[];
}

export type WatchResult =
  | {
      ok: true;
      /** null = no watch (any more) */
      rec: WatchRecord | null;
      /** tell everyone */
      changed: boolean;
      /** a new watch: the chat gets its card */
      created?: boolean;
      inside: boolean;
    }
  | { ok: false; status: 400 | 403 | 404 | 409; code: string; message: string };

export interface WatchAction {
  channelId: ID;
  userId: ID;
  memberIds: ID[];
  body: WatchBody;
  /** start / video: the link, looked up */
  found?: FoundVideo;
  now: number;
  newId: () => string;
  /** round 47: the crew this talk belongs to */
  crewId?: ID;
  /** …and this person may not write there: they watch along */
  guest?: boolean;
}

export function publicWatch(r: WatchRecord): WatchState {
  const { seen: _s, memberIds: _m, prev, moved: _v, guests: _g, ...s } = r;
  const peers: Record<ID, WatchPeer> = {};
  for (const id of s.viewers) if (s.peers?.[id]) peers[id] = { ...s.peers[id]! };
  return {
    ...s,
    viewers: [...s.viewers],
    queue: s.queue.map((q) => ({ ...q })),
    video: { ...s.video },
    peers,
    undo: prev && s.status === 'playing' ? { title: prev.video.title, until: prev.at + WATCH.pickMs } : null,
  };
}

/** Is this a well-formed body? (shape only; the machine decides what it does) */
export function readWatchBody(raw: unknown): WatchBody | null {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const b = raw as Record<string, unknown>;
  const op = b.op as WatchOp;
  if (!OPS.includes(op)) return null;
  const num = (v: unknown) => typeof v === 'number' && Number.isFinite(v);
  const key = (v: unknown) => typeof v === 'string' && v.length > 0 && v.length <= 64;
  // (what is not as it should be about the moment is left out, and the server chooses one)
  const pressed = (): Pressed => ({ ...(num(b.at) ? { at: Math.round(b.at as number) } : {}), ...(num(b.rev) ? { rev: b.rev as number } : {}), ...(key(b.key) ? { key: b.key as string } : {}) });
  switch (op) {
    case 'start':
      return typeof b.url === 'string' && b.url.length <= 500 ? { op, url: b.url } : null;
    case 'video':
      return typeof b.url === 'string' && b.url.length <= 500 && (b.mode === 'now' || b.mode === 'queue') ? { op, url: b.url, mode: b.mode } : null;
    case 'play':
    case 'pause':
      return b.pos === undefined ? { op, ...pressed() } : num(b.pos) ? { op, pos: b.pos as number, ...pressed() } : null;
    case 'seek':
      return num(b.pos) ? { op, pos: b.pos as number, ...pressed() } : null;
    case 'next':
      return key(b.key) ? { op, key: b.key as string } : { op };
    case 'ended':
    case 'remove':
      return key(b.key) ? { op, key: b.key as string } : null;
    case 'duration':
      return key(b.key) && num(b.d) ? { op, key: b.key as string, d: b.d as number } : null;
    case 'me': {
      const out: Extract<WatchBody, { op: 'me' }> = { op };
      if (b.muted !== undefined) {
        if (typeof b.muted !== 'boolean') return null;
        out.muted = b.muted;
      }
      if (b.loading !== undefined) {
        if (typeof b.loading !== 'boolean') return null;
        out.loading = b.loading;
      }
      if (b.vol !== undefined) {
        if (!num(b.vol)) return null;
        out.vol = Math.round(Math.max(0, Math.min(100, b.vol as number)));
      }
      if (key(b.ready)) out.ready = b.ready as string;
      if (num(b.need)) out.need = Math.round(Math.max(0, Math.min(WATCH.leadMax, b.need as number)));
      if (num(b.at)) out.at = Math.round(b.at as number);
      return out;
    }
    default:
      return { op } as WatchBody;
  }
}

const fail = (status: 400 | 403 | 404 | 409, code: string, message: string): WatchResult => ({ ok: false, status, code, message });

function entry(f: FoundVideo, by: ID, key: string): WatchVideo {
  const v: WatchVideo = { key, id: f.id, title: f.title, by: f.by, duration: null, addedBy: by };
  if (f.art) v.art = f.art;
  if (f.src && f.src !== 'yt') {
    v.src = f.src;
    v.art = f.art ?? null;
    v.link = f.link ?? null;
    if (f.duration && f.duration > 0) v.duration = Math.min(Math.round(f.duration * 10) / 10, 24 * 3600);
  }
  return v;
}

// ---------- round 53: when it begins

const isHere = (w: WatchRecord, id: ID, now: number) => now - (w.seen[id] ?? 0) < WATCH.presentMs;
/** how long the slowest of those who are there needs from now until it is heard at theirs */
function needed(w: WatchRecord, now: number): number {
  return Math.min(WATCH.leadMax, Math.max(0, ...w.viewers.filter((id) => isHere(w, id, now)).map((id) => w.peers[id]?.need ?? WATCH.leadMs)));
}
/** the moment somebody named, if it can be one */
const moment = (at: number, now: number): number => Math.max(now - WATCH.pastMax, Math.min(at, now + WATCH.leadMax));
/** something new is on: it begins as soon as everybody's player has it */
function gather(w: WatchRecord, now: number) {
  w.status = 'playing';
  w.gathers = true;
  w.at = now + WATCH.gatherMs;
  gathered(w, now);
}
/** Does everybody's player have it by now? Then it begins, as soon as the slowest of them has heard of it. (Whoever is alone has begun already: `from`) */
function gathered(w: WatchRecord, now: number, from?: number): boolean {
  if (!w.gathers) return false;
  if (w.status !== 'playing' || now >= w.at) {
    w.gathers = false;
    return false;
  }
  if (!w.viewers.length || !w.viewers.every((id) => w.peers[id]?.ready === w.video.key || !isHere(w, id, now))) return false;
  w.gathers = false;
  w.at = Math.min(w.at, from !== undefined && w.viewers.length === 1 ? moment(from, now) : now + needed(w, now));
  return true;
}

/** another app's song put on now: the whole session moves to that app — up next (the old app's) is cleared, and
 *  there is nothing to take back to (that would put the old app's entry into the new app's queue) */
function switchApp(w: WatchRecord, v: WatchVideo, start: number, now: number) {
  w.queue = [];
  w.prev = null;
  w.video = v;
  w.pos = start;
  if (w.status !== 'lobby') gather(w, now);
}

/** "That's not a link we can play." — one sentence the routes and the machine share */
export const BAD_LINK = 'Paste a YouTube, SoundCloud, Spotify or UG COLDTER link.';

function clampPos(p: number | undefined, d: number | null): number | null {
  if (p === undefined || !Number.isFinite(p)) return null;
  return Math.max(0, Math.min(p, d ?? 24 * 3600));
}

/** what is on, kept so a switch somebody made can be taken back while it counts down */
function remember(w: WatchRecord, now: number) {
  w.prev = w.status === 'playing' || w.status === 'paused' ? { video: w.video, pos: watchPos(w, now), status: w.status, at: now } : null;
}

/** put entry `v` on now: everyone sees what it is, and may take it back for WATCH.pickMs */
function putOn(w: WatchRecord, v: WatchVideo, start: number, now: number) {
  if (w.status !== 'lobby') remember(w, now);
  w.video = v;
  w.pos = start;
  if (w.status === 'lobby') w.at = now;
  else gather(w, now);
}

/** the next queued entry, or the end. `person`: somebody skipped (it can be taken back); else the last one ended */
function advance(w: WatchRecord, now: number, person = false) {
  const n = w.queue.shift();
  if (n) {
    if (person) remember(w, now);
    else w.prev = null;
    w.video = n;
    w.pos = 0;
    gather(w, now);
  } else {
    w.prev = null;
    w.gathers = false;
    w.status = 'ended';
    w.pos = w.video.duration ?? watchPos(w, now);
    w.at = now;
  }
}

/**
 * One change to a conversation's watch. `rec` is not touched; the result carries the new record. Rules:
 * - start: no watch (or nobody left in it) → a lobby with me locked in. Someone already watching → put it on now.
 *   Anyone else, while one is on → 409 busy (join it instead).
 * - lock: lobby → I'm locked in, and when that makes everyone in the conversation, it plays.
 *   After the start → I join. Anyone in the conversation may.
 * - everything else (but here): viewers only. play / pause / seek / next / video / remove are anybody's who is
 *   watching — friends, not a host and guests.
 */
export function reduceWatch(rec: WatchRecord | null, a: WatchAction): WatchResult {
  const { userId, now, body } = a;
  let w = rec ? (structuredClone(rec) as WatchRecord) : null;
  const viewing = () => !!w && w.viewers.includes(userId);
  const done = (changed: boolean, op?: WatchOpName | null, by: ID | null = userId): WatchResult => {
    if (!w) return { ok: true, rec: null, changed, inside: false };
    if (changed) {
      w.rev++;
      if (!rec || rec.id !== w.id || rec.status !== w.status || rec.pos !== w.pos || rec.at !== w.at || rec.video.key !== w.video.key) w.moved = { rev: w.rev, by };
      if (op !== undefined) {
        w.op = op;
        w.by = by;
      }
    }
    return { ok: true, rec: w, changed, inside: w.viewers.includes(userId) };
  };

  if (w) {
    w.memberIds = a.memberIds;
    w.peers ??= {};
    if (viewing()) w.seen[userId] = now;
    if (viewing() || body.op === 'lock') {
      const others = (w.guests ?? []).filter((id) => id !== userId);
      if (a.guest || others.length !== (w.guests ?? []).length) w.guests = a.guest ? [...others, userId] : others;
    }
    // anything that moves the video makes a pending switch final
    if (['play', 'pause', 'seek', 'go', 'ended', 'start', 'video', 'next'].includes(body.op)) {
      if (body.op !== 'video' && body.op !== 'next' && body.op !== 'start') w.prev = null;
    }
  }

  if (body.op === 'start') {
    if (!a.found) return fail(400, 'bad_link', BAD_LINK);
    if (w && w.viewers.length) {
      if (!viewing()) return fail(409, 'busy', 'Something is already on here — join it instead.');
      const v = entry(a.found, userId, a.newId());
      if (srcOf(v) !== srcOf(w.video)) switchApp(w, v, a.found.start, now);
      else putOn(w, v, a.found.start, now);
      return done(true, 'video');
    }
    w = {
      channelId: a.channelId,
      id: a.newId(),
      hostId: userId,
      video: entry(a.found, userId, a.newId()),
      queue: [],
      status: 'lobby',
      pos: a.found.start,
      at: now,
      viewers: [userId],
      rev: 1,
      by: userId,
      op: 'start',
      startedAt: now,
      seen: { [userId]: now },
      memberIds: a.memberIds,
      peers: {},
      undo: null,
      prev: null,
    };
    if (a.crewId) {
      w.crewId = a.crewId;
      gather(w, now);
    }
    return { ok: true, rec: w, changed: true, created: true, inside: true };
  }

  if (!w) return fail(404, 'no_watch', 'Nothing is on here any more.');

  if (body.op === 'here') return { ok: true, rec: w, changed: false, inside: viewing() };

  if (body.op === 'me') {
    if (!viewing()) return { ok: true, rec: w, changed: false, inside: false };
    const cur = w.peers[userId] ?? { muted: false, vol: 100, loading: false };
    const next: WatchPeer = { ...cur, ...(body.muted !== undefined ? { muted: body.muted } : {}), ...(body.vol !== undefined ? { vol: body.vol } : {}), ...(body.loading !== undefined ? { loading: body.loading } : {}), ...(body.ready ? { ready: body.ready } : {}), ...(body.need !== undefined ? { need: body.need } : {}) };
    const changed = !w.peers[userId] || (Object.keys(next) as (keyof WatchPeer)[]).some((k) => next[k] !== cur[k]);
    w.peers[userId] = next;
    // how someone hears it is not something they did to the video: the last op stays
    return done(gathered(w, now, body.at) || changed);
  }

  if (body.op === 'lock') {
    if (viewing()) return done(false);
    if (a.crewId && w.viewers.length >= CREW_WATCHERS) return fail(409, 'watch_full', `At most ${CREW_WATCHERS} people fit at one screen.`);
    w.viewers.push(userId);
    w.seen[userId] = now;
    if (w.status !== 'lobby') return done(true, 'join');
    if (a.memberIds.every((id) => w!.viewers.includes(id))) {
      gather(w, now);
      return done(true, 'go');
    }
    return done(true, 'lock');
  }

  if (!viewing()) return fail(403, 'not_watching', 'Join the watch first.');
  const d = w.video.duration;
  // somebody else moved it before this one, who had not heard of that, pressed: where they thought it was says nothing any more
  const elsewhere = (b: Pressed) => (b.rev !== undefined && !!w?.moved && w.moved.rev > b.rev && w.moved.by !== userId) || (!!b.key && b.key !== w?.video.key);

  switch (body.op) {
    case 'go':
      if (w.status !== 'lobby') return done(false);
      gather(w, now);
      return done(true, 'go');

    case 'play': {
      if (w.status === 'lobby') {
        gather(w, now);
        return done(true, 'go');
      }
      if (w.status === 'playing') return done(false);
      const p = elsewhere(body) ? null : clampPos(body.pos, d);
      w.pos = p ?? (w.status === 'ended' ? 0 : w.pos);
      if (d && w.pos >= d - 0.5) w.pos = 0; // play at the very end = from the top
      w.status = 'playing';
      w.gathers = false;
      w.at = body.at === undefined ? now + needed(w, now) : moment(body.at, now);
      return done(true, 'play');
    }

    case 'pause': {
      if (w.status !== 'playing') return done(false);
      w.pos = (elsewhere(body) ? null : clampPos(body.pos, d)) ?? watchPos(w, now);
      w.status = 'paused';
      w.gathers = false;
      w.at = now;
      return done(true, 'pause');
    }

    case 'seek': {
      // (the place was one in something that is not on any more)
      if (body.key && body.key !== w.video.key) return done(false);
      w.pos = clampPos(body.pos, d) ?? w.pos;
      // while playing, a jump is a jump for everyone right away (each player lands there and catches up by itself)
      if (w.gathers) gathered(w, now);
      else if (w.status === 'playing') w.at = body.at === undefined ? now : moment(body.at, now);
      else {
        if (w.status === 'ended') w.status = 'paused';
        w.at = now;
      }
      return done(true, 'seek');
    }

    case 'video': {
      if (!a.found) return fail(400, 'bad_link', BAD_LINK);
      const v = entry(a.found, userId, a.newId());
      const other = srcOf(v) !== srcOf(w.video);
      if (body.mode === 'now') {
        if (other) switchApp(w, v, a.found.start, now);
        else putOn(w, v, a.found.start, now);
        return done(true, 'video');
      }
      // up next stays one app (see the top of this file)
      if (other) return fail(409, 'other_app', `Up next here is ${SRC_NAME[srcOf(w.video)]} only — play it now to switch everyone to ${SRC_NAME[srcOf(v)]}.`);
      if (w.queue.length >= WATCH.queueMax) return fail(400, 'queue_full', `Up next is full (${WATCH.queueMax}).`);
      w.queue.push(v);
      // nothing playing any more: what you add plays
      if (w.status === 'ended') advance(w, now);
      return done(true, 'queue');
    }

    case 'next':
      if (w.status === 'lobby' || (body.key && body.key !== w.video.key)) return done(false);
      advance(w, now, true);
      return done(true, 'next');

    case 'undo': {
      const p = w.prev;
      if (!p || w.status !== 'playing' || now > p.at + WATCH.pickMs + 1500) return fail(409, 'too_late', 'Too late — it already started.');
      // the one that was coming goes back to the front of up next; nothing is lost
      w.queue.unshift(w.video);
      if (w.queue.length > WATCH.queueMax) w.queue.length = WATCH.queueMax;
      w.video = p.video;
      w.pos = p.pos;
      w.status = p.status;
      w.prev = null;
      w.gathers = false;
      if (p.status === 'playing') gather(w, now);
      else w.at = now;
      return done(true, 'undo');
    }

    case 'ended':
      if (body.key !== w.video.key || w.status !== 'playing') return done(false);
      // (whoever only watches along decides nothing, also not by saying that it is over)
      if (a.guest && !(d && watchPos(w, now) >= d - 5)) return done(false);
      // a player that ended long before the shared clock says the song does is not the end for everyone: Spotify
      // plays a 30-second preview to whoever isn't signed in to Spotify in that browser
      if (d && watchPos(w, now) < d - 5) return done(false);
      advance(w, now);
      return done(true, 'next', null);

    case 'remove': {
      const n = w.queue.length;
      w.queue = w.queue.filter((q) => q.key !== body.key);
      return done(w.queue.length !== n, 'remove');
    }

    case 'duration': {
      if (body.key !== w.video.key || !(body.d > 0)) return done(false);
      const nd = Math.min(Math.round(body.d * 10) / 10, 24 * 3600);
      // known already: only a longer one counts (the first to say may have heard a 30-second Spotify preview)
      if (w.video.duration !== null && nd <= w.video.duration + 1) return done(false);
      w.video.duration = nd;
      // a fact about the video, not something somebody did: the last op (and the "Up next" countdown it drives) stays
      return done(true);
    }

    case 'leave': {
      w.viewers = w.viewers.filter((id) => id !== userId);
      delete w.seen[userId];
      delete w.peers[userId];
      if (!w.viewers.length) return { ok: true, rec: null, changed: true, inside: false };
      gathered(w, now); // (it was only they who were waited for)
      return done(true, 'leave');
    }

    case 'end':
      return { ok: true, rec: null, changed: true, inside: false };
  }
  return done(false);
}

/** Drop viewers who stopped saying "here". Nobody left → the watch is over (rec null). */
export function sweepWatch(rec: WatchRecord, now: number): { rec: WatchRecord | null; changed: boolean } {
  const gone = rec.viewers.filter((id) => now - (rec.seen[id] ?? 0) >= staleOf(rec));
  if (!gone.length) return { rec, changed: false };
  const w = structuredClone(rec) as WatchRecord;
  w.viewers = w.viewers.filter((id) => !gone.includes(id));
  for (const id of gone) {
    delete w.seen[id];
    if (w.peers) delete w.peers[id];
  }
  if (!w.viewers.length) return { rec: null, changed: true };
  gathered(w, now);
  w.rev++;
  w.op = 'leave';
  w.by = gone[0]!;
  return { rec: w, changed: true };
}
