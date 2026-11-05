<script lang="ts">
  import type { PlaylistSummary } from '../api';
  import ExportDialog from '../ExportDialog.svelte';
  import Icon from '../Icon.svelte';

  let { playlists, onopen, oncreate, ondelete, onexport }: {
    playlists: PlaylistSummary[];
    onopen: (name: string) => void;
    oncreate: (name: string) => void;
    ondelete: (name: string) => void;
    onexport: (path: string, names: string[]) => void;
  } = $props();

  let newName = $state('');
  let creating = $state(false);
  let nameInput = $state<HTMLInputElement>();
  // Deleting takes two clicks: the first arms the row, the second removes it.
  let armed = $state<string | null>(null);
  let selected = $state<string[]>([]);
  let exporting = $state(false);

  const allSelected = $derived(playlists.length > 0 && selected.length === playlists.length);
  const toggle = (name: string) => {
    selected = selected.includes(name) ? selected.filter((n) => n !== name) : [...selected, name];
  };
  const toggleAll = () => {
    selected = allSelected ? [] : playlists.map((p) => p.name);
  };

  const close = () => {
    creating = false;
    newName = '';
  };
  const create = (e: SubmitEvent) => {
    e.preventDefault();
    const name = newName.trim();
    if (!name) return;
    oncreate(name);
    close();
  };
  $effect(() => {
    if (creating) nameInput?.focus();
  });
</script>

<div class="view">
  <header>
    <h1>Playlists</h1>
    <span class="count">{playlists.length} playlists</span>
    <button class="primary" onclick={() => (creating = true)}>New playlist</button>
  </header>

  {#if creating}
    <div class="backdrop" onclick={close} role="presentation">
      <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="new-playlist-title" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && close()}>
        <form class="form" onsubmit={create}>
          <h2 id="new-playlist-title">New playlist</h2>
          <label class="labelled">
            <span>Name</span>
            <input placeholder="Summer warm-up" bind:value={newName} bind:this={nameInput} />
          </label>
          <div class="actions">
            <button type="button" class="cancel" onclick={close}>Cancel</button>
            <button type="submit" class="primary" disabled={!newName.trim()}>Create</button>
          </div>
        </form>
      </div>
    </div>
  {/if}

  {#if playlists.length === 0}
    <p class="empty">No playlists yet. Create one above, or select tracks in the library and add them to a playlist.</p>
  {:else}
    <ul class="list">
      <li class="head">
        <input type="checkbox" aria-label="Select all playlists" checked={allSelected} onchange={toggleAll} />
        <span class="grow">Name</span>
        <span class="mono">Tracks</span>
        <span class="spacer"></span>
      </li>
      {#each playlists as p}
        <li class:selected={selected.includes(p.name)}>
          <input type="checkbox" aria-label="Select {p.name}" checked={selected.includes(p.name)} onchange={() => toggle(p.name)} />
          <button class="open" onclick={() => onopen(p.name)}>
            <span class="name">{p.name}</span>
            <span class="mono">{p.tracks} tracks</span>
          </button>
          {#if armed === p.name}
            <button class="danger" onclick={() => { armed = null; ondelete(p.name); }}>Delete</button>
            <button class="cancel" onclick={() => (armed = null)}>Cancel</button>
          {:else}
            <button class="remove" aria-label="Delete playlist {p.name}" title="Delete playlist" onclick={() => (armed = p.name)}><Icon name="trash" /></button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if selected.length > 0}
    <div class="bar" role="toolbar" aria-label="Selection actions">
      <span class="count-sel">{selected.length} selected</span>
      <button class="light" onclick={() => (exporting = true)}>Export</button>
    </div>
  {/if}

  {#if exporting}
    <ExportDialog
      title="Export playlists"
      summary="{selected.length} playlists, with their tracks"
      onclose={() => (exporting = false)}
      onexport={(path) => { exporting = false; onexport(path, selected); }}
    />
  {/if}
</div>

<style>
  .view { display: flex; flex-direction: column; gap: 16px; min-width: 0; }
  header { display: flex; align-items: center; gap: 12px; }
  header .primary { margin-left: auto; }
  .bar {
    position: fixed; left: 50%; bottom: 16px; transform: translateX(-50%); z-index: 20; display: flex; align-items: center;
    gap: 10px; padding: 10px 12px 10px 22px; border-radius: var(--r-panel); background: var(--raised);
    color: var(--text); border: 1px solid var(--border); box-shadow: 0 12px 40px rgb(0 0 0 / 40%);
  }
  .count-sel { font-weight: 700; margin-right: 6px; }
  .light { padding: 10px 16px; border-radius: 10px; font-weight: 700; cursor: pointer; background: transparent; color: var(--text); border: 1px solid var(--border); }
  .light:hover { background: var(--selected); }
  h1 { margin: 0; font: 800 30px var(--font-head); letter-spacing: -0.6px; }
  .count { font-size: 15px; color: var(--muted); }
  .backdrop { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; background: rgb(0 0 0 / 45%); }
  .dialog { width: min(420px, calc(100vw - 32px)); padding: 24px; border-radius: var(--r-panel); background: var(--surface); border: 1px solid var(--border); box-shadow: 0 16px 48px rgb(0 0 0 / 50%); }
  .form { display: flex; flex-direction: column; gap: 18px; }
  .labelled { display: flex; flex-direction: column; gap: 6px; }
  .labelled span { font-size: 12px; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  .form h2 { margin: 0; font: 800 22px var(--font-head); letter-spacing: -0.4px; }
  .labelled input { font: inherit; font-size: 15px; padding: 11px 12px; border-radius: var(--r-control); border: 1px solid var(--border); background: var(--raised); color: var(--text); }
  .actions { display: flex; justify-content: flex-end; gap: 10px; margin-top: 4px; }
  .cancel { padding: 10px 16px; border-radius: var(--r-control); border: 1px solid var(--border); background: transparent; color: var(--text); font-weight: 700; cursor: pointer; }
  .primary { padding: 10px 16px; border-radius: var(--r-control); border: 1px solid var(--accent); background: var(--accent); color: var(--ink); font-weight: 700; cursor: pointer; }
  .primary:disabled { opacity: 0.5; cursor: not-allowed; }
  .empty { color: var(--muted); margin: 0; }
  .list { list-style: none; margin: 0; padding: 0; background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-panel); }
  .list li { display: flex; align-items: center; gap: 10px; padding: 6px 12px; border-top: 1px solid var(--divider); }
  .list li:first-child { border-top: 0; }
  .list li.head { font-size: 12px; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); padding-top: 10px; padding-bottom: 10px; }
  .list li.selected { background: var(--selected); }
  .list input[type='checkbox'] { flex-shrink: 0; margin: 0 4px; }
  .grow { flex: 1; }
  .spacer { width: 150px; flex-shrink: 0; }
  .open { flex: 1; min-width: 0; display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 10px 12px; border: 0; border-radius: 10px; background: transparent; font: inherit; color: var(--text); text-align: left; cursor: pointer; }
  .open:hover { background: var(--selected); }
  .name { font-weight: 700; font-size: 15px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mono { font-family: var(--font-mono); font-size: 13px; color: var(--muted); flex-shrink: 0; }
  .remove, .danger { font: inherit; font-size: 13px; font-weight: 700; padding: 6px 12px; border-radius: 8px; cursor: pointer; border: 1px solid var(--border); background: transparent; color: var(--muted); }
  .remove:hover, .cancel:hover { color: var(--text); background: var(--selected); }
  .danger { background: var(--pink); border-color: var(--pink); color: var(--ink); }
</style>
