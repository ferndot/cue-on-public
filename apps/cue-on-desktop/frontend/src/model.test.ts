import { describe, expect, it } from 'vitest';
import {
  ROW_H,
  canConfirm,
  clearSelection,
  formatMicros,
  initialQuery,
  lossLines,
  previewKey,
  selectAll,
  toggleSelection,
  toggleSort,
  windowFor,
  withFilter,
} from './model';

describe('windowFor', () => {
  it('starts at the first row when the table is not scrolled', () => {
    expect(windowFor(0)).toEqual({ offset: 0, limit: 150 });
  });

  it('keeps the same offset while scrolling inside one chunk', () => {
    expect(windowFor(10 * ROW_H)).toEqual(windowFor(40 * ROW_H));
  });

  it('moves to the next chunk after scrolling past it', () => {
    expect(windowFor(120 * ROW_H).offset).toBe(100);
  });

  it('clamps a negative scroll position to the top', () => {
    expect(windowFor(-500).offset).toBe(0);
  });
});

describe('query changes', () => {
  const scrolled = { ...initialQuery, offset: 300 };

  it('returns to the top when the filter changes', () => {
    expect(withFilter(scrolled, 'abba').offset).toBe(0);
  });

  it('sorts descending when the same column is chosen twice', () => {
    const twice = toggleSort(toggleSort(initialQuery, 'markers'), 'markers');
    expect(twice).toMatchObject({ sort: 'markers', descending: true });
  });

  it('sorts ascending when a different column is chosen', () => {
    const q = toggleSort({ ...initialQuery, descending: true }, 'path');
    expect(q).toMatchObject({ sort: 'path', descending: false });
  });

  it('returns to the top when the sort changes', () => {
    expect(toggleSort(scrolled, 'path').offset).toBe(0);
  });
});

describe('selection', () => {
  it('checks an unchecked track on toggle', () => {
    expect(toggleSelection(new Set(), 'a.mp3').has('a.mp3')).toBe(true);
  });

  it('unchecks a checked track on toggle', () => {
    expect(toggleSelection(new Set(['a.mp3']), 'a.mp3').size).toBe(0);
  });

  it('leaves the previous selection untouched on toggle', () => {
    const before = new Set(['a.mp3']);
    toggleSelection(before, 'b.mp3');
    expect([...before]).toEqual(['a.mp3']);
  });

  it('checks every given path on select all', () => {
    expect([...selectAll(['a.mp3', 'b.mp3'])]).toEqual(['a.mp3', 'b.mp3']);
  });

  it('is empty after a rescan clears it', () => {
    expect(clearSelection().size).toBe(0);
  });
});

describe('canConfirm', () => {
  const one = new Set(['a.mp3']);
  const key = previewKey('phrases-16', one);

  it('is disabled before any preview', () => {
    expect(canConfirm('phrases-16', one, null, false)).toBe(false);
  });

  it('is enabled after previewing the same strategy and selection', () => {
    expect(canConfirm('phrases-16', one, key, false)).toBe(true);
  });

  it('is disabled when the strategy changed after the preview', () => {
    expect(canConfirm('phrases-8', one, key, false)).toBe(false);
  });

  it('is disabled when a track was added to the selection after the preview', () => {
    expect(canConfirm('phrases-16', new Set(['a.mp3', 'b.mp3']), key, false)).toBe(false);
  });

  it('ignores the order in which tracks were checked', () => {
    const ab = previewKey('phrases-16', new Set(['a.mp3', 'b.mp3']));
    expect(canConfirm('phrases-16', new Set(['b.mp3', 'a.mp3']), ab, false)).toBe(true);
  });

  it('is disabled with nothing selected', () => {
    const none = new Set<string>();
    expect(canConfirm('phrases-16', none, previewKey('phrases-16', none), false)).toBe(false);
  });

  it('is disabled while a command is running', () => {
    expect(canConfirm('phrases-16', one, key, true)).toBe(false);
  });
});

describe('lossLines', () => {
  it('formats each loss as count and kind', () => {
    expect(lossLines([{ kind: 'hot cue colour', count: 3 }])).toEqual(['3 hot cue colour']);
  });
});

describe('formatMicros', () => {
  it('formats whole minutes and seconds as m:ss', () => {
    expect(formatMicros(65_000_000)).toBe('1:05');
  });

  it('formats zero as 0:00', () => {
    expect(formatMicros(0)).toBe('0:00');
  });

  it('drops the sub-second part', () => {
    expect(formatMicros(59_999_999)).toBe('0:59');
  });
});
