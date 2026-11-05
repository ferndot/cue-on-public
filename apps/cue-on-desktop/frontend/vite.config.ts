import { defineConfig } from 'vitest/config';
import { svelte, vitePreprocess } from '@sveltejs/vite-plugin-svelte';

// tauri.conf.json serves ./frontend/build.
export default defineConfig({
  plugins: [svelte({ preprocess: vitePreprocess() })],
  build: { outDir: 'build', emptyOutDir: true, target: 'esnext' },
  server: { port: 5173, strictPort: true },
  test: { include: ['src/**/*.test.ts'] },
});
