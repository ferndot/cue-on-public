<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import * as api from './api';
  import Sidebar from './Sidebar.svelte';
  import TitleBar from './TitleBar.svelte';
  import SelectionBar from './SelectionBar.svelte';
  import LibraryTable from './LibraryTable.svelte';
  import AutoCueDialog from './views/AutoCueDialog.svelte';
  import TrackView from './views/TrackView.svelte';
  import Toast from './Toast.svelte';
  import PlaylistsView from './views/PlaylistsView.svelte';
  import { forgetRecent, pushRecent, readRecent } from './recent';
  import ExportDialog from './ExportDialog.svelte';
  import WeightsDialog from './WeightsDialog.svelte';
  import DeleteDialog from './DeleteDialog.svelte';
  import SettingsView from './views/SettingsView.svelte';
  import SettingsNav from './SettingsNav.svelte';
  import { applyAppearance, loadAppearance } from './appearance';
  import { syncWindowIcon } from './icon';
import { addSource, readSources, saveSources } from './sources';
  import { readRoute, readSettingsPage, readTrackPath } from './route';
  import { applyProgress, ignoresSpace } from './playback';
  import { player, toggle } from './player.svelte';
  import {
    canConfirm, clearSelection, initialQuery, lossLines, previewKey, selectAll, toggleSelection,
    toggleSort, windowFor, withFilter,
  } from './model';

  let query = $state(initialQuery);
  let page = $state<api.LibraryPage>({ total: 0, rows: [] });
  let strategies = $state<string[]>([]);
  let selected = $state('');
  let previewed = $state<string | null>(null);
  let preview = $state<api.ApplyReport | null>(null);
  let sources = $state(readSources());
  let selection = $state<ReadonlySet<string>>(clearSelection());
  let analysing = $state<ReadonlySet<string>>(new Set());
  // Queue totals from the worker. The status area lists each task that has work in progress.
  let queue = $state({ running: false, done: 0, total: 0 });
  // Auto-cue run in progress: its tracks show the busy ring and it is listed in the status area.
  let cueing = $state<{ done: number; total: number; paths: ReadonlySet<string> } | null>(null);
  const tasks = $derived([
    ...(queue.running ? [{ label: 'Analyzing tracks', done: queue.done, total: queue.total }] : []),
    ...(cueing ? [{ label: 'Auto-cue', done: cueing.done, total: cueing.total }] : []),
  ]);
  const busyPaths = $derived(cueing ? new Set([...analysing, ...cueing.paths]) : analysing);
  let exportOpen = $state(false);
  let playlistExportOpen = $state(false);
  // Analysis weights (ADR-0020): offered once per launch, then noted in the library.
  let weightsMissing = $state<string[]>([]);
  let weightsDismissed = $state(false);
  let weightProgress = $state<api.WeightProgress | null>(null);
  let weightsError = $state<string | null>(null);
  let weightsDownloading = $state(false);
  const startWeights = () => {
    weightsError = null;
    weightsDownloading = true;
    api.downloadWeights().catch((e) => {
      weightsError = String(e);
      weightsDownloading = false;
    });
  };
  let deleting = $state<string[] | null>(null);
  let exported = $state<api.ExportReport | null>(null);
  let status = $state('');
  let busy = $state(false);
  let seq = 0;
  let route = $state(readRoute());
  let settingsPage = $state(readSettingsPage());
  let trackPath = $state(readTrackPath());
  let playlists = $state<api.PlaylistSummary[]>([]);
  let recent = $state<string[]>(readRecent());
  let appearance = $state(loadAppearance());
  const rowH = $derived(appearance.density === 'Compact' ? 48 : 60);

  const applyPrefs = () => void syncWindowIcon(applyAppearance($state.snapshot(appearance)), appearance.accent);
  $effect(() => {
    applyPrefs();
  });
  $effect(() => {
    const onHash = () => {
      route = readRoute();
      settingsPage = readSettingsPage();
      trackPath = readTrackPath();
    };
    const system = matchMedia('(prefers-color-scheme: dark)');
    const onSystem = applyPrefs;
    addEventListener('hashchange', onHash);
    system.addEventListener('change', onSystem);
    return () => {
      removeEventListener('hashchange', onHash);
      system.removeEventListener('change', onSystem);
    };
  });
  $effect(() => {
    if (route === 'cueit' && untrack(() => selection.size > 0 && !!selected)) untrack(() => run(previewSelection));
  });

  // Status lines fade after a few seconds so an old message does not sit in the footer.
  $effect(() => {
    if (!status) return;
    const timer = setTimeout(() => (status = ''), 4000);
    return () => clearTimeout(timer);
  });

  async function refresh() {
    const mine = ++seq;
    const p = await api.listLibrary($state.snapshot(query));
    if (mine === seq) page = p; // drop out-of-order replies
  }

  // Runs a command, shows its error string, and keeps the buttons locked meanwhile.
  async function run(task: () => Promise<void>) {
    busy = true;
    status = '';
    try {
      await task();
    } catch (e) {
      status = String(e);
    } finally {
      busy = false;
    }
  }

  const setQuery = (q: typeof query) => { query = q; run(refresh); };
  // Opening a playlist from anywhere shows it in the library and remembers it as recent.
  const openPlaylist = (name: string | null) => {
    if (name) {
      recent = pushRecent(name);
      if (route !== 'library') location.hash = '#/';
    }
    setQuery({ ...query, playlist: name ?? undefined, offset: 0 });
  };
  // Search is global: typing from any view shows the library with the matches.
  const onSearch = (text: string) => {
    if (route !== 'library') location.hash = '#/';
    setQuery({ ...withFilter(query, text), playlist: undefined });
  };
  const needle = $derived((query.filter ?? '').trim().toLowerCase());
  const matchingPlaylists = $derived(needle ? playlists.filter((p) => p.name.toLowerCase().includes(needle)) : []);

  const loadPlaylists = async () => { playlists = await api.listPlaylists(); };

  onMount(() => run(async () => {
    strategies = await api.listStrategies();
    selected = strategies.includes(appearance.defaultStrategy) ? appearance.defaultStrategy : (strategies[0] ?? '');
    await api.onFolderChanged(onFolderChanged);
    await api.onAnalysisProgress(onAnalysis);
    await api.onWeightEvent<api.QueueProgress>("analysis-queue", (q) => (queue = q));
    await api.onWeightEvent<{ path: string; done: number; total: number }>('autocue-progress', (p) => {
      if (cueing) cueing = { ...cueing, done: p.done, total: p.total };
    });
    weightsMissing = await api.missingWeights();
    await api.onWeightEvent<api.WeightProgress>('weights-progress', (p) => (weightProgress = p));
    await api.onWeightEvent<string>('weights-failed', (e) => {
      weightsError = e;
      weightsDownloading = false;
    });
    await api.onWeightEvent<null>('weights-ready', () => {
      weightsMissing = [];
      weightsDownloading = false;
    });
    sources.forEach(watch);
    await syncSources();
    await Promise.all([refresh(), loadPlaylists()]);
  }));

  const onCreatePlaylist = (name: string) => run(async () => {
    await api.createPlaylist(name);
    await loadPlaylists();
    status = `Created playlist ${name}`;
  });
  const onDeletePlaylist = (name: string) => run(async () => {
    await api.deletePlaylist(name);
    await loadPlaylists();
    if (query.playlist === name) setQuery({ ...query, playlist: undefined, offset: 0 });
    recent = forgetRecent(name);
    status = `Deleted playlist ${name}`;
  });
  const onExportPlaylists = (path: string, names: string[]) => run(async () => {
    const r = await api.exportPlaylistsRekordboxXml(path, names);
    status = `Exported ${names.length} playlists: ${r.markers} markers, ${r.tracks} tracks`;
  });
  const onAddToPlaylist =(name: string) => run(async () => {
    const paths = [...selection];
    await api.addToPlaylist(name, paths);
    await loadPlaylists();
    status = `Added ${paths.length} tracks to ${name}`;
  });

  // Re-reads every source folder; known tracks are kept, so this is safe to repeat.
  const syncSources = async () => {
    let added = 0;
    for (const folder of sources) added += (await api.scanFolder(folder)).added;
    if (added) {
      selection = clearSelection();
      preview = null;
      previewed = null;
      status = `${added} new tracks found`;
    }
  };
  // A watch can fail (folder gone); the folder still syncs on startup, so ignore it here.
  const watch = (folder: string) => api.watchFolder(folder).catch(() => {});
  let resync: ReturnType<typeof setTimeout> | undefined;
  // Copies and tag edits fire bursts of events; wait for them to settle.
  const onFolderChanged = () => {
    clearTimeout(resync);
    resync = setTimeout(() => run(async () => { await syncSources(); await refresh(); }), 500);
  };
  let reload: ReturnType<typeof setTimeout> | undefined;
  // A finished analysis fills BPM, key and energy; refresh once the burst settles.
  const onAnalysis = (e: api.AnalysisEvent) => {
    analysing = applyProgress(analysing, e);
    if (e.state === "done") {
      clearTimeout(reload);
      reload = setTimeout(() => refresh().catch(() => {}), 500);
    }
  };
  // Space plays or pauses the open track, else the one selected track, else the loaded one.
  const onKey = (e: KeyboardEvent) => {
    if (e.key !== ' ' || ignoresSpace(e.target as HTMLElement | null)) return;
    const path = route === 'track' ? trackPath : selection.size === 1 ? [...selection][0] : player.path;
    if (!path) return;
    e.preventDefault();
    toggle(path);
  };
  const removeSource = (folder: string) => {
    sources = saveSources(sources.filter((s) => s !== folder));
    api.unwatchFolder(folder).catch(() => {});
  };
  const onAddSource = () => run(async () => {
    const picked = await api.pickFolder();
    if (!picked) return;
    sources = saveSources(addSource(sources, picked));
    await watch(picked);
    await syncSources();
    await refresh();
  });
  const onSelectAll = () => run(async () => {
    selection = selection.size === page.total ? clearSelection() : selectAll(await api.allPaths(query.filter));
  });
  const previewSelection = async () => {
    preview = await api.previewApply(selected, [...selection]);
    previewed = previewKey(selected, selection);
  };
  const onPick = (strategy: string) => {
    selected = strategy;
    run(previewSelection);
  };
  const onConfirm = () => run(async () => {
    const paths = [...selection];
    cueing = { done: 0, total: paths.length, paths: new Set(paths) };
    let done;
    try {
      done = await api.applyStrategy(selected, paths);
    } finally {
      cueing = null;
    }
    status = `Applied to ${done.tracks.length} tracks`;
    preview = null;
    previewed = null;
    location.hash = '#/';
    await refresh();
  });
  const afterChange = async (paths: string[], message: string) => {
    selection = new Set([...selection].filter((p) => !paths.includes(p)));
    await Promise.all([refresh(), loadPlaylists()]);
    status = message;
  };
  const onRemoveFromPlaylist = (only?: string) => run(async () => {
    const name = query.playlist!;
    const paths = only ? [only] : [...selection];
    await api.removeFromPlaylist(name, paths);
    selection = clearSelection();
    await Promise.all([refresh(), loadPlaylists()]);
    status = `Removed ${paths.length} tracks from ${name}`;
  });
  const onHide = (paths: string[], hidden: boolean) => run(async () => {
    await api.hideTracks(paths, hidden);
    await afterChange(paths, `${hidden ? 'Hid' : 'Unhid'} ${paths.length} tracks`);
  });
  const onDelete = (paths: string[]) => run(async () => {
    deleting = null;
    await api.deleteTracks(paths);
    await afterChange(paths, `Moved ${paths.length} files to the Recycle Bin / Trash`);
  });
  const onReanalyse = () => run(async () => {
    const paths = [...selection];
    await api.reanalyseTracks(paths);
    status = `Re-analysing ${paths.length} ${paths.length === 1 ? 'track' : 'tracks'}`;
  });
  const onExport = (path: string, paths: string[]) => run(async () => { exported = await api.exportTracksRekordboxXml(path, paths); });
  const onUndo = () => run(async () => {
    status = `Restored backup ${await api.undoLastWrite()}`;
    await refresh();
  });
</script>

<svelte:window onkeydown={onKey} />

<div class="app">
  {#if route === 'settings'}<SettingsNav page={settingsPage} />{:else}<Sidebar total={page.total} {route} {playlists} {recent} openPlaylist={route === 'library' ? query.playlist : undefined} onopen={openPlaylist} tasks={tasks} />{/if}

  <main>
    {#if route !== 'settings'}
      <TitleBar query={query.filter ?? ""} onsearch={onSearch} matches={matchingPlaylists} tracks={page.rows.slice(0, 6)} onpick={openPlaylist} />
    {/if}
    <div class="page" class:flush={route === 'settings'}>
    {#if route === 'playlists'}
      <PlaylistsView {playlists} onopen={openPlaylist} oncreate={onCreatePlaylist} ondelete={onDeletePlaylist} onexport={onExportPlaylists} />
    {:else if route === 'track'}
      <TrackView path={trackPath} />
    {:else if route === 'settings'}
      <SettingsView
        {sources}
        page={settingsPage}
        {appearance}
        {strategies}
        {busy}
        onchange={(a) => (appearance = a)}
        onadd={onAddSource}
        onremove={removeSource}
        onundo={onUndo}
      />
    {:else}
      <div class="title-row">
        <h1>{query.playlist ?? 'Library'}</h1>
        <span class="count" data-testid="total">{page.total} tracks</span>
        <label class="showhidden"><input type="checkbox" checked={!!query.show_hidden} onchange={(e) => setQuery({ ...query, show_hidden: e.currentTarget.checked, offset: 0 })} /> Show hidden</label>
        {#if query.playlist}<button class="export" onclick={() => (playlistExportOpen = true)} disabled={busy || page.total === 0}>Export playlist</button>{/if}
      </div>

      {#if weightsMissing.length}
        <p class="weights-note" role="status">BPM is unavailable until the analysis models are installed.</p>
      {/if}
      <div class="table">
        <LibraryTable
          {page}
          {query}
          {rowH}
          selected={selection}
          analysing={busyPaths}
          ontoggle={(p) => (selection = toggleSelection(selection, p))}
          onselectall={onSelectAll}
          onsort={(k) => setQuery(toggleSort(query, k))}
          onhide={(p, hidden) => onHide([p], hidden)}
          ondelete={(p) => (deleting = [p])}
          playlist={query.playlist}
          onremove={(p) => onRemoveFromPlaylist(p)}
          onscroll={(top) => {
            const w = windowFor(top, rowH);
            if (w.offset !== query.offset) setQuery({ ...query, ...w });
          }}
        />
        {#if selection.size > 0}
          <SelectionBar onreanalyse={onReanalyse} count={selection.size} playlists={playlists.map((p) => p.name)} recent={recent} playlist={query.playlist} onremove={onRemoveFromPlaylist} onadd={onAddToPlaylist} onhide={() => onHide([...selection], true)} ondelete={() => (deleting = [...selection])} onexport={() => (exportOpen = true)} />
        {/if}
      </div>

      <footer>
        {#if exported}
          <div class="report" aria-label="Export report" data-testid="export-report">
            Wrote <span class="mono">{exported.markers}</span> markers for <span class="mono">{exported.tracks}</span> tracks.
            {#each lossLines(exported.lost) as line}<div class="warn">Not representable: {line}</div>{/each}
          </div>
        {/if}
      {#if weightsMissing.length && !weightsDismissed}
        <WeightsDialog progress={weightProgress} error={weightsError} downloading={weightsDownloading} onclose={() => (weightsDismissed = true)} ondownload={startWeights} />
      {/if}
      {#if deleting}
        <DeleteDialog paths={deleting} onclose={() => (deleting = null)} onconfirm={() => onDelete(deleting!)} />
      {/if}
      {#if exportOpen}
        <ExportDialog
          title="Export selection"
          summary="{selection.size} selected {selection.size === 1 ? 'track' : 'tracks'}"
          onclose={() => (exportOpen = false)}
          onexport={(path) => { exportOpen = false; onExport(path, [...selection]); }}
        />
      {/if}
      {#if playlistExportOpen && query.playlist}
        <ExportDialog
          title="Export playlist"
          summary="{query.playlist}"
          onclose={() => (playlistExportOpen = false)}
          onexport={(path) => { playlistExportOpen = false; onExportPlaylists(path, [query.playlist!]); }}
        />
      {/if}
      </footer>

      {#if route === 'cueit'}
        <AutoCueDialog
          {strategies}
          {selected}
          {preview}
          count={selection.size}
          canApply={canConfirm(selected, selection, previewed, busy)}
          onpick={onPick}
          onapply={onConfirm}
        />
      {/if}
    {/if}
    </div>
  </main>
  <Toast message={status} ondismiss={() => (status = '')} />
</div>

<style>
  .app { display: flex; height: 100%; }
  main { position: relative; flex: 1; min-width: 0; display: flex; flex-direction: column; overflow: auto; }
  .page { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 14px; padding: 18px 28px 14px; }
  .page.flush { padding: 0; }
  .title-row { display: flex; align-items: center; gap: 12px; }
  .showhidden { display: flex; align-items: center; gap: 6px; font-size: 14px; color: var(--muted); margin-left: auto; }
  .export { padding: 10px 16px; border-radius: var(--r-control); border: 1px solid var(--border); background: transparent; color: var(--text); font-weight: 700; cursor: pointer; }
  .export:hover:not(:disabled) { background: var(--selected); }
  .export:disabled { opacity: 0.5; cursor: not-allowed; }
  .weights-note { margin: 0; font-size: 14px; color: var(--muted); }
  h1 { margin: 0; font: 800 30px var(--font-head); letter-spacing: -0.6px; }
  .count { font-size: 15px; color: var(--muted); }
  .table {
    position: relative; flex: 1; min-height: 160px; display: flex; flex-direction: column; overflow: hidden;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-panel);
  }
  footer { display: flex; flex-direction: column; gap: 8px; }
  .row { display: flex; gap: 10px; align-items: center; }
  .row > input { flex: 1; min-width: 0; }
  .report { font-size: 14px; color: var(--secondary); display: flex; flex-direction: column; gap: 2px; }
  .warn { color: var(--yellow); }
</style>
