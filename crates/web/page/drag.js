import { element } from './draw.js';
import { arrange, GROW } from './frame.js';
import { move, ROOT } from './tiles.js';
import { pair, portion, resize, zoneOf } from './zones.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Bounds} Bounds */
/** @typedef {import('./types.js').Drop} Drop */
/** @typedef {import('./types.js').Moving} Moving */
/** @typedef {import('./types.js').Zone} Zone */
/** @typedef {import('./types.js').Place} Place */

const MOVE_PX = 5;
const LEAST_PX = 96;
const EDGE_PX = 16;
const STEP = 0.02;
const BIG_STEP = 0.1;
const KEY_LEAST = 0.05;
/** @type {Record<string, ['row' | 'column', number]>} */
const KEYS = {
  ArrowLeft: ['row', -1],
  ArrowRight: ['row', 1],
  ArrowUp: ['column', -1],
  ArrowDown: ['column', 1],
};

/**
 * @param {Bounds} stage
 * @param {number} x
 * @param {number} y
 * @returns {Zone | null}
 */
function edgeOf(stage, x, y) {
  if (stage.width <= 0 || stage.height <= 0) {
    return null;
  }
  /** @type {[Zone, number][]} */
  const near = [
    ['left', x - stage.left],
    ['right', stage.left + stage.width - x],
    ['top', y - stage.top],
    ['bottom', stage.top + stage.height - y],
  ];
  return near.find(([, away]) => away < EDGE_PX)?.[0] ?? null;
}

/**
 * @param {View} view
 * @param {Moving} one
 * @returns {Drop | null}
 */
function aim(view, one) {
  const stage = element(view.document, 'tiles').getBoundingClientRect();
  const [x, y] = one.at;
  const edge = edgeOf(stage, x, y);
  if (edge !== null) {
    return { group: ROOT, zone: edge };
  }
  const group = one.over?.closest('.group') ?? null;
  if (group === null) {
    return null;
  }
  const bar = one.over?.closest('.group-bar') !== null;
  return { group: String(group.getAttribute('data-group')), zone: zoneOf(group.getBoundingClientRect(), x, y, bar) };
}

/**
 * @param {View} view
 * @param {Drop} drop
 */
function cover(view, drop) {
  const { document } = view;
  const stage = element(document, 'tiles').getBoundingClientRect();
  const group = document.getElementById(`group-${drop.group}`);
  const box = portion(
    drop.group === ROOT ? stage : /** @type {HTMLElement} */ (group).getBoundingClientRect(),
    drop.zone,
    drop.group === ROOT,
  );
  const origin = element(document, 'view').getBoundingClientRect();
  const { style } = element(document, 'drop');
  style.left = `${box.left - origin.left}px`;
  style.top = `${box.top - origin.top}px`;
  style.width = `${box.width}px`;
  style.height = `${box.height}px`;
}

/**
 * @param {View} view
 * @param {Moving} one
 */
function outline(view, one) {
  const drop = element(view.document, 'drop');
  one.target = aim(view, one);
  const where = one.target === null ? '' : `${one.target.group}/${one.target.zone}`;
  drop.hidden = one.target === null;
  if (one.target !== null && where !== one.where) {
    cover(view, one.target);
  }
  one.where = where;
}

/** @param {View} view */
function dropped(view) {
  const { state, document } = view;
  state.moving = null;
  document.body.classList.remove('moving');
  element(document, 'drop').hidden = true;
}

/**
 * @param {View} view
 * @param {number} x
 * @param {number} y
 * @param {EventTarget | null} over
 */
function reach(view, x, y, over) {
  const one = view.state.moving;
  if (one === null) {
    return;
  }
  if (!one.live && Math.hypot(x - one.from[0], y - one.from[1]) < MOVE_PX) {
    return;
  }
  if (!one.live) {
    one.live = true;
    view.document.body.classList.add('moving');
  }
  Object.assign(one, { at: [x, y], over: /** @type {Element | null} */ (over) });
  if (!one.queued) {
    one.queued = true;
    view.host.requestAnimationFrame(() => {
      one.queued = false;
      if (view.state.moving === one) {
        outline(view, one);
      }
    });
  }
}

/** @param {View} view */
function stretch(view) {
  const { sizing } = view.state;
  if (sizing === null) {
    return;
  }
  const { before, after, sizes, from, at, unit, least } = sizing;
  sizing.now = pair(sizes[0], sizes[1], (at - from) / unit, least);
  before.style.flexGrow = String(sizing.now[0] * GROW);
  after.style.flexGrow = String(sizing.now[1] * GROW);
}

/**
 * @param {View} view
 * @param {number} x
 * @param {number} y
 */
function slide(view, x, y) {
  const { sizing } = view.state;
  if (sizing === null) {
    return;
  }
  sizing.at = sizing.row ? x : y;
  if (!sizing.queued) {
    sizing.queued = true;
    view.host.requestAnimationFrame(() => {
      sizing.queued = false;
      stretch(view);
    });
  }
}

/** @param {View} view */
function changed(view) {
  arrange(view);
  view.acts.remap();
  return view.acts.keep();
}

/**
 * @param {View} view
 * @param {globalThis.PointerEvent} event
 * @param {Element} bar
 */
function grab(view, event, bar) {
  const { state, document } = view;
  if (bar.getAttribute('aria-disabled') === 'true') {
    return;
  }
  const [before, after] = /** @type {[HTMLElement, HTMLElement]} */ ([
    document.getElementById(String(bar.getAttribute('data-before'))),
    document.getElementById(String(bar.getAttribute('data-after'))),
  ]);
  const row = /** @type {Element} */ (bar.parentElement).classList.contains('row');
  const length = (/** @type {Element} */ one) => one.getBoundingClientRect()[row ? 'width' : 'height'];
  const total = length(before) + length(after);
  const sizes = /** @type {[number, number]} */ ([
    Number(bar.getAttribute('data-first')),
    Number(bar.getAttribute('data-second')),
  ]);
  if (total <= 0) {
    return;
  }
  const unit = total / (sizes[0] + sizes[1]);
  const from = row ? event.clientX : event.clientY;
  state.sizing = {
    split: String(bar.getAttribute('data-split')),
    index: Number(bar.getAttribute('data-index')),
    row,
    from,
    unit,
    least: LEAST_PX / unit,
    sizes,
    now: sizes,
    before,
    after,
    at: from,
    queued: false,
  };
  document.body.classList.add(row ? 'sizing-row' : 'sizing-column');
}

/**
 * @param {View} view
 * @param {globalThis.PointerEvent} event
 */
function press(view, event) {
  view.state.dropped = false;
  const target = /** @type {Element} */ (event.target);
  const tab = target.closest('[role="tab"]');
  const bar = target.closest('.splitter');
  if (event.button !== 0) {
    return;
  }
  if (tab !== null) {
    /** @type {Place} */
    const from = [event.clientX, event.clientY];
    const panel = String(tab.getAttribute('data-panel'));
    view.state.moving = { panel, from, at: from, over: null, live: false, target: null, where: '', queued: false };
  } else if (bar !== null) {
    grab(view, event, bar);
  }
}

/** @param {View} view */
function release(view) {
  const { state, document } = view;
  const { sizing, moving } = state;
  if (sizing !== null) {
    stretch(view);
    state.sizing = null;
    document.body.classList.remove('sizing-row', 'sizing-column');
    const [before] = sizing.sizes;
    if (sizing.now[0] !== before) {
      state.layout = resize(state.layout, sizing, sizing.now[0] - before, sizing.least);
      changed(view);
    }
  }
  if (moving !== null) {
    dropped(view);
    state.dropped = moving.live;
    const target = moving.live ? aim(view, moving) : null;
    const next = target === null ? state.layout : move(state.layout, moving.panel, target.group, target.zone);
    if (next !== state.layout) {
      state.layout = next;
      changed(view);
    }
  }
}

/** @param {View} view */
function cancel(view) {
  const { state, document } = view;
  const { sizing } = state;
  if (sizing !== null) {
    sizing.before.style.flexGrow = String(sizing.sizes[0] * GROW);
    sizing.after.style.flexGrow = String(sizing.sizes[1] * GROW);
    state.sizing = null;
    document.body.classList.remove('sizing-row', 'sizing-column');
  }
  if (state.moving !== null) {
    state.dropped = state.moving.live;
    dropped(view);
  }
}

/**
 * @param {View} view
 * @param {globalThis.KeyboardEvent} event
 */
function nudge(view, event) {
  const bar = /** @type {Element} */ (event.target).closest('.splitter');
  const way = KEYS[event.key];
  if (bar === null || way === undefined || bar.getAttribute('aria-disabled') === 'true') {
    return;
  }
  const row = /** @type {Element} */ (bar.parentElement).classList.contains('row');
  if ((way[0] === 'row') !== row) {
    return;
  }
  event.preventDefault();
  const step = (event.shiftKey ? BIG_STEP : STEP) * way[1];
  const [id, index] = [String(bar.getAttribute('data-split')), Number(bar.getAttribute('data-index'))];
  view.state.layout = resize(view.state.layout, { split: id, index }, step, KEY_LEAST);
  changed(view);
}

/** @param {View} view */
function listenDrag(view) {
  const { document, state } = view;
  const tiles = element(document, 'tiles');
  /**
   * @param {string} kind
   * @param {(event: any) => void} heard
   */
  const on = (kind, heard) => document.addEventListener(kind, heard);
  tiles.addEventListener('pointerdown', (event) => press(view, /** @type {PointerEvent} */ (event)));
  tiles.addEventListener('keydown', (event) => nudge(view, /** @type {KeyboardEvent} */ (event)));
  tiles.addEventListener(
    'click',
    (event) => {
      if (state.dropped) {
        state.dropped = false;
        event.stopPropagation();
        event.preventDefault();
      }
    },
    true,
  );
  on('pointermove', (event) => {
    reach(view, event.clientX, event.clientY, event.target);
    slide(view, event.clientX, event.clientY);
  });
  on('pointerup', () => release(view));
  on('pointercancel', () => cancel(view));
  on('keydown', (event) => {
    if (event.key === 'Escape') {
      cancel(view);
    }
  });
}

export { listenDrag };
