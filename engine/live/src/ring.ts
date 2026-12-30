// It rings: the same notes the website rings with, made here (web/src/lib/realtime/audio.ts). Once when it begins, then again and again until somebody answers or gives up.
import { startRingtone } from '../../../web/src/lib/realtime/audio';
export function ringer(mute: boolean): (how: '' | 'in' | 'out') => void {
  let was = '';
  let stop: (() => void) | null = null;
  return (how) => {
    if (how === was) return;
    was = how;
    stop?.();
    stop = how && !mute ? startRingtone(how === 'in' ? 'incoming' : 'outgoing') : null;
  };
}
