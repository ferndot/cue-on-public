<script lang="ts">
  // Shared export dialog: the library and the Playlists tab both use it.
  let { title, summary, onclose, onexport }: {
    title: string;
    summary: string;
    onclose: () => void;
    onexport: (path: string, format: string) => void;
  } = $props();

  let format = $state('rekordbox');
  let path = $state('');
  let pathInput = $state<HTMLInputElement>();
  const submit = (e: SubmitEvent) => {
    e.preventDefault();
    if (path.trim()) onexport(path.trim(), format);
  };
  $effect(() => {
    pathInput?.focus();
  });
</script>

<div class="backdrop" onclick={onclose} role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="export-title" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <form class="form" onsubmit={submit}>
      <div>
        <h2 id="export-title">{title}</h2>
        <p class="summary">{summary}</p>
      </div>
      <label class="labelled">
        <span>Destination app</span>
        <select bind:value={format}>
          <option value="rekordbox">Rekordbox</option>
        </select>
      </label>
      <label class="labelled">
        <span>File</span>
        <input placeholder="C:\music\cue-on.xml" bind:value={path} bind:this={pathInput} />
      </label>
      <div class="actions">
        <button type="button" class="cancel" onclick={onclose}>Cancel</button>
        <button type="submit" class="primary" disabled={!path.trim() || format !== 'rekordbox'}>Export</button>
      </div>
    </form>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; background: rgb(0 0 0 / 45%); }
  .dialog { width: min(440px, calc(100vw - 32px)); padding: 24px; border-radius: var(--r-panel); background: var(--surface); border: 1px solid var(--border); box-shadow: 0 16px 48px rgb(0 0 0 / 50%); }
  .form { display: flex; flex-direction: column; gap: 18px; }
  h2 { margin: 0; font: 800 22px var(--font-head); letter-spacing: -0.4px; }
  .summary { margin: 4px 0 0; font-size: 14px; color: var(--muted); }
  .labelled { display: flex; flex-direction: column; gap: 6px; }
  .labelled span { font-size: 12px; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  .labelled input, .labelled select { font: inherit; font-size: 15px; padding: 11px 12px; border-radius: var(--r-control); border: 1px solid var(--border); background: var(--raised); color: var(--text); }
  .actions { display: flex; justify-content: flex-end; gap: 10px; margin-top: 4px; }
  .cancel, .primary { padding: 10px 16px; border-radius: var(--r-control); font-weight: 700; cursor: pointer; }
  .cancel { border: 1px solid var(--border); background: transparent; color: var(--text); }
  .cancel:hover { background: var(--selected); }
  .primary { border: 1px solid var(--accent); background: var(--accent); color: var(--ink); }
  .primary:disabled { opacity: 0.5; cursor: not-allowed; }
</style>
