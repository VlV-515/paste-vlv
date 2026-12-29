/** Calls to the Rust side. In a plain browser (`npm run dev`) fictional data answers instead. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { AppError, AppName, Backup, BackupView, Counts, History, ImportDone, LoginItem, Mode, Settings, Unused, Update } from './types';

export type WindowName = 'panel' | 'preferences' | 'backups';

export interface Api {
  window: WindowName;
  /** Address of an image: `item/ID`, `blob/KEY`, `file/ID/INDEX` or `app/BUNDLE-ID`. */
  media(path: string): string;

  /** `place` is a group, or `null` for the history. */
  loadHistory(search: string, place: string | null): Promise<History>;
  paste(id: string, plain: boolean): Promise<void>;
  hidePanel(): Promise<void>;
  toggleFavorite(id: string): Promise<void>;
  togglePinned(id: string): Promise<void>;
  rename(id: string, title: string): Promise<void>;
  remove(ids: string[], place: string | null): Promise<void>;
  /** Returns the items that came back. */
  undoRemove(): Promise<string[]>;
  assign(ids: string[], pinboard: string | null): Promise<void>;
  /** `to` is a position in the current list: it lands before the one there now. */
  moveCard(id: string, pinboard: string, to: number): Promise<void>;

  createPinboard(name: string, color: string): Promise<string | null>;
  updatePinboard(id: string, name: string, color: string): Promise<void>;
  deletePinboard(id: string): Promise<void>;
  movePinboard(id: string, to: number): Promise<void>;

  loadSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<void>;
  /** Saves a ZIP in Downloads and shows it in Finder. */
  exportEverything(): Promise<void>;
  /** Asks for the ZIP. Returns `null` if none was chosen. */
  importEverything(): Promise<ImportDone | null>;
  /** `updates` is a section of the preferences. */
  openWindow(name: 'preferences' | 'backups' | 'updates'): Promise<void>;
  quit(): Promise<void>;

  loginStatus(): Promise<LoginItem>;
  /** Returns how it was left. */
  setLogin(on: boolean): Promise<LoginItem>;
  /** Whether macOS lets the app paste into others. `ask` shows the system prompt. */
  canPaste(ask: boolean): Promise<boolean>;
  runningApps(): Promise<AppName[]>;
  appNames(ids: string[]): Promise<string[]>;
  clearHistory(): Promise<void>;
  /** Items, groups and backups. */
  eraseEverything(): Promise<void>;
  unusedImages(): Promise<Unused>;
  deleteUnusedImages(): Promise<void>;
  openPage(page: 'author' | 'project' | 'license'): Promise<void>;

  updateStatus(): Promise<Update>;
  /** Looks for a new version. The answer comes in the status. */
  checkUpdate(): Promise<void>;
  /** Downloads the version found, replaces the app and opens the new one. */
  installUpdate(): Promise<void>;
  onUpdateChanged(run: () => void): Promise<unknown>;
  /** The menu bar asks for the section of updates. */
  onShowUpdates(run: () => void): Promise<unknown>;

  listBackups(): Promise<Backup[]>;
  backupCounts(): Promise<Record<string, Counts>>;
  viewBackup(id: string, mode: Mode, search: string): Promise<BackupView>;
  backUpNow(): Promise<void>;
  restoreRows(id: string, mode: Mode, rows: string[]): Promise<void>;
  revertToBackup(id: string): Promise<void>;
  deleteBackup(id: string): Promise<void>;
  deleteAllBackups(): Promise<void>;
  onBackupsChanged(run: () => void): Promise<unknown>;

  onChanged(run: () => void): Promise<unknown>;
  onPanelShown(run: () => void): Promise<unknown>;
}

const native = (): Api => ({
  window: getCurrentWindow().label as WindowName,
  media: (path) => `media://localhost/${path}`,

  loadHistory: (search, place) => invoke('load_history', { search, place }),
  paste: (id, plain) => invoke('paste_card', { id, plain }),
  hidePanel: () => invoke('hide_panel'),
  toggleFavorite: (id) => invoke('toggle_favorite', { id }),
  togglePinned: (id) => invoke('toggle_pinned', { id }),
  rename: (id, title) => invoke('rename_card', { id, title }),
  remove: (ids, place) => invoke('delete_cards', { ids, place }),
  undoRemove: () => invoke('undo_delete'),
  assign: (ids, pinboard) => invoke('assign_cards', { ids, pinboard }),
  moveCard: (id, pinboard, to) => invoke('move_card', { id, pinboard, to }),

  createPinboard: (name, color) => invoke('create_pinboard', { name, color }),
  updatePinboard: (id, name, color) => invoke('update_pinboard', { id, name, color }),
  deletePinboard: (id) => invoke('delete_pinboard', { id }),
  movePinboard: (id, to) => invoke('move_pinboard', { id, to }),

  loadSettings: () => invoke('load_settings'),
  saveSettings: (settings) => invoke('save_settings', { settings }),
  exportEverything: () => invoke('export_everything'),
  importEverything: () => invoke('import_everything'),
  openWindow: (name) => invoke('open_window', { name }),
  quit: () => invoke('quit'),

  loginStatus: () => invoke('login_status'),
  setLogin: (on) => invoke('set_login', { on }),
  canPaste: (ask) => invoke('can_paste', { ask }),
  runningApps: () => invoke('running_apps'),
  appNames: (ids) => invoke('app_names', { ids }),
  clearHistory: () => invoke('clear_history'),
  eraseEverything: () => invoke('erase_everything'),
  unusedImages: () => invoke('unused_images'),
  deleteUnusedImages: () => invoke('delete_unused_images'),
  openPage: (page) => invoke('open_page', { page }),

  updateStatus: () => invoke('update_status'),
  checkUpdate: () => invoke('check_update'),
  installUpdate: () => invoke('install_update'),
  onUpdateChanged: (run) => listen('update-changed', run),
  onShowUpdates: (run) => listen('show-updates', run),

  listBackups: () => invoke('list_backups'),
  backupCounts: () => invoke('backup_counts'),
  viewBackup: (id, mode, search) => invoke('view_backup', { id, mode, search }),
  backUpNow: () => invoke('back_up_now'),
  restoreRows: (id, mode, rows) => invoke('restore_rows', { id, mode, rows }),
  revertToBackup: (id) => invoke('revert_to_backup', { id }),
  deleteBackup: (id) => invoke('delete_backup', { id }),
  deleteAllBackups: () => invoke('delete_all_backups'),
  onBackupsChanged: (run) => listen('backups-changed', run),

  onChanged: (run) => listen('changed', run),
  onPanelShown: (run) => listen('panel-shown', run),
});

export const api: Api = !isTauri() && import.meta.env.DEV ? (await import('./demo')).demo : native();

export function asError(error: unknown): AppError {
  if (error && typeof error === 'object' && 'code' in error && 'detail' in error) return error as AppError;
  return { code: 'other', detail: error instanceof Error ? error.message : String(error) };
}
