import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './tests/integration',
  timeout: 30000,
  retries: 0,
  use: {
    viewport: { width: 1280, height: 720 },
  },
  projects: [
    {
      name: 'local',
      use: {
        baseURL: 'http://localhost:8080',
      },
    },
  ],
});
