<template>
  <div class="potree-viewer-container">
    <div v-if="loading" class="loading-overlay">
      <NcLoadingIcon :size="64" />
      <p>{{ t('Loading point cloud...') }}</p>
    </div>

    <div v-else-if="error" class="error-message">
      <NcIconSvgWrapper :path="mdiAlertCircle" :size="48" />
      <p>{{ error }}</p>
      <NcButton @click="retry">
        {{ t('Retry') }}
      </NcButton>
    </div>

    <div v-else-if="conversionStatus === 'converting'" class="converting-overlay">
      <NcLoadingIcon :size="64" />
      <p>{{ t('Converting to Potree format...') }}</p>
      <NcProgressBar :value="progress" :max="100" />
    </div>

    <div
      v-else-if="pointCloudUrl"
      ref="potreeContainer"
      class="potree-container"
    >
    </div>

    <div v-else class="no-data">
      <NcIconSvgWrapper :path="mdiCloudOff" :size="48" />
      <p>{{ t('No point cloud data available') }}</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount } from 'vue';
import { loadState } from '@nextcloud/initial-state';
import { NcLoadingIcon, NcProgressBar, NcButton, NcIconSvgWrapper } from '@nextcloud/vue';
import mdiAlertCircle from '@mdi/svg/svg/alert-circle.svg?raw';
import mdiCloudOff from '@mdi/svg/svg/cloud-off.svg?raw';
import { usePotreeApi } from '@/composables/usePotreeApi';
import { useConversionStore } from '@/stores';
import { useTranslation } from '@nextcloud/l10n';

interface Props {
  fileId: string;
  fileName: string;
}

const props = withDefaults(defineProps<Props>(), {
  fileName: '',
});

const { t } = useTranslation();
const { pollConversionStatus, loading, error } = usePotreeApi();
const conversionStore = useConversionStore();

const potreeContainer = ref<HTMLElement | null>(null);
let viewer: any = null;

const conversionStatus = computed(() => conversionStore.getConversionStatus(props.fileId));
const progress = computed(() => conversionStore.getConversionProgress(props.fileId));
const pointCloudUrl = computed(() => conversionStore.getPointCloudUrl(props.fileId));

const initViewer = async () => {
  if (!potreeContainer.value || !pointCloudUrl.value) {
    return;
  }

  try {
    // Load Potree library dynamically
    const Potree = await import('potree-core');

    viewer = new Potree.Viewer(potreeContainer.value);

    // Add point cloud to viewer
    const cloud = await Potree.loadPointCloud(pointCloudUrl, 'cloud');
    viewer.addPointCloud(cloud);

    // Configure camera and controls
    viewer.setFOV(60);
    viewer.setEDLEnabled(true);
    viewer.setPointSize(1.0);

    viewer.fitToScreen();

    // Start rendering
    viewer.render();
  } catch (err) {
    console.error('Failed to initialize Potree viewer:', err);
    throw err;
  }
};

const loadAndConvert = async () => {
  try {
    // Check if already converted
    const status = await conversionStore.getConversionStatus(props.fileId);

    if (status === 'idle') {
      // Start conversion
      await pollConversionStatus(props.fileId);
    } else if (status === 'completed') {
      // Load viewer directly
      await initViewer();
    } else if (status === 'converting') {
      // Wait for completion
      await pollConversionStatus(props.fileId);
      await initViewer();
    }
  } catch (err) {
    console.error('Failed to load point cloud:', err);
  }
};

const retry = () => {
  error.value = null;
  loadAndConvert();
};

onMounted(async () => {
  await loadAndConvert();
});

onBeforeUnmount(() => {
  if (viewer) {
    viewer.dispose();
    viewer = null;
  }
});
</script>

<style scoped>
.potree-viewer-container {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
}

.loading-overlay,
.error-message,
.converting-overlay,
.no-data {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background-color: var(--color-main-background);
  z-index: 1000;
}

.loading-overlay p,
.converting-overlay p,
.error-message p,
.no-data p {
  margin-top: 16px;
  color: var(--color-main-text);
}

.potree-container {
  width: 100%;
  height: 100%;
}
</style>
