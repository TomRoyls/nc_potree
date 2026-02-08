<template>
  <div class="settings-container">
    <h2>{{ t('Potree PointCloud Settings') }}</h2>

    <div v-if="loading" class="loading">
      <NcLoadingIcon :size="32" />
    </div>

    <div v-else>
      <div class="setting-group">
        <label for="cache-duration">
          {{ t('Cache duration (days)') }}
          <NcIconSvgWrapper
            :path="mdiInformation"
            :size="16"
            class="info-icon"
          />
        </label>
        <NcTextField
          id="cache-duration"
          type="number"
          :value.sync="localCacheDuration"
          :min="1"
          :max="365"
          :placeholder="t('Cache duration in days')"
        />
        <p class="setting-hint">
          {{ t('Converted point clouds will be cached for this many days before automatic cleanup.') }}
        </p>
      </div>

      <div class="setting-group">
        <label for="max-file-size">
          {{ t('Maximum file size (GB)') }}
          <NcIconSvgWrapper
            :path="mdiInformation"
            :size="16"
            class="info-icon"
          />
        </label>
        <NcTextField
          id="max-file-size"
          type="number"
          :value.sync="localMaxFileSize"
          :min="1"
          :max="100"
          :placeholder="t('Maximum file size in GB')"
        />
        <p class="setting-hint">
          {{ t('Maximum allowed file size for conversion.') }}
        </p>
      </div>

      <div class="setting-group">
        <label for="sampling-method">
          {{ t('Sampling method') }}
          <NcIconSvgWrapper
            :path="mdiInformation"
            :size="16"
            class="info-icon"
          />
        </label>
        <NcSelect
          id="sampling-method"
          :value.sync="localSamplingMethod"
          :options="samplingMethodOptions"
        />
        <p class="setting-hint">
          {{ t('Algorithm used to sample points for faster loading.') }}
        </p>
      </div>

      <div class="setting-group">
        <label for="encoding">
          {{ t('Encoding') }}
          <NcIconSvgWrapper
            :path="mdiInformation"
            :size="16"
            class="info-icon"
          />
        </label>
        <NcSelect
          id="encoding"
          :value.sync="localEncoding"
          :options="encodingOptions"
        />
        <p class="setting-hint">
          {{ t('Compression encoding for the converted point cloud.') }}
        </p>
      </div>

      <div v-if="error" class="error-message">
        <NcIconSvgWrapper :path="mdiAlertCircle" :size="16" />
        <span>{{ error }}</span>
      </div>

      <div class="button-group">
        <NcButton
          type="primary"
          :disabled="!hasChanges || saving || !isValid"
          @click="save"
        >
          <template v-if="saving">
            <NcLoadingIcon :size="16" />
            {{ t('Saving...') }}
          </template>
          <template v-else>
            {{ t('Save settings') }}
          </template>
        </NcButton>

        <NcButton
          type="secondary"
          :disabled="saving"
          @click="reset"
        >
          {{ t('Reset to defaults') }}
        </NcButton>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import {
  NcLoadingIcon,
  NcTextField,
  NcSelect,
  NcButton,
  NcIconSvgWrapper,
} from '@nextcloud/vue';
import mdiInformation from '@mdi/svg/svg/information.svg?raw';
import mdiAlertCircle from '@mdi/svg/svg/alert-circle.svg?raw';
import { useSettingsStore } from '@/stores';
import { useTranslation } from '@nextcloud/l10n';

const { t } = useTranslation();
const settingsStore = useSettingsStore();

const localCacheDuration = ref(settingsStore.cacheDurationDays);
const localMaxFileSize = ref(settingsStore.maxFileSizeGB);
const localSamplingMethod = ref(settingsStore.potreeSamplingMethod);
const localEncoding = ref(settingsStore.potreeEncoding);

const samplingMethodOptions = [
  { value: 'poisson', label: 'Poisson' },
  { value: 'random', label: 'Random' },
  { value: 'grid', label: 'Grid' },
];

const encodingOptions = [
  { value: 'brotli', label: 'Brotli' },
  { value: 'gzip', label: 'Gzip' },
  { value: 'none', label: 'None' },
];

const loading = computed(() => settingsStore.loading);
const saving = computed(() => settingsStore.saving);
const error = computed(() => settingsStore.error);
const isValid = computed(
  () => settingsStore.isValidDuration && settingsStore.isValidMaxSize
);
const hasChanges = computed(
  () =>
    localCacheDuration.value !== settingsStore.cacheDurationDays ||
    localMaxFileSize.value !== settingsStore.maxFileSizeGB ||
    localSamplingMethod.value !== settingsStore.potreeSamplingMethod ||
    localEncoding.value !== settingsStore.potreeEncoding
);

const save = async () => {
  if (!hasChanges.value || !isValid.value) {
    return;
  }

  settingsStore.setCacheDuration(localCacheDuration.value);
  settingsStore.setMaxFileSize(localMaxFileSize.value);
  settingsStore.setSamplingMethod(localSamplingMethod.value);
  settingsStore.setEncoding(localEncoding.value);

  const success = await settingsStore.saveSettings();

  if (success) {
    settingsStore.clearError();
  }
};

const reset = () => {
  settingsStore.resetToDefaults();
  localCacheDuration.value = settingsStore.cacheDurationDays;
  localMaxFileSize.value = settingsStore.maxFileSizeGB;
  localSamplingMethod.value = settingsStore.potreeSamplingMethod;
  localEncoding.value = settingsStore.potreeEncoding;
};

onMounted(async () => {
  await settingsStore.loadSettings();
});
</script>

<style scoped>
.settings-container {
  padding: 24px;
  max-width: 800px;
  margin: 0 auto;
}

.settings-container h2 {
  margin-bottom: 24px;
  color: var(--color-main-text);
}

.loading {
  display: flex;
  justify-content: center;
  padding: 48px 0;
}

.setting-group {
  margin-bottom: 32px;
}

.setting-group label {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 12px;
  font-weight: 500;
  color: var(--color-main-text);
}

.info-icon {
  color: var(--color-text-maxcontrast);
}

.setting-hint {
  margin-top: 8px;
  font-size: 0.875rem;
  color: var(--color-text-maxcontrast);
}

.error-message {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 12px;
  margin-bottom: 24px;
  background-color: var(--color-error);
  color: var(--color-text-maxcontrast);
  border-radius: var(--border-radius-large);
}

.button-group {
  display: flex;
  gap: 12px;
  margin-top: 32px;
}
</style>
