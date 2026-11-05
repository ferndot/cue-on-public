<script lang="ts">
  import { getTrack, trackWaveform, type TrackDetail } from '../api';
  import { player, seek } from '../player.svelte';
  import Waveform from '../Waveform.svelte';
  import { formatMicros } from '../model';

  let { path }: { path: string } = $props();

  let track = $state<TrackDetail | null>(null);
  let error = $state('');
  let peaks = $state<number[]>([]);
  const progress = $derived(player.path === path && player.duration ? player.time / player.duration : 0);

  $effect(() => {
    const p = path;
    track = null;
    error = '';
    if (!p) { error = 'No track selected.'; return; }
    peaks = [];
    trackWaveform(p).then((w) => p === path && (peaks = w), () => {});
    getTrack(p).then((t) => (track = t), (e) => (error = String(e)));
  });

  const colors = ['var(--green)', 'var(--cyan)', 'var(--pink)', 'var(--yellow)', 'var(--violet)', 'var(--orange)'];
  const badge = (m: { kind: string; slot: number | null }) =>
    m.kind === 'HotCue' && m.slot !== null ? String.fromCharCode(65 + m.slot) : m.kind === 'MemoryCue' ? 'M' : 'L';
  const colorFor = (i: number) => colors[i % colors.length];
  const kindName = (k: string) => (k === 'HotCue' ? 'Hot cue' : k === 'MemoryCue' ? 'Memory cue' : 'Loop');
</script>

<div class="view">
  <header>
    <a class="back" href="#/">Library</a>
    <div>
      <div class="title">{track?.title ?? track?.path ?? ''}</div>
      {#if track}<div class="path">{track.path}</div>{/if}
    </div>
  </header>

  {#if error}<p class="note" role="status">{error}</p>{/if}

  <div class="body">
    <section class="main">
      {#if peaks.length}
        <Waveform {peaks} {progress} onseek={(f) => seek(path, f)} />
      {:else}
        <div class="placeholder">No waveform yet. It appears once the track has been analysed.</div>
      {/if}
    </section>

    <aside>
      <div class="head"><span class="h">Markers</span><span class="sub">{track?.markers.length ?? 0} on this track</span></div>
      {#each track?.markers ?? [] as m, i}
        <div class="row">
          <span class="badge" style="background:{colorFor(i)}">{badge(m)}</span>
          <span class="grow">
            <span class="name">{m.label || kindName(m.kind)}</span>
            <span class="kind">{kindName(m.kind)}{m.end_micros !== null ? `, ${formatMicros(m.start_micros)} to ${formatMicros(m.end_micros)}` : ''}</span>
          </span>
          <span class="mono t">{formatMicros(m.start_micros)}</span>
        </div>
      {:else}
        {#if track}<p class="sub">No markers yet. Auto-cue this track from the library.</p>{/if}
      {/each}
    </aside>
  </div>
</div>

<style>
  .view { height: 100%; display: flex; flex-direction: column; overflow: hidden; }
  header { display: flex; align-items: center; gap: 20px; padding: 18px 32px; border-bottom: 1px solid var(--border); }
  .back { font-size: 14px; color: var(--secondary); text-decoration: none; }
  .title { font-family: var(--font-head); font-weight: 800; font-size: 26px; letter-spacing: -0.5px; }
  .path { font-size: 13px; color: var(--muted); }
  .note { margin: 0; padding: 8px 32px 0; font-size: 13px; color: var(--muted); }
  .body { flex: 1; min-height: 0; display: flex; }
  .main { flex: 1; min-width: 0; padding: 16px 32px 24px; display: flex; flex-direction: column; }
  .placeholder { flex: 1; display: grid; place-items: center; border-radius: var(--r-panel); background: var(--surface); border: 1px dashed var(--border); color: var(--muted); font-size: 14px; }
  aside { width: 430px; flex-shrink: 0; padding: 24px 28px; background: var(--surface); border-left: 1px solid var(--border); display: flex; flex-direction: column; gap: 14px; overflow: auto; }
  .head { display: flex; align-items: baseline; gap: 10px; }
  .h { font-family: var(--font-head); font-weight: 800; font-size: 22px; }
  .sub { font-size: 14px; color: var(--muted); }
  .row { display: flex; align-items: center; gap: 12px; padding: 10px 12px; border-radius: var(--r-control); background: #1f1b2d; border: 1px solid var(--border); }
  .badge { width: 30px; height: 30px; border-radius: var(--r-badge); color: var(--bg); font-weight: 700; display: grid; place-items: center; }
  .grow { flex: 1; min-width: 0; }
  .name { display: block; font-weight: 700; font-size: 15px; }
  .kind { display: block; font-size: 12px; color: var(--muted); }
  .t { font-size: 14px; color: var(--secondary); }
</style>
