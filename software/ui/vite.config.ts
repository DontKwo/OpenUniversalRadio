import { defineConfig } from 'vite';
import { svelte, vitePreprocess } from '@sveltejs/vite-plugin-svelte';

const daemonHost = '127.0.0.1';
const daemonPort = '8080';
const httpScheme = 'http';
const wsScheme = 'ws';

export default defineConfig({
  base: './',
  plugins: [
    svelte({
      preprocess: vitePreprocess(),
    }),
  ],
  server: {
    host: daemonHost,
    port: 5173,
    proxy: {
      '/api': {
        target: `${httpScheme}://${daemonHost}:${daemonPort}`,
        changeOrigin: true,
      },
      '/ws': {
        target: `${wsScheme}://${daemonHost}:${daemonPort}`,
        ws: true,
        changeOrigin: true,
      },
    },
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: false,
  },
  test: {
    environment: 'node',
    include: ['src/**/*.test.ts'],
  },
});
