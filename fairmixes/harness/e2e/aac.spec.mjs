// An .m4a streamed as it is, in a browser that can decode AAC.
import { test, expect } from '@playwright/test';

const mix = `${process.env.FAIRMIXES_URL}/aac-original/`;
const position = page => page.evaluate(() => document.querySelector('audio').currentTime);

test('plays an .m4a streamed as it is, and seeks in it', async ({ page }) => {
  await page.goto(mix);
  await expect(page.locator('audio source')).toHaveAttribute('type', 'audio/mp4');

  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(1);

  const timeline = await page.locator('.docked_player .timeline').boundingBox();
  await page.mouse.click(timeline.x + timeline.width * (40 / 60), timeline.y + timeline.height / 2);
  await expect.poll(() => position(page), { timeout: 20_000 }).toBeGreaterThan(39);
});
