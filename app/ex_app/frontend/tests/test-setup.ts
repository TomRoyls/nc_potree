// Global test setup for Vitest
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';

// Mock Nextcloud APIs
vi.mock('@nextcloud/axios', () => ({
  default: {
    get: vi.fn(),
    put: vi.fn(),
    post: vi.fn(),
  },
}));

// Test helpers
export function mockApiResponse<T>(data: T) {
  return Promise.resolve({
    data: {
      ocs: {
        meta: {
          status: 'ok',
          statuscode: 100,
          message: 'OK',
        },
        data,
      },
    },
  });
}

export function mockOcsResponse<T>(data: T) {
  return Promise.resolve({
    ocs: {
      meta: {
        status: 'ok',
        statuscode: 100,
        message: 'OK',
      },
      data,
    },
  });
}

export function waitForAsync(ms: number) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export function createMockEvent(): Event {
  return new Event('mock-event');
}

export function flushPromises() {
  return new Promise<void>((resolve) => setTimeout(resolve, 0));
}
