<script lang="ts">
  import { api } from '../lib/api';
  import { ago, t } from '../lib/i18n.svelte';
  import { session } from '../lib/session.svelte';
  import type { Backup } from '../lib/types';
  import Segmented from './Segmented.svelte';
  import Setting from './Setting.svelte';

  const settings = $derived(session.settings!);
  let last = $state.raw<Backup | undefined>();
  const load = async () => (last = (await session.run(api.listBackups()))?.[0]);
  $effect(() => {
    void load();
    const stop = api.onBackupsChanged(load);
    return () => void stop.then((off) => typeof off === 'function' && off());
  });

  async function backUp() {
    if (await session.run(api.backUpNow().then(() => true))) session.toast({ kind: 'done', text: t('backedUp') });
  }
</script>

<section>
  <div class="box">
    <Setting label={t('autoBackup')} note={t('autoBackupNote')} on={settings.backups} onchange={(backups) => session.change({ backups })} />
    <Setting label={t('every')}>
      <Segmented label={t('every')} disabled={!settings.backups} value={settings.backupHours} options={[1, 3, 6, 12, 24].map((count) => ({ value: count, label: t('hours', { count }) }))} onchange={(backupHours) => session.change({ backupHours })} />
    </Setting>
    <Setting label={t('keepFor')}>
      <Segmented label={t('keepFor')} disabled={!settings.backups} value={settings.backupDays} options={[7, 15, 30].map((count) => ({ value: count, label: t('days', { count }) }))} onchange={(backupDays) => session.change({ backupDays })} />
    </Setting>
    <Setting label={t('lastBackup')} note={last ? ago(last.createdAt) : t('noBackups')}>
      <button class="quiet" onclick={() => api.openWindow('backups')}>{t('openHistory')}</button>
      <button class="quiet" onclick={backUp}>{t('backUpNow')}</button>
    </Setting>
  </div>
</section>
<section>
  <div class="box">
    <Setting label={t('groupsFile')} note={t('groupsFileNote')}>
      <button class="quiet" onclick={() => api.importGroups()}>{t('importShort')}</button>
      <button class="quiet" onclick={() => api.exportGroups()}>{t('exportShort')}</button>
    </Setting>
  </div>
</section>
