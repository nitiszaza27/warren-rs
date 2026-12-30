// Gateway frames. FROZEN after Phase 0 — see ARCHITECTURE.md §7.2.
import type {
  CallState,
  Channel,
  ID,
  Message,
  PostComment,
  Presence,
  GroupAsk,
  ReadyPayload,
  Relationship,
  Rest,
  SetStatus,
  Story,
  UserLite,
} from './types';
import type { Crew, CrewCall, CrewPerson, CrewWatch, CrewWeb } from './crews';
import type { Note } from './notes';
import type { WatchBody, WatchState } from './watch';
import type { PortalInfo, PortalSignal } from './portal';

/** Server → client. Sent as JSON text frames. */
export type GatewayEvent =
  | { t: 'READY'; d: ReadyPayload }
  | { t: 'MESSAGE_CREATE'; d: Message & { nonce?: string } }
  | { t: 'MESSAGE_UPDATE'; d: Message }
  /** `last` (round 35): only when it was the conversation's newest message — the newest one now, null when none is left */
  | { t: 'MESSAGE_DELETE'; d: { channelId: ID; id: ID; last?: ID | null } }
  | { t: 'REACTION_ADD'; d: { channelId: ID; messageId: ID; emoji: string; userId: ID } }
  | { t: 'REACTION_REMOVE'; d: { channelId: ID; messageId: ID; emoji: string; userId: ID } }
  | { t: 'TYPING_START'; d: { channelId: ID; userId: ID; at: number } }
  | { t: 'PRESENCE_UPDATE'; d: Presence }
  | { t: 'CHANNEL_CREATE'; d: Channel }
  | { t: 'CHANNEL_UPDATE'; d: Channel }
  /** round 49, `aside`: I took it out of my own list, on whatever machine. Nothing of it is gone, and it is back with the next message */
  | { t: 'CHANNEL_DELETE'; d: { id: ID; aside?: true } }
  /** round 45: a friend asks me back into a group I left; and: that is over (I answered on another machine, the group is gone) */
  | { t: 'GROUP_ASK'; d: GroupAsk }
  | { t: 'GROUP_ASK_END'; d: { channelId: ID } }
  /** read marker moved (sync across the user's tabs) */
  | { t: 'CHANNEL_ACK'; d: { channelId: ID; messageId: ID } }
  | { t: 'RELATIONSHIP_ADD'; d: Relationship }
  | { t: 'RELATIONSHIP_REMOVE'; d: { userId: ID } }
  /** profile / avatar / chat style changed. Round 45: `page` when it was my own page (GET /me/page), with its new rev; round 55: `side`, which of mine it
   *  is now (§28) */
  | { t: 'USER_UPDATE'; d: UserLite & { page?: number; side?: string } }
  /** round 55: what my pages are called, when each begins, or one that waits is another by now (GET /me/sides). `rev`: of the page document */
  | { t: 'SIDES'; d: { rev?: number } }
  /** round 45: this line is about to be closed because its login ended (docs/api.md §1). `t` comes first in the frame */
  | { t: 'ENDED'; d: Record<string, never> }
  | { t: 'CALL_RING'; d: CallState & { callerId: ID } }
  | { t: 'CALL_UPDATE'; d: CallState }
  | { t: 'CALL_END'; d: { channelId: ID } }
  | { t: 'STORY_CREATE'; d: { userId: ID; storyId: ID } }
  | { t: 'STORY_DELETE'; d: { userId: ID; storyId: ID } }
  /** round 15 — a conversation's watch together changed (state null = it is over; `by` ended it). `now` = server
   *  clock when sent. To every member, watching or not (the chat card and the "watching now" bar read it). */
  | { t: 'WATCH_UPDATE'; d: { channelId: ID; state: WatchState | null; now: number; by?: ID } }
  /** round 53 — the answer to WATCH `n`, to the line it came over and no other: how it is now, or why not (`no`: a code of POST /channels/:id/watch) */
  | { t: 'WATCH_DID'; d: { channelId: ID; n: number; now: number } & ({ state: WatchState | null; inside: boolean } | { no: string }) }
  /** round 16 — a conversation's shared browser opened, changed or closed (portal null = closed; `by` closed it).
   *  To every member, in it or not. shared/portal.ts */
  | { t: 'PORTAL_UPDATE'; d: { channelId: ID; portal: PortalInfo | null; by?: ID } }
  /** round 27 — live reactions: somebody sent `n` of `emoji` (one burst a second at most, taps batched). Not stored;
   *  to the conversation's other members. shared/bursts.ts */
  | { t: 'BURST'; d: { channelId: ID; userId: ID; emoji: string; n: number; /** round 50 (shared/bursts.ts) */ photo?: string } }
  /** round 38 — a friend came into my room (a chat with me, or my page inside the app), or left it */
  | { t: 'VISIT'; d: { userId: ID; on: boolean } }
  /** round 46 — a crew I came into, or what is mine in it changed (my ranks, what I may, whether I am quiet). Whole, as GET /crews/:id gives it */
  | { t: 'CREW'; d: { crew: Crew } }
  /** …something about it changed for everybody (its name, talks, ranks, page): ask for it again when it is looked at */
  | { t: 'CREW_CHANGED'; d: { id: ID } }
  /** …I am not in it any more, or it is gone */
  | { t: 'CREW_GONE'; d: { id: ID } }
  /** …somebody came, went, or has other ranks. To whoever has the crew open (VISIT `c`) */
  | { t: 'CREW_PERSON'; d: { crewId: ID; members: number; userId: ID; person: CrewPerson | null } }
  /** …how many are here now, and who stands in which talk (three of each; talks not everybody sees are left out). Same people */
  | { t: 'CREW_HERE'; d: { crewId: ID; here: number; rooms: Record<ID, UserLite[]> } }
  /** …round 47: who is in the call of one of its talks now; null: nobody any more. To whoever may see that talk */
  | { t: 'CREW_CALL'; d: { crewId: ID; roomId: ID; call: CrewCall | null } }
  /** …and what is on there, with who is at it. Same people */
  | { t: 'CREW_WATCH'; d: { crewId: ID; roomId: ID; watch: CrewWatch | null } }
  /** round 49: …and the browser that is open there, with who is in it. Same people */
  | { t: 'CREW_WEB'; d: { crewId: ID; roomId: ID; web: CrewWeb | null } }
  /** …I was called in a talk of it: by name, by a rank of mine, or everybody was. It comes with the message, or right after */
  | { t: 'CREW_NAMED'; d: { crewId: ID; channelId: ID; messageId: ID } }
  /** …somebody posted on its board, or something was taken off it. Same people */
  | { t: 'CREW_POST'; d: { crewId: ID; postId: ID; gone?: true } }
  /** round 47: whom I am having a rest from now, all of them: something about it changed on one of my machines (docs/api.md §21) */
  | { t: 'RESTS'; d: { rests: Rest[] } }
  /** round 47: somebody put a story up for the crew, whole; or one is not there any more. To all of its people, a little later to those who do not look at it */
  | { t: 'CREW_STORY'; d: { crewId: ID; story: Story } }
  | { t: 'CREW_STORY_GONE'; d: { crewId: ID; storyId: ID } }
  /** round 46: the bell (docs/api.md §15). `note` replaces one with the same id; `new`: the number on the bell now */
  | { t: 'NOTE'; d: { note: Note; new: number } }
  | { t: 'NOTES_SEEN'; d: { at: number; new: number } }
  /** round 47: something was said under a post, taken back, or answered with an emoji. To whoever has the post open (VISIT `p`), and to all my
   *  own lines when it was me; `nonce`: the name I sent it with. `n`: how many have that emoji there now; `me`: I put it there, or took it back */
  | { t: 'COMMENT_CREATE'; d: PostComment & { nonce?: string } }
  | { t: 'COMMENT_DELETE'; d: { postId: ID; id: ID } }
  | { t: 'COMMENT_REACT'; d: { postId: ID; id: ID; emoji: string; n: number; me?: boolean } }
  /** round 16 — one step of the device-to-device handshake between a portal's host and one viewer's tab (`peer`) */
  | { t: 'PORTAL_SIGNAL'; d: { channelId: ID; sid: string; from: ID; peer: string; data: PortalSignal } };

export type GatewayEventType = GatewayEvent['t'];
export type GatewayEventOf<T extends GatewayEventType> = Extract<GatewayEvent, { t: T }>;

/**
 * Client → server. JSON text frames, except the heartbeat which is the raw
 * string "ping" (answered with "pong" by setWebSocketAutoResponse).
 */
export type ClientOp =
  | { op: 'PRESENCE_SET'; d: { status: SetStatus } }
  /** user did something; resets the idle timer */
  | { op: 'ACTIVITY' }
  /** round 34: read up to message `m` of conversation `c` — what POST /channels/:id/ack does, over the socket that
   *  is already open (no request, no session lookup). Sent only to a gateway whose READY lists it in `ops`. */
  | { op: 'ACK'; d: { c: string; m: string } }
  /** round 34: typing in conversation `c` — what POST /channels/:id/typing does. Same condition. */
  | { op: 'TYPING'; d: { c: string } }
  /** round 38: this tab is in `u`'s room now (null = in nobody's). Same condition. Round 46: `c`: the talk of a crew that is open now, or the
   *  crew itself when its front is; null: neither. Whoever does not say so gets what is said there some seconds late (do/CrewDO.ts).
   *  Round 47: `p`: the post that is open now; what is said under it comes only to whoever says so (worker/post-open.ts) */
  | { op: 'VISIT'; d: { u: string | null; c?: string | null; p?: string | null } }
  /** round 53: something was pressed in what is on together in conversation `c`: `b` as in POST /channels/:id/watch, but only what LINE_OPS names, and only from somebody who is at it. Answered with
   *  WATCH_DID and the same `n`. No request, no session, no look into the database between the finger and the others. Same condition as ACK. */
  | { op: 'WATCH'; d: { c: string; n: number; b: WatchBody } };

/** what a gateway of this version takes over the socket besides presence (READY.ops) */
export const GATEWAY_OPS = ['ACK', 'TYPING', 'VISIT', 'WATCH'] as const;

export const HEARTBEAT_PING = 'ping';
export const HEARTBEAT_PONG = 'pong';
export const HEARTBEAT_INTERVAL_MS = 30_000;
