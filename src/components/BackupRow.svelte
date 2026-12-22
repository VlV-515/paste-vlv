<script lang="ts">
  import { File, Image, Link, Type } from '@lucide/svelte';
  import { api } from '../lib/api';
  import { fileName } from '../lib/content';
  import { ago, t } from '../lib/i18n.svelte';
  import type { Pinboard, Row } from '../lib/types';
  import Card from './Card.svelte';

  interface Props {
    row: Row;
    sign: string;
    board?: Pinboard;
    grid: boolean;
    chosen: boolean;
    onchoose: (on: boolean) => void;
  }
  let { row, sign, board, grid, chosen, onchoose }: Props = $props();
  const card = $derived(row.card);
  const Icon = $derived({ text: Type, link: Link, image: Image, file: File }[card.kind]);
  const text = $derived.by(() => {
    if (card.title) return card.title;
    if (card.kind === 'image') return t('kind.image');
    return card.files.length ? card.files.map(fileName).join(', ') : card.text.slice(0, 200);
  });
  const changes = $derived(
    row.changes.map(({ field, from, to }) => {
      const name = t(`field.${field}`);
      if (field === 'content' || field === 'order') return name;
      const show = (value: string | null) => {
        if (value === null) return t(field === 'group' ? 'noGroup' : 'emptyValue');
        return field === 'title' || field === 'group' ? `“${value}”` : t(value === '1' ? 'yes' : 'no');
      };
      return `${name}: ${show(from)} → ${show(to)}`;
    }),
  );
</script>

<label class={[grid ? 'tile' : 'row', { chosen }]}>
  <input type="checkbox" checked={chosen} aria-label={text} onchange={(e) => onchoose(e.currentTarget.checked)} />
  {#if grid}
    <Card {card} {board} selected={chosen} />
  {:else}
    <span class={['sign', sign]} aria-hidden="true">{{ added: '+', removed: '−', modified: '~' }[sign]}</span>
    <span class="picture">{#if card.image}<img src={api.media(card.image)} alt="" loading="lazy" />{:else}<Icon size={15} />{/if}</span>
    <span class="grow cut">{text}</span>
    {#if board}<span class="board"><span class="dot" style:--color={board.colorHex}></span><span class="cut">{board.name}</span></span>{/if}
    <span class="time">{ago(card.createdAt)}</span>
  {/if}
  {#if changes.length}<span class="changes">{changes.join('  ·  ')}</span>{/if}
</label>

<style>
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 3px 11px; min-height: 38px; padding: 6px 18px; content-visibility: auto; contain-intrinsic-size: auto 38px; }
  .row:hover { background: var(--panel); }
  .row.chosen { background: color-mix(in srgb, var(--accent) 11%, transparent); }
  input { width: 14px; height: 14px; margin: 0; accent-color: var(--accent); flex: none; }
  .sign { width: 10px; font: 600 14px/1 var(--mono); text-align: center; }
  .added { color: var(--added); }
  .removed { color: var(--removed); }
  .modified { color: var(--modified); }
  .picture { display: grid; place-items: center; width: 26px; height: 26px; border-radius: 6px; background: var(--raised); color: var(--muted); overflow: hidden; flex: none; }
  .picture img { width: 100%; height: 100%; object-fit: cover; }
  .row .grow { color: var(--strong); flex-basis: 0; }
  .board { display: flex; align-items: center; gap: 6px; max-width: 150px; font-size: 12px; color: var(--muted); }
  .time { width: 92px; text-align: right; font-size: 12px; color: var(--muted); }
  .changes { flex-basis: 100%; padding-left: 83px; font-size: 12px; color: var(--muted); overflow-wrap: anywhere; }

  .tile { position: relative; display: flex; flex-direction: column; gap: 6px; width: 272px; padding: 2px; margin: -2px; }
  .tile :global(.card) { height: 246px; flex: none; content-visibility: auto; contain-intrinsic-height: 246px; }
  .tile :global(.card footer) { padding-right: 34px; }
  .tile input { position: absolute; z-index: 1; right: 14px; bottom: 14px; }
  .tile:has(.changes) input { bottom: auto; top: 230px; }
  .tile .changes { flex-basis: auto; padding: 0 4px; }
</style>
