<script lang="ts">
  import type { PlaylistSummary, TrackRow } from './api';
  import { trackHash } from './route';
  // Custom window chrome: the native frame is off, so the bar drags the window and holds the controls.
  let { query, onsearch, matches, tracks, onpick }: {
    query: string;
    onsearch: (text: string) => void;
    matches: PlaylistSummary[];
    tracks: TrackRow[];
    onpick: (name: string) => void;
  } = $props();
  const command = (name: string) => window.__TAURI_INTERNALS__.invoke(name);

  let focused = $state(false);
  const open = $derived(focused && (matches.length > 0 || tracks.length > 0));
  const pick = (name: string) => {
    focused = false;
    onpick(name);
  };
  const openTrack = (path: string) => {
    focused = false;
    location.hash = trackHash(path);
  };
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="search-wrap">
    <label class="search">
      <svg width="16" height="16" viewBox="0 0 18 18" aria-hidden="true">
        <circle cx="8" cy="8" r="5.5" stroke="currentColor" stroke-width="2" fill="none" />
        <path d="M12.5 12.5L16 16" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
      </svg>
      <input
        type="search"
        placeholder="Search tracks and playlists"
        aria-label="Search tracks and playlists"
        value={query}
        oninput={(e) => onsearch(e.currentTarget.value)}
        onfocus={() => (focused = true)}
        onblur={() => (focused = false)}
        onkeydown={(e) => e.key === 'Escape' && (focused = false)}
      />
    </label>
    {#if open}
      <ul class="dropdown" aria-label="Search results">
        <!-- mousedown keeps focus in the input until the click lands -->
        {#each matches as p}
          <li>
            <button onmousedown={(e) => e.preventDefault()} onclick={() => pick(p.name)}>
              <span class="kind">Playlist</span>
              <span class="name">{p.name}</span>
              <span class="mono">{p.tracks}</span>
            </button>
          </li>
        {/each}
        {#each tracks as t}
          <li>
            <button onmousedown={(e) => e.preventDefault()} onclick={() => openTrack(t.path)}>
              <span class="kind">Track</span>
              <span class="name">{t.title ?? t.path}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
  <button aria-label="Minimize" onclick={() => command('plugin:window|minimize')}>
    <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="M0 5h10" stroke="currentColor" /></svg>
  </button>
  <button aria-label="Maximize" onclick={() => command('plugin:window|toggle_maximize')}>
    <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><rect x="0.5" y="0.5" width="9" height="9" stroke="currentColor" fill="none" /></svg>
  </button>
  <button class="close" aria-label="Close" onclick={() => command('plugin:window|close')}>
    <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="M0 0L10 10M10 0L0 10" stroke="currentColor" /></svg>
  </button>
</header>

<style>
  .titlebar { height: 60px; display: flex; justify-content: flex-end; align-items: center; background: var(--bg); border-bottom: 1px solid var(--border); user-select: none; }
  .search-wrap { position: relative; flex: 1; min-width: 0; margin: 16px 24px 16px 32px; }
  .search {
    height: 28px; display: flex; align-items: center; gap: 8px; padding: 0 12px;
    border-radius: var(--r-chip); background: var(--raised); color: var(--muted); transition: box-shadow 0.15s;
  }
  .search:focus-within { box-shadow: 0 0 0 2px var(--accent); color: var(--text); }
  .search input { flex: 1; min-width: 0; background: transparent; border: 0; outline: 0; font: inherit; font-size: 13px; color: var(--text); }
  .search input::placeholder { color: var(--muted); }
  .dropdown {
    position: absolute; top: calc(100% + 6px); left: 0; right: 0; z-index: 40; margin: 0; padding: 6px; list-style: none;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-control);
    box-shadow: 0 12px 40px rgb(0 0 0 / 40%);
  }
  .dropdown button {
    width: 100%; height: auto; display: flex; justify-content: space-between; align-items: center; gap: 12px;
    padding: 8px 10px; border-radius: 8px; font: inherit; font-size: 14px; color: var(--text); text-align: left;
  }
  .dropdown button:hover { background: var(--selected); }
  .dropdown .kind {
    flex-shrink: 0; min-width: 62px; padding: 2px 8px; border-radius: var(--r-badge); text-align: center;
    font-size: 11px; font-weight: 700; letter-spacing: 0.04em; background: var(--raised); color: var(--muted);
  }
  .dropdown .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mono { font-family: var(--font-mono); font-size: 12px; color: var(--muted); }
  button {
    width: 40px; height: 28px; margin: 0 4px 0 0; display: flex; align-items: center; justify-content: center;
    background: transparent; border: 0; border-radius: 6px; color: var(--muted); cursor: pointer;
  }
  button:hover { background: var(--raised); color: var(--text); }
  button.close:hover { background: var(--pink); color: var(--bg); }
</style>
