<script lang="ts">
  import { File, Image, Link, Pin, Star, Type } from '@lucide/svelte';
  import { api } from '../lib/api';
  import { look } from '../lib/content';
  import { ago, number, t } from '../lib/i18n.svelte';
  import { CARD, left } from '../lib/selection';
  import type { Card, Pinboard } from '../lib/types';
  import CardBody from './CardBody.svelte';

  interface Props {
    card: Card;
    /** Place on the strip. Without it, the card goes where its parent puts it. */
    index?: number;
    count?: number;
    /** Group to show in the footer. */
    board?: Pinboard;
    selected?: boolean;
    focused?: boolean;
    moving?: boolean;
    renaming?: boolean;
    /** `null` leaves the title as it was. */
    onrename?: (title: string | null) => void;
    onpointerdown?: (e: PointerEvent) => void;
    ondblclick?: () => void;
    oncontextmenu?: (e: MouseEvent) => void;
  }
  let { card, index, count, board, selected = false, focused = false, moving = false, renaming = false, onrename, ...events }: Props = $props();

  const shape = $derived(card.kind === 'text' ? look(card.text) : null);
  const kind = $derived.by(() => {
    if (card.files.length > 1) return t('files', { count: card.files.length });
    return t(shape === 'code' ? 'kind.code' : shape === 'color' ? 'kind.color' : `kind.${card.kind}`);
  });
  const size = $derived.by(() => {
    if (card.kind !== 'text' || shape === 'color') return '';
    return card.characters === 1 ? t('oneCharacter') : t('characters', { count: number(card.characters) });
  });
  const Fallback = $derived({ text: Type, link: Link, image: Image, file: File }[card.kind]);
  let noIcon = $state(false);

  function keys(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.isComposing) return;
    if (e.key === 'Enter') onrename?.((e.currentTarget as HTMLInputElement).value);
    if (e.key === 'Escape') onrename?.(null);
  }
  const edit = (node: HTMLInputElement) => node.select();
</script>

<div
  class={['card', { placed: index !== undefined, selected, focused, moving }]}
  id="card-{card.id}"
  role="option"
  tabindex="-1"
  aria-selected={selected}
  aria-posinset={index === undefined ? undefined : index + 1}
  aria-setsize={count}
  style:left={index === undefined ? undefined : `${left(index)}px`}
  style:width="{CARD}px"
  {...events}
>
  <header>
    <span class="app" title={card.appName}>
      {#if card.appId && !noIcon}
        <img src={api.media(`app/${card.appId}`)} alt="" draggable="false" onerror={() => (noIcon = true)} />
      {:else}
        <Fallback size={15} />
      {/if}
    </span>
    {#if renaming}
      <input class="rename" value={card.title ?? ''} placeholder={kind} aria-label={t('title')} onkeydown={keys} onblur={() => onrename?.(null)} {@attach edit} />
    {:else}
      <h3 class="cut">{card.title || kind}</h3>
    {/if}
    <time>{ago(card.createdAt)}</time>
  </header>
  <CardBody {card} {shape} />
  <footer>
    {#if board}<span class="dot" style:--color={board.colorHex}></span><span class="cut">{board.name}</span>{/if}
    {#if size}<span class={['size', { after: board }]}>{size}</span>{/if}
    <span class="grow"></span>
    {#if card.pinned}<span class="mark" title={t('isPinned')}><Pin size={13} /></span>{/if}
    {#if card.favorite}<span class="mark" title={t('isFavorite')}><Star size={13} fill="currentColor" /></span>{/if}
    {#if index !== undefined && index < 9}<kbd>⌘{index + 1}</kbd>{/if}
  </footer>
</div>

<style>
  .placed { position: absolute; top: 16px; bottom: 20px; }
  .card { display: flex; flex-direction: column; background: var(--panel); border: 1px solid var(--line); border-radius: 11px; overflow: hidden; outline: none; }
  .card:hover { border-color: color-mix(in srgb, var(--muted) 55%, var(--line)); }
  .selected, .selected:hover { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .focused { box-shadow: 0 0 0 1px var(--accent), 0 6px 22px color-mix(in srgb, var(--accent) 16%, transparent); }
  .moving { opacity: 0.45; }

  header { display: flex; align-items: center; gap: 9px; height: 40px; padding: 0 13px 0 11px; flex: none; }
  .app { display: grid; place-items: center; width: 20px; height: 20px; flex: none; color: var(--muted); }
  .app img { width: 20px; height: 20px; }
  h3 { flex: 1; font-size: 13px; font-weight: 600; color: var(--strong); }
  time { flex: none; font-size: 11.5px; color: var(--muted); }
  .rename { flex: 1; height: 24px; padding: 0 6px; background: var(--bg); border: 1px solid var(--accent); border-radius: 5px; outline: none; font-weight: 600; -webkit-user-select: text; user-select: text; }

  footer { display: flex; align-items: center; gap: 7px; height: 34px; padding: 0 12px 0 13px; font-size: 11.5px; color: var(--muted); flex: none; }
  .size { flex: none; font-variant-numeric: tabular-nums; }
  .after::before { content: '·'; margin-right: 7px; }
  .mark { display: inline-flex; color: var(--accent-ink); }
  kbd { padding: 0 5px; border: 1px solid var(--line); border-radius: 5px; background: var(--bg); font: 500 11px/17px -apple-system, system-ui, sans-serif; font-variant-numeric: tabular-nums; }
</style>
