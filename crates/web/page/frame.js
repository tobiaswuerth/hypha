import { el, element, refill } from './draw.js';
import { hide, reveal } from './hiding.js';
import { activate, groupOf, isSplit, NAMES, nameOf, present, ROW, shut, titleOf, toggled } from './tiles.js';
import { border } from './zones.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Area} Area */
/** @typedef {import('./types.js').Group} Group */
/** @typedef {import('./types.js').Split} Split */
/** @typedef {Map<string, HTMLElement>} Panels */
/** @typedef {'' | 'row' | 'column'} Axis */

const DETAIL = 'detail';
const TRACES = 'traces';
export const GROW = 1000;
const WHOLE = '1 1 0px';
const PERCENT = 100;
/** @type {[string, string]} */
const ACROSS = ['ArrowRight', 'ArrowLeft'];
/** @type {[string, string]} */
const DOWN = ['ArrowDown', 'ArrowUp'];
const HEADING = 'Fold this area to its heading';
const FOLDS = { row: 'Fold this area to a strip at its side', column: HEADING, '': HEADING };

/**
 * @param {Element} parent
 * @param {Element[]} wanted
 */
function mount(parent, wanted) {
  for (const [at, one] of wanted.entries()) {
    if (parent.children[at] !== one) {
      parent.insertBefore(one, parent.children[at] ?? null);
    }
  }
  while (parent.children.length > wanted.length) {
    parent.lastElementChild?.remove();
  }
}

/** @param {View} view */
async function changed(view) {
  arrange(view);
  view.acts.remap();
  await Promise.all([view.acts.keep(), view.acts.flow()]);
}

/**
 * @param {View} view
 * @param {string} name
 */
function select(view, name) {
  if (name !== DETAIL && groupOf(view.state.layout, DETAIL)?.panels.includes(name)) {
    view.state.before = name;
  }
  view.state.layout = reveal(view.state.layout, name);
  return changed(view);
}

/**
 * @param {View} view
 * @param {string} id
 */
function fold(view, id) {
  view.state.layout = toggled(view.state.layout, id);
  return changed(view);
}

/**
 * @param {View} view
 * @param {Group} one
 */
function seen(view, one) {
  return present(one, absent(view));
}

/**
 * @param {View} view
 * @param {Group} one
 * @param {string} name
 */
function tab(view, one, name) {
  const chosen = name === seen(view, one).active;
  const props = {
    type: 'button',
    role: 'tab',
    id: `tab-${name}`,
    'aria-controls': name,
    'aria-selected': String(chosen),
    tabindex: chosen ? '0' : '-1',
    'data-panel': name,
    onclick: () => select(view, name),
  };
  return el(view.document, 'button', props, titleOf(name));
}

/**
 * @param {View} view
 * @param {Group} one
 * @param {Axis} axis
 */
function heading(view, one, axis) {
  const { document } = view;
  const props = {
    type: 'button',
    class: 'group-fold',
    id: `fold-${one.id}`,
    'aria-expanded': String(!one.folded),
    title: one.folded ? 'Unfold this area' : FOLDS[axis],
    onclick: () => fold(view, one.id),
  };
  const orientation = one.folded && axis === ROW ? 'vertical' : 'horizontal';
  const tabs = el(document, 'div', {
    class: 'group-tabs',
    role: 'tablist',
    'aria-label': 'Panels',
    'aria-orientation': orientation,
  });
  tabs.append(...seen(view, one).panels.map((name) => tab(view, one, name)));
  return [tabs, el(document, 'button', props, one.folded ? '▸' : '▾')];
}

/** @param {Area} area */
function idOf(area) {
  return isSplit(area) ? `split-${area.id}` : `group-${area.id}`;
}

/**
 * @param {View} view
 * @param {Group} one
 * @param {Panels} held
 * @param {Axis} axis
 */
function drawGroup(view, one, held, axis) {
  const { document } = view;
  const id = idOf(one);
  const bar = el(document, 'div', { class: 'group-bar' });
  const body = el(document, 'div', { class: 'group-panels' });
  const made = document.getElementById(id) ?? el(document, 'section', { id, class: 'group' }, bar, body);
  const shown = seen(view, one);
  const kept = JSON.stringify([shown, one.folded, axis]);
  if (made.getAttribute('data-kept') !== kept) {
    made.setAttribute('data-kept', kept);
    refill(document, /** @type {Element} */ (made.firstElementChild), heading(view, one, axis));
  }
  made.setAttribute('data-group', one.id);
  made.classList.toggle('folded', one.folded);
  made.classList.toggle('strip', one.folded && axis === ROW);
  const panels = one.panels.map((name) => /** @type {HTMLElement} */ (held.get(name)));
  for (const panel of panels) {
    panel.setAttribute('role', 'tabpanel');
    panel.setAttribute('aria-labelledby', `tab-${panel.id}`);
    panel.hidden = one.folded || panel.id !== shown.active;
  }
  mount(/** @type {Element} */ (made.lastElementChild), panels);
  return made;
}

/**
 * @param {Area} area
 * @param {number} size
 */
function flexOf(area, size) {
  if (!shut(area)) {
    return `${size * GROW} 1 0px`;
  }
  return isSplit(area) ? '0 1 auto' : '0 0 auto';
}

/** @param {View} view */
function absent(view) {
  return view.state.chosen === '' ? DETAIL : '';
}

/**
 * @param {View} view
 * @param {Split} one
 * @param {number} at
 */
function splitter(view, one, at) {
  const { document } = view;
  const id = `bar-${one.id}-${at}`;
  const made = document.getElementById(id) ?? el(document, 'div', { id, class: 'splitter' });
  const ends = border(one, at);
  const [from, to] = ends ?? [at, at + 1];
  const [before, after] = /** @type {[Area, Area]} */ ([one.children.at(from), one.children.at(to)]);
  const [first, second] = /** @type {[number, number]} */ ([one.sizes.at(from), one.sizes.at(to)]);
  const attributes = {
    role: 'separator',
    tabindex: ends === null ? '-1' : '0',
    'aria-disabled': String(ends === null),
    'aria-orientation': one.split === 'row' ? 'vertical' : 'horizontal',
    'aria-valuemin': '0',
    'aria-valuemax': String(PERCENT),
    'aria-valuenow': String(Math.round(first * PERCENT)),
    'aria-label': `Resize ${nameOf(before, absent(view))} and ${nameOf(after, absent(view))}`,
    'data-split': one.id,
    'data-index': String(at),
    'data-before': idOf(before),
    'data-after': idOf(after),
    'data-first': String(first),
    'data-second': String(second),
  };
  for (const [name, value] of Object.entries(attributes)) {
    made.setAttribute(name, value);
  }
  return made;
}

/**
 * @param {View} view
 * @param {Split} one
 * @param {Panels} held
 */
function drawSplit(view, one, held) {
  const { document } = view;
  const id = idOf(one);
  const made = document.getElementById(id) ?? el(document, 'div', { id });
  made.className = `split ${one.split}`;
  const parts = one.children.map((child, at) => {
    const drawn = drawArea(view, child, held, one.split);
    drawn.style.flex = flexOf(child, /** @type {number} */ (one.sizes[at]));
    return drawn;
  });
  mount(
    made,
    parts.flatMap((part, at) => (at === 0 ? [part] : [splitter(view, one, at - 1), part])),
  );
  return made;
}

/**
 * @param {View} view
 * @param {Area} area
 * @param {Panels} held
 * @param {Axis} axis
 * @returns {HTMLElement}
 */
function drawArea(view, area, held, axis) {
  return isSplit(area) ? drawSplit(view, area, held) : drawGroup(view, area, held, axis);
}

/** @param {View} view */
function arrange(view) {
  const { state } = view;
  const tracing = state.panes.length > 0;
  if (tracing && !state.tracing) {
    state.layout = reveal(state.layout, TRACES);
  }
  state.tracing = tracing;
  const kept = JSON.stringify([state.layout, state.chosen === '']);
  if (kept !== state.arranged) {
    state.arranged = kept;
    const held = new Map(NAMES.map((name) => [name, element(view.document, name)]));
    const root = drawArea(view, state.layout.root, held, '');
    root.style.flex = WHOLE;
    mount(element(view.document, 'tiles'), [root]);
    const hidden = state.layout.hidden ?? [];
    mount(
      element(view.document, 'shelf'),
      hidden.map((name) => /** @type {HTMLElement} */ (held.get(name))),
    );
    drawMenu(view, hidden);
  }
}

/**
 * @param {View} view
 * @param {string} name
 */
function flip(view, name) {
  const { state } = view;
  const { layout } = state;
  const front = groupOf(layout, name);
  const next = layout.hidden?.includes(name) ? reveal(layout, name) : hide(layout, name);
  const lost = state.chosen !== '' && front?.active === name && front.panels.includes(DETAIL);
  state.layout = lost ? activate(next, DETAIL) : next;
  return changed(view);
}

/**
 * @param {View} view
 * @param {string[]} hidden
 */
function drawMenu(view, hidden) {
  const { document } = view;
  const list = element(document, 'panel-list');
  const listed = NAMES.filter((name) => name !== absent(view));
  const away = hidden.filter((name) => listed.includes(name));
  if ([...list.children].map((choice) => choice.getAttribute('data-panel')).join() !== listed.join()) {
    const made = listed.map((name) =>
      el(document, 'button', { type: 'button', 'data-panel': name, onclick: () => flip(view, name) }, titleOf(name)),
    );
    list.replaceChildren(...made);
  }
  const lone = listed.length - away.length === 1;
  for (const choice of list.children) {
    const name = String(choice.getAttribute('data-panel'));
    const shown = !hidden.includes(name);
    choice.setAttribute('aria-pressed', String(shown));
    choice.setAttribute('title', shown ? `Hide ${titleOf(name)}` : `Show ${titleOf(name)} again`);
    choice.toggleAttribute('disabled', lone && shown);
  }
  element(document, 'panels').textContent = away.length > 0 ? `Panels · ${away.length} hidden` : 'Panels';
}

/**
 * @param {View} view
 * @param {boolean} open
 */
function showMenu(view, open) {
  element(view.document, 'panel-list').hidden = !open;
  element(view.document, 'panels').setAttribute('aria-expanded', String(open));
}

/** @param {View} view */
function closeMenu(view) {
  showMenu(view, false);
}

/**
 * @param {View} view
 * @param {string} name
 */
function showPanel(view, name) {
  view.state.layout = reveal(view.state.layout, name);
  arrange(view);
}

/**
 * @param {View} view
 * @param {globalThis.KeyboardEvent} event
 */
function walk(view, event) {
  const chosen = /** @type {Element} */ (event.target).closest('[role="tab"]');
  if (chosen === null) {
    return;
  }
  const list = /** @type {Element} */ (chosen.parentElement);
  const tabs = /** @type {HTMLElement[]} */ ([...list.children]);
  const at = tabs.indexOf(/** @type {HTMLElement} */ (chosen));
  const [ahead, back] = list.getAttribute('aria-orientation') === 'vertical' ? DOWN : ACROSS;
  const ways = new Map([
    [ahead, tabs.at((at + 1) % tabs.length)],
    [back, tabs.at(at - 1)],
    ['Home', tabs.at(0)],
    ['End', tabs.at(-1)],
  ]);
  const next = ways.get(event.key);
  if (next === undefined) {
    return;
  }
  event.preventDefault();
  if (list.closest('.group')?.classList.contains('folded')) {
    for (const each of tabs) {
      each.setAttribute('tabindex', each === next ? '0' : '-1');
    }
    next.focus();
    return;
  }
  const name = String(next.getAttribute('data-panel'));
  select(view, name);
  element(view.document, `tab-${name}`).focus();
}

/** @param {View} view */
function listenFrame(view) {
  const { document } = view;
  element(document, 'tiles').addEventListener('keydown', (event) => walk(view, /** @type {KeyboardEvent} */ (event)));
  listenMenu(view);
  arrange(view);
}

/** @param {View} view */
function listenMenu(view) {
  const { document } = view;
  const menu = element(document, 'panel-menu');
  const open = () => !element(document, 'panel-list').hasAttribute('hidden');
  element(document, 'panels').addEventListener('click', () => showMenu(view, !open()));
  document.addEventListener('pointerdown', (event) => {
    if (!menu.contains(/** @type {Node} */ (event.target))) {
      showMenu(view, false);
    }
  });
  menu.addEventListener('focusout', (event) => {
    if (!menu.contains(/** @type {Node | null} */ (/** @type {FocusEvent} */ (event).relatedTarget))) {
      showMenu(view, false);
    }
  });
  menu.addEventListener('keydown', (event) => {
    if (/** @type {KeyboardEvent} */ (event).key === 'Escape' && open()) {
      event.stopPropagation();
      showMenu(view, false);
      element(document, 'panels').focus();
    }
  });
}

export { arrange, closeMenu, listenFrame, showPanel };
