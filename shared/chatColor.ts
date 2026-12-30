// Round 9 — the color math chat looks and ink share: strict hex parsing, luminance, contrast, mixing, and picking
// text that stays readable. No imports on purpose — the chat's first paint uses these (lib/fx/ink.ts), and whatever
// this file pulled in would ride along with it. shared/chatTheme.ts re-exports everything here.

const HEX6 = /^#[0-9a-f]{6}$/i;
const HEX3 = /^#[0-9a-f]{3}$/i;

/** `#rgb` / `#rrggbb` → lowercase `#rrggbb`; anything else → null. Looks take nothing but opaque hex. */
export function hex6(v: unknown): string | null {
  if (typeof v !== 'string') return null;
  const s = v.trim();
  if (HEX6.test(s)) return s.toLowerCase();
  if (HEX3.test(s)) return ('#' + [...s.slice(1)].map((c) => c + c).join('')).toLowerCase();
  return null;
}

const rgb = (hex: string): [number, number, number] => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) as [number, number, number];

/** WCAG relative luminance, 0..1, of a `#rrggbb` color */
export function lum(hex: string): number {
  const [r, g, b] = rgb(hex).map((c) => {
    const x = c / 255;
    return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** WCAG contrast ratio (1..21) between two luminances */
export const contrast = (a: number, b: number): number => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);

/** text on a bubble: white, the way bubbles are written, unless the color is light (then near-black) */
export const inkOn = (hex: string): string => (lum(hex) > 0.4 ? '#101014' : '#ffffff');

/** text on a bar or a box (header, message box, buttons): whichever of near-black / white reads better there */
export function bestInk(hex: string): string {
  const l = lum(hex);
  return contrast(l, lum('#101014')) > contrast(l, 1) ? '#101014' : '#ffffff';
}

/** a color `t` (0..1) of the way from `a` to `b` */
export function mix(a: string, b: string, t: number): string {
  const x = rgb(a);
  const y = rgb(b);
  return '#' + x.map((c, i) => Math.round(c + (y[i]! - c) * t).toString(16).padStart(2, '0')).join('');
}

/**
 * Someone's own ink (Chat Style text color) as it should be drawn on this surface. Their color is kept when it
 * reads there (3:1); otherwise it is walked toward black (light surfaces) or white (dark ones) until it does — the
 * hue stays theirs, the words stay visible. null = no usable color.
 */
export function inkFor(color: string | null | undefined, surfaceLum: number): string | null {
  let c = hex6(color);
  if (!c) return null;
  const toward = surfaceLum > 0.4 ? '#000000' : '#ffffff';
  for (let i = 0; i < 8 && contrast(lum(c), surfaceLum) < 3; i++) c = mix(c, toward, 0.2);
  return contrast(lum(c), surfaceLum) >= 3 ? c : null;
}

// ---------- ambient (shared/chatAmbient.ts): the primitives a look's tint for the app chrome is built from ----------

const hexOf = (c: number[]): string => '#' + c.map((x) => Math.round(Math.min(255, Math.max(0, x))).toString(16).padStart(2, '0')).join('');

/** how much color a color has, 0 (a grey) .. 1 (a pure primary): the spread between its channels */
export function chroma(hex: string): number {
  const c = rgb(hex);
  return (Math.max(...c) - Math.min(...c)) / 255;
}

/** hue in degrees, 0..360 (0 for a grey, which has none — check chroma() first) */
export function hue(hex: string): number {
  const [r, g, b] = rgb(hex);
  const max = Math.max(r, g, b);
  const d = max - Math.min(r, g, b);
  if (!d) return 0;
  const h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return (h * 60 + 360) % 360;
}

/**
 * The deep shade of a color: the same hue, brought to luminance `target`. Simply darkening a pale color turns it
 * grey (cream → dishwater), so its saturation is multiplied by `boost` first — never past 0.75, and a color that is
 * already stronger than that keeps what it has. Greys stay grey. A color too dark to reach `target` at full value
 * comes back as bright as its hue goes.
 */
export function deep(hex: string, target: number, boost = 1): string {
  const c = rgb(hex);
  const max = Math.max(...c);
  const sat = max ? 1 - Math.min(...c) / max : 0;
  const k = sat ? Math.max(1, Math.min(boost, 0.75 / sat)) : 1;
  // the color at full value, each channel's distance from the brightest one stretched by k
  const unit = c.map((x) => (max ? 1 - (1 - x / max) * k : 1));
  let lo = 0;
  let hi = 1;
  for (let i = 0; i < 18; i++) {
    const v = (lo + hi) / 2;
    if (lum(hexOf(unit.map((x) => x * v * 255))) > target) hi = v;
    else lo = v;
  }
  return hexOf(unit.map((x) => x * hi * 255));
}

/**
 * `color` walked toward `toward` (in growing steps, the last one lands on `toward` itself) until it has `ratio`:1
 * against a surface of luminance `surfaceLum`. Returns where it stopped either way — check with contrast() when the
 * ratio must hold.
 */
export function reach(color: string, toward: string, surfaceLum: number, ratio: number): string {
  let c = color;
  for (let i = 0; i < 40 && contrast(lum(c), surfaceLum) < ratio; i++) c = mix(c, toward, i < 39 ? 0.05 + i * 0.01 : 1);
  return c;
}

/** Warren's signal red (tokens.css --danger) and how near it, in degrees of hue, a color must be to count as it */
const SIGNAL_RED = '#ff3b45';
const SIGNAL = [12, 30] as const;
/**
 * How far a color is from being Warren's signal red, 0..1: 0 for a red within SIGNAL[0]° of it, 1 beyond SIGNAL[1]°
 * and for anything too grey to be a red at all. Red means unread / danger / hang up in Warren, so a look's red does
 * not get to paint the chrome (chatAmbient) or to be a call's "on" switch (chat-theme engine).
 */
export function free(c: string): number {
  if (chroma(c) < 0.3) return 1;
  const d = Math.abs(hue(c) - hue(SIGNAL_RED));
  return Math.min(1, Math.max(0, (Math.min(d, 360 - d) - SIGNAL[0]) / (SIGNAL[1] - SIGNAL[0])));
}
