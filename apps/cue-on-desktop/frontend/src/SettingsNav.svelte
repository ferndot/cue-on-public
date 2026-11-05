<script lang="ts">
  import Icon, { type IconName } from './Icon.svelte';
  import type { SettingsPage } from './route';

  let { page }: { page: SettingsPage } = $props();

  const sections: [SettingsPage, string, IconName][] = [
    ['general', 'General', 'sliders'],
    ['library', 'Library and sources', 'folder'],
    ['auto-cue', 'Auto-cue', 'wand'],
    ['appearance', 'Appearance', 'palette'],
    ['backups', 'Backups and safety', 'shield'],
    ['shortcuts', 'Shortcuts', 'keyboard'],
    ['about', 'About', 'shield'],
  ];
</script>

<aside>
  <a class="back" href="#/">← Library</a>
  <h1>Settings</h1>
  <nav aria-label="Settings">
    {#each sections as [id, label, icon]}
      <a href="#/settings/{id}" aria-current={id === page ? 'page' : undefined}><Icon name={icon} />{label}</a>
    {/each}
  </nav>
</aside>

<style>
  aside {
    width: 248px; flex-shrink: 0; padding: 22px 16px; background: var(--sidebar);
    border-right: 1px solid var(--border); display: flex; flex-direction: column; gap: 20px;
  }
  .back { padding: 10px 12px; border-radius: 10px; color: var(--muted); text-decoration: none; }
  .back:hover { background: var(--selected); color: var(--text); }
  h1 { margin: 0; padding: 0 12px; font: 800 24px var(--font-head); letter-spacing: -0.5px; }
  nav { display: flex; flex-direction: column; gap: 4px; }
  nav a { display: flex; align-items: center; gap: 12px; padding: 10px 12px; border-radius: 10px; color: var(--secondary); text-decoration: none; }
  nav a:hover { background: var(--selected); }
  nav a[aria-current='page'] { background: var(--selected); font-weight: 700; color: var(--text); }
</style>
