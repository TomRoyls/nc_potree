<template>
  <div id="app" class="nc-potree-app">
    <NcContent app-name="nc_potree">
      <template #default="{ currentView }">
        <div v-if="currentView === 'settings'">
          <Settings />
        </div>
        <div v-else-if="currentView === 'viewer'">
          <PotreeViewer :file-id="fileId" :file-name="fileName" />
        </div>
        <div v-else>
          <NcEmptyContent
            name="nc_potree"
            :description="t('No content to display')"
          />
        </div>
      </template>
    </NcContent>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { NcContent, NcEmptyContent } from '@nextcloud/vue';
import { useRoute, useRouter } from '@nextcloud/router';
import { loadState } from '@nextcloud/initial-state';
import { useTranslation } from '@nextcloud/l10n';
import Settings from '@/components/Settings.vue';
import PotreeViewer from '@/components/PotreeViewer.vue';

const { t } = useTranslation();
const route = useRoute();
const router = useRouter();

const fileId = ref(route.params.fileId as string | undefined);
const fileName = ref(route.query.fileName as string | undefined);

onMounted(() => {
  // Load initial state from Nextcloud
  const initialState = loadState('nc_potree', 'initialState');

  if (initialState?.fileId) {
    fileId.value = initialState.fileId;
  }

  if (initialState?.fileName) {
    fileName.value = initialState.fileName;
  }
});
</script>

<style>
.nc-potree-app {
  width: 100%;
  height: 100vh;
  overflow: hidden;
}

.nc-potree-app > div {
  height: 100%;
}
</style>
