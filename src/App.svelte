<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  let search: HTMLInputElement;
  listen('panel-shown', () => {
    search.focus();
    setTimeout(() => invoke('report', { text: `focus ${document.hasFocus()} input ${document.activeElement === search} size ${innerWidth}x${innerHeight}` }), 400);
  });
</script>
<input class="field" bind:this={search} />
