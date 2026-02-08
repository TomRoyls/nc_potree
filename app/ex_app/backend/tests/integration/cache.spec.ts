import { test, expect } from '@playwright/test';

test.describe('Cache API', () => {
  test('should get cache metadata', async ({ request }) => {
    const response = await request.get('/api/cache/12345');

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('file_id');
    expect(body.file_id).toBe('12345');
    expect(body).toHaveProperty('status');
    expect(body).toHaveProperty('format');
  });

  test('should delete cache', async ({ request }) => {
    const response = await request.delete('/api/cache/12345');

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('file_id');
    expect(body.file_id).toBe('12345');
    expect(body).toHaveProperty('status');
    expect(body.status).toBe('deleted');
  });
});
