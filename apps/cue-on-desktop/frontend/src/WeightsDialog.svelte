<script lang="ts">
  import type { WeightProgress } from './api';

  let { progress, error, downloading, onclose, ondownload }: {
    progress: WeightProgress | null;
    error: string | null;
    downloading: boolean;
    onclose: () => void;
    ondownload: () => void;
  } = $props();

  const percent = $derived(progress?.total ? Math.round((progress.received / progress.total) * 100) : null);
</script>

<div class="scrim">
  <div class="dialog" role="alertdialog" aria-modal="true" aria-labelledby="weights-title" tabindex="-1">
    <h2 id="weights-title">Download analysis models?</h2>
    <p>CueOn needs two model files, about 84 MB, to find BPM. Downloads come from GitHub and are checked before use.</p>
    {#if downloading}
      <p class="muted" data-testid="weights-progress">
        Downloading {progress?.file ?? '…'}{percent === null ? '' : ` ${percent}%`}
      </p>
    {/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="actions">
      <button class="cancel" onclick={onclose} disabled={downloading}>Not now</button>
      <button class="primary" onclick={ondownload} disabled={downloading}>Download</button>
    </div>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; background: rgb(0 0 0 / 45%); }
  .dialog { width: min(440px, calc(100vw - 32px)); padding: 24px; border-radius: var(--r-panel); background: var(--surface); border: 1px solid var(--border); box-shadow: 0 16px 48px rgb(0 0 0 / 50%); display: grid; gap: 14px; }
  h2 { margin: 0; font: 800 22px var(--font-head); letter-spacing: -0.4px; }
  p { margin: 0; }
  .muted { color: var(--muted); }
  .error { color: var(--yellow); }
  .actions { display: flex; justify-content: flex-end; gap: 10px; }
  .cancel, .primary { padding: 10px 16px; border-radius: var(--r-control); font-weight: 700; cursor: pointer; }
  .cancel { border: 1px solid var(--border); background: transparent; color: var(--text); }
  .primary { border: 1px solid var(--accent); background: var(--accent); color: var(--ink); }
  button:disabled { opacity: 0.5; cursor: not-allowed; }
</style>
