// Talking to each other, and watching or listening together (engine/live), in a browser. The engine says how it should be and is told how it is; this file only brings the two together. An
// app has a page of its own for each of them (apple/shell/Live.swift); here they lie over the canvas, under the field one types in.

import { apple } from './phone.js'

/** Can people talk to each other in this browser? (Not where the page came over a line that is not safe: it gets no microphone there.) */
export const carries = (win = globalThis) => !!(win.RTCPeerConnection && win.navigator?.mediaDevices?.getUserMedia)

/** For trying it out, on this machine only: `?tone=440` is a drawn face and a voice that high in place of a camera and a microphone, and nothing is heard. */
export function trial(at = globalThis.location) {
  const tone = Number(new URLSearchParams(at.search).get('tone'))
  return /(^|\.)localhost$/.test(at.hostname) && tone > 0 ? tone : 0
}

/** `read`: brings engine/live. `said` and `showed`: what those two have to say, for the engine. `can`: may this machine show its own screen? */
export function together({ pics, box, read, said, showed, tone = 0, win = globalThis }) {
  let parts = null, live = null, player = null, want = null, show = null, talk = null
  // (it did not come: once more the next time something is wanted of it)
  const bring = () => (parts ??= read().catch((e) => { parts = null; console.warn('together', e) }))
  const up = (m) => {
    if (!m) return
    if (want?.page && !live) {
      live = m.live(pics, (s) => said(JSON.stringify(s)), { tone, mute: tone > 0 })
      return said(JSON.stringify({ t: 'up', screen: tone > 0 || (!apple(win.navigator) && 'getDisplayMedia' in win.navigator.mediaDevices) })) // (now it says everything once more. An iPhone says that it can, and shows nobody anything)
    }
    if (show?.page && !player) player = m.shows(box, (s) => showed(JSON.stringify(s)), tone > 0)
  }
  // whoever closes the page is gone for the others at once, and not only when nothing has come from them for a while
  win.addEventListener('pagehide', () => { if (talk) win.fetch(`/api/channels/${talk}/watch`, { method: 'POST', keepalive: true, credentials: 'same-origin', headers: { 'X-Warren': '1', 'Content-Type': 'application/json' }, body: '{"op":"leave"}' }).catch(() => {}); talk = null })
  return {
    want(json) { want = JSON.parse(json); if (live) live.want(want); else if (want.page) bring().then(up) },
    show(json) { show = JSON.parse(json); talk = show.talk ?? null; if (player) player.show(show); else if (show.page) bring().then(up) },
    /** What was refused is asked for once more. */
    again: () => live?.again(),
    /** What somebody did to the browser they are in with others, in order. */
    hand: (json) => live?.hand(JSON.parse(json)),
    how: () => player?.how() ?? '',
  }
}
