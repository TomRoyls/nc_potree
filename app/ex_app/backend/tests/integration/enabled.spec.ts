import { test, expect } from '@playwright/test';

test.describe('Enabled API', () => {
  test('should enable the application', async ({ request }) => {
    const response = await request.put('/enabled?enabled=true');

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('status');
    expect(body.status).toBe('ok');
    expect(body).toHaveProperty('message');
  });

  test('should disable the application', async ({ request }) => {
    const response = await request.put('/enabled?enabled=false');

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('status');
    expect(body.status).toBe('ok');
    expect(body).toHaveProperty('message');
  });
});
