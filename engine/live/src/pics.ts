// Moving pictures, over the engine's own: each lies exactly where the engine left a place for it, and is cut where the place ends.
// Nothing here can be pressed: fingers go through to the engine.
import type { Pane } from './wire';

interface Pic {
  track: MediaStreamTrack;
  mine: boolean;
  el: HTMLVideoElement;
  /** one's own whole screen: what is seen of it here is a picture that stands (Still) */
  still: Still | null;
}
/**
 * One's own whole screen, seen in Warren, has Warren in it, which has it in it, and so on, for the others as well. So it stands still: the picture from when it began, and each time somebody comes back
 * to Warren the last one from before they did, which is what they were showing. While they are away one is taken every second, and nothing here changes.
 */
class Still {
  readonly el = document.createElement('canvas');
  private kept: HTMLCanvasElement[] = [];
  private timer: ReturnType<typeof setInterval> | undefined;
  constructor(private readonly v: HTMLVideoElement) {
    this.el.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;display:block';
  }
  private take(to: HTMLCanvasElement): boolean {
    const { videoWidth: w, videoHeight: h } = this.v;
    if (!w || !h) return false;
    // (seen in a frame, never as large as it is)
    const k = Math.min(1, 1600 / w);
    [to.width, to.height] = [Math.round(w * k), Math.round(h * k)];
    to.getContext('2d')!.drawImage(this.v, 0, 0, to.width, to.height);
    return true;
  }
  /** the first there is */
  begin(): void {
    if (!this.el.dataset.on && this.take(this.el)) this.el.dataset.on = '1';
  }
  front(on: boolean): void {
    if (!on) {
      this.timer ??= setInterval(() => {
        const c = this.kept.length > 1 ? this.kept.shift()! : document.createElement('canvas');
        if (this.take(c)) this.kept.push(c);
      }, 1000);
      return;
    }
    clearInterval(this.timer);
    this.timer = undefined;
    // (not the newest: Warren may be on its way to the front in that one already)
    const last = this.kept[0];
    this.kept = [];
    if (!last) return;
    [this.el.width, this.el.height] = [last.width, last.height];
    this.el.getContext('2d')!.drawImage(last, 0, 0);
  }
  end(): void {
    clearInterval(this.timer);
    this.kept = [];
  }
}
/** Where somebody points in the browser everybody is in: 0 to 1 across and down */
export interface Point {
  n: number;
  name: string;
  ink: string;
  x: number;
  y: number;
}
const ARROW = 'M2 1.5 2 15.2 5.7 11.9 8.1 17.4 10.9 16.2 8.5 10.8 13.4 10.5Z';
/** words on this colour: dark on a light one */
const on = (ink: string) => {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(ink.slice(i, i + 2), 16));
  return r! * 0.3 + g! * 0.59 + b! * 0.11 > 150 ? '#111' : '#fff';
};
const px = (n: number) => `${Math.round(n * 100) / 100}px`;
const key = (who: string, kind: string) => `${who}:${kind}`;

export class Pics {
  private all = new Map<string, Pic>();
  private holes = new Map<string, HTMLDivElement>();
  private panes: Pane[] = [];
  private was = '';
  private hands = new Map<number, HTMLDivElement>();
  private front = true;
  constructor(private readonly root: HTMLElement, private readonly said: (shapes: Record<string, number>) => void) {}

  set(who: string, kind: Pane['kind'], track: MediaStreamTrack | null, mine: boolean, stands = false): void {
    const k = key(who, kind);
    const old = this.all.get(k);
    if (old) {
      old.still?.end();
      old.still?.el.remove();
      old.el.srcObject = null;
      old.el.remove();
      this.all.delete(k);
    }
    if (track) {
      const el = document.createElement('video');
      Object.assign(el, { muted: true, autoplay: true, playsInline: true, disablePictureInPicture: true });
      el.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;display:block';
      // (one sees oneself as in a mirror, with the camera one looks into. What is written on one's screen is not turned round)
      if (mine && kind === 'video' && track.getSettings().facingMode !== 'environment') el.style.transform = 'scaleX(-1)';
      el.srcObject = new MediaStream([track]);
      // (what stands under it is seen until there is a picture)
      const still = stands ? new Still(el) : null;
      el.onresize = el.onloadeddata = () => (still?.begin(), this.lay(), this.tell());
      void el.play().catch(() => {});
      this.all.set(k, { track, mine, el, still });
      still?.front(this.front);
    }
    this.lay();
    this.tell();
  }
  /** the others' pointers, each with a name on it, over the browser and nowhere else */
  point(all: Point[]): void {
    const hole = this.holes.get(key('', 'tab'));
    for (const [n, el] of this.hands) if (!hole || !all.some((p) => p.n === n)) (el.remove(), this.hands.delete(n));
    if (!hole) return;
    for (const p of all) {
      let el = this.hands.get(p.n);
      if (!el) {
        el = document.createElement('div');
        el.style.cssText = 'position:absolute;z-index:1;display:flex;align-items:flex-start;transition:left 90ms linear,top 90ms linear;font:600 12px Inter,system-ui,sans-serif;white-space:nowrap';
        const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
        svg.setAttribute('width', '16');
        svg.setAttribute('height', '20');
        const d = document.createElementNS(svg.namespaceURI, 'path') as SVGPathElement;
        d.setAttribute('d', ARROW);
        d.setAttribute('fill', p.ink);
        d.setAttribute('stroke', '#fff');
        d.setAttribute('stroke-width', '1.4');
        svg.append(d);
        const tag = document.createElement('span');
        tag.textContent = p.name.slice(0, 24);
        tag.style.cssText = `margin:13px 0 0 -3px;padding:2px 7px 3px;border-radius:9px;background:${p.ink};color:${on(p.ink)}`;
        el.append(svg, tag);
        this.hands.set(p.n, el);
      }
      if (el.parentNode !== hole) hole.append(el);
      el.style.left = `${p.x * 100}%`;
      el.style.top = `${p.y * 100}%`;
    }
  }
  want(panes: Pane[], front = true): void {
    this.panes = panes;
    if (front !== this.front) {
      this.front = front;
      for (const p of this.all.values()) p.still?.front(front);
    }
    this.lay();
  }
  private lay(): void {
    const here = new Set<string>();
    for (const p of this.panes) {
      const k = key(p.who, p.kind);
      const pic = this.all.get(k);
      if (!pic) continue;
      here.add(k);
      let hole = this.holes.get(k);
      if (!hole) {
        hole = document.createElement('div');
        hole.style.cssText = 'position:absolute;overflow:hidden;background:#000';
        this.root.append(hole);
        this.holes.set(k, hole);
      }
      const [x, y, w, h] = p.at;
      const [cx, cy, cw, ch] = p.cut;
      Object.assign(hole.style, { left: px(x), top: px(y), width: px(w), height: px(h), borderRadius: px(p.round), clipPath: `inset(${[cy - y, x + w - cx - cw, y + h - cy - ch, cx - x].map((n) => px(Math.max(0, n))).join(' ')})` });
      pic.el.style.objectFit = p.whole ? 'contain' : 'cover';
      if (pic.still) pic.still.el.style.objectFit = pic.el.style.objectFit;
      // (a picture that stands lies over the one that moves, which has to be somewhere to be taken from)
      if (pic.el.parentNode !== hole) hole.replaceChildren(pic.el, ...(pic.still ? [pic.still.el] : []), ...(p.kind === 'tab' ? this.hands.values() : []));
      hole.style.visibility = pic.el.videoWidth ? 'visible' : 'hidden';
      // (a picture that is taken out of a page, or put into another place of it, stops by itself)
      if (pic.el.paused) void pic.el.play().catch(() => {});
    }
    // something lies over it for a moment: it is not seen, but it goes on. It goes when the picture does
    for (const [k, hole] of this.holes) {
      if (!this.all.has(k)) (hole.remove(), this.holes.delete(k));
      else if (!here.has(k)) hole.style.visibility = 'hidden';
    }
  }
  /** how each is shaped, as soon as there is something of it to be seen */
  private tell(): void {
    const shapes: Record<string, number> = {};
    for (const [k, p] of this.all) if (p.el.videoWidth) shapes[k] = Math.round((p.el.videoWidth / p.el.videoHeight) * 1000) / 1000;
    const now = JSON.stringify(shapes);
    if (now !== this.was) this.said(shapes);
    this.was = now;
  }
}
