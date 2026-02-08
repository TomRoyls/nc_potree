import { createApp } from 'vue';
import { createPinia } from 'pinia';
import { loadState } from '@nextcloud/initial-state';
import { registerFileAction } from '@nextcloud/files';
import App from './App.vue';

// Initialize Pinia
const pinia = createPinia();

// Create Vue app
const app = createApp(App);
app.use(pinia);

// Mount app
app.mount('#app');

// Register file actions for .las, .laz, .e57, and .potree.zip files
const fileActions = [
  {
    id: 'potree-view-las',
    displayName: 'View in 3D',
    icon: 'icon-potree',
    mime: ['application/vnd.las', 'application/vnd.laz', 'application/vnd.e57', 'application/zip'],
    extension: ['las', 'laz', 'e57', 'potree.zip'],
    action: (filename: string) => {
      console.log('Open Potree viewer for:', filename);
      // TODO: Open Potree viewer modal or navigate to viewer page
    },
  },
];

fileActions.forEach((action) => {
  registerFileAction(action);
});

console.log('nc_potree app initialized');
