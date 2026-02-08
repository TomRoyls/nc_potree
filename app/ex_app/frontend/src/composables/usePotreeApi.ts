import { ref, computed } from 'vue';
import axios from '@nextcloud/axios';
import type { ConversionRequest, ConversionResponse, ConversionStatus } from '@/types';
import { useConversionStore } from '@/stores';

const BASE_URL = window.location.origin === 'http://localhost:8080'
  ? 'http://localhost:2345'
  : window.location.origin;

export function usePotreeApi() {
  const conversionStore = useConversionStore();
  const loading = ref(false);
  const error = ref<string | null>(null);

  const startConversion = async (request: ConversionRequest): Promise<void> => {
    loading.value = true;
    error.value = null;

    try {
      conversionStore.startConversion(request.fileId, request.fileName);

      const response = await axios.post<ConversionResponse>(
        `${BASE_URL}/conversion`,
        request,
        {
          headers: {
            'Content-Type': 'application/json',
          },
        }
      );

      conversionStore.setConversionStatus(request.fileId, response.data.status);

      if (response.data.status === 'completed' && response.data.pointCloudUrl) {
        conversionStore.completeConversion(request.fileId, response.data.pointCloudUrl);
      } else if (response.data.status === 'failed') {
        conversionStore.failConversion(request.fileId, response.data.error || 'Conversion failed');
      }
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Failed to start conversion';
      error.value = errorMessage;
      conversionStore.failConversion(request.fileId, errorMessage);
      throw err;
    } finally {
      loading.value = false;
    }
  };

  const getConversionStatus = async (fileId: string): Promise<ConversionStatus> => {
    try {
      const response = await axios.get<ConversionResponse>(
        `${BASE_URL}/conversion/${fileId}/status`
      );

      conversionStore.setConversionStatus(fileId, response.data.status);

      if (response.data.progress !== undefined) {
        conversionStore.setConversionProgress(fileId, response.data.progress);
      }

      if (response.data.status === 'completed' && response.data.pointCloudUrl) {
        conversionStore.completeConversion(fileId, response.data.pointCloudUrl);
      } else if (response.data.status === 'failed') {
        conversionStore.failConversion(fileId, response.data.error || 'Conversion failed');
      }

      return response.data.status;
    } catch (err) {
      console.error('Failed to get conversion status:', err);
      return 'idle';
    }
  };

  const getPointCloudUrl = async (fileId: string): Promise<string | null> => {
    try {
      const response = await axios.get<{ url: string }>(
        `${BASE_URL}/conversion/${fileId}/url`
      );

      if (response.data.url) {
        conversionStore.setPointCloudUrl(fileId, response.data.url);
        return response.data.url;
      }

      return null;
    } catch (err) {
      console.error('Failed to get point cloud URL:', err);
      return null;
    }
  };

  const pollConversionStatus = async (
    fileId: string,
    interval: number = 2000,
    maxAttempts: number = 300
  ): Promise<ConversionStatus> => {
    let attempts = 0;

    while (attempts < maxAttempts) {
      const status = await getConversionStatus(fileId);

      if (status === 'completed' || status === 'failed') {
        return status;
      }

      await new Promise((resolve) => setTimeout(resolve, interval));
      attempts++;
    }

    throw new Error('Conversion polling timed out');
  };

  return {
    loading: computed(() => loading.value),
    error: computed(() => error.value),
    startConversion,
    getConversionStatus,
    getPointCloudUrl,
    pollConversionStatus,
  };
}
