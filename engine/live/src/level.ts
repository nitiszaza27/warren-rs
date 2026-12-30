// Who is talking: how loud each voice is, ten times a second, and only whether somebody began or stopped is said.
const LOUD = 0.05;
const HOLD_MS = 400;
let ctx: AudioContext | null = null;
export const sound = (): AudioContext => {
  ctx ??= new AudioContext();
  if (ctx.state !== 'running') void ctx.resume().catch(() => {});
  return ctx;
};
interface Ear {
  who: string;
  from: MediaStreamAudioSourceNode;
  an: AnalyserNode;
  buf: Float32Array<ArrayBuffer>;
}
export class Levels {
  private ears = new Map<string, Ear>();
  private last = new Map<string, number>();
  private was = '';
  private timer: ReturnType<typeof setInterval> | null = null;
  /** `heard`: how loud it is on the ear called `try` (0 to 1), whose voice counts as nobody's */
  constructor(private readonly said: (who: string[]) => void, private readonly heard: (v: number) => void = () => {}) {}
  hear(key: string, who: string, track: MediaStreamTrack): void {
    this.drop(key);
    const ac = sound();
    const an = ac.createAnalyser();
    an.fftSize = 512;
    const from = ac.createMediaStreamSource(new MediaStream([track]));
    from.connect(an);
    this.ears.set(key, { who, from, an, buf: new Float32Array(new ArrayBuffer(an.fftSize * 4)) });
    this.timer ??= setInterval(() => this.listen(), 100);
  }
  drop(key: string): void {
    this.ears.get(key)?.from.disconnect();
    this.ears.delete(key);
    if (this.ears.size || !this.timer) return;
    clearInterval(this.timer);
    this.timer = null;
    this.last.clear();
    this.tell([]);
  }
  private listen(): void {
    const now = Date.now();
    for (const [key, e] of this.ears) {
      e.an.getFloatTimeDomainData(e.buf);
      let sum = 0;
      for (const x of e.buf) sum += x * x;
      const v = Math.sqrt(sum / e.buf.length);
      // (as an ear has it: twice as loud is a step, and a quiet room is nothing)
      if (key === 'try') this.heard(Math.min(1, Math.max(0, 1 + Math.log10(Math.max(v, 1e-5)) / 2.2) * 1.25));
      else if (v * 4 > LOUD) this.last.set(e.who, now);
    }
    this.tell([...this.last].filter(([, at]) => now - at < HOLD_MS).map(([who]) => who));
  }
  private tell(who: string[]): void {
    const key = who.sort().join();
    if (key !== this.was) this.said(who);
    this.was = key;
  }
}
