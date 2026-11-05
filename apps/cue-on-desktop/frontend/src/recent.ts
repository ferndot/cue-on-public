// Playlists opened most recently, shown in the sidebar. Per-viewer only, so localStorage is fine.
const KEY = 'cue-on.recentPlaylists';
const LIMIT = 3;

export const readRecent = (): string[] => {
  try {
    const parsed = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(parsed) ? parsed.filter((n): n is string => typeof n === 'string').slice(0, LIMIT) : [];
  } catch {
    return [];
  }
};

export const pushRecent = (name: string): string[] => {
  const next = [name, ...readRecent().filter((n) => n !== name)].slice(0, LIMIT);
  try {
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    // Storage can be blocked; the list still works for this session.
  }
  return next;
};

export const forgetRecent = (name: string): string[] => {
  const next = readRecent().filter((n) => n !== name);
  try {
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    // Same as above.
  }
  return next;
};
