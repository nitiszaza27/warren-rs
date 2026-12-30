// What somebody shows of their screen, as far as the browser says it: which kind, what it is called, and whether their own view of it has to stand still (pics.ts, Still).
import type { Shows } from './wire';

/** What a browser calls it. Chrome gives a number for a name ("window:1482:0", "web-contents-media-stream://…"): that is none */
export const named = (label: string): string => (/^(screen|window|tab|display|monitor|web-contents|browser)\b.*[:\d]/i.test(label) || label.includes('://') ? '' : label.replace(/\s+/g, ' ').trim().slice(0, 80));
const SURFACE: Record<string, Shows['as']> = { monitor: 'screen', window: 'window', application: 'window', browser: 'tab' };
/** (`shows`: a drawn one says itself what it is, stand.ts) */
export type Screen = MediaStreamTrack & { shows?: { as: Shows['as']; name: string } };
/** What it is that is shown. A browser that does not say (Firefox): as large as the whole screen, it is taken for that */
export function shown(v: Screen, whole = { w: screen.width * devicePixelRatio, h: screen.height * devicePixelRatio }, mine = { w: outerWidth * devicePixelRatio, h: outerHeight * devicePixelRatio }): Pick<Shows, 'as' | 'name' | 'still'> {
  if (v.shows) return { ...v.shows, still: v.shows.as === 'screen' };
  const s = v.getSettings() as MediaTrackSettings & { displaySurface?: string };
  const as = SURFACE[s.displaySurface ?? ''] ?? (s.width && s.height && Math.abs(s.width / s.height - whole.w / whole.h) < 0.01 && s.width >= whole.w / 2 - 2 ? 'screen' : '');
  // (a window exactly as large as this one may be this one, and then it has itself in it like the whole screen has)
  const self = as === 'window' && !!s.width && !!s.height && Math.abs(s.width - mine.w) < 3 && Math.abs(s.height - mine.h) < 3;
  return { as, name: as === 'screen' ? '' : named(v.label), still: as === 'screen' || self };
}
