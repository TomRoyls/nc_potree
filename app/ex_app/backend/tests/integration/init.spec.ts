import { test, expect } from '@playwright/test';

test.describe('Init API', () => {
  test('should initialize the application', async ({ request }) => {
    const response = await request.post('/init');

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('status');
    expect(body.status).toBe('initialized');
    expect(body).toHaveProperty('message');
  });
});
