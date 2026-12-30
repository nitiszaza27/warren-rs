// Round 31. A call that goes through Cloudflare Realtime SFU: sfu.ts does the WebRTC, this decides what to pull.
// (Moved here from callControls when calls got a second way to go — engine.ts.) Who published what is kept by the
// Worker's CallDO and arrives as the call's `media`; receive() pulls what is wanted of it and closes the rest.
import type { IceServer } from '$shared/types';
import type { CallParticipantMedia, CallTrackKind } from './callTypes';
import type { CallEngine, EngineHooks, PushItem } from './engine';
import { SfuClient } from './sfu';

export class CfEngine implements CallEngine {
  readonly via = 'cf' as const;
  private readonly client: SfuClient;
  /** kind → the mid it is sent on */
  private readonly published = new Map<CallTrackKind, string>();
  /** the same for what is not sent any more, but was the last line there was (sfu.ts, `last`): it says nothing, and is taken up again */
  private readonly parked = new Map<CallTrackKind, string>();
  /** `${sessionId}/${trackName}` → what was pulled */
  private readonly pulled = new Map<string, { mid: string; userId: string; kind: CallTrackKind }>();

  constructor(channelId: string, iceServers: IceServer[], private readonly hooks: EngineHooks) {
    this.client = new SfuClient(channelId, iceServers);
    const pc = this.client.pc;
    pc.addEventListener('connectionstatechange', () => {
      const st = pc.connectionState;
      if (st === 'connected') hooks.state('connected');
      else if (st === 'disconnected') hooks.state('unsteady');
      else if (st === 'failed') hooks.state('failed');
    });
  }

  async connect(): Promise<void> {
    await this.client.connect();
  }

  async publish(items: PushItem[]): Promise<CallTrackKind[]> {
    const again: CallTrackKind[] = [];
    const anew: PushItem[] = [];
    for (const i of items) {
      const mid = this.parked.get(i.kind);
      if (!mid) {
        anew.push(i);
        continue;
      }
      await this.client.replace(mid, i.track);
      this.parked.delete(i.kind);
      this.published.set(i.kind, mid);
      again.push(i.kind);
    }
    if (!anew.length) return again;
    const pushed = await this.client.push(anew);
    for (const p of pushed) this.published.set(p.kind, p.mid);
    return [...again, ...pushed.map((p) => p.kind)];
  }

  async unpublish(kind: CallTrackKind): Promise<void> {
    const mid = this.published.get(kind);
    this.published.delete(kind);
    if (!mid) return;
    if (this.client.last([mid])) {
      this.parked.set(kind, mid);
      return this.client.replace(mid, null);
    }
    await this.client.close([mid]);
  }

  async replace(kind: CallTrackKind, track: MediaStreamTrack): Promise<void> {
    const mid = this.published.get(kind);
    if (mid) await this.client.replace(mid, track);
  }

  async receive(media: CallParticipantMedia[], myId: string | null, wanted: Set<string>): Promise<boolean> {
    const c = this.client;
    if (!c.sessionId) return false;
    const desired = new Map<string, { userId: string; kind: CallTrackKind; sessionId: string; trackName: string }>();
    for (const p of media) {
      if (p.userId === myId || !p.sessionId || p.sessionId === c.sessionId) continue;
      for (const t of p.tracks) {
        const want =
          t.kind === 'audio' ||
          (t.kind === 'video' && p.video && wanted.has(`${p.userId}:video`)) ||
          (t.kind === 'screen' && p.screen && wanted.has(`${p.userId}:screen`));
        if (want) desired.set(`${p.sessionId}/${t.trackName}`, { userId: p.userId, kind: t.kind, sessionId: p.sessionId, trackName: t.trackName });
      }
    }
    const toClose = [...this.pulled.entries()].filter(([k]) => !desired.has(k));
    const toPull = [...desired.entries()].filter(([k]) => !this.pulled.has(k));
    if (toClose.length) {
      for (const [k, v] of toClose) {
        this.pulled.delete(k);
        this.hooks.remote(k, v.userId, v.kind, null);
      }
      await c.close(toClose.map(([, v]) => v.mid)).catch((e) => console.warn('close tracks failed', e));
    }
    if (!toPull.length) return false;
    const got = await c.pull(toPull.map(([, v]) => ({ sessionId: v.sessionId, trackName: v.trackName })));
    for (const g of got) {
      const k = `${g.sessionId}/${g.trackName}`;
      const d = desired.get(k);
      if (!d) continue;
      this.pulled.set(k, { mid: g.mid, userId: d.userId, kind: d.kind });
      this.hooks.remote(k, d.userId, d.kind, g.track);
    }
    // a publisher that is still negotiating answers with a per-track error: ask again shortly
    return got.length < toPull.length;
  }

  destroy(): void {
    this.client.destroy();
    this.pulled.clear();
    this.published.clear();
    this.parked.clear();
  }
}
