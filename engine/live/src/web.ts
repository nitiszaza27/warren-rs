// In a browser both halves are part of the engine's own page (engine/web/site/together.js reads this file once there is somebody to talk to): the voices and
// pictures of a call, and the player of what is on together. The players are other sites in frames of their own; what they may do is in public/_headers.
import { Shows } from './show';
import type { Show, ShowSaid } from './wire';
export { live } from './live';

export interface Player {
  show(w: Show): void;
  how(): string;
}
export function shows(root: HTMLElement, say: (s: ShowSaid) => void, mute: boolean): Player {
  const s = new Shows(root, say, mute, location.origin);
  // Somebody pressed on the player: that happens in a page of others and is not seen here, only that the keys went there. They are taken back in the next moment: whoever writes goes on
  // writing, and the next press is seen as well
  let had: Element | null = null;
  addEventListener('focusin', (e) => (had = e.target instanceof HTMLIFrameElement ? had : (e.target as Element)));
  addEventListener('blur', () =>
    setTimeout(() => {
      if (!root.contains(document.activeElement)) return;
      s.touched();
      (document.activeElement as HTMLElement).blur();
      window.focus();
      if (had?.isConnected) (had as HTMLElement).focus?.({ preventScroll: true });
    }),
  );
  say({ t: 'show', up: true });
  return { show: (w) => s.want(w), how: () => s.how() };
}
