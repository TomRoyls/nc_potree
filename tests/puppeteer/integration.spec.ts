import { test, expect } from '@playwright/test';

test.describe('Potree ExApp Integration Tests', () => {
  let page: Page;

  test.beforeAll(async ({ browser }) => {
    const response = await fetch('http://localhost:2345/heartbeat');
    expect(response.ok).toBeTruthy();
    await new Promise(resolve => setTimeout(resolve, 2000));
  });

  const BASE_URL = 'http://localhost:2345';

  test.beforeEach(async ({ page }) => {
    await page.goto(BASE_URL);
  });

  test.describe('Health Check', () => {
    test('should return healthy status', async ({ page }) => {
      const response = await page.request.get(`${BASE_URL}/heartbeat`);

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('status');
      expect(body.status).toBe('ok');
    });
  });

  test.describe('Initialization', () => {
    test('should initialize application', async ({ page }) => {
      const response = await page.request.post(`${BASE_URL}/init`);

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('status');
      expect(body.status).toBe('initialized');
    });
  });

  test.describe('Enable/Disable', () => {
    test('should enable application', async ({ page }) => {
      const response = await page.request.put(`${BASE_URL}/enabled?enabled=true`);

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('status');
      expect(body.status).toBe('ok');
      expect(body).toHaveProperty('message');
    });

    test('should disable application', async ({ page }) => {
      const response = await page.request.put(`${BASE_URL}/enabled?enabled=false`);

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('status');
      expect(body.status).toBe('ok');
      expect(body).toHaveProperty('message');
    });
  });

  test.describe('Settings API', () => {
    test('should get current settings', async ({ page }) => {
      const response = await page.request.get(`${BASE_URL}/api/settings`);

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('cacheDurationDays');
      expect(body).toHaveProperty('conversionMaxSizeGb');
      expect(body).toHaveProperty('samplingMethod');
    });

    test('should update settings', async ({ page }) => {
      const updates = {
        cacheDurationDays: 45,
        conversionMaxSizeGb: 20,
      };

      const response = await page.request.put(`${BASE_URL}/api/settings`, { data: updates });

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('status');
      expect(body.status).toBe('ok');
      expect(body).toHaveProperty('message');
    });
  });

  test.describe('Conversion API', () => {
    test('should queue conversion', async ({ page }) => {
      const conversionRequest = {
        file_id: '12345',
      };

      const response = await page.request.post(`${BASE_URL}/api/convert`, { data: conversionRequest });

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('status');
      expect(body.status).toBe('queued');
      expect(body).toHaveProperty('file_id');
      expect(body).toHaveProperty('message');
    });
  });

  test.describe('Cache API', () => {
    test('should get cache metadata', async ({ page }) => {
      const response = await page.request.get(`${BASE_URL}/api/cache/12345`);

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('file_id');
      expect(body.file_id).toBe('12345');
      expect(body).toHaveProperty('format');
      expect(body).toHaveProperty('conversion_status');
    });

    test('should delete cache', async ({ page }) => {
      const response = await page.request.delete(`${BASE_URL}/api/cache/12345`);

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('file_id');
      expect(body.file_id).toBe('12345');
      expect(body).toHaveProperty('status');
      expect(body.status).toBe('deleted');
    });
  });

  test.describe('Events API', () => {
    test('should handle node deleted event', async ({ page }) => {
      const eventPayload = {
        event_data: {
          target: {
            fileid: '12345',
            path: '/files/user/document.las',
            filename: 'document.las',
          },
        },
      };

      const response = await page.request.post(`${BASE_URL}/api/events/node_deleted`, { data: eventPayload });

      expect(response.status()).toBe(200);
      expect(response.headers()['content-type']).toContain('application/json');

      const body = await response.json();
      expect(body).toHaveProperty('status');
      expect(body.status).toBe('ok');
      expect(body).toHaveProperty('message');
    });
  });
});
