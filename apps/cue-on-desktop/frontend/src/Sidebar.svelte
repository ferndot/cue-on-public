<script lang="ts">
  import Icon from './Icon.svelte';
  import type { Route } from './route';
  import type { PlaylistSummary } from './api';

  // Recent playlists are shortcuts only; create and delete live on the Playlists tab.
  let { total, route, playlists, recent, openPlaylist, onopen, tasks }: {
    total: number;
    tasks: { label: string; done: number; total: number }[];
    route: Route;
    playlists: PlaylistSummary[];
    recent: string[];
    openPlaylist?: string;
    onopen: (name: string | null) => void;
  } = $props();

  const shown = $derived(recent.map((n) => playlists.find((p) => p.name === n)).filter((p): p is PlaylistSummary => !!p));
</script>

<aside>
  <div class="logo">
    <svg width="30" height="30" viewBox="0 0 30 30" aria-hidden="true">
      <rect width="30" height="30" rx="9" fill="var(--accent)" />
      <path d="M9 21V9M15 21V13M21 21V7" stroke="#121019" stroke-width="3" stroke-linecap="round" fill="none" />
    </svg>
    <span>CueOn</span>
  </div>
  <nav aria-label="Library">
    <a href="#/" aria-current={route === 'library' && !openPlaylist ? 'page' : undefined} onclick={() => onopen(null)}>
      <Icon name="tracks" />Library<span class="mono">{total}</span>
    </a>
    <a href="#/playlists" aria-current={route === 'playlists' ? 'page' : undefined}>
      <Icon name="playlist" />Playlists<span class="mono">{playlists.length}</span>
    </a>
  </nav>
  {#if shown.length}
    <nav aria-label="Recent playlists">
      <h2>Recent</h2>
      {#each shown as p}
        <button class="item" aria-pressed={openPlaylist === p.name} onclick={() => onopen(p.name)}>
          <Icon name="playlist" />{p.name}<span class="mono">{p.tracks}</span>
        </button>
      {/each}
    </nav>
  {/if}
  <div class="foot">
    {#if tasks.length}
      <div class="progress" role="status" aria-live="polite">
        {#each tasks as t (t.label)}
          <span>{t.label} ({t.done}/{t.total})</span>
          <span class="bar" aria-hidden="true"><span class="fill" style:width="{t.total ? (t.done / t.total) * 100 : 0}%"></span></span>
        {/each}
      </div>
    {/if}
    <nav class="bottom" aria-label="Tools">
      <a href="#/settings" aria-current={route === 'settings' ? 'page' : undefined}><Icon name="sliders" />Settings</a>
    </nav>
  </div>
</aside>

<style>
  .foot { margin-top: auto; }
  .progress { display: grid; gap: 8px; margin: 0 12px 10px; font-size: 13px; color: var(--secondary); }
  .bar { position: relative; height: 4px; border-radius: 2px; overflow: hidden; background: var(--track); }
  .fill { position: absolute; top: 0; bottom: 0; left: 0; border-radius: 2px; background: var(--lime); transition: width 0.25s linear; }
  aside {
    width: 248px; flex-shrink: 0; padding: 22px 16px; background: var(--sidebar);
    border-right: 1px solid var(--border); display: flex; flex-direction: column; gap: 20px;
  }
  .logo { display: flex; align-items: center; gap: 10px; padding: 0 8px; }
  .logo span { font: 800 24px var(--font-head); letter-spacing: -0.5px; }
  nav { display: flex; flex-direction: column; gap: 4px; }
  nav h2 { margin: 0 12px 4px; font-size: 12px; font-weight: 700; letter-spacing: 1px; color: var(--muted); }
  a, .item {
    display: flex; align-items: center; gap: 12px; padding: 10px 12px; border-radius: 10px;
    font-weight: 500; color: var(--secondary); text-decoration: none;
  }
  a:hover { background: var(--selected); }
  a[aria-current='page'] { background: var(--selected); font-weight: 700; color: var(--text); }
  button.item { font: inherit; border: 0; background: transparent; text-align: left; cursor: pointer; }
  button.item:hover { background: var(--selected); }
  button.item[aria-pressed='true'] { background: var(--selected); font-weight: 700; color: var(--text); }
  nav span.mono, button.item .mono { margin-left: auto; font-size: 12px; color: var(--muted); }

</style>
