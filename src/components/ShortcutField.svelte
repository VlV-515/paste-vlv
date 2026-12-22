<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { shortcut } from '../lib/shortcut';

  let { label, onchange }: { label: string; onchange: (value: { keys: string; label: string }) => void } = $props();
  let recording = $state(false);

  function keys(e: KeyboardEvent) {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === 'Escape') return void (recording = false);
    const value = shortcut(e);
    if (!value) return;
    recording = false;
    onchange(value);
  }
</script>

<button class={{ recording }} aria-label="{t('openPanel')}: {label}" aria-pressed={recording} onclick={() => (recording = !recording)} onkeydown={keys} onblur={() => (recording = false)}>
  {recording ? t('recording') : label}
</button>

<style>
  button { min-width: 150px; padding: 5px 12px; border: 1px solid var(--line); border-radius: 7px; background: var(--bg); color: var(--strong); font-weight: 550; }
  .recording { border-color: var(--accent); color: var(--accent-ink); }
</style>
