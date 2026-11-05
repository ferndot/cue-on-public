<script lang="ts">
  export type IconName = 'tracks' | 'recent' | 'playlist' | 'device' | 'wand' | 'sliders' | 'folder' | 'palette' | 'shield' | 'keyboard' | 'eye-off' | 'eye' | 'trash' | 'add-playlist' | 'remove-playlist';

  let { name }: { name: IconName } = $props();

  // 24px grid, stroked with currentColor so it follows the text colour.
  const paths: Record<IconName, string[]> = {
    tracks: ['M4 6h16', 'M4 12h16', 'M4 18h16'],
    recent: ['M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z', 'M12 7v5l3 2'],
    playlist: ['M4 6h8', 'M4 11h8', 'M4 16h6', 'M18 17V5.5l3-1.5v11', 'M14 17a2 2 0 1 0 4 0a2 2 0 1 0-4 0'],
    device: ['M3 6h18v12H3z', 'M7 18v2', 'M17 18v2', 'M8 12h8'],
    wand: ['M4 20L15 9', 'M14 6l4 4', 'M18 3v3', 'M16.5 4.5h3'],
    sliders: ['M4 6h10', 'M18 6h2', 'M4 12h4', 'M12 12h8', 'M4 18h12', 'M20 18h0'],
    folder: ['M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z'],
    palette: ['M12 3a9 9 0 1 0 0 18c1.5 0 2-1 2-2s-.5-2 1-2h2a3 3 0 0 0 3-3c0-5-4-11-8-11z'],
    shield: ['M12 3l7 3v5c0 5-3.5 8-7 10-3.5-2-7-5-7-10V6z'],
    keyboard: ['M2 7h20v10H2z', 'M6 11h.01', 'M10 11h.01', 'M14 11h.01', 'M18 11h.01', 'M7 15h10'],
    'eye-off': ['M3 3l18 18', 'M10.6 6.1A10 10 0 0 1 12 6c6 0 9 6 9 6a16 16 0 0 1-2.6 3.4', 'M6.6 6.6A16 16 0 0 0 3 12s3 6 9 6a9.7 9.7 0 0 0 4.4-1', 'M9.9 9.9a3 3 0 0 0 4.2 4.2'],
    eye: ['M2 12s3-6 10-6 10 6 10 6-3 6-10 6-10-6-10-6z', 'M12 9a3 3 0 1 0 0 6a3 3 0 0 0 0-6z'],
    trash: ['M4 7h16', 'M9 7V4h6v3', 'M6 7l1 13h10l1-13', 'M10 11v6', 'M14 11v6'],
    'remove-playlist': ['M4 6h10', 'M4 12h10', 'M4 18h6', 'M15 17h6'],
    'add-playlist': ['M4 6h10', 'M4 12h10', 'M4 18h6', 'M18 14v6', 'M15 17h6'],
  };
</script>

<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  {#each paths[name] as d}<path d={d} />{/each}
</svg>
