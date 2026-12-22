/** Follows the pointer from a press. A drag starts after a few pixels, so clicks stay clicks. */
export interface Drag {
  move: (e: PointerEvent) => void;
  drop: (e: PointerEvent) => void;
  /** Always runs after a drag, dropped or not. */
  end: () => void;
  /** The pointer was released without dragging. */
  click?: () => void;
}

const DISTANCE = 5;

export function track(press: PointerEvent, drag: Drag) {
  let dragging = false;
  const listeners = new AbortController();
  const finish = () => {
    listeners.abort();
    if (dragging) drag.end();
  };
  const on = <K extends keyof WindowEventMap>(name: K, run: (e: WindowEventMap[K]) => void) =>
    addEventListener(name, run, { signal: listeners.signal, capture: true });

  on('pointermove', (e) => {
    dragging ||= Math.hypot(e.clientX - press.clientX, e.clientY - press.clientY) >= DISTANCE;
    if (dragging) drag.move(e);
  });
  on('pointerup', (e) => {
    if (dragging) drag.drop(e);
    else drag.click?.();
    finish();
  });
  on('pointercancel', finish);
  on('blur', finish);
  on('keydown', (e) => {
    if (e.key !== 'Escape' || !dragging) return;
    e.preventDefault();
    e.stopPropagation();
    finish();
  });
}

/** Group tab under the pointer. */
export const boardAt = (e: PointerEvent) =>
  document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>('[data-board]')?.dataset.board ?? null;
