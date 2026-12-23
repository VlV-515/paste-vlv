<script lang="ts">
  import { LayoutGrid, List, Search, Trash2, X } from '@lucide/svelte';
  import { backups } from '../lib/backups.svelte';
  import { day, hour, longDate, number, t, type Key } from '../lib/i18n.svelte';
  import type { Backup, Row } from '../lib/types';
  import BackupRow from './BackupRow.svelte';
  import Segmented from './Segmented.svelte';

  void backups.start();
  const view = $derived(backups.view);
  const days = $derived.by(() => {
    const groups = new Map<string, Backup[]>();
    for (const backup of backups.list) {
      const name = day(backup.createdAt);
      groups.set(name, [...(groups.get(name) ?? []), backup]);
    }
    return [...groups];
  });
  const sections = $derived.by(() => {
    if (!view) return [];
    const all: { sign: 'added' | 'removed' | 'modified'; title: Key; rows: Row[] }[] = [
      { sign: 'added', title: `section.${backups.mode}.added`, rows: view.added },
      { sign: 'removed', title: `section.${backups.mode}.removed`, rows: view.removed },
      { sign: 'modified', title: 'section.modified', rows: view.modified },
    ];
    return all.filter((section) => section.rows.length);
  });
  const boards = $derived((view?.pinboards ?? []).map((change) => ({ ...change, id: `pinboard-${(change.new ?? change.old)!.id}` })));
  const action = $derived.by(() => {
    const { restoring: restore, removing: remove } = backups;
    if (restore && remove) return t('restoreAndRemove', { restore, remove });
    if (remove) return t('removeCount', { count: remove });
    return restore ? t('restoreCount', { count: restore }) : t('restore');
  });
  const isAll = (ids: string[]) => ids.every((id) => backups.chosen.has(id));
</script>

{#snippet heading(title: string, ids: string[])}
  <h3>
    <label>
      <input type="checkbox" checked={isAll(ids)} indeterminate={!isAll(ids) && ids.some((id) => backups.chosen.has(id))} aria-label={t('selectAll', { section: title })} onchange={(e) => backups.choose(ids, e.currentTarget.checked)} />
      {title} <span class="muted">{number(ids.length)}</span>
    </label>
  </h3>
{/snippet}

<div class="window">
  <aside>
    <h1 data-tauri-drag-region>{t('backupHistory')}</h1>
    <nav aria-label={t('backupHistory')}>
      {#each days as [name, list] (name)}
        <h2>{name}</h2>
        {#each list as backup (backup.id)}
          {@render entry(backup)}
        {/each}
      {/each}
    </nav>
    <div class="bottom">
      <button class="quiet" onclick={backups.backUp}>{t('backUpNow')}</button>
      {#if backups.list.length}<button class="quiet red" onclick={() => backups.removeAll()}>{t('deleteBackups')}</button>{/if}
    </div>
  </aside>

  {#if backups.current}
    <main>
      <header data-tauri-drag-region>
        <div class="grow" data-tauri-drag-region>
          <h2 class="cut">{longDate(backups.current.createdAt)}</h2>
          <p class="muted">{t(`reason.${backups.current.reason}`)}</p>
        </div>
        <span class="muted">{t('compareWith')}</span>
        <Segmented label={t('compareWith')} value={backups.mode} options={(['previous', 'current'] as const).map((value) => ({ value, label: t(`mode.${value}`) }))} onchange={(mode) => backups.compare(mode)} />
      </header>
      <div class="tools">
        <Search size={14} />
        <input value={backups.search} oninput={(e) => backups.find(e.currentTarget.value)} placeholder={t('searchBackup')} aria-label={t('searchBackup')} autocomplete="off" spellcheck="false" />
        {#if backups.search}<button class="icon" aria-label={t('clearSearch')} title={t('clearSearch')} onclick={() => backups.find('')}><X size={14} /></button>{/if}
        {#each [['list', List], ['grid', LayoutGrid]] as const as [layout, Icon] (layout)}
          <button class="icon" aria-label={t(`view.${layout}`)} title={t(`view.${layout}`)} aria-pressed={backups.layout === layout} onclick={() => (backups.layout = layout)}><Icon size={15} /></button>
        {/each}
      </div>

      <div class="rows">
        {#if view?.empty}
          <p class="empty">{t('noChanges')}</p>
        {:else if view && !sections.length && !boards.length}
          <p class="empty">{t('noMatch', { search: backups.search })}</p>
        {:else if view}
          {#if view.first}<p class="first muted">{t('firstBackup')}</p>{/if}
          {#each sections as section (section.sign)}
            {@render heading(t(section.title), section.rows.map((row) => row.id))}
            <div class={backups.layout}>
              {#each section.rows as row (row.id)}
                <BackupRow
                  {row}
                  sign={section.sign}
                  board={view.known.find((board) => board.id === row.card.pinboard)}
                  grid={backups.layout === 'grid'}
                  chosen={backups.chosen.has(row.id)}
                  onchoose={(on) => backups.choose([row.id], on)}
                />
              {/each}
            </div>
          {/each}
          {#if boards.length}
            {@render heading(t('section.pinboard'), boards.map((change) => change.id))}
            {#each boards as change (change.id)}
              <label class={['board', { chosen: backups.chosen.has(change.id) }]}>
                <input type="checkbox" checked={backups.chosen.has(change.id)} onchange={(e) => backups.choose([change.id], e.currentTarget.checked)} />
                {#if change.old && change.new}<span class="dot" style:--color={change.old.colorHex}></span><span class="muted">{change.old.name}</span><span class="muted">→</span>{/if}
                <span class="dot" style:--color={(change.new ?? change.old)!.colorHex}></span>
                <span class="name cut">{(change.new ?? change.old)!.name}</span>
                <span class="muted">{t(change.old && change.new ? 'pinboard.modified' : change.new ? 'pinboard.added' : 'pinboard.removed')}</span>
              </label>
            {/each}
          {/if}
        {/if}
      </div>

      <footer>
        <button class="row" onclick={() => backups.remove()}><Trash2 size={14} />{t('deleteBackup')}</button>
        <span class="grow"></span>
        <button class="quiet" onclick={() => backups.revert()}>{t('revert')}</button>
        <button class={backups.restoring || !backups.chosen.size ? 'primary' : 'danger'} disabled={!backups.chosen.size} onclick={() => backups.apply()}>{action}</button>
      </footer>
    </main>
  {:else if backups.loaded}
    <main data-tauri-drag-region><p class="empty">{t('noBackups')}</p></main>
  {/if}
</div>

{#snippet entry(backup: Backup)}
  <button class="backup" aria-current={backup.id === backups.id} onclick={() => backups.open(backup.id)}>
    <span class="hour">{hour(backup.createdAt)}</span>
    <span class="reason cut">{backup.reason === 'automatic' ? '' : t(`reason.${backup.reason}`)}</span>
    {#if backups.counts[backup.id]}
      {@render counts(backups.counts[backup.id])}
    {/if}
  </button>
{/snippet}
{#snippet counts({ added, removed, modified }: { added: number; removed: number; modified: number })}
  <span class="counts">
    {#if added}<span class="added">+{added}</span>{/if}
    {#if removed}<span class="removed">−{removed}</span>{/if}
    {#if modified}<span class="modified">~{modified}</span>{/if}
    {#if !added && !removed && !modified}<span class="muted">0</span>{/if}
  </span>
{/snippet}

<style>
  .window { display: grid; grid-template-columns: 252px 1fr; height: 100%; }
  /* The window buttons go over the first part. */
  aside { display: flex; flex-direction: column; min-height: 0; border-right: 1px solid var(--line); background: var(--panel); }
  h1 { padding: 48px 18px 6px; font-size: 14px; font-weight: 650; color: var(--strong); flex: none; }
  nav { flex: 1; min-height: 0; overflow: auto; padding: 0 9px 12px; }
  nav h2 { padding: 12px 9px 4px; font-size: 12px; font-weight: 600; color: var(--muted); }
  nav h2::first-letter { text-transform: uppercase; }
  .backup { display: flex; align-items: center; gap: 8px; width: 100%; padding: 5px 9px; text-align: left; }
  .backup[aria-current='true'] { background: var(--raised); box-shadow: inset 2px 0 var(--accent); color: var(--strong); }
  .hour { font-variant-numeric: tabular-nums; flex: none; }
  .reason { flex: 1; font-size: 12px; color: var(--muted); }
  .counts { display: flex; gap: 6px; font: 500 11.5px/1 var(--mono); }
  .added { color: var(--added); }
  .removed { color: var(--removed); }
  .modified { color: var(--modified); }
  .bottom { display: grid; gap: 7px; padding: 10px; border-top: 1px solid var(--line); }
  .bottom .quiet { width: 100%; }
  .quiet { padding: 4px 12px; border: 1px solid var(--line); border-radius: 7px; background: var(--bg); color: var(--strong); }
  .bottom .red { color: var(--danger); }

  main { display: flex; flex-direction: column; min-height: 0; }
  header { display: flex; align-items: center; gap: 12px; padding: 13px 18px; flex: none; }
  header h2 { font-size: 15px; line-height: 1.35; font-weight: 650; color: var(--strong); }
  header p { font-size: 12px; }
  .tools { display: flex; align-items: center; gap: 8px; height: 42px; padding: 0 14px 0 18px; border-block: 1px solid var(--line); color: var(--muted); flex: none; }
  .tools input { flex: 1; height: 100%; padding: 0; border: 0; background: none; outline: none; color: var(--strong); caret-color: var(--accent); -webkit-user-select: text; user-select: text; }
  .tools input::placeholder { color: var(--muted); opacity: 1; }
  .tools [aria-pressed='true'] { background: var(--raised); color: var(--strong); }
  .rows { flex: 1; min-height: 0; overflow: auto; padding-bottom: 16px; }
  h3 { position: sticky; top: 0; z-index: 2; padding: 12px 18px 6px; background: var(--bg); font-size: 12px; font-weight: 600; color: var(--ink); }
  h3 label { display: flex; align-items: center; gap: 11px; }
  input[type='checkbox'] { width: 14px; height: 14px; margin: 0; accent-color: var(--accent); flex: none; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, 268px); gap: 16px 14px; align-items: start; padding: 4px 18px 10px; }
  .board { display: flex; align-items: center; gap: 9px; min-height: 36px; padding: 4px 18px; }
  .board:hover { background: var(--panel); }
  .board.chosen { background: color-mix(in srgb, var(--accent) 11%, transparent); }
  .board input { margin-right: 2px; }
  .name { color: var(--strong); }
  .first { padding: 14px 18px 0; }
  .empty { height: 100%; display: grid; place-content: center; padding: 20px; color: var(--muted); }
  footer { display: flex; align-items: center; gap: 8px; padding: 10px 14px; border-top: 1px solid var(--line); flex: none; }
  footer .row { color: var(--muted); }
</style>
