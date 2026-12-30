// Faces nobody has to upload: a picture that is an address. `/face/dots-moon-ink` is one of our own pictures in a look and a colour, `/face/ink-3f9a1c-sky` somebody
// out of a set of drawn people, always the same one for the same six letters. The Worker makes it when it is first asked for (worker/routes/face.ts); what
// is kept of somebody's face is only the address. The app has the same lists (engine/core/src/app/faces.rs reads this file).
import FACES from './faces.json';

export const { looks: LOOKS, inks: INKS, sets: SETS, papers: PAPERS, art: ART } = FACES;
/** how wide one can be had: the first in a list, the second beside a name, the last large */
export const FACE_WIDTHS = [160, 320, 480] as const;

export type FaceParts = { kind: 'look'; look: string; art: string; ink: string } | { kind: 'set'; set: string; seed: string; paper: string };
const SHAPE = /^\/face\/([a-z0-9]{1,12})-([a-z0-9]{1,12})-([a-z]{1,10})$/;
const SEED = /^[0-9a-f]{6}$/;
const has = (list: readonly { id: string }[], id: string) => list.some((x) => x.id === id);

/** what an address asks for, or null when it is none of ours. (A set is known by its six letters: "ink" is a colour and a set) */
export function faceParts(path: unknown): FaceParts | null {
  const m = typeof path === 'string' && path.length < 64 ? SHAPE.exec(path) : null;
  if (!m) return null;
  const [, a, b, c] = m as unknown as [string, string, string, string];
  if (has(SETS, a) && SEED.test(b)) return has(PAPERS, c) ? { kind: 'set', set: a, seed: b, paper: c } : null;
  return has(LOOKS, a) && has(ART, b) && has(INKS, c) ? { kind: 'look', look: a, art: b, ink: c } : null;
}
export const isFacePath = (path: unknown): boolean => faceParts(path) !== null;

/** Which sets somebody new gets one of. (The rest is there to be chosen) */
const QUICK = ['ink', 'ink', 'brush', 'brush', 'bold', 'doodle'];
const LIGHT = PAPERS.filter((p) => p.fill === 'ffffff').map((p) => p.id);
/** a face for whoever came without one */
export function quickFace(bytes: Uint8Array = crypto.getRandomValues(new Uint8Array(5))): string {
  const hex = [...bytes.subarray(0, 3)].map((b) => b.toString(16).padStart(2, '0')).join('');
  return `/face/${QUICK[bytes[3]! % QUICK.length]!}-${hex}-${LIGHT[bytes[4]! % LIGHT.length]!}`;
}
