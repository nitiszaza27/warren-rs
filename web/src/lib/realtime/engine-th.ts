// Round 31. A call that goes through Warren's own media server in Thailand (LiveKit — worker/rtc-th.ts,
// deploy/rtc-th/). The one place livekit-client is imported, so it stays in this lazy chunk.
//
// What LiveKit does here that the Cloudflare engine has to do by hand, or cannot:
//   - a camera is sent in up to three sizes (simulcast) and the server hands each person the one their connection
//     and screen can take; a size nobody is watching is not encoded at all (dynacast)
//   - voice is sent twice over (Opus RED), so a lost packet is not a lost syllable, and near nothing in silence (DTX)
//   - a dropped connection is picked up again by the engine itself (ICE restart, then a full rejoin), over TCP when a
//     network blocks UDP
// Warren still decides what is received: every voice, and only the pictures that are on screen (receive()).
import {
  DisconnectReason,
  LogLevel,
  Room,
  RoomEvent,
  Track,
  setLogLevel,
  type LocalTrackPublication,
  type RemoteParticipant,
  type RemoteTrackPublication,
} from 'livekit-client';
import { request } from '$lib/api';
import type { CallParticipantMedia, CallTrackKind, ThTokenResponse } from './callTypes';
import type { CallEngine, EngineHooks, PushItem } from './engine';

const SOURCE: Record<CallTrackKind, Track.Source> = {
  audio: Track.Source.Microphone,
  video: Track.Source.Camera,
  screen: Track.Source.ScreenShare,
};
const KIND = new Map<Track.Source, CallTrackKind>([
  [Track.Source.Microphone, 'audio'],
  [Track.Source.Camera, 'video'],
  [Track.Source.ScreenShare, 'screen'],
]);

// (LiveKit narrates every connection step in the console; Warren's console is for things that went wrong)
setLogLevel(LogLevel.warn);

/** how long to wait for the server before the call is taken to Cloudflare instead (callControls) */
const SIGNAL_TIMEOUT_MS = 6_000;
const MEDIA_TIMEOUT_MS = 10_000;
/** Opus at 32 kbps is full-band speech; RED doubles what is sent, so a voice is about 64 kbps on the wire */
const VOICE_BPS = 32_000;
/** a camera capped at or under this (the lite and potato tiers: 500 and 300 kbps, devices.svelte.ts) is sent in one
 *  size: a second size would be a second encoder running on the phones that can least spare it, and at these
 *  rates the one size is already what a slow receiver would have been handed */
const LEAN_BPS = 600_000;

export class ThEngine implements CallEngine {
  readonly via = 'th' as const;
  private readonly room: Room;
  private readonly pubs = new Map<CallTrackKind, LocalTrackPublication>();
  private wanted = new Set<string>();
  /** null: not told yet */
  private inCall: Set<string> | null = null;
  private closed = false;

  constructor(private readonly channelId: string, private readonly hooks: EngineHooks) {
    const room = (this.room = new Room({
      // Warren's call stage says which pictures are on screen (receive()); LiveKit's own version of that needs to
      // own the <video> elements
      adaptiveStream: false,
      dynacast: true,
      // callControls says goodbye itself (pagehide → POST /leave), and a migration must not stop the microphone
      disconnectOnPageLeave: false,
      publishDefaults: { simulcast: true, dtx: true, red: true, stopMicTrackOnMute: false },
    }));
    room
      .on(RoomEvent.TrackPublished, (pub, who) => this.choose(pub, who))
      .on(RoomEvent.TrackSubscribed, (track, pub, who) => {
        const kind = KIND.get(pub.source);
        if (kind) hooks.remote(pub.trackSid, who.identity, kind, track.mediaStreamTrack);
      })
      .on(RoomEvent.TrackUnsubscribed, (_track, pub, who) => {
        const kind = KIND.get(pub.source);
        if (kind) hooks.remote(pub.trackSid, who.identity, kind, null);
      })
      .on(RoomEvent.Reconnecting, () => hooks.state('unsteady'))
      .on(RoomEvent.Reconnected, () => hooks.state('connected'))
      .on(RoomEvent.Disconnected, (reason) => {
        if (this.closed) return;
        hooks.state(reason === DisconnectReason.DUPLICATE_IDENTITY ? 'replaced' : 'failed');
      });
  }

  async connect(): Promise<void> {
    const { url, token } = await request<ThTokenResponse>('POST', `/calls/${encodeURIComponent(this.channelId)}/th/token`);
    if (this.closed) throw new Error('call closed');
    // no retries here: if the server cannot be reached the call is better off moving than waiting (callControls)
    await this.room.connect(url, token, {
      autoSubscribe: false,
      websocketTimeout: SIGNAL_TIMEOUT_MS,
      peerConnectionTimeout: MEDIA_TIMEOUT_MS,
      maxRetries: 0,
    });
    for (const who of this.room.remoteParticipants.values()) for (const pub of who.trackPublications.values()) this.choose(pub, who);
    this.hooks.state('connected');
  }

  async publish(items: PushItem[]): Promise<CallTrackKind[]> {
    const took: CallTrackKind[] = [];
    for (const i of items) {
      try {
        const pub = await this.room.localParticipant.publishTrack(i.track, {
          source: SOURCE[i.kind],
          ...(i.kind === 'audio'
            ? // (a voice stops between words; music does not, and what is quiet in it is not nothing)
              i.maxBitrate
              ? { audioPreset: { maxBitrate: i.maxBitrate }, dtx: false, red: false }
              : { audioPreset: { maxBitrate: VOICE_BPS } }
            : i.kind === 'video'
              ? { simulcast: (i.maxBitrate ?? 1_500_000) > LEAN_BPS, videoEncoding: { maxBitrate: i.maxBitrate ?? 1_500_000, maxFramerate: 30 } }
              : // a shared screen is one sharp picture: sizes of it would only cost the sharer's uplink
                { simulcast: false, screenShareEncoding: { maxBitrate: i.maxBitrate ?? 2_500_000, maxFramerate: 30 } }),
        });
        this.pubs.set(i.kind, pub);
        took.push(i.kind);
      } catch (e) {
        console.warn('publish failed', i.kind, e);
      }
    }
    return took;
  }

  async unpublish(kind: CallTrackKind): Promise<void> {
    const pub = this.pubs.get(kind);
    this.pubs.delete(kind);
    // (false: the track is the caller's to stop)
    if (pub?.track) await this.room.localParticipant.unpublishTrack(pub.track, false);
  }

  async replace(kind: CallTrackKind, track: MediaStreamTrack): Promise<void> {
    await this.pubs.get(kind)?.track?.replaceTrack(track, { userProvidedTrack: true });
  }

  receive(media: CallParticipantMedia[], _myId: string | null, wanted: Set<string>): Promise<boolean> {
    this.wanted = new Set(wanted);
    // (round 47: whoever may only listen in a crew's talk is not heard, whatever their machine sends)
    this.inCall = new Set(media.filter((m) => !m.listens).map((m) => m.userId));
    for (const who of this.room.remoteParticipants.values()) for (const pub of who.trackPublications.values()) this.choose(pub, who);
    return Promise.resolve(false);
  }

  destroy(): void {
    this.closed = true;
    this.pubs.clear();
    // (false: leave the microphone and camera running — a call that moves servers carries them over)
    void this.room.disconnect(false).catch(() => {});
  }

  /** every voice; a picture only while it is on screen. Round 45: of those Warren says are in the call: a pass to the room is good
   *  for two hours, also for somebody who was taken out of the call meanwhile */
  private choose(pub: RemoteTrackPublication, who: RemoteParticipant): void {
    const kind = KIND.get(pub.source);
    if (!kind) return;
    const want = (!this.inCall || this.inCall.has(who.identity)) && (kind === 'audio' || this.wanted.has(`${who.identity}:${kind}`));
    if (pub.isDesired !== want) pub.setSubscribed(want);
  }
}
