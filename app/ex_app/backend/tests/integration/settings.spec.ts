import { test, expect } from '@playwright/test';

test.describe('Settings API', () => {
  test('should get settings', async ({ request }) => {
    const response = await request.get('/api/settings');

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('cacheDurationDays');
    expect(body).toHaveProperty('conversionMaxSizeGb');
    expect(body).toHaveProperty('samplingMethod');
  });

  test('should update settings', async ({ request }) => {
    const updates = {
      cacheDurationDays: 45,
      conversionMaxSizeGb: 20,
    };

    const response = await request.put('/api/settings', { data: updates });

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('status');
    expect(body.status).toBe('ok');
    expect(body).toHaveProperty('message');
  });
});
