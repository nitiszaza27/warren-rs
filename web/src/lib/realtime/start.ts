/** What a picture may begin with, in kbit a second: as much as LiveKit gives its own. */
const START = 'x-google-start-bitrate=1000';
/**
 * The answer to what we send, with that written in it, for this side alone. Without it a browser begins at 300: a shared screen may not be made smaller, so WebKit sent its first picture
 * and then nothing for 3.2 s, and a camera began 320 wide. What the line really carries is found out from there on, as ever.
 */
export function startsWell(sdp: string): string {
  return sdp
    .split(/^(?=m=)/m)
    .map((part) => {
      if (!part.startsWith('m=video') || part.includes('x-google-start-bitrate')) return part;
      for (const [line, pt] of part.matchAll(/^a=rtpmap:(\d+) (?:VP8|VP9|H264|H265|AV1)\/90000/gim)) {
        const has = new RegExp(`^a=fmtp:${pt} [^\\r\\n]*`, 'm').exec(part)?.[0];
        part = part.replace(has ?? line, has ? `${has};${START}` : `${line}\r\na=fmtp:${pt} ${START}`);
      }
      return part;
    })
    .join('');
}

const rest = (ms: number) => new Promise((r) => setTimeout(r, ms));
/**
 * Now and then WebKit makes the first picture of a screen and then no more, though new ones come in; with nothing on it the line is soon believed to carry no more than a voice, and nobody ever sees
 * that screen. Sending it once more from the beginning ends that. So it is looked at while it is new, until it goes. A screen on which nothing moves is left alone: nothing comes in either.
 */
export async function keepsGoing(sender: RTCRtpSender, over: () => boolean, every = 800): Promise<number> {
  let [made, came, well, again] = [0, 0, 0, 0];
  for (let n = 0; n < 40 && well < 3 && again < 4; n++) {
    await rest(every);
    if (over() || sender.track?.readyState !== 'live') break;
    let [m, c] = [0, 0];
    for (const r of (await sender.getStats()).values()) {
      if (r.type === 'outbound-rtp') m = r.framesEncoded ?? 0;
      if (r.type === 'media-source') c = r.frames ?? 0;
    }
    const stands = n > 0 && m === made && c - came >= 3;
    if (m - made >= 3) well++;
    [made, came] = [m, c];
    if (!stands) continue;
    again++;
    well = 0;
    for (const active of [false, true]) {
      const p = sender.getParameters();
      for (const e of p.encodings) e.active = active;
      await sender.setParameters(p);
      if (!active) await rest(100);
    }
  }
  return again;
}
