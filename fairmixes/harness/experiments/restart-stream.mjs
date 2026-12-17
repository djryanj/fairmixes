// Experiment, not part of CI: what an iPhone's playback does when the web pod restarts.
// A scratch container of the real web image (production restrictions) serves a generated 20-minute
// mix; a throttling proxy stands in for a phone's link and for the hops that sit in front of the
// pod in the cluster (it answers 502 while the pod is down, like an ingress would). The browser is
// Playwright's WebKit, shaped like the iPhones in the production access log. Nothing here talks to
// the cluster.
import http from 'node:http';
import { spawn } from 'node:child_process';
import { webkit, devices } from '@playwright/test';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import { buildSite, createOutVolume, removeVolume, startWeb, waitForWeb } from '../lib/site.mjs';
import { docker } from '../lib/docker.mjs';

const UPSTREAM = 18080;
const PROXY = 18081;
const SAFARI_UA = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/27.2 Mobile/15E148 Safari/604.1';

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const t0 = Date.now();
const now = () => Math.round((Date.now() - t0) / 100) / 10;

let rate = Infinity;
const proxyLog = [];

const proxy = http.createServer((clientReq, clientRes) => {
  const range = clientReq.headers.range ?? '-';
  const isAudio = /\.(opus|mp3)$/.test(clientReq.url);
  const upstream = http.request({
    host: '127.0.0.1', port: UPSTREAM, path: clientReq.url, method: clientReq.method,
    headers: { ...clientReq.headers, connection: 'close' }
  }, response => {
    clientRes.writeHead(response.statusCode, response.headers);
    let sent = 0;
    response.on('data', async chunk => {
      response.pause();
      for (let i = 0; i < chunk.length && !clientRes.destroyed; i += 8192) {
        const piece = chunk.subarray(i, i + 8192);
        clientRes.write(piece);
        sent += piece.length;
        if (isAudio && rate !== Infinity) await sleep(piece.length / rate * 1000);
      }
      response.resume();
    });
    response.on('end', () => { clientRes.end(); if (isAudio) proxyLog.push({ t: now(), range, outcome: `complete ${sent}B` }); });
    response.on('aborted', () => { clientRes.destroy(); if (isAudio) proxyLog.push({ t: now(), range, outcome: `cut by the pod after ${sent}B` }); });
    response.on('error', () => clientRes.destroy());
  });
  upstream.on('error', () => {
    if (!clientRes.headersSent) {
      clientRes.writeHead(502); clientRes.end('Bad Gateway');
      if (isAudio) proxyLog.push({ t: now(), range, outcome: '502 (pod down)' });
    } else clientRes.destroy();
  });
  clientReq.on('close', () => upstream.destroy());
  upstream.end();
});

function run(cmd, args) {
  return new Promise(resolve => {
    const child = spawn(cmd, args, { stdio: 'ignore' });
    child.on('exit', resolve);
  });
}

async function scenario({ name, bytesPerSecond, playSeconds, grace, down, observe }, volume) {
  proxyLog.length = 0;
  rate = bytesPerSecond;
  docker(['rm', '-f', 'restart-experiment']);
  const web = startWeb(volume, { port: UPSTREAM });
  docker(['rename', web.name, 'restart-experiment']);
  await waitForWeb(web.url);

  const browser = await webkit.launch();
  const context = await browser.newContext({ ...devices['iPhone 13 Pro'], userAgent: SAFARI_UA });
  const page = await context.newPage();
  await page.goto(`http://127.0.0.1:${PROXY}/long-mix/`);
  await page.evaluate(() => {
    const audio = document.querySelector('audio');
    window.__events = [];
    for (const type of ['playing', 'waiting', 'stalled', 'error', 'ended', 'pause', 'suspend', 'emptied', 'loadstart', 'seeking'])
      audio.addEventListener(type, () => window.__events.push({ at: performance.now(), type, error: audio.error && audio.error.code }));
  });
  await page.locator('button.emphasized.listen').click();

  const sample = () => page.evaluate(() => {
    const a = document.querySelector('audio');
    return {
      ct: Math.round(a.currentTime * 10) / 10, paused: a.paused, rs: a.readyState, ns: a.networkState,
      buffered: a.buffered.length ? Math.round(a.buffered.end(a.buffered.length - 1)) : 0,
      error: a.error && a.error.code, src: a.currentSrc.split('.').pop(), duration: Math.round(a.duration || 0)
    };
  });

  const timeline = [];
  const record = async phase => { const s = await sample(); timeline.push({ t: now(), phase, ...s }); return s; };

  let s;
  for (let i = 0; i < 120; i++) { s = await record('start'); if (s.ct >= playSeconds) break; await sleep(500); }
  if (s.ct < playSeconds) { console.log(`${name}: playback never reached ${playSeconds}s`, s, JSON.stringify(proxyLog)); await browser.close(); return { name, failed: 'no playback', timeline }; }
  const playingBefore = s;

  const tStop = now();
  const stopped = run('docker', ['stop', '-t', String(grace), 'restart-experiment']).then(() => { timeline.push({ t: now(), phase: 'POD GONE' }); });
  while (true) { await record('during stop'); if (timeline.some(x => x.phase === 'POD GONE')) break; await sleep(500); }
  await stopped;
  const tGone = now();
  const downUntil = Date.now() + down * 1000;
  while (Date.now() < downUntil) { await record('pod down'); await sleep(500); }
  await run('docker', ['start', 'restart-experiment']);
  await waitForWeb(web.url);
  const tUp = now();
  timeline.push({ t: tUp, phase: 'POD UP' });
  const observeUntil = Date.now() + observe * 1000;
  while (Date.now() < observeUntil) { await record('after'); await sleep(500); }

  const events = await page.evaluate(() => window.__events.map(e => ({ at: Math.round(e.at / 100) / 10, type: e.type, error: e.error })));
  const last = await sample();
  await browser.close();
  docker(['rm', '-f', 'restart-experiment']);

  const advancing = (from, to) => {
    const slice = timeline.filter(x => x.ct !== undefined && x.t >= from && x.t <= to);
    return slice.length > 1 ? Math.round((slice.at(-1).ct - slice[0].ct) * 10) / 10 : 0;
  };
  return {
    name, tStop, tGone, tUp, graceUsed: Math.round((tGone - tStop) * 10) / 10,
    playedBefore: playingBefore.ct, bufferedAtStop: playingBefore.buffered, duration: playingBefore.duration, format: playingBefore.src,
    playheadAdvancedWhileStopping: advancing(tStop, tGone),
    playheadAdvancedWhileDown: advancing(tGone, tUp),
    playheadAdvancedAfterUp: advancing(tUp, tUp + observe),
    finalState: last, requests: [...proxyLog], events, timeline
  };
}

const catalog = makeCatalog();
const volume = createOutVolume();
tone(catalog, 'Long Mix.mp3', { seconds: 1200, title: 'Long' });
const built = buildSite({ catalog, volume });
if (built.code !== 0) throw new Error(built.stdout + built.stderr);
await new Promise(resolve => proxy.listen(PROXY, '127.0.0.1', resolve));

const scenarios = [
  { name: 'A: slow link, stream in flight, pod stops gracefully (30 s grace), back 10 s later', bytesPerSecond: 48_000, playSeconds: 20, grace: 30, down: 10, observe: 90 },
  { name: 'B: same, pod down 40 s', bytesPerSecond: 48_000, playSeconds: 20, grace: 30, down: 40, observe: 90 },
  { name: 'C: killed at once (grace 0), back 10 s later', bytesPerSecond: 48_000, playSeconds: 20, grace: 0, down: 10, observe: 90 },
  // The file is about 4 KB/s, so this link leaves the player almost no buffer to live on.
  { name: 'E: link barely faster than the audio (little buffer), graceful stop, back 10 s later', bytesPerSecond: 4500, playSeconds: 20, grace: 30, down: 10, observe: 90 },
  { name: 'F: same, pod down 40 s', bytesPerSecond: 4500, playSeconds: 20, grace: 30, down: 40, observe: 90 },
  { name: 'G: same, killed at once (grace 0), back 10 s later', bytesPerSecond: 4500, playSeconds: 20, grace: 0, down: 10, observe: 90 },
  // The earlier cases end before the buffered audio runs out. These run past it.
  { name: 'H: killed at once, back after 10 s; observed past the end of the buffered audio', bytesPerSecond: 4500, playSeconds: 5, grace: 0, down: 10, observe: 260 },
  { name: 'I: killed at once, down 220 s (longer than the buffered audio lasts), then back', bytesPerSecond: 4500, playSeconds: 5, grace: 0, down: 220, observe: 120 },
  { name: 'D: fast link, whole file buffered before the restart', bytesPerSecond: Infinity, playSeconds: 20, grace: 30, down: 10, observe: 60 }
];

const results = [];
try {
  for (const config of scenarios.filter(s => !process.env.ONLY || s.name.startsWith(process.env.ONLY))) {
    console.log(`\n=== ${config.name}`);
    const result = await scenario(config, volume);
    results.push(result);
    const { timeline, events, ...summary } = result;
    console.log(JSON.stringify(summary, null, 1));
    console.log('timeline (every ~5 s):');
    for (const row of timeline.filter((row, i) => i % 10 === 0 || row.phase.startsWith('POD'))) console.log(' ', JSON.stringify(row));
    console.log('media events (s since page load):', JSON.stringify(events));
  }
} finally {
  proxy.close();
  docker(['rm', '-f', 'restart-experiment']);
  removeDir(catalog);
  removeVolume(volume);
}
