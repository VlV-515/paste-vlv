/**
 * Fictional history for browser development and screenshots. Never part of a release build.
 * Address options: `?lang=es`, `?theme=light`, `?count=1000`, `?count=0`,
 * `?update` (there is a new version) and `?update=fail` (its download fails).
 */
import type { Api, WindowName } from './api';
import type { Backup, Card, Kind, LoginItem, Pinboard, Row, Settings, Update } from './types';

const options = new URLSearchParams(location.search);
const now = Date.now() / 1000;
const MINUTE = 60;
const HOUR = 3600;
const DAY = 86400;

const svg = (body: string, width: number, height: number) =>
  `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" width="${width}" height="${height}">${body}</svg>`)}`;

const ICONS: Record<string, [string, string]> = {
  browser: ['#3b82f6', 'B'],
  editor: ['#0ea5a4', 'E'],
  notes: ['#eab308', 'N'],
  finder: ['#60a5fa', 'F'],
  design: ['#a855f7', 'D'],
  terminal: ['#334155', '>'],
  mail: ['#ef4444', 'M'],
};
const NAMES: Record<string, string> = { browser: 'Browser', editor: 'Code Editor', notes: 'Notes', finder: 'Finder', design: 'Design', terminal: 'Terminal', mail: 'Mail' };

function icon(app: string): string {
  const [color, letter] = ICONS[app] ?? ['#64748b', '?'];
  return svg(
    `<rect x="4" y="4" width="56" height="56" rx="14" fill="${color}"/><text x="32" y="43" font-family="Helvetica" font-weight="700" font-size="32" text-anchor="middle" fill="#fff">${letter}</text>`,
    64,
    64,
  );
}
const document_ = (label: string, color: string) =>
  svg(
    `<path d="M26 8h50l26 26v86H26z" fill="#f8fafc" stroke="#cbd5e1" stroke-width="2"/><path d="M76 8v26h26" fill="#e2e8f0"/><rect x="26" y="78" width="76" height="26" fill="${color}"/><text x="64" y="97" font-family="Helvetica" font-weight="700" font-size="18" text-anchor="middle" fill="#fff">${label}</text>`,
    128,
    128,
  );

const PICTURES: Record<string, string> = {
  coast: svg(
    '<defs><linearGradient id="s" x2="0" y2="1"><stop stop-color="#1b2a49"/><stop offset=".6" stop-color="#e2725b"/><stop offset="1" stop-color="#ffd08a"/></linearGradient></defs><rect width="640" height="480" fill="url(#s)"/><circle cx="440" cy="250" r="52" fill="#fff1cf"/><path d="M0 330 150 210 270 320 390 240 640 360V480H0z" fill="#20304f"/><path d="M0 390 210 320 420 400 640 350V480H0z" fill="#121c33"/>',
    640,
    480,
  ),
  chart: svg(
    '<rect width="640" height="480" fill="#fff"/><rect width="640" height="56" fill="#f1f5f9"/><rect x="24" y="20" width="150" height="16" rx="8" fill="#94a3b8"/><g fill="#3b82f6"><rect x="60" y="270" width="60" height="150"/><rect x="150" y="210" width="60" height="210"/><rect x="240" y="240" width="60" height="180"/><rect x="330" y="160" width="60" height="260"/><rect x="420" y="190" width="60" height="230"/></g><rect x="510" y="110" width="60" height="310" fill="#f59e0b"/><path d="M40 420h560" stroke="#cbd5e1" stroke-width="3"/>',
    640,
    480,
  ),
};

const work: Pinboard = { id: 'work', name: 'Snippets', colorHex: '#38BDF8' };
const trip: Pinboard = { id: 'trip', name: options.get('lang') === 'es' ? 'Viaje a la costa' : 'Coast trip', colorHex: '#63D957' };
const brand: Pinboard = { id: 'brand', name: options.get('lang') === 'es' ? 'Marca' : 'Brand', colorHex: '#C084FC' };

interface Item extends Card {
  hidden?: boolean;
}
let counter = 0;
function item(kind: Kind, app: string, age: number, text: string, more: Partial<Item> = {}): Item {
  return {
    id: `demo-${++counter}`,
    kind,
    title: null,
    text,
    characters: text.length,
    files: [],
    image: null,
    appName: NAMES[app],
    appId: app,
    createdAt: now - age,
    favorite: false,
    pinned: false,
    pinboard: null,
    ...more,
  };
}

const spanish = options.get('lang') === 'es';
const samples: Item[] = [
  item('text', 'editor', 20, "export function total(items: Item[]) {\n  // Prices are in cents\n  return items\n    .filter((item) => item.active)\n    .reduce((sum, item) => sum + item.price, 0);\n}\n\nconst tax = 0.16;\nconsole.log(`Total: ${total(cart) * (1 + tax)}`);"),
  item('link', 'browser', 4 * MINUTE, 'https://www.example.com/guides/coast/hidden-beaches?ref=weekend', { pinboard: 'trip' }),
  item('image', 'browser', 9 * MINUTE, 'Image', { image: 'coast', pinboard: 'trip', favorite: true }),
  item('text', 'design', 14 * MINUTE, '#E6B450', { pinboard: 'brand', title: spanish ? 'Dorado principal' : 'Main gold' }),
  item('text', 'notes', 32 * MINUTE, spanish ? 'Leche, pan, aguacates y café molido' : 'Milk, bread, avocados and ground coffee'),
  item('file', 'finder', HOUR, 'itinerary.pdf', { files: ['/demo/itinerary.pdf'], pinboard: 'trip' }),
  item(
    'text',
    'mail',
    2 * HOUR,
    spanish
      ? 'Hola, Ana:\n\nConfirmo la reunión del jueves a las 10:00. Llevo impresas las dos propuestas de portada y una muestra del papel.\n\nSi necesitas mover la hora, avísame antes del miércoles por la tarde para reacomodar la sala.\n\nSaludos,\nLuis'
      : 'Hi Ana,\n\nThursday at 10:00 works. I will bring both cover proposals printed, along with a sample of the paper.\n\nIf you need to change the time, let me know before Wednesday afternoon so I can move the room.\n\nBest,\nLuis',
  ),
  item('text', 'terminal', 3 * HOUR, 'git log --oneline --graph --since="2 weeks ago"', { pinboard: 'work', pinned: true }),
  item('file', 'finder', 5 * HOUR, 'cover.png, logo.svg, notes.txt', { files: ['/demo/cover.png', '/demo/logo.svg', '/demo/notes.txt', '/demo/budget.xlsx', '/demo/final cut.mov'] }),
  item('text', 'editor', DAY, '{\n  "name": "demo-shop",\n  "version": "1.4.0",\n  "private": true,\n  "scripts": {\n    "dev": "vite",\n    "test": "vitest run"\n  }\n}', { pinboard: 'work' }),
  item('image', 'design', DAY + HOUR, 'Image', { image: 'chart' }),
  item('text', 'design', 2 * DAY, 'oklch(0.72 0.14 250)', { pinboard: 'brand' }),
  item('text', 'editor', 3 * DAY, 'SELECT customer, SUM(total) AS spent\nFROM orders\nWHERE created_at > now() - interval \'30 days\'\nGROUP BY customer\nORDER BY spent DESC\nLIMIT 10;', { pinboard: 'work', title: spanish ? 'Mejores clientes' : 'Top customers' }),
  item('link', 'browser', 9 * DAY, 'https://example.org/', {}),
];
const count = Number(options.get('count') ?? samples.length);
let items: Item[] = Array.from({ length: count }, (_, i) =>
  i < samples.length ? samples[i] : { ...samples[i % samples.length], id: `demo-more-${i}`, pinboard: null, createdAt: now - 9 * DAY - i * HOUR },
);
let boards: Pinboard[] = count ? [work, trip, brand] : [];
let undo: Item[] | null = null;

let settings: Settings = {
  language: spanish ? 'spanish' : 'english',
  theme: (options.get('theme') as Settings['theme']) ?? 'dark',
  shortcut: { keys: 'shift+super+Semicolon', label: '⇧⌘Ñ' },
  directPaste: true,
  plainText: false,
  sounds: false,
  menuBarIcon: true,
  paused: false,
  retention: 'oneMonth',
  excludedApps: ['terminal'],
  backups: true,
  backupHours: 3,
  backupDays: 15,
  lastBackupCheck: now - 2 * HOUR,
  autoUpdate: true,
};

const NEW = { version: '9.0.0', notes: '## New\n\n- **Fictional feature:** only to see this section.\n\n## Fixed\n\n- Nothing real.' };
let update: Update = { phase: 'idle', version: null, notes: '', percent: 0, error: null, ...(options.has('update') && { phase: 'found', ...NEW }) };
const updateListeners = new Set<() => void>();
async function changeUpdate(part: Partial<Update>) {
  update = { ...update, ...part };
  updateListeners.forEach((listener) => listener());
  await new Promise((resolve) => setTimeout(resolve, 150));
}

let login: LoginItem = 'off';
let trusted = false;
let unused = { count: 172, bytes: 363_000_000 };
let backups: Backup[] = count
  ? [2, 5, 8, 26, 31, 53, 74].map((hours, i) => ({ id: `backup-${i}`, createdAt: now - hours * HOUR, reason: i === 1 ? 'manual' : i === 4 ? 'preRevert' : 'automatic' }))
  : [];
const backupListeners = new Set<() => void>();
async function changeBackups(next: Backup[]) {
  backups = next;
  backupListeners.forEach((listener) => listener());
}

const changed = new Set<() => void>();
const change = async (run: () => void) => {
  run();
  changed.forEach((listener) => listener());
};
const edit = (id: string, part: (item: Item) => Partial<Item>) =>
  change(() => (items = items.map((item) => (item.id === id ? { ...item, ...part(item) } : item))));

function moved<T extends { id: string }>(list: T[], id: string, to: number): T[] {
  const from = list.findIndex((one) => one.id === id);
  const rest = list.filter((one) => one.id !== id);
  rest.splice(from < to ? to - 1 : to, 0, list[from]);
  return rest;
}

export const demo: Api = {
  window: (options.get('window') as WindowName) ?? 'panel',
  media(path) {
    const [kind, id, index] = path.split('/');
    if (kind === 'app') return icon(id);
    if (kind !== 'file') return PICTURES[kind];
    const name = items.find((item) => item.id === id)?.files[Number(index)] ?? '';
    const type = name.split('.').pop()!;
    return document_(type.toUpperCase(), { pdf: '#dc2626', png: '#7c3aed', svg: '#ea580c', xlsx: '#16a34a', mov: '#0891b2' }[type] ?? '#64748b');
  },

  async loadHistory(search, place) {
    const text = search.trim().toLowerCase();
    const cards = items
      .filter((item) => (place ? item.pinboard === place : !item.hidden))
      .filter((item) => `${item.title} ${item.text} ${item.appName}`.toLowerCase().includes(text));
    return { cards, pinboards: boards };
  },
  paste: async (id, plain) => console.info('paste', id, plain),
  hidePanel: async () => console.info('hide'),
  toggleFavorite: (id) => edit(id, (item) => ({ favorite: !item.favorite })),
  togglePinned: (id) => edit(id, (item) => ({ pinned: !item.pinned })),
  rename: (id, title) => edit(id, () => ({ title: title.trim() || null })),
  remove: (ids, place) =>
    change(() => {
      undo = items;
      const gone = new Set(ids);
      items = items.flatMap((item) => (!gone.has(item.id) ? item : !place && item.pinboard ? { ...item, hidden: true } : []));
    }),
  async undoRemove() {
    const before = new Set(items.filter((item) => !item.hidden).map((item) => item.id));
    items = undo ?? items;
    undo = null;
    return items.filter((item) => !item.hidden && !before.has(item.id)).map((item) => item.id);
  },
  assign: (ids, pinboard) => change(() => (items = items.map((item) => (ids.includes(item.id) ? { ...item, pinboard, hidden: item.hidden && !!pinboard } : item)))),
  moveCard: (id, pinboard, to) =>
    change(() => {
      const group = moved(items.filter((item) => item.pinboard === pinboard), id, to);
      items = items.map((item) => (item.pinboard === pinboard ? group.shift()! : item));
    }),

  async createPinboard(name, colorHex) {
    const id = `group-${++counter}`;
    await change(() => (boards = [...boards, { id, name, colorHex }]));
    return id;
  },
  updatePinboard: (id, name, colorHex) => change(() => (boards = boards.map((board) => (board.id === id ? { id, name, colorHex } : board)))),
  deletePinboard: (id) =>
    change(() => {
      boards = boards.filter((board) => board.id !== id);
      items = items.map((item) => (item.pinboard === id ? { ...item, pinboard: null, hidden: false } : item));
    }),
  movePinboard: (id, to) => change(() => (boards = moved(boards, id, to))),

  loadSettings: async () => settings,
  saveSettings: (next) => change(() => (settings = next)),
  exportEverything: async () => console.info('export everything'),
  importEverything: async () => ({ items: items.length, groups: boards.length, shortcutFailed: false, loginFailed: false }),
  openWindow: async (name) => console.info('open', name),
  quit: async () => console.info('quit'),

  loginStatus: async () => login,
  setLogin: async (on) => (login = on ? 'on' : 'off'),
  canPaste: async (ask) => (trusted ||= ask),
  runningApps: async () => Object.entries(NAMES).map(([id, name]) => ({ id, name })),
  appNames: async (ids) => ids.map((id) => NAMES[id] ?? id),
  clearHistory: () => demo.remove(items.map((item) => item.id), null),
  async eraseEverything() {
    await change(() => {
      items = [];
      boards = [];
      undo = null;
    });
    unused = { count: 0, bytes: 0 };
    await changeBackups([]);
  },
  unusedImages: async () => unused,
  deleteUnusedImages: async () => void (unused = { count: 0, bytes: 0 }),
  openPage: async (page) => console.info('page', page),

  updateStatus: async () => update,
  async checkUpdate() {
    await changeUpdate({ phase: 'checking', error: null });
    await changeUpdate(options.has('update') ? { phase: 'found', ...NEW } : { phase: 'latest' });
  },
  async installUpdate() {
    for (let percent = 0; percent <= 100; percent += 10) await changeUpdate({ phase: 'downloading', percent, error: null });
    if (options.get('update') === 'fail') await changeUpdate({ phase: 'found', error: { code: 'update_signature', detail: 'The signature verification failed' } });
    else await changeUpdate({ phase: 'installing' });
  },
  onUpdateChanged: async (run) => updateListeners.add(run),
  onShowUpdates: async () => {},

  listBackups: async () => backups,
  backupCounts: async () =>
    Object.fromEntries(backups.map(({ id }, i) => [id, i === 0 ? { added: 3, removed: 1, modified: 4 } : i === 2 ? { added: 0, removed: 0, modified: 0 } : { added: 14 - i * 2, removed: i, modified: i % 3 }])),
  async viewBackup(id, mode, search) {
    const at = backups.findIndex((backup) => backup.id === id);
    const text = search.trim().toLowerCase();
    const row = (section: string, card: Card, changes: Row['changes'] = []): Row => ({ id: `${section}-${card.id}`, card, changes });
    const match = (rows: Row[]) => rows.filter(({ card }) => `${card.title} ${card.text}`.toLowerCase().includes(text));
    if (at === 2) return { first: false, empty: true, added: [], removed: [], modified: [], pinboards: [], known: boards };
    const [a, b, c, d, e, f, , h] = samples;
    return {
      first: at === backups.length - 1 && mode === 'previous',
      empty: false,
      added: match([row('added', a), row('added', c), row('added', f)]),
      removed: match([row('removed', e)]),
      modified: match([
        row('modified', d, [{ field: 'title', from: null, to: d.title }, { field: 'group', from: null, to: brand.name }]),
        row('modified', h, [{ field: 'pinned', from: '0', to: '1' }, { field: 'order', from: null, to: null }]),
        row('modified', b, [{ field: 'favorite', from: '1', to: '0' }]),
      ]),
      pinboards: [
        { old: null, new: brand },
        { old: { ...trip, name: 'Coast', colorHex: '#FACC15' }, new: trip },
      ].filter((change) => change.new.name.toLowerCase().includes(text)),
      known: boards,
    };
  },
  backUpNow: () => changeBackups([{ id: `backup-${++counter}`, createdAt: Date.now() / 1000, reason: 'manual' }, ...backups]),
  restoreRows: async (_, __, rows) => console.info('restore', rows),
  revertToBackup: () => changeBackups([{ id: `backup-${++counter}`, createdAt: Date.now() / 1000, reason: 'preRevert' }, ...backups]),
  deleteBackup: (id) => changeBackups(backups.filter((backup) => backup.id !== id)),
  deleteAllBackups: () => changeBackups([]),
  onBackupsChanged: async (run) => backupListeners.add(run),

  onChanged: async (run) => changed.add(run),
  onPanelShown: async (run) => addEventListener('demo-shown', run),
};
