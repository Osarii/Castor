import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './e2e',
  testMatch: '**/*.pw.js',
  workers: 1,
  reporter: 'list',
  outputDir: '/private/tmp/weir-ui-playwright-results',
  use: { baseURL: 'http://127.0.0.1:1432', viewport: { width: 1440, height: 900 } },
  projects: [{ name: 'chrome', use: { browserName: 'chromium', channel: 'chrome' } }],
  webServer: {
    command: 'bun run dev --port 1432',
    url: 'http://127.0.0.1:1432',
    reuseExistingServer: false,
  },
});
