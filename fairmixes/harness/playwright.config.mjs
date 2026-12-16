import { defineConfig, devices } from '@playwright/test';

// Chromium plays MP3 and Opus, our two stream formats. It cannot decode AAC: AAC playback is
// tested in WebKit/Chrome once that feature lands.
export default defineConfig({
  testDir: 'e2e',
  globalSetup: './e2e/global-setup.mjs',
  fullyParallel: false,
  workers: 1,
  retries: 0,
  reporter: [['list']],
  use: { trace: 'retain-on-failure' },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }]
});
