// What the engine (core/src/app/together.rs) and this page say to each other. The engine says how it should be, whole, every time something of it
// changes; the page makes it so, and says how it is.
import type { PortalNo, PortalState } from '$shared/portal';
import type { CallStateWithMedia, CallTrackKind } from '../../../web/src/lib/realtime/callTypes';

export interface Want {
  /** for the shell: whether this page should be there. It is, where people talk or could begin to, a moment before anybody comes in */
  page?: boolean;
  /** it rings here (`in`), or there, where one calls (`out`) */
  ring?: '' | 'in' | 'out';
  /** the conversation whose call one is in; null: none */
  call: null | {
    id: string;
    /** counts how often somebody came into a call: the same number is the same time */
    turn: number;
    me: string;
    /** a crew: one comes in, and nobody is rung */
    crew: boolean;
    mic: boolean;
    /** hear nobody */
    deaf: boolean;
    /** one tries one's microphone: how loud it hears is said (`hears`), and nobody else hears it because of that */
    tries?: boolean;
    /** one plays or sings: the sound goes out as it is, nothing of it taken for noise */
    plays?: boolean;
    cam: '' | 'front' | 'back';
    /** what is on one's own screen is shown to the others. Which window, or all of it, the system asks */
    screen: boolean;
    /** counts how often somebody wanted to show something else instead: asked for once more, and until it is there the first goes on */
    swap?: number;
    /** by what one is heard, and hears: names out of `gear`; '': whatever the system uses */
    by: { mic: string; out: string };
    /** whom one does not want to hear, on this machine only */
    hush: string[];
    /** how the server last said it is */
    state: CallStateWithMedia | null;
  };
  /** the browser one is in with others (tab.ts); null or missing: none */
  tab?: null | TabWant;
  /** moving pictures, and where they lie */
  panes: Pane[];
  /** Warren is in front of everything here. While it is, one's own whole screen is not shown live in it: it would show itself, in itself, without end */
  front?: boolean;
}
/** What somebody shows of their screen, as far as the system says it. `name`: of the window or the tab, where it tells; `still`: seen by oneself as a picture that stands (see `Want.front`);
 *  `held`: nothing new comes of it (a window that was put away): the others see its last picture */
export interface Shows {
  as: 'screen' | 'window' | 'tab' | '';
  name: string;
  still: boolean;
  held: boolean;
}
export interface TabWant {
  /** counts how often somebody came into one: the same number is the same time */
  turn: number;
  /** the way in, as our server gave it (`CloudPass`). `open` and `ticket` only for whoever opens one */
  url: string;
  token: string;
  open?: string;
  ticket?: string;
  /** how loud, 0 to 100, for me only */
  vol: number;
  /** the others in it: the number their pointer goes by, and what is written on it, in which colour */
  who?: { n: number; name: string; ink: string }[];
}
export interface Pane {
  /** (nobody: it is the browser) */
  who: string;
  kind: Exclude<CallTrackKind, 'audio'> | 'tab';
  /** x, y, width, height, in points of the window */
  at: [number, number, number, number];
  /** only this much of it is to be seen: a list it lies in ends there */
  cut: [number, number, number, number];
  round: number;
  /** all of it, with nothing cut off its sides (a screen); else it fills the place (a face) */
  whole: boolean;
}

/** off: not in a call, or not any more. again: it is being picked up again */
export type Status = 'off' | 'joining' | 'on' | 'again';
export type Said =
  /** the page is there and listens: it is told how it should be, from the beginning. `screen`: this machine can show its own */
  | { t: 'up'; screen: boolean }
  | { t: 'call'; id: string; status: Status; /** why it is off, when nobody asked for that */ why?: string }
  /** the server's word on who is in it, from an answer of its own */
  | { t: 'state'; state: CallStateWithMedia }
  /** `denied`: the system was not allowed to; `none`: there is no such thing here; `listen`: one may only listen in there */
  | { t: 'mine'; mic: 'off' | 'asking' | 'on' | 'denied' | 'none' | 'listen'; cam: 'off' | 'asking' | 'on' | 'denied' | 'none'; screen: 'off' | 'asking' | 'on' | 'denied'; /** as soon as it was chosen */ shows?: Shows }
  /** the microphones and loudspeakers there are here, by name. No loudspeakers: the system decides that alone */
  | { t: 'gear'; mics: string[]; outs: string[] }
  /** how loud one's own microphone hears, 0 to 1, while it is tried */
  | { t: 'hears'; v: number }
  /** who is talking right now */
  | { t: 'loud'; who: string[] }
  /** which pictures come in, and how each is shaped: "<who>:video" to width by height */
  | { t: 'pics'; shapes: Record<string, number> }
  /** the browser: how far one is in it, and why not (`full`, `one`: you have one open already, `far`: its server is out of reach, `lost`, `replaced`, or what it said itself: `ended`, `time`, `idle`, `crashed`…) */
  | { t: 'tab'; turn: number; is: 'coming' | 'on' | 'again' | 'off'; why?: string }
  /** …where it is, who is in it and who has it in hand; why it did not do what was asked; what was copied out of it */
  | { t: 'tab'; turn: number; state: PortalState }
  | { t: 'tab'; turn: number; no: PortalNo }
  | { t: 'tab'; turn: number; clip: string };
export type Say = (s: Said) => void;

// ---------- what is on (show.ts): watching and listening together. A page by itself, for YouTube and the others play only on a page that has a real address

export interface Show {
  /** for the shell: whether that page should be there, and which talk it is about */
  page?: boolean;
  talk?: string | null;
  /** what is on, as the server last said, or as it will say in a moment; null: nothing */
  on: null | {
    /** this entry: the same video twice is two */
    key: string;
    id: string;
    /** whose player. For something on its own card, for oneself (alone.ts; its key begins with `alone:`): `in` the place's own, by the address in `id`; `film` and `gif` a file */
    src: 'yt' | 'sc' | 'sp' | 'ug' | 'in' | 'film' | 'gif';
    status: 'playing' | 'paused' | 'ended';
    /** it is at `pos` seconds when the server's clock says `at`, and goes on from there while it plays */
    pos: number;
    at: number;
    duration: number | null;
    /** I may decide for everybody: what I press on the player itself counts */
    may: boolean;
    /** what it is: a locked phone says so, with its cover (an address on our own server) */
    title?: string;
    by?: string;
    art?: string;
    /** six figures: the colour of whoever the place belongs to. SoundCloud's player can be had in any */
    tint?: string | null;
    /** (round 53) it is new, and begins when everybody's player has it, at `at` at the latest */
    gathers?: boolean;
    /** nobody else is at it: nobody is waited for */
    alone?: boolean;
  };
  /** the server's clock is so much ahead of this machine's, in ms: as far as the engine knows. This page asks for itself (clock.ts) and tells the engine */
  skew: number;
  /** how long a word of the server's takes to get here, ms */
  way?: number;
  /** where the player lies, and how much of it is to be seen; null: it is not in sight. Then a video stops here, and a song of UG COLDTER goes on */
  at: null | [number, number, number, number];
  cut: null | [number, number, number, number];
  round: number;
  /** how loud, 0 to 100, for me only; `low`: somebody is talking, so quieter */
  vol: number;
  low: boolean;
}
export type ShowSaid =
  | { t: 'show'; up: true }
  /** `short`: Spotify plays half a minute only to whoever is not signed in to it here. `blocked`: it wants to be pressed. `broken`: it does not play this one. `dumb`: it says that it plays,
   *  is at the end in the same moment, and nothing is heard (Spotify's half minute in Safari of macOS 27: a song in an element meant for videos) */
  | { t: 'show'; key: string; is: 'loads' | 'plays' | 'waits' | 'short' | 'blocked' | 'broken' | 'dumb' }
  /** somebody pressed on the player itself */
  | { t: 'show'; key: string; do: 'play' | 'pause'; pos: number }
  | { t: 'show'; key: string; do: 'ended' }
  | { t: 'show'; key: string; do: 'duration'; d: number }
  /** (round 53) the player has it and could begin at once; it needs so many ms from the server's word until it is heard, `begins` of them for itself. `at`: nobody else is here, and it begins then */
  | { t: 'show'; key: string; ready: true; need: number; begins: number; at?: number }
  /** how far the server's clock is ahead of `Date.now()` here, ms, and how long a word takes one way when nothing holds it up */
  | { t: 'show'; skew: number; line: number };
