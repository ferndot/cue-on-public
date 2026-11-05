import { describe, expect, it } from 'vitest';
import { iconColors } from './icon';
import { ACCENTS } from './appearance';

describe('iconColors', () => {
  it('uses the accent plate on dark', () => {
    expect(iconColors(true, 'Ocean')).toEqual({ plate: ACCENTS.Ocean, mark: '#121019' });
  });

  it('inverts the plate on light', () => {
    expect(iconColors(false, 'Ocean')).toEqual({ plate: '#121019', mark: ACCENTS.Ocean });
  });
});
