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
    { name: 'chromium', use: { ...devices['Desktop Chrome'] }, testIgnore: /aac\.spec/ },
    // The listener behind the reconnect work: Safari on an iPhone (WebKit, touch, phone viewport).
    { name: 'iphone', use: { ...devices['iPhone 13 Pro'] }, testMatch: /reconnect\.spec/ },
    { name: 'chrome', use: { ...devices['Desktop Chrome'], channel: 'chrome' }, testMatch: /aac\.spec/ }
  ]
});
