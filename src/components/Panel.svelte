<script lang="ts">
  import { panel } from '../lib/panel.svelte';
  import GroupDialog from './GroupDialog.svelte';
  import MenuList from './MenuList.svelte';
  import Strip from './Strip.svelte';
  import TopBar from './TopBar.svelte';

  let content: HTMLElement;
  let search = $state<HTMLInputElement>();
  void panel.start();

  // The keyboard goes back to the search when nothing covers the cards.
  $effect(() => {
    void panel.openings;
    if (!panel.covered) search?.focus();
  });
  $effect(() => {
    if (!panel.openings || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    content.animate([{ transform: 'translateY(28px)', opacity: 0 }, {}], { duration: 190, easing: 'cubic-bezier(.2, .8, .2, 1)' });
  });

  function keys(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (panel.key(e)) {
      e.preventDefault();
    } else if (!panel.covered && e.key.length === 1 && !e.metaKey && !e.ctrlKey) {
      // Typing anywhere searches.
      search?.focus();
    }
  }
</script>

<svelte:window onkeydown={keys} />
<main bind:this={content}>
  <TopBar bind:search />
  <Strip />
</main>
{#if panel.menu}
  {#key panel.menu}<MenuList {...panel.menu} onclose={() => (panel.menu = null)} />{/key}
{/if}
{#if panel.form}<GroupDialog form={panel.form} />{/if}

<style>
  main { height: 100%; display: flex; flex-direction: column; border-top: 1px solid var(--line); }
</style>
