// Round 20 — link previews. A link someone sends (an X post, a TikTok, a song, any page) shows as a card under the
// message. Nothing is stored with the message: each viewer's app asks GET /api/links?url= and the Worker answers
// from its shared cache, or reads the link itself (worker/links/). The viewer's browser never talks to X, TikTok…
// for the card: pictures and videos come through Warren's signed proxy (/ext/…). A player (YouTube, Spotify…) only
// loads the other site when someone presses play (or, for music, when the card scrolls into view).
//
// Adding an app = one provider file in worker/links/providers/ + its row in PROVIDERS below.
import { parseMarkup, type MarkupNode } from './markup';

/** who made the thing behind the link — picks the brand mark and the card's look */
export type ProviderId =
  | 'x'
  | 'youtube'
  | 'tiktok'
  | 'instagram'
  | 'threads'
  | 'bluesky'
  | 'reddit'
  | 'spotify'
  | 'soundcloud'
  | 'ug'
  | 'applemusic'
  | 'twitch'
  | 'vimeo'
  | 'web'
  | 'file';

/**
 * How the card is laid out:
 *  post  — somebody said something (X, Bluesky, Reddit): avatar + name, text, pictures / video, quote, counts
 *  video — a player behind a still (YouTube, TikTok, Twitch, Vimeo; Instagram / Threads when only their own frame works)
 *  audio — a music player that is there right away (Spotify, SoundCloud, Apple Music)
 *  page  — any other page: site, title, description, picture
 *  media — the link IS a picture or a video file
 */
export type LinkKind = 'post' | 'video' | 'audio' | 'page' | 'media';

export interface LinkMedia {
  kind: 'image' | 'video' | 'gif';
  /** proxied (/ext/…) */
  src: string;
  /** still for video / gif (proxied) */
  poster?: string | null;
  width: number | null;
  height: number | null;
  alt?: string | null;
  durationMs?: number | null;
}

export interface LinkPerson {
  name: string;
  /** without the @ */
  handle?: string | null;
  /** proxied */
  avatar?: string | null;
  url?: string | null;
  verified?: boolean;
}

export interface LinkPlayer {
  /** the other site's player. `{parent}` is replaced with the page's hostname (Twitch wants it) */
  src: string;
  /** width / height of the frame; or a fixed `height` in px for music players */
  aspect?: number | null;
  height?: number | null;
}

export interface LinkStats {
  likes?: number | null;
  replies?: number | null;
  reposts?: number | null;
  views?: number | null;
}

export interface LinkPreview {
  /** the link to open */
  url: string;
  provider: ProviderId;
  kind: LinkKind;
  /** "X", "YouTube", the page's own site name, or its host */
  site: string;
  /** #rrggbb — a page's theme-color; providers use their own */
  color?: string | null;
  author?: LinkPerson | null;
  title?: string | null;
  /** post body / page description — plain text, the card links @handles, #tags and URLs itself */
  text?: string | null;
  media?: LinkMedia[];
  /** page: a big picture under the text (true) or a small one beside it (false) */
  large?: boolean;
  player?: LinkPlayer | null;
  /** round 49: a song of UG COLDTER: its number there. No player of theirs is loaded: the app plays the sound itself (engine/live/src/show.ts) */
  track?: string | null;
  /** when it was posted (ms) */
  at?: number | null;
  stats?: LinkStats | null;
  /** a post it quotes, or the page a post links to */
  quote?: LinkPreview | null;
  /** "Replying to @…" */
  replyTo?: string | null;
  /** the other site marked it sensitive: pictures stay blurred until tapped */
  sensitive?: boolean;
  /** a video's length (ms), drawn on its still */
  durationMs?: number | null;
}

export interface LinksRes {
  preview: LinkPreview | null;
}

export const LINKS = {
  /** cards under one message (Discord shows up to 5; a chat line with more links than this is a list, not a share) */
  perMessage: 3,
  /** longest URL looked at */
  urlMax: 2048,
  titleMax: 300,
  textMax: 1200,
  /** pictures in one post card */
  mediaMax: 4,
} as const;

/** Brand name + color for each provider (the card's mark and its accent). */
export const PROVIDERS: Record<ProviderId, { name: string; color: string }> = {
  x: { name: 'X', color: '#e7e9ea' },
  youtube: { name: 'YouTube', color: '#ff0033' },
  tiktok: { name: 'TikTok', color: '#ff2c55' },
  instagram: { name: 'Instagram', color: '#e1306c' },
  threads: { name: 'Threads', color: '#f3f5f7' },
  bluesky: { name: 'Bluesky', color: '#1185fe' },
  reddit: { name: 'Reddit', color: '#ff4500' },
  spotify: { name: 'Spotify', color: '#1ed760' },
  soundcloud: { name: 'SoundCloud', color: '#ff5500' },
  ug: { name: 'UG COLDTER', color: '#ffffff' },
  applemusic: { name: 'Apple Music', color: '#fa2d48' },
  twitch: { name: 'Twitch', color: '#9146ff' },
  vimeo: { name: 'Vimeo', color: '#17d5ff' },
  web: { name: 'Link', color: '#3a3a40' },
  file: { name: 'File', color: '#3a3a40' },
};

/** http(s), has a host, not too long — the shape the API accepts */
export function isWebUrl(raw: string): URL | null {
  if (!raw || raw.length > LINKS.urlMax) return null;
  try {
    const u = new URL(raw);
    if ((u.protocol !== 'http:' && u.protocol !== 'https:') || !u.hostname || u.username || u.password) return null;
    return u;
  } catch {
    return null;
  }
}

/** Short count the way the apps write it: 950 · 1.2K · 34K · 1.5M */
export function shortCount(n: number): string {
  if (n < 1000) return String(n);
  const [d, s] = n < 1e6 ? [1e3, 'K'] : n < 1e9 ? [1e6, 'M'] : [1e9, 'B'];
  const v = n / d;
  return (v < 10 ? Math.floor(v * 10) / 10 : Math.floor(v)).toString() + s;
}

function walk(nodes: MarkupNode[], out: string[], hidden: boolean) {
  for (const n of nodes) {
    if (n.type === 'link') {
      if (!hidden && !out.includes(n.href)) out.push(n.href);
    } else if ('children' in n) {
      walk(n.children, out, hidden || (n.type === 'fx' && n.effect === 'spoiler'));
    }
  }
}

/**
 * The links in a message that get a card: real links (not in code, not inside a spoiler), not written as <url>
 * (Discord's "no preview" form), the first LINKS.perMessage of them.
 */
export function linksIn(content: string): string[] {
  const all: string[] = [];
  walk(parseMarkup(content), all, false);
  if (!all.length) return all;
  const muted = new Set<string>();
  for (const m of content.matchAll(/<(https?:\/\/[^\s<>]+)>/g)) {
    try {
      muted.add(new URL(m[1]!).href);
    } catch {
      /* not a URL */
    }
  }
  return all.filter((u) => !muted.has(u)).slice(0, LINKS.perMessage);
}

/** the message is one link and nothing else (its card can stand in for the text) */
export function onlyLink(content: string): string | null {
  const s = content.trim();
  if (!/^https?:\/\/\S+$/i.test(s)) return null;
  const l = linksIn(s);
  return l.length === 1 ? l[0]! : null;
}
