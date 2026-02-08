import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
import { fileURLToPath, URL } from 'node:url';

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [vue()],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  server: {
    port: 8080,
    host: true,
    strictPort: true,
    origin: 'http://localhost:8080',
    proxy: {
      '/': {
        target: 'http://localhost:2345',
        changeOrigin: true,
        secure: false,
      },
    },
  },
  build: {
    outDir: './dist',
    emptyOutDir: true,
    rollupOptions: {
      output: {
        entryFileNames: 'assets/[name].js',
        chunkFileNames: 'assets/[name]-[hash].js',
        assetFileNames: 'assets/[name]-[hash][extname]',
        manualChunks: {
          'nextcloud-vue': ['@nextcloud/vue'],
          'vue-vendor': ['vue', 'vue-router', 'pinia'],
        },
      },
    },
    target: 'esnext',
    minify: 'terser',
  },
});
