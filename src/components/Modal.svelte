<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    width?: string;
    height?: string;
    top?: boolean;
    /** Focuses the dialog itself instead of its first button. */
    quiet?: boolean;
    onclose: () => void;
    children: Snippet;
  }
  let { label, width = '440px', height, top = false, quiet = false, onclose, children }: Props = $props();
  let dialog: HTMLDialogElement;

  $effect(() => {
    dialog.showModal();
    if (quiet) dialog.focus();
  });
  // A drag that starts inside and ends on the backdrop must not close it.
  let pressed = false;
</script>

<dialog class={{ top }}
  bind:this={dialog}
  aria-label={label}
  tabindex="-1"
  style:width
  style:height
  oncancel={(e) => { e.preventDefault(); onclose(); }}
  onpointerdown={(e) => (pressed = e.target === dialog)}
  onclick={(e) => { if (pressed && e.target === dialog) onclose(); }}
>
  <div class="body">{@render children()}</div>
</dialog>

<style>
  dialog { background: var(--bg); color: var(--ink); border: 1px solid var(--line); border-radius: 12px; padding: 0; max-width: 95vw; max-height: 92vh; box-shadow: var(--shadow); overflow: hidden; }
  dialog:focus, dialog:focus-visible { outline: none; }
  dialog::backdrop { background: var(--scrim); }
  .top { margin-top: 72px; }
  .body { height: 100%; max-height: 92vh; overflow: auto; }
</style>
