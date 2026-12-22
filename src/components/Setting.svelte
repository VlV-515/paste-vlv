<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    note?: string;
    /** Draws a switch. Without it, the control goes in `children`. */
    on?: boolean;
    onchange?: (on: boolean) => void;
    children?: Snippet;
  }
  let { label, note, on, onchange, children }: Props = $props();
  const id = $props.id();

  /** The switch shows what was really saved, even if saving fails. */
  function flip(e: Event & { currentTarget: HTMLInputElement }) {
    const next = e.currentTarget.checked;
    e.currentTarget.checked = on!;
    onchange?.(next);
  }
</script>

<div class="setting">
  <div class="grow">
    {#if on === undefined}<p class="label">{label}</p>{:else}<label class="label" for={id}>{label}</label>{/if}
    {#if note}<p class="note">{note}</p>{/if}
  </div>
  {@render children?.()}
  {#if on !== undefined}<input {id} type="checkbox" role="switch" checked={on} onchange={flip} />{/if}
</div>

<style>
  .setting { display: flex; align-items: center; gap: 16px; min-height: 46px; padding: 9px 14px; }
  .setting + :global(.setting) { border-top: 1px solid var(--line); }
  .label { display: block; color: var(--strong); }
  .note { margin-top: 1px; font-size: 12px; line-height: 1.4; color: var(--muted); }
  input { appearance: none; -webkit-appearance: none; position: relative; width: 36px; height: 21px; margin: 0; border-radius: 99px; background: var(--line); flex: none; }
  input::after { content: ''; position: absolute; inset: 2px auto 2px 2px; width: 17px; border-radius: 50%; background: var(--muted); }
  input:checked { background: var(--accent); }
  input:checked::after { translate: 15px; background: var(--on-accent); }
  input:focus-visible { outline-offset: 2px; }
  @media (prefers-reduced-motion: no-preference) {
    input, input::after { transition: 0.14s ease-out; transition-property: background, translate; }
  }
</style>
