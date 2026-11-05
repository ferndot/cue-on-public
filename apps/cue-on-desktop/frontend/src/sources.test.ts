import { describe, expect, it } from 'vitest';
import { addSource } from './sources';

describe('addSource', () => {
  it('appends a new folder', () => {
    expect(addSource(['C:\a'], 'C:\b')).toEqual(['C:\a', 'C:\b']);
  });

  it('ignores a folder already listed', () => {
    expect(addSource(['C:\a'], 'C:\a')).toEqual(['C:\a']);
  });
});
