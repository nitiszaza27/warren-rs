// Round 56: a room is a group that has a number: whoever types it is in (worker/routes/rooms.ts, docs/api.md §29).
export const ROOM = {
  digits: 6,
  /** how long a number is good. The room itself stays */
  ttlMs: 24 * 60 * 60 * 1000,
} as const;

/** What somebody typed or pasted, "483 920", "483-920" or the whole link, as the number it is; '' when it is none */
export function codeOf(v: unknown): string {
  if (typeof v !== 'string' || v.length > 200) return '';
  const digits = (/\/r\/([\d\s-]+)/.exec(v)?.[1] ?? v).replace(/[๐-๙]/g, (d) => String(d.charCodeAt(0) - 0x0e50)).replace(/[\s-]/g, '');
  return /^[1-9]\d{5}$/.test(digits) ? digits : '';
}
/** What a guest is called who has not said. It tells nobody anything, so whoever is invited is not told it as somebody's name */
export const guestName = (thai: boolean): string => `${thai ? 'แขก' : 'Guest'} ${1000 + Math.floor(Math.random() * 9000)}`;
export const NAMELESS = /^(?:แขก|Guest) \d{4}$/;
/** as it is read out: three and three */
export const spaced = (code: string): string => `${code.slice(0, 3)} ${code.slice(3)}`;
