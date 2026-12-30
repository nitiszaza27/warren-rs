// Round 9 — chat looks. The contract for a themed chat, shared by the Worker (validates on save), the web app
// (re-validates anything that arrives over the wire before it becomes CSS) and the tests.
//
// A chat look is DATA, never CSS: a layout id, a chrome id, seven colors, a wallpaper, a bubble shape… every field is
// an allowlisted enum, a clamped number or a strict hex color. The web engine (features/chat-theme/engine.ts) turns
// it into `--ct-*` custom properties and `data-ct-*` attributes on the chat surface; one stylesheet
// (features/chat-theme/looks.css) draws every layout from those. So a look can travel between people safely
// ("never raw CSS in chat", ARCHITECTURE.md §4) and a new look is a JSON object, not new code.
//
// Where a look lives (most specific wins, the viewer can always overrule):
//   Channel.theme        the conversation's look — set by any member, everyone in it sees it
//   AppTheme.chat        my look for every chat — only I see it
//   (neither)            Warren's default chat, drawn by the chat components themselves (no look layer is loaded)
//   AppTheme.chatLooks   'shared' (default): a conversation's look wins over mine · 'mine': always use mine
import type { CuratedFontId } from './types';
import { CURATED_FONTS } from './limits';
import { isKitPath } from './kit';

/** how a message is laid out */
export const CHAT_LAYOUTS = ['rows', 'bubbles', 'im', 'line', 'board', 'dialog', 'bar'] as const;
/** rows = avatar + name + text (group chat) · bubbles = mine right / theirs left · im = "name says:" blocks ·
 *  line = one line per message, "name: text" · board = boxed posts with a user column (comment wall) ·
 *  dialog = a game's text box per speaker: portrait, name plate, the words · bar = a colored bar down the side of
 *  each person's words, their name in small caps above */
export type ChatLayout = (typeof CHAT_LAYOUTS)[number];

/** the frame around the conversation: header bar + message box */
export const CHAT_CHROMES = ['flat', 'glass', 'luna', 'classic', 'aqua', 'console', 'aero', 'metro', 'rpg'] as const;
/** flat = hairlines · glass = frosted · luna = early-2000s blue title bar · classic = grey bevels ·
 *  aqua = pinstripes + gel · console = no frame, a prompt · aero = wet glass with a glare, an orb to send ·
 *  metro = flat color, huge thin lowercase title, square everything · rpg = a game window: thick white border */
export type ChatChrome = (typeof CHAT_CHROMES)[number];

/** what a bubble is made of: flat color · gel · frosted glass · a line · a glowing tube · polished metal ·
 *  a paper note (taped, a little crooked) · comic ink (black outline, hard shadow) */
export const CHAT_BUBBLE_FILLS = ['solid', 'gloss', 'glass', 'outline', 'neon', 'chrome', 'note', 'ink'] as const;
export type ChatBubbleFill = (typeof CHAT_BUBBLE_FILLS)[number];
/** round = one tight corner · sharp = a curved tail · notch = a small flat triangle under the corner */
export const CHAT_TAILS = ['none', 'round', 'sharp', 'notch'] as const;
export type ChatTail = (typeof CHAT_TAILS)[number];
export const CHAT_AVATAR_SHAPES = ['circle', 'rounded', 'square', 'none'] as const;
export type ChatAvatarShape = (typeof CHAT_AVATAR_SHAPES)[number];
export const CHAT_AVATAR_SIZES = ['sm', 'md', 'lg'] as const;
export type ChatAvatarSize = (typeof CHAT_AVATAR_SIZES)[number];
/** how a new message arrives (Calm mode / Potato skip it) */
export const CHAT_ENTERS = ['none', 'pop', 'rise', 'fade'] as const;
export type ChatEnter = (typeof CHAT_ENTERS)[number];
/** own = everyone keeps their own name colors, ink and bubble color (Chat Style) · look = the look's colors only */
export const CHAT_INKS = ['own', 'look'] as const;
export type ChatInk = (typeof CHAT_INKS)[number];
export const CHAT_WALL_FITS = ['tile', 'cover'] as const;
export type ChatWallFit = (typeof CHAT_WALL_FITS)[number];

/** Seven colors, all `#rrggbb`. Everything else (muted text, hairlines, text on a bubble) is derived. */
export interface ChatPalette {
  /** the surface behind the messages */
  bg: string;
  /** message text on the surface */
  text: string;
  /** links, the unread line, the send button, highlights */
  accent: string;
  /** my bubble (bubbles) · my name (im / line / board, when ink = 'look') */
  mine: string;
  /** their bubble · their names */
  theirs: string;
  /** header bar */
  head: string;
  /** message box */
  input: string;
}

export interface ChatWallpaper {
  /** a Warren kit file (/kit/bg/…, /kit/glitter/…) or the setter's own upload (/media/…). null = none */
  image: string | null;
  /** a Warren kit scene (/kit/scenes/<id>.mp4): a real, looping place behind the chat. Its poster stands in where
   *  video would be too much (Calm mode, Lite / Potato, thumbnails). Wins over `image`. null = none */
  video: string | null;
  fit: ChatWallFit;
  /** 0..0.9 — how much of the surface color is laid over the image so text stays readable */
  dim: number;
  /** a gradient from palette.bg to `to`, painted under the image (or alone). null = flat */
  gradient: { to: string; angle: number } | null;
}

export interface ChatBubble {
  fill: ChatBubbleFill;
  /** px at a 16 px font, 0..24 */
  radius: number;
  tail: ChatTail;
  shadow: boolean;
}

export interface ChatTheme {
  /** schema version */
  v: 1;
  /** id of the preset it started from, for the picker's "current" mark. Display only — never trusted. */
  preset: string | null;
  layout: ChatLayout;
  chrome: ChatChrome;
  font: CuratedFontId;
  /** 0.85..1.3, on top of the viewer's own text size */
  scale: number;
  palette: ChatPalette;
  wallpaper: ChatWallpaper;
  bubble: ChatBubble;
  avatar: { shape: ChatAvatarShape; size: ChatAvatarSize };
  ink: ChatInk;
  enter: ChatEnter;
}

/** serialized look, bytes */
export const CHAT_THEME_BYTES = 2048;
export const CHAT_PRESET_ID = /^[a-z0-9-]{1,32}$/;

/** Warren's own chat as a look (what the mock draws when nothing is picked; the real chat needs no look for it). */
export const DEFAULT_CHAT_THEME: ChatTheme = {
  v: 1,
  preset: 'warren',
  layout: 'rows',
  chrome: 'flat',
  font: 'system',
  scale: 1,
  palette: { bg: '#000000', text: '#f2f2f3', accent: '#ff2638', mine: '#2a2a30', theirs: '#18181b', head: '#000000', input: '#0e0e10' },
  wallpaper: { image: null, video: null, fit: 'tile', dim: 0.5, gradient: null },
  bubble: { fill: 'solid', radius: 18, tail: 'none', shadow: false },
  avatar: { shape: 'circle', size: 'md' },
  ink: 'own',
  enter: 'none',
};

// ---------- colors ----------
// The color math lives in ./chatColor (no dependencies), so the first chat paint can use it for ink without pulling
// the validator and the kit manifest along. Re-exported here: everything else imports looks from this file.
export { bestInk, chroma, contrast, deep, free, hex6, hue, inkFor, inkOn, lum, mix, reach } from './chatColor';
import { contrast, hex6, lum } from './chatColor';

// ---------- validation ----------

type Errors = Record<string, string>;
const isObj = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v);
const oneOf = <T extends string>(v: unknown, opts: readonly T[]): v is T => typeof v === 'string' && (opts as readonly string[]).includes(v);
const num = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v);
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const round2 = (v: number) => Math.round(v * 100) / 100;

/** A same-origin upload path (/media/<key>), exactly as the uploads route hands it out. */
export function isMediaPath(url: unknown): url is string {
  return typeof url === 'string' && url.length <= 512 && /^\/media\/[A-Za-z0-9_\-./]+$/.test(url) && !url.includes('..') && !url.includes('//');
}

/** A Warren kit scene video — the only video a look may play. */
export function isSceneVideo(url: unknown): url is string {
  return typeof url === 'string' && /^\/kit\/scenes\/[a-z0-9-]+\.mp4$/.test(url) && isKitPath(url);
}

export interface ChatThemeResult {
  /** the cleaned look, every field present (bad values fall back to the default and are reported) */
  theme: ChatTheme;
  errors: Errors;
  /** the wallpaper when it is an upload: the caller must check that the setter owns it */
  media: string | null;
}

/**
 * Validate a look. Unknown keys are dropped, missing keys take the default, bad values are reported under
 * `<path>` (prefix them yourself). Returns the cleaned look either way — callers that must be strict (the Worker)
 * reject when `errors` is not empty; the web app drops a look that has any error.
 */
export function validateChatTheme(input: unknown): ChatThemeResult {
  const d = DEFAULT_CHAT_THEME;
  const errors: Errors = {};
  const out: ChatTheme = structuredClone(d);
  out.preset = null;
  if (!isObj(input)) return { theme: out, errors: { '': 'Must be an object.' }, media: null };

  const pick = <T extends string>(path: string, v: unknown, opts: readonly T[], set: (x: T) => void) => {
    if (v === undefined) return;
    if (oneOf(v, opts)) set(v);
    else errors[path] = `Must be one of: ${opts.join(', ')}.`;
  };
  const color = (path: string, v: unknown, set: (x: string) => void) => {
    if (v === undefined) return;
    const c = hex6(v);
    if (c) set(c);
    else errors[path] = 'Must be a hex color like #ff2638.';
  };

  if (input.preset !== undefined && input.preset !== null) {
    if (typeof input.preset === 'string' && CHAT_PRESET_ID.test(input.preset)) out.preset = input.preset;
    else errors.preset = 'Unknown preset id.';
  }
  pick('layout', input.layout, CHAT_LAYOUTS, (x) => (out.layout = x));
  pick('chrome', input.chrome, CHAT_CHROMES, (x) => (out.chrome = x));
  pick('ink', input.ink, CHAT_INKS, (x) => (out.ink = x));
  pick('enter', input.enter, CHAT_ENTERS, (x) => (out.enter = x));
  if (input.font !== undefined) {
    if (typeof input.font === 'string' && Object.hasOwn(CURATED_FONTS, input.font)) out.font = input.font as CuratedFontId;
    else errors.font = 'Unknown font.';
  }
  if (input.scale !== undefined) {
    if (num(input.scale)) out.scale = round2(clamp(input.scale, 0.85, 1.3));
    else errors.scale = 'Must be a number.';
  }

  if (input.palette !== undefined) {
    if (!isObj(input.palette)) errors.palette = 'Must be an object.';
    else for (const k of Object.keys(d.palette) as (keyof ChatPalette)[]) color(`palette.${k}`, input.palette[k], (x) => (out.palette[k] = x));
  }

  let media: string | null = null;
  if (input.wallpaper !== undefined) {
    const w = input.wallpaper;
    if (!isObj(w)) errors.wallpaper = 'Must be an object.';
    else {
      if (w.image !== undefined && w.image !== null) {
        if (isKitPath(w.image)) out.wallpaper.image = w.image as string;
        else if (isMediaPath(w.image)) out.wallpaper.image = media = w.image;
        else errors['wallpaper.image'] = 'Must be a Warren kit file or one of your uploads.';
      }
      if (w.video !== undefined && w.video !== null) {
        if (isSceneVideo(w.video)) out.wallpaper.video = w.video;
        else errors['wallpaper.video'] = 'Must be a Warren kit scene.';
      }
      pick('wallpaper.fit', w.fit, CHAT_WALL_FITS, (x) => (out.wallpaper.fit = x));
      if (w.dim !== undefined) {
        if (num(w.dim)) out.wallpaper.dim = round2(clamp(w.dim, 0, 0.9));
        else errors['wallpaper.dim'] = 'Must be a number.';
      }
      if (w.gradient !== undefined && w.gradient !== null) {
        const g = w.gradient;
        const to = isObj(g) ? hex6(g.to) : null;
        if (isObj(g) && to && num(g.angle)) out.wallpaper.gradient = { to, angle: Math.round(clamp(g.angle, 0, 360)) };
        else errors['wallpaper.gradient'] = 'Must be { to: a hex color, angle: 0–360 }.';
      }
    }
  }

  if (input.bubble !== undefined) {
    const b = input.bubble;
    if (!isObj(b)) errors.bubble = 'Must be an object.';
    else {
      pick('bubble.fill', b.fill, CHAT_BUBBLE_FILLS, (x) => (out.bubble.fill = x));
      pick('bubble.tail', b.tail, CHAT_TAILS, (x) => (out.bubble.tail = x));
      if (b.radius !== undefined) {
        if (num(b.radius)) out.bubble.radius = Math.round(clamp(b.radius, 0, 24));
        else errors['bubble.radius'] = 'Must be a number.';
      }
      if (b.shadow !== undefined) {
        if (typeof b.shadow === 'boolean') out.bubble.shadow = b.shadow;
        else errors['bubble.shadow'] = 'Must be true or false.';
      }
    }
  }

  if (input.avatar !== undefined) {
    const a = input.avatar;
    if (!isObj(a)) errors.avatar = 'Must be an object.';
    else {
      pick('avatar.shape', a.shape, CHAT_AVATAR_SHAPES, (x) => (out.avatar.shape = x));
      pick('avatar.size', a.size, CHAT_AVATAR_SIZES, (x) => (out.avatar.size = x));
    }
  }

  return { theme: out, errors, media };
}

/** For anything that arrives over the wire or from storage: the cleaned look, or null when it isn't a valid one. */
export function safeChatTheme(input: unknown): ChatTheme | null {
  if (!isObj(input)) return null;
  const r = validateChatTheme(input);
  return Object.keys(r.errors).length ? null : r.theme;
}

/** Text that stays readable: body text needs 4.5:1 against the surface it sits on (WCAG AA). */
export function readable(theme: ChatTheme): boolean {
  const bg = lum(theme.palette.bg);
  return contrast(lum(theme.palette.text), bg) >= 4.5;
}
