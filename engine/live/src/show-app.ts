// In an app: apple/shell/Live.swift opens this page (show.html, whole, at the website's own address), says `warren.show(…)` and hears what is said here.
import { Shows } from './show';
import type { Show, ShowSaid } from './wire';
const say = (m: ShowSaid) => window.webkit?.messageHandlers.live.postMessage(JSON.stringify(m));
const shows = new Shows(document.getElementById('show')!, say, document.documentElement.dataset.mute === '1', document.documentElement.dataset.home);
Object.assign(window, { warren: { show: (w: Show) => shows.want(w), how: () => shows.how(), touched: () => shows.touched() } });
say({ t: 'show', up: true });
