// Round 33 — pictures at the size they are shown.
//
// An upload is kept as it was sent (a 640 px avatar, a 2560 px wallpaper), and it used to be sent like that to
// everyone who saw it: a 470 KB picture for a 40 px circle in a chat row. Now a picture can be asked for at a
// width — /media/<key>?w=96 — and the Worker makes that size once (worker/img/variants.ts), keeps it in R2 and
// answers with it from then on. `?still=1` asks for the first frame of something that moves (a GIF, an animated
// WebP), which is what a phone that does not animate shows.
//
// Only the widths below exist. The page asks for the smallest one that covers what it draws, so however many
// layouts and screens there are, a picture has at most this many sizes — and nobody can make Warren draw ten
// thousand versions of one file by counting up a number in the address.
export const MEDIA_WIDTHS = [48, 96, 160, 240, 320, 480, 640, 960, 1280, 1600, 2048] as const;
export type MediaWidth = (typeof MEDIA_WIDTHS)[number];

/** the smallest kept width that covers `px` device pixels (the widest when none does) */
export function mediaWidth(px: number): MediaWidth {
  for (const w of MEDIA_WIDTHS) if (w >= px) return w;
  return MEDIA_WIDTHS[MEDIA_WIDTHS.length - 1]!;
}

/** the files a smaller picture can be made from, by the ending the Worker gave them when they were uploaded */
const SIZABLE = /\.(png|jpe?g|webp|gif)$/i;
const MOVES = /\.gif$/i;

export interface Variant {
  /** null: the picture's own width (only ever together with `still`) */
  w: MediaWidth | null;
  still: boolean;
}

/**
 * What to ask for: a picture `w` CSS px wide on a screen of `dpr`, optionally held still. Null when the file is
 * to be asked for as it is — not a picture, nothing asked, or a GIF that should keep moving (a GIF is only ever
 * resized into a still: its frames are not redrawn at another size).
 */
export function variantFor(path: string, opts: { w?: number; still?: boolean; dpr?: number }): Variant | null {
  if (!SIZABLE.test(path)) return null;
  const still = !!opts.still;
  if (MOVES.test(path) && !still) return null;
  const w = opts.w && opts.w > 0 ? mediaWidth(opts.w * Math.min(2, Math.max(1, opts.dpr ?? 1))) : null;
  return w || still ? { w, still } : null;
}

/** the same, read back from an address (the Worker): unknown widths go to the next kept one, junk is ignored */
export function variantOf(path: string, q: URLSearchParams): Variant | null {
  const raw = q.get('w');
  const n = raw && /^\d{1,5}$/.test(raw) ? Number(raw) : 0;
  return variantFor(path, { w: n, still: q.get('still') === '1' });
}

/** always written the same way, so one size is one address (and one cached copy) */
export function variantQuery(v: Variant): string {
  return [v.w ? `w=${v.w}` : '', v.still ? 'still=1' : ''].filter(Boolean).join('&');
}

/** where a made size is kept in R2: under the file it was made from, so a person's sizes go when their files do */
export const VARIANT_PREFIX = 'v/';
export function variantKey(key: string, v: Variant): string {
  return `${VARIANT_PREFIX}${key}/${v.w ?? 'full'}${v.still ? 's' : ''}.webp`;
}

/** every size that can exist of a file (for deleting them all without having to look which were made) */
export const ALL_VARIANTS: readonly Variant[] = [...MEDIA_WIDTHS.flatMap((w) => [{ w, still: false }, { w, still: true }]), { w: null, still: true }];

