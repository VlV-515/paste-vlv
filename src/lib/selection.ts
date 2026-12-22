/** Which cards are selected, and where they are on the strip. No screen needed here. */
export interface Selection {
  ids: ReadonlySet<string>;
  /** Card that the keyboard acts on. */
  focus: string | null;
  /** Where a range started. */
  anchor: string | null;
}

export const nothing: Selection = { ids: new Set(), focus: null, anchor: null };
export const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), max);

export const only = (id: string | undefined): Selection => (id ? { ids: new Set([id]), focus: id, anchor: id } : nothing);

export function toggle(now: Selection, list: string[], id: string): Selection {
  const ids = new Set(now.ids);
  if (!ids.delete(id)) return { ids: ids.add(id), focus: id, anchor: id };
  // Something stays selected, so the keyboard always has a target.
  if (!ids.size) return only(id);
  const focus = now.focus === id ? list.find((other) => ids.has(other))! : now.focus;
  return { ids, focus, anchor: focus };
}

/** Selects from the anchor to `id`. */
export function extend(now: Selection, list: string[], id: string): Selection {
  const from = list.indexOf(now.anchor ?? id);
  const to = list.indexOf(id);
  if (from < 0 || to < 0) return only(id);
  return { ids: new Set(list.slice(Math.min(from, to), Math.max(from, to) + 1)), focus: id, anchor: now.anchor ?? id };
}

export function step(now: Selection, list: string[], by: number, extending: boolean): Selection {
  if (!list.length) return nothing;
  const at = list.indexOf(now.focus ?? '');
  const id = list[at < 0 ? 0 : clamp(at + by, 0, list.length - 1)];
  return extending ? extend(now, list, id) : only(id);
}

export const all = (now: Selection, list: string[]): Selection =>
  list.length ? { ids: new Set(list), focus: now.focus ?? list[0], anchor: list[0] } : nothing;

/** After the list changes: keeps what is still there, or moves to the card that took its place. */
export function keep(now: Selection, before: string[], list: string[]): Selection {
  const still = new Set(list);
  const ids = [...now.ids].filter((id) => still.has(id));
  if (ids.length) {
    const focus = now.focus && still.has(now.focus) ? now.focus : ids[0];
    return { ids: new Set(ids), focus, anchor: now.anchor && still.has(now.anchor) ? now.anchor : focus };
  }
  const at = before.findIndex((id) => now.ids.has(id));
  return only(list[clamp(at, 0, Math.max(0, list.length - 1))]);
}

// The strip. Every card has the same width, so positions are only arithmetic.

export const CARD = 268;
export const GAP = 14;
export const PAD = 20;
const STEP = CARD + GAP;

export const left = (index: number) => PAD + index * STEP;
export const stripWidth = (count: number) => (count ? left(count) - GAP + PAD : 0);

/** Cards to draw: the visible ones and a few more on each side. */
export function visible(scroll: number, width: number, count: number): [number, number] {
  const first = Math.floor((scroll - PAD) / STEP) - 3;
  const last = Math.ceil((scroll + width - PAD) / STEP) + 3;
  return [clamp(first, 0, count), clamp(last, 0, count)];
}

/** Cards between two horizontal positions. */
export function between(a: number, b: number, count: number): [number, number] {
  const [from, to] = a < b ? [a, b] : [b, a];
  const first = Math.ceil((from - PAD - CARD) / STEP);
  const last = Math.floor((to - PAD) / STEP) + 1;
  return [clamp(first, 0, count), clamp(last, 0, count)];
}

/** Position where a dragged card would land: before the card with this index. */
export const slot = (x: number, count: number) => clamp(Math.round((x - PAD + GAP / 2) / STEP), 0, count);

/** Scroll needed to see a card whole, with part of the next one. */
export function reveal(index: number, scroll: number, width: number): number {
  const margin = Math.min(72, (width - CARD) / 2);
  return clamp(scroll, left(index) + CARD + margin - width, left(index) - margin);
}
