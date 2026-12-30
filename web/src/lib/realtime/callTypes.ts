// OWNER: Agent 2. Call media types shared by the Worker (routes/calls.ts, do/CallDO.ts) and the SPA.
// Dependency-free on purpose (type-only import from $shared) so both tsconfigs can include it.
import type { CallState, ID, UserLite } from '$shared/types';

/** What a published SFU track carries. 'screen' is a video track from getDisplayMedia. */
export type CallTrackKind = 'audio' | 'video' | 'screen';

export interface CallTrack {
  trackName: string;
  kind: CallTrackKind;
  mid: string;
}

/** Per-participant media state kept by CallDO (§6 "CallDO: participants, SFU session ids"). */
export interface CallParticipantMedia {
  userId: ID;
  /** Realtime SFU session id; null until the client created one (always null in a call that goes via 'th') */
  sessionId: string | null;
  tracks: CallTrack[];
  muted: boolean;
  deafened: boolean;
  video: boolean;
  screen: boolean;
  joinedAt: number;
  /** round 47: in a crew's talk where they may not write: they hear the others and send nothing */
  listens?: true;
  /** round 53: nothing new comes of their screen just now (a window that was put away): what is seen is its last picture */
  held?: boolean;
  /** round 53: whose screens they have before them just now, so that whoever shows one knows who sees it. Missing: an app that does not say */
  watches?: ID[];
}

export type CallMediaPatch = Partial<Pick<CallParticipantMedia, 'muted' | 'deafened' | 'video' | 'screen' | 'held' | 'watches'>>;

/**
 * CALL_RING / CALL_UPDATE payloads and READY.calls entries carry an extra `media` field on top of the frozen
 * CallState (additive, documented in docs/handoff/agent-2.md). Old consumers simply ignore it.
 */
export type CallStateWithMedia = CallState & {
  media?: CallParticipantMedia[];
  via?: CallVia;
  /** round 47: a call in a talk of a crew, and who is in it (an app does not know 2,000 people) */
  crewId?: ID;
  people?: UserLite[];
};

/**
 * Round 31 — which media server a call goes through (worker/rtc-th.ts): 'th' is Warren's own in Thailand (LiveKit),
 * 'cf' Cloudflare's Realtime SFU. Missing = 'cf' (events from before round 31). A call can move from 'th' to 'cf'
 * while it runs; everyone in it then reconnects.
 */
export type CallVia = 'cf' | 'th';

/** POST /api/calls/:channelId/th/token — where the Thai server is and my ticket into this call's room */
export interface ThTokenResponse {
  url: string;
  token: string;
}

// ---- Cloudflare Realtime SFU HTTP API shapes (https://developers.cloudflare.com/realtime/sfu/https-api/)

export interface SfuSessionDescription {
  type: 'offer' | 'answer';
  sdp: string;
}

export interface SfuTrackObject {
  location: 'local' | 'remote';
  mid?: string;
  /** remote tracks: the publisher's session id */
  sessionId?: string;
  trackName: string;
  /** Warren-only hint for local tracks (stripped before forwarding to the SFU) */
  kind?: CallTrackKind;
  errorCode?: string;
  errorDescription?: string;
}

export interface SfuTracksRequest {
  sessionDescription?: SfuSessionDescription;
  tracks: SfuTrackObject[];
}

export interface SfuTracksResponse {
  requiresImmediateRenegotiation?: boolean;
  sessionDescription?: SfuSessionDescription;
  tracks?: SfuTrackObject[];
  errorCode?: string;
  errorDescription?: string;
}

export interface SfuCloseRequest {
  tracks: { mid: string }[];
  sessionDescription?: SfuSessionDescription;
  force?: boolean;
}

export interface SfuCloseResponse {
  requiresImmediateRenegotiation?: boolean;
  sessionDescription?: SfuSessionDescription;
  tracks?: { mid: string; errorCode?: string; errorDescription?: string }[];
  errorCode?: string;
  errorDescription?: string;
}

export interface SfuRenegotiateRequest {
  sessionDescription: SfuSessionDescription;
}

/** GET /api/calls/:channelId/sfu/state */
export interface CallMediaStateResponse {
  call: CallState | null;
  participants: CallParticipantMedia[];
}
