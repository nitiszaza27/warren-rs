// Round 46: crews (แก๊ง). The shapes, and the one place that says what somebody in a crew may do (docs/api.md §14).
//
// Simple on purpose. Everybody has the bottom rank; other ranks lie above it in an order. A rank is eight switches. The owner may
// everything and cannot be put out. Two rules hold for all the rest:
//   · somebody may only touch people and ranks below their own highest one;
//   · nobody gives what they may not do themselves: not in a rank they make or change, and not by giving somebody (or themselves) one
//     that may more than they do.
// A talk asks two questions, who sees it and who may write in it. Whoever may make talks sees all of them and writes in all of them.
import type { ChatTheme } from './chatTheme';
import type { ID, Story, UserLite } from './types';
import type { WatchSrc } from './watch';

/** What a rank may do: `post` on the board · `invite` people · make and change `rooms` · `tidy`: delete what others wrote, pin · `keep`: let in,
 *  hush, put out, ban · `dress`: the page, name and picture of the crew · `ranks`: give and change them · `all`: call everybody */
export const CREW_CAN = ['post', 'invite', 'rooms', 'tidy', 'keep', 'dress', 'ranks', 'all'] as const;
export type CrewCan = (typeof CREW_CAN)[number];
export const CREW_JOIN = ['open', 'ask', 'invite'] as const;
export type CrewJoin = (typeof CREW_JOIN)[number];
export const CREW_NOTIFY = ['all', 'mentions', 'none'] as const;
export type CrewNotify = (typeof CREW_NOTIFY)[number];

export const CREW = {
  name: 40,
  about: 500,
  rules: 8,
  rule: 200,
  members: 2000,
  /** how many one person can be in, and have made */
  each: 50,
  owned: 10,
  rooms: 30,
  roomName: 40,
  ranks: 12,
  rankName: 24,
  pins: 3,
  invites: 20,
  /** seconds between two messages of one person, at most */
  slow: 3600,
  hushMinutes: 28 * 24 * 60,
  /** a rank with more people than this is called only by whoever may call everybody */
  callRank: 25,
  /** round 47: how many stories are gone through at once, how many of them one person can have there, and for how many crews one story can be */
  stories: 200,
  storiesEach: 20,
  storyCrews: 10,
  /** round 47: so many in one call, and so many faces of them for whoever is not in it */
  inCall: 25,
  callFaces: 6,
} as const;
/** what the bottom rank and the second one of a new crew may do */
export const NEW_BASE: CrewCan[] = ['post', 'invite'];
export const NEW_KEEPER: CrewCan[] = ['post', 'invite', 'rooms', 'tidy', 'keep', 'all'];

// ---------- may they? ----------

/** a rank as the rules need it. In a list the highest comes first; the last one has `base` and is everybody's */
export interface RankRule {
  id: ID;
  can: readonly CrewCan[];
  base?: boolean;
}
export interface CrewStanding {
  owner?: boolean;
  /** (without the bottom one) */
  ranks: readonly ID[];
  hushedUntil?: number | null;
}
export interface RoomRule {
  /** null: everybody; else whoever has one of these ranks */
  see: ID[] | null;
  say: ID[] | null;
}

export type CrewAsk =
  /** one of the eight switches */
  | { do: CrewCan }
  /** see a talk; write in it, and react there */
  | { do: 'see' | 'say'; room: RoomRule }
  /** write under a post, give it a heart */
  | { do: 'answer' }
  /** delete or pin what `whose` wrote */
  | { do: 'remove'; whose: CrewStanding }
  /** keep somebody quiet for a while, put them out, ban them */
  | { do: 'hush' | 'putOut'; whom: CrewStanding }
  /** what ranks somebody has from now on, all of them; `self`: it is me */
  | { do: 'give'; whom: CrewStanding; ranks: readonly ID[]; self?: boolean }
  /** a new rank (it comes right above the bottom one) */
  | { do: 'makeRank'; can: readonly CrewCan[] }
  | { do: 'changeRank'; rank: ID; can?: readonly CrewCan[] }
  | { do: 'dropRank'; rank: ID }
  /** all but the bottom one, the highest first */
  | { do: 'orderRanks'; ranks: readonly ID[] }
  /** what was done to whom */
  | { do: 'log' }
  | { do: 'hand' | 'end' }
  | { do: 'leave' };

/** Why not. `above`: that person or rank is not below them. `more`: they would give, or take away, what they may not do themselves */
export type CrewNo = 'not_in' | 'hushed' | 'may_not' | 'above' | 'more' | 'owner_only' | 'owner_stays' | 'unknown_rank' | 'base_rank';

const OWNER = Infinity;
/** How high somebody stands: 1 for whoever has only the bottom rank. (A rank that is gone counts for nothing.) */
export function crewHeight(ranks: readonly RankRule[], who: CrewStanding): number {
  if (who.owner) return OWNER;
  const top = ranks.findIndex((r) => !r.base && who.ranks.includes(r.id));
  return top < 0 ? 1 : ranks.length - top;
}
const heightOf = (ranks: readonly RankRule[], rank: number) => ranks.length - rank;

/** the switches somebody has, from all of their ranks */
export function crewCan(ranks: readonly RankRule[], who: CrewStanding): CrewCan[] {
  if (who.owner) return [...CREW_CAN];
  const mine = ranks.filter((r) => r.base || who.ranks.includes(r.id));
  return CREW_CAN.filter((c) => mine.some((r) => r.can.includes(c)));
}

/** May this person do that? `me` null: not in the crew. The one answer to it, for the server and for the apps. */
export function crewMay(ranks: readonly RankRule[], me: CrewStanding | null, ask: CrewAsk, now: number): true | CrewNo {
  if (!me) return 'not_in';
  const can = crewCan(ranks, me);
  const has = (c: CrewCan) => can.includes(c);
  const mine = crewHeight(ranks, me);
  const hushed = !me.owner && (me.hushedUntil ?? 0) > now;
  const below = (who: CrewStanding) => crewHeight(ranks, who) < mine;
  const listed = (ids: readonly ID[] | null) => ids === null || me.owner === true || has('rooms') || ids.some((id) => me.ranks.includes(id) || ranks.some((r) => r.base && r.id === id));

  switch (ask.do) {
    case 'post':
    case 'invite':
    case 'all':
      return hushed ? 'hushed' : has(ask.do) || 'may_not';
    case 'rooms':
    case 'tidy':
    case 'keep':
    case 'dress':
    case 'ranks':
      return has(ask.do) || 'may_not';
    case 'see':
      return listed(ask.room.see) || 'may_not';
    case 'say':
      if (!listed(ask.room.see)) return 'may_not';
      return hushed ? 'hushed' : listed(ask.room.say) || 'may_not';
    case 'answer':
      return hushed ? 'hushed' : true;
    case 'remove':
      return !has('tidy') ? 'may_not' : below(ask.whose) || 'above';
    case 'hush':
    case 'putOut':
      return !has('keep') ? 'may_not' : below(ask.whom) || 'above';
    case 'give': {
      if (!has('ranks')) return 'may_not';
      if (!ask.self && !below(ask.whom)) return 'above';
      const [had, next] = [new Set(ask.whom.ranks), new Set(ask.ranks)];
      for (const id of new Set([...had, ...next])) {
        if (had.has(id) && next.has(id)) continue;
        const at = ranks.findIndex((r) => r.id === id);
        // (one that is gone may be left out, and not given)
        if (at < 0) {
          if (next.has(id)) return 'unknown_rank';
          continue;
        }
        if (ranks[at]!.base) return 'base_rank';
        if (heightOf(ranks, at) >= mine) return 'above';
        // (a rank can lie below theirs and may more. To take it is always possible, to give it is to give what they do not have)
        if (next.has(id) && !ranks[at]!.can.every(has)) return 'more';
      }
      return true;
    }
    case 'makeRank':
      if (!has('ranks')) return 'may_not';
      // (it lies above the bottom one, so whoever has only that one has nothing below them to make)
      if (mine < 2) return 'above';
      return ask.can.every(has) || 'more';
    case 'changeRank':
    case 'dropRank': {
      if (!has('ranks')) return 'may_not';
      const at = ranks.findIndex((r) => r.id === ask.rank);
      if (at < 0) return 'unknown_rank';
      if (heightOf(ranks, at) >= mine) return 'above';
      if (ask.do === 'dropRank') return ranks[at]!.base ? 'base_rank' : true;
      const [was, next] = [ranks[at]!.can, ask.can ?? ranks[at]!.can];
      return CREW_CAN.every((c) => was.includes(c) === next.includes(c) || has(c)) || 'more';
    }
    case 'orderRanks': {
      if (!has('ranks')) return 'may_not';
      const now = ranks.filter((r) => !r.base).map((r) => r.id);
      if (ask.ranks.length !== now.length || new Set(ask.ranks).size !== now.length || !ask.ranks.every((id) => now.includes(id))) return 'unknown_rank';
      return now.every((id, i) => id === ask.ranks[i] || heightOf(ranks, i) < mine) || 'above';
    }
    case 'log':
      return has('keep') || has('tidy') || has('rooms') || has('ranks') || 'may_not';
    case 'hand':
    case 'end':
      return me.owner === true || 'owner_only';
    case 'leave':
      return me.owner ? 'owner_stays' : true;
  }
}

// ---------- what goes over the line ----------

export interface CrewRank {
  id: ID;
  name: string;
  /** "#rrggbb" */
  colour: string | null;
  can: CrewCan[];
  base?: true;
  /** how many have it */
  n: number;
}
export interface CrewRoom {
  /** also the id of its channel: the routes of a conversation are the ones there are */
  id: ID;
  name: string;
  /** the look a conversation has (ChatTheme) */
  look: ChatTheme | null;
  see: ID[] | null;
  say: ID[] | null;
  /** seconds between two messages of one person; 0: none. Not for whoever may make talks or tidy */
  slow: number;
  /** whether I may write in it now */
  maySay: boolean;
  /** something in it I have not read. (How much is not counted: that would be a question to every talk, every time.) */
  unread: boolean;
  /** how many times I was called in there since I last read it */
  named: number;
  muted: boolean;
  last: { id: ID; by: ID; name: string; text: string; at: number } | null;
  lastReadMessageId: ID | null;
  /** some of those who are in there now */
  here: UserLite[];
  /** round 47: people talk in there just now. Missing: nobody does */
  call?: CrewCall;
  /** round 47: something is on in there, and these watch or listen to it together. Missing: nothing is */
  watch?: CrewWatch;
  /** round 49: a browser is open in there, and these are in it. Missing: none is */
  web?: CrewWeb;
}
/** The browser that is open in a talk (docs/api.md §26) */
export interface CrewWeb extends CrewCall {
  sid: string;
}
/** What is on in a talk, and who is at it, for whoever may come (docs/api.md §22) */
export interface CrewWatch extends CrewCall {
  title: string;
  src: WatchSrc;
  art: string | null;
}
/** Who is in the call of a talk, for whoever may come in (docs/api.md §17) */
export interface CrewCall {
  /** how many. (Somebody I have a block with is not in it, for me) */
  n: number;
  /** when it began */
  since: number;
  /** the first of them, CREW.callFaces at most */
  who: UserLite[];
}
export interface CrewMe {
  ranks: ID[];
  can: CrewCan[];
  owner?: true;
  notify: CrewNotify;
  hushedUntil?: number;
}
export interface CrewLite {
  id: ID;
  handle: string;
  name: string;
  iconUrl: string | null;
  /** of its page; null: it has none yet */
  year: string | null;
  hue: number;
  members: number;
}
/** round 47: the stories of a crew in short (docs/api.md §20). `new`: how many I have not seen. `first`: the one it begins with for me */
export interface CrewStories {
  n: number;
  new: number;
  at: number;
  first: Story;
}
export interface Crew extends CrewLite {
  about: string;
  /** the page document (§4). Only where one crew is asked for; missing in a list */
  page?: unknown;
  /** its `rev`, for a change */
  pageRev?: number;
  join: CrewJoin;
  listed: boolean;
  rules: string[];
  ownerId: ID;
  /** how many others are here now: never you */
  here: number;
  faces: UserLite[];
  lastAt: number;
  ranks: CrewRank[];
  rooms: CrewRoom[];
  me: CrewMe | null;
  /** I asked to come in, and nobody has answered yet */
  asked?: true;
  /** how many wait to be let in: for whoever may */
  asks?: number;
  /** missing: there are none just now, or I am not in it */
  stories?: CrewStories;
}
export interface CrewPerson {
  user: UserLite;
  ranks: ID[];
  owner?: true;
  joinedAt: number;
  /** for whoever may keep, and for themselves */
  hushedUntil?: number;
  here?: true;
}
