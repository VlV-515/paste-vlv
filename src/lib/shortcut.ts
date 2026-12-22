/** Turns pressed keys into a global shortcut: what the system registers and what people read. */
export type Press = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>;

const NAMES: Record<string, string> = {
  Space: 'Space',
  Enter: '⏎',
  Tab: '⇥',
  Backspace: '⌫',
  Delete: '⌦',
  ArrowLeft: '←',
  ArrowRight: '→',
  ArrowUp: '↑',
  ArrowDown: '↓',
};

/** `null` while only modifiers are down, or if the keys would get in the way of typing. */
export function shortcut(press: Press): { keys: string; label: string } | null {
  const { key, code } = press;
  if (!code || /^(Control|Alt|Shift|Meta|CapsLock|Fn)/.test(code)) return null;
  const isFunction = /^F\d+$/.test(code);
  if (!isFunction && !press.ctrlKey && !press.altKey && !press.metaKey) return null;
  const modifiers: [boolean, string, string][] = [
    [press.ctrlKey, 'control', '⌃'],
    [press.altKey, 'alt', '⌥'],
    [press.shiftKey, 'shift', '⇧'],
    [press.metaKey, 'super', '⌘'],
  ];
  const down = modifiers.filter(([on]) => on);
  if (!down.length) return null;
  return {
    keys: [...down.map(([, name]) => name), code].join('+'),
    label: down.map(([, , sign]) => sign).join('') + name(key, code, press.altKey),
  };
}

function name(key: string, code: string, alt: boolean): string {
  if (NAMES[code]) return NAMES[code];
  const digit = /^Digit(\d)$/.exec(code);
  if (digit) return digit[1];
  // Option changes the letter, so only the place on the keyboard is left.
  const letter = /^Key([A-Z])$/.exec(code);
  if (alt && letter) return letter[1];
  return key.length === 1 ? key.toUpperCase() : key === 'Dead' ? code : key;
}
