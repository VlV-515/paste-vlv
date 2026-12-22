<script lang="ts">
  import { boardAt, track } from '../lib/drag';
  import { t } from '../lib/i18n.svelte';
  import { panel } from '../lib/panel.svelte';
  import { between, GAP, left, reveal, slot, stripWidth, visible } from '../lib/selection';
  import { session } from '../lib/session.svelte';
  import type { Card } from '../lib/types';
  import CardView from './Card.svelte';

  const EDGE = 60;
  let strip = $state<HTMLElement>();
  let scroll = $state(0);
  let width = $state(0);
  let pointer = $state.raw({ x: 0, y: 0 });
  /** Cards on the move, and where they would land in the group. */
  let dragged = $state.raw<string[]>([]);
  let landing = $state<number | null>(null);
  /** Corner where a selection rectangle started, inside the strip. */
  let corner = $state.raw<{ x: number; y: number } | null>(null);

  const shown = $derived(visible(scroll, width, panel.cards.length));
  const focusAt = $derived(panel.ids.indexOf(panel.selection.focus ?? ''));

  // Another list starts from its first card.
  $effect(() => {
    void [panel.openings, panel.place, panel.search];
    strip?.scrollTo({ left: 0 });
  });
  $effect(() => {
    if (focusAt < 0 || !strip || corner) return;
    const to = reveal(focusAt, strip.scrollLeft, strip.clientWidth);
    if (to !== strip.scrollLeft) strip.scrollTo({ left: to, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
  });

  /** Horizontal position of the pointer inside the strip, scrolled part included. */
  const across = $derived(pointer.x + scroll);
  const ghost = $derived.by(() => {
    if (dragged.length > 1) return t('items', { count: dragged.length });
    const card = panel.cards.find((card) => card.id === dragged[0]);
    return card?.title || (card?.kind === 'image' ? t('kind.image') : card?.text.slice(0, 40));
  });

  /** Scrolls while something is dragged near the sides. */
  function autoscroll(update: () => void) {
    let frame = requestAnimationFrame(function next() {
      const speed = pointer.x < EDGE ? pointer.x - EDGE : Math.max(0, pointer.x - innerWidth + EDGE);
      if (speed && strip) {
        strip.scrollLeft += speed / 4;
        update();
      }
      frame = requestAnimationFrame(next);
    });
    return () => cancelAnimationFrame(frame);
  }

  function pressCard(e: PointerEvent, card: Card) {
    if (e.button !== 0 || e.ctrlKey || (e.target as HTMLElement).closest('input')) return;
    e.stopPropagation();
    if (e.metaKey) return void panel.toggle(card.id);
    if (e.shiftKey) return void panel.extend(card.id);
    const several = panel.selection.ids.size > 1 && panel.selection.ids.has(card.id);
    if (!several) panel.select(card.id);

    let stop = () => {};
    const update = () => {
      landing = panel.sortable && dragged.length === 1 && !panel.target ? slot(across, panel.cards.length) : null;
    };
    track(e, {
      move: (e) => {
        if (!dragged.length) {
          dragged = [...panel.selection.ids];
          stop = panel.sortable ? autoscroll(update) : stop;
        }
        pointer = { x: e.clientX, y: e.clientY };
        panel.target = boardAt(e);
        update();
      },
      drop: () => {
        if (panel.target) void panel.assign(dragged, panel.target);
        else if (landing !== null) panel.moveCard(card.id, landing);
      },
      end: () => {
        stop();
        dragged = [];
        landing = panel.target = null;
      },
      click: () => several && panel.select(card.id),
    });
  }

  function pressStrip(e: PointerEvent) {
    if (e.button !== 0 || !strip) return;
    const { top } = strip.getBoundingClientRect();
    pointer = { x: e.clientX, y: e.clientY - top };
    const start = { x: across, y: pointer.y };
    let stop = () => {};
    const update = () => panel.selectSome(panel.ids.slice(...between(start.x, across, panel.ids.length)));
    track(e, {
      move: (e) => {
        if (!corner) {
          corner = start;
          stop = autoscroll(update);
        }
        pointer = { x: e.clientX, y: e.clientY - top };
        update();
      },
      drop: update,
      end: () => {
        stop();
        corner = null;
      },
    });
  }

  /** A mouse wheel only moves up and down. */
  function wheel(e: WheelEvent) {
    if (strip && Math.abs(e.deltaY) > Math.abs(e.deltaX)) strip.scrollLeft += e.deltaY;
  }
  const at = (e: MouseEvent) => ({ left: e.clientX, right: e.clientX, top: e.clientY, bottom: e.clientY });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="strip"
  bind:this={strip}
  bind:clientWidth={width}
  onscroll={(e) => (scroll = e.currentTarget.scrollLeft)}
  onwheel={wheel}
  onpointerdown={pressStrip}
  onmousedown={(e) => { if (!(e.target as HTMLElement).closest('input')) e.preventDefault(); }}
>
  <div class="cards" id="cards" role="listbox" aria-label={t('history')} aria-multiselectable="true" style:width="{stripWidth(panel.cards.length)}px">
    {#each panel.cards.slice(...shown) as card, i (card.id)}
      <CardView
        {card}
        index={shown[0] + i}
        count={panel.cards.length}
        board={panel.place ? undefined : panel.board(card.pinboard)}
        selected={panel.selection.ids.has(card.id)}
        focused={panel.selection.focus === card.id}
        moving={dragged.includes(card.id)}
        renaming={panel.renaming === card.id}
        onrename={(title) => (title === null ? (panel.renaming = null) : panel.rename(card.id, title))}
        onpointerdown={(e) => pressCard(e, card)}
        ondblclick={() => panel.paste(card.id)}
        oncontextmenu={(e) => { e.preventDefault(); panel.cardMenu(card, at(e)); }}
      />
    {/each}
    {#if landing !== null}<div class="landing" style:left="{left(landing) - GAP / 2 - 1}px"></div>{/if}
    {#if corner}
      <div class="lasso" style:left="{Math.min(corner.x, across)}px" style:width="{Math.abs(across - corner.x)}px" style:top="{Math.min(corner.y, pointer.y)}px" style:height="{Math.abs(pointer.y - corner.y)}px"></div>
    {/if}
  </div>

  {#if panel.loaded && !panel.cards.length}
    <div class="empty">
      {#if panel.search}
        <h2>{t('noMatch', { search: panel.search })}</h2>
      {:else if panel.place}
        <h2>{t('emptyGroupTitle')}</h2>
        <p>{t('emptyGroupBody')}</p>
      {:else}
        <h2>{t('emptyTitle')}</h2>
        <p>{t('emptyBody', { keys: session.settings?.shortcut.label ?? '' })}</p>
      {/if}
    </div>
  {/if}
</div>
{#if dragged.length}
  <div class="ghost cut" style:left="{pointer.x + 12}px" style:top="{pointer.y + 12}px">{ghost}</div>
{/if}

<style>
  .strip { position: relative; flex: 1; min-height: 0; overflow: auto hidden; scrollbar-width: none; }
  .strip::-webkit-scrollbar { display: none; }
  .cards { position: relative; height: 100%; min-width: 100%; overflow: hidden; }
  .landing { position: absolute; top: 18px; bottom: 18px; width: 3px; border-radius: 2px; background: var(--accent); }
  .lasso { position: absolute; background: color-mix(in srgb, var(--accent) 12%, transparent); border: 1px solid var(--accent); border-radius: 4px; pointer-events: none; }
  .ghost { position: fixed; z-index: 40; max-width: 220px; padding: 5px 11px; background: var(--raised); border: 1px solid var(--accent); border-radius: 8px; box-shadow: var(--shadow); color: var(--strong); font-weight: 550; pointer-events: none; }
  .empty { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: 6px; padding: 20px; text-align: center; color: var(--muted); }
  .empty h2 { font-size: 16px; font-weight: 600; color: var(--strong); }
</style>
