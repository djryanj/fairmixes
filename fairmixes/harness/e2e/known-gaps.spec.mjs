// What the stock player gets wrong for us. When the resume feature lands, its first step is to
// replace this with the desired behaviour (red), then delete it.
import { test, expect } from '@playwright/test';

const mix = `${process.env.FAIRMIXES_URL}/alpha-mix/`;
const position = page => page.evaluate(() => document.querySelector('audio').currentTime);

test('known gap: navigating away loses the position', async ({ page }) => {
  await page.goto(mix);
  await page.locator('button.emphasized.listen').click();
  const timeline = await page.locator('.docked_player .timeline').boundingBox();
  await page.mouse.click(timeline.x + timeline.width * (30 / 60), timeline.y + timeline.height / 2);
  await expect.poll(() => position(page), { timeout: 15_000 }).toBeGreaterThan(30);

  await page.goto(`${process.env.FAIRMIXES_URL}/homepage/`);
  await page.goto(mix);
  await expect(page.locator('audio').first()).toBeAttached();
  expect(await position(page)).toBe(0);
  await expect(page.locator('body.player_active')).not.toBeAttached();
});
