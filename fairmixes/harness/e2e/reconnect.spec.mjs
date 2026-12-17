// A pod restart or a dropped connection must not leave a listener with a dead player. The
// failure this guards against was measured with a restarting pod and an iPhone-shaped WebKit:
// when the audio already buffered ran out while the server was still away, the audio element
// errored for good and playback never came back, though the page still looked like it was playing.
import { test, expect } from '@playwright/test';
import { startFlakyProxy } from '../lib/flaky-proxy.mjs';

const listen = page => page.locator('button.emphasized.listen');
const position = page => page.evaluate(() => document.querySelector('audio').currentTime);

// Slightly faster than the audio itself (about 4 KB/s), so little is buffered ahead.
const RATE = 16_000;

test.setTimeout(240_000);

let proxy;
test.beforeEach(async () => { proxy = await startFlakyProxy({ upstream: process.env.FAIRMIXES_URL, rate: RATE }); });
test.afterEach(async () => { await proxy.close(); });

async function playUntilBufferRunsOut(page) {
  await page.goto(`${proxy.url}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(6);
  proxy.down();
  // The playhead freezes once what was buffered has been played.
  let last = -1;
  await expect.poll(async () => {
    const now = await position(page);
    const frozen = Math.abs(now - last) < 0.01;
    last = now;
    return frozen;
  }, { timeout: 90_000, intervals: [3_000] }).toBe(true);
  return position(page);
}

test('plays on by itself when the server comes back after the buffered audio ran out', async ({ page }) => {
  const frozenAt = await playUntilBufferRunsOut(page);
  proxy.up();
  await expect.poll(() => position(page), { timeout: 90_000 }).toBeGreaterThan(frozenAt + 5);
});

test('says it is reconnecting while the server is away', async ({ page }) => {
  await playUntilBufferRunsOut(page);
  await expect(listen(page)).toHaveText(/Reconnecting/, { timeout: 60_000 });
});

test('pausing while reconnecting stays paused when the server returns', async ({ page }) => {
  await playUntilBufferRunsOut(page);
  await expect(listen(page)).toHaveText(/Reconnecting/, { timeout: 60_000 });
  await listen(page).click();
  await expect(listen(page)).toHaveText(/Resume/);
  proxy.up();
  await page.waitForTimeout(8_000);
  await expect(listen(page)).toHaveText(/Resume/);
  expect(await page.evaluate(() => document.querySelector('audio').paused)).toBe(true);
});

test('a visitor who pauses is not reconnected', async ({ page }) => {
  await page.goto(`${proxy.url}/long-mix/`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(6);
  await listen(page).click();
  await expect(listen(page)).toHaveText(/Resume/);
  await page.waitForTimeout(25_000);
  await expect(listen(page)).toHaveText(/Resume/);
  expect(await page.evaluate(() => document.querySelector('audio').paused)).toBe(true);
});
