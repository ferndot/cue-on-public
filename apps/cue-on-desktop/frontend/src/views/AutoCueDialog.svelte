<script lang="ts">
  import { trackWaveform, type ApplyReport } from '../api';
  import Waveform from '../Waveform.svelte';
  import { formatMicros } from '../model';
  import { describe } from '../strategies';

  interface Props {
    strategies: string[];
    selected: string;
    preview: ApplyReport | null;
    count: number;
    canApply: boolean;
    onpick: (strategy: string) => void;
    onapply: () => void;
  }
  let { strategies, selected, preview, count, canApply, onpick, onapply }: Props = $props();

  const first = $derived(preview?.tracks[0]?.path);
  let peaks = $state<number[]>([]);
  $effect(() => {
    const p = first;
    peaks = [];
    if (p) trackWaveform(p).then((w) => p === first && (peaks = w), () => {});
  });
</script>

<div class="scrim">
  <div class="panel" role="dialog" aria-label="Auto-cue markers">
    <header>
      <div>
        <h1>Auto-cue markers</h1>
        <p class="sub">Place hot cues, memory cues and loops in bulk. You will see a preview before anything is written.</p>
      </div>
      <a class="close" href="#/" aria-label="Close">×</a>
    </header>

    <div class="apply">
      <span class="label">APPLY TO</span>
      <span class="pill on">{count} selected {count === 1 ? 'track' : 'tracks'}</span>
    </div>

    <div class="body">
      <section class="strategies">
        <div class="label">STRATEGY</div>
        {#each strategies as s (s)}
          <button class="strat" class:on={s === selected} onclick={() => onpick(s)}>
            <b>{s}</b>
            <span>{describe(s)}</span>
          </button>
        {/each}
        <a class="link" href="#/settings/auto-cue">Edit strategies in Auto-cue rules</a>
      </section>

      <section class="preview" data-testid="preview">
        {#if peaks.length}<Waveform {peaks} />{/if}
        <div class="label">THIS WILL ADD TO EACH TRACK</div>
        <div class="tracks">
          {#if preview}
            {#each preview.tracks as t (t.path)}
              <div class="track">
                <div class="tt"><b>{t.title ?? t.path}</b>: <span>{t.add.length} to add, {t.kept.length} kept</span></div>
                {#each t.add as c}<div class="cue mono">Cue {c.slot} at {formatMicros(c.micros)}</div>{/each}
              </div>
            {/each}
            {#if preview.no_grid > 0}
              <div class="warn">{preview.no_grid} {preview.no_grid === 1 ? 'track has' : 'tracks have'} no beat grid and will be skipped.</div>
            {/if}
          {/if}
        </div>
        <div class="works">
          <b>Works in</b>
          <span class="badge ok">Rekordbox</span>
          <span class="badge ok">Traktor</span>
          <span class="badge warn-b">Serato: memory cues skipped</span>
        </div>
      </section>
    </div>

    <footer>
      <span class="note">A backup is made first. You can undo the whole run in one click.</span>
      <a class="btn" href="#/">Cancel</a>
      <button class="btn primary" disabled={!canApply} onclick={onapply}>Auto-cue {count} {count === 1 ? 'track' : 'tracks'}</button>
    </footer>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 10; display: grid; place-items: center; background: rgba(8, 6, 12, 0.72); }
  .panel {
    width: min(1100px, calc(100vw - 40px)); height: min(780px, calc(100vh - 40px));
    display: flex; flex-direction: column; overflow: hidden; border-radius: 22px;
    background: var(--raised); border: 1px solid #3a3560; box-shadow: 0 30px 80px rgba(0, 0, 0, 0.6);
  }
  header { display: flex; align-items: center; padding: 22px 28px; border-bottom: 1px solid var(--border); }
  h1 { margin: 0; font: 800 28px var(--font-head); letter-spacing: -0.6px; }
  .sub { margin: 2px 0 0; font-size: 14px; color: var(--muted); }
  .close { margin-left: auto; font-size: 22px; line-height: 1; padding: 6px 10px; color: var(--muted); text-decoration: none; }
  .label { font-size: 13px; font-weight: 700; letter-spacing: 1px; color: var(--muted); }
  .apply { display: flex; align-items: center; gap: 12px; padding: 16px 28px; border-bottom: 1px solid var(--border); }
  .body { flex: 1; min-height: 0; display: flex; }
  .strategies { width: 430px; flex-shrink: 0; padding: 20px 28px; border-right: 1px solid var(--border); display: flex; flex-direction: column; gap: 10px; overflow: auto; }
  .strat { text-align: left; padding: 12px 14px; border-radius: 14px; background: transparent; border: 2px solid var(--border); cursor: pointer; display: flex; flex-direction: column; gap: 2px; }
  .strat.on { background: var(--selected); border-color: var(--lime); }
  .strat b { font-size: 16px; }
  .strat span { font-size: 13px; color: var(--secondary); line-height: 1.35; }
  .link { font-size: 14px; font-weight: 700; color: var(--lime); text-decoration: none; }
  .preview { flex: 1; min-width: 0; padding: 20px 28px; display: flex; flex-direction: column; gap: 14px; overflow: auto; }
  .tracks { display: flex; flex-direction: column; gap: 10px; min-height: 0; overflow: auto; }
  .track { display: flex; flex-direction: column; gap: 4px; }
  .tt { display: flex; gap: 12px; align-items: baseline; }
  .tt span { font-size: 13px; color: var(--muted); }
  .cue { font-size: 14px; color: var(--secondary); }
  .warn { font-size: 14px; color: var(--yellow); }
  .works { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; font-size: 14px; color: var(--secondary); }
  .badge { padding: 4px 10px; border-radius: 999px; font-size: 13px; font-weight: 700; }
  .badge.ok { background: #1f3a33; color: var(--green); }
  .badge.warn-b { background: #3a2f1a; color: var(--yellow); }
  footer { display: flex; align-items: center; gap: 14px; padding: 18px 28px; border-top: 1px solid var(--border); background: var(--surface); }
  .note { margin-right: auto; font-size: 14px; color: var(--muted); }
  .btn { display: inline-flex; align-items: center; text-decoration: none; }
  .btn.primary { color: var(--ink); }
  button:disabled { cursor: not-allowed; }
</style>
