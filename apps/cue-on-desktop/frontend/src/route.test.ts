import { afterEach, describe, expect, it, vi } from 'vitest';
import { readRoute, readSettingsPage } from './route';

const atHash = (hash: string) => vi.stubGlobal('location', { hash });

afterEach(() => vi.unstubAllGlobals());

describe('readRoute', () => {
  it.each(['', '#/', '#/nowhere'])('returns library for %j', (hash) => {
    atHash(hash);
    expect(readRoute()).toBe('library');
  });

  it.each(['cueit', 'track', 'settings'] as const)('parses #/%s', (route) => {
    atHash(`#/${route}`);
    expect(readRoute()).toBe(route);
  });

  it('keeps settings open on a sub-page', () => {
    atHash('#/settings/backups');
    expect(readRoute()).toBe('settings');
  });
});

describe('readSettingsPage', () => {
  it('defaults to appearance when no page is given', () => {
    atHash('#/settings');
    expect(readSettingsPage()).toBe('appearance');
  });

  it('parses a named page', () => {
    atHash('#/settings/auto-cue');
    expect(readSettingsPage()).toBe('auto-cue');
  });

  it('falls back to appearance for an unknown page', () => {
    atHash('#/settings/nowhere');
    expect(readSettingsPage()).toBe('appearance');
  });
});
