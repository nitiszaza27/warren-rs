// Round 27 — live reactions ("bursts"): while you watch, listen or talk together, tap an emoji and it floats up the
// chat for everyone there — hold it and they pour out, like a live stream. Nothing is stored: a burst goes to the
// conversation's members and is gone. The set is fixed (the scene's own, no sparkles).

export const BURST_EMOJI = ['🖤', '😭', '💀', '😂', '🔥', '❤️', '👏', '😮'] as const;
export type BurstEmoji = (typeof BURST_EMOJI)[number];

export const BURSTS = {
  /** taps are gathered and sent at most this often (ms) */
  batchMs: 900,
  /** most taps one burst carries */
  maxN: 30,
  /** emojis on screen at once, per conversation (the oldest go first) */
  maxShown: 70,
} as const;

/**
 * Round 50: photographs of real things, let go by whoever has the membership card. With each goes the emoji nearest to it, so a Warren
 * without the photograph lets that one rise. (Nothing is sold yet and nobody's card is known to the server: the apps offer them to
 * whoever has taken one to try. Before a card costs anything the server has to ask for it here.)
 */
export const BURST_PHOTOS = ['rose', 'moon', 'cd', 'parfait', 'flip'] as const;
export const burstPhoto = (p: unknown): { photo?: string } => (typeof p === 'string' && (BURST_PHOTOS as readonly string[]).includes(p) ? { photo: p } : {});

/** Round 49: one emoji, whichever. Whoever presses an emoji somebody sent lets it rise for everybody there, and people send all of them. */
export const isBurst = (e: unknown): e is string => typeof e === 'string' && e.length <= 40 && ONE.test(e);
const PART = String.raw`(?:\p{Emoji_Presentation}|\p{Extended_Pictographic}\uFE0F?)\p{Emoji_Modifier}?[\u{E0020}-\u{E007F}]*`;
const ONE = new RegExp(String.raw`^(?:\p{Regional_Indicator}{2}|[0-9#*]\uFE0F?\u20E3|${PART}(?:\u200D${PART})*)$`, 'u');
