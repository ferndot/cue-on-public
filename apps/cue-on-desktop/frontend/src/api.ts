// Typed wrappers over the Tauri commands. DTOs mirror apps/cue-on-desktop/src/{dto,library}.rs.
import type { AnalysisEvent } from './playback';
export type SortKey = 'title' | 'path' | 'markers';

export interface LibraryQuery {
  filter?: string;
  playlist?: string;
  show_hidden?: boolean;
  sort: SortKey;
  descending: boolean;
  offset: number;
  limit?: number;
}
export interface TrackRow {
  title: string | null; artist: string | null; path: string; markers: number; hidden: boolean;
  key: string | null; bpm: number | null; energy: number | null; genre: string | null;
}
export interface LibraryPage { total: number; rows: TrackRow[] }
export type { AnalysisEvent } from './playback';
export interface Cue { slot: number | null; micros: number }
export interface TrackApply { path: string; title: string | null; add: Cue[]; kept: Cue[] }
export interface ApplyReport { tracks: TrackApply[]; no_grid: number }
export interface ScanReport { added: number; unchanged: number; skipped: string[] }
export interface ExportReport { tracks: number; markers: number; lost: { kind: string; count: number }[] }

declare global {
  interface Window {
    __TAURI_INTERNALS__: {
      invoke(cmd: string, args?: Record<string, unknown>): Promise<unknown>;
      transformCallback(cb: (e: never) => void): number;
      convertFileSrc(path: string, protocol?: string): string;
    };
  }
}

// Tauri rejects with the Rust error string.
const call = <T>(cmd: string, args?: Record<string, unknown>) =>
  window.__TAURI_INTERNALS__.invoke(cmd, args) as Promise<T>;

export const listLibrary = (query: LibraryQuery) => call<LibraryPage>('list_library', { query });
export const listStrategies = () => call<string[]>('list_strategies');
export const previewApply = (strategy: string, paths: string[]) =>
  call<ApplyReport>('preview_apply', { strategy, paths });
export const applyStrategy = (strategy: string, paths: string[]) =>
  call<ApplyReport>('apply_strategy', { strategy, paths });
export const scanFolder = (folder: string) => call<ScanReport>('scan_folder', { folder });
// No limit: Rust returns every row matching the filter.
export const allPaths = async (filter?: string) =>
  (await listLibrary({ filter, sort: 'path', descending: false, offset: 0 })).rows.map((r) => r.path);
export const exportRekordboxXml = (path: string) => call<ExportReport>('export_rekordbox_xml', { path });
export const undoLastWrite = () => call<string>('undo_last_write');
export const setWindowIcon = (rgba: number[], width: number, height: number) =>
  call<void>('set_window_icon', { rgba, width, height });
export interface PlaylistSummary { name: string; tracks: number }
export interface MarkerInfo { kind: string; slot: number | null; start_micros: number; end_micros: number | null; label: string }
export interface TrackDetail { path: string; title: string | null; markers: MarkerInfo[] }

export const listPlaylists = () => call<PlaylistSummary[]>('list_playlists');
export const createPlaylist = (name: string) => call<void>('create_playlist', { name });
export const deletePlaylist = (name: string) => call<void>('delete_playlist', { name });
export const removeFromPlaylist = (name: string, paths: string[]) => call<void>('remove_from_playlist', { name, paths });
export const addToPlaylist =(name: string, paths: string[]) => call<void>('add_to_playlist', { name, paths });
export const getTrack = (path: string) => call<TrackDetail>('get_track', { path });
export const exportTracksRekordboxXml = (path: string, paths: string[]) =>
  call<ExportReport>('export_tracks_rekordbox_xml', { path, paths });
export const exportPlaylistsRekordboxXml = (path: string, names: string[]) =>
  call<ExportReport>('export_playlists_rekordbox_xml', { path, names });
// Native folder dialog; resolves to null when the user cancels.
export const pickFolder = () => call<string | null>('plugin:dialog|open', { options: { directory: true } });
export const watchFolder = (folder: string) => call<void>('watch_folder_changes', { folder });
export const unwatchFolder = (folder: string) => call<void>('unwatch_folder', { folder });
// Listens to a Tauri event without @tauri-apps/api: register a callback, then subscribe to it.
export const onFolderChanged = async (handler: (folder: string) => void) => {
  const internals = window.__TAURI_INTERNALS__;
  const id = internals.transformCallback((e: { payload: string }) => handler(e.payload));
  await call('plugin:event|listen', { event: 'folder-changed', target: { kind: 'Any' }, handler: id });
};
export const hideTracks = (paths: string[], hidden: boolean) => call<void>('hide_tracks', { paths, hidden });
// Moves the files to the system trash and removes the tracks from CueOn.
export const deleteTracks = (paths: string[]) => call<void>('delete_tracks', { paths });
// Min/max peak pairs scaled to -127..=127; empty until the track is analysed.
export const trackWaveform = (path: string) => call<number[]>('track_waveform', { path });
export const onAnalysisProgress = async (handler: (e: AnalysisEvent) => void) => {
  const id = window.__TAURI_INTERNALS__.transformCallback((e: { payload: AnalysisEvent }) => handler(e.payload));
  await call('plugin:event|listen', { event: 'analysis-progress', target: { kind: 'Any' }, handler: id });
};

// Analysis weights (ADR-0020): names still missing, a background download, and its progress.
export interface WeightProgress { file: string; received: number; total: number | null }
export const missingWeights = () => call<string[]>('missing_weights');
export const downloadWeights = () => call<void>('download_weights');
export const onWeightEvent = async <T>(event: string, handler: (payload: T) => void) => {
  const id = window.__TAURI_INTERNALS__.transformCallback((e: { payload: T }) => handler(e.payload));
  await call('plugin:event|listen', { event, target: { kind: 'Any' }, handler: id });
};
export const reanalyseTracks = (paths: string[]) => call<void>('reanalyse_tracks', { paths });
export interface QueueProgress { running: boolean; done: number; total: number }
