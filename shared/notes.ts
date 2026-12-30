// Round 46: what happened to somebody while they were away: the bell (docs/api.md §15).
import type { CrewLite } from './crews';
import type { ID, UserLite } from './types';

export const NOTE_KINDS = ['like', 'comment', 'reply', 'named', 'friend', 'asks', 'wall', 'crew_in', 'crew_ask', 'crew_post', 'crew_story', 'crew_rank', 'top'] as const;
/** like, comment: on my post · reply: under a post where I wrote too · named: `@me` · friend: they said yes · asks: want to be friends ·
 *  wall: wrote on mine · crew_in: I was let in · crew_ask: want into a crew I look after · crew_post: on the board of a crew I want to hear everything
 *  of · crew_story: stories I have not seen in one of those · crew_rank: I have a new rank · top: I am in their Top 8 */
export type NoteKind = (typeof NOTE_KINDS)[number];
/** how many people one note counts: this many means "or more" */
export const NOTE_PEOPLE = 99;

export interface Note {
  /** the same for as long as it is about the same thing: a note that comes again replaces the one there is */
  id: string;
  kind: NoteKind;
  /** the last of them first, 3 at most. Empty when whoever did it is gone */
  who: UserLite[];
  /** how many people, those in `who` included */
  n: number;
  at: number;
  new: boolean;
  /** what they wrote, the newest of it: the first 140 characters */
  text?: string;
  /** `still`: its first picture; null: only words */
  post?: { id: ID; still: string | null; crew?: CrewLite; text?: string };
  crew?: CrewLite;
  /** the talk they were called in, and where */
  room?: { id: ID; name: string; messageId: ID };
  rank?: { id: ID; name: string; colour: string | null };
  /** it is about my own page: open that */
  page?: true;
}
