// The part of Warren that a browser does better than we could: sound and moving pictures between people. The engine paints everything else, and
// says what should be on (wire.ts). In an app this is a page of its own that nobody sees but its pictures; in a browser it is part of the page.
import { Calls } from './call';
import { Pics } from './pics';
import { ringer } from './ring';
import { stand } from './stand';
import type { Tab } from './tab';
import type { Say, TabWant, Want } from './wire';

export interface Live {
  want(w: Want): void;
  bye(): void;
  /** what somebody does in the browser that is open: `ViewerMsg`s, in order */
  hand(all: { t: string }[]): void;
  /** what was refused is asked for once more */
  again(): void;
  /** time went by: said by the app, whose clock goes on when a page's own is slowed down because nobody sees it */
  still(): void;
}
/** For trying it out. `tone`: a voice this high, in hertz, and a drawn face, in place of a microphone and a camera. `mute`: everything happens and nobody in the room hears it */
export interface Test {
  tone: number;
  mute: boolean;
}
/** `root`: lies over the engine's picture, as large as it */
export function live(root: HTMLElement, say: Say, test: Test = { tone: 0, mute: false }): Live {
  const pics = new Pics(root, (shapes) => (say({ t: 'pics', shapes }), calls.came(Object.keys(shapes))));
  const calls: Calls = new Calls({ say, picture: (who, kind, track, mine, stands) => pics.set(who, kind, track, mine, stands), stand: test.tone ? stand(test.tone) : null, mute: test.mute });
  const ring = ringer(test.mute);
  // the browser one is in with others. What it takes to be in one is only read when somebody is (the media server's own part, as for a call that goes through it)
  let tab: Tab | null = null;
  let turn = 0;
  let now: TabWant | null = null;
  const browser = (w: TabWant | null) => {
    now = w;
    if (tab && tab.turn !== w?.turn) (tab.bye(), (tab = null));
    if (tab) return tab.want(w!);
    if (!w || w.turn === turn) return;
    turn = w.turn;
    void import('./tab').then(
      (m) => now?.turn === w.turn && (tab = new m.Tab(now, { say, picture: (track) => pics.set('', 'tab', track, false), hands: (all) => pics.point(all), mute: test.mute })),
      () => say({ t: 'tab', turn: w.turn, is: 'off', why: 'far' }),
    );
  };
  addEventListener('pagehide', () => (calls.bye(), tab?.bye()));
  return {
    want(w) {
      ring(w.ring ?? '');
      calls.want(w);
      browser(w.tab ?? null);
      pics.want(w.panes, w.front ?? true);
    },
    bye: () => (calls.bye(), browser(null)),
    hand: (all) => all.forEach((m) => tab?.hand(m)),
    again: () => calls.anew(),
    still: () => calls.still(),
  };
}
