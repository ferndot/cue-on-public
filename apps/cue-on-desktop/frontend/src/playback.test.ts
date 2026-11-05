import { describe, expect, it } from 'vitest';
import { applyProgress, ignoresSpace, peaksPath, seekFraction } from './playback';

describe('playback helpers', () => {
  it('tracks started tracks until done or failed', () => {
    let s = applyProgress(new Set(), { path: '/a', state: 'started' });
    expect(s.has('/a')).toBe(true);
    s = applyProgress(s, { path: '/a', state: 'done' });
    expect(s.size).toBe(0);
    s = applyProgress(applyProgress(s, { path: '/b', state: 'started' }), { path: '/b', state: 'failed' });
    expect(s.size).toBe(0);
  });
  it('turns a click into a clamped fraction', () => {
    const rect = { left: 100, width: 200 };
    expect(seekFraction(200, rect)).toBe(0.5);
    expect(seekFraction(50, rect)).toBe(0);
    expect(seekFraction(900, rect)).toBe(1);
    expect(seekFraction(5, { left: 0, width: 0 })).toBe(0);
  });
  it('draws one line per min/max pair', () => {
    expect(peaksPath([-10, 20, -5, 5])).toBe('M0 -20V10M1 -5V5');
  });
  it('ignores Space in inputs and buttons only', () => {
    expect(ignoresSpace({ tagName: 'INPUT' })).toBe(true);
    expect(ignoresSpace({ tagName: 'DIV', isContentEditable: true })).toBe(true);
    expect(ignoresSpace({ tagName: 'DIV' })).toBe(false);
    expect(ignoresSpace(null)).toBe(false);
  });
});
