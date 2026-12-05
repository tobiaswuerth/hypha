import { events } from './digest.js';
import { clockOf, el, element, linked } from './draw.js';
import { ended, outline, pieces, span, timing, titled } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').Pane} Pane */
/** @typedef {import('./digest.js').Entry} Entry */

export const KEPT = 'hypha.dock';
export const MOST_ROWS = 2000;
export const NEAR_BOTTOM = 24;
export const LEAST_HEIGHT = 140;
export const LEAVE_ABOVE = 200;
export const NUDGE = 24;
export const INDENT_PX = 12;
const NUDGES = { ArrowUp: NUDGE, ArrowDown: -NUDGE };

/** @param {Element} list */
function near(list) {
  return list.scrollHeight - list.scrollTop - list.clientHeight <= NEAR_BOTTOM;
}

/**
 * @param {View} view
 * @param {Entry} entry
 */
function row(view, entry) {
  const { document } = view;
  const kind = `event ${entry.kind}${entry.error ? ' error' : ''}`;
  if (entry.body === '') {
    return el(document, 'div', { class: kind }, entry.head);
  }
  return el(
    document,
    'details',
    { class: kind },
    el(document, 'summary', {}, entry.head),
    el(document, 'pre', {}, entry.body),
  );
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @param {string[]} lines
 */
function rows(view, pane, lines) {
  return lines
    .flatMap((line) => events(line, pane.raw))
    .filter((entry) => pane.thinking || entry.kind !== 'thinking')
    .map((entry) => row(view, entry));
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function news(view, pane) {
  const shown = element(view.document, `news-${pane.run}`);
  shown.hidden = pane.unseen === 0;
  shown.textContent = `↓ ${pane.unseen} new`;
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function jump(view, pane) {
  pane.follows = true;
  pin(view, pane);
  pane.unseen = 0;
  news(view, pane);
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function pin(view, pane) {
  const list = element(view.document, `events-${pane.run}`);
  if (pane.follows) {
    list.scrollTop = list.scrollHeight;
  }
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function seen(view, pane) {
  pane.follows = near(element(view.document, `events-${pane.run}`));
  if (pane.follows) {
    pane.unseen = 0;
    news(view, pane);
  }
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @param {string[]} lines
 */
function fill(view, pane, lines) {
  const list = element(view.document, `events-${pane.run}`);
  const added = rows(view, pane, lines);
  list.append(...added);
  for (const old of [...list.children].slice(0, Math.max(0, list.childElementCount - MOST_ROWS))) {
    old.remove();
  }
  if (!pane.follows) {
    pane.unseen += added.length;
  }
  pin(view, pane);
  news(view, pane);
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function refill(view, pane) {
  const list = element(view.document, `events-${pane.run}`);
  const top = list.scrollTop;
  list.replaceChildren(...rows(view, pane, pane.lines).slice(-MOST_ROWS));
  list.scrollTop = pane.follows ? list.scrollHeight : top;
  pane.unseen = 0;
  news(view, pane);
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @param {'raw' | 'thinking'} key
 * @param {string} label
 */
function toggle(view, pane, key, label) {
  const made = el(view.document, 'button', { type: 'button' }, label);
  const set = () => {
    made.classList.toggle('on', pane[key]);
    made.setAttribute('aria-pressed', String(pane[key]));
  };
  set();
  made.addEventListener('click', () => {
    pane[key] = !pane[key];
    set();
    refill(view, pane);
  });
  return made;
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @returns {(Node | string)[]}
 */
function chips(view, pane) {
  const { document } = view;
  if (pane.failed !== '') {
    return [el(document, 'span', { class: 'trouble' }, pane.failed)];
  }
  if (pane.processes === undefined) {
    return [];
  }
  if (pane.processes.length === 0) {
    return [el(document, 'span', { class: 'muted' }, 'no process running')];
  }
  return outline(pane.processes).map((one) => {
    const chip = el(document, 'div', { class: 'chip' }, `${one.name} ${one.pid} · ${span(one.seconds)}`);
    chip.style.marginLeft = `${one.depth * INDENT_PX}px`;
    return chip;
  });
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
export function drawStrip(view, pane) {
  const strip = element(view.document, `strip-${pane.run}`);
  const shown = chips(view, pane);
  strip.hidden = shown.length === 0;
  strip.replaceChildren(...shown);
  pin(view, pane);
}

/**
 * @param {View} view
 * @param {Snapshot} now
 * @param {Pane} pane
 */
function drawHead(view, now, pane) {
  const { document } = view;
  const title = titled(now, pane.run);
  element(document, `pane-${pane.run}`).classList.toggle('live', timing(now, pane.run).live);
  const close = el(
    document,
    'button',
    {
      type: 'button',
      class: 'close',
      title: `Close the trace of ${title.name}`,
      'aria-label': `Close the trace of ${title.name}`,
      onclick: () => view.acts.trace(pane.run),
    },
    '×',
  );
  element(document, `head-${pane.run}`).replaceChildren(
    el(document, 'strong', {}, title.name),
    el(document, 'span', { class: 'small muted' }, `${title.role} `, linked(view, pieces(title.node))),
    clockOf(view, now, pane.run),
    toggle(view, pane, 'raw', 'as written'),
    toggle(view, pane, 'thinking', 'thinking'),
    close,
  );
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function build(view, pane) {
  const { document } = view;
  const { run } = pane;
  const list = el(document, 'div', {
    id: `events-${run}`,
    class: 'events',
    tabindex: '0',
    onscroll: () => seen(view, pane),
  });
  const more = el(document, 'button', {
    type: 'button',
    id: `news-${run}`,
    class: 'news',
    onclick: () => jump(view, pane),
  });
  return el(
    document,
    'div',
    { id: `pane-${run}`, class: 'pane' },
    el(document, 'div', { id: `head-${run}`, class: 'head' }),
    el(document, 'div', { id: `strip-${run}`, class: 'strip' }),
    list,
    more,
  );
}

/**
 * @param {View} view
 * @param {Snapshot} now
 */
export function drawDock(view, now) {
  const { document, state } = view;
  const holder = element(document, 'panes');
  const open = new Set(state.panes.map((pane) => `pane-${pane.run}`));
  for (const shown of [...holder.children].filter((one) => !open.has(one.id))) {
    shown.remove();
  }
  for (const pane of state.panes) {
    if (holder.querySelector(`#pane-${pane.run}`) === null) {
      holder.append(build(view, pane));
      news(view, pane);
      drawStrip(view, pane);
    }
    pane.over = ended(now, pane.run);
    drawHead(view, now, pane);
  }
  element(document, 'dock').hidden = state.panes.length === 0;
}

/** @param {View} view */
export function clearDock(view) {
  element(view.document, 'panes').replaceChildren();
  element(view.document, 'dock').hidden = true;
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @param {string[]} lines
 */
export function take(view, pane, lines) {
  fill(view, pane, lines);
  drawStrip(view, pane);
}

/** @param {View} view */
export function sizeDock(view) {
  const { document, state } = view;
  const room = document.documentElement.clientHeight - LEAVE_ABOVE;
  state.dock = state.dock === 0 ? 0 : Math.round(Math.max(LEAST_HEIGHT, Math.min(state.dock, room)));
  element(document, 'dock').style.height = state.dock === 0 ? '' : `${state.dock}px`;
}

/**
 * @param {Storage} storage
 * @returns {number}
 */
export function remembered(storage) {
  const kept = Number(storage.getItem(KEPT));
  return Number.isFinite(kept) ? kept : 0;
}

/**
 * @param {View} view
 * @param {number} height
 */
function resize(view, height) {
  view.state.dock = height;
  sizeDock(view);
}

/** @param {View} view */
export function listenDock(view) {
  const { document, state, host } = view;
  const [dock, grip] = [element(document, 'dock'), element(document, 'dock-grip')];
  const keep = () => host.localStorage.setItem(KEPT, String(state.dock));
  element(document, 'dock-all').addEventListener('click', () =>
    Promise.all(state.panes.map((pane) => view.acts.trace(pane.run))),
  );
  grip.addEventListener('mousedown', (event) => {
    state.sizing = { y: event.clientY, height: dock.offsetHeight };
    event.preventDefault();
  });
  document.addEventListener('mousemove', (event) => {
    if (state.sizing !== null) {
      resize(view, state.sizing.height + state.sizing.y - event.clientY);
    }
  });
  document.addEventListener('mouseup', () => {
    if (state.sizing !== null) {
      state.sizing = null;
      keep();
    }
  });
  grip.addEventListener('keydown', (event) => {
    const by = NUDGES[/** @type {keyof typeof NUDGES} */ (event.key)];
    if (by !== undefined) {
      event.preventDefault();
      resize(view, dock.offsetHeight + by);
      keep();
    }
  });
}
