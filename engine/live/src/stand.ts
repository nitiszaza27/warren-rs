// For tests: a voice that is a tone and a face that is a clock, so that nobody's microphone or camera is needed, or asked for.
import { sound } from './level';
import type { Shows } from './wire';
let shown = 0;
export const stand = (hz: number) => ({
  mic(): MediaStreamTrack {
    const ac = sound();
    const [o, g, to] = [ac.createOscillator(), ac.createGain(), ac.createMediaStreamDestination()];
    o.frequency.value = hz;
    // (on and off, as somebody who talks and listens)
    g.gain.value = 0;
    for (let i = 0; i < 600; i++) g.gain.setValueAtTime(i % 2 ? 0 : 0.2, ac.currentTime + i * 2);
    o.connect(g).connect(to);
    o.start();
    return to.stream.getAudioTracks()[0]!;
  },
  /** …and a screen with a page on it: first all of it, then a window, then a tab, as somebody who changes their mind */
  screen(): MediaStreamTrack & { shows?: { as: Shows['as']; name: string } } {
    const shows = ([{ as: 'screen', name: '' }, { as: 'window', name: 'ใบงานวิชาสังคม' }, { as: 'tab', name: '' }] as const)[shown++ % 3]!;
    const c = document.createElement('canvas');
    [c.width, c.height] = [1440, 900];
    const g = c.getContext('2d')!;
    let n = 0;
    const draw = () => {
      g.fillStyle = { screen: '#f4f1ea', window: '#e4ecf6', tab: '#f3e6e4' }[shows.as];
      g.fillRect(0, 0, 1440, 900);
      g.fillStyle = '#26221c';
      g.font = '600 44px serif';
      g.fillText('ใบงานวิชาสังคม บทที่ 4', 120, 150);
      g.font = '30px serif';
      for (let i = 0; i < 14; i++) g.fillRect(120, 220 + i * 44, 900 + ((i * 137) % 260), 3);
      g.fillText(String(n++), 1280, 840);
    };
    draw();
    const t = setInterval(draw, 200);
    const track = c.captureStream(5).getVideoTracks()[0]!;
    const stop = track.stop.bind(track);
    track.stop = () => (clearInterval(t), stop());
    return Object.assign(track, { shows });
  },
  cam(): MediaStreamTrack {
    const c = document.createElement('canvas');
    [c.width, c.height] = [640, 480];
    const g = c.getContext('2d')!;
    let n = 0;
    const draw = () => {
      g.fillStyle = `hsl(${hz % 360} 45% ${38 + (n % 20)}%)`;
      g.fillRect(0, 0, 640, 480);
      g.fillStyle = '#fff';
      g.font = '700 120px sans-serif';
      g.fillText(String(n++), 60, 270);
    };
    draw();
    const t = setInterval(draw, 66);
    const track = c.captureStream(15).getVideoTracks()[0]!;
    const stop = track.stop.bind(track);
    track.stop = () => (clearInterval(t), stop());
    return track;
  },
});
