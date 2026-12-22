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
}

export interface AppError {
  code: string;
  detail: string;
}
