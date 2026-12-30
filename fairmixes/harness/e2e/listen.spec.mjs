// The client half of listen tracking: what the player reports while someone listens. Events go to
// /_l on the same site; the web image writes the valid ones to its log, which is read here.
import { test, expect } from '@playwright/test';
import { spawnSync } from 'node:child_process';

const site = () => process.env.FAIRMIXES_URL;
const listen = page => page.locator('button.emphasized.listen');
const position = page => page.evaluate(() => document.querySelector('audio').currentTime);

const loggedEvents = session => {
  const logs = spawnSync('docker', ['logs', process.env.FAIRMIXES_WEB], { encoding: 'utf8' });
  return (logs.stdout + logs.stderr).split('\n').filter(line => line.startsWith('{'))
    .map(line => JSON.parse(line)).filter(event => event.session === session);
};

// The session ids a page sends, read off its requests (the page generates them).
function watchSessions(page) {
  const sent = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_l') sent.push({ session: url.searchParams.get('s'), event: url.searchParams.get('e'), method: request.method() });
  });
  return sent;
}

async function startPlaying(page, until = 6) {
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(until);
}

test('reports the start of playback once, with the track, the page and a session id', async ({ page }) => {
  const sent = watchSessions(page);
  await startPlaying(page);
  await expect.poll(() => sent.filter(s => s.event === 'play').length).toBe(1);
  const { session, method } = sent.find(s => s.event === 'play');
  expect(method).toBe('POST');
  expect(session).toMatch(/^[a-z0-9]{8,}$/);
  await expect.poll(() => loggedEvents(session).length).toBeGreaterThan(0);
  const [play] = loggedEvents(session);
  expect(play).toMatchObject({ event: 'play', page: '/long-mix/', track: '0', duration: '900' });
});

test('reports a stop with the position when the visitor pauses', async ({ page }) => {
  const sent = watchSessions(page);
  await startPlaying(page);
  await listen(page).click();
  const stoppedAt = await position(page);
  const { session } = sent[0];
  await expect.poll(() => loggedEvents(session).some(e => e.event === 'stop')).toBe(true);
  const stop = loggedEvents(session).find(e => e.event === 'stop');
  expect(Math.abs(Number(stop.position) - stoppedAt)).toBeLessThan(3);
});

test('sends a heartbeat every 30 seconds while playing', async ({ page }) => {
  test.setTimeout(120_000);
  const sent = watchSessions(page);
  await startPlaying(page);
  await expect.poll(() => sent.some(s => s.event === 'beat'), { timeout: 45_000, intervals: [2_000] }).toBe(true);
  const { session } = sent[0];
  await expect.poll(() => loggedEvents(session).some(e => e.event === 'beat' && Number(e.position) > 25)).toBe(true);
});

test('reports a stop when the visitor leaves the page while playing', async ({ page }) => {
  const sent = watchSessions(page);
  await startPlaying(page);
  const { session } = sent[0];
  await page.goto(`${site()}/homepage/`);
  await expect.poll(() => loggedEvents(session).some(e => e.event === 'stop')).toBe(true);
});

test('keeps one session id per page load, and stores nothing about the visitor', async ({ page }) => {
  const sent = watchSessions(page);
  await startPlaying(page);
  await listen(page).click();
  await expect.poll(() => sent.some(s => s.event === 'stop')).toBe(true);
  expect(new Set(sent.map(s => s.session)).size).toBe(1);

  expect(await page.evaluate(() => document.cookie)).toBe('');
  const keys = await page.evaluate(() => Object.keys(localStorage));
  expect(keys.every(key => key.startsWith('faircampResume:'))).toBe(true);

  await page.reload();
  await listen(page).click();
  await expect.poll(() => new Set(sent.map(s => s.session)).size).toBe(2);
});

test('says nothing when nothing is played', async ({ page }) => {
  const sent = watchSessions(page);
  await page.goto(`${site()}/long-mix/`);
  await page.waitForTimeout(3_000);
  expect(sent).toEqual([]);
});

test('a beacon that cannot be sent never disturbs playback', async ({ page }) => {
  await page.route('**/_l*', route => route.abort());
  await startPlaying(page, 8);
  expect(await page.evaluate(() => document.querySelector('audio').paused)).toBe(false);
  await expect(listen(page)).toHaveText(/Pause/);
});

const debugOn = page => page.addInitScript(() => localStorage.setItem('fairmixesDebug', '1'));

const failures = page => {
  const sent = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_l' && url.searchParams.get('e') === 'fail') sent.push({ reason: url.searchParams.get('r'), detail: url.searchParams.get('x') });
  });
  return sent;
};

test('a refused play() resets the button instead of spinning forever, and is reported', async ({ page }) => {
  await page.addInitScript(() => {
    HTMLMediaElement.prototype.play = () => Promise.reject(new DOMException('refused', 'NotAllowedError'));
  });
  const sent = failures(page);
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => sent.length).toBe(1);
  expect(sent[0].reason).toBe('play-rejected:NotAllowedError');
  expect(sent[0].detail).toMatch(/^rs\d\.ns\d\.sw[01]\.sk[01]\.ec\d$/);
  await expect(listen(page)).toHaveText(/Listen|Resume/);
});

test('a media error is reported with its code', async ({ page }) => {
  const sent = failures(page);
  await page.goto(`${site()}/long-mix/`);
  await page.evaluate(() => { document.querySelector('audio').src = '/does-not-exist.opus'; });
  await listen(page).click();
  await expect.poll(() => sent.some(s => s.reason.startsWith('error:')), { timeout: 20_000 }).toBe(true);
});

test('a play that never starts is reported after ten seconds', async ({ page }) => {
  await page.addInitScript(() => {
    HTMLMediaElement.prototype.play = () => new Promise(() => {});
  });
  const sent = failures(page);
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => sent.map(s => s.reason), { timeout: 20_000 }).toContain('no-start');
});

test('audio that says it is playing but does not move is reported as stalled', async ({ page }) => {
  const sent = failures(page);
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(0.3);
  await page.evaluate(() => { document.querySelector('audio').playbackRate = 0; });
  await expect.poll(() => sent.map(s => s.reason), { timeout: 30_000 }).toContain('stalled');
});

test('audio that plays normally is never reported as stalled', async ({ page }) => {
  const sent = failures(page);
  await startPlaying(page, 8);
  await page.waitForTimeout(7_000);
  expect(sent).toEqual([]);
});

// TEMPORARY debug build: a trace id per page load, a path probe at every play, and the media
// events of a failed play, so one failure can be followed through the whole chain.
test('every play sends a path probe with a W3C traceparent, and the beacons carry the same trace id', async ({ page }) => {
  await debugOn(page);
  const probes = [];
  const beacons = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_t') probes.push(request.headers()['traceparent']);
    if (url.pathname === '/_l') beacons.push(url.searchParams.get('tid'));
  });
  await startPlaying(page, 4);
  await expect.poll(() => probes.length).toBeGreaterThan(0);
  expect(probes[0]).toMatch(/^00-[0-9a-f]{32}-[0-9a-f]{16}-01$/);
  const traceId = probes[0].split('-')[1];
  await expect.poll(() => beacons.length).toBeGreaterThan(0);
  expect(beacons.every(tid => tid === traceId)).toBe(true);
});

test('a failed play carries the media events that led to it, with timings', async ({ page }) => {
  await debugOn(page);
  await page.addInitScript(() => {
    HTMLMediaElement.prototype.play = () => Promise.reject(new DOMException('refused', 'NotAllowedError'));
  });
  const timelines = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_l' && url.searchParams.get('e') === 'fail') timelines.push(url.searchParams.get('tl'));
  });
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => timelines.length).toBe(1);
  expect(timelines[0]).toMatch(/\d+:tap\.\d-\d/);
  expect(timelines[0]).toMatch(/\d+:loadstart\./);
});

test('a play given up within seconds is reported as gave-up, with its timeline', async ({ page }) => {
  await debugOn(page);
  const sent = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_l' && url.searchParams.get('e') === 'fail') sent.push({ reason: url.searchParams.get('r'), tl: url.searchParams.get('tl') });
  });
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(0);
  await listen(page).click();
  await expect.poll(() => sent.map(s => s.reason), { timeout: 10_000 }).toContain('gave-up');
  expect(sent.find(s => s.reason === 'gave-up').tl).toMatch(/:playing\./);
});

test('a play that is let run is not reported as given up', async ({ page }) => {
  const sent = failures(page);
  await startPlaying(page, 8);
  await listen(page).click();
  await page.waitForTimeout(1_000);
  expect(sent.map(s => s.reason)).not.toContain('gave-up');
});

// Some Safari builds report the end of an Opus stream about 3 ms after "playing" (no error, the
// server is fine). The player must notice, switch to the next source (the mp3) and carry on, once.
const instantEnd = pattern => page => page.addInitScript(source => {
  const re = new RegExp(source);
  window.__loads = 0;
  const load = HTMLMediaElement.prototype.load;
  HTMLMediaElement.prototype.load = function () { window.__loads++; return load.call(this); };
  document.addEventListener('playing', event => {
    const audio = event.target;
    if (!re.test(audio.currentSrc)) return;
    setTimeout(() => { audio.pause(); audio.dispatchEvent(new Event('ended')); }, 3);
  }, true);
}, pattern.source);

const opusEndsAtOnce = instantEnd(/\.opus$/);
const everythingEndsAtOnce = instantEnd(/\.(opus|mp3)$/);
const currentSrc = page => page.evaluate(() => document.querySelector('audio').currentSrc);

test('audio that ends the moment it starts falls back to the next source and plays on', async ({ page }) => {
  const sent = failures(page);
  await opusEndsAtOnce(page);
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(3);
  expect(await currentSrc(page)).toMatch(/\.mp3$/);
  await expect(listen(page)).toHaveText(/Pause/);
  expect(sent.map(s => s.reason)).toContain('fallback:mp3');
});

test('the fallback carries on from where the visitor was, not from the start', async ({ page }) => {
  await opusEndsAtOnce(page);
  await page.goto(`${site()}/long-mix/#t=120`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(121);
  expect(await position(page)).toBeLessThan(140);
  expect(await currentSrc(page)).toMatch(/\.mp3$/);
});

test('audio that plays normally is never switched to another source', async ({ page }) => {
  const sent = failures(page);
  await startPlaying(page, 6);
  await page.waitForTimeout(3_000);
  expect(await currentSrc(page)).toMatch(/\.opus$/);
  expect(sent.map(s => s.reason).filter(r => r.startsWith('fallback'))).toEqual([]);
});

test('when every source ends at once it gives up cleanly instead of looping', async ({ page }) => {
  await everythingEndsAtOnce(page);
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await page.waitForTimeout(5_000);
  await expect(listen(page)).toHaveText(/Listen|Resume/);
  expect(await page.evaluate(() => window.__loads)).toBeLessThanOrEqual(4);
});

test('the extra debug detail is off unless the flag is set', async ({ page }) => {
  await page.addInitScript(() => {
    HTMLMediaElement.prototype.play = () => Promise.reject(new DOMException('refused', 'NotAllowedError'));
  });
  const urls = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_l' || url.pathname === '/_t') urls.push(url);
  });
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => urls.some(u => u.searchParams.get('e') === 'fail')).toBe(true);
  expect(urls.some(u => u.pathname === '/_t')).toBe(false);
  expect(urls.every(u => !u.searchParams.has('tid') && !u.searchParams.has('tl'))).toBe(true);
});

test('?debug=1 turns the debug detail on and keeps it on, ?debug=0 turns it off again', async ({ page }) => {
  const probes = [];
  page.on('request', request => { if (new URL(request.url()).pathname === '/_t') probes.push(request.url()); });

  await page.goto(`${site()}/long-mix/?debug=1`);
  expect(await page.evaluate(() => localStorage.getItem('fairmixesDebug'))).toBe('1');
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => probes.length).toBeGreaterThan(0);

  probes.length = 0;
  await page.goto(`${site()}/long-mix/?debug=0`);
  expect(await page.evaluate(() => localStorage.getItem('fairmixesDebug'))).toBeNull();
  await listen(page).click();
  await page.waitForTimeout(2_000);
  expect(probes).toEqual([]);
});

test('the heartbeat reports how many times, and for how long, the audio waited for data', async ({ page }) => {
  test.setTimeout(120_000);
  const beats = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_l' && url.searchParams.get('e') === 'beat') beats.push({ w: url.searchParams.get('w'), wm: Number(url.searchParams.get('wm')) });
  });
  await startPlaying(page, 3);
  await page.evaluate(async () => {
    const audio = document.querySelector('audio');
    audio.dispatchEvent(new Event('waiting'));
    await new Promise(resolve => setTimeout(resolve, 400));
    audio.dispatchEvent(new Event('playing'));
  });
  await expect.poll(() => beats.length, { timeout: 45_000, intervals: [2_000] }).toBeGreaterThan(0);
  expect(beats[0].w).toBe('1');
  expect(beats[0].wm).toBeGreaterThanOrEqual(300);
  await expect.poll(() => beats.length, { timeout: 45_000, intervals: [2_000] }).toBeGreaterThan(1);
  expect(beats[1].w).toBe('0');
  expect(beats[1].wm).toBe(0);
});

test('seeking backwards just after starting is not reported as stalled', async ({ page }) => {
  const sent = failures(page);
  await page.goto(`${site()}/long-mix/#t=600`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(600.3);
  await page.evaluate(() => { document.querySelector('audio').currentTime = 100; });
  await page.waitForTimeout(18_000);
  expect(sent).toEqual([]);
});

test('a start that is only slow to get going is not reported as stalled', async ({ page }) => {
  const sent = failures(page);
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(0.3);
  await page.evaluate(() => { document.querySelector('audio').playbackRate = 0; });
  await page.waitForTimeout(8_000);
  await page.evaluate(() => { document.querySelector('audio').playbackRate = 1; });
  await page.waitForTimeout(10_000);
  expect(sent).toEqual([]);
});
