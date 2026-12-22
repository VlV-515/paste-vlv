<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import Backups from './components/Backups.svelte';
  import ConfirmDialog from './components/ConfirmDialog.svelte';
  import Panel from './components/Panel.svelte';
  import Preferences from './components/Preferences.svelte';
  import Toasts from './components/Toasts.svelte';
  import { api } from './lib/api';
  import { language } from './lib/i18n.svelte';
  import { session } from './lib/session.svelte';

  const View = { panel: Panel, preferences: Preferences, backups: Backups }[api.window];
  const light = new MediaQuery('prefers-color-scheme: light', false);
  const theme = $derived.by(() => {
    const chosen = session.settings?.theme ?? 'system';
    return chosen === 'system' ? (light.current ? 'light' : 'dark') : chosen;
  });
  $effect.pre(() => {
    document.documentElement.dataset.theme = theme;
    document.documentElement.lang = language.current;
  });
</script>

{#await session.start() then}
  <View />
{/await}
{#if session.question}<ConfirmDialog question={session.question} />{/if}
<Toasts />
