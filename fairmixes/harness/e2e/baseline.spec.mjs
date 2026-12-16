// Characterization of the stock player in a real browser: the behaviour the resume feature
// builds on.
import { test, expect } from '@playwright/test';

const mix = path => `${process.env.FAIRMIXES_URL}/alpha-mix/${path ?? ''}`;
const position = page => page.evaluate(() => document.querySelector('audio').currentTime);

test('plays a mix from the start', async ({ page }) => {
  await page.goto(mix());
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 15_000 }).toBeGreaterThan(1);
  await expect(page.locator('body.player_active')).toBeAttached();
});

test('honours a #t= position in the address', async ({ page }) => {
  await page.goto(mix('#t=30'));
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 15_000 }).toBeGreaterThan(30);
});

test('seeks with the timeline', async ({ page }) => {
  await page.goto(mix());
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 15_000 }).toBeGreaterThan(0.5);
  const timeline = await page.locator('.docked_player .timeline').boundingBox();
  await page.mouse.click(timeline.x + timeline.width * (40 / 60), timeline.y + timeline.height / 2);
  await expect.poll(() => position(page), { timeout: 15_000 }).toBeGreaterThan(39);
});
