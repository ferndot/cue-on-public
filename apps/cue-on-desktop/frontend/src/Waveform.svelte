<script lang="ts">
  import { peaksPath, seekFraction } from './playback';

  // `progress` (0..1) draws the playhead; `onseek` makes the waveform clickable.
  let { peaks, progress, onseek }: { peaks: number[]; progress?: number; onseek?: (fraction: number) => void } = $props();
  const d = $derived(peaksPath(peaks));
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
  class="wave"
  role={onseek ? 'slider' : 'img'}
  tabindex={onseek ? 0 : undefined}
  aria-label={onseek ? 'Seek' : 'Waveform'}
  aria-valuemin={onseek ? 0 : undefined}
  aria-valuemax={onseek ? 100 : undefined}
  aria-valuenow={onseek ? Math.round((progress ?? 0) * 100) : undefined}
  onclick={(e) => onseek?.(seekFraction(e.clientX, e.currentTarget.getBoundingClientRect()))}
>
  <svg viewBox="0 -127 {peaks.length / 2} 254" preserveAspectRatio="none" aria-hidden="true">
    <path {d} />
  </svg>
  {#if progress !== undefined}<i style:left="{progress * 100}%"></i>{/if}
</div>

<style>
  .wave { position: relative; height: 110px; border-radius: 14px; background: var(--bg); border: 1px solid var(--border); overflow: hidden; }
  .wave[role='slider'] { cursor: pointer; }
  svg { width: 100%; height: 100%; display: block; }
  path { fill: none; stroke: #6d61a8; stroke-width: 1; vector-effect: non-scaling-stroke; }
  i { position: absolute; top: 0; bottom: 0; width: 2px; background: var(--lime); pointer-events: none; }
</style>
