<script lang="ts">
  import { Download, RefreshCw } from '@lucide/svelte';
  import { version } from '../../package.json';
  import { api } from '../lib/api';
  import { messages, t, type Key } from '../lib/i18n.svelte';
  import { session } from '../lib/session.svelte';
  import Setting from './Setting.svelte';

  const settings = $derived(session.settings!);
  const update = $derived(session.update);
  const checking = $derived(update.phase === 'checking');
  const downloading = $derived(update.phase === 'downloading');
  const installing = $derived(update.phase === 'installing');
  /** The notes are Markdown, and are shown as plain text. */
  const notes = $derived(update.notes.replace(/^#+ /gm, '').replaceAll('**', ''));
  const error = $derived.by(() => {
    const key = `error.${update.error?.code}`;
    return update.error && t(key in messages ? (key as Key) : 'error.other');
  });
</script>

<section>
  <div class="box">
    <Setting label={t('autoUpdate')} note={t('autoUpdateNote')} on={settings.autoUpdate} onchange={(autoUpdate) => session.change({ autoUpdate })} />
    <Setting label={t('version', { version })} note={update.phase === 'latest' ? t('updateNone') : undefined}>
      <button class="quiet" disabled={checking || downloading || installing} onclick={() => session.run(api.checkUpdate())}>{t(checking ? 'updateChecking' : 'updateCheck')}</button>
    </Setting>
  </div>
</section>
{#if update.error}
  <section class="wrong" role="alert">
    <p>{error}</p>
    {#if update.error.detail}<p class="detail selectable">{update.error.detail}</p>{/if}
  </section>
{/if}
{#if update.version}
  <section>
    <div class="box new">
      <h3>{t('updateTitle', { version: update.version })}</h3>
      {#if notes}<div class="notes selectable">{notes}</div>{/if}
      {#if downloading}<progress max="100" value={update.percent} aria-label={t('updateDownloading', { percent: update.percent })}></progress>{/if}
      <div class="row">
        <span class="muted grow">{downloading ? t('updateDownloading', { percent: update.percent }) : t('updateRestart')}</span>
        <button class="primary row" disabled={downloading || installing || checking} onclick={() => session.run(api.installUpdate())}>
          {#if installing}<RefreshCw size={14} />{:else}<Download size={14} />{/if}{t(installing ? 'updateInstalling' : 'updateNow')}
        </button>
      </div>
    </div>
  </section>
{/if}

<style>
  .new { display: grid; gap: 10px; padding: 14px; }
  h3 { font-size: 14px; color: var(--strong); }
  .notes { max-height: 230px; overflow: auto; padding: 9px 11px; border: 1px solid var(--line); border-radius: 8px; background: var(--bg); white-space: pre-wrap; overflow-wrap: anywhere; }
  progress { width: 100%; accent-color: var(--accent); }
  .wrong { color: var(--danger); }
  .detail { margin-top: 2px; font-size: 12px; color: var(--muted); overflow-wrap: anywhere; }
</style>
