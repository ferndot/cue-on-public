<script lang="ts">
  import { ACCENTS, type Accent, type Mode, type Preferences } from '../appearance';
  import RulesView from './RulesView.svelte';
  import type { SettingsPage } from '../route';
  import { NOTICE_TEXT } from '../notices';

  let { page, appearance, strategies, sources, busy, onchange, onadd, onremove, onundo }: {
    page: SettingsPage;
    appearance: Preferences;
    strategies: string[];
    sources: string[];
    busy: boolean;
    onchange: (a: Preferences) => void;
    onadd: () => void;
    onremove: (folder: string) => void;
    onundo: () => void;
  } = $props();

  const modes: { id: Mode; label: string; bg: string }[] = [
    { id: 'light', label: 'Light', bg: '#f4f1fa' },
    { id: 'dark', label: 'Dark', bg: '#121019' },
    { id: 'auto', label: 'Auto', bg: 'linear-gradient(90deg, #f4f1fa 50%, #121019 50%)' },
  ];
  const swatches: Record<Accent, [string, string]> = {
    Lime: ['#C6FF3D', '#121019'],
    Citrus: ['#FF8A1F', '#FFD84A'],
    Berry: ['#FF5C93', '#9B7BFF'],
    Ocean: ['#45C8F5', '#3DDC97'],
    Mono: ['#F4F1FA', '#4A4468'],
  };
  const accents = Object.keys(ACCENTS) as Accent[];
</script>

<main class:bleed={page === "auto-cue"}>
  {#if page === 'general'}
    <h2>General</h2>
    <p class="muted">Nothing to set yet.</p>
  {:else if page === 'library'}
    <h2>Library and sources</h2>
    <p class="muted">Tracks in these folders appear in your library. They are re-read each time CueOn starts or a folder is added.</p>
    <ul aria-label="Music folders">
      {#each sources as s}
        <li class="row">{s} <button class="btn" aria-label="Remove {s}" onclick={() => onremove(s)}>Remove</button></li>
      {/each}
    </ul>
    <div class="row">
      <button class="btn" onclick={onadd}>Add folder</button>
    </div>
  {:else if page === "auto-cue"}
    <div class="intro">
      <h2>Auto-cue</h2>
      <p class="muted">Click a strategy to edit it. Mark one as default to use it when you auto-cue tracks.</p>
    </div>
    <RulesView
      {strategies}
      defaultStrategy={appearance.defaultStrategy || strategies[0] || ''}
      onpick={(s) => onchange({ ...appearance, defaultStrategy: s })}
    />
  {:else if page === 'appearance'}
    <h2>Appearance</h2>
    <p class="muted">Choose how CueOn looks on this computer.</p>

    <h3>MODE</h3>
    <div class="cards">
      {#each modes as m}
        <button class="card" class:sel={appearance.mode === m.id} aria-pressed={appearance.mode === m.id} onclick={() => onchange({ ...appearance, mode: m.id })}>
          <span class="mini" style="background: {m.bg}"></span>{m.label}
        </button>
      {/each}
    </div>

    <h3>THEME</h3>
    <div class="cards">
      {#each accents as a}
        <button class="card" class:sel={appearance.accent === a} aria-pressed={appearance.accent === a} onclick={() => onchange({ ...appearance, accent: a })}>
          <span class="mini" style="background: linear-gradient(90deg, {swatches[a][0]} 50%, {swatches[a][1]} 50%)"></span>{a}
        </button>
      {/each}
    </div>

    <div class="setting">
      <span>Density</span>
      <div class="seg">
        {#each ['Comfortable', 'Compact'] as const as d}
          <button class:on={appearance.density === d} aria-pressed={appearance.density === d} onclick={() => onchange({ ...appearance, density: d })}>{d}</button>
        {/each}
      </div>
    </div>
    <div class="setting">
      <span>Text size</span>
      <div class="seg">
        {#each ['S', 'M', 'L'] as const as t}
          <button class:on={appearance.textSize === t} aria-pressed={appearance.textSize === t} onclick={() => onchange({ ...appearance, textSize: t })}>{t}</button>
        {/each}
      </div>
    </div>
    <div class="setting">
      <span>Reduce motion</span>
      <div class="seg">
        <button class:on={!appearance.reduceMotion} aria-pressed={!appearance.reduceMotion} onclick={() => onchange({ ...appearance, reduceMotion: false })}>Off</button>
        <button class:on={appearance.reduceMotion} aria-pressed={appearance.reduceMotion} onclick={() => onchange({ ...appearance, reduceMotion: true })}>On</button>
      </div>
    </div>
  {:else if page === 'backups'}
    <h2>Backups and safety</h2>
    <p class="muted">A backup is made before each write. Undo reverts the last write.</p>
    <button class="btn" onclick={onundo} disabled={busy}>Undo last write</button>
  {:else if page === 'about'}
    <h2>About</h2>
    <p class="muted">CueOn 0.0.0. Licensed under the Mozilla Public License 2.0.</p>
    <h3>LICENSES</h3>
    <pre class="notice">{NOTICE_TEXT}</pre>
  {:else}
    <h2>Shortcuts</h2>
    <p class="muted">No shortcuts to configure yet.</p>
  {/if}

</main>

<style>
  main { flex: 1; min-width: 0; overflow: auto; display: flex; flex-direction: column; gap: 14px; padding: 28px 36px; }
  main.bleed { padding: 28px 0 0; gap: 20px; }
  .intro { padding: 0 36px; }
  h2 { font: 700 26px var(--font-head); margin: 0; }
  .notice { margin: 0; padding: 16px; white-space: pre-wrap; font: 13px/1.5 var(--font-mono, monospace); color: var(--secondary); background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-control); max-width: 760px; }
  h3 { font-size: 12px; letter-spacing: 0.1em; color: var(--muted); margin: 12px 0 0; }
  .muted { color: var(--muted); margin: 0; }
  .row { display: flex; gap: 10px; align-items: center; max-width: 640px; }
  .row > input { flex: 1; min-width: 0; }
  .cards { display: flex; gap: 12px; flex-wrap: wrap; }
  .card { display: grid; gap: 8px; width: 120px; padding: 10px; background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-control); cursor: pointer; text-align: left; }
  .card.sel { border: 2px solid var(--accent, var(--lime)); padding: 9px; }
  .mini { height: 48px; border-radius: var(--r-badge); border: 1px solid var(--border); }
  .setting { display: flex; justify-content: space-between; align-items: center; gap: 16px; padding: 14px 0; border-top: 1px solid var(--divider); max-width: 640px; }
  .seg { display: flex; border: 1px solid var(--border); border-radius: var(--r-control); overflow: hidden; }
  .seg button { padding: 8px 14px; background: transparent; border: 0; cursor: pointer; color: var(--muted); }
  .seg button:disabled { cursor: not-allowed; }
  .seg button.on { background: var(--selected); color: var(--text); }
</style>
