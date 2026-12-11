import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: 'tests/design',
  testMatch: '**/actividad.pw.ts',
  workers: 1,
  reporter: 'list',
  outputDir: 'node_modules/.cache/actividad-results',
  timeout: 60_000,
  use: {
    baseURL: 'http://127.0.0.1:5218', viewport: { width: 1280, height: 1000 },
    browserName: process.env.ACTIVIDAD_MOTOR === 'webkit' ? 'webkit' : 'chromium',
    launchOptions: { executablePath: process.env.CASTOR_TEST_CHROMIUM_BIN || undefined },
  },
  webServer: {
    command: '~/.bun/bin/bun run dev -- --config vite.design.config.ts --port 5218',
    url: 'http://127.0.0.1:5218/tests/design/actividad.html',
    reuseExistingServer: false,
  },
});
