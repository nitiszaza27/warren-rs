/** What somebody can choose not to be told of (settings, "การแจ้งเตือน"). `messages`, `calls` and `crews` are what rings and what a phone is woken
 *  for: what was said is there all the same. The others are lines in the bell, and are not written there at all. */
export const HUSH = ['messages', 'calls', 'crews', 'hearts', 'comments', 'friends'] as const;
export type Hush = (typeof HUSH)[number];
