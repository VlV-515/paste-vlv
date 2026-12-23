/** State and actions of the backup history window. */
import { api } from './api';
import { longDate, t } from './i18n.svelte';
import { session } from './session.svelte';
import type { Backup, BackupView, Counts, Mode } from './types';

class Backups {
  list = $state.raw<Backup[]>([]);
  counts = $state.raw<Record<string, Counts>>({});
  id = $state<string | null>(null);
  mode = $state<Mode>('previous');
  search = $state('');
  layout = $state<'list' | 'grid'>('list');
  view = $state.raw<BackupView | null>(null);
  /** Rows to restore or remove. */
  chosen = $state.raw<ReadonlySet<string>>(new Set());
  loaded = $state(false);
  #load = 0;

  current = $derived(this.list.find((backup) => backup.id === this.id));
  /** Compared with now, what is newer than the backup can only be removed. */
  removing = $derived.by(() => {
    if (this.mode !== 'current' || !this.view) return 0;
    const isGone = (id: string) => this.view!.pinboards.some((change) => !change.new && `pinboard-${change.old?.id}` === id);
    return [...this.chosen].filter((id) => id.startsWith('removed-') || isGone(id)).length;
  });
  restoring = $derived(this.chosen.size - this.removing);

  async start() {
    await this.load();
    await api.onBackupsChanged(() => this.load());
    await api.onChanged(() => this.mode === 'current' && this.show());
  }

  async load() {
    this.list = (await session.run(api.listBackups())) ?? [];
    this.loaded = true;
    if (!this.current) {
      this.id = this.list[0]?.id ?? null;
      this.chosen = new Set();
    }
    await this.show();
    // It reads every backup, so it goes last.
    this.counts = (await session.run(api.backupCounts())) ?? {};
  }

  async show() {
    const load = ++this.#load;
    const view = this.id ? ((await session.run(api.viewBackup(this.id, this.mode, this.search))) ?? null) : null;
    if (load === this.#load) this.view = view;
  }

  open(id: string) {
    this.id = id;
    this.chosen = new Set();
    return this.show();
  }

  compare(mode: Mode) {
    this.mode = mode;
    this.chosen = new Set();
    return this.show();
  }

  find(text: string) {
    this.search = text;
    return this.show();
  }

  choose(ids: string[], on: boolean) {
    const chosen = new Set(this.chosen);
    ids.forEach((id) => (on ? chosen.add(id) : chosen.delete(id)));
    this.chosen = chosen;
  }

  async apply() {
    const { id, mode } = this;
    if (!id) return;
    if (this.removing) {
      const title = t('removeTitle', { count: this.removing });
      if (!(await session.ask({ title, body: [t('removeBody'), t('deleteBackupBody')], action: t('removeCount', { count: this.removing }) }))) return;
    }
    const rows = [...this.chosen];
    if (await this.#do(api.restoreRows(id, mode, rows), t('restored'))) {
      this.chosen = new Set();
      await this.show();
    }
  }

  async revert() {
    const backup = this.current;
    if (!backup) return;
    const body = [t('revertBody', { date: longDate(backup.createdAt) }), t('revertSafe')];
    if (!(await session.ask({ title: t('revertTitle'), body, action: t('revertAction') }))) return;
    await this.#do(api.revertToBackup(backup.id), t('reverted'));
  }

  async remove() {
    const { id } = this;
    if (!id) return;
    if (await session.ask({ title: t('deleteBackupTitle'), body: [t('deleteBackupBody')], action: t('delete') })) {
      await session.run(api.deleteBackup(id));
    }
  }

  async removeAll() {
    if (await session.ask({ title: t('deleteBackupsTitle'), body: [t('deleteBackupsBody')], action: t('deleteBackupsAction') })) {
      await this.#do(api.deleteAllBackups(), t('backupsDeleted'));
    }
  }

  backUp = () => this.#do(api.backUpNow(), t('backedUp'));

  /** Returns whether it worked. */
  async #do(call: Promise<void>, done: string): Promise<boolean> {
    const worked = (await session.run(call.then(() => true))) ?? false;
    if (worked) session.toast({ kind: 'done', text: done });
    return worked;
  }
}

export const backups = new Backups();
