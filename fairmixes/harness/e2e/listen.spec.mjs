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
  await expect.poll(() => sent.map(s => s.reason), { timeout: 20_000 }).toContain('stalled');
});

test('audio that plays normally is never reported as stalled', async ({ page }) => {
  const sent = failures(page);
  await startPlaying(page, 8);
  await page.waitForTimeout(7_000);
  expect(sent).toEqual([]);
});
