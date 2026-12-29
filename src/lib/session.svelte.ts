/** What every window shares: preferences, notices and questions. */
import { api, asError } from './api';
import { language, messages, t, type Key } from './i18n.svelte';
import type { Settings, Update } from './types';

export interface Toast {
  id: number;
  kind: 'done' | 'error';
  text: string;
  detail?: string;
  action?: { label: string; run: () => unknown };
}

export interface Question {
  title: string;
  body: string[];
  action: string;
}

class Session {
  settings = $state.raw<Settings | null>(null);
  update = $state.raw<Update>({ phase: 'idle', version: null, notes: '', percent: 0, error: null });
  toasts = $state.raw<Toast[]>([]);
  question = $state.raw<(Question & { answer: (yes: boolean) => void }) | null>(null);
  #toast = 0;

  async start() {
    const readUpdate = async () => (this.update = await api.updateStatus());
    await Promise.all([this.load(), readUpdate()]);
    await api.onChanged(() => this.load());
    await api.onUpdateChanged(readUpdate);
  }

  async load() {
    const settings = await api.loadSettings();
    language.current = settings.language === 'spanish' ? 'es' : 'en';
    this.settings = settings;
  }

  /** Returns whether it was saved. */
  async change(part: Partial<Settings>): Promise<boolean> {
    if (!this.settings) return false;
    const done = await this.run(api.saveSettings({ ...this.settings, ...part }).then(() => true));
    await this.load();
    return done ?? false;
  }

  /** Waits for a call and shows its error, if any. */
  async run<T>(call: Promise<T>): Promise<T | undefined> {
    try {
      return await call;
    } catch (reason) {
      const { code, detail } = asError(reason);
      const key = `error.${code}`;
      this.toast({ kind: 'error', text: t(key in messages ? (key as Key) : 'error.other'), detail });
    }
  }

  /** A new notice replaces the ones before it. */
  toast(toast: Omit<Toast, 'id'>) {
    const id = ++this.#toast;
    this.toasts = [{ ...toast, id }];
    setTimeout(() => this.dismiss(id), toast.kind === 'error' ? 9000 : 5000);
  }

  dismiss(id?: number) {
    this.toasts = this.toasts.filter((toast) => id !== undefined && toast.id !== id);
  }

  ask(question: Question): Promise<boolean> {
    this.question?.answer(false);
    return new Promise((resolve) => {
      this.question = {
        ...question,
        answer: (yes) => {
          this.question = null;
          resolve(yes);
        },
      };
    });
  }
}

export const session = new Session();
