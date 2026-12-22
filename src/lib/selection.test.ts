import { describe, expect, it } from 'vitest';
import { all, between, CARD, extend, keep, left, nothing, only, reveal, slot, step, toggle, visible } from './selection';

const list = ['a', 'b', 'c', 'd', 'e'];
const ids = (selection: { ids: ReadonlySet<string> }) => [...selection.ids].sort().join('');

describe('selection', () => {
  it('moves with the keyboard and stops at the ends', () => {
    expect(step(only('a'), list, 1, false)).toEqual(only('b'));
    expect(step(only('e'), list, 1, false)).toEqual(only('e'));
    expect(step(nothing, list, 1, false)).toEqual(only('a'));
    expect(step(only('a'), [], 1, false)).toEqual(nothing);
  });

  it('grows and shrinks a range from where it started', () => {
    let now = only('b');
    now = step(now, list, 1, true);
    now = step(now, list, 1, true);
    expect(ids(now)).toBe('bcd');
    now = step(now, list, -1, true);
    expect(ids(now)).toBe('bc');
    expect(ids(extend(now, list, 'a'))).toBe('ab');
  });

  it('toggles cards but never leaves nothing selected', () => {
    const two = toggle(only('a'), list, 'c');
    expect(ids(two)).toBe('ac');
    expect(toggle(two, list, 'c')).toEqual({ ids: new Set(['a']), focus: 'a', anchor: 'a' });
    expect(toggle(only('a'), list, 'a')).toEqual(only('a'));
  });

  it('selects every card, however many there are', () => {
    const many = Array.from({ length: 1000 }, (_, i) => `card-${i}`);
    expect(all(only('card-7'), many)).toMatchObject({ focus: 'card-7' });
    expect(all(nothing, many).ids.size).toBe(1000);
  });

  it('goes to the next card after deleting', () => {
    expect(keep(only('b'), list, ['a', 'c', 'd', 'e'])).toEqual(only('c'));
    expect(keep(only('e'), list, ['a', 'b', 'c', 'd'])).toEqual(only('d'));
    expect(keep(only('a'), ['a'], [])).toEqual(nothing);
    expect(ids(keep(all(only('a'), list), list, ['b', 'e']))).toBe('be');
  });
});

describe('strip', () => {
  it('draws only what is near the screen', () => {
    expect(visible(0, 1000, 5)).toEqual([0, 5]);
    const [first, last] = visible(50_000, 1920, 1000);
    expect(left(first)).toBeLessThan(50_000);
    expect(left(last)).toBeGreaterThan(51_920);
    expect(last - first).toBeLessThan(20);
  });

  it('finds the cards a rectangle touches', () => {
    expect(between(left(1) + 5, left(2) + 5, 5)).toEqual([1, 3]);
    expect(between(left(2) + 5, left(1) + 5, 5)).toEqual([1, 3]);
    const gap = left(1) + CARD;
    expect(between(gap + 2, gap + 6, 5)).toEqual([2, 2]);
  });

  it('finds where a dragged card lands', () => {
    expect(slot(0, 5)).toBe(0);
    expect(slot(left(2) + CARD * 0.25, 5)).toBe(2);
    expect(slot(left(2) + CARD * 0.75, 5)).toBe(3);
    expect(slot(99_999, 5)).toBe(5);
  });

  it('scrolls only if the card is not visible', () => {
    expect(reveal(1, 0, 1500)).toBe(0);
    expect(reveal(9, 0, 1000)).toBeGreaterThan(0);
    expect(reveal(0, 900, 1000)).toBeLessThan(left(0));
  });
});
