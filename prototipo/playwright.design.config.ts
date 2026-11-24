import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "tests/design",
  testMatch: "**/*.pw.ts",
  fullyParallel: false,
  workers: 1,
  reporter: process.env.CI
    ? [["list"], ["html", { outputFolder: "node_modules/.cache/design-report", open: "never" }]]
    : "list",
  outputDir: "node_modules/.cache/design-test-results",
  use: {
    baseURL: "http://127.0.0.1:5198",
    headless: true,
    screenshot: "only-on-failure",
    trace: "retain-on-failure",
    viewport: { width: 1280, height: 1000 },
    launchOptions: {
      executablePath: process.env.CASTOR_TEST_CHROMIUM_BIN || undefined,
    },
  },
  webServer: {
    command: "bun run dev -- --config vite.design.config.ts --port 5198",
    url: "http://127.0.0.1:5198/tests/design/harness.html",
    reuseExistingServer: !process.env.CI,
    timeout: 30000,
  },
});
