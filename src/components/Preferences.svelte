<script lang="ts">
  import { CircleArrowDown, DatabaseBackup, History, Info, Keyboard, SlidersHorizontal } from '@lucide/svelte';
  import { api } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import About from './About.svelte';
  import PrefsBackups from './PrefsBackups.svelte';
  import PrefsGeneral from './PrefsGeneral.svelte';
  import PrefsHistory from './PrefsHistory.svelte';
  import PrefsShortcuts from './PrefsShortcuts.svelte';
  import PrefsUpdates from './PrefsUpdates.svelte';

  const sections = [
    { key: 'general', icon: SlidersHorizontal, view: PrefsGeneral },
    { key: 'shortcuts', icon: Keyboard, view: PrefsShortcuts },
    { key: 'history', icon: History, view: PrefsHistory },
    { key: 'backupsTab', icon: DatabaseBackup, view: PrefsBackups },
    { key: 'updates', icon: CircleArrowDown, view: PrefsUpdates },
    { key: 'about', icon: Info, view: About },
  ] as const;
  const find = (key: string | null) => sections.find((one) => one.key === key);
  let section = $state.raw<(typeof sections)[number]>(find(new URLSearchParams(location.search).get('section')) ?? sections[0]);
  $effect(() => {
    const stop = api.onShowUpdates(() => (section = find('updates')!));
    return () => void stop.then((off) => typeof off === 'function' && off());
  });
</script>

<div class="window">
  <nav data-tauri-drag-region aria-label={t('prefs')}>
    {#each sections as one (one.key)}
      <button aria-current={one === section} onclick={() => (section = one)}><one.icon size={16} />{t(one.key)}</button>
    {/each}
  </nav>
  <main>
    <h1 data-tauri-drag-region>{t(section.key)}</h1>
    <div class="content"><section.view /></div>
  </main>
</div>

<style>
  .window { display: grid; grid-template-columns: 196px 1fr; height: 100%; }
  /* The window buttons go over the first part. */
  nav { display: flex; flex-direction: column; gap: 2px; padding: 52px 10px 10px; border-right: 1px solid var(--line); background: var(--panel); }
  nav button { display: flex; align-items: center; gap: 10px; padding: 6px 10px; text-align: left; color: var(--muted); font-weight: 500; }
  nav button[aria-current='true'] { background: var(--raised); color: var(--strong); }
  nav button[aria-current='true'] :global(svg) { color: var(--accent-ink); }
  main { display: flex; flex-direction: column; min-height: 0; }
  h1 { padding: 18px 26px 12px; font-size: 16px; font-weight: 650; color: var(--strong); flex: none; }
  .content { flex: 1; min-height: 0; overflow: auto; padding: 4px 26px 26px; }
  .content :global(section + section) { margin-top: 20px; }
  .content :global(section > h2) { margin-bottom: 7px; font-size: 12px; font-weight: 600; color: var(--muted); }
  .content :global(.box) { border: 1px solid var(--line); border-radius: 10px; background: var(--panel); }
  .content :global(.quiet) { padding: 4px 11px; border: 1px solid var(--line); border-radius: 7px; background: var(--bg); color: var(--strong); flex: none; }
  .content :global(.quiet:hover:not(:disabled)) { background: var(--raised); }
</style>
