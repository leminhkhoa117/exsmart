import { defineConfig, devices } from '@playwright/test';

const E2E_CLIENT_PORT = 4173;
const E2E_API_PORT = 4100;
const baseURL = process.env.E2E_BASE_URL || `http://127.0.0.1:${E2E_CLIENT_PORT}`;
const apiURL = process.env.E2E_API_URL || `http://127.0.0.1:${E2E_API_PORT}`;

export default defineConfig({
  testDir: './e2e',
  timeout: 30_000,
  expect: { timeout: 8_000 },
  fullyParallel: false,
  workers: 1,
  retries: process.env.CI ? 1 : 0,
  reporter: [['list'], ['html', { open: 'never' }]],
  use: {
    baseURL,
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
  },
  projects: [
    {
      name: 'chromium',
      use: {
        ...devices['Desktop Chrome'],
        // Dùng Chrome cài sẵn ở máy dev; CI cài Chromium của Playwright.
        channel: process.env.CI ? undefined : 'chrome',
      },
    },
  ],
  webServer: [
    {
      // Rewrite Rust: chay server qua docker compose (PORT env duoc compose doc qua ${PORT:-4000}).
      command: 'docker compose --profile e2e up server fake-ai',
      url: `${apiURL}/api/health`,
      reuseExistingServer: !process.env.CI,
      // CI lan dau phai build image Rust+client tu dau nen cho lau hon.
      timeout: process.env.CI ? 600_000 : 60_000,
      env: {
        NODE_ENV: 'development',
        AI_BASE_URL: process.env.AI_BASE_URL || 'http://fake-ai:4111',
        AI_API_KEY: process.env.AI_API_KEY || 'test-key',
        PORT: String(E2E_API_PORT),
        SERVER_MONGO_URI: process.env.SERVER_MONGO_URI || 'mongodb://mongo:27017/pt-brain-e2e?replicaSet=rs0',
        CLIENT_ORIGIN: baseURL,
        APP_PUBLIC_URL: baseURL,
        SERVE_CLIENT: 'false',
        TRUST_PROXY: '0',
      },
    },
    {
      command: `npm --prefix client run dev -- --host 127.0.0.1 --port ${E2E_CLIENT_PORT} --strictPort`,
      url: baseURL,
      reuseExistingServer: !process.env.CI,
      timeout: 60_000,
      env: {
        VITE_API_PROXY_TARGET: apiURL,
      },
    },
  ],
});
