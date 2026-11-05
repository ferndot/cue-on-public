<script lang="ts">
  import type { LibraryPage, LibraryQuery, SortKey } from './api';
  import Icon from './Icon.svelte';
  import { trackHash } from './route';
  import PlayButton from './PlayButton.svelte';
  let { page, query, rowH, selected, analysing, ontoggle, onselectall, onsort, onscroll, onhide, ondelete, playlist, onremove }: {
    page: LibraryPage;
    rowH: number;
    query: LibraryQuery;
    selected: ReadonlySet<string>;
    analysing: ReadonlySet<string>;
    ontoggle: (path: string) => void;
    onselectall: () => void;
    onsort: (key: SortKey) => void;
    onscroll: (scrollTop: number) => void;
    onhide: (path: string, hidden: boolean) => void;
    ondelete: (path: string) => void;
    playlist?: string;
    onremove: (path: string) => void;
  } = $props();

  const NO_VALUE = '–';
  const arrow = (k: SortKey) => (query.sort !== k ? '' : query.descending ? ' ▼' : ' ▲');
  // One tick per marker, capped so the mini timeline stays legible.
  const ticks = (n: number) => Math.min(n, 12);
</script>

<div class="head row">
  <span></span>
  <input
    type="checkbox"
    aria-label="Select all"
    checked={page.total > 0 && selected.size === page.total}
    onchange={onselectall}
  />
  <span><button onclick={() => onsort('title')}>Track{arrow('title')}</button></span>
  <span>BPM</span>
  <span>Key</span>
  <span>Energy</span>
  <span>Genre</span>
  <span><button onclick={() => onsort('markers')}>Markers{arrow('markers')}</button></span>
  <span></span>
</div>
<div class="viewport" data-testid="viewport" onscroll={(e) => onscroll(e.currentTarget.scrollTop)}>
  <div style:height="{page.total * rowH}px">
    <div style:transform="translateY({query.offset * rowH}px)">
      {#each page.rows as r (r.path)}
        <div class="row" class:selected={selected.has(r.path)} class:hidden={r.hidden} style:height="{rowH}px" data-testid="row">
          <span class="ring"></span>
          <input
            type="checkbox"
            aria-label="Select {r.title ?? r.path}"
            checked={selected.has(r.path)}
            onchange={() => ontoggle(r.path)}
          />
          <span class="track">
            <span class="art" class:busy={analysing.has(r.path)} role={analysing.has(r.path) ? "progressbar" : undefined} aria-label={analysing.has(r.path) ? "Analysing" : undefined}><PlayButton path={r.path} label={r.title ?? r.path} /></span>
            <a class="names" href={trackHash(r.path)}>
              <span class="title">{r.title ?? ''}</span>
              <span class="path">{r.artist ?? r.path}</span>
            </a>
          </span>
          <span class="mono muted">{r.bpm === null ? NO_VALUE : r.bpm.toFixed(1)}</span>
          <span class="mono muted">{r.key ?? NO_VALUE}</span>
          <span class="mono muted">{r.energy ?? NO_VALUE}</span>
          <span class="muted genre">{r.genre ?? NO_VALUE}</span>
          <span class="markers">
            <span class="timeline" aria-hidden="true">
              {#each { length: ticks(r.markers) } as _}<i></i>{/each}
            </span>
            <span class="count mono" data-testid="markers">{r.markers}</span>
          </span>
          <span class="actions">
            <button aria-label="{r.hidden ? 'Unhide' : 'Hide'} {r.title ?? r.path}" title={r.hidden ? 'Unhide' : 'Hide'} onclick={() => onhide(r.path, !r.hidden)}><Icon name={r.hidden ? 'eye' : 'eye-off'} /></button>
            {#if playlist}
              <button aria-label="Remove {r.title ?? r.path} from {playlist}" title="Remove from {playlist}" onclick={() => onremove(r.path)}><Icon name="remove-playlist" /></button>
            {:else}
              <button class="del" aria-label="Delete {r.title ?? r.path}" title="Delete" onclick={() => ondelete(r.path)}><Icon name="trash" /></button>
            {/if}
          </span>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .viewport { flex: 1; min-height: 0; overflow-y: auto; }
  .row {
    display: grid; grid-template-columns: 16px 28px minmax(0, 1fr) 64px 56px 64px 110px 200px 120px; gap: 14px; align-items: center;
    padding: 0 18px; border-bottom: 1px solid var(--divider);
  }
  .row.hidden { opacity: 0.55; }
  .row.selected { background: var(--selected); }
  .head {
    height: 38px; font-size: 12px; font-weight: 700; letter-spacing: 1px; color: var(--muted);
    border-bottom: 1px solid var(--border);
  }
  .head button {
    background: none; border: 0; padding: 0; color: inherit; font: inherit;
    letter-spacing: inherit; text-transform: uppercase; cursor: pointer;
  }
  .head button:hover { color: var(--text); }
  .track { display: flex; align-items: center; gap: 14px; min-width: 0; }
  .art {
    position: relative; width: 40px; height: 40px; border-radius: 9px; flex-shrink: 0;
    background: linear-gradient(135deg, var(--violet), var(--pink)); overflow: hidden;
  }
  .names { min-width: 0; display: flex; flex-direction: column; color: inherit; text-decoration: none; }
  .names:hover .title { text-decoration: underline; }
  .title, .path { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .title { font-weight: 700; font-size: 15px; }
  .path { font-size: 13px; color: var(--muted); }
  .markers { display: flex; align-items: center; gap: 10px; }
  .timeline {
    flex: 1; height: 22px; border-radius: 6px; background: var(--track); display: flex;
    justify-content: space-evenly; padding: 0 4px; overflow: hidden;
  }
  .timeline i { width: 3px; border-radius: 2px; background: var(--green); }
  .actions { display: flex; gap: 6px; justify-content: flex-end; }
  .actions button { padding: 5px 9px; border-radius: 8px; border: 1px solid var(--border); background: transparent; color: var(--text); font-size: 12px; font-weight: 700; cursor: pointer; }
  .ring { display: grid; place-items: center; }
  .art.busy::after {
    content: ''; position: absolute; inset: 6px; border-radius: 50%; pointer-events: none;
    border: 3px solid rgb(0 0 0 / 30%); border-top-color: var(--lime); animation: spin 0.8s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
  .actions .del { color: var(--yellow); }
  .genre { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .muted { color: var(--muted); font-size: 13px; }
  .count { width: 24px; text-align: right; font-size: 13px; color: var(--muted); }
</style>
