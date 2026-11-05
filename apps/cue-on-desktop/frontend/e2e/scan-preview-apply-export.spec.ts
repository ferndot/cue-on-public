import { expect, test } from '@playwright/test';

// Stand-in for the Rust command layer. Scanning "C:\music" discovers 3 tracks;
// "phrases-16" adds 4 cues to each track it is asked about.
const mockTauri = () => {
  const markers: Record<string, number> = {};
  const cues = [1, 2, 3, 4].map((slot) => ({ slot, micros: slot * 1_000_000 }));
  const report = (paths: string[]) => ({
    no_grid: 0,
    tracks: paths.map((path) => ({ path, title: path.slice(1, 2), add: cues, kept: [] })),
  });
  const all = () => Object.keys(markers).sort();
  const handlers: Record<string, (a: any) => unknown> = {
    'plugin:dialog|open': () => 'C:/music',
    scan_folder: () => {
      for (const p of ['/a.mp3', '/b.mp3', '/c.mp3']) markers[p] ??= 0;
      return { added: 3, unchanged: 0, skipped: [] };
    },
    list_library: () => ({
      total: all().length,
      rows: all().map((path) => ({ title: path.slice(1, 2), path, markers: markers[path], hidden: false, key: null, bpm: null, energy: null, genre: null })),
    }),
    list_strategies: () => ['phrases-16', 'phrases-8'],
    preview_apply: (a) => report(a.paths),
    apply_strategy: (a) => {
      for (const p of a.paths) markers[p] = 4;
      return report(a.paths);
    },
    list_playlists: () => [],
    missing_weights: () => [],
    set_window_icon: () => null,
    'plugin:event|listen': () => 0,
    watch_folder_changes: () => null,
    unwatch_folder: () => null,
    export_tracks_rekordbox_xml: () => ({ tracks: 1, markers: 4, lost: [{ kind: 'hot cue colour', count: 1 }] }),
  };
  (window as any).__TAURI_INTERNALS__ = {
    invoke: async (cmd: string, args: unknown) => handlers[cmd](args),
    transformCallback: () => 0,
  };
};

test('scan, pick one track, preview, apply and export', async ({ page }) => {
  await page.addInitScript(mockTauri);
  await page.goto('/');
  await expect(page.getByTestId('row')).toHaveCount(0);

  await page.goto('/#/settings/library');
  await page.getByRole('button', { name: 'Add folder' }).click();
  await expect(page.getByRole('list', { name: 'Music folders' })).toContainText('C:/music');
  await expect(page.getByRole('status')).toContainText('3 new tracks');
  await page.getByRole('link', { name: '← Library' }).click();
  await expect(page.getByTestId('row')).toHaveCount(3);

  await page.getByRole('checkbox', { name: 'Select b' }).check();
  await page.getByRole('link', { name: 'Auto-cue markers' }).click();
  await expect(page.getByTestId('preview')).toContainText('b: 4 to add');
  await expect(page.getByTestId('preview')).not.toContainText('a:');

  await page.getByRole('button', { name: 'Auto-cue 1 track' }).click();
  await expect(page.getByTestId('markers')).toHaveText(['0', '4', '0']);

  await page.getByRole('button', { name: /^Export/ }).click();
  await page.getByLabel('File').fill('C:\\music\\cue-on.xml');
  await page.getByLabel('Export selection').getByRole('button', { name: 'Export', exact: true }).click();
  await expect(page.getByTestId('export-report')).toContainText('hot cue colour');
});
