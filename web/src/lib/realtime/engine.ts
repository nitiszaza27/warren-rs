// Round 31. What callControls needs from a media server, whichever one a call goes through (`CallVia`, callTypes.ts):
//   engine-cf.ts   Cloudflare Realtime SFU, over sfu.ts — who has which track is kept by the Worker's CallDO
//   engine-th.ts   Warren's own server in Thailand (LiveKit) — the server itself says who has which track
// Each is its own lazy chunk; a call loads only the one it uses. Types only here, so importing this costs nothing.
import type { CallParticipantMedia, CallTrackKind, CallVia } from './callTypes';

export interface PushItem {
  track: MediaStreamTrack;
  kind: CallTrackKind;
  maxBitrate?: number;
}

/**
 * connected  media flows
 * unsteady   it stopped and the engine is getting it back by itself
 * failed     gone for good: start over with a new engine
 * replaced   this account joined the same call somewhere else (another tab, the phone), which now has it
 */
export type EngineState = 'connected' | 'unsteady' | 'failed' | 'replaced';

export interface EngineHooks {
  state(st: EngineState): void;
  /** someone's voice or picture started arriving (a track) or stopped (null). `key` names it until it stops. */
  remote(key: string, userId: string, kind: CallTrackKind, track: MediaStreamTrack | null): void;
}

export interface CallEngine {
  readonly via: CallVia;
  /** Reach the media server. Rejects when it cannot be reached (or the server refuses). */
  connect(): Promise<void>;
  /** Start sending these. Resolves with the kinds the server took. Never stops a track: the caller owns them. */
  publish(items: PushItem[]): Promise<CallTrackKind[]>;
  unpublish(kind: CallTrackKind): Promise<void>;
  /** Another microphone / camera for a kind already being sent — no renegotiation. */
  replace(kind: CallTrackKind, track: MediaStreamTrack): Promise<void>;
  /**
   * Receive exactly this: everyone's voice, and the pictures named in `wanted` (`${userId}:video` / `:screen` — the
   * ones on screen). `media` is the call's state from the Worker. Resolves true when it should be asked again in a
   * moment (someone is still setting up).
   */
  receive(media: CallParticipantMedia[], myId: string | null, wanted: Set<string>): Promise<boolean>;
  destroy(): void;
}
