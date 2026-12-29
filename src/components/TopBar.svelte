<script lang="ts">
  import { CircleArrowDown, Ellipsis, Pause, Plus, Search, X } from '@lucide/svelte';
  import { api } from '../lib/api';
  import { boardAt, track } from '../lib/drag';
  import { t } from '../lib/i18n.svelte';
  import { panel } from '../lib/panel.svelte';
  import { session } from '../lib/session.svelte';
  import type { Pinboard } from '../lib/types';

  let { search = $bindable() }: { search?: HTMLInputElement } = $props();
  const updateLabel = $derived(t('updateTo', { version: session.update.version ?? '' }));
  let dragged = $state<string | null>(null);

  function press(e: PointerEvent, board: Pinboard) {
    if (e.button !== 0 || e.ctrlKey) return;
    track(e, {
      move: (e) => {
        dragged = board.id;
        panel.target = boardAt(e);
      },
      drop: (e) => {
        const ids = panel.pinboards.map((board) => board.id);
        const [from, to] = [ids.indexOf(board.id), ids.indexOf(boardAt(e) ?? '')];
        if (to >= 0 && to !== from) void panel.moveGroup(board.id, from < to ? to + 1 : to);
      },
      end: () => (dragged = panel.target = null),
    });
  }
  /** Keeps the tab of the current group in sight. */
  const inSight = (current: boolean) => (node: HTMLElement) => {
    if (current) node.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  };
  const under = (e: MouseEvent) => (e.currentTarget as HTMLElement).getBoundingClientRect();
</script>

<header>
  <label class="search">
    <Search size={15} />
    <input
      bind:this={search}
      value={panel.search}
      oninput={(e) => panel.find(e.currentTarget.value)}
      placeholder={t('search')}
      aria-label={t('search')}
      aria-controls="cards"
      aria-activedescendant={panel.selection.focus ? `card-${panel.selection.focus}` : undefined}
      autocomplete="off"
      autocorrect="off"
      autocapitalize="off"
      spellcheck="false"
    />
    {#if panel.search}
      <button class="clear" aria-label={t('clearSearch')} title={t('clearSearch')} onclick={() => panel.find('')}><X size={13} /></button>
    {/if}
  </label>

  <nav aria-label={t('history')}>
    <button class="tab" aria-current={panel.place === null} onclick={() => panel.go(null)}>{t('history')}<kbd>⌥0</kbd></button>
    {#each panel.pinboards as board, i (board.id)}
      <button
        class={['tab', { target: panel.target === board.id && dragged !== board.id, dragged: dragged === board.id }]}
        style:--color={board.colorHex}
        data-board={board.id}
        aria-current={panel.place === board.id}
        onpointerdown={(e) => press(e, board)}
        onclick={() => panel.go(board.id)}
        oncontextmenu={(e) => { e.preventDefault(); panel.groupMenu(board, under(e)); }}
        {@attach inSight(panel.place === board.id)}
      ><span class="dot"></span><span class="cut">{board.name}</span>{#if i < 9}<kbd>⌥{i + 1}</kbd>{/if}</button>
    {/each}
    <button class="icon" aria-label={t('newGroup')} title={t('newGroup')} onclick={() => (panel.form = { cards: [] })}><Plus size={16} /></button>
  </nav>

  <div class="end">
    {#if session.settings?.paused}
      <button class="paused" title={t('resume')} onclick={() => session.change({ paused: false })}><Pause size={12} />{t('paused')}</button>
    {/if}
    {#if session.update.version}
      <button class="icon update" aria-label={updateLabel} title={updateLabel} onclick={() => session.run(api.openWindow('updates'))}><CircleArrowDown size={17} /></button>
    {/if}
    <button class="icon" aria-label={t('options')} title={t('options')} aria-haspopup="menu" onclick={(e) => panel.mainMenu(under(e))}><Ellipsis size={17} /></button>
  </div>
</header>

<style>
  header { display: flex; align-items: stretch; gap: 10px; height: 50px; padding: 0 20px; border-bottom: 1px solid var(--line); flex: none; }
  /* Both sides grow the same, so the groups stay in the center until they need the space. */
  .search, .end { flex: 1 1 0; }
  .end { display: flex; align-items: center; justify-content: flex-end; gap: 10px; min-width: max-content; }
  .search { display: flex; align-items: center; gap: 9px; min-width: 254px; color: var(--muted); }
  .search input { flex: 1; max-width: 230px; height: 100%; padding: 0; background: none; border: 0; outline: none; font-size: 14px; color: var(--strong); caret-color: var(--accent); -webkit-user-select: text; user-select: text; }
  .search input::placeholder { color: var(--muted); opacity: 1; }
  .clear { display: inline-flex; padding: 3px; color: var(--muted); }

  nav { flex: 0 1 auto; min-width: 0; display: flex; align-items: stretch; gap: 2px; margin-bottom: -1px; overflow-x: auto; scrollbar-width: none; }
  nav::-webkit-scrollbar { display: none; }
  nav .icon { align-self: center; margin-left: 4px; }
  .tab { position: relative; display: flex; align-items: center; gap: 8px; flex: none; max-width: 200px; padding: 0 13px; border-radius: 0; color: var(--muted); font-weight: 500; }
  .tab kbd { flex: none; color: var(--muted); font: 500 11px/1 -apple-system, system-ui, sans-serif; font-variant-numeric: tabular-nums; }
  .tab:hover:not(:disabled) { background: none; color: var(--ink); }
  .tab[aria-current='true'] { color: var(--strong); }
  .tab[aria-current='true']::after { content: ''; position: absolute; inset: auto 13px 0; height: 2px; background: var(--accent); }
  .tab:focus-visible { outline-offset: -4px; border-radius: 8px; }
  .target { color: var(--strong); background: color-mix(in srgb, var(--color) 18%, transparent) !important; box-shadow: inset 0 0 0 1px var(--color); }
  .dragged { opacity: 0.5; }
  .update, .update:hover:not(:disabled) { color: var(--accent-ink); }
  .paused { display: flex; align-items: center; gap: 6px; padding: 3px 10px; border: 1px solid var(--line); border-radius: 99px; color: var(--accent-ink); font-size: 12px; font-weight: 550; flex: none; }
</style>
