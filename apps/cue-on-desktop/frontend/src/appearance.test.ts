import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ACCENTS, applyAppearance, loadAppearance, type Preferences } from './appearance';

const memoryStorage = (initial: Record<string, string> = {}) => {
  const data = { ...initial };
  return {
    getItem: (k: string) => data[k] ?? null,
    setItem: (k: string, v: string) => void (data[k] = v),
    data,
  };
};
const fakeRoot = () => {
  const props: Record<string, string> = {};
  return {
    dataset: {} as Record<string, string>,
    style: { zoom: '', setProperty: (k: string, v: string) => void (props[k] = v) },
    props,
  };
};
const matchMedia = (dark: boolean) => vi.fn(() => ({ matches: dark }));
const DEFAULTS: Preferences = {
  mode: 'dark',
  accent: 'Lime',
  density: 'Comfortable',
  textSize: 'M',
  reduceMotion: false,
  defaultStrategy: '',
};
const prefs = (over: Partial<Preferences>): Preferences => ({ ...DEFAULTS, ...over });

beforeEach(() => vi.stubGlobal('matchMedia', matchMedia(true)));
afterEach(() => vi.unstubAllGlobals());

describe('loadAppearance', () => {
  it('defaults when nothing is stored', () => {
    vi.stubGlobal('localStorage', memoryStorage());
    expect(loadAppearance()).toEqual(DEFAULTS);
  });

  it('returns the stored preferences over the defaults', () => {
    vi.stubGlobal('localStorage', memoryStorage({ 'cue-on.appearance': '{"mode":"light","accent":"Berry"}' }));
    expect(loadAppearance()).toEqual(prefs({ mode: 'light', accent: 'Berry' }));
  });

  it('falls back to the default for corrupt storage', () => {
    vi.stubGlobal('localStorage', memoryStorage({ 'cue-on.appearance': '{nope' }));
    expect(loadAppearance()).toEqual(DEFAULTS);
  });

  it('falls back to the default when storage throws', () => {
    vi.stubGlobal('localStorage', { getItem: () => { throw new Error('blocked'); } });
    expect(loadAppearance()).toEqual(DEFAULTS);
  });
});

describe('applyAppearance', () => {
  it('sets the theme and accent on the root element', () => {
    const root = fakeRoot();
    vi.stubGlobal('document', { documentElement: root });
    vi.stubGlobal('localStorage', memoryStorage());
    applyAppearance(prefs({ mode: 'light', accent: 'Ocean' }));
    expect(root.dataset.theme).toBe('light');
    expect(root.props['--accent']).toBe(ACCENTS.Ocean);
  });

  it('resolves auto to the system theme', () => {
    const root = fakeRoot();
    vi.stubGlobal('document', { documentElement: root });
    vi.stubGlobal('localStorage', memoryStorage());
    vi.stubGlobal('matchMedia', matchMedia(false));
    applyAppearance(prefs({ mode: 'auto' }));
    expect(root.dataset.theme).toBe('light');
  });

  it.each([['S', '0.9'], ['M', '1'], ['L', '1.15']] as const)('zooms text for size %s', (textSize, zoom) => {
    const root = fakeRoot();
    vi.stubGlobal('document', { documentElement: root });
    vi.stubGlobal('localStorage', memoryStorage());
    applyAppearance(prefs({ textSize }));
    expect(root.style.zoom).toBe(zoom);
  });

  it('marks reduced motion on the root element', () => {
    const root = fakeRoot();
    vi.stubGlobal('document', { documentElement: root });
    vi.stubGlobal('localStorage', memoryStorage());
    applyAppearance(prefs({ reduceMotion: true }));
    expect(root.dataset.motion).toBe('reduced');
  });

  it('persists the preferences', () => {
    const storage = memoryStorage();
    vi.stubGlobal('document', { documentElement: fakeRoot() });
    vi.stubGlobal('localStorage', storage);
    applyAppearance(prefs({ mode: 'dark', accent: 'Mono', density: 'Compact' }));
    expect(JSON.parse(storage.data['cue-on.appearance'])).toEqual(prefs({ mode: 'dark', accent: 'Mono', density: 'Compact' }));
  });

  it('still applies when storage throws', () => {
    const root = fakeRoot();
    vi.stubGlobal('document', { documentElement: root });
    vi.stubGlobal('localStorage', { setItem: () => { throw new Error('blocked'); } });
    applyAppearance(prefs({ mode: 'light' }));
    expect(root.dataset.theme).toBe('light');
  });
});
