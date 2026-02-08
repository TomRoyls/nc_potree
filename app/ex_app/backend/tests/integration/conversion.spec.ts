import { test, expect } from '@playwright/test';

test.describe('Conversion API', () => {
  test('should queue conversion', async ({ request }) => {
    const conversionRequest = {
      file_id: '12345',
    };

    const response = await request.post('/api/convert', { data: conversionRequest });

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('status');
    expect(body.status).toBe('queued');
    expect(body).toHaveProperty('file_id');
    expect(body).toHaveProperty('message');
  });
});
