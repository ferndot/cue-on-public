import { defineConfig } from '@playwright/test';

// Mocked Tauri command layer: runs against the Vite dev server, no desktop shell.
export default defineConfig({
  testDir: 'e2e',
  webServer: { command: 'npx vite', url: 'http://localhost:5173', reuseExistingServer: true },
  use: { baseURL: 'http://localhost:5173' },
  // Chromium matches WebView2 (Windows); WebKit matches WKWebView (macOS) and WebKitGTK (Linux).
  projects: [
    { name: 'chromium', use: { browserName: 'chromium' } },
    // Installed Edge, used when Playwright's Chromium download is unavailable.
    { name: 'edge', use: { browserName: 'chromium', channel: 'msedge' } },
    { name: 'webkit', use: { browserName: 'webkit' } },
  ],
});
