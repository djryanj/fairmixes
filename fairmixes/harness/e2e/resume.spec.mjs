// Resume playback: a long mix remembers where you stopped, across navigation and reloads.
import { test, expect } from '@playwright/test';

const site = () => process.env.FAIRMIXES_URL;
const longMix = hash => `${site()}/long-mix/${hash ?? ''}`;
const position = page => page.evaluate(() => document.querySelector('audio').currentTime);
const listen = page => page.locator('button.emphasized.listen');
const docked = page => page.locator('body.player_active');
const shownTime = page => page.locator('.docked_player .time .current');

async function playFrom(page, hash, until) {
  await page.goto(longMix(hash));
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(until);
}

// Pausing is what a visitor does before leaving; it is also where the position is saved.
async function pause(page) {
  await listen(page).click();
  await expect.poll(() => page.evaluate(() => document.querySelector('audio').paused)).toBe(true);
}

test('opens the player at the saved position after navigating away and back', async ({ page }) => {
  await playFrom(page, '#t=600', 601);
  await pause(page);

  await page.goto(`${site()}/homepage/`);
  await page.goto(longMix());

  await expect(docked(page)).toBeAttached();
  await expect(shownTime(page)).toHaveText(/^10:0\d$/);
  expect(await page.evaluate(() => document.querySelector('audio').paused)).toBe(true);

  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(601);
  expect(await position(page)).toBeLessThan(700);
});

test('opens the player at the saved position after a reload', async ({ page }) => {
  await playFrom(page, '#t=300', 301);
  await pause(page);
  // The hash stays in the address after loading; with it, a reload would not test resume at all.
  await page.evaluate(() => history.replaceState(null, '', location.pathname));

  await page.reload();

  await expect(docked(page)).toBeAttached();
  await expect(shownTime(page)).toHaveText(/^5:0\d$/);
});

test('saves the position even if the visitor never pauses', async ({ page }) => {
  await playFrom(page, '#t=420', 428);

  await page.goto(`${site()}/homepage/`);
  await page.goto(longMix());

  await expect(shownTime(page)).toHaveText(/^7:\d\d$/);
});

test('starts at the beginning for a mix that was never played', async ({ page }) => {
  await page.goto(longMix());
  await expect(page.locator('audio').first()).toBeAttached();
  await expect(docked(page)).not.toBeAttached();
  expect(await position(page)).toBe(0);
});

test('does not resume a short mix', async ({ page }) => {
  await page.goto(`${site()}/alpha-mix/#t=30`);
  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 15_000 }).toBeGreaterThan(31);
  await pause(page);

  await page.goto(`${site()}/homepage/`);
  await page.goto(`${site()}/alpha-mix/`);

  await expect(docked(page)).not.toBeAttached();
});

test('an explicit #t= in the address wins over the saved position', async ({ page }) => {
  await playFrom(page, '#t=600', 601);
  await pause(page);

  await page.goto(`${site()}/homepage/`);
  await page.goto(longMix('#t=120'));

  await expect(shownTime(page)).toHaveText('2:00');
});

test('forgets a mix that was played to its end', async ({ page }) => {
  await playFrom(page, '#t=880', 881);
  await pause(page);
  await page.goto(`${site()}/homepage/`);
  await page.goto(longMix());
  await expect(shownTime(page)).toHaveText(/^14:4\d$/);

  const timeline = await page.locator('.docked_player .timeline').boundingBox();
  await page.mouse.click(timeline.x + timeline.width * (895 / 900), timeline.y + timeline.height / 2);
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(895);
  await pause(page);

  await page.goto(`${site()}/homepage/`);
  await page.goto(longMix());
  await expect(docked(page)).not.toBeAttached();
});

test('ignores a saved position whose mix has since changed', async ({ page }) => {
  await page.goto(longMix());
  await page.evaluate(() => {
    localStorage.setItem(`faircampResume:${location.pathname}`, JSON.stringify({ track: 0, position: 600, duration: 1234 }));
  });
  await page.reload();
  await expect(page.locator('audio').first()).toBeAttached();
  await expect(docked(page)).not.toBeAttached();
});

test('the listen button says Resume when there is a position to resume, and Listen otherwise', async ({ page }) => {
  await page.goto(longMix());
  await expect(listen(page)).toHaveText(/Listen/);

  await listen(page).click();
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(6);
  await expect(listen(page)).toHaveText(/Pause/);
  await pause(page);
  await expect(listen(page)).toHaveText(/Resume/);

  await page.goto(`${site()}/homepage/`);
  await page.goto(longMix());
  await expect(listen(page)).toHaveText(/Resume/);

  await listen(page).click();
  await expect(listen(page)).toHaveText(/Pause/);
});

test('the listen button says Resume for an explicit #t= position too', async ({ page }) => {
  await page.goto(longMix('#t=300'));
  await expect(listen(page)).toHaveText(/Resume/);
});
