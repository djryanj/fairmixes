import { defineConfig, devices } from '@playwright/test';

// Playwright's bundled Chromium plays MP3 and Opus, our two stream formats. Whether it can also
// decode AAC depends on the platform build, so AAC playback runs in real Chrome (the chrome
// project), which always can.
export default defineConfig({
  testDir: 'e2e',
  globalSetup: './e2e/global-setup.mjs',
  fullyParallel: false,
  workers: 1,
  retries: 0,
  reporter: [['list']],
  use: { trace: 'retain-on-failure' },
  projects: [
    // The listener behind the reconnect work: Safari on an iPhone (WebKit, touch, phone viewport).
    // Local only: in CI (Linux) Playwright's WebKit never starts playing our MP3 streams (the
    // playhead stays at 0, probably no MP3 decoder in that build), so these would fail for a
    // reason that has nothing to do with the player. Chromium covers the reconnect logic there.
    ...(process.env.CI ? [] : [
      { name: 'iphone', use: { ...devices['iPhone 13 Pro'] }, testMatch: /reconnect\.spec/ }
    ]),
    { name: 'chromium', use: { ...devices['Desktop Chrome'] }, testIgnore: /aac\.spec/ },
    { name: 'chrome', use: { ...devices['Desktop Chrome'], channel: 'chrome' }, testMatch: /aac\.spec/ }
  ]
});
