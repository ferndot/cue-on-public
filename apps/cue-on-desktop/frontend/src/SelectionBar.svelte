<script lang="ts">
  import Icon from './Icon.svelte';
  let { count, playlists, recent, playlist, onadd, onremove, onhide, ondelete, onexport, onreanalyse }: {
    onreanalyse: () => void;
    count: number;
    playlists: string[];
    recent: string[];
    playlist?: string;
    onremove: () => void;
    onadd: (playlist: string) => void;
    onhide: () => void;
    ondelete: () => void;
    onexport: () => void;
  } = $props();
  let open = $state(false);
  let query = $state('');
  // Recent playlists first, then the rest; the search box filters both.
  const shown = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const ordered = [...recent.filter((n) => playlists.includes(n)), ...playlists.filter((n) => !recent.includes(n))];
    return ordered.filter((n) => n.toLowerCase().includes(q));
  });
  const pick = (name: string) => {
    open = false;
    query = '';
    onadd(name);
  };
</script>

<div class="bar" role="toolbar" aria-label="Selection actions">
  <span class="count">{count} selected</span>
  <div class="add">
    <button class="light" aria-label="Add to playlist" title="Add to playlist" aria-expanded={open} disabled={playlists.length === 0} onclick={() => (open = !open)}>
      <Icon name="add-playlist" />
    </button>
    {#if open}
      <div class="menu" role="menu">
        <input
          class="search"
          type="search"
          placeholder="Search playlists"
          aria-label="Search playlists"
          bind:value={query}
          onkeydown={(e) => {
            if (e.key === 'Enter' && shown[0]) pick(shown[0]);
            if (e.key === 'Escape') open = false;
          }}
        />
        <ul>
          {#each shown as p (p)}
            <li><button role="menuitem" onclick={() => pick(p)}>{p}</button></li>
          {:else}
            <li class="empty">No playlists match</li>
          {/each}
        </ul>
      </div>
    {/if}
  </div>
  {#if playlist}<button class="light" aria-label="Remove from {playlist}" title="Remove from {playlist}" onclick={onremove}><Icon name="remove-playlist" /></button>{/if}
  {#if !playlist}
    <button class="light" aria-label="Hide" title="Hide" onclick={onhide}><Icon name="eye-off" /></button>
    <button class="light" aria-label="Delete" title="Delete" onclick={ondelete}><Icon name="trash" /></button>
  {/if}
  <button class="light" aria-label="Re-analyse" title="Re-analyse" onclick={onreanalyse}><Icon name="wand" /></button>
  <button class="light" onclick={onexport}>Export</button>
  <a class="primary" href="#/cueit">Auto-cue markers</a>
</div>

<style>
  .bar {
    position: absolute; left: 50%; bottom: 16px; transform: translateX(-50%); display: flex; align-items: center;
    gap: 10px; padding: 10px 12px 10px 22px; border-radius: var(--r-panel); background: var(--raised);
    color: var(--text); border: 1px solid var(--border); box-shadow: 0 12px 40px rgb(0 0 0 / 40%);
  }
  .count { font-weight: 700; margin-right: 6px; }
  button, a { font-weight: 700; padding: 10px 16px; border-radius: 10px; cursor: pointer; }
  .primary { background: var(--accent); color: var(--ink); text-decoration: none; border: 1px solid var(--accent); }
  .light { background: transparent; color: var(--text); border: 1px solid var(--border); display: inline-flex; align-items: center; }
  .light:hover:not(:disabled) { background: var(--selected); }
  button:disabled { opacity: 0.5; cursor: not-allowed; }

  .add { position: relative; }
  .menu {
    position: absolute; bottom: calc(100% + 12px); left: 0; width: 240px; padding: 10px; display: grid; gap: 8px;
    background: var(--raised); color: var(--text); border: 1px solid var(--border); border-radius: var(--r-panel);
    box-shadow: 0 12px 40px rgb(0 0 0 / 40%);
  }
  .search {
    font: inherit; padding: 8px 10px; border-radius: var(--r-control); border: 1px solid var(--border);
    background: var(--surface); color: var(--text);
  }
  ul { list-style: none; margin: 0; padding: 0; max-height: 240px; overflow: auto; display: grid; gap: 2px; }
  li button {
    width: 100%; text-align: left; padding: 8px 10px; border-radius: var(--r-control); background: transparent;
    color: var(--text); border: 0; font-weight: 500;
  }
  li button:hover, li button:focus-visible { background: var(--selected); outline: none; }
  .empty { padding: 8px 10px; color: var(--muted); font-size: 14px; }
</style>
