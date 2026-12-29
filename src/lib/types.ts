/** The same shapes the Rust side sends. Times are seconds since 1970. */
export type Kind = 'text' | 'link' | 'image' | 'file';

export interface Card {
  id: string;
  kind: Kind;
  title: string | null;
  /** Cut when it is long; `characters` counts them all. */
  text: string;
  characters: number;
  files: string[];
  /** Address for `api.media`. */
  image: string | null;
  appName: string | null;
  appId: string | null;
  createdAt: number;
  favorite: boolean;
  pinned: boolean;
  pinboard: string | null;
}

export interface Pinboard {
  id: string;
  name: string;
  colorHex: string;
}

export interface History {
  cards: Card[];
  pinboards: Pinboard[];
}

export type Retention = 'oneDay' | 'oneWeek' | 'oneMonth' | 'oneYear' | 'forever';

export interface Settings {
  language: 'english' | 'spanish';
  theme: 'system' | 'dark' | 'light';
  shortcut: { keys: string; label: string };
  directPaste: boolean;
  plainText: boolean;
  sounds: boolean;
  menuBarIcon: boolean;
  paused: boolean;
  retention: Retention;
  excludedApps: string[];
  backups: boolean;
  backupHours: number;
  backupDays: number;
  lastBackupCheck: number | null;
  /** Whether the app looks for new versions on its own. */
  autoUpdate: boolean;
}

export type LoginItem = 'off' | 'on' | 'approval';
export interface AppName {
  id: string;
  name: string;
}
/** What an import of the whole app brought. */
export interface ImportDone {
  items: number;
  groups: number;
  shortcutFailed: boolean;
  loginFailed: boolean;
}

export interface Unused {
  count: number;
  bytes: number;
}

export interface Backup {
  id: string;
  createdAt: number;
  reason: 'automatic' | 'manual' | 'preRevert';
}
export interface Counts {
  added: number;
  removed: number;
  modified: number;
}
/** What a backup is compared with. */
export type Mode = 'previous' | 'current';
export type Field = 'title' | 'content' | 'group' | 'favorite' | 'pinned' | 'order' | 'history';
export interface Row {
  /** `added-ID`, `removed-ID` or `modified-ID`. */
  id: string;
  card: Card;
  /** Yes or no goes as `1` or `0`. */
  changes: { field: Field; from: string | null; to: string | null }[];
}
export interface BackupView {
  /** There is no earlier backup, so everything counts as added. */
  first: boolean;
  /** Nothing changed, no matter the search. */
  empty: boolean;
  added: Row[];
  removed: Row[];
  modified: Row[];
  /** `old` is missing in added groups and `new` in deleted ones. */
  pinboards: { old: Pinboard | null; new: Pinboard | null }[];
  known: Pinboard[];
}

/** Where the search or the installation of a new version is. */
export interface Update {
  phase: 'idle' | 'checking' | 'latest' | 'found' | 'downloading' | 'ready' | 'installing';
  /** The one that can replace this one. */
  version: string | null;
  /** Markdown. */
  notes: string;
  percent: number;
  error: AppError | null;
}

export interface AppError {
  code: string;
  detail: string;
}
