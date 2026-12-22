<script lang="ts" generics="T extends string | number">
  import { tick } from 'svelte';

  interface Props {
    label: string;
    value: T;
    options: { value: T; label: string }[];
    disabled?: boolean;
    onchange: (value: T) => unknown;
  }
  let { label, value, options, disabled = false, onchange }: Props = $props();
  const name = $props.id();
  let group: HTMLElement;

  /** Shows what was really saved, even if the change was refused. */
  async function pick(choice: T) {
    await onchange(choice);
    await tick();
    group.querySelectorAll('input').forEach((input, i) => (input.checked = options[i].value === value));
  }
</script>

<div bind:this={group} class={['group', { disabled }]} role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    <label>
      <input type="radio" {name} {disabled} checked={value === option.value} onchange={() => pick(option.value)} />
      <span>{option.label}</span>
    </label>
  {/each}
</div>

<style>
  .group { display: inline-flex; padding: 2px; border: 1px solid var(--line); border-radius: 8px; background: var(--bg); flex: none; }
  .disabled { opacity: 0.45; }
  label { position: relative; }
  input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; }
  span { display: block; padding: 3px 11px; border-radius: 6px; color: var(--muted); white-space: nowrap; }
  label:hover span { color: var(--ink); }
  input:checked + span { background: var(--raised); color: var(--strong); font-weight: 550; box-shadow: inset 0 0 0 1px var(--line); }
  input:focus-visible + span { outline: 2px solid var(--accent); outline-offset: -1px; }
</style>
