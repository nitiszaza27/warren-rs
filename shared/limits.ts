import type { UploadKind } from './types';

/** How the stand-in for an address ends that an account without an email has: `email` is NOT NULL and one of a kind in the database, and nothing can be sent to .invalid */
export const NO_MAIL = '.warren.invalid';

export const LIMITS = {
  messageLength: 4000,
  displayName: 32,
  username: { min: 2, max: 32, pattern: /^[a-z0-9_.]+$/ },
  password: { min: 8, max: 128 },
  minAge: 13,
  /** a guest account is wiped after this many days with nobody online on it (round 8: was 24 h, too tight) */
  guestTtlDays: 14,
  /** round 27: friend requests a day from an account with no confirmed email (guests too). Confirming used to be
   *  required to add anyone at all — people couldn't add or talk to each other until a mail arrived. */
  unconfirmedRequestsPerDay: 40,
  bio: 1000,
  mood: 64,
  statusText: 128,
  pronouns: 40,
  interests: 1000,
  songTitle: 120,
  customCss: 32 * 1024,
  customHtml: 64 * 1024,
  guestbookEntry: 1000,
  postCaption: 2200,
  postMedia: 10,
  comment: 1000,
  groupDmMembers: 10,
  top8: 8,
  storyTtlMs: 24 * 60 * 60 * 1000,
  storyVideoSeconds: 30,
  storyLayers: 30,
  highlightTitle: 32,
  effectTagsPerMessage: 8,
  /** round 14: 8 (was 3), so a whole text-studio style — font, size, color, glow, outline, decor, motion — fits */
  effectNesting: 8,
  messagesPageSize: 50,
  /** round 30: GET /profiles/by-ids (whole pages) and /profiles/lines-by-ids (list rows) take this many ids */
  profilesBatch: 24,
  profileLinesBatch: 50,
  // round 3: profile layout editor
  profileCustomBlocks: 12,
  profileGalleryImages: 9,
  /** round 6: a saved Profile Studio draft (JSON bytes) */
  profileDraft: 256 * 1024,
  /** round 6: kit blinkies / stickers in one "blinkies" block */
  profileBlinkies: 16,
  profileTextBlock: 1000,
  profileBlockTitle: 40,
  /** round 7: Top 8 caption / network line typed on the page */
  profileCaption: 120,
  profileImageCaption: 120,
  profileDecor: 20,
  profileDecorText: 60,
  /** serialized theme JSON, bytes */
  profileThemeBytes: 24 * 1024,
} as const;

const IMAGES = ['image/png', 'image/jpeg', 'image/webp', 'image/gif'];
/** sound files, as the Worker names them from their bytes (routes/uploads.ts sniffType) */
const SONGS = ['audio/mpeg', 'audio/mp4', 'audio/aac', 'audio/ogg', 'audio/webm', 'audio/wav', 'audio/flac'];
const MB = 1024 * 1024;

/** `clip`: moving pictures it takes besides, how big and how long (round 46: a clip in a post, sent with a still of it: docs/api.md §16) */
export const UPLOAD_LIMITS: Record<UploadKind, { maxBytes: number; types: string[]; clip?: { maxBytes: number; types: string[]; seconds: number } }> = {
  avatar: { maxBytes: 5 * MB, types: IMAGES },
  banner: { maxBytes: 10 * MB, types: IMAGES },
  bg: { maxBytes: 10 * MB, types: IMAGES },
  icon: { maxBytes: 5 * MB, types: IMAGES },
  cursor: { maxBytes: 256 * 1024, types: ['image/png', 'image/x-icon', 'image/vnd.microsoft.icon'] },
  // round 26: the files people's music actually comes in (MP3, M4A / AAC, OGG, WebM, WAV, FLAC). Studio shrinks a big
  // or lossless one to an M4A in the browser before it goes up (lib/audio) — this is the cap for files it can't.
  song: { maxBytes: 20 * MB, types: SONGS },
  // round 12: your own font file. 8 MB fits a full Chinese / Japanese / Korean family as woff2
  font: { maxBytes: 8 * MB, types: ['font/woff2', 'font/woff', 'font/ttf', 'font/otf'] },
  attachment: { maxBytes: 25 * MB, types: [...IMAGES, 'video/mp4', 'video/webm', ...SONGS, 'application/pdf', 'text/plain', 'application/zip'] },
  story: { maxBytes: 30 * MB, types: [...IMAGES, 'video/mp4', 'video/webm'] },
  post: { maxBytes: 10 * MB, types: IMAGES, clip: { maxBytes: 30 * MB, types: ['video/mp4'], seconds: 30 } },
};

/**
 * Launch review: what one account may upload in any 24 hours. Stories and attachments are kept (archive, history),
 * so without a ceiling a single account — a guest needs no email — could fill storage as fast as it can send.
 * `limited` = guests and accounts whose email is not verified yet: plenty to dress a page (picture, background,
 * song, font, a handful of images), not enough to be a file locker.
 */
export const UPLOAD_DAILY = {
  member: { bytes: 1024 * MB, files: 400 },
  limited: { bytes: 200 * MB, files: 120 },
} as const;

export const CURATED_FONTS: Record<string, { label: string; stack: string }> = {
  system: { label: 'Default', stack: 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif' },
  pixel: { label: 'Pixel', stack: '"Press Start 2P", "Courier New", monospace' },
  gothic: { label: 'Gothic', stack: '"UnifrakturMaguntia", "Old English Text MT", serif' },
  script: { label: 'Script', stack: '"Pacifico", "Brush Script MT", cursive' },
  mono: { label: 'Mono', stack: '"JetBrains Mono", ui-monospace, Menlo, monospace' },
  bubble: { label: 'Bubble', stack: '"Fredoka", "Comic Sans MS", system-ui, sans-serif' },
  y2k: { label: 'Y2K', stack: '"Orbitron", "Arial Black", sans-serif' },
  serif: { label: 'Serif', stack: '"Playfair Display", Georgia, serif' },
  verdana: { label: 'Verdana', stack: 'Verdana, Tahoma, Geneva, "DejaVu Sans", sans-serif' },
  arial: { label: 'Arial', stack: 'Arial, Helvetica, "Liberation Sans", sans-serif' },
  times: { label: 'Times', stack: '"Times New Roman", Times, "Liberation Serif", serif' },
  comic: { label: 'Comic', stack: '"Comic Sans MS", "Comic Sans", "Chalkboard SE", "Comic Neue", cursive' },
  impact: { label: 'Impact', stack: 'Impact, Haettenschweiler, "Arial Narrow Bold", "Arial Black", sans-serif' },
};
