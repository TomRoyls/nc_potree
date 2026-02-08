import { test, expect } from '@playwright/test';

test.describe('Events API', () => {
  test('should handle node deleted event', async ({ request }) => {
    const eventPayload = {
      event_data: {
        target: {
          fileid: '12345',
          path: '/files/user/document.las',
          filename: 'document.las',
        },
      },
    };

    const response = await request.post('/api/events/node_deleted', { data: eventPayload });

    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('application/json');

    const body = await response.json();
    expect(body).toHaveProperty('status');
    expect(body.status).toBe('ok');
    expect(body).toHaveProperty('message');
  });
});
