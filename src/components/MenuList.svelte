<script lang="ts" module>
  export interface MenuItem {
    label: string;
    run: () => unknown;
    disabled?: boolean;
    danger?: boolean;
    /** Draws a line above. */
    divider?: boolean;
    /** Shortcut to show at the end. */
    keys?: string;
    /** Color before the text. */
    dot?: string;
    checked?: boolean;
  }
  /** Rectangle the menu opens next to. A pointer position has no size. */
  export type Anchor = Pick<DOMRect, 'left' | 'right' | 'top' | 'bottom'>;
</script>

<script lang="ts">
  import { Check } from '@lucide/svelte';
  import { clamp } from '../lib/selection';

  interface Props {
    label: string;
    items: MenuItem[];
    anchor: Anchor;
    onclose: () => void;
  }
  let { label, items, anchor, onclose }: Props = $props();
  const MARGIN = 8;

  /** Below the anchor when it fits, otherwise above, and always inside the window. */
  function place(node: HTMLElement) {
    const { offsetWidth: width, offsetHeight: height } = node;
    const top = anchor.bottom + height + MARGIN <= innerHeight ? anchor.bottom : anchor.top - height;
    node.style.left = `${clamp(anchor.left, MARGIN, Math.max(MARGIN, innerWidth - width - MARGIN))}px`;
    node.style.top = `${clamp(top, MARGIN, Math.max(MARGIN, innerHeight - height - MARGIN))}px`;
    node.focus();
  }
  function keys(e: KeyboardEvent) {
    const list = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) {
      e.preventDefault();
      const at = list.indexOf(document.activeElement as HTMLButtonElement);
      list.at(at < 0 && step < 0 ? -1 : (at + step) % list.length)?.focus();
    } else if (e.key === 'Escape' || e.key === 'Tab') {
      e.preventDefault();
      e.stopPropagation();
      onclose();
    }
  }
  function cover(e: MouseEvent) {
    e.preventDefault();
    onclose();
  }
</script>

<svelte:window onresize={onclose} onblur={onclose} />
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div class="cover" onclick={cover} oncontextmenu={cover}></div>
<div class="menu" role="menu" aria-label={label} tabindex="-1" onkeydown={keys} {@attach place}>
  {#each items as item, i (i)}
    <button class={{ red: item.danger, divider: item.divider }} role="menuitem" disabled={item.disabled} onclick={() => { onclose(); item.run(); }}>
      {#if item.dot}<span class="dot" style:--color={item.dot}></span>{/if}
      <span class="grow cut">{item.label}</span>
      {#if item.checked}<Check size={14} />{/if}
      {#if item.keys}<span class="keys">{item.keys}</span>{/if}
    </button>
  {/each}
</div>

<style>
  .cover { position: fixed; inset: 0; z-index: 30; }
  .menu { position: fixed; z-index: 31; display: grid; min-width: 210px; max-width: 320px; max-height: calc(100vh - 16px); overflow: auto; padding: 5px; background: var(--raised); border: 1px solid var(--line); border-radius: 9px; box-shadow: var(--shadow); outline: none; }
  button { display: flex; align-items: center; gap: 9px; text-align: left; padding: 4px 10px; }
  button:hover:not(:disabled), button:focus { background: var(--line); outline: none; }
  .red { color: var(--danger); }
  .keys { color: var(--muted); font-size: 12px; }
  .divider { margin-top: 9px; position: relative; }
  .divider::before { content: ''; position: absolute; inset: -5px 4px auto; border-top: 1px solid var(--line); }
</style>
