// Puts the page together: `node live/build.mjs <folder>`. Everything it is made of is in the repository or in node_modules already; the website's own
// call engines (web/src/lib/realtime) go in as they are, with ours in place of the one thing they ask of the website, `$lib/api`.
import { build } from 'esbuild';
import { copyFileSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const top = resolve(here, '../..');
const out = resolve(process.argv[2] ?? join(here, '../build/live'));
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
await build({
  entryPoints: { app: join(here, 'src/app.ts'), live: join(here, 'src/live.ts') },
  outdir: out,
  bundle: true,
  // (each media server's own part is only read when a call goes through it)
  splitting: true,
  format: 'esm',
  target: ['safari17', 'chrome120'],
  minify: true,
  legalComments: 'none',
  absWorkingDir: top,
  alias: { '$lib/api': join(here, 'src/api.ts'), $shared: join(top, 'shared') },
  logLevel: 'warning',
});
copyFileSync(join(here, 'index.html'), join(out, 'index.html'));

// what plays YouTube and the others is one file with everything in it: it is not read from anywhere, only given an address (Live.swift says why)
const show = await build({
  entryPoints: [join(here, 'src/show-app.ts')],
  bundle: true,
  write: false,
  format: 'iife',
  target: ['safari17', 'chrome120'],
  minify: true,
  legalComments: 'none',
  absWorkingDir: top,
  alias: { $shared: join(top, 'shared') },
  logLevel: 'warning',
});
const code = show.outputFiles[0].text.replaceAll('</script', '<\\/script');
writeFileSync(
  join(out, 'show.html'),
  `<!doctype html><html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><meta name="referrer" content="strict-origin-when-cross-origin"><style>html,body{margin:0;height:100%;overflow:hidden;background:transparent}</style><div id="show"></div><script>${code}</script></html>`,
);
