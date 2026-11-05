<script lang="ts">
  import { player, toggle } from './player.svelte';

  // Circumference of the progress ring (r = 17 in the 40-unit viewBox).
  const RING = 2 * Math.PI * 17;
  let { path, label }: { path: string; label: string } = $props();
  const active = $derived(player.path === path);
  const playing = $derived(active && player.playing);
  const frac = $derived(active && player.duration ? player.time / player.duration : 0);
</script>

<button class="pb" class:on={playing} aria-label="{playing ? 'Pause' : 'Play'} {label}" onclick={() => toggle(path)}>
  <svg viewBox="0 0 40 40" aria-hidden="true">
    <circle class="track-ring" cx="20" cy="20" r="17" />
    <circle class="progress" cx="20" cy="20" r="17" style:stroke-dasharray={RING} style:stroke-dashoffset={RING * (1 - frac)} />
  </svg>
  <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
    {#if playing}<path d="M7 5h4v14H7zM13 5h4v14h-4z" />{:else}<path d="M8 5v14l11-7z" />{/if}
  </svg>
</button>

<style>
  .pb {
    position: relative; width: 100%; height: 100%; padding: 0; border: 0; border-radius: inherit; background: none;
    color: #fff; cursor: pointer; overflow: hidden;
  }
  .pb::before { content: ''; position: absolute; inset: 0; background: rgb(0 0 0 / 0%); transition: background 0.15s; }
  .pb:hover::before, .pb.on::before, .pb:focus-visible::before { background: rgb(0 0 0 / 35%); }
  .pb svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  .track-ring { fill: none; stroke: rgb(0 0 0 / 35%); stroke-width: 3; }
  .progress {
    fill: none; stroke: var(--lime); stroke-width: 3; stroke-linecap: round; transform: rotate(-90deg);
    transform-origin: 50% 50%; transition: stroke-dashoffset 0.25s linear;
  }
  .glyph { width: 40%; height: 40%; inset: 30%; opacity: 0; fill: currentColor; transition: opacity 0.15s; }
  .pb:hover .glyph, .pb.on .glyph, .pb:focus-visible .glyph { opacity: 1; }
</style>
