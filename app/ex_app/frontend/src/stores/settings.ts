import { defineStore } from 'pinia';
import type { CacheSettings, AppConfig } from '@/types';
import { loadState } from '@nextcloud/initial-state';

interface SettingsState {
  cacheDurationDays: number;
  maxFileSizeGB: number;
  potreeSamplingMethod: string;
  potreeEncoding: string;
  loading: boolean;
  saving: boolean;
  error: string | null;
}

const DEFAULT_SETTINGS: SettingsState = {
  cacheDurationDays: 30,
  maxFileSizeGB: 10,
  potreeSamplingMethod: 'poisson',
  potreeEncoding: 'brotli',
  loading: false,
  saving: false,
  error: null,
};

export const useSettingsStore = defineStore('nc_potree_settings', {
  state: (): SettingsState => ({
    ...DEFAULT_SETTINGS,
  }),

  getters: {
    cacheSettings: (state): CacheSettings => ({
      durationDays: state.cacheDurationDays,
      maxSizeGB: state.maxFileSizeGB,
      enabled: true,
    }),

    appConfig: (state): AppConfig => ({
      cacheDurationDays: state.cacheDurationDays,
      maxFileSizeGB: state.maxFileSizeGB,
      potreeSamplingMethod: state.potreeSamplingMethod,
      potreeEncoding: state.potreeEncoding,
    }),

    isValidDuration: (state): boolean => {
      return state.cacheDurationDays > 1;
    },

    isValidMaxSize: (state): boolean => {
      return state.maxFileSizeGB > 0 && state.maxFileSizeGB <= 100;
    },
  },

  actions: {
    async loadSettings() {
      this.loading = true;
      this.error = null;

      try {
        // Load settings from Nextcloud initial state
        const savedSettings = loadState<AppConfig>('nc_potree', 'settings');

        if (savedSettings) {
          this.cacheDurationDays = savedSettings.cacheDurationDays ?? DEFAULT_SETTINGS.cacheDurationDays;
          this.maxFileSizeGB = savedSettings.maxFileSizeGB ?? DEFAULT_SETTINGS.maxFileSizeGB;
          this.potreeSamplingMethod = savedSettings.potreeSamplingMethod ?? DEFAULT_SETTINGS.potreeSamplingMethod;
          this.potreeEncoding = savedSettings.potreeEncoding ?? DEFAULT_SETTINGS.potreeEncoding;
        }
      } catch (error) {
        console.error('Failed to load settings:', error);
        this.error = error instanceof Error ? error.message : 'Unknown error';
      } finally {
        this.loading = false;
      }
    },

    async saveSettings() {
      if (!this.isValidDuration || !this.isValidMaxSize) {
        this.error = 'Invalid settings. Cache duration must be > 1 day, max size must be between 1-100 GB.';
        return false;
      }

      this.saving = true;
      this.error = null;

      try {
        const config: AppConfig = {
          cacheDurationDays: this.cacheDurationDays,
          maxFileSizeGB: this.maxFileSizeGB,
          potreeSamplingMethod: this.potreeSamplingMethod,
          potreeEncoding: this.potreeEncoding,
        };

        // TODO: Call backend API to save settings
        // await axios.put('/api/settings', config);

        return true;
      } catch (error) {
        console.error('Failed to save settings:', error);
        this.error = error instanceof Error ? error.message : 'Unknown error';
        return false;
      } finally {
        this.saving = false;
      }
    },

    setCacheDuration(days: number) {
      if (days > 1) {
        this.cacheDurationDays = days;
      }
    },

    setMaxFileSize(sizeGB: number) {
      if (sizeGB > 0 && sizeGB <= 100) {
        this.maxFileSizeGB = sizeGB;
      }
    },

    setSamplingMethod(method: string) {
      this.potreeSamplingMethod = method;
    },

    setEncoding(encoding: string) {
      this.potreeEncoding = encoding;
    },

    resetToDefaults() {
      Object.assign(this, DEFAULT_SETTINGS);
      this.error = null;
    },

    clearError() {
      this.error = null;
    },
  },
});
