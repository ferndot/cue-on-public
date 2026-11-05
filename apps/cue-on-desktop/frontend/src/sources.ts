// Music source folders to import from. Per-viewer only, so localStorage is fine.
const KEY = 'cue-on.sourceFolders';

export const readSources = (): string[] => {
  try {
    const parsed = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(parsed) ? parsed.filter((n): n is string => typeof n === 'string') : [];
  } catch {
    return [];
  }
};

export const saveSources = (folders: string[]): string[] => {
  try {
    localStorage.setItem(KEY, JSON.stringify(folders));
  } catch {
    // Storage can be blocked; the list still works for this session.
  }
  return folders;
};

export const addSource = (folders: string[], folder: string): string[] =>
  folders.includes(folder) ? folders : [...folders, folder];
