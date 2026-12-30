// In an app: apple/shell/Live.swift opens this page, says `warren.want(…)` and hears what is said here.
import { live, type Live } from './live';
import type { Say } from './wire';
declare global {
  interface Window {
    webkit?: { messageHandlers: { live: { postMessage(m: string): void } } };
    warren: Live;
  }
}
const asked = new URLSearchParams(location.search);
const test = Number(asked.get('tone') ?? 0);
const say: Say = (m) => window.webkit?.messageHandlers.live.postMessage(JSON.stringify(m));
window.warren = live(document.getElementById('pics')!, say, { tone: test, mute: asked.has('mute') });
for (const e of ['error', 'unhandledrejection'] as const) addEventListener(e, (x) => console.warn('live', (x as ErrorEvent).message ?? (x as PromiseRejectionEvent).reason));
say({ t: 'up', screen: !!test || 'getDisplayMedia' in (navigator.mediaDevices ?? {}) });
// (what nearly every call needs is read now, and not when somebody waits for it)
void import('../../../web/src/lib/realtime/engine-cf').catch(() => {});
