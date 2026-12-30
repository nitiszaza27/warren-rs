// OWNER: Agent 2. Cloudflare Realtime SFU client over one RTCPeerConnection (no SDK). Loaded lazily on first join.
// Same session/track pattern as Cloudflare's Orange Meets / partytracks:
//   push:  addTransceiver(sendonly) → offer → POST tracks/new {local} → apply answer
//   pull:  POST tracks/new {remote} → SFU offer → answer → PUT renegotiate → track = transceiver(mid).receiver.track
//   close: transceiver.stop() → offer → PUT tracks/close {force:false} → apply answer
// All SDP exchanges are serialized: the SFU requires one negotiation to finish before the next starts.
// Requests go to our Worker (/api/calls/:channelId/sfu/*), which adds the app token and checks call membership.
import { request } from '$lib/api';
import { keepsGoing, startsWell } from './start';
import type { IceServer } from '$shared/types';
import type {
  CallTrackKind,
  SfuCloseResponse,
  SfuSessionDescription,
  SfuTracksResponse,
} from './callTypes';

export interface PushItem {
  track: MediaStreamTrack;
  kind: CallTrackKind;
  maxBitrate?: number;
}

export interface Pushed {
  kind: CallTrackKind;
  trackName: string;
  mid: string;
  transceiver: RTCRtpTransceiver;
}

export interface PullItem {
  sessionId: string;
  trackName: string;
}

export interface Pulled extends PullItem {
  mid: string;
  track: MediaStreamTrack;
}

function rand(): string {
  return Math.random().toString(36).slice(2, 8);
}

export class SfuClient {
  readonly pc: RTCPeerConnection;
  sessionId: string | null = null;
  private queue: Promise<unknown> = Promise.resolve();
  private readonly base: string;
  private closed = false;
  /** lines nobody needs any more that had to stay, because nothing else was on the connection: they go with the next one that is closed */
  private readonly idle = new Set<string>();

  constructor(channelId: string, iceServers: IceServer[]) {
    this.pc = new RTCPeerConnection({ iceServers: iceServers as RTCIceServer[], bundlePolicy: 'max-bundle' });
    this.base = `/calls/${encodeURIComponent(channelId)}/sfu`;
  }

  private run<T>(fn: () => Promise<T>): Promise<T> {
    const p = this.queue.then(() => {
      if (this.closed) throw new Error('call closed');
      return fn();
    });
    this.queue = p.catch(() => {});
    return p;
  }

  connect(): Promise<string> {
    return this.run(async () => {
      const r = await request<{ sessionId: string }>('POST', `${this.base}/session`);
      this.sessionId = r.sessionId;
      return r.sessionId;
    });
  }

  push(items: PushItem[]): Promise<Pushed[]> {
    return this.run(async () => {
      const added = items.map((i) => ({
        kind: i.kind,
        trackName: `${i.kind}-${rand()}`,
        transceiver: this.pc.addTransceiver(i.track, {
          direction: 'sendonly',
          ...(i.maxBitrate ? { sendEncodings: [{ maxBitrate: i.maxBitrate }] } : {}),
        }),
      }));
      try {
        const offer = await this.pc.createOffer();
        await this.pc.setLocalDescription(offer);
        const res = await request<SfuTracksResponse>('POST', `${this.base}/tracks/new`, {
          sessionDescription: { type: 'offer', sdp: offer.sdp! },
          tracks: added.map((a) => ({ location: 'local', mid: a.transceiver.mid, trackName: a.trackName, kind: a.kind })),
        });
        if (res.sessionDescription) await this.apply(res.sessionDescription);
        const failed = new Set((res.tracks ?? []).filter((t) => t.errorCode).map((t) => t.trackName));
        for (const a of added) if (failed.has(a.trackName)) a.transceiver.stop();
        for (const a of added) if (a.kind === 'screen' && !failed.has(a.trackName)) void keepsGoing(a.transceiver.sender, () => this.closed).then((n) => n && console.warn('a screen stood, begun again', n), () => {});
        return added
          .filter((a) => !failed.has(a.trackName))
          .map((a) => ({ ...a, mid: a.transceiver.mid! }));
      } catch (err) {
        await this.rollback();
        for (const a of added) a.transceiver.stop();
        throw err;
      }
    });
  }

  pull(items: PullItem[]): Promise<Pulled[]> {
    if (!items.length) return Promise.resolve([]);
    return this.run(async () => {
      const res = await request<SfuTracksResponse>('POST', `${this.base}/tracks/new`, {
        tracks: items.map((t) => ({ location: 'remote', sessionId: t.sessionId, trackName: t.trackName })),
      });
      if (res.sessionDescription) await this.apply(res.sessionDescription);
      const out: Pulled[] = [];
      for (const t of res.tracks ?? []) {
        if (t.errorCode || !t.mid || !t.sessionId) continue;
        const tr = this.pc.getTransceivers().find((x) => x.mid === t.mid);
        if (tr) out.push({ sessionId: t.sessionId, trackName: t.trackName, mid: t.mid, track: tr.receiver.track });
      }
      return out;
    });
  }

  /**
   * Would nothing be left on the connection without these? Then they may not be closed: an offer without a single line has no group for them to be in,
   * WebKit and Chrome refuse it ("max-bundle configured but session description has no BUNDLE group"), and refuse every one after it as well.
   */
  last(mids: string[]): boolean {
    return !this.pc.getTransceivers().some((t) => t.mid && !mids.includes(t.mid) && !this.idle.has(t.mid) && t.currentDirection && t.currentDirection !== 'inactive' && t.currentDirection !== 'stopped');
  }

  close(these: string[]): Promise<void> {
    if (!these.length) return Promise.resolve();
    return this.run(async () => {
      if (this.last(these)) return these.forEach((m) => this.idle.add(m));
      const mids = [...new Set([...these, ...this.idle])];
      this.idle.clear();
      for (const mid of mids) {
        const tr = this.pc.getTransceivers().find((x) => x.mid === mid);
        if (tr && tr.currentDirection !== 'stopped') tr.stop();
      }
      const offer = await this.pc.createOffer();
      await this.pc.setLocalDescription(offer);
      try {
        const res = await request<SfuCloseResponse>('PUT', `${this.base}/tracks/close`, {
          tracks: mids.map((mid) => ({ mid })),
          sessionDescription: { type: 'offer', sdp: offer.sdp! },
          force: false,
        });
        if (res.sessionDescription) await this.apply(res.sessionDescription);
      } catch (err) {
        await this.rollback();
        throw err;
      }
    });
  }

  /** Swap the captured track of a published sender (device change) — no renegotiation. */
  async replace(mid: string, track: MediaStreamTrack | null): Promise<void> {
    const tr = this.pc.getTransceivers().find((x) => x.mid === mid);
    await tr?.sender.replaceTrack(track);
  }

  destroy(): void {
    this.closed = true;
    try {
      this.pc.close();
    } catch {
      /* already closed */
    }
  }

  /** Apply an SFU description: an answer finishes our offer; an offer (pull) needs our answer back. */
  private async apply(desc: SfuSessionDescription): Promise<void> {
    await this.pc.setRemoteDescription(desc.type === 'answer' ? { ...desc, sdp: startsWell(desc.sdp) } : desc);
    if (desc.type !== 'offer') return;
    const answer = await this.pc.createAnswer();
    await this.pc.setLocalDescription(answer);
    await request('PUT', `${this.base}/renegotiate`, { sessionDescription: { type: 'answer', sdp: answer.sdp! } });
  }

  private async rollback() {
    if (this.pc.signalingState === 'have-local-offer') {
      try {
        await this.pc.setLocalDescription({ type: 'rollback' });
      } catch {
        /* nothing to roll back */
      }
    }
  }
}
