import { expect, it } from 'vitest';
import { shortcut } from './shortcut';

const press = (key: string, code: string, mods = '') => ({
  key,
  code,
  ctrlKey: mods.includes('⌃'),
  altKey: mods.includes('⌥'),
  shiftKey: mods.includes('⇧'),
  metaKey: mods.includes('⌘'),
});

it('reads the keys as the keyboard shows them', () => {
  expect(shortcut(press('Ñ', 'Semicolon', '⇧⌘'))).toEqual({ keys: 'shift+super+Semicolon', label: '⇧⌘Ñ' });
  expect(shortcut(press('å', 'KeyA', '⌥⌘'))).toEqual({ keys: 'alt+super+KeyA', label: '⌥⌘A' });
  expect(shortcut(press('!', 'Digit1', '⌃⇧'))).toEqual({ keys: 'control+shift+Digit1', label: '⌃⇧1' });
  expect(shortcut(press(' ', 'Space', '⌥'))).toEqual({ keys: 'alt+Space', label: '⌥Space' });
});

it('ignores what is not a whole shortcut', () => {
  expect(shortcut(press('Meta', 'MetaLeft', '⌘'))).toBeNull();
  expect(shortcut(press('a', 'KeyA'))).toBeNull();
  expect(shortcut(press('A', 'KeyA', '⇧'))).toBeNull();
});
