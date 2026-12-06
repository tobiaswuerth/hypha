import { element } from './draw.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Pane} Pane */

export const NEAR_BOTTOM = 24;
const UPWARD = new Set(['ArrowUp', 'PageUp', 'Home']);

/** @param {Element} list */
function near(list) {
  return list.scrollHeight - list.scrollTop - list.clientHeight <= NEAR_BOTTOM;
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
export function news(view, pane) {
  const shown = element(view.document, `news-${pane.run}`);
  shown.hidden = pane.follows;
  shown.textContent = pane.unseen === 0 ? '↓ follow' : `↓ ${pane.unseen} new`;
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
export function jump(view, pane) {
  pane.follows = true;
  pin(view, pane);
  pane.unseen = 0;
  news(view, pane);
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function lift(view, pane) {
  if (!pane.reading) {
    pane.reading = true;
    view.host.requestAnimationFrame(() => {
      pane.reading = false;
    });
  }
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function away(view, pane) {
  if (pane.top > 0) {
    pane.follows = false;
    news(view, pane);
  }
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
export function pin(view, pane) {
  const list = element(view.document, `events-${pane.run}`);
  if (pane.follows) {
    pane.reading = false;
    list.scrollTop = list.scrollHeight;
    pane.top = list.scrollTop;
  }
}

const pending = new WeakMap();

/** @param {View} view */
function settle(view) {
  const panes = /** @type {Set<Pane>} */ (pending.get(view));
  pending.delete(view);
  for (const pane of panes) {
    if (view.state.panes.includes(pane)) {
      pin(view, pane);
    }
  }
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
export function follow(view, pane) {
  const waiting = pending.get(view);
  if (waiting === undefined) {
    pending.set(view, new Set([pane]));
    view.host.requestAnimationFrame(() => settle(view));
  } else {
    waiting.add(pane);
  }
}

const watchers = new WeakMap();

/**
 * @param {View} view
 * @param {Pane} pane
 */
export function watch(view, pane) {
  const list = element(view.document, `events-${pane.run}`);
  const observer = watchers.get(pane);
  observer.disconnect();
  observer.observe(list);
  for (const one of list.children) {
    observer.observe(one);
  }
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function seen(view, pane) {
  const list = element(view.document, `events-${pane.run}`);
  const down = list.scrollTop >= pane.top;
  pane.top = list.scrollTop;
  if (near(list) && down) {
    pane.follows = true;
    pane.unseen = 0;
    pane.held = false;
  } else if (pane.reading || pane.held) {
    pane.follows = false;
  } else if (pane.follows) {
    follow(view, pane);
  }
  news(view, pane);
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @param {Element} list
 */
export function wire(view, pane, list) {
  list.addEventListener('scroll', () => seen(view, pane));
  list.addEventListener(
    'wheel',
    (event) => (/** @type {WheelEvent} */ (event).deltaY < 0 ? away(view, pane) : lift(view, pane)),
    { passive: true },
  );
  list.addEventListener('keydown', (event) =>
    UPWARD.has(/** @type {KeyboardEvent} */ (event).key) ? away(view, pane) : lift(view, pane),
  );
  list.addEventListener('touchmove', () => lift(view, pane), { passive: true });
  list.addEventListener('pointerdown', () => {
    pane.held = true;
  });
  watchers.set(
    pane,
    new view.host.ResizeObserver(() => {
      pane.reading = false;
      follow(view, pane);
    }),
  );
}

/** @param {View} view */
export function listenPins(view) {
  for (const kind of ['pointerup', 'pointercancel']) {
    view.document.addEventListener(kind, () => {
      for (const pane of view.state.panes) {
        pane.held = false;
      }
    });
  }
}
