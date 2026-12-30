// A stand-in for Cloudflare's media server on this Mac, so that calls can be tried without its keys, and without anything leaving the house:
//   node live/stand-in/sfu.mjs [port 5188] [open]   (from engine/; builds and opens its helper, a web view nobody sees, and ends it with itself. On a Mac that is busy the system lets that
//                                                    one wait for seconds: with `open` there is none, and http://localhost:5188/ is opened in any browser instead)
// and in .dev.vars   REALTIME_APP_ID=stand-in   REALTIME_APP_TOKEN=stand-in   REALTIME_BASE=http://127.0.0.1:5188/v1
// It answers the five requests worker/routes/calls.ts makes the way Cloudflare does; the sound goes through sfu.html, which takes in what each
// person sends and passes it on. For two or three people. It proves that ours works, not that Cloudflare does.
import { spawn, execFileSync } from 'node:child_process';
import { readFileSync, existsSync, statSync, mkdirSync } from 'node:fs';
import { createServer } from 'node:http';
import { networkInterfaces } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const port = Number(process.argv[2] ?? 5188);
const page = readFileSync(join(here, 'sfu.html'));
const waiting = []; // what the page has not fetched yet
let asks = null; // the page's open question
const answers = new Map();
let n = 0;
const house = Object.values(networkInterfaces()).flat().find((i) => i.family === 'IPv4' && !i.internal)?.address;
const give = () => {
  if (asks && waiting.length) (asks.end(JSON.stringify(waiting.splice(0))), (asks = null));
};
const ask = (job) =>
  new Promise((done, fail) => {
    const id = ++n;
    const late = setTimeout(() => (answers.delete(id), fail(new Error('the page did not answer'))), 12_000);
    answers.set(id, (r) => (clearTimeout(late), r.error ? fail(new Error(r.error)) : done(r)));
    waiting.push({ id, ...job });
    give();
  });
const body = async (q) => {
  let s = '';
  for await (const d of q) s += d;
  return s ? JSON.parse(s) : {};
};
createServer(async (q, a) => {
  const u = new URL(q.url, 'http://x');
  const json = (status, x) => (a.writeHead(status, { 'Content-Type': 'application/json' }), a.end(JSON.stringify(x)));
  try {
    if (u.pathname === '/') return a.writeHead(200, { 'Content-Type': 'text/html' }).end(page);
    if (u.pathname === '/next') {
      asks = a;
      const mine = a;
      setTimeout(() => asks === mine && ((asks = null), mine.end('[]')), 20_000);
      return give();
    }
    if (u.pathname === '/done') {
      const r = await body(q);
      answers.get(r.id)?.(r);
      answers.delete(r.id);
      return a.writeHead(204).end();
    }
    if (u.pathname === '/tell') {
      let s = '';
      for await (const d of q) s += d;
      console.log(s);
      return a.writeHead(204).end();
    }
    if (u.pathname === '/stats') return json(200, await ask({ do: 'stats' }));
    const m = /^\/v1\/apps\/[^/]+\/sessions\/([^/]+)(?:\/(.+))?$/.exec(u.pathname);
    if (!m) return json(404, { errorCode: 'not_found' });
    const [, session, what] = m;
    const b = await body(q);
    const did = session === 'new' ? await ask({ do: 'new' }) : await ask({ do: what.replace('/', '_'), session, ...b });
    console.log(q.method, session.slice(0, 6), what ?? '', (b.tracks ?? []).map((t) => t.trackName ?? t.mid).join(' '));
    if (process.env.SDP) for (const [w, d] of [['theirs', b.sessionDescription], ['ours', did.sessionDescription]]) if (d) console.log('  ', w, d.type, d.sdp.split('\r\n').filter((l) => /^a=(candidate|setup|sendonly|recvonly|inactive|sendrecv|ice-(lite|options)|end-of)|^m=/.test(l)).join(' | ').slice(0, 900));
    // (a browser hides where it is behind a made-up name, which a WebKit that only listens does not look up. The real server says its address, so this one does too)
    if (house && did.sessionDescription) did.sessionDescription.sdp = did.sessionDescription.sdp.replace(/[0-9a-f-]{36}\.local/g, house);
    json(session === 'new' ? 201 : 200, did);
  } catch (e) {
    console.log('!', q.method, u.pathname, String(e));
    json(500, { errorCode: 'stand_in', errorDescription: String(e) });
  }
}).listen(port, '127.0.0.1', () => {
  const said = `stand-in on http://127.0.0.1:${port}/v1, here also as ${house ?? 'nothing'}`;
  if (process.argv[3] === 'open') return console.log(said);
  const tool = join(here, '../../build/stand-in');
  mkdirSync(dirname(tool), { recursive: true });
  const src = join(here, 'unseen.swift');
  if (!existsSync(tool) || statSync(tool).mtimeMs < statSync(src).mtimeMs) execFileSync('swiftc', ['-O', src, '-o', tool], { stdio: 'inherit' });
  const child = spawn(tool, [`http://localhost:${port}/`], { stdio: 'inherit' });
  const end = () => (child.kill(), process.exit());
  for (const s of ['SIGINT', 'SIGTERM']) process.on(s, end);
  child.on('exit', () => process.exit(1));
  console.log(said);
});
