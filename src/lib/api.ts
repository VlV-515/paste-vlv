/** Calls to the Rust side. In a plain browser (`npm run dev`) fictional data answers instead. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { AppError, History, Settings } from './types';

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
  exportGroups(): Promise<void>;
  importGroups(): Promise<void>;
  openWindow(name: 'preferences' | 'backups'): Promise<void>;
  quit(): Promise<void>;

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
  exportGroups: () => invoke('export_groups'),
  importGroups: () => invoke('import_groups'),
  openWindow: (name) => invoke('open_window', { name }),
  quit: () => invoke('quit'),

  onChanged: (run) => listen('changed', run),
  onPanelShown: (run) => listen('panel-shown', run),
});

export const api: Api = !isTauri() && import.meta.env.DEV ? (await import('./demo')).demo : native();

export function asError(error: unknown): AppError {
  if (error && typeof error === 'object' && 'code' in error && 'detail' in error) return error as AppError;
  return { code: 'other', detail: error instanceof Error ? error.message : String(error) };
}
