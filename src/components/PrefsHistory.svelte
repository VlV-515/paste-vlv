<script lang="ts">
  import { AppWindow, Plus, X } from '@lucide/svelte';
  import { api } from '../lib/api';
  import { number, size, t } from '../lib/i18n.svelte';
  import { session } from '../lib/session.svelte';
  import type { AppName, Retention, Unused } from '../lib/types';
  import MenuList, { type Anchor, type MenuItem } from './MenuList.svelte';
  import Segmented from './Segmented.svelte';
  import Setting from './Setting.svelte';

  const RETENTION: Retention[] = ['oneDay', 'oneWeek', 'oneMonth', 'oneYear', 'forever'];
  const settings = $derived(session.settings!);
  let excluded = $state.raw<AppName[]>([]);
  let unused = $state.raw<Unused | null>(null);
  let menu = $state.raw<{ items: MenuItem[]; anchor: Anchor } | null>(null);

  $effect(() => {
    const ids = settings.excludedApps;
    void session.run(api.appNames(ids)).then((names) => (excluded = ids.map((id, i) => ({ id, name: names?.[i] ?? id }))));
  });
  const measure = async () => (unused = (await session.run(api.unusedImages())) ?? null);
  void measure();

  async function keepFor(retention: Retention) {
    const isShorter = RETENTION.indexOf(retention) < RETENTION.indexOf(settings.retention);
    if (isShorter && !(await session.ask({ title: t('shorterTitle'), body: [t('shorterBody'), t('retentionNote')], action: t('shorten') }))) return;
    await session.change({ retention });
  }

  async function addApp(e: MouseEvent) {
    const anchor = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const apps = (await session.run(api.runningApps())) ?? [];
    const items: MenuItem[] = apps
      .filter((app) => !settings.excludedApps.includes(app.id))
      .map((app) => ({ label: app.name, run: () => session.change({ excludedApps: [...settings.excludedApps, app.id] }) }));
    menu = { anchor, items: items.length ? items : [{ label: t('noApps'), disabled: true, run: () => {} }] };
  }

  async function clear() {
    if (!(await session.ask({ title: t('clearTitle'), body: [t('clearBody'), t('clearNote')], action: t('clearLabel') }))) return;
    if (await session.run(api.clearHistory().then(() => true))) session.toast({ kind: 'done', text: t('cleared') });
  }

  async function erase() {
    if (!(await session.ask({ title: t('eraseTitle'), body: [t('eraseBody'), t('eraseBodyOld')], action: t('eraseAll') }))) return;
    if (await session.run(api.eraseEverything().then(() => true))) session.toast({ kind: 'done', text: t('erased') });
    await measure();
  }

  async function removeUnused() {
    if (!unused) return;
    const title = t('unusedTitle', { count: number(unused.count) });
    if (!(await session.ask({ title, body: [t('unusedBody'), t('unusedBodyOld')], action: t('delete') }))) return;
    await session.run(api.deleteUnusedImages());
    await measure();
  }
</script>

<section>
  <div class="box">
    <Setting label={t('retention')} note={t('retentionNote')}>
      <Segmented label={t('retention')} value={settings.retention} options={RETENTION.map((value) => ({ value, label: t(`retention.${value}`) }))} onchange={keepFor} />
    </Setting>
  </div>
</section>
<section>
  <h2>{t('capture')}</h2>
  <div class="box">
    <Setting label={t('pause')} note={t('pauseNote')} on={settings.paused} onchange={(paused) => session.change({ paused })} />
    <Setting label={t('excluded')} note={t('excludedNote')}>
      <button class="quiet add" aria-haspopup="menu" onclick={addApp}><Plus size={14} />{t('addApp')}</button>
    </Setting>
    {#if excluded.length}
      <ul>
        {#each excluded as app (app.id)}
          <li>
            <span class="app"><AppWindow size={16} /><img src={api.media(`app/${app.id}`)} alt="" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} /></span>
            <span class="cut">{app.name}</span>
            <button class="icon" aria-label={t('removeApp', { name: app.name })} title={t('removeApp', { name: app.name })} onclick={() => session.change({ excludedApps: settings.excludedApps.filter((id) => id !== app.id) })}><X size={13} /></button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</section>
<section>
  <h2>{t('storage')}</h2>
  <div class="box">
    <Setting label={t('unused')} note={unused?.count ? t('unusedNote', { count: number(unused.count), size: size(unused.bytes) }) : t('noUnused')}>
      <button class="quiet" disabled={!unused?.count} onclick={removeUnused}>{t('delete')}…</button>
    </Setting>
    <Setting label={t('clearLabel')} note={t('clearNote')}><button class="quiet red" onclick={clear}>{t('clear')}</button></Setting>
    <Setting label={t('eraseAll')} note={t('eraseAllNote')}><button class="quiet red" onclick={erase}>{t('erase')}</button></Setting>
  </div>
</section>
{#if menu}<MenuList label={t('addApp')} {...menu} onclose={() => (menu = null)} />{/if}

<style>
  .add { display: flex; align-items: center; gap: 5px; }
  .box .red { color: var(--danger); }
  ul { display: flex; flex-wrap: wrap; gap: 7px; margin: 0; padding: 0 14px 13px; list-style: none; }
  li { display: flex; align-items: center; gap: 7px; max-width: 100%; padding: 2px 3px 2px 8px; border: 1px solid var(--line); border-radius: 8px; background: var(--bg); color: var(--strong); }
  li .icon { width: 22px; height: 22px; }
  .app { position: relative; display: inline-flex; color: var(--muted); }
  .app img { position: absolute; inset: 0; width: 16px; height: 16px; background: var(--bg); }
</style>
