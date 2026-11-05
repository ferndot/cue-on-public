export type Route = 'library' | 'cueit' | 'track' | 'playlists' | 'settings';
export const SETTINGS_PAGES = ['general', 'library', 'auto-cue', 'appearance', 'backups', 'shortcuts', 'about'] as const;
export type SettingsPage = (typeof SETTINGS_PAGES)[number];

const ROUTES: readonly Route[] = ['cueit', 'track', 'playlists', 'settings'];

// Hashes look like #/settings/appearance, so segment 1 is the view and segment 2 the settings page.
const segments = () => location.hash.split('/');

export const readRoute = (): Route => ROUTES.find((r) => r === segments()[1]) ?? 'library';

export const readSettingsPage = (): SettingsPage =>
  SETTINGS_PAGES.find((p) => p === segments()[2]) ?? 'appearance';

// #/track/<encoded path>: the path is encoded so its slashes stay inside one segment.
export const readTrackPath = (): string => {
  const raw = segments()[2] ?? '';
  try {
    return decodeURIComponent(raw);
  } catch {
    return '';
  }
};
export const trackHash = (path: string) => `#/track/${encodeURIComponent(path)}`;
