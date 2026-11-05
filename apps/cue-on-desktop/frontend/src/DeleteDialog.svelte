<script lang="ts">
  // Confirms moving audio files to the trash; Cancel has the focus so Enter never deletes.
  let { paths, onclose, onconfirm }: {
    paths: string[];
    onclose: () => void;
    onconfirm: () => void;
  } = $props();

  let cancel = $state<HTMLButtonElement>();
  $effect(() => {
    cancel?.focus();
  });
</script>

<div class="backdrop" onclick={onclose} role="presentation">
  <div class="dialog" role="alertdialog" aria-modal="true" aria-labelledby="delete-title" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <div class="form">
      <div>
        <h2 id="delete-title">Delete {paths.length === 1 ? 'this file' : `${paths.length} files`}?</h2>
        <p class="summary">
          {paths.length === 1 ? 'The file is' : 'The files are'} moved to the Recycle Bin / Trash and can be restored from there.
          The {paths.length === 1 ? 'track is' : 'tracks are'} removed from CueOn.
        </p>
      </div>
      <ul class="paths" data-testid="delete-paths">
        {#each paths as p}<li class="mono">{p}</li>{/each}
      </ul>
      <div class="actions">
        <button type="button" class="cancel" bind:this={cancel} onclick={onclose}>Cancel</button>
        <button type="button" class="danger" onclick={onconfirm}>Move to Recycle Bin / Trash</button>
      </div>
    </div>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; background: rgb(0 0 0 / 45%); }
  .dialog { width: min(520px, calc(100vw - 32px)); padding: 24px; border-radius: var(--r-panel); background: var(--surface); border: 1px solid var(--border); box-shadow: 0 16px 48px rgb(0 0 0 / 50%); }
  .form { display: flex; flex-direction: column; gap: 18px; }
  h2 { margin: 0; font: 800 22px var(--font-head); letter-spacing: -0.4px; }
  .summary { margin: 4px 0 0; font-size: 14px; color: var(--yellow); }
  .paths { margin: 0; padding: 10px 12px; list-style: none; max-height: 160px; overflow: auto; font-size: 13px; word-break: break-all; border-radius: var(--r-control); border: 1px solid var(--border); background: var(--raised); }
  .actions { display: flex; justify-content: flex-end; gap: 10px; margin-top: 4px; }
  .cancel, .danger { padding: 10px 16px; border-radius: var(--r-control); font-weight: 700; cursor: pointer; }
  .cancel { border: 1px solid var(--border); background: transparent; color: var(--text); }
  .cancel:hover { background: var(--selected); }
  .danger { border: 1px solid var(--yellow); background: transparent; color: var(--yellow); }
</style>
