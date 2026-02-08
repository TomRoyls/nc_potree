/// <reference types="vite/client" />

declare module '*.vue' {
  import type { DefineComponent } from 'vue';
  const component: DefineComponent<{}, {}, any>;
  export default component;
}

declare module '@nextcloud/axios' {
  import { AxiosInstance } from 'axios';
  const axios: AxiosInstance;
  export default axios;
}
