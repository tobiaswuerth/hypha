import { events, marks } from './digest.js';
import { clockOf, el, element, icon, linked, unchanged } from './draw.js';
import { cards, ended, outline, pieces, span, timing, titled } from './model.js';
import { tellDoing } from './panels.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').Pane} Pane */
/** @typedef {import('./digest.js').Entry} Entry */
/** @typedef {import('./digest.js').Mark} Mark */
/** @typedef {import('./model.js').Card} Card */

export const MOST_ROWS = 200;
export const NEAR_BOTTOM = 24;
export const INDENT_PX = 12;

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
 * @param {Mark} one
 */
function rowOfMark(view, one) {
  const { document } = view;
  const kind = `event mark ${one.kind}${one.status === '' ? '' : ` ${one.status}`}`;
  return el(
    document,
    'details',
    { class: kind },
    el(document, 'summary', {}, one.label),
    el(document, 'pre', {}, one.body),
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
function shownRows(view, pane) {
  const found = pane.all ? rows(view, pane, pane.lines) : pane.marks.map((one) => rowOfMark(view, one));
  return found.slice(-MOST_ROWS);
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function news(view, pane) {
  const shown = element(view.document, `news-${pane.run}`);
  shown.hidden = pane.follows;
  shown.textContent = pane.unseen === 0 ? '↓ follow' : `↓ ${pane.unseen} new`;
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
function pin(view, pane) {
  const list = element(view.document, `events-${pane.run}`);
  if (pane.follows) {
    pane.reading = false;
    list.scrollTop = list.scrollHeight;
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
function follow(view, pane) {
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
function watch(view, pane) {
  const list = element(view.document, `events-${pane.run}`);
  const observer = watchers.get(pane);
  observer.disconnect();
  observer.observe(list);
  for (const one of list.children) {
    observer.observe(one);
  }
}

/**
 * @param {Element} list
 * @param {number} most
 */
function trim(list, most) {
  while (list.childElementCount > most) {
    list.firstElementChild?.remove();
  }
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function seen(view, pane) {
  if (near(element(view.document, `events-${pane.run}`))) {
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
 * @param {string[]} lines
 */
function fill(view, pane, lines) {
  const list = element(view.document, `events-${pane.run}`);
  const before = pane.marks.length;
  const next = marks(
    pane.marks,
    lines.flatMap((line) => events(line, false)),
  );
  pane.marks = next.marks.slice(-MOST_ROWS);
  const gone = next.marks.length - pane.marks.length;
  let added = 0;
  if (pane.all) {
    const fresh = rows(view, pane, lines);
    list.append(...fresh);
    trim(list, MOST_ROWS);
    added = fresh.length;
  } else {
    const start = Math.max(0, next.from - gone);
    trim(list, Math.max(0, list.childElementCount - gone));
    while (list.childElementCount > start) {
      list.lastElementChild?.remove();
    }
    list.append(...pane.marks.slice(start).map((one) => rowOfMark(view, one)));
    added = Math.max(0, next.marks.length - before);
  }
  if (!pane.follows) {
    pane.unseen += added;
  }
  watch(view, pane);
  follow(view, pane);
  news(view, pane);
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function refill(view, pane) {
  const list = element(view.document, `events-${pane.run}`);
  const top = list.scrollTop;
  list.replaceChildren(...shownRows(view, pane));
  list.scrollTop = pane.follows ? list.scrollHeight : top;
  pane.unseen = 0;
  watch(view, pane);
  news(view, pane);
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @param {'all' | 'raw' | 'thinking'} key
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
    if (key === 'thinking') {
      element(view.document, `events-${pane.run}`).classList.toggle('quiet', !pane.thinking);
    }
    if (key !== 'thinking' || pane.all) {
      refill(view, pane);
    }
    if (key === 'all') {
      view.acts.paint();
    }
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
}

/**
 * @param {Snapshot} now
 * @param {Card[]} order
 * @param {Pane} pane
 * @returns {Card | { n: number, name: string, role: string, node: string, title: string, hue: number, state: '', live: boolean }}
 */
function cardOf(now, order, pane) {
  const found = order.find((one) => one.n === pane.run);
  return (
    found ?? { n: pane.run, ...titled(now, pane.run), title: '', hue: -1, state: '', live: timing(now, pane.run).live }
  );
}

/**
 * @param {View} view
 * @param {Snapshot} now
 * @param {Card[]} order
 * @param {Pane} pane
 */
function drawHead(view, now, order, pane) {
  const { document } = view;
  const one = cardOf(now, order, pane);
  const head = element(document, `head-${pane.run}`);
  if (unchanged(head, JSON.stringify([one, pane.all]))) {
    return;
  }
  const hue = one.hue < 0 ? '' : ` hue-${one.hue}`;
  element(document, `pane-${pane.run}`).className = `pane${hue}${one.live ? ' live' : ''}`;
  const close = el(
    document,
    'button',
    {
      type: 'button',
      class: 'close',
      title: `Close the trace of ${one.name}`,
      'aria-label': `Close the trace of ${one.name}`,
      onclick: () => view.acts.trace(pane.run),
    },
    '×',
  );
  const full = pane.all ? [toggle(view, pane, 'raw', 'as written')] : [];
  head.replaceChildren(
    ...(one.state === '' ? [] : [icon(document, one.state)]),
    el(document, 'strong', {}, one.name),
    el(
      document,
      'span',
      { class: 'task small muted' },
      `${one.role} `,
      linked(view, pieces(one.node)),
      ` ${one.title}`,
    ),
    clockOf(view, now, pane.run),
    toggle(view, pane, 'all', 'All'),
    toggle(view, pane, 'thinking', 'thinking'),
    ...full,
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
  for (const kind of ['wheel', 'touchmove', 'keydown']) {
    list.addEventListener(kind, () => lift(view, pane), { passive: true });
  }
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
  const order = cards(now, state.hues, state.panes, state.following);
  const place = (/** @type {Pane} */ pane) => {
    const at = order.findIndex((one) => one.n === pane.run);
    return at < 0 ? order.length : at;
  };
  const ordered = [...state.panes].sort((one, other) => place(one) - place(other));
  for (const [at, pane] of ordered.entries()) {
    if (holder.querySelector(`#pane-${pane.run}`) === null) {
      holder.append(build(view, pane));
      news(view, pane);
      drawStrip(view, pane);
    }
    pane.over = ended(now, pane.run);
    drawHead(view, now, order, pane);
    const shown = element(document, `pane-${pane.run}`);
    if (holder.children[at] !== shown) {
      holder.insertBefore(shown, holder.children[at] ?? null);
    }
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
  tellDoing(view, pane);
}

/** @param {View} view */
export function listenDock(view) {
  for (const kind of ['pointerup', 'pointercancel']) {
    view.document.addEventListener(kind, () => {
      for (const pane of view.state.panes) {
        pane.held = false;
      }
    });
  }
  element(view.document, 'dock-all').addEventListener('click', () =>
    Promise.all(view.state.panes.map((pane) => view.acts.trace(pane.run))),
  );
}
