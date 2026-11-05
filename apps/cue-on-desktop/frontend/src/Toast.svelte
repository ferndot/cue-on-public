<script lang="ts">
  let { message, ondismiss }: { message: string; ondismiss: () => void } = $props();
</script>

{#if message}
  <div class="toast" role="status" aria-live="polite">
    <span>{message}</span>
    <button aria-label="Dismiss" onclick={ondismiss}>×</button>
  </div>
{/if}

<style>
  .toast {
    position: fixed; right: 16px; bottom: 16px; z-index: 50; max-width: 380px;
    display: flex; align-items: center; gap: 12px; padding: 12px 10px 12px 16px;
    border-radius: var(--r-panel); background: var(--surface); color: var(--text);
    border: 1px solid var(--border); box-shadow: 0 12px 40px rgb(0 0 0 / 40%);
    font-size: 14px; font-weight: 500; animation: slide-in 0.18s ease-out;
  }
  .toast::before { content: ''; align-self: stretch; width: 4px; border-radius: 2px; background: var(--accent, var(--lime)); }
  .toast button {
    border: 0; background: transparent; color: var(--muted); font-size: 18px; line-height: 1;
    padding: 2px 6px; border-radius: 6px; cursor: pointer;
  }
  .toast button:hover { color: var(--text); background: var(--selected); }
  @keyframes slide-in { from { transform: translateY(8px); opacity: 0; } to { transform: none; opacity: 1; } }
  @media (prefers-reduced-motion: reduce) { .toast { animation: none; } }
</style>
