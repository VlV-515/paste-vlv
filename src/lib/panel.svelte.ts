/** State and actions of the panel. Components call them; they do not call Rust on their own. */
import type { Anchor, MenuItem } from '../components/MenuList.svelte';
import { api } from './api';
import { t } from './i18n.svelte';
import { all, extend, keep, nothing, only, step, toggle, type Selection } from './selection';
import { session } from './session.svelte';
import type { Card, Pinboard } from './types';

export const COLORS = ['#F85B5B', '#F59E0B', '#FACC15', '#63D957', '#38BDF8', '#C084FC', '#94A3B8'] as const;

/** Edits a group, or creates one with some cards or empty. */
export type GroupForm = { edit: Pinboard } | { cards: string[] };

class Panel {
  cards = $state.raw<Card[]>([]);
  pinboards = $state.raw<Pinboard[]>([]);
  /** Group on screen, or `null` for the history. */
  place = $state<string | null>(null);
  search = $state('');
  selection = $state.raw<Selection>(nothing);
  loaded = $state(false);
  /** Grows each time the panel opens. */
  openings = $state(0);

  renaming = $state<string | null>(null);
  form = $state.raw<GroupForm | null>(null);
  menu = $state.raw<{ label: string; items: MenuItem[]; anchor: Anchor } | null>(null);
  /** Group that would receive what is being dragged. */
  target = $state<string | null>(null);
  #canUndo = false;
  #load = 0;
  /** The last load that started. */
  #loading: Promise<void> = Promise.resolve();

  ids = $derived(this.cards.map((card) => card.id));
  /** Cards of a group can be sorted by hand, unless a search hides some. */
  sortable = $derived(this.place !== null && !this.search.trim());
  /** Something is open on top, so the keyboard is not for the cards. */
  covered = $derived(!!(this.menu || this.form || this.renaming || session.question));

  async start() {
    await this.load(true);
    await api.onChanged(() => this.load());
    await api.onPanelShown(() => this.#open());
  }

  /** Always opens the same way: the history, from the start. */
  #open() {
    this.menu = this.form = this.renaming = null;
    session.question?.answer(false);
    session.dismiss();
    this.search = '';
    this.place = null;
    this.openings++;
    return this.load(true);
  }

  load(fromStart = false) {
    return (this.#loading = this.#read(fromStart));
  }

  async #read(fromStart: boolean) {
    const load = ++this.#load;
    const history = await session.run(api.loadHistory(this.search, this.place));
    // A newer search may have started meanwhile.
    if (!history || load !== this.#load) return;
    const before = this.ids;
    this.cards = history.cards;
    this.pinboards = history.pinboards;
    this.loaded = true;
    this.selection = fromStart ? only(this.ids[0]) : keep(this.selection, before, this.ids);
    if (this.place && !this.board(this.place)) await this.go(null);
  }

  find(text: string) {
    this.search = text;
    return this.load(true);
  }

  go(place: string | null) {
    this.place = place;
    return this.load(true);
  }

  goBy(by: number) {
    const places = [null, ...this.pinboards.map((board) => board.id)];
    return this.go(places[(places.indexOf(this.place) + by + places.length) % places.length]);
  }

  /** 0 is the history, and 1 to 9 the first groups. */
  goTo(number: number) {
    const board = this.pinboards[number - 1];
    if (number === 0 || board) void this.go(board?.id ?? null);
  }

  board = (id: string | null) => this.pinboards.find((board) => board.id === id);

  // Selection

  select = (id: string) => (this.selection = only(id));
  toggle = (id: string) => (this.selection = toggle(this.selection, this.ids, id));
  extend = (id: string) => (this.selection = extend(this.selection, this.ids, id));
  step = (by: number, extending: boolean) => (this.selection = step(this.selection, this.ids, by, extending));
  selectAll = () => (this.selection = all(this.selection, this.ids));
  selectSome(ids: string[]) {
    if (ids.length) this.selection = { ids: new Set(ids), focus: ids[0], anchor: ids[0] };
  }

  // Cards

  paste = (id: string | null | undefined, plain = false) => id && session.run(api.paste(id, plain));

  /** Keys can come before the search ends, and they are for what it finds. */
  async pasteFound(find: () => string | null | undefined, plain = false) {
    let load;
    do await (load = this.#loading);
    while (load !== this.#loading);
    await this.paste(find(), plain);
  }

  async remove(ids: string[]) {
    if (!ids.length) return;
    const done = await session.run(api.remove(ids, this.place).then(() => true));
    if (!done) return;
    this.#canUndo = true;
    const text = ids.length === 1 ? t('deleted') : t('deletedMany', { count: ids.length });
    session.toast({ kind: 'done', text, action: { label: t('undo'), run: () => this.undo() } });
  }

  /** Returns false if there is nothing to undo. */
  undo(): boolean {
    if (!this.#canUndo) return false;
    this.#canUndo = false;
    session.dismiss();
    void session.run(api.undoRemove()).then(async (ids) => {
      await this.load();
      this.selectSome(this.ids.filter((id) => ids?.includes(id)));
    });
    return true;
  }

  rename(id: string, title: string) {
    this.renaming = null;
    return session.run(api.rename(id, title));
  }

  assign = (ids: string[], board: string | null) => session.run(api.assign(ids, board));

  moveCard(id: string, to: number) {
    if (this.place) void session.run(api.moveCard(id, this.place, to));
  }

  // Groups

  async saveGroup(form: GroupForm, name: string, color: string) {
    this.form = null;
    if ('edit' in form) return session.run(api.updatePinboard(form.edit.id, name, color));
    const id = await session.run(api.createPinboard(name, color));
    if (!id) return;
    if (form.cards.length) await this.assign(form.cards, id);
    else await this.go(id);
  }

  async removeGroup(board: Pinboard) {
    const title = t('deleteGroupTitle', { name: board.name });
    const yes = await session.ask({ title, body: [t('deleteGroupBody')], action: t('delete') });
    if (yes) await session.run(api.deletePinboard(board.id));
  }

  moveGroup = (id: string, to: number) => session.run(api.movePinboard(id, to));

  // Menus

  cardMenu(card: Card, anchor: Anchor) {
    if (!this.selection.ids.has(card.id)) this.select(card.id);
    const ids = this.ids.filter((id) => this.selection.ids.has(id));
    const at = this.ids.indexOf(card.id);
    const single = ids.length === 1;
    const items: MenuItem[] = [];
    if (single) {
      const { id, favorite, pinned } = card;
      const isText = card.kind === 'text' || card.kind === 'link';
      items.push(
        { label: t('paste'), keys: '⏎', run: () => this.paste(id) },
        { label: t('pastePlain'), keys: '⇧⏎', disabled: !isText, run: () => this.paste(id, true) },
        { label: t(favorite ? 'unfavorite' : 'favorite'), divider: true, run: () => session.run(api.toggleFavorite(id)) },
        { label: t(pinned ? 'unpin' : 'pin'), run: () => session.run(api.togglePinned(id)) },
        { label: t('rename'), run: () => (this.renaming = id) },
      );
    }
    items.push({
      label: t('moveToGroup'),
      run: () => (this.menu = { label: t('moveToGroup'), anchor, items: this.#groupItems(ids) }),
    });
    if (single && this.sortable) {
      items.push(
        { label: t('moveLeft'), divider: true, disabled: at === 0, run: () => this.moveCard(card.id, at - 1) },
        { label: t('moveRight'), disabled: at === this.ids.length - 1, run: () => this.moveCard(card.id, at + 2) },
      );
    }
    items.push({
      label: single ? t('delete') : t('deleteMany', { count: ids.length }),
      keys: '⌘⌫',
      danger: true,
      divider: true,
      run: () => this.remove(ids),
    });
    this.menu = { label: t('options'), anchor, items };
  }

  #groupItems(ids: string[]): MenuItem[] {
    const groups = new Set(this.cards.filter((card) => ids.includes(card.id)).map((card) => card.pinboard));
    const isAllIn = (id: string | null) => groups.size === 1 && groups.has(id);
    return [
      ...this.pinboards.map((board) => ({
        label: board.name,
        dot: board.colorHex,
        checked: isAllIn(board.id),
        run: () => this.assign(ids, board.id),
      })),
      { label: t('noGroup'), checked: isAllIn(null), run: () => this.assign(ids, null) },
      { label: t('newGroupFor'), divider: true, run: () => (this.form = { cards: ids }) },
    ];
  }

  groupMenu(board: Pinboard, anchor: Anchor) {
    const at = this.pinboards.indexOf(board);
    const last = this.pinboards.length - 1;
    this.menu = {
      label: board.name,
      anchor,
      items: [
        { label: t('editGroupMore'), run: () => (this.form = { edit: board }) },
        { label: t('moveLeft'), disabled: at === 0, run: () => this.moveGroup(board.id, at - 1) },
        { label: t('moveRight'), disabled: at === last, run: () => this.moveGroup(board.id, at + 2) },
        { label: t('deleteGroup'), danger: true, divider: true, run: () => this.removeGroup(board) },
      ],
    };
  }

  mainMenu(anchor: Anchor) {
    const paused = session.settings?.paused ?? false;
    this.menu = {
      label: t('options'),
      anchor,
      items: [
        { label: t(paused ? 'resume' : 'pause'), run: () => session.change({ paused: !paused }) },
        { label: t('export'), divider: true, run: () => api.exportGroups() },
        { label: t('import'), run: () => api.importGroups() },
        { label: t('backups'), run: () => api.openWindow('backups') },
        { label: t('preferences'), keys: '⌘,', divider: true, run: () => api.openWindow('preferences') },
        { label: t('quit'), run: () => api.quit() },
      ],
    };
  }

  /** Returns whether the key was for the panel. */
  key(e: KeyboardEvent): boolean {
    if (this.covered) return false;
    const mods = `${e.ctrlKey ? '⌃' : ''}${e.altKey ? '⌥' : ''}${e.shiftKey ? '⇧' : ''}${e.metaKey ? '⌘' : ''}`;
    const press = mods + (e.key.length === 1 ? e.key.toLowerCase() : e.key);
    const digit = /^⌘([1-9])$/.exec(press);
    if (digit) {
      void this.pasteFound(() => this.ids[Number(digit[1]) - 1]);
      return true;
    }
    // Option changes the character, so only the place on the keyboard is left.
    const group = mods === '⌥' && /^Digit(\d)$/.exec(e.code);
    if (group) {
      this.goTo(Number(group[1]));
      return true;
    }
    switch (press) {
      case 'ArrowLeft':
      case '⇧ArrowLeft':
        this.step(-1, e.shiftKey);
        return true;
      case 'ArrowRight':
      case '⇧ArrowRight':
        this.step(1, e.shiftKey);
        return true;
      case '⌘ArrowLeft':
        void this.goBy(-1);
        return true;
      case '⌘ArrowRight':
        void this.goBy(1);
        return true;
      case 'Enter':
      case '⇧Enter':
        void this.pasteFound(() => this.selection.focus, e.shiftKey);
        return true;
      case 'Delete':
      case '⌘Backspace':
        void this.remove([...this.selection.ids]);
        return true;
      case '⌘a':
        this.selectAll();
        return true;
      case '⌘z':
        return this.undo();
      case '⌘,':
        void api.openWindow('preferences');
        return true;
      case 'Escape':
        void (this.search ? this.find('') : api.hidePanel());
        return true;
      default:
        return false;
    }
  }
}

export const panel = new Panel();
