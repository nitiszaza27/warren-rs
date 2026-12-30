// Round 16 — the shared browser ("portal"): one real browser tab that everyone in a conversation looks at and takes
// turns using. No server renders anything and no media passes through Warren:
//
//   • The HOST's own browser is the browser. A small extension (extension/) opens one tab, and only that tab, for
//     the conversation. The host's Warren page captures it (getDisplayMedia: picture + the tab's sound) and sends it
//     straight to each friend over WebRTC, device to device.
//   • Friends need nothing installed. They watch the stream in the conversation and, when they hold the REMOTE, their
//     clicks and keys travel back over a WebRTC data channel; the host's extension plays them into the tab as real
//     input (Chrome DevTools Protocol, through chrome.debugger).
//   • It is the host's browser, so it is the host's logins: whoever opens the portal brings their own YouTube,
//     Pinterest… and they stay signed in next time, because it is their ordinary browser profile.
//
// What Warren's server does: remembers that a portal is open in a conversation (PortalDO — who hosts, since when,
// who is in) and passes the WebRTC handshake between two members (PORTAL_SIGNAL). It never sees a page, an address
// or a keystroke.
//
// The host's page is the authority: it decides who holds the remote, drops input from anyone else, and asks the host
// before a guest takes the tab to a site the host has not allowed (the extension holds the navigation meanwhile).
//
// This file is pure (no I/O) and shared by the web app, the Worker and the extension: wire types, validators for
// everything that arrives from another person, the remote ("who is driving") machine, the site rules and the
// server's little registry machine. docs/portal.md has the whole picture and the threat model.
import type { ID, UserLite } from './types';

export const PORTAL = {
  /** the host says "still here" this often; the registry forgets a host silent for ttlMs (well over a minute: a
   *  browser may slow a hidden tab's timers down to one a minute) */
  beatMs: 15_000,
  ttlMs: 100_000,
  /** device-to-device streams the host sends at once (each one is its own video encode) */
  maxViewers: 8,
  /** someone else may take the remote from a driver who has done nothing for this long, and whoever asked for it is given it */
  remoteStealMs: 4_000,
  /** a driver who has done nothing for this long puts the remote down */
  remoteReleaseMs: 60_000,
  /** after a guest lets go of the remote, navigations are still checked for this long (a click's page load lands late) */
  guardGraceMs: 5_000,
  /** a navigation waiting for the host's answer is dropped after this */
  holdMs: 90_000,
  textMax: 4_000,
  urlMax: 2_048,
  sdpMax: 64_000,
  iceMax: 40,
  sitesMax: 300,
  dialogMax: 600,
} as const;

// ───────────────────────────────────────────────────────────────────────────── registry (server)

/** what the server knows about a conversation's portal — and all it knows */
export interface PortalInfo {
  channelId: ID;
  /** this session (a new one each time someone opens a portal) */
  sid: string;
  hostId: ID;
  startedAt: number;
  /** friends can click and type (the host has the extension); false = watch only */
  control: boolean;
  /** who is in it besides the host, as the host reports it */
  viewers: ID[];
  /** round 32: the host also sends the picture and sound, once, to Warren's media server in Thailand; a viewer who
   *  can reach it takes them from there instead of straight from the host (web/src/features/portal/th.ts) */
  th?: boolean;
  /** round 36: the browser is not a person's — it runs on Warren's server in Thailand (deploy/browse-th/). `hostId`
   *  is then whoever started it (they may end it); nobody hosts, everyone in it is a viewer */
  cloud?: boolean;
  /** round 49: in a talk of this crew. Whoever sees the talk may come in, whoever may write there may open one and use it */
  crewId?: ID;
  /** …and who the viewers are: in a crew one does not know everybody */
  people?: UserLite[];
}

export interface PortalRecord extends PortalInfo {
  beatAt: number;
  /** (in a crew: nobody. It is asked each time who may) */
  memberIds: ID[];
  /** in a crew: who may not be in it any more, though the browser still says that they are */
  out?: ID[];
}

export type PortalBody =
  | { op: 'open'; sid: string; control: boolean; th?: boolean }
  | { op: 'beat'; sid: string; control: boolean; viewers: ID[]; th?: boolean }
  | { op: 'close'; sid: string };

export interface PortalRes {
  portal: PortalInfo | null;
  /** round 36: can the person asking start a cloud browser here right now? 'full' = every one is in use; absent =
   *  not for them (abroad, or the server is quiet) */
  cloud?: 'ok' | 'full';
  /** round 53: why there is no `cloud`: they are where its server cannot be reached, or it is shut just now. The button stays and says so */
  not?: 'far' | 'shut';
}

const SID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const isSid = (v: unknown): v is string => typeof v === 'string' && SID_RE.test(v);
const isObj = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v);

export function readPortalBody(v: unknown): PortalBody | null {
  if (!isObj(v) || !isSid(v.sid)) return null;
  const th = v.th === true ? { th: true as const } : {};
  if (v.op === 'open') return { op: 'open', sid: v.sid, control: v.control === true, ...th };
  if (v.op === 'close') return { op: 'close', sid: v.sid };
  if (v.op === 'beat') {
    const viewers = Array.isArray(v.viewers) ? [...new Set(v.viewers.filter(isSid))].slice(0, PORTAL.maxViewers) : [];
    return { op: 'beat', sid: v.sid, control: v.control === true, viewers, ...th };
  }
  return null;
}

export const publicPortal = (r: PortalRecord): PortalInfo => ({
  channelId: r.channelId,
  sid: r.sid,
  hostId: r.hostId,
  startedAt: r.startedAt,
  control: r.control,
  viewers: r.viewers,
  ...(r.th ? { th: true } : {}),
  ...(r.cloud ? { cloud: true } : {}),
  ...(r.crewId ? { crewId: r.crewId } : {}),
});

export type PortalResult =
  | { ok: true; rec: PortalRecord | null; changed: boolean; created?: boolean }
  | { ok: false; status: 403 | 404 | 409; code: 'busy' | 'no_portal' | 'not_host'; message: string };

/** has the host gone quiet (closed tab, lost network)? */
export const portalStale = (r: PortalRecord, now: number): boolean => now - r.beatAt > PORTAL.ttlMs;

/** The registry: one portal per conversation, owned by whoever opened it, alive while its host keeps saying so. */
export function reducePortal(
  cur: PortalRecord | null,
  a: { channelId: ID; userId: ID; memberIds: ID[]; body: PortalBody; now: number },
): PortalResult {
  const live = cur && !portalStale(cur, a.now) ? cur : null;
  const b = a.body;
  if (b.op === 'open') {
    // someone else is hosting: join theirs. The same person opening again (another tab, after a crash) replaces it.
    if (live && live.hostId !== a.userId) return { ok: false, status: 409, code: 'busy', message: 'Someone is already browsing here — join them.' };
    if (live && live.sid === b.sid) return { ok: true, rec: { ...live, beatAt: a.now, control: b.control, th: b.th === true, memberIds: a.memberIds }, changed: live.control !== b.control || !!live.th !== (b.th === true) };
    // the same session coming back after the registry gave up on it (the host's computer slept): not a new portal
    if (!live && cur && cur.sid === b.sid && cur.hostId === a.userId) {
      return { ok: true, rec: { ...cur, beatAt: a.now, control: b.control, th: b.th === true, viewers: [], memberIds: a.memberIds }, changed: true };
    }
    const rec: PortalRecord = { channelId: a.channelId, sid: b.sid, hostId: a.userId, startedAt: a.now, control: b.control, th: b.th === true, viewers: [], beatAt: a.now, memberIds: a.memberIds };
    return { ok: true, rec, changed: true, created: true };
  }
  if (!live || live.sid !== b.sid) return { ok: false, status: 404, code: 'no_portal', message: 'That shared browser is closed.' };
  if (live.hostId !== a.userId) return { ok: false, status: 403, code: 'not_host', message: 'Only the host can do that.' };
  if (b.op === 'close') return { ok: true, rec: null, changed: true };
  // (a cloud browser's "still here" comes from the server that runs it — reduceCloud — never from a person)
  if (live.cloud) return { ok: false, status: 403, code: 'not_host', message: 'Only the host can do that.' };
  const viewers = b.viewers.filter((id) => id !== a.userId && a.memberIds.includes(id));
  const changed = live.control !== b.control || !!live.th !== (b.th === true) || viewers.length !== live.viewers.length || viewers.some((id, i) => id !== live.viewers[i]);
  return { ok: true, rec: { ...live, beatAt: a.now, control: b.control, th: b.th === true, viewers, memberIds: a.memberIds }, changed };
}

// ───────────────────────────────────────────────────────────────────────────── the cloud browser's registry (round 36)

export const CLOUD = {
  /** the browser's name in its room on the media server; a person's is their id */
  identity: 'browser',
  /** how long a ticket to start one is good for */
  ticketTtlS: 90,
  /** the server says "still running, these people are in" this often (and at once when that changes) */
  reportMs: 15_000,
  /** one closes by itself after this long, or after this long with nobody touching it and nothing playing
   *  (the server's defaults — deploy/browse-th/src/main.ts — and what the start sheet tells people) */
  maxMin: 180,
  idleMin: 20,
} as const;

/** the room of one cloud browser session: `cloud.` is what tells the server a browser is wanted in it */
export const cloudRoom = (channelId: ID, sid: string): string => `cloud.${channelId}.${sid}`;

/** what the Worker signs for the person starting one, and the server checks before it starts a browser */
export interface CloudTicket {
  sid: string;
  channelId: ID;
  owner: ID;
}

export function readCloudTicket(v: unknown): CloudTicket | null {
  return isObj(v) && isSid(v.sid) && isSid(v.channelId) && isSid(v.owner) ? { sid: v.sid, channelId: v.channelId, owner: v.owner } : null;
}

/** how a person gets in: the room's address and their pass; `open` + `ticket` only for whoever starts it */
export interface CloudPass {
  url: string;
  token: string;
  open?: string;
  ticket?: string;
}

export interface CloudRes {
  portal: PortalInfo;
  pass: CloudPass;
}

/** why the server ended one: its starter said so · the time was up · nobody touched it · nobody was in it · the
 *  browser died · the machine needed the room back */
export type CloudBye = 'ended' | 'time' | 'idle' | 'empty' | 'crashed' | 'server';

/** the server's report (POST /api/rtc/browse): what is running, what ended since the last one it got an answer to */
export interface CloudReport {
  max: number;
  sessions: { sid: string; channelId: ID; owner: ID; viewers: ID[]; startedAt: number }[];
  ended: { sid: string; channelId: ID; why: CloudBye }[];
  /** megabytes the machine could still give, and its 1-minute load per core */
  mem?: number;
  load?: number;
  /** it is shutting down: no room because there will be nobody to ask, not because all are in use */
  closing?: boolean;
  /** round 53: it cannot find the game it shares the machine with, so it does not know how much room there is */
  blind?: boolean;
  /** round 53: for so many seconds there has been room for nobody, though nobody is using it */
  none?: number;
}

export function readCloudReport(v: unknown): CloudReport | null {
  if (!isObj(v) || !Array.isArray(v.sessions) || !Array.isArray(v.ended)) return null;
  const max = int(v.max, 0, 64);
  if (max === null) return null;
  const sessions: CloudReport['sessions'] = [];
  for (const x of v.sessions.slice(0, 64)) {
    if (!isObj(x) || !isSid(x.sid) || !isSid(x.channelId) || !isSid(x.owner)) return null;
    const viewers = Array.isArray(x.viewers) ? [...new Set(x.viewers.filter(isSid))].slice(0, 64) : [];
    sessions.push({ sid: x.sid, channelId: x.channelId, owner: x.owner, viewers, startedAt: int(x.startedAt, 0, Number.MAX_SAFE_INTEGER) ?? 0 });
  }
  const ended: CloudReport['ended'] = [];
  for (const x of v.ended.slice(0, 64)) {
    if (!isObj(x) || !isSid(x.sid) || !isSid(x.channelId)) return null;
    const why = x.why === 'time' || x.why === 'idle' || x.why === 'empty' || x.why === 'crashed' || x.why === 'server' ? x.why : 'ended';
    ended.push({ sid: x.sid, channelId: x.channelId, why });
  }
  const mem = num(v.mem, 0, 1e7), load = num(v.load, 0, 1e4), none = num(v.none, 0, 1e9);
  return { max, sessions, ended, ...(mem !== null ? { mem } : {}), ...(load !== null ? { load } : {}), ...(none ? { none } : {}), ...(v.closing === true ? { closing: true } : {}), ...(v.blind === true ? { blind: true } : {}) };
}

export type CloudAct =
  /** a member starts one (the Worker has already checked that they may) */
  | { op: 'open'; sid: string; userId: ID; channelId: ID; memberIds: ID[]; crewId?: ID }
  /** the server: it is running, and these people are in it */
  | { op: 'report'; sid: string; viewers: ID[] }
  /** the server: it is over */
  | { op: 'end'; sid: string };

/**
 * The registry for a cloud browser. A person opens it; from then on only the server that runs it keeps it alive
 * (its report is the "still here") and only the server — or its starter, with the ordinary 'close' — ends it.
 * A report for a session the registry does not hold is answered 404: the server then closes that browser.
 */
export function reduceCloud(cur: PortalRecord | null, a: CloudAct, now: number): PortalResult {
  const live = cur && !portalStale(cur, now) ? cur : null;
  if (a.op === 'open') {
    if (live) return { ok: false, status: 409, code: 'busy', message: 'Someone is already browsing here — join them.' };
    const rec: PortalRecord = { channelId: a.channelId, sid: a.sid, hostId: a.userId, startedAt: now, control: true, th: true, cloud: true, viewers: [], beatAt: now, memberIds: a.memberIds, ...(a.crewId ? { crewId: a.crewId } : {}) };
    return { ok: true, rec, changed: true, created: true };
  }
  const mine = cur && cur.cloud && cur.sid === a.sid ? cur : null;
  if (a.op === 'end') return mine ? { ok: true, rec: null, changed: true } : { ok: true, rec: cur, changed: false };
  // a report for a record that went stale brings it back: the registry was wrong, the server knows
  if (!mine) return { ok: false, status: 404, code: 'no_portal', message: 'That shared browser is closed.' };
  const viewers = a.viewers.filter((id) => (mine.crewId ? !mine.out?.includes(id) : mine.memberIds.includes(id)));
  const changed = mine !== live || viewers.length !== mine.viewers.length || viewers.some((id, i) => id !== mine.viewers[i]);
  return { ok: true, rec: { ...mine, beatAt: now, viewers }, changed };
}

// ───────────────────────────────────────────────────────────────────────────── handshake (through the gateway)

/** `peer` names one viewer's browser tab (a person may have Warren open twice) */
export type PortalSignal =
  /** `th`: I already have the picture and sound from the media server — connect me for clicks and state only */
  | { k: 'join'; th?: boolean }
  | { k: 'offer'; sdp: string }
  | { k: 'answer'; sdp: string }
  | { k: 'ice'; c: PortalIce[] }
  | { k: 'bye'; why?: 'left' | 'full' | 'ended' | 'kicked' };

export interface PortalIce {
  candidate: string;
  sdpMid: string | null;
  sdpMLineIndex: number | null;
}

export interface PortalSignalBody {
  sid: string;
  to: ID;
  peer: string;
  data: PortalSignal;
}

const PEER_RE = /^[a-z0-9]{6,24}$/;

export function readSignal(v: unknown): PortalSignal | null {
  if (!isObj(v)) return null;
  switch (v.k) {
    case 'join':
      return { k: 'join', ...(v.th === true ? { th: true } : {}) };
    case 'offer':
    case 'answer':
      return typeof v.sdp === 'string' && v.sdp.length > 0 && v.sdp.length <= PORTAL.sdpMax ? { k: v.k, sdp: v.sdp } : null;
    case 'ice': {
      if (!Array.isArray(v.c) || v.c.length > PORTAL.iceMax) return null;
      const c: PortalIce[] = [];
      for (const x of v.c) {
        if (!isObj(x) || typeof x.candidate !== 'string' || x.candidate.length > 1024) return null;
        c.push({
          candidate: x.candidate,
          sdpMid: typeof x.sdpMid === 'string' && x.sdpMid.length <= 32 ? x.sdpMid : null,
          sdpMLineIndex: typeof x.sdpMLineIndex === 'number' && Number.isInteger(x.sdpMLineIndex) && x.sdpMLineIndex >= 0 && x.sdpMLineIndex < 16 ? x.sdpMLineIndex : null,
        });
      }
      return { k: 'ice', c };
    }
    case 'bye':
      return { k: 'bye', ...(v.why === 'left' || v.why === 'full' || v.why === 'ended' || v.why === 'kicked' ? { why: v.why } : {}) };
  }
  return null;
}

export function readSignalBody(v: unknown): PortalSignalBody | null {
  if (!isObj(v) || !isSid(v.sid) || !isSid(v.to) || typeof v.peer !== 'string' || !PEER_RE.test(v.peer)) return null;
  const data = readSignal(v.data);
  return data ? { sid: v.sid, to: v.to, peer: v.peer, data } : null;
}

// ───────────────────────────────────────────────────────────────────────────── what everyone sees (host → viewers)

export type RemoteRule = 'free' | 'ask' | 'host';
export type SiteRule = 'ask' | 'open' | 'locked';

export interface PortalPerson {
  id: ID;
  /** index into the cursor colors, given in the order people came in (the host is 0) */
  n: number;
}

export interface PortalDialog {
  id: number;
  kind: 'alert' | 'confirm' | 'prompt';
  text: string;
  /** the site that is asking */
  site: string;
  value?: string;
}

/** The whole shared state, kept by the host's page and sent to every viewer whenever it changes. */
export interface PortalState {
  v: 1;
  /** input reaches the page (the host's extension is attached). false = everyone only watches. */
  control: boolean;
  /** `home` = the tab is on the portal's own first page (the bar shows its hint instead of an address) */
  page: { url: string; title: string; loading: boolean; back: boolean; fwd: boolean; home: boolean };
  /** the page's size in CSS px (wheel distances and the picture's shape) */
  vp: { w: number; h: number };
  people: PortalPerson[];
  /** who holds the remote */
  driver: ID | null;
  /** who wants it */
  asking: ID[];
  rules: { remote: RemoteRule; sites: SiteRule };
  /** the picture is covered: the host is typing a password ('login') or chose to ('host') */
  curtain: null | 'login' | 'host';
  /** a guest's navigation is waiting for the host: the site, and who was driving. here = nothing is loading, the tab
   *  already IS on that site (the host went there) and the guest wants to use it */
  hold: null | { site: string; by: ID | null; here: boolean };
  dialog: PortalDialog | null;
  /** a text field has the focus in the page (phones raise their keyboard) */
  edit: boolean;
  /** most of the page is a playing video (the encoder favors motion over sharp text) */
  video: boolean;
  /** a cloud browser only: when this session's time is up (ms since 1970) */
  until?: number;
}

export const emptyPortalState = (): PortalState => ({
  v: 1,
  control: false,
  page: { url: '', title: '', loading: false, back: false, fwd: false, home: true },
  vp: { w: 1280, h: 720 },
  people: [],
  driver: null,
  asking: [],
  rules: { remote: 'free', sites: 'ask' },
  curtain: null,
  hold: null,
  dialog: null,
  edit: false,
  video: false,
});

/** why an ask was refused: someone is using it · the host's rule · the host has to say yes first · nobody can click
 *  (watch only) · the site is not allowed · passwords and card numbers are the host's to type · (a cloud browser:)
 *  the page was too heavy and was closed · there are no files to pick on a server */
export type PortalNo = 'busy' | 'rule' | 'ask' | 'view' | 'site' | 'secret' | 'heavy' | 'files';

/** host → viewer, on the reliable channel */
export type HostMsg =
  | { t: 's'; s: PortalState }
  /** your last ask was refused */
  | { t: 'no'; why: PortalNo }
  /** the text you copied in the page (it goes to YOUR clipboard, not the host's) */
  | { t: 'clip'; text: string }
  | { t: 'pong'; n: number }
  | { t: 'bye'; why: 'ended' | 'kicked' | 'full' | CloudBye };

/** host → viewer, on the lossy channel: everyone else's pointer, [person n, x, y] with x < 0 = not on the page */
export interface HostCursors {
  t: 'c';
  c: [number, number, number][];
}

// ───────────────────────────────────────────────────────────────────────────── what a viewer may send (viewer → host)

/** modifier bits (the same numbers the DevTools protocol uses) */
export const MOD = { alt: 1, ctrl: 2, meta: 4, shift: 8 } as const;

export type NavAction = 'go' | 'back' | 'fwd' | 'reload' | 'stop';

export type ViewerMsg =
  | { t: 'take' }
  | { t: 'drop' }
  | { t: 'nav'; a: NavAction; text?: string }
  /** mouse button down / up at x, y (0..1 of the picture). b: 0 left, 1 middle, 2 right (round 37: only Warren's
   *  own browser plays it — in a host's browser the menu would open on the host's screen, for nobody else).
   *  n: click count. q: order number */
  | { t: 'm'; a: 'd' | 'u'; x: number; y: number; b: 0 | 1 | 2; n: number; mod: number; q: number }
  | { t: 'w'; x: number; y: number; dx: number; dy: number; mod: number; q: number }
  /** a key. `pri` = the sender's main shortcut key is down (⌘ on a Mac, Ctrl elsewhere): the host turns it into ITS main key */
  | { t: 'k'; a: 'd' | 'u'; key: string; code: string; kc: number; mod: number; pri: boolean; rep: boolean; loc: number }
  /** text to insert as typed (an IME's result, a phone keyboard, a paste from the sender's own clipboard) */
  | { t: 'x'; text: string }
  /** copy (or cut) what is selected in the page — to the sender's clipboard */
  | { t: 'copy'; cut: boolean }
  | { t: 'dlg'; id: number; ok: boolean; text?: string }
  | { t: 'ping'; n: number }
  /** round 36, to a cloud browser: "I am in — tell me the state". The media room hands a message over without its
   *  sender's name until it has introduced the sender, and a message from nobody is not believed; so a newcomer
   *  asks, and asks again, until the browser's answer arrives with its name on it. */
  | { t: 'hi' }
  /** a cloud browser only: its starter ends it for everyone */
  | { t: 'end' };

/** viewer → host, on the lossy channel: my pointer (x < 0 = it left the page) */
export interface ViewerPointer {
  t: 'p';
  x: number;
  y: number;
  q: number;
}

const num = (v: unknown, lo: number, hi: number): number | null => (typeof v === 'number' && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : null);
const int = (v: unknown, lo: number, hi: number): number | null => {
  const n = num(v, lo, hi);
  return n === null ? null : Math.round(n);
};
const text = (v: unknown, max: number): string | null => (typeof v === 'string' && v.length <= max ? v : null);

/**
 * Everything a viewer sends is somebody else's input: it is read field by field, clamped, and anything unexpected
 * is dropped (null). Accepts the parsed JSON of one data-channel message.
 */
export function readViewerMsg(v: unknown): ViewerMsg | null {
  if (!isObj(v)) return null;
  switch (v.t) {
    case 'take':
    case 'drop':
    case 'end':
      return { t: v.t };
    case 'nav': {
      if (v.a === 'back' || v.a === 'fwd' || v.a === 'reload' || v.a === 'stop') return { t: 'nav', a: v.a };
      const s = text(v.text, PORTAL.urlMax);
      return v.a === 'go' && s && s.trim() ? { t: 'nav', a: 'go', text: s } : null;
    }
    case 'm': {
      const x = num(v.x, 0, 1), y = num(v.y, 0, 1), n = int(v.n, 1, 3), mod = int(v.mod, 0, 15), q = int(v.q, 0, Number.MAX_SAFE_INTEGER);
      if ((v.a !== 'd' && v.a !== 'u') || x === null || y === null || n === null || mod === null || q === null) return null;
      return { t: 'm', a: v.a, x, y, b: v.b === 1 ? 1 : v.b === 2 ? 2 : 0, n, mod, q };
    }
    case 'w': {
      const x = num(v.x, 0, 1), y = num(v.y, 0, 1), dx = num(v.dx, -4000, 4000), dy = num(v.dy, -4000, 4000), mod = int(v.mod, 0, 15), q = int(v.q, 0, Number.MAX_SAFE_INTEGER);
      if (x === null || y === null || dx === null || dy === null || mod === null || q === null) return null;
      return { t: 'w', x, y, dx, dy, mod, q };
    }
    case 'k': {
      const key = text(v.key, 32), code = text(v.code, 32), kc = int(v.kc, 0, 255), mod = int(v.mod, 0, 15), loc = int(v.loc, 0, 3);
      if ((v.a !== 'd' && v.a !== 'u') || key === null || !key || code === null || kc === null || mod === null || loc === null) return null;
      return { t: 'k', a: v.a, key, code, kc, mod, pri: v.pri === true, rep: v.rep === true, loc };
    }
    case 'x': {
      const s = text(v.text, PORTAL.textMax);
      return s ? { t: 'x', text: s } : null;
    }
    case 'copy':
      return { t: 'copy', cut: v.cut === true };
    case 'dlg': {
      const id = int(v.id, 0, Number.MAX_SAFE_INTEGER);
      if (id === null) return null;
      const s = text(v.text, PORTAL.textMax);
      return { t: 'dlg', id, ok: v.ok === true, ...(s !== null ? { text: s } : {}) };
    }
    case 'ping': {
      const n = int(v.n, 0, Number.MAX_SAFE_INTEGER);
      return n === null ? null : { t: 'ping', n };
    }
    case 'hi':
      return { t: 'hi' };
  }
  return null;
}

export function readPointer(v: unknown): ViewerPointer | null {
  if (!isObj(v) || v.t !== 'p') return null;
  const x = num(v.x, -1, 1), y = num(v.y, -1, 1), q = int(v.q, 0, Number.MAX_SAFE_INTEGER);
  return x === null || y === null || q === null ? null : { t: 'p', x, y, q };
}

// ───────────────────────────────────────────────────────────────────────────── the remote: who is driving

export interface RemoteState {
  driver: ID | null;
  /** when the driver last did something */
  at: number;
  /** who wants it, first come first */
  asking: ID[];
  /** under the 'ask' rule: guests the host has said yes to (for this session) */
  granted: ID[];
}

export const emptyRemote = (): RemoteState => ({ driver: null, at: 0, asking: [], granted: [] });

export type RemoteAction =
  | { a: 'take'; by: ID }
  | { a: 'drop'; by: ID }
  /** `by` clicked, typed or scrolled */
  | { a: 'input'; by: ID }
  /** the host hands it over / says no / takes it away */
  | { a: 'give'; to: ID }
  | { a: 'refuse'; to: ID }
  | { a: 'revoke' }
  | { a: 'leave'; id: ID }
  /** time passed, or the rule changed */
  | { a: 'tick' };

export interface RemoteCtx {
  hostId: ID;
  rule: RemoteRule;
  now: number;
}

export interface RemoteResult {
  s: RemoteState;
  ok: boolean;
  why?: 'busy' | 'rule' | 'ask';
}

const without = (list: ID[], id: ID): ID[] => (list.includes(id) ? list.filter((x) => x !== id) : list);

/** may this person hold the remote under the rule? */
function eligible(s: RemoteState, id: ID, c: RemoteCtx): boolean {
  if (id === c.hostId) return true;
  if (c.rule === 'host') return false;
  return c.rule === 'free' || s.granted.includes(id);
}

/** the remote is on the table: the first person waiting who may have it picks it up */
function promote(s: RemoteState, c: RemoteCtx): RemoteState {
  if (s.driver) return s;
  const next = s.asking.find((id) => eligible(s, id, c));
  return next ? { ...s, driver: next, at: c.now, asking: without(s.asking, next) } : s;
}

/**
 * One remote, passed around. The host can always take it (their own click is enough); a guest gets it when it is
 * free, or when its holder has been still for a few seconds; under 'ask' a guest needs the host's yes once; under
 * 'host' only the host drives. Returns the new state and whether the action was allowed.
 */
export function remoteReduce(s: RemoteState, act: RemoteAction, c: RemoteCtx): RemoteResult {
  switch (act.a) {
    case 'take': {
      const by = act.by;
      if (s.driver === by) return { s: { ...s, at: c.now }, ok: true };
      if (by === c.hostId) return { s: { ...s, driver: by, at: c.now, asking: without(s.asking, by) }, ok: true };
      if (c.rule === 'host') return { s, ok: false, why: 'rule' };
      if (!eligible(s, by, c)) return { s: s.asking.includes(by) ? s : { ...s, asking: [...s.asking, by] }, ok: false, why: 'ask' };
      if (!s.driver || c.now - s.at >= PORTAL.remoteStealMs) return { s: { ...s, driver: by, at: c.now, asking: without(s.asking, by) }, ok: true };
      return { s: s.asking.includes(by) ? s : { ...s, asking: [...s.asking, by] }, ok: false, why: 'busy' };
    }
    case 'drop': {
      const asking = without(s.asking, act.by);
      if (s.driver !== act.by) return { s: asking === s.asking ? s : { ...s, asking }, ok: true };
      return { s: promote({ ...s, driver: null, asking }, c), ok: true };
    }
    case 'input': {
      if (s.driver === act.by) return { s: { ...s, at: c.now }, ok: true };
      // the host's own hands on the page are the remote
      if (act.by === c.hostId) return { s: { ...s, driver: act.by, at: c.now, asking: without(s.asking, act.by) }, ok: true };
      return { s, ok: false, why: 'busy' };
    }
    case 'give': {
      if (act.to === c.hostId) return { s: { ...s, driver: act.to, at: c.now }, ok: true };
      if (c.rule === 'host') return { s, ok: false, why: 'rule' };
      const granted = s.granted.includes(act.to) ? s.granted : [...s.granted, act.to];
      return { s: { ...s, granted, driver: act.to, at: c.now, asking: without(s.asking, act.to) }, ok: true };
    }
    case 'refuse':
      return { s: { ...s, asking: without(s.asking, act.to) }, ok: true };
    case 'revoke':
      return { s: { ...s, driver: c.hostId, at: c.now }, ok: true };
    case 'leave': {
      const next: RemoteState = {
        driver: s.driver === act.id ? null : s.driver,
        at: s.at,
        asking: without(s.asking, act.id),
        granted: without(s.granted, act.id),
      };
      return { s: promote(next, c), ok: true };
    }
    case 'tick': {
      let next = s;
      // the rule got stricter under the driver
      if (next.driver && !eligible(next, next.driver, c)) next = { ...next, driver: null };
      if (c.rule === 'host' && next.asking.length) next = { ...next, asking: [] };
      if (next.driver && c.now - next.at >= PORTAL.remoteReleaseMs) next = { ...next, driver: null };
      // Round 53: whoever asked gets it as soon as its holder is still, without pressing again. (They could take it then all along,
      // by pressing at the right moment; nobody knew when that was, and otherwise they waited the whole minute.)
      if (next.driver && c.now - next.at >= PORTAL.remoteStealMs && next.asking.some((id) => eligible(next, id, c))) next = { ...next, driver: null };
      next = promote(next, c);
      return { s: next, ok: true };
    }
  }
}

// ───────────────────────────────────────────────────────────────────────────── sites: where guests may take the tab

/** second-level names that are registries themselves in many countries (example.co.uk, example.ac.th) */
const SECOND = new Set(['co', 'com', 'net', 'org', 'ac', 'go', 'gov', 'edu', 'or', 'in', 'ne', 'mil', 'gob', 'nom', 'sch', 'mi']);
/** hosts whose every subdomain belongs to a different person */
const SHARED = [
  'github.io', 'gitlab.io', 'pages.dev', 'workers.dev', 'vercel.app', 'netlify.app', 'web.app', 'firebaseapp.com',
  'blogspot.com', 'herokuapp.com', 'glitch.me', 'replit.app', 'repl.co', 'neocities.org', 'carrd.co', 'wixsite.com',
  'weebly.com', 'wordpress.com', 'substack.com', 'itch.io', 'notion.site', 'webflow.io', 'surge.sh', 'onrender.com',
  'fly.dev', 'appspot.com', 'azurewebsites.net', 'cloudfront.net', 'amazonaws.com', 'r2.dev', 'ngrok.io',
  'ngrok-free.app', 'trycloudflare.com',
];

const IPV4 = /^\d{1,3}(\.\d{1,3}){3}$/;
const isIp = (h: string) => IPV4.test(h) || h.includes(':') || h.startsWith('[');

/** the "site" a host name belongs to — what the host allows in one go (youtube.com covers m.youtube.com) */
export function siteOfHost(hostname: string): string | null {
  const host = hostname.toLowerCase().replace(/\.$/, '');
  if (!host) return null;
  if (isIp(host) || !host.includes('.')) return host;
  for (const s of SHARED) {
    if (host === s) return s;
    if (host.endsWith('.' + s)) return host.slice(0, -s.length - 1).split('.').pop() + '.' + s;
  }
  const p = host.split('.');
  const n = p.length;
  if (n >= 3 && p[n - 1]!.length === 2 && SECOND.has(p[n - 2]!)) return p.slice(-3).join('.');
  return p.slice(-2).join('.');
}

/** the site of a web address; null for anything that is not http(s) */
export function siteOf(url: string): string | null {
  try {
    const u = new URL(url);
    if (u.protocol !== 'http:' && u.protocol !== 'https:') return null;
    return siteOfHost(u.hostname);
  } catch {
    return null;
  }
}

export type GuardVerdict = 'go' | 'ask' | 'never';

/**
 * A guest is driving and the tab wants to load `url` as its page: 'go' = fine, 'ask' = hold it and ask the host
 * (or refuse outright when the rule is 'locked'), 'never' = not a web page at all (file:, chrome:, javascript:…).
 */
export function guardVerdict(url: string, allowed: ReadonlySet<string>, rule: SiteRule): GuardVerdict {
  const site = siteOf(url);
  if (!site) return 'never';
  if (rule === 'open' || allowed.has(site)) return 'go';
  return 'ask';
}

export type Omnibox = { kind: 'url'; url: string } | { kind: 'search'; query: string };

/**
 * What someone typed into the address bar: an address (only ever http / https) or words to search for. Anything with
 * another scheme (javascript:, file:, chrome:, data:…) is treated as words — it is never navigated to.
 */
export function parseOmnibox(raw: string): Omnibox | null {
  const s = raw.trim().slice(0, PORTAL.urlMax);
  if (!s) return null;
  if (/^https?:\/\//i.test(s)) {
    try {
      const u = new URL(s);
      if (u.hostname) return { kind: 'url', url: u.href };
    } catch {
      /* not an address after all */
    }
    return { kind: 'search', query: s };
  }
  if (!/\s/.test(s)) {
    const m = /^([^\s/?#:@]+)(:\d{1,5})?([/?#].*)?$/u.exec(s);
    if (m) {
      const host = m[1]!.toLowerCase();
      const local = host === 'localhost' || host.endsWith('.localhost') || IPV4.test(host);
      const named = /^[\p{L}\p{N}-]+(\.[\p{L}\p{N}-]+)+$/u.test(host) && /\.[\p{L}]{2,}$/u.test(host);
      if (local || named) {
        try {
          return { kind: 'url', url: new URL(`${local ? 'http' : 'https'}://${s}`).href };
        } catch {
          /* fall through */
        }
      }
    }
  }
  return { kind: 'search', query: s };
}

/** how an address is shown in the bar: the host, and the rest dimmed */
export function splitUrl(url: string): { host: string; rest: string; secure: boolean } {
  try {
    const u = new URL(url);
    if (u.protocol !== 'http:' && u.protocol !== 'https:') return { host: url, rest: '', secure: false };
    const rest = u.pathname + u.search + u.hash;
    return { host: u.host.replace(/^www\./, ''), rest: rest === '/' ? '' : rest, secure: u.protocol === 'https:' };
  } catch {
    return { host: url, rest: '', secure: false };
  }
}

// ───────────────────────────────────────────────────────────────────────────── the page ↔ extension wire

/** a mouse / key event as the host's page hands it to the extension (already checked, already allowed) */
export type PortalInput =
  | { t: 'mv'; x: number; y: number; mod: number }
  | { t: 'md' | 'mu'; x: number; y: number; b: 0 | 1 | 2; n: number; mod: number }
  | { t: 'wh'; x: number; y: number; dx: number; dy: number; mod: number }
  | { t: 'kd' | 'ku'; key: string; code: string; kc: number; mod: number; pri: boolean; rep: boolean; loc: number }
  | { t: 'tx'; text: string };

/** page → extension. `g` = this comes from a guest (the extension checks where a guest may go) */
export type ExtCmd =
  | { cmd: 'hello' }
  | { cmd: 'open'; sid: string; url: string }
  | { cmd: 'attach' }
  | { cmd: 'input'; e: PortalInput[] }
  | { cmd: 'nav'; a: NavAction; text?: string; g: boolean }
  /** who is at the wheel and under which rule: armed = navigations are checked against the allowed sites */
  | { cmd: 'guard'; armed: boolean; rule: SiteRule }
  /** the host's answer for the navigation on hold; remember = keep the site allowed from now on */
  | { cmd: 'decide'; ok: boolean; remember: boolean }
  | { cmd: 'sites' }
  | { cmd: 'site'; site: string; allow: boolean }
  | { cmd: 'dialog'; id: number; ok: boolean; text?: string }
  | { cmd: 'selection'; cut: boolean }
  /** bring the real tab to the front */
  | { cmd: 'show' }
  | { cmd: 'close' }
  | { cmd: 'ping' };

export interface ExtHello {
  version: string;
  /** 'mac' | 'win' | 'linux' | 'cros' | … (chrome.runtime.getPlatformInfo) */
  os: string;
}

/** extension → page, unasked */
export type ExtEvent =
  | { ev: 'tab'; url: string; title: string; loading: boolean; back: boolean; fwd: boolean; home: boolean }
  | { ev: 'probe'; w: number; h: number; pw: boolean; edit: boolean; video: boolean }
  /** a guest wants the tab on a site the host has not allowed. soft = no page load is waiting: the tab is already there */
  | { ev: 'hold'; url: string; site: string; soft: boolean }
  | { ev: 'unhold' }
  /** a guest's navigation was refused outright (rule 'locked', or not a web address) */
  | { ev: 'refused'; site: string }
  /** a guest's focus was taken out of a password / code / card field: those are the host's to type */
  | { ev: 'secret' }
  | { ev: 'dialog'; d: PortalDialog | null }
  | { ev: 'sites'; list: string[] }
  /** the debugger let go: input no longer reaches the tab ('user' = the host pressed Cancel on Chrome's bar) */
  | { ev: 'detached'; why: 'user' | 'other' }
  /** the tab is gone */
  | { ev: 'closed' };

/** where to get the extension; null = not in a store yet (then the app says so, and DEV shows how to load it) */
export const PORTAL_EXTENSION_URL: string | null = null;

/** the capture handle the portal tab announces, so the host's page can tell it picked the right tab */
export const portalHandle = (sid: string): string => `warren-portal:${sid}`;

/** cursor colors, by PortalPerson.n (a person's own chat-name color wins when they have one) */
export const PORTAL_COLORS = ['#f2f2f3', '#4cc9f0', '#f7b801', '#7ae582', '#c77dff', '#ff8fab', '#80ffdb', '#ffb86b'] as const;
