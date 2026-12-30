// REST contract. FROZEN after Phase 0 — see ARCHITECTURE.md §7.1.
// Keys are "METHOD /path" relative to /api. Path params use :name.
// Errors: non-2xx with ApiErrorBody ({ error: { code, message, fields? } }).
// Mutations must send the header `X-Warren: 1` (web/src/lib/api.ts does this).
import type {
  AiConnection,
  CallState,
  Channel,
  CreateStoryBody,
  DevEmail,
  GifResult,
  GroupAsk,
  GuestbookEntry,
  Highlight,
  ID,
  IceServer,
  Me,
  Message,
  Post,
  PostComment,
  Profile,
  ProfileEra,
  ProfileFull,
  ProfileLine,
  MyStanding,
  ReportBody,
  ProfilePatch,
  Relationship,
  Rest,
  RelationshipType,
  SendMessageBody,
  Story,
  StoryFeedEntry,
  StoryViewerEntry,
  Upload,
  UserLite,
  UserSettings,
} from './types';
import type { ChatTheme } from './chatTheme';
import type { FoundVideo, ShelfVideo, UgShelf, WatchBody, WatchRes, WatchShelf } from './watch';
import type { LinksRes } from './links';
import type { RefRes } from './refs';

export interface RegisterBody {
  /** round 56: may be left out. Without one a forgotten password cannot be made anew; it can be added later (PATCH /me) */
  email?: string;
  displayName: string;
  username: string;
  password: string;
  /** YYYY-MM-DD */
  dateOfBirth: string;
  /** launch: the one-time "I'm a person" token from Cloudflare Turnstile (web/src/lib/human.ts); only checked in production */
  human?: string;
  /** round 21: id of the user whose page this sign-up started from (worker/via.ts) */
  via?: string;
}

/** launch: what this server can do — the app hides what it cannot (calls need Realtime keys, GIFs a GIPHY key) */
export interface ServerFeatures {
  calls: boolean;
  gifs: boolean;
}

export interface MePatch {
  displayName?: string;
  username?: string;
  email?: string;
  password?: string;
  /** required when changing email or password */
  currentPassword?: string;
}

type Ok = { ok: true };

/** round 13: one search result — `relationship` is mine with them (null = none yet) */
export interface PersonHit {
  user: UserLite;
  relationship: Exclude<RelationshipType, 'blocked'> | null;
}
/** round 13: someone I may know, and why: friends we share, and / or a wall one of us signed */
export interface PersonSuggestion {
  user: UserLite;
  mutuals: number;
  wall: boolean;
  /** round 21: on the Top 8 of the person whose page I joined from */
  via?: boolean;
  /** round 45: we have nothing to do with each other; they said that new people may come across their page */
  open?: boolean;
}

/** round 50: something that was said, with the words one looked for in it */
export interface FoundMessage {
  id: ID;
  channelId: ID;
  /** it was said in a talk of this crew */
  crewId?: ID;
  /** in a chat of two: who the other one is */
  with?: UserLite;
  by: UserLite;
  /** as it is read, in one line: what is before the words, the words as they stand there, what is after them. Cut at both ends, with … where it was */
  line: [before: string, found: string, after: string];
  createdAt: number;
}

/** round 45, GET /home: everything the app's first screen needs. Each part is what its own route answers. */
export interface HomeRes {
  me: Me;
  profile: Profile;
  settings: UserSettings;
  features: ServerFeatures;
  channels: Channel[];
  relationships: Relationship[];
  /** GET /profiles/by-ids: me first, then who I talked with last, then other friends; LIMITS.profilesBatch at most */
  profiles: ProfileFull[];
  /** `feed` of GET /stories/feed */
  stories: StoryFeedEntry[];
  /** GET /feed, its first page */
  posts: Post[];
  suggestions: PersonSuggestion[];
  /** groups I left and am asked back into */
  groupAsks: GroupAsk[];
  /** round 46: the crews I am in, without their pages (docs/api.md §14) */
  crews: import('./crews').Crew[];
  /** …and how many notes are new, for the bell (§15) */
  notes: { new: number };
  /** round 47: whom I am having a rest from (§21). Missing: a server from before it, which has no such thing */
  rests?: Rest[];
  /** round 49: chats of two I took out of my list (DELETE /channels/:id), the last ones first: they are not in `channels`, and still there. Missing: none */
  aside?: { id: ID; userId: ID; lastMessageId: ID | null }[];
  /** round 55: my pages, when I have more than one, and when each begins (§28) */
  sides?: import('./sides').Sides;
  /** the server's clock */
  /** where this server is, `https://warren.watsocial.net`: an address that begins with it is one of its own */
  site: string;
  at: number;
  /** something was decided about me that I have not read (GET /me/standing). Missing = nothing */
  notice?: true;
}

export interface ApiRoutes {
  // ---- Auth & account (A1)
  'POST /auth/register': { body: RegisterBody; res: { me: Me } };
  'POST /auth/login': { body: { login: string; password: string }; res: { me: Me } };
  /** a guest who logs out is deleted for good: nobody can sign in to it again. Warn first */
  'POST /auth/logout': { res: Ok };
  /** round 5: "Connect now" — a guest account, signed in right away. Deleted when it logs out, and after 14 days without being
   *  used (LIMITS.guestTtlDays, `me.guestUntil`), unless it is claimed */
  /** (round 56: both may be left out. Without a name they are "แขก 4821") */
  'POST /auth/guest': { body: { displayName?: string; dateOfBirth?: string; human?: string; via?: string }; res: { me: Me } };
  /** round 5: turn the signed-in guest into a normal account */
  /** (round 56: `email` may be left out; `dateOfBirth` is needed when `me.dateOfBirth` is '') */
  'POST /auth/guest/claim': { body: { email?: string; username: string; password: string; dateOfBirth?: string }; res: { me: Me } };
  'GET /me': { res: { me: Me; profile: Profile; settings: UserSettings; features?: ServerFeatures } };
  /** round 45: the first screen in one request (docs/api.md §3) */
  'GET /home': { res: HomeRes };
  /** launch: delete my account for good. A real account sends its password; a guest sends nothing. */
  'POST /me/delete': { body: { password?: string }; res: Ok };
  /** round 24: the welcome after sign-up was finished or put off (Me.onboarding) */
  'POST /me/onboarding': { body: { how: 'made' | 'skipped' }; res: Ok };
  'POST /auth/verify': { body: { token: string }; res: Ok };
  'POST /auth/verify/resend': { res: Ok };
  'POST /auth/forgot': { body: { email: string }; res: Ok };
  'POST /auth/reset': { body: { token: string; password: string }; res: Ok };
  'PATCH /me': { body: MePatch; res: { me: Me } };
  'PATCH /me/settings': { body: Partial<UserSettings>; res: { settings: UserSettings } };
  'GET /users/:id': { res: { user: UserLite } };
  'GET /dev/mailbox': { res: { emails: DevEmail[] } };
  'POST /dev/seed': { res: { users: { username: string; email: string; password: string }[] } };

  // ---- Relationships (A1)
  'GET /relationships': { res: { relationships: Relationship[] } };
  'POST /relationships': { body: { username: string }; res: { relationship: Relationship } };
  'PUT /relationships/:userId': { res: { relationship: Relationship } };
  'DELETE /relationships/:userId': { res: Ok };
  'PUT /relationships/:userId/block': { res: { relationship: Relationship } };
  /** round 47: a rest from somebody, and a post that is not to come by again (docs/api.md §21). `hours: null`: until I end it */
  'GET /rests': { res: { rests: Rest[] } };
  'PUT /rests/:userId': { body: { hours: number | null }; res: { rests: Rest[] } };
  'DELETE /rests/:userId': { res: { rests: Rest[] } };
  'PUT /posts/:id/hide': { res: Ok };
  'DELETE /posts/:id/hide': { res: Ok };
  /** round 13: nudge the conversation. 429 `nudge_cooldown` while my last one there is younger than cooldownMs. */
  'POST /channels/:id/nudge': { res: { ok: true; cooldownMs: number } };
  /** round 15: watch together (shared/watch.ts). GET = what is on (state null = nothing). POST = one change; errors:
   *  400 bad_link / not_embeddable / not_found / queue_full, 403 not_watching / cannot_message, 404 no_watch,
   *  409 busy (something else is on — join it). */
  'GET /channels/:id/watch': { res: WatchRes };
  'POST /channels/:id/watch': { body: WatchBody; res: WatchRes };
  /** round 15: a YouTube link's title before you start it (the picker's preview); same 400s as POST */
  'GET /watch/lookup': { query: { url: string }; res: { video: FoundVideo } };
  /** round 15: the picker's shelves (watched here, lately in my chats, titles of links sent here: sent=id,id…) */
  'GET /channels/:id/watch/shelf': { query: { sent?: string; kind?: 'watch' | 'listen' }; res: WatchShelf };
  /** round 21: listen together — UG COLDTER's songs: hot + new (no q), or what the words find (q) */
  'GET /listen/ug': { query: { q?: string }; res: UgShelf };
  /** round 15: search YouTube (configured false without a YOUTUBE_API_KEY) */
  'GET /watch/search': { query: { q: string }; res: { results: ShelfVideo[]; configured: boolean } };
  /** round 20: the card for a link in a message (shared/links.ts; preview null = nothing to show) */
  'GET /links': { query: { url: string }; res: LinksRes };
  /** round 23: the card for a Warren address (/u/luna/p/<id>…) as I may see it — shared/refs.ts */
  'GET /refs': { query: { path: string }; res: RefRes };
  // round 13 — finding people (login required; a UserLite and how I stand with them, nothing more)
  /** at least 2 characters; never anyone blocked in either direction. Round 45: part of a name finds people there is a tie
   *  with, and those who said yes to `discover`; everybody else only the whole username. Say so beside the field, always */
  'GET /users/search': { query: { q: string }; res: { results: PersonHit[] } };
  /** people I may know: friends of my friends, people on my wall or whose wall I signed. Often empty. */
  'GET /relationships/suggestions': { res: { suggestions: PersonSuggestion[] } };

  // ---- Channels & messages (A1)
  'GET /channels': { res: { channels: Channel[] } };
  'POST /channels/dm': { body: { userId: ID }; res: { channel: Channel } };
  'POST /channels/group': { body: { userIds: ID[]; name?: string; nonce?: string }; res: { channel: Channel } };
  // ---- round 56: a room and its number (docs/api.md §29)
  'GET /rooms/:code': { res: { room: { code: string; by: string | null; people: number; full: boolean; mine: boolean } } };
  'POST /rooms': { res: { channel: Channel } };
  'PUT /rooms/:code/me': { res: { channel: Channel } };
  'POST /channels/:id/code': { res: { channel: Channel } };
  'DELETE /channels/:id/code': { res: { channel: Channel } };
  'PATCH /channels/:id': { body: { name?: string | null; iconUploadId?: ID | null }; res: { channel: Channel } };
  /** round 45: what this conversation is to me alone. Nobody else is told */
  'PATCH /channels/:id/mine': { body: { muted: boolean }; res: { channel: Channel } };
  /** round 9: set (or clear, with null) this conversation's look — any member, DM or group; everyone gets CHANNEL_UPDATE */
  'PUT /channels/:id/theme': { body: { theme: ChatTheme | null }; res: { channel: Channel } };
  /** hide a DM from the sidebar (Discord's "Close DM"); a new message un-hides it */
  'DELETE /channels/:id': { res: Ok };
  /** `asked`: they left this group by themselves, so they are asked and not added (round 45) */
  'PUT /channels/:id/members/:userId': { res: { channel: Channel; asked?: never } | { asked: true; channel?: never } };
  'GET /me/group-asks': { res: { groupAsks: GroupAsk[] } };
  'PUT /me/group-asks/:channelId': { res: { channel: Channel } };
  'DELETE /me/group-asks/:channelId': { res: Ok };
  'DELETE /channels/:id/members/:userId': { res: Ok };
  'GET /channels/:id/messages': {
    /** one of the three. `around` (round 50): that message with half of `limit` before it and the rest after it, or what is there when it is gone */
    query: { before?: ID; after?: ID; around?: ID; limit?: number };
    res: { messages: Message[] };
  };
  /** round 50: what was said, in every conversation I may read or `in` one; the newest first. `cursor`: there is more to look through, whether anything
   *  was found or not (docs/api.md §27) */
  'GET /messages/search': { query: { q: string; in?: ID; cursor?: string }; res: { results: FoundMessage[]; cursor: string | null } };
  'POST /channels/:id/messages': { body: SendMessageBody; res: { message: Message } };
  'PATCH /channels/:id/messages/:mid': { body: { content: string }; res: { message: Message } };
  /** round 45: what I sent, also in a group I am not in any more */
  'DELETE /channels/:id/messages/:mid': { res: Ok };
  /** round 45: everything I sent in a group, before leaving it or after. `deleted`: how many there were */
  'DELETE /channels/:id/messages': { query: { by: 'me' }; res: { ok: true; deleted: number } };
  'PUT /channels/:id/messages/:mid/reactions/:emoji': { res: Ok };
  'DELETE /channels/:id/messages/:mid/reactions/:emoji': { res: Ok };
  'POST /channels/:id/ack': { body: { messageId: ID }; res: Ok };

  // ---- Realtime & calls (A2)
  'POST /channels/:id/typing': { res: Ok };
  /** round 27: live reactions (shared/bursts.ts) */
  'POST /channels/:id/burst': { body: { emoji: string; n: number }; res: Ok };
  /** round 31: `th` = this app can use Warren's own media server (worker/rtc-th.ts); the answer's `call.via` says
   *  where the call is. `iceServers` is empty for a call that is not on Cloudflare. */
  'POST /calls/:channelId/ring': { body: { th?: boolean }; res: { call: CallState } };
  'POST /calls/:channelId/join': { body: { th?: boolean }; res: { call: CallState; iceServers: IceServer[] } };
  'POST /calls/:channelId/leave': { res: Ok };
  'POST /calls/:channelId/decline': { res: Ok };
  'GET /calls/ice-servers': { res: { iceServers: IceServer[] } };
  // SFU proxy routes live under /calls/:channelId/sfu/* and are typed inside A2's code.

  // ---- Profiles (A4)
  'GET /profiles/:username': { res: ProfileFull };
  'GET /profiles/by-id/:userId': { res: ProfileFull };
  /** round 30: many at once, in one trip to the database. `ids` = ids joined with commas; people who are not
   *  there (or blocked the reader) are left out of the answer. Whole pages: at most LIMITS.profilesBatch;
   *  lines (what a list row shows): at most LIMITS.profileLinesBatch. */
  'GET /profiles/by-ids': { query: { ids: string }; res: { profiles: ProfileFull[] } };
  'GET /profiles/lines-by-ids': { query: { ids: string }; res: { lines: Record<ID, ProfileLine> } };
  'PATCH /me/profile': { body: ProfilePatch; res: { profile: Profile } };
  // round 45: the page document (docs/api.md §4). `rev` goes up with every change; `undo` and `redo` are how many steps there are
  // back and forward. `id` is the client's own for one change: the same again gets the same answer and changes nothing
  'GET /me/page': { res: { page: ProfileEra | null; rev: number; undo: number; redo: number; made: { who: string; via: string | null; at: number }; unreadable?: true } };
  'POST /me/page/edit': { body: { ops: unknown[]; base?: number; id?: string }; res: { page: ProfileEra | null; rev: number; undo: number; redo: number; done: { op: number; did: string; thing?: string }[]; wrong: { op: number; why: string }[] } };
  'PUT /me/page': { body: { page: ProfileEra | null; base?: number; id?: string }; res: { page: ProfileEra | null; rev: number; undo: number; redo: number; wrong: { at: string; why: string }[] } };
  'POST /me/page/undo': { body: { base: number; id?: string }; res: { page: ProfileEra | null; rev: number; undo: number; redo: number; wrong: { at: string; why: string }[] } };
  'POST /me/page/redo': { body: { base: number; id?: string }; res: { page: ProfileEra | null; rev: number; undo: number; redo: number; wrong: { at: string; why: string }[] } };
  'PUT /me/top8': { body: { userIds: ID[] }; res: { top8: UserLite[] } };
  /** round 6: Profile Studio drafts — saved as you edit, only you see them, Publish makes them live */
  'GET /me/profile/draft': { res: { draft: { body: unknown; updatedAt: number } | null } };
  'PUT /me/profile/draft': { body: { body: unknown }; res: { updatedAt: number } };
  'DELETE /me/profile/draft': { res: { ok: true } };
  'GET /profiles/:username/guestbook': { query: { before?: ID }; res: { entries: GuestbookEntry[] } };
  'POST /profiles/:username/guestbook': { body: { content: string; nonce?: string }; res: { entry: GuestbookEntry } };
  'DELETE /guestbook/:id': { res: Ok };

  // ---- GIFs (A5)
  'GET /gifs/search': { query: { q: string; limit?: number; offset?: number }; res: { results: GifResult[]; configured: boolean } };
  'GET /gifs/trending': { query: { limit?: number; offset?: number }; res: { results: GifResult[]; configured: boolean } };

  // ---- Stories, highlights, posts (A6)
  'GET /stories/feed': { res: { feed: StoryFeedEntry[] } };
  'GET /users/:id/stories': { res: { stories: Story[] } };
  'POST /stories': { body: CreateStoryBody; res: { story: Story } };
  // round 47: the stories of a crew (docs/api.md §20)
  'GET /crews/:id/stories': { res: { stories: Story[] } };
  'DELETE /crews/:id/stories/:storyId': { res: Ok };
  'DELETE /stories/:id': { res: Ok };
  'POST /stories/:id/view': { res: Ok };
  'GET /stories/:id/viewers': { res: { viewers: StoryViewerEntry[] } };
  'GET /me/stories/archive': { query: { before?: ID }; res: { stories: Story[] } };
  'GET /users/:id/highlights': { res: { highlights: Highlight[] } };
  'POST /highlights': { body: { title: string; storyIds: ID[]; coverUploadId?: ID }; res: { highlight: Highlight } };
  'PATCH /highlights/:id': { body: { title?: string; coverUploadId?: ID | null; position?: number }; res: { highlight: Highlight } };
  'DELETE /highlights/:id': { res: Ok };
  'PUT /highlights/:id/items': { body: { storyIds: ID[] }; res: { highlight: Highlight } };
  /** round 43: what my friends and I posted, newest first */
  'GET /feed': { query: { before?: ID }; res: { posts: Post[] } };
  'GET /users/:id/posts': { query: { before?: ID }; res: { posts: Post[] } };
  'GET /posts/:id': { res: { post: Post } };
  /** `uploadIds: []` is a post of words only (round 45) */
  'POST /posts': { body: { caption: string; uploadIds: ID[]; nonce?: string }; res: { post: Post } };
  'DELETE /posts/:id': { res: Ok };
  'PUT /posts/:id/like': { res: { likeCount: number } };
  'DELETE /posts/:id/like': { res: { likeCount: number } };
  'GET /posts/:id/comments': { query: { before?: ID }; res: { comments: PostComment[] } };
  /** round 47: `replyToId`: the comment under it that this one answers; `attachmentIds`: one picture (an upload of kind "attachment"), and then
   *  `content` may be empty */
  'POST /posts/:id/comments': { body: { content: string; nonce?: string; replyToId?: ID | null; attachmentIds?: ID[] }; res: { comment: PostComment } };
  'DELETE /posts/:id/comments/:cid': { res: Ok };
  /** round 47: `n`: how many have it there now */
  'PUT /posts/:id/comments/:cid/reactions/:emoji': { res: Ok & { n: number } };
  'DELETE /posts/:id/comments/:cid/reactions/:emoji': { res: Ok & { n: number } };

  // ---- Moderation (round 2)
  'POST /reports': { body: ReportBody; res: { ok: true; id: ID } };
  /** round 45: what Warren decided about me, and what became of what I reported. `X-Warren-Notice: 1` on any answer: there is something new here */
  'GET /me/standing': { res: MyStanding };
  'POST /me/standing/read': { res: { ok: true } };
  'POST /me/standing/:id/answer': { body: { text: string }; res: { ok: true } };

  // ---- Push notifications (round 18, the phone app)
  'POST /push/devices': { body: { token: string; platform: 'ios'; lang?: 'en' | 'th' }; res: Ok };
  'POST /push/devices/forget': { body: { token: string }; res: Ok };

  // ---- Somebody's own AI (round 45): who is connected to my page, `address` = what to give an AI to connect it
  'GET /me/ais': { res: { ais: AiConnection[]; address: string } };
  'DELETE /me/ais/:id': { res: Ok };
}

export type ApiRoute = keyof ApiRoutes;
export type ApiBody<K extends ApiRoute> = ApiRoutes[K] extends { body: infer B } ? B : never;
export type ApiQuery<K extends ApiRoute> = ApiRoutes[K] extends { query: infer Q } ? Q : never;
export type ApiRes<K extends ApiRoute> = ApiRoutes[K]['res'];

/** POST /api/uploads is multipart (fields: file, kind) → { upload: Upload } */
export type UploadResponse = { upload: Upload };

export const CSRF_HEADER = 'X-Warren';

/** round 45: an app says which one it is (ios | mac | windows) on every request, and its login travels in a header
 *  instead of a cookie: this one in answers, `Authorization: Bearer` in requests (docs/api.md §1, worker/auth/session.ts) */
export const APP_HEADER = 'X-Warren-App';
export const SESSION_HEADER = 'X-Warren-Session';
