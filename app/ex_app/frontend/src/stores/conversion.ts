import { defineStore } from 'pinia';
import type { ConversionStatus, ConversionRequest, ConversionResponse } from '@/types';

interface ConversionState {
  conversions: Map<string, ConversionResponse>;
  activeConversion: string | null;
}

export const useConversionStore = defineStore('nc_potree_conversion', {
  state: (): ConversionState => ({
    conversions: new Map(),
    activeConversion: null,
  }),

  getters: {
    getConversionStatus: (state) => (fileId: string): ConversionStatus => {
      return state.conversions.get(fileId)?.status ?? 'idle';
    },

    getConversionProgress: (state) => (fileId: string): number => {
      return state.conversions.get(fileId)?.progress ?? 0;
    },

    getPointCloudUrl: (state) => (fileId: string): string | undefined => {
      return state.conversions.get(fileId)?.pointCloudUrl;
    },

    getConversionError: (state) => (fileId: string): string | undefined => {
      return state.conversions.get(fileId)?.error;
    },

    isConverting: (state) => (fileId: string): boolean => {
      return state.conversions.get(fileId)?.status === 'converting';
    },

    getActiveConversion: (state): ConversionResponse | null => {
      if (!state.activeConversion) return null;
      return state.conversions.get(state.activeConversion) ?? null;
    },
  },

  actions: {
    setConversionStatus(fileId: string, status: ConversionStatus) {
      const existing = this.conversions.get(fileId);
      if (existing) {
        existing.status = status;
        this.conversions.set(fileId, existing);
      }
    },

    setConversionProgress(fileId: string, progress: number) {
      const existing = this.conversions.get(fileId);
      if (existing) {
        existing.progress = progress;
        this.conversions.set(fileId, existing);
      }
    },

    setPointCloudUrl(fileId: string, url: string) {
      const existing = this.conversions.get(fileId);
      if (existing) {
        existing.pointCloudUrl = url;
        this.conversions.set(fileId, existing);
      }
    },

    setConversionError(fileId: string, error: string) {
      const existing = this.conversions.get(fileId);
      if (existing) {
        existing.error = error;
        existing.status = 'failed';
        this.conversions.set(fileId, existing);
      }
    },

    startConversion(fileId: string, fileName: string) {
      const conversion: ConversionResponse = {
        fileId,
        status: 'converting',
        progress: 0,
      };
      this.conversions.set(fileId, conversion);
      this.activeConversion = fileId;
    },

    completeConversion(fileId: string, pointCloudUrl: string) {
      const existing = this.conversions.get(fileId);
      if (existing) {
        existing.status = 'completed';
        existing.progress = 100;
        existing.pointCloudUrl = pointCloudUrl;
        this.conversions.set(fileId, existing);
        if (this.activeConversion === fileId) {
          this.activeConversion = null;
        }
      }
    },

    failConversion(fileId: string, error: string) {
      const existing = this.conversions.get(fileId);
      if (existing) {
        existing.status = 'failed';
        existing.error = error;
        this.conversions.set(fileId, existing);
        if (this.activeConversion === fileId) {
          this.activeConversion = null;
        }
      }
    },

    removeConversion(fileId: string) {
      this.conversions.delete(fileId);
      if (this.activeConversion === fileId) {
        this.activeConversion = null;
      }
    },

    clearConversions() {
      this.conversions.clear();
      this.activeConversion = null;
    },
  },
});
