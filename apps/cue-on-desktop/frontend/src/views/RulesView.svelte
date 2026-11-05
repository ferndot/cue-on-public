<script lang="ts">
  import { describe } from '../strategies';
  let { strategies, defaultStrategy, onpick }: {
    strategies: string[];
    defaultStrategy: string;
    onpick: (strategy: string) => void;
  } = $props();

  // Clicking a strategy opens it for editing; the default is changed from the editor.
  let picked = $state<string | null>(null);
  const editing = $derived(picked ?? defaultStrategy);
</script>

<div class="view">
  <div class="body">
    <aside class="left">
      <div class="cap">STRATEGIES</div>
      {#each strategies as s}
        <button class="strat" class:on={s === editing} aria-pressed={s === editing} onclick={() => (picked = s)}>
          <span class="grow"><span class="name">{s}</span>{#if s === defaultStrategy}<span class="note2">Default</span>{/if}</span>
        </button>
      {/each}
    </aside>

    <section class="mid">
      <div class="sel">
        <div class="grow">
          <div class="title">{editing}</div>
          <div class="sub">{editing === defaultStrategy ? 'Your default strategy' : 'Not the default'}</div>
        </div>
        {#if editing === defaultStrategy}
          <span class="badge">Default</span>
        {:else}
          <button class="btn" onclick={() => onpick(editing)}>Set as default</button>
        {/if}
      </div>
      <p class="sub">{describe(editing)} Auto-cue applies the strategy chosen in its dialog; this sets the one it starts with.</p>
    </section>
  </div>
</div>

<style>
  .view { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 14px; min-width: 0; }
  .sub { font-size: 14px; color: var(--muted); }
  .cap { font-size: 12px; font-weight: 700; letter-spacing: 1px; color: var(--muted); }
  .grow { flex: 1; min-width: 0; }
  .name { display: block; font-weight: 700; font-size: 15px; }
  .note2 { display: block; font-size: 12px; color: var(--muted); }
  .title { font-family: var(--font-head); font-weight: 800; font-size: 26px; letter-spacing: -0.5px; }
  .body { flex: 1; min-height: 0; display: flex; }
  .left { width: 280px; flex-shrink: 0; padding: 22px 18px; border-right: 1px solid var(--border); display: flex; flex-direction: column; gap: 8px; overflow: auto; }
  .left .cap { padding: 0 6px 6px; }
  .strat { display: flex; align-items: center; gap: 12px; width: 100%; padding: 11px 12px; border-radius: var(--r-control); border: 1px solid transparent; background: transparent; font: inherit; color: inherit; text-align: left; cursor: pointer; }
  .strat.on { background: var(--selected); border-color: var(--lime); }
  .mid { flex: 1; min-width: 0; padding: 22px 30px; display: flex; flex-direction: column; gap: 16px; overflow: auto; }
  .sel { display: flex; align-items: center; gap: 12px; }
  .btn { padding: 10px 16px; border-radius: var(--r-control); border: 1px solid var(--lime); background: transparent; color: var(--lime); font-weight: 700; cursor: pointer; }
  .badge { padding: 6px 12px; border-radius: var(--r-chip); background: var(--lime); color: var(--ink); font-weight: 700; font-size: 13px; }
</style>
