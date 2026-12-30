// What the player does when something other than the visitor stops it (a phone call, the system),
// and the lock-screen and notification controls (Media Session). The first is simulated: a page
// cannot cause a real interruption, so the pause comes from the page itself, without the player's
// own pause path, which is what an interruption looks like to the player.
import { test, expect } from '@playwright/test';

const site = () => process.env.FAIRMIXES_URL;
const listen = page => page.locator('button.emphasized.listen');
const position = page => page.evaluate(() => document.querySelector('audio').currentTime);
const paused = page => page.evaluate(() => document.querySelector('audio').paused);

function infos(page) {
  const sent = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_l' && url.searchParams.get('e') === 'info') sent.push(url.searchParams.get('r'));
  });
  return sent;
}

async function startPlaying(page, until = 4) {
  await page.goto(`${site()}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(until);
}

const comeBack = page => page.evaluate(() => document.dispatchEvent(new Event('visibilitychange')));
const externalPause = page => page.evaluate(() => document.querySelector('audio').pause());

test('a pause the visitor did not ask for is resumed when the page comes back', async ({ page }) => {
  const sent = infos(page);
  await startPlaying(page);
  await externalPause(page);
  await expect(listen(page)).toHaveText(/Resume|Listen/);
  await expect.poll(() => sent).toContain('interrupted:visible');

  const before = await position(page);
  await comeBack(page);
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(before + 2);
  await expect(listen(page)).toHaveText(/Pause/);
  await expect.poll(() => sent).toContain('resumed');
});

test('a pause the visitor asked for is never resumed', async ({ page }) => {
  const sent = infos(page);
  await startPlaying(page);
  await listen(page).click();
  await expect.poll(() => paused(page)).toBe(true);
  await comeBack(page);
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  await page.waitForTimeout(2_000);
  expect(await paused(page)).toBe(true);
  expect(sent.filter(r => r.startsWith('interrupted') || r.startsWith('resume'))).toEqual([]);
});

test('a refused automatic resume leaves the button ready for a tap instead of spinning', async ({ page }) => {
  await startPlaying(page);
  await page.evaluate(() => {
    window.__play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = () => Promise.reject(new DOMException('refused', 'NotAllowedError'));
  });
  await externalPause(page);
  await comeBack(page);
  await expect(listen(page)).toHaveText(/Resume|Listen/);

  await page.evaluate(() => { HTMLMediaElement.prototype.play = window.__play; });
  const before = await position(page);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(before + 2);
});

test('automatic resuming gives up after three tries per interruption', async ({ page }) => {
  const sent = infos(page);
  await startPlaying(page);
  await page.evaluate(() => {
    HTMLMediaElement.prototype.play = () => Promise.reject(new DOMException('refused', 'NotAllowedError'));
  });
  await externalPause(page);
  for (let i = 0; i < 6; i++) {
    await comeBack(page);
    await page.waitForTimeout(300);
  }
  expect(sent.filter(r => r.startsWith('resume:')).length).toBe(3);
});

const captureHandlers = page => page.addInitScript(() => {
  window.__ms = {};
  const session = navigator.mediaSession;
  const original = session.setActionHandler.bind(session);
  session.setActionHandler = (name, handler) => { window.__ms[name] = handler; return original(name, handler); };
});

test('the lock screen and notification show what is playing', async ({ page }) => {
  await captureHandlers(page);
  await startPlaying(page);
  expect(await page.evaluate(() => navigator.mediaSession.metadata?.title)).toContain('Long');
  expect(await page.evaluate(() => navigator.mediaSession.playbackState)).toBe('playing');
  await listen(page).click();
  await expect.poll(() => page.evaluate(() => navigator.mediaSession.playbackState)).toBe('paused');
});

test('the lock screen pause and play buttons work, and a pause from them is the visitor\'s own', async ({ page }) => {
  await captureHandlers(page);
  await startPlaying(page);
  await page.evaluate(() => window.__ms.pause());
  await expect.poll(() => paused(page)).toBe(true);
  await comeBack(page);
  await page.waitForTimeout(1_500);
  expect(await paused(page)).toBe(true);

  await page.evaluate(() => window.__ms.play());
  const before = await position(page);
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(before + 2);
});

test('the lock screen can skip back and forward and jump to a position', async ({ page }) => {
  await captureHandlers(page);
  await startPlaying(page);
  const before = await position(page);
  await page.evaluate(() => window.__ms.seekforward({}));
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(before + 25);

  const forward = await position(page);
  await page.evaluate(() => window.__ms.seekbackward({}));
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeLessThan(forward - 5);

  await page.evaluate(() => window.__ms.seekto({ seekTime: 300 }));
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(299);
});

test('the playhead is redrawn a few times a second, not on every frame', async ({ page }) => {
  await startPlaying(page, 2);
  const redraws = await page.evaluate(() => new Promise(resolve => {
    let count = 0;
    const observer = new MutationObserver(records => { count += records.length; });
    observer.observe(document.querySelector('.docked_player .progress'), { attributes: true, attributeFilter: ['style'] });
    setTimeout(() => { observer.disconnect(); resolve(count); }, 3_000);
  }));
  expect(redraws).toBeLessThanOrEqual(15);
  expect(redraws).toBeGreaterThanOrEqual(3);
});

test('a stall that makes the watchdog reload the track is reported', async ({ page }) => {
  test.setTimeout(90_000);
  const sent = infos(page);
  await startPlaying(page, 2);
  await page.evaluate(() => { document.querySelector('audio').playbackRate = 0; });
  await expect.poll(() => sent.some(r => r.startsWith('watchdog:')), { timeout: 40_000, intervals: [2_000] }).toBe(true);
});

// Seen in an in-app browser: the media element is reset to the start while the page is hidden.
const forgetPosition = page => page.evaluate(() => document.querySelector('audio').load());

test('resuming carries on from the interruption even if the browser forgot the position', async ({ page }) => {
  await startPlaying(page, 20);
  await externalPause(page);
  const before = await position(page);
  await forgetPosition(page);
  await comeBack(page);
  await expect.poll(() => paused(page), { timeout: 20_000 }).toBe(false);
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(before);
});

test('a tap after the browser forgot the position also carries on from the interruption', async ({ page }) => {
  await startPlaying(page, 20);
  await externalPause(page);
  const before = await position(page);
  await forgetPosition(page);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(before);
});
