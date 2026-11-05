export type Mode = 'light' | 'dark' | 'auto';
export type Accent = 'Lime' | 'Citrus' | 'Berry' | 'Ocean' | 'Mono';
export type Density = 'Comfortable' | 'Compact';
export type TextSize = 'S' | 'M' | 'L';

/** Everything the Settings screen stores, kept under one key. */
export interface Preferences {
  mode: Mode;
  accent: Accent;
  density: Density;
  textSize: TextSize;
  reduceMotion: boolean;
  defaultStrategy: string;
}

export const ACCENTS: Record<Accent, string> = {
  Lime: '#C6FF3D',
  Citrus: '#FF8A1F',
  Berry: '#FF5C93',
  Ocean: '#45C8F5',
  Mono: '#F4F1FA',
};

const ZOOM: Record<TextSize, number> = { S: 0.9, M: 1, L: 1.15 };
const KEY = 'cue-on.appearance';
const DEFAULT: Preferences = {
  mode: 'dark',
  accent: 'Lime',
  density: 'Comfortable',
  textSize: 'M',
  reduceMotion: false,
  defaultStrategy: '',
};

export function loadAppearance(): Preferences {
  try {
    return { ...DEFAULT, ...JSON.parse(localStorage.getItem(KEY) ?? '{}') };
  } catch {
    return DEFAULT;
  }
}

/** Applies the preferences and returns whether the resolved theme is dark. */
export function applyAppearance(a: Preferences): boolean {
  const dark = a.mode === 'auto' ? matchMedia('(prefers-color-scheme: dark)').matches : a.mode === 'dark';
  const root = document.documentElement;
  root.dataset.theme = dark ? 'dark' : 'light';
  root.dataset.motion = a.reduceMotion ? 'reduced' : '';
  root.style.setProperty('--accent', ACCENTS[a.accent]);
  root.style.zoom = String(ZOOM[a.textSize]);
  try {
    localStorage.setItem(KEY, JSON.stringify(a));
  } catch {
    // storage can be blocked; the preferences still apply for this session
  }
  return dark;
}
