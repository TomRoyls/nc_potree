// Composable tests: usePotreeApi.ts
import { describe, it, expect, vi } from 'vitest';
import { usePotreeApi } from '@/composables/usePotreeApi';
import { mockOcsResponse } from '../test-setup';
import ConversionStatus from '@/types';

describe('usePotreeApi composable', () => {
  describe('File format detection', () => {
    it('should detect LAS format', () => {
      const format = usePotreeApi().detectFileFormat('pointcloud.las');

      expect(format).toBe('las');
    });

    it('should detect LAZ format', () => {
      const format = usePotreeApi().detectFileFormat('pointcloud.laz');

      expect(format).toBe('laz');
    });

    it('should detect E57 format', () => {
      const format = usePotreeApi().detectFileFormat('pointcloud.e57');

      expect(format).toBe('e57');
    });

    it('should detect Potree format', () => {
      const format = usePotreeApi().detectFileFormat('pointcloud.potree.zip');

      expect(format).toBe('potree');
    });

    it('should return unknown for unsupported formats', () => {
      const format = usePotreeApi().detectFileFormat('document.pdf');

      expect(format).toBe('unknown');
    });
  });

  describe('Conversion API', () => {
    it('should request conversion', async () => {
      const axiosMock = {
        post: vi.fn().mockResolvedValue(mockOcsResponse({
          data: { status: 'queued', message: 'Conversion queued' },
        })),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      await api.requestConversion('file-123', 'pointcloud.las', '/files/user/pointcloud.las', 1048576);

      expect(axiosMock.post).toHaveBeenCalledWith(
        expect.objectContaining({
          url: '/api/convert',
          data: {
            file_id: 'file-123',
            name: 'pointcloud.las',
            directory: '/files/user',
            etag: expect.any(String),
            mime: 'application/vnd.las',
            file_type: 'file',
            size: 1048576,
            user_id: expect.any(String),
            instance_id: expect.any(String),
          },
        })
      );
    });

    it('should handle conversion errors', async () => {
      const axiosMock = {
        post: vi.fn().mockRejectedValue(new Error('Conversion failed')),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      const result = await api.requestConversion('file-123', 'pointcloud.las', '/files/user/pointcloud.las', 1048576);

      expect(result).toBeUndefined();
    });
  });

  describe('Cache operations', () => {
    it('should get cache metadata', async () => {
      const axiosMock = {
        get: vi.fn().mockResolvedValue(mockOcsResponse({
          data: {
            ocs: {
              meta: { status: 'ok', statuscode: 100, message: 'OK' },
              data: {
                file_id: 'file-123',
                timestamp: 1641234567,
                size_bytes: 1024,
                point_count: 1000000,
                format: 'potree',
                conversion_status: 'completed' as any,
              },
            },
          },
        })),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      const metadata = await api.getCacheMetadata('file-123');

      expect(axiosMock.get).toHaveBeenCalledWith(
        '/api/cache/file-123'
      );

      expect(metadata).toEqual({
        file_id: 'file-123',
        timestamp: 1641234567,
        size_bytes: 1024,
        point_count: 1000000,
        format: 'potree',
        conversion_status: 'completed',
      });
    });

    it('should delete cache', async () => {
      const axiosMock = {
        delete: vi.fn().mockResolvedValue(mockOcsResponse({
          data: { status: 'deleted', message: 'Cache deleted' },
        })),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      const result = await api.deleteCache('file-123');

      expect(axiosMock.delete).toHaveBeenCalledWith('/api/cache/file-123');
      expect(result).toEqual({
        status: 'deleted',
        message: 'Cache deleted',
      });
    });
  });

  describe('Settings API', () => {
    it('should get settings', async () => {
      const axiosMock = {
        get: vi.fn().mockResolvedValue(mockOcsResponse({
          data: {
            ocs: {
              meta: { status: 'ok', statuscode: 100, message: 'OK' },
              data: {
                cacheDurationDays: 30,
                maxFileSizeGB: 10,
                potreeSamplingMethod: 'poisson',
                potreeEncoding: 'brotli',
              },
            },
          },
        })),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      const settings = await api.getSettings();

      expect(axiosMock.get).toHaveBeenCalledWith('/api/settings');
      expect(settings).toEqual({
        cacheDurationDays: 30,
        maxFileSizeGB: 10,
        potreeSamplingMethod: 'poisson',
        potreeEncoding: 'brotli',
      });
    });

    it('should update settings', async () => {
      const axiosMock = {
        put: vi.fn().mockResolvedValue(mockOcsResponse({
          data: { status: 'success', message: 'Settings updated successfully' },
        })),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      const newSettings = {
        cacheDurationDays: 60,
        maxFileSizeGB: 20,
        potreeSamplingMethod: 'random',
        potreeEncoding: 'gzip',
      };

      const result = await api.updateSettings(newSettings);

      expect(axiosMock.put).toHaveBeenCalledWith(
        '/api/settings',
        newSettings
      );

      expect(result).toEqual({
        status: 'success',
        message: 'Settings updated successfully',
      });
    });

    it('should handle API errors', async () => {
      const axiosMock = {
        get: vi.fn().mockRejectedValue(new Error('API Error')),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      const result = await api.getSettings();

      expect(result).toBeUndefined();
    });
  });

  describe('Viewer API', () => {
    it('should get viewer URL', async () => {
      const axiosMock = {
        get: vi.fn().mockResolvedValue(mockOcsResponse({
          data: {
            ocs: {
              meta: { status: 'ok', statuscode: 100, message: 'OK' },
              data: {
                viewer_url: '/api/viewer/file-123',
              },
            },
          },
        })),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      const viewerUrl = await api.getViewerUrl('file-123');

      expect(axiosMock.get).toHaveBeenCalledWith('/api/viewer/file-123');
      expect(viewerUrl).toBe('/api/viewer/file-123');
    });

    it('should handle viewer not found', async () => {
      const axiosMock = {
        get: vi.fn().mockResolvedValue(mockOcsResponse({
          data: {
            ocs: {
              meta: { status: 'ok', statuscode: 100, message: 'OK' },
              data: {},
            },
          },
        })),
      };

      vi.mocked('@/composables/usePotreeApi', 'useAxios', () => axiosMock);

      const api = usePotreeApi();

      const viewerUrl = await api.getViewerUrl('file-123');

      expect(axiosMock.get).toHaveBeenCalledWith('/api/viewer/file-123');
      expect(viewerUrl).toBeNull();
    });
  });
});
