// A stand-in for Warren's own browser and the media server beside it (deploy/browse-th, deploy/rtc-th), so that looking at the web together can be tried on this Mac: no Chrome, no LiveKit, nothing leaves the house.
//   node live/stand-in/browse.mjs [port 5187]        (from engine/), and then open http://localhost:5187/ in any browser and leave it open: it draws the pages and sends the picture
// and in .dev.vars, only while this is tried (calls ask there first as well, and go on over the other one after a second):
//   RTC_TH_URL=ws://127.0.0.1:5187   LIVEKIT_API_KEY=stand-in   LIVEKIT_API_SECRET=stand-in-stand-in-stand-in-stand-in
// Whose click counts, what is refused and when it is over is the real thing, deploy/browse-th/src/robot.ts; only the tab it drives is ours (browse.html). It proves that ours works, not that LiveKit or a website does.
import { createHmac } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';
import { WebSocketServer } from 'ws';
import { DataPacket, JoinResponse, ParticipantInfo, SignalRequest, SignalResponse, TrackInfo } from '@livekit/protocol';

const here = dirname(fileURLToPath(import.meta.url)), top = join(here, '../../..');
const port = Number(process.argv[2] ?? 5187), api = process.env.API ?? 'http://localhost:5180', secret = process.env.LIVEKIT_API_SECRET ?? 'stand-in-stand-in-stand-in-stand-in', most = Number(process.env.MOST ?? 5);
const out = await build({ entryPoints: [join(top, 'deploy/browse-th/src/robot.ts')], bundle: true, write: false, format: 'esm', platform: 'node', alias: { $shared: join(top, 'shared') } });
const { Robot } = await import(`data:text/javascript;base64,${Buffer.from(out.outputFiles[0].text).toString('base64')}`);
const START = 'https://start.invalid/', page = () => readFileSync(join(here, 'browse.html'));
const claims = (t) => { const [h, b, s] = String(t).split('.'); return createHmac('sha256', secret).update(`${h}.${b}`).digest('base64url') === s ? JSON.parse(Buffer.from(b, 'base64url')) : null; };

// ---- the page that draws
let draws = null, asked = 0; const answers = new Map();
const ask = (does, x = {}, bytes) => new Promise((ok, no) => {
  if (!draws) return no(new Error('nobody has http://localhost:' + port + '/ open')); const id = ++asked; const late = setTimeout(() => (answers.delete(id), no(new Error('no answer: ' + does))), 8000); answers.set(id, (r) => (clearTimeout(late), r.error ? no(new Error(r.error)) : ok(r.value)));
  draws.send(JSON.stringify({ id, does, ...x, ...(bytes ? { bytes: Buffer.from(bytes).toString('base64') } : {}) }));
});

// ---- the browsers that are open
const rooms = new Map(); // room → { sid, channelId, owner, robot, in: identity → line }
const report = async (ended = []) => {
  const body = JSON.stringify({ max: most, sessions: [...rooms.values()].map((r) => ({ sid: r.sid, channelId: r.channelId, owner: r.owner, viewers: r.robot.viewers(), startedAt: r.startedAt })), ended }), ts = Date.now();
  await fetch(`${api}/api/rtc/browse`, { method: 'POST', headers: { 'Content-Type': 'application/json', 'X-Warren': '1', 'X-Warren-Beat': `${ts}.${createHmac('sha256', secret).update(`${ts}.${body}`).digest('hex')}` }, body }).then(async (r) => { if (!r.ok) return console.log('report', r.status); for (const sid of (await r.json()).drop) { const r = [...rooms.values()].find((x) => x.sid === sid); if (r) over(r, 'ended'); } }, (e) => console.log('report', String(e)));
};
setInterval(() => rooms.size && report(), 15_000);
const over = (r, why) => { if (r.gone) return; r.gone = true; console.log('over', why); r.robot.bye(why); setTimeout(() => { r.robot.stop(); rooms.delete(r.name); void ask('shut', { room: r.name }).catch(() => {}); for (const l of r.in.values()) l.ws.close(); void report([{ sid: r.sid, channelId: r.channelId, why }]); }, 300); };
async function open(t) {
  const name = `cloud.${t.channelId}.${t.sid}`; const r = { name, ...t, startedAt: Date.now(), in: new Map(), gone: false };
  r.robot = new Robot({ owner: t.owner, startedAt: r.startedAt, startUrl: START, startHtml: '', search: 'https://search.example/?q=%s', allowed: (u) => !/casino|blocked/.test(u), scripts: { main: '', guard: '', probe: 'probe', selection: 'selection' }, view: { w: 1280, h: 720 }, ua: null, limits: { maxMs: Number(process.env.LONG ?? 180) * 60_000, idleMs: 20 * 60_000, emptyMs: 45_000, firstMs: 40_000 } }, {
    cdp: async (method, params = {}) => { const v = await ask('cdp', { room: name, method, params }); if (process.env.SAY === '2') console.log(method, JSON.stringify(params).slice(0, 120), JSON.stringify(v).slice(0, 160)); return v; }, film: () => {}, over: (why) => over(r, why), now: () => Date.now(),
    tell: (text, topic, to) => { for (const [id, l] of r.in) if (!to || to.includes(id)) void ask('data', { room: name, who: id, may: topic === 'ptr' }, new DataPacket({ participantIdentity: 'browser', value: { case: 'user', value: { payload: Buffer.from(text), topic, participantIdentity: 'browser', participantSid: 'PA_browser' } } }).toBinary()).catch(() => {}); },
  });
  rooms.set(name, r); await ask('open', { room: name }); await r.robot.attach(); r.up = true; console.log('open', t.sid.slice(-4)); for (const id of r.in.keys()) await meet(r, id); void report();
}
/** Somebody is in the room and so is the browser: they are told of each other. */
async function meet(r, id) { const l = r.in.get(id); if (!l || l.met) return; l.met = true; l.say({ case: 'update', value: { participants: [browser()] } }); await ask('come', { room: r.name, who: id }).then((sdp) => l.say({ case: 'offer', value: { type: 'offer', sdp } })).catch((e) => console.log('come', String(e))); r.robot.join(id); void report(); }
const browser = () => new ParticipantInfo({ sid: 'PA_browser', identity: 'browser', name: 'browser', state: 2, isPublisher: true, version: 1, joinedAt: BigInt(Math.floor(Date.now() / 1000)), permission: { canPublish: true, canSubscribe: true, canPublishData: true }, tracks: [new TrackInfo({ sid: 'TR_video', type: 1, name: 'tab', source: 3, width: 1280, height: 720, mimeType: 'video/VP8' }), new TrackInfo({ sid: 'TR_audio', type: 0, name: 'sound', source: 4, mimeType: 'audio/opus' })] });

const CORS = { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': '*' };
const web = createServer(async (q, a) => {
  const u = new URL(q.url, 'http://x'), json = (s, x) => a.writeHead(s, { 'Content-Type': 'application/json', ...CORS }).end(JSON.stringify(x)); if (q.method === 'OPTIONS') return a.writeHead(204, CORS).end();
  if (u.pathname === '/') return a.writeHead(200, { 'Content-Type': 'text/html' }).end(page());
  if (u.pathname === '/browse/open' && q.method === 'POST') {
    let s = ''; for await (const d of q) s += d; const t = claims(s)?.browse; if (!t) return json(401, { ok: false, error: 'bad_ticket' }); if (rooms.size >= most) return json(409, { ok: false, error: 'full' }); if ([...rooms.values()].some((r) => r.owner === t.owner)) return json(409, { ok: false, error: 'one' });
    void open(t).catch((e) => console.log('open', String(e))); return json(200, { ok: true });
  }
  a.writeHead(404, CORS).end(); // (also what a server says that does not know the newer way in: the client takes the older one then)
});
const ws = new WebSocketServer({ noServer: true });
web.on('upgrade', (q, socket, head) => {
  const u = new URL(q.url, 'http://x');
  if (u.pathname === '/page') return ws.handleUpgrade(q, socket, head, (s) => { draws = s; console.log('the page is there'); s.on('message', (m) => { const x = JSON.parse(m); if (x.id) { answers.get(x.id)?.(x); answers.delete(x.id); } else heard(x); }); s.on('close', () => draws === s && (draws = null)); });
  const c = u.pathname === '/rtc' ? claims(u.searchParams.get('access_token')) : null, name = c?.video?.room ?? ''; if (!name.startsWith('cloud.')) return socket.end('HTTP/1.1 404 Not Found\r\nAccess-Control-Allow-Origin: *\r\n\r\n');
  ws.handleUpgrade(q, socket, head, (s) => {
    s.binaryType = 'nodebuffer'; const id = c.sub; const say = (message) => s.readyState === 1 && s.send(new SignalResponse({ message }).toBinary()); const r = rooms.get(name) ?? null; const l = { ws: s, say, met: false, hands: c.video.canPublishData };
    say({ case: 'join', value: new JoinResponse({ room: { sid: 'RM_' + name.slice(-6), name }, participant: { sid: 'PA_' + id.slice(-8), identity: id, state: 2, permission: { canSubscribe: true, canPublish: false, canPublishData: l.hands } }, otherParticipants: r?.up ? [browser()] : [], serverVersion: '1.9.0', serverInfo: { version: '1.9.0', protocol: 15 }, iceServers: [], subscriberPrimary: true, pingTimeout: 30, pingInterval: 10 }) });
    // (a room is there as soon as somebody is in it: the browser may come a moment later)
    const wait = async () => { for (let i = 0; i < 300 && s.readyState === 1; i++) { const r = rooms.get(name); if (r && !r.gone) { r.in.get(id)?.ws.close(); r.in.set(id, l); l.room = r; if (r.up) await meet(r, id); return; } await new Promise((k) => setTimeout(k, 100)); } }; void wait();
    s.on('message', async (b) => {
      const { message: m } = SignalRequest.fromBinary(b); const at = { room: name, who: id };
      if (m.case === 'ping') say({ case: 'pong', value: BigInt(Date.now()) }); if (m.case === 'pingReq') { say({ case: 'pongResp', value: { lastPingTimestamp: m.value.timestamp, timestamp: BigInt(Date.now()) } }); say({ case: 'pong', value: BigInt(Date.now()) }); }
      if (m.case === 'offer') await ask('offer', { ...at, sdp: m.value.sdp }).then((sdp) => say({ case: 'answer', value: { type: 'answer', sdp } }), (e) => console.log(String(e))); if (m.case === 'answer') await ask('answer', { ...at, sdp: m.value.sdp }).catch((e) => console.log(String(e)));
      if (m.case === 'trickle') await ask('ice', { ...at, sends: m.value.target === 1, ice: JSON.parse(m.value.candidateInit) }).catch(() => {}); if (m.case === 'leave') s.close();
    });
    s.on('close', () => { const r = l.room; if (r?.in.get(id) !== l) return; r.in.delete(id); if (!r.gone) { r.robot.leave(id); void ask('go', { room: name, who: id }).catch(() => {}); void report(); } });
  });
});
/** What the page has to say by itself: what somebody did, and what happens in the tab. */
function heard(x) {
  const r = rooms.get(x.room); if (!r) return; if (x.t === 'event') return r.robot.onEvent(x.method, x.params); const l = r.in.get(x.who); if (!l) return; if (x.t === 'ice') return l.say({ case: 'trickle', value: { candidateInit: JSON.stringify(x.ice), target: x.sends ? 0 : 1 } });
  if (x.t === 'data' && l.hands) { const { value: v } = DataPacket.fromBinary(Buffer.from(x.bytes, 'base64')); if (v.case === 'user') { const text = Buffer.from(v.value.payload).toString(); if (process.env.SAY && v.value.topic === 'ctl') console.log(x.who.slice(-4), text.slice(0, 160)); r.robot.onData(x.who, v.value.topic, text); } }
}
web.listen(port, () => console.log(`stand-in on ws://127.0.0.1:${port}; now open http://localhost:${port}/`));
