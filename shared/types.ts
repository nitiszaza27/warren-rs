// Warren shared entity types. FROZEN after Phase 0 — see ARCHITECTURE.md §7.
// Timestamps are unix epoch milliseconds. IDs are UUIDv7 strings (shared/id.ts).

import type { Hush } from './hush';
import type { ChatTheme } from './chatTheme';

export type ID = string;

// ---------- Users & profiles ----------

export type CuratedFontId =
  | 'system'
  | 'pixel'
  | 'gothic'
  | 'script'
  | 'mono'
  | 'bubble'
  | 'y2k'
  | 'serif'
  // round 6: the web-safe fonts real old-web pages were written in (no download)
  | 'verdana'
  | 'arial'
  | 'times'
  | 'comic'
  | 'impact';

export interface ChatStyle {
  nameColor?: string;
  /** 2–3 CSS colors */
  nameGradient?: string[];
  nameEffect?: 'none' | 'glow' | 'sparkle' | 'blink' | 'rainbow' | 'glitch';
  nameFont?: CuratedFontId;
  /** a single emoji shown next to the name */
  badge?: string;
  // ---- round 9: "ink" — how the words you write look to everyone (hex colors only) ----
  /** the color of your message text (dropped where it would be unreadable on a chat's surface) */
  textColor?: string;
  /** the font your messages are written in */
  textFont?: CuratedFontId;
  /** your bubble's color in chats that use bubbles (its text turns black or white to stay readable) */
  bubbleColor?: string;
  // ---- round 13: your row — what sits behind your name wherever people are listed (DMs, members, friends) ----
  /** 'page' (default): a sliver of your page's banner / background (moving, if your page is a moving place) ·
   *  'scene': one of Warren's moving places · 'glitter': a strip of animated glitter (plateArt names which, see
   *  shared/plates.ts) · 'color': plateColors · 'none': nothing */
  plate?: 'page' | 'scene' | 'glitter' | 'color' | 'image' | 'none';
  /** round 14: plate 'image' — a picture or GIF you uploaded (/media/…) */
  plateImage?: string;
  /** which scene / glitter (PLATE_SCENES / PLATE_GLITTER) */
  plateArt?: string;
  /** 1–2 hex colors for plate 'color' (two = a fade from the first to the second) */
  plateColors?: string[];
  /** round 14: the rest of your row, designed (shared/row.ts) */
  row?: RowDesign;
}

/** round 14 — how you sit in people's lists, beyond what's behind your name (shared/row.ts, Settings → Chat Style) */
export interface RowDesign {
  /** classic: picture, then name · flip: name, then picture on the right · center: your name centered over your plate
   *  (a name card) · poster: your name big across the row */
  layout?: 'classic' | 'flip' | 'center' | 'poster';
  /** the line under your name (default: your status) */
  line?: 'status' | 'song' | 'mood' | 'pronouns' | 'text' | 'none';
  /** line 'text': words of your own (≤ 40 characters) */
  text?: string;
  /** how much of the row your plate covers (default: a sliver at the far end) */
  plateSize?: 'sliver' | 'half' | 'full';
  /** a frame around your row, in frameColor */
  frame?: 'none' | 'line' | 'glow';
  frameColor?: string;
  /** what people can do from your row when they point at it (up to 3, in this order) */
  actions?: RowAction[];
}
export type RowAction = 'song' | 'story' | 'call' | 'page' | 'nudge';

/** The small user shape that travels everywhere (messages, lists, popouts). */
export interface UserLite {
  id: ID;
  username: string;
  displayName: string;
  avatarUrl: string | null;
  chatStyle: ChatStyle | null;
}

/** The signed-in user. */
export interface Me extends UserLite {
  /** '' for a guest */
  email: string;
  emailVerified: boolean;
  /** YYYY-MM-DD */
  dateOfBirth: string;
  createdAt: number;
  /** round 5: a guest account from "Connect now" (no email / password yet) */
  guest: boolean;
  /** guest only: when it gets wiped if nobody is online on it (activity pushes this forward) */
  guestUntil: number | null;
  /** round 21: the user whose page I signed up from (my first screen offers them), or null */
  joinedVia?: string | null;
  /** round 24: the welcome after sign-up — null = still to come (the app opens it), 'skipped' = pressed "Skip for
   *  now" (Friends keeps a "make your page" card), 'made' = a page was saved */
  onboarding?: 'made' | 'skipped' | null;
}

export interface ProfileTheme {
  accent: string;
  text: string;
  link: string;
  font: ProfileFontId;
  bg: {
    color: string;
    image?: string | null;
    /** round 7: a Warren kit scene — a real, looping video (/kit/scenes/<id>.mp4) behind the page. Its poster
     *  (/kit/scenes/<id>.jpg) shows in Calm mode / Potato tier and while it loads. */
    video?: string | null;
    tile?: boolean;
    fixed?: boolean;
    /** round 3: a gradient painted under the image (or alone). null = flat color */
    gradient?: { from: string; to: string; angle: number } | null;
    /** round 3: where a non-tiled image sits */
    pos?: 'top' | 'center' | 'bottom';
    /** round 3: 0..0.9 black veil over the background so text stays readable */
    dim?: number;
  };
  cursor?: { preset?: string; url?: string } | null;
  trail: 'none' | 'sparkle' | 'hearts' | 'bats' | 'stars';
  particles: ParticleKind;
  /** classic = side column left · two-col = side column right · centered = one column ·
   *  free = round 7: every box and header piece sits wherever its owner put it (block.pos / theme.free) */
  layout: 'classic' | 'centered' | 'two-col' | 'free';
  /** legacy on/off switches; round 3 renders from `blocks` and keeps these in sync for old clients */
  panels: { about: boolean; song: boolean; top8: boolean; guestbook: boolean; interests: boolean };

  // ---- round 3 (all optional on the wire; withThemeDefaults fills them) ----
  /** heading font (name, block titles). Defaults to `font`. */
  headingFont?: ProfileFontId | null;
  /** round 7: where the header pieces sit on a free page (layout = 'free'). Missing = stacked at the top. */
  free?: Partial<Record<FreePart, FreePos>> | null;
  page?: ProfilePageStyle;
  avatar?: ProfileAvatarStyle;
  banner?: ProfileBannerStyle;
  cards?: ProfileCardStyle;
  thumbs?: ProfileThumbStyle;
  /** order = render order inside each column. Built-ins appear exactly once (hidden or not). */
  blocks?: ProfileBlock[];
  /** free-placed images / emoji / word-art, pinned to a block (or the header) */
  decor?: ProfileDecor[];
  /** round 4: built-in animations (no CSS needed). Calm mode and Potato tier freeze all of it. */
  motion?: ProfileMotion;
  /** round 43: the older web this page is dressed in inside the app (engine/). The website keeps it and does not draw
   *  it. null / missing = none */
  era?: ProfileEra | null;
}
type PageDoc = import('../worker/page').Page;
/** One of the webs a page can wear in the app, and what its owner changed there (engine/core/src/data.rs, `Wear`) */
export interface ProfileEra {
  id: import('./years').YearId;
  /** by the place they stand in: "about", "mood" */
  words: Record<string, string>;
  /** the same for photos: a /media/ path of the owner's, or the name of one that comes with the app */
  photos: Record<string, string>;
  /** how far every colour is turned round the colour wheel, in radians */
  hue: number;
  /** round 44: the username of the person whose page it was taken from. Missing: chosen by themselves */
  from?: string;
  // round 45: the page document (docs/api.md §4). A client that does not know these gives them back as they came.
  /** 2: a page of round 45, taken whole when it is saved */
  v?: number;
  moved?: PageDoc['moved'];
  before?: PageDoc['before'];
  things?: PageDoc['things'];
  links?: PageDoc['links'];
  song?: PageDoc['song'];
}

/** ambient particles over the whole screen while the profile is open (lib/fx/engine.ts) */
export type ParticleKind = 'none' | 'snow' | 'hearts' | 'sakura' | 'embers' | 'rain' | 'fireflies' | 'bubbles' | 'bats' | 'glitter' | 'ash';

// ---------- Profile theme, round 4: motion ----------

/** how the header and blocks arrive when the page opens */
export type EnterMotion = 'none' | 'fade' | 'rise' | 'pop' | 'slide' | 'flicker';
/** the display name in the header */
export type NameMotion = 'none' | 'shimmer' | 'glitch' | 'flicker' | 'pulse' | 'float' | 'rainbow';
export type AvatarMotion = 'none' | 'float' | 'pulse' | 'wobble' | 'heartbeat' | 'spin' | 'glitch';
/** a moving layer between the page background and the cards (or, for scanlines / grain, over everything) */
export type BgMotion = 'none' | 'aurora' | 'stars' | 'grid' | 'scanlines' | 'grain' | 'pulse';
/** cards when the pointer is over them */
export type HoverMotion = 'none' | 'lift' | 'tilt' | 'glow' | 'pop';
export type StickerMotion = 'none' | 'float' | 'sway' | 'spin' | 'pulse' | 'bounce';

export interface ProfileMotion {
  enter: EnterMotion;
  name: NameMotion;
  avatar: AvatarMotion;
  bg: BgMotion;
  hover: HoverMotion;
  stickers: StickerMotion;
  speed: 'slow' | 'normal' | 'fast';
}

// ---------- Profile theme, round 3 ----------

export type AvatarShape = 'circle' | 'rounded' | 'square' | 'hexagon' | 'heart' | 'star' | 'diamond' | 'arch' | 'flower';
export type AvatarFrame = 'none' | 'ring' | 'double' | 'glow' | 'dashed' | 'polaroid' | 'hard-shadow';

export interface ProfileAvatarStyle {
  shape: AvatarShape;
  size: 'sm' | 'md' | 'lg' | 'xl';
  frame: AvatarFrame;
  /** frame color; null = theme accent */
  frameColor?: string | null;
}

export interface ProfileBannerStyle {
  height: 'none' | 'sm' | 'md' | 'lg' | 'xl';
  fit: 'cover' | 'contain' | 'tile';
  pos: 'top' | 'center' | 'bottom';
  /** fade the banner's bottom edge into the page background */
  fade: boolean;
}

export interface ProfilePageStyle {
  width: 'narrow' | 'normal' | 'wide';
  gap: 'tight' | 'normal' | 'loose';
  /** header (avatar + name + actions) alignment */
  align: 'left' | 'center';
  /** round 6: classic = the old-web page — 800 px wide, small Verdana text, table boxes, square photo,
   *  a "Contacting" box instead of pill buttons. modern = Warren's own look. */
  skin?: 'modern' | 'classic';
}

export type CardStyle = 'solid' | 'glass' | 'outline' | 'flat' | 'window' | 'paper' | 'none';
export type CardTitleStyle = 'bar' | 'plain' | 'underline' | 'pill' | 'hidden';

export interface ProfileCardStyle {
  style: CardStyle;
  /** px, 0..32 */
  radius: number;
  /** card background; null = derived from the page background */
  bg?: string | null;
  /** card border; null = derived from the accent */
  border?: string | null;
  title: CardTitleStyle;
}

export type ThumbShape = 'square' | 'rounded' | 'circle' | 'polaroid' | 'film' | 'tilted';

export interface ProfileThumbStyle {
  /** post grid + gallery blocks */
  shape: ThumbShape;
  cols: 2 | 3 | 4;
  gap: 'none' | 'sm' | 'md';
  /** story highlight bubbles */
  highlights: 'circle' | 'rounded' | 'square' | 'heart';
}

/** built-in blocks (exactly one each) */
export type BuiltinBlockKind = 'highlights' | 'song' | 'details' | 'network' | 'top8' | 'about' | 'feed';
/** user-added blocks (up to LIMITS.profileCustomBlocks) */
export type CustomBlockKind = 'image' | 'gallery' | 'text' | 'divider' | 'blinkies';
export type ProfileBlockKind = BuiltinBlockKind | CustomBlockKind;

export interface ProfileBlockImage {
  /** /media/ path of the owner's upload; image / gallery blocks may also hold a Warren kit picture (round 10:
   *  a photo, a person or a scene's still — shared/kit.ts isKitPicture) */
  url: string;
  caption?: string | null;
  /** optional link: https:// or a same-site path like /u/name */
  href?: string | null;
}

/** round 7: the header pieces that can be placed on their own on a free page */
export type FreePart = 'avatar' | 'name' | 'status' | 'actions';

/** round 7: a spot on a free page. x / y / w are % of the page's width (y too, so the whole composition scales
 *  with the page). rot: degrees (-180..180). z: stacking order (0..99, higher = in front).
 *  round 11: h = how tall the piece was (% of the page's width) when it was put there. The page never trusts it for
 *  drawing — a piece is always as tall as what's in it — but it tells the layout what was *meant*: a piece that
 *  started below another one stays below it when that one grows (a longer name, a longer bio), and pieces that were
 *  laid over each other on purpose stay that way (web/src/features/profile/freeFlow.ts). */
export interface FreePos {
  x: number;
  y: number;
  w: number;
  rot?: number;
  z?: number;
  h?: number;
}

/** round 7: display fonts for profile pages (CURATED_FONTS + PROFILE_FONTS in shared/profileFonts.ts) */
export type ProfileFontId = CuratedFontId | (string & {});

export interface ProfileBlock {
  /** built-ins: id === kind. custom: [a-z0-9-]{1,24}, unique */
  id: string;
  kind: ProfileBlockKind;
  /** full = spans both columns (above the columns when first, below when last) */
  col: 'side' | 'main' | 'full';
  hidden?: boolean;
  /** header text; undefined/null = default title, '' = no header */
  title?: string | null;
  /** image (exactly 1) / gallery (1..9) / blinkies (1..16 Warren kit blinkies + stickers, shown at pixel size) */
  images?: ProfileBlockImage[];
  /** text block body: Warren markup (BBCode effects + markdown-lite), ≤ LIMITS.profileTextBlock chars.
   *  round 7: top8 = its caption ("{n}" becomes the friend count), network = its line (≤ LIMITS.profileCaption) */
  text?: string | null;
  /** round 7: where it sits on a free page (theme.layout = 'free'); missing = below the placed pieces */
  pos?: FreePos | null;
  /** image: how big + how cropped. gallery uses theme.thumbs unless overridden */
  size?: 'sm' | 'md' | 'lg' | 'full';
  fit?: 'cover' | 'contain';
  shape?: ThumbShape | null;
}

export interface ProfileDecor {
  /** [a-z0-9-]{1,24}, unique */
  id: string;
  /** exactly one of url / emoji / text */
  url?: string | null;
  emoji?: string | null;
  /** word-art; Warren markup allowed ([rainbow], [glow=#hex]…), ≤ 60 chars */
  text?: string | null;
  /** block id it is pinned to, or 'header' */
  anchor: string;
  /** position of the item's center in % of the anchor box; -50..150 so it can hang off the edges */
  x: number;
  y: number;
  /** px width at a 1000 px wide page; the renderer scales with the page. 16..640 */
  w: number;
  /** degrees, -180..180 */
  rot: number;
  /** behind the block's content or on top of it */
  z: 'back' | 'front';
  /** 0.1..1 */
  opacity?: number;
}

export interface Profile {
  userId: ID;
  displayName: string;
  pronouns: string | null;
  mood: string | null;
  statusText: string | null;
  bio: string | null;
  interests: string | null;
  avatarUrl: string | null;
  bannerUrl: string | null;
  songUrl: string | null;
  songTitle: string | null;
  theme: ProfileTheme;
  chatStyle: ChatStyle;
  /** already sanitized server-side */
  customCss: string;
  /** already sanitized server-side; sanitize again with DOMPurify on render */
  customHtml: string;
  updatedAt: number;
  /** round 47: since when their page looks the way it does; null while they saved none. One that was taken back is as old as it was before,
   *  and a new mood or a new song leaves it alone: this is what "dressed their room" goes by, not `updatedAt` */
  dressedAt?: number | null;
  /** round 49: what its owner put away on it in the old Studio and has not written anew. Whoever comes by finds nothing in its place; its owner
   *  gets it, and shows it to nobody (worker/put-away.ts). Missing: nothing */
  away?: ProfileAway;
  /** round 55: which of my pages this is (docs/api.md §28). Only its owner is told */
  side?: string;
}
export interface ProfileAway {
  /** (these two and `albums` are told to nobody but its owner) */
  about?: true;
  interests?: true;
  song?: true;
  top8?: true;
  /** posts from before this moment are not on the page, */
  posts?: number;
  /** nor albums from before this one */
  albums?: number;
  /** the guestbook: nobody but its owner reads it, and nobody writes in it */
  wall?: true;
}

export type ProfilePatch = Partial<
  Pick<
    Profile,
    | 'displayName'
    | 'pronouns'
    | 'mood'
    | 'statusText'
    | 'bio'
    | 'interests'
    | 'songTitle'
    | 'theme'
    | 'chatStyle'
    | 'customCss'
    | 'customHtml'
  >
> & {
  /** upload ids from POST /uploads; null clears */
  avatarUploadId?: ID | null;
  /** round 6: a Warren kit doll (/kit/dolls/…) as the picture instead of an upload */
  avatarKit?: string;
  bannerUploadId?: ID | null;
  songUploadId?: ID | null;
};

export type RelationshipType = 'friend' | 'pending_out' | 'pending_in' | 'blocked';

export interface Relationship {
  user: UserLite;
  type: RelationshipType;
  createdAt: number;
  /** round 21: 'mine' = they joined Warren from my page; 'theirs' = I joined from theirs. Missing = neither */
  via?: 'mine' | 'theirs';
  /** round 45, only on 'pending_in': did we have anything to do with each other when they asked (a friend we share, a group,
   *  I came from their page)? false: it waits quietly, without a number and without a sound. Missing = true */
  tie?: boolean;
}

export interface ProfileFull {
  user: UserLite;
  profile: Profile;
  top8: UserLite[];
  counts: { friends: number; posts: number };
  /** relation of the viewer to this profile; null when logged out or none */
  relationship: RelationshipType | 'self' | null;
  mutualFriends: UserLite[];
  memberSince: number;
  hasActiveStory: boolean;
}

/** Round 30: what a row in a list shows of someone's page — their line of status, and a sliver of the page behind
 *  it. A list of thirty people used to ask for thirty whole pages (GET /profiles/by-id) to read these few fields. */
export interface ProfileLine {
  statusText: string | null;
  mood: string | null;
  pronouns: string | null;
  songUrl: string | null;
  songTitle: string | null;
  bannerUrl: string | null;
  /** the page's background: a moving place (theme.bg.video) and / or a picture (theme.bg.image) */
  bgVideo: string | null;
  bgImage: string | null;
  /** round 38: the picture is a pattern that repeats, and the page's own two colors — what a door to a page with no
   *  picture is painted with */
  bgTile: boolean;
  bgColor: string | null;
  accent: string | null;
}

export interface GuestbookEntry {
  id: ID;
  profileUserId: ID;
  author: UserLite;
  content: string;
  createdAt: number;
}

export interface AppTheme {
  accent?: string;
  /** media url of a chat background image/GIF */
  chatBg?: string | null;
  /** 0..1 darkening over the chat background */
  chatBgDim?: number;
  /** 0.8..1.4 */
  fontScale?: number;
  density?: 'cozy' | 'compact';
  /** round 9: my look for every chat — only I see it. null / missing = Warren's default chat (shared/chatTheme.ts) */
  chat?: ChatTheme | null;
  /** round 9: 'shared' (default) = a conversation's own look wins over mine · 'mine' = always show mine */
  chatLooks?: 'shared' | 'mine';
  /** round 13: 'off' = a nudge never shakes or sounds for me (it is still a line in the chat). Default 'on'. */
  nudges?: 'on' | 'off';
  /** round 14: your text studio (shared/markup/style.ts) — kept with your account, so it follows you to every device */
  textStyle?: TextStyleSettings | null;
}

/** round 14: one effect tag of a text style, e.g. { effect: 'font', arg: 'gothic' } */
export interface TextTag {
  effect: string;
  arg?: string;
}

export interface TextStyleSettings {
  /** the style every message you send wears (you can take it off one message at a time); null / missing = none */
  always?: TextTag[] | null;
  /** looks you made and named */
  looks?: { name: string; tags: TextTag[] }[];
  /** fonts you added: g:<Google family> or u:<your font file> */
  fonts?: string[];
}

export type PerfTierSetting = 'auto' | 'full' | 'lite' | 'potato';
export type PerfTier = 'full' | 'lite' | 'potato';
export type SetStatus = 'online' | 'idle' | 'dnd' | 'invisible';
export type PresenceStatus = 'online' | 'idle' | 'dnd' | 'offline';

export interface UserSettings {
  appTheme: AppTheme;
  perfTier: PerfTierSetting;
  calmMode: boolean;
  gifAutoplay: 'always' | 'hover' | 'never';
  dmPrivacy: 'friends' | 'everyone';
  /** round 45: who may write under my posts, and on my wall */
  commentsFrom: 'friends' | 'everyone';
  wallFrom: 'friends' | 'everyone';
  /** round 45: who sees my posts, what is under them and my highlights, and who reads my wall */
  postsFor: 'friends' | 'everyone';
  wallFor: 'friends' | 'everyone';
  /** round 45: friends of my friends may come across me: among suggestions, by part of my name, among the friends on a friend's page */
  viaFriends: boolean;
  /** round 49: friends see it while I am on their page (worker/do/UserDO.ts `visit`) */
  seenVisiting: boolean;
  status: SetStatus;
  /** round 49: what I am not told of (shared/hush.ts) */
  hush: Hush[];
  /** round 45: new people may come across my page. Not there: no such setting for this account, show no switch */
  discover?: boolean;
}

// ---------- Channels & messages ----------

export type ChannelType = 'dm' | 'group_dm';

export interface Channel {
  id: ID;
  type: ChannelType;
  /** group DMs only */
  name: string | null;
  iconUrl: string | null;
  ownerId: ID | null;
  /** includes the viewer */
  members: UserLite[];
  lastMessageId: ID | null;
  /** viewer's read marker */
  lastReadMessageId: ID | null;
  createdAt: number;
  /** round 9: this conversation's look — any member sets it, everyone in it sees it. null / missing = none */
  theme?: ChatTheme | null;
  /** round 45: false = somebody I have nothing to do with wrote to me and I have not answered: it waits quietly, like a
   *  request with `tie: false`. Only the one who was written to sees it. Missing = an ordinary conversation. A group: I was put into it, and
   *  somebody in it is not my friend; until I write in it or say yes (docs/api.md §8) */
  tie?: false;
  /** round 45: I muted it: no phone of mine rings for it. Only I am ever told, on all my machines. Always there where I
   *  am in it, true or false; missing: a server from before it, which cannot mute */
  muted?: boolean;
  /** round 56: the number one gets into this group with, and until when it is good (docs/api.md §29). Missing: it has none now */
  code?: string;
  codeUntil?: number;
}

/** round 45: a friend asks me back into a group I left (docs/api.md §12) */
export interface GroupAsk {
  channelId: ID;
  /** null: it has none */
  name: string | null;
  iconUrl: string | null;
  /** how many are in it */
  members: number;
  by: UserLite;
  at: number;
}

export interface Attachment {
  id: ID;
  uploadId: ID;
  url: string;
  filename: string;
  contentType: string;
  size: number;
  width: number | null;
  height: number | null;
  /** round 49: how long it runs, of a clip and of a GIF that moves */
  seconds?: number;
  /** round 49: a picture of a clip that does not move, when whoever sent it sent one along: what is shown until it plays */
  still?: { uploadId: ID; url: string; width: number | null; height: number | null };
}

export interface ReactionGroup {
  emoji: string;
  userIds: ID[];
}

export type MessageEmbed =
  | { type: 'story_reply'; storyId: ID; ownerId: ID; thumbUrl: string | null; reaction?: string }
  | { type: 'post_share'; postId: ID; ownerId: ID; thumbUrl: string | null; caption?: string }
  /** round 9 — a line the conversation says itself: the author changed its look (`off` = took it off). Only the
   *  server writes it (PUT /channels/:id/theme); the message has no text. preset = the look's preset id, if any */
  | { type: 'look_change'; preset: string | null; off?: boolean }
  /** round 13 — a nudge (the MSN buzz): shakes the conversation for whoever has it open, once, when it arrives.
   *  Only the server writes it (POST /channels/:id/nudge, one per person per conversation every few seconds); the
   *  message has no text. In history it is a line: "… sent a nudge". */
  | { type: 'nudge' }
  /** round 56 — a line the conversation says itself: the author came in with the number of the room. Only the server writes it
   *  (PUT /rooms/:code/me); the message has no text. */
  | { type: 'came' }
  /** round 15 — "watch together" opened a lobby: the card that asks the others to lock in (shared/watch.ts). Only
   *  the server writes it (POST /channels/:id/watch, op start); the message has no text and its author is the one
   *  who started it. The card reads the live watch while `session` is the conversation's current one. */
  | {
      type: 'watch';
      session: string;
      video: string;
      title: string;
      by: string | null;
      /** round 21 — listen together: the app (absent = YouTube), the song's cover and page */
      src?: 'yt' | 'sc' | 'sp' | 'ug';
      art?: string | null;
      link?: string | null;
    }
  /** round 16 — someone opened a shared browser in the conversation (shared/portal.ts). Only the server writes it
   *  (POST /channels/:id/portal, op open); the message has no text and its author is the host. In the chat it is a
   *  line with a Join button while `sid` is still the conversation's open portal. */
  | { type: 'portal'; sid: string }
  /** round 28 — a call in the conversation. Only the server writes it (CallDO): when the call starts ringing (author =
   *  the caller, no text), and once more when it is over, with how it went (`end`). The card reads the live call while
   *  the conversation's call is this one (`at` = its startedAt). */
  | { type: 'call'; at: number; video?: boolean; end?: CallOutcome };

/** round 28 — how a call went (MessageEmbed `call`). */
export interface CallOutcome {
  /** someone besides the caller picked up */
  answered: boolean;
  /** ms from the first pickup to the end (0 when nobody picked up) */
  talked: number;
  /** who picked up, besides the caller */
  joined: ID[];
  /** who said no */
  declined: ID[];
  /** how it stopped: talked and hung up / the caller gave up / nobody picked up in time / everyone said no */
  why: 'ended' | 'cancelled' | 'no_answer' | 'declined';
}

export interface MessageReplyRef {
  id: ID;
  authorId: ID;
  /** first ~120 chars; empty when the original was deleted */
  content: string;
  deleted?: boolean;
  /** round 45: it was said while the reader was not in this group, so it is not theirs to read. `deleted` stands beside it, for apps that
   *  do not know this */
  earlier?: true;
  /** round 46: in the talk of a crew: what whoever wrote it is called */
  name?: string;
}

export interface Message {
  id: ID;
  channelId: ID;
  authorId: ID;
  content: string;
  replyTo: MessageReplyRef | null;
  embed: MessageEmbed | null;
  attachments: Attachment[];
  reactions: ReactionGroup[];
  editedAt: number | null;
  createdAt: number;
  /** round 45: in a group, from somebody the reader blocked: fold it, count it nowhere. Only in what is asked for: over the open
   *  line such a message does not come at all */
  folded?: true;
  /** round 46: in the talk of a crew: who wrote it. (In a chat or a group everybody in it is known; a crew has 2,000.) `rank`: the highest
   *  they have that has a colour; missing: none */
  by?: { user: UserLite; rank?: ID };
  /** round 46: I was called in it: by name, by a rank of mine, or everybody was */
  named?: true;
  /** round 46: whom it calls, the way that stands in its words after the @, in small letters: usernames, names of ranks, `ทุกคน` and
   *  `everyone`. Missing: nobody, whatever it looks like (from whoever may not call everybody, `@everyone` is a word) */
  calls?: string[];
}

export interface SendMessageBody {
  content: string;
  replyToId?: ID;
  embed?: MessageEmbed;
  /** upload ids (kind 'attachment' or 'story'/'post' re-shares) */
  attachmentIds?: ID[];
  /** client-generated id to match the optimistic message */
  nonce?: string;
}

// ---------- Uploads ----------

export type UploadKind =
  | 'avatar'
  | 'banner'
  | 'bg'
  | 'cursor'
  | 'song'
  /** round 12: a font file of your own for your page (woff2 / woff / ttf / otf) */
  | 'font'
  | 'attachment'
  | 'story'
  | 'post'
  | 'icon';

export interface Upload {
  id: ID;
  kind: UploadKind;
  /** same-origin path: /media/<key> */
  url: string;
  contentType: string;
  size: number;
  width: number | null;
  height: number | null;
  createdAt: number;
  /** round 46: how long it runs, of a clip for a post and of a GIF that moves */
  seconds?: number;
}

// ---------- Stories, highlights, posts ----------

export interface StoryLayer {
  id: string;
  type: 'text' | 'emoji' | 'gif';
  /** normalized 0..1 center position */
  x: number;
  y: number;
  scale: number;
  /** degrees */
  rotation: number;
  /** text layers: may contain fx markup like [blink]..[/blink] */
  text?: string;
  font?: CuratedFontId;
  color?: string;
  bg?: string | null;
  align?: 'left' | 'center' | 'right';
  emoji?: string;
  gifUrl?: string;
  gifPoster?: string;
  gifWidth?: number;
  gifHeight?: number;
}

export interface StoryOverlay {
  layers: StoryLayer[];
}

export interface Story {
  id: ID;
  userId: ID;
  kind: 'image' | 'video' | 'text';
  media: Upload | null;
  /** round 49: of a film, the picture that stands for it wherever nothing plays. Null for one from before, and for what is no film */
  still?: Upload | null;
  overlay: StoryOverlay;
  /** CSS background for text stories (color or gradient) */
  background: string | null;
  createdAt: number;
  expiresAt: number;
  /** viewer has seen it */
  seen: boolean;
  /** only filled for the author */
  viewCount?: number;
  /** round 47: in a crew: who put it up, for not everybody there is known */
  by?: UserLite;
  /** round 47: for whom it is, told to its author alone: their friends, and these crews (docs/api.md §20) */
  friends?: boolean;
  crews?: ID[];
}

export interface CreateStoryBody {
  kind: Story['kind'];
  uploadId?: ID;
  /** round 49: a film's still, a picture of kind 'story' */
  still?: ID;
  overlay: StoryOverlay;
  background?: string | null;
  /** round 47: for whom. Neither of the two: for friends. With `crews` it is for friends as well only when `friends` says so */
  friends?: boolean;
  crews?: ID[];
  /** the app's own name for this one: sent again, it is the same story (docs/api.md §13) */
  nonce?: string;
}

export interface StoryFeedEntry {
  user: UserLite;
  stories: Story[];
  allSeen: boolean;
  latestAt: number;
}

export interface StoryViewerEntry {
  user: UserLite;
  viewedAt: number;
}

export interface Highlight {
  id: ID;
  userId: ID;
  title: string;
  coverUrl: string | null;
  position: number;
  stories: Story[];
  createdAt: number;
  /** round 49: only to its owner. They had put the albums away in the old Studio, and this one is from before that: nobody else sees it, until
   *  something is done to it (worker/put-away.ts) */
  away?: true;
}

export interface Post {
  id: ID;
  author: UserLite;
  caption: string;
  /** its pictures. Round 45: none at all, when it is words only. Round 46: with `video` it is a clip (or a GIF), and the rest is the still of it */
  media: (Upload & { video?: { url: string; seconds: number } })[];
  likeCount: number;
  likedByMe: boolean;
  commentCount: number;
  createdAt: number;
  /** round 46: it stands on the board of a crew */
  crew?: import('./crews').CrewLite;
  pinned?: true;
  /** round 47: how its maker hung it ("pile-4821"); when its words or pictures were changed; only friends see it (told to its maker only) */
  hang?: string;
  editedAt?: number;
  friends?: true;
  /** round 44: who of my friends (and I) liked it, the last one first, at most 6. Missing when nobody is signed in */
  likers?: UserLite[];
  /** round 47: I said that it is not to come by again (PUT /posts/:id/hide). It is in no feed of mine then, only where I go to look */
  hidden?: true;
}

/** round 47: a rest from somebody (docs/api.md §21). Only I ever know of it */
export interface Rest {
  user: UserLite;
  /** null: until I end it */
  until: number | null;
  at: number;
}

export interface PostComment {
  id: ID;
  postId: ID;
  author: UserLite;
  content: string;
  createdAt: number;
  /** round 45: by somebody I have blocked, under the post of somebody else: fold it, as in a group (Message.folded) */
  folded?: true;
  /** round 47: the comment under the same post it answers. `deleted`: it is gone, or not for me to read */
  replyTo?: MessageReplyRef;
  /** round 47: its picture. `content` may be empty then */
  attachments?: Attachment[];
  /** round 47: the emoji on it, the oldest first. Who put them there is not said: under a post that is open to everybody they are anybody's */
  reactions?: { emoji: string; count: number; me: boolean }[];
}

// ---------- Presence, calls, misc ----------

export interface Presence {
  userId: ID;
  status: PresenceStatus;
}

export interface CallState {
  channelId: ID;
  participants: ID[];
  ringing: ID[];
  startedAt: number;
}

export interface IceServer {
  urls: string | string[];
  username?: string;
  credential?: string;
}

export interface GifResult {
  id: string;
  title: string;
  /** MP4 rendition (preferred for playback) */
  mp4: string;
  /** animated WebP or GIF fallback */
  animated: string;
  /** still preview image */
  still: string;
  width: number;
  height: number;
}

export interface DevEmail {
  to: string;
  subject: string;
  text: string;
  html: string;
  /** the verify/reset link inside the email, for convenience */
  link: string | null;
  createdAt: number;
}

export interface ReadyPayload {
  me: Me;
  profile: Profile;
  settings: UserSettings;
  channels: Channel[];
  relationships: Relationship[];
  presences: Presence[];
  calls: CallState[];
  /** userId → ring state for friends (and me) with active stories */
  storyRings: Record<ID, 'unseen' | 'seen'>;
  /** round 45: groups I left and am asked back into. Missing = a gateway still running older code */
  groupAsks?: GroupAsk[];
  /** round 46: the crews I am in, without their pages (docs/api.md §14). Missing = older code, as above */
  crews?: import('./crews').Crew[];
  /** round 38: friends who are in my room right now (missing = a gateway still running older code) */
  visitors?: ID[];
  /** round 34: client ops this gateway takes besides presence (shared/events.ts GATEWAY_OPS). Missing = an object
   *  still running older code (a deploy reaches a live object within minutes): the app then uses the HTTP routes. */
  ops?: string[];
  /** round 45: something was decided about me that I have not read (GET /me/standing). Missing = nothing */
  notice?: true;
}

export interface ApiErrorBody {
  error: { code: string; message: string; fields?: Record<string, string> };
}

// ---------- Moderation (round 2) ----------

export type ReportTarget =
  | { kind: 'user'; userId: ID }
  /** round 45: `part`: which part of the page document, "links.3", "things.t4", "photos.me", "words.about" or "song" */
  | { kind: 'profile'; userId: ID; part?: string }
  | { kind: 'message'; channelId: ID; messageId: ID; authorId: ID }
  | { kind: 'story'; storyId: ID; userId: ID }
  | { kind: 'post'; postId: ID; userId: ID }
  | { kind: 'comment'; postId: ID; commentId: ID; userId: ID }
  | { kind: 'guestbook'; entryId: ID; userId: ID }
  /** round 45: a group's name, picture or wallpaper. `userId`: its owner, or whoever put it there */
  | { kind: 'group'; channelId: ID; userId: ID }
  | { kind: 'highlight'; highlightId: ID; userId: ID }
  /** round 46: a crew: what it is called and says of itself, its picture, its front. `userId`: its owner, for "also block" */
  | { kind: 'crew'; crewId: ID; userId: ID };

export type ReportReason =
  | 'harassment'
  | 'hate'
  | 'sexual_content'
  | 'minor_safety'
  /** round 45: somebody's address, number, chats or pictures, put where others see them */
  | 'private'
  | 'self_harm'
  | 'violence'
  | 'spam'
  | 'impersonation'
  | 'other';

export interface ReportBody {
  target: ReportTarget;
  reason: ReportReason;
  details?: string;
  /** also block the reported user */
  block?: boolean;
}

// ---------- Round 45: somebody's own AI (worker/oauth, worker/mcp) ----------

/** an AI this person let at their page. `name` is what it calls itself; `host` is where it really returns to
 *  ("localhost": an app on their own computer) */
export interface AiConnection {
  id: ID;
  name: string;
  host: string;
  since: number;
  /** when it last asked for anything, to the minute. null = never yet */
  lastAt: number | null;
  /** the last thing it changed, and when */
  did: 'change' | 'photo' | 'undo' | null;
  didAt: number | null;
}

/** round 45: something Warren decided about one of my things, or about me (GET /me/standing) */
export interface Notice {
  id: ID;
  kind: 'remove' | 'warn' | 'hold' | 'close';
  /** the thing was taken down as well */
  removed: boolean;
  about: ReportTarget['kind'];
  /** its first words, to know it by */
  words: string | null;
  happenedAt: number | null;
  /** 'age': the account belongs to somebody who is not 13 yet. Only decided, never something to report with */
  reason: ReportReason | 'age';
  /** what whoever decided has to say to me */
  say: string | null;
  /** hold: until when */
  until: number | null;
  at: number;
  /** what I answered. One answer to each */
  answer: string | null;
  /** what came of my answer, or of a second look without one: it stays, or it was taken back. `back`: is what was taken down there
   *  again? some: not where I put something new since, or where the place it was in is gone */
  outcome: { is: 'stands' | 'undone'; say: string | null; at: number; back?: 'all' | 'some' } | null;
}
export interface MyStanding {
  /** held: I can read, and send nothing. closed: read this, answer, delete the account */
  state: 'ok' | 'held' | 'closed';
  until: number | null;
  unread: boolean;
  notices: Notice[];
  /** what I reported myself in the last ninety days, and whether it has been looked at. aside: put aside, nobody has read it */
  sent: { id: ID; about: ReportTarget['kind']; at: number; state: 'waiting' | 'left' | 'acted' | 'aside' }[];
}
