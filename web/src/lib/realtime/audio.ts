// OWNER: Agent 2. One shared AudioContext for ringtones, UI blips and speaking detection. No audio files:
// every sound is synthesized with oscillators (§10 Agent 2: "ringtone generated with WebAudio").

let ctx: AudioContext | null = null;

export function audioContext(): AudioContext | null {
  if (typeof AudioContext === 'undefined') return null;
  ctx ??= new AudioContext();
  if (ctx.state === 'suspended') ctx.resume().catch(() => {});
  return ctx;
}

function note(ac: AudioContext, freq: number, at: number, dur: number, gain: number, type: OscillatorType = 'sine') {
  const osc = ac.createOscillator();
  const g = ac.createGain();
  osc.type = type;
  osc.frequency.value = freq;
  g.gain.setValueAtTime(0, at);
  g.gain.linearRampToValueAtTime(gain, at + 0.015);
  g.gain.exponentialRampToValueAtTime(0.0001, at + dur);
  osc.connect(g).connect(ac.destination);
  osc.start(at);
  osc.stop(at + dur + 0.05);
  return osc;
}

/**
 * Looping ring: 'incoming' is a bright minor arpeggio (E5 G5 B5 E6, twice), 'outgoing' a soft two-note ringback.
 * Returns a stop function.
 */
export function startRingtone(kind: 'incoming' | 'outgoing'): () => void {
  const ac = audioContext();
  if (!ac) return () => {};
  const live = new Set<OscillatorNode>();
  const pattern = () => {
    const t = ac.currentTime + 0.05;
    const add = (o: OscillatorNode) => {
      live.add(o);
      o.onended = () => live.delete(o);
    };
    if (kind === 'incoming') {
      const notes = [659.25, 783.99, 987.77, 1318.51];
      for (let rep = 0; rep < 2; rep++) {
        notes.forEach((f, i) => add(note(ac, f, t + rep * 0.62 + i * 0.13, 0.24, 0.09, 'triangle')));
      }
    } else {
      add(note(ac, 440, t, 0.9, 0.035));
      add(note(ac, 554.37, t, 0.9, 0.03));
    }
  };
  pattern();
  const timer = setInterval(pattern, kind === 'incoming' ? 2400 : 3000);
  return () => {
    clearInterval(timer);
    for (const o of live) {
      try {
        o.stop();
      } catch {
        /* already stopped */
      }
    }
    live.clear();
  };
}

/** Short UI sounds for join / leave / mute / unmute. */
export function blip(kind: 'join' | 'leave' | 'mute' | 'unmute'): void {
  const ac = audioContext();
  if (!ac) return;
  const t = ac.currentTime + 0.01;
  const seq: Record<typeof kind, number[]> = {
    join: [523.25, 783.99],
    leave: [783.99, 523.25],
    mute: [392],
    unmute: [587.33],
  };
  seq[kind].forEach((f, i) => note(ac, f, t + i * 0.09, 0.14, 0.06, 'sine'));
}

/**
 * Audio level meter: one interval for every watched track (cheap, and stops when nothing is watched).
 * `onLevel` gets an RMS-ish level in 0..1 every ~100 ms.
 */
interface Watch {
  source: MediaStreamAudioSourceNode;
  analyser: AnalyserNode;
  buf: Float32Array<ArrayBuffer>;
  onLevel: (level: number) => void;
}

const watches = new Map<string, Watch>();
let loop: ReturnType<typeof setInterval> | null = null;

export function watchLevel(key: string, track: MediaStreamTrack, onLevel: (level: number) => void): void {
  unwatchLevel(key);
  const ac = audioContext();
  if (!ac) return;
  const source = ac.createMediaStreamSource(new MediaStream([track]));
  const analyser = ac.createAnalyser();
  analyser.fftSize = 512;
  analyser.smoothingTimeConstant = 0.3;
  source.connect(analyser);
  watches.set(key, { source, analyser, buf: new Float32Array(new ArrayBuffer(analyser.fftSize * 4)), onLevel });
  loop ??= setInterval(tick, 100);
}

export function unwatchLevel(key: string): void {
  const w = watches.get(key);
  if (!w) return;
  w.source.disconnect();
  watches.delete(key);
  if (!watches.size && loop) {
    clearInterval(loop);
    loop = null;
  }
}

function tick() {
  for (const w of watches.values()) {
    w.analyser.getFloatTimeDomainData(w.buf);
    let sum = 0;
    for (let i = 0; i < w.buf.length; i++) sum += w.buf[i]! * w.buf[i]!;
    w.onLevel(Math.min(1, Math.sqrt(sum / w.buf.length) * 4));
  }
}
