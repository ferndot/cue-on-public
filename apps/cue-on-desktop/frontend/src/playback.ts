// Pure helpers for analysis progress, waveform drawing, seeking and the Space shortcut.
export interface AnalysisEvent { path: string; state: 'started' | 'done' | 'failed' }

/** Paths being analysed: added on "started", removed on "done" or "failed". */
export function applyProgress(active: ReadonlySet<string>, e: AnalysisEvent): ReadonlySet<string> {
  const next = new Set(active);
  if (e.state === 'started') next.add(e.path);
  else next.delete(e.path);
  return next;
}

/** Click position as a 0..1 fraction of the element width. */
export const seekFraction = (clientX: number, rect: { left: number; width: number }) =>
  rect.width > 0 ? Math.min(1, Math.max(0, (clientX - rect.left) / rect.width)) : 0;

/** SVG path of one vertical line per min/max pair; x is the pair index, y is -127..=127. */
export function peaksPath(peaks: readonly number[]): string {
  let d = '';
  for (let i = 0; i + 1 < peaks.length; i += 2) d += `M${i / 2} ${-peaks[i + 1]}V${-peaks[i]}`;
  return d;
}

/** Space must not toggle playback while the user types or presses a control. */
export const ignoresSpace = (el: { tagName?: string; isContentEditable?: boolean } | null) =>
  !!el && (!!el.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT', 'BUTTON'].includes(el.tagName ?? ''));
