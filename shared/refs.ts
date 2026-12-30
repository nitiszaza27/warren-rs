// Round 23 — every Warren thing has an address, and one address shows three ways:
//   · in a Warren chat: a card drawn from the app's own live data (features/links/WarrenCard.svelte, GET /refs);
//   · in another app (Discord, iMessage, X, LINE…): its own preview — title, words, picture, the owner's colour
//     (worker/routes/og.ts), with a picture of the page drawn by the Worker (worker/og/);
//   · opened: the owner's page, with that thing on top of it (web/src/features/profile/ProfilePage.svelte).
//
//   /@luna               their page              /u/luna/p/<id>   a post
//   /u/luna/s/<id>       a story (friends only)  /u/luna/h/<id>   a highlight
//   /u/luna/look         their page's look ("use this look")
//
// (round 45: a page is /@luna, the one link somebody puts in a bio, a page of the Worker's own: worker/door/bio.ts. The old
// /u/luna is still read everywhere and answers with a 301.)
//
// The name in the address is for people; a post / story / highlight is found by its id, so an old link still opens
// after a rename (the card and preview always say who it belongs to now).
import type { Highlight, Post, Story, UserLite } from './types';
import { SITE } from './site';

export type RefKind = 'page' | 'post' | 'story' | 'highlight' | 'look';

export type WarrenRef =
  | { kind: 'page'; username: string }
  | { kind: 'look'; username: string }
  | { kind: 'post' | 'story' | 'highlight'; username: string; id: string };

const SEG = { post: 'p', story: 's', highlight: 'h' } as const;
const KIND_OF: Record<string, 'post' | 'story' | 'highlight'> = { p: 'post', s: 'story', h: 'highlight' };
const USERNAME = /^[a-z0-9_.]{1,32}$/i;
const ID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

/** the path of a thing: `/@luna`, `/u/luna/p/<id>` */
export function refPath(r: WarrenRef): string {
  if (r.kind === 'page') return `/@${encodeURIComponent(r.username)}`;
  const base = `/u/${encodeURIComponent(r.username)}`;
  if (r.kind === 'look') return `${base}/look`;
  return `${base}/${SEG[r.kind]}/${r.id}`;
}

/** its full address on `origin` (the browser's own, or the Worker's) */
export function refUrl(r: WarrenRef, origin: string = SITE.url): string {
  return new URL(refPath(r), origin).href;
}

/** `/@luna`, `/u/luna`, `/u/luna/p/<id>` → the thing; null for any other path */
export function parseRefPath(path: string): WarrenRef | null {
  const s = path.replace(/\/+$/, '').split('/');
  const bio = s.length === 2 && /^(?:@|%40)/i.test(s[1]!);
  if (s[0] !== '' || (!bio && (s[1] !== 'u' || s.length < 3 || s.length > 5))) return null;
  let username = bio ? s[1]! : s[2]!;
  try {
    username = decodeURIComponent(username);
  } catch {
    return null;
  }
  if (bio) username = username.slice(1);
  if (!USERNAME.test(username)) return null;
  if (bio) return { kind: 'page', username };
  if (s.length === 3) return { kind: 'page', username };
  if (s.length === 4) return s[3] === 'look' ? { kind: 'look', username } : null;
  const kind = KIND_OF[s[3]!];
  const id = s[4]!.toLowerCase();
  return kind && ID.test(id) ? { kind, username, id } : null;
}

/** Warren's own hosts: the site, plus whatever the page itself is served from (dev, previews) */
export function isOwnHost(host: string, here?: string | null): boolean {
  const h = host.toLowerCase();
  return h === SITE.domain || h === `www.${SITE.domain}` || SITE.aliases.includes(h) || (!!here && h === here.toLowerCase());
}

/** a link → the Warren thing it points at, or null when it is anything else */
export function refOf(raw: string, here?: string | null): WarrenRef | null {
  let u: URL;
  try {
    u = new URL(raw);
  } catch {
    return null;
  }
  if ((u.protocol !== 'https:' && u.protocol !== 'http:') || !isOwnHost(u.host, here)) return null;
  return parseRefPath(u.pathname);
}

export const sameRef = (a: WarrenRef, b: WarrenRef) => refPath(a) === refPath(b);

/** what can be shown of a story to this viewer */
export type StoryState = 'live' | 'ended' | 'friends';

/** GET /refs — the card for one thing, from live data, as this viewer may see it. null = gone / not there / blocked. */
export type RefCard =
  | { kind: 'page' | 'look'; user: UserLite; accent: string | null }
  | { kind: 'post'; user: UserLite; post: Post }
  | { kind: 'story'; user: UserLite; state: StoryState; story: Story | null; at: number }
  | { kind: 'highlight'; user: UserLite; highlight: Highlight };

export interface RefRes {
  card: RefCard | null;
}
