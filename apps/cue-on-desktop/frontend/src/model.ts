// View-model helpers: paging and button state only. All data rules live in Rust.
import type { LibraryQuery, SortKey } from './api';

export const ROW_H = 60;
const CHUNK = 50;
const LIMIT = 150;

export const initialQuery: LibraryQuery = { sort: 'title', descending: false, offset: 0, limit: LIMIT };

/** Window of rows to request for a scroll position; chunk-aligned so small scrolls reuse the fetch. */
export function windowFor(scrollTop: number, rowH = ROW_H): { offset: number; limit: number } {
  const first = Math.max(0, Math.floor(scrollTop / rowH));
  return { offset: Math.floor(first / CHUNK) * CHUNK, limit: LIMIT };
}

export const withFilter = (q: LibraryQuery, filter: string): LibraryQuery => ({
  ...q,
  filter,
  offset: 0,
});

/** Same key flips direction; a new key starts ascending. Both return to the top. */
export const toggleSort = (q: LibraryQuery, key: SortKey): LibraryQuery => ({
  ...q,
  sort: key,
  descending: q.sort === key && !q.descending,
  offset: 0,
});

export type Selection = ReadonlySet<string>;

export const toggleSelection = (sel: Selection, path: string): Selection => {
  const next = new Set(sel);
  if (!next.delete(path)) next.add(path);
  return next;
};

export const selectAll = (paths: string[]): Selection => new Set(paths);

/** A rescan can change which tracks exist, so earlier checks no longer mean anything. */
export const clearSelection = (): Selection => new Set();

/** Identifies what a preview covered; sorted so check order does not matter. */
export const previewKey = (strategy: string, sel: Selection) =>
  JSON.stringify([strategy, [...sel].sort()]);

/** Confirm is allowed only for the strategy and tracks that were previewed last. */
export const canConfirm = (strategy: string, sel: Selection, previewed: string | null, busy: boolean) =>
  strategy !== '' && sel.size > 0 && previewed === previewKey(strategy, sel) && !busy;

/** One line per loss kind for the export summary. */
export const lossLines = (lost: { kind: string; count: number }[]) =>
  lost.map((l) => `${l.count} ${l.kind}`);

/** Cue position as m:ss; the sub-second part is dropped. */
export const formatMicros = (micros: number) => {
  const seconds = Math.floor(micros / 1_000_000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
};
