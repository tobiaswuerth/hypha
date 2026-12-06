import { el, element, field } from './draw.js';
import { hide, reveal } from './hiding.js';
import { activate, groupOf, groups, isSplit, NAMES, titleOf, toggled } from './tiles.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Area} Area */
/** @typedef {import('./types.js').Group} Group */
/** @typedef {import('./types.js').Split} Split */
/** @typedef {Map<string, HTMLElement>} Panels */

const DETAIL = 'detail';
const TRACES = 'traces';
const SCHEDULER = 'drive';
export const GROW = 1000;
const WHOLE = '1 1 0px';
const PERCENT = 100;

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
 * @param {string} name
 */
function tab(view, one, name) {
  const chosen = name === one.active;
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
 */
function heading(view, one) {
  const { document } = view;
  const props = {
    type: 'button',
    class: 'group-fold',
    'aria-expanded': String(!one.folded),
    title: one.folded ? 'Unfold this area' : 'Fold this area to its heading',
    onclick: () => fold(view, one.id),
  };
  const tabs = el(document, 'div', { class: 'group-tabs', role: 'tablist', 'aria-label': 'Panels' });
  tabs.append(...one.panels.map((name) => tab(view, one, name)));
  return [tabs, el(document, 'button', props, one.folded ? '▸' : '▾')];
}

/**
 * @param {View} view
 * @param {Group} one
 * @param {Panels} held
 */
function drawGroup(view, one, held) {
  const { document } = view;
  const id = `group-${one.id}`;
  const bar = el(document, 'div', { class: 'group-bar' });
  const body = el(document, 'div', { class: 'group-panels' });
  const made = document.getElementById(id) ?? el(document, 'section', { id, class: 'group' }, bar, body);
  const kept = JSON.stringify([one.panels, one.active, one.folded]);
  if (made.getAttribute('data-kept') !== kept) {
    made.setAttribute('data-kept', kept);
    made.firstElementChild?.replaceChildren(...heading(view, one));
  }
  made.setAttribute('data-group', one.id);
  made.classList.toggle('folded', one.folded);
  const panels = one.panels.map((name) => /** @type {HTMLElement} */ (held.get(name)));
  for (const panel of panels) {
    panel.setAttribute('role', 'tabpanel');
    panel.setAttribute('aria-labelledby', `tab-${panel.id}`);
    panel.hidden = one.folded || panel.id !== one.active;
  }
  mount(/** @type {Element} */ (made.lastElementChild), panels);
  return made;
}

/**
 * @param {Area} area
 * @param {number} size
 */
function flexOf(area, size) {
  return !isSplit(area) && area.folded ? '0 0 auto' : `${size * GROW} 1 0px`;
}

/** @param {Area} area */
function nameOf(area) {
  const [first] = /** @type {[Group]} */ (groups(area));
  return titleOf(first.active);
}

/**
 * @param {View} view
 * @param {Split} one
 * @param {number} at
 */
function splitter(view, one, at) {
  const { document } = view;
  const id = `bar-${one.id}-${at}`;
  const made = document.getElementById(id) ?? el(document, 'div', { id, class: 'splitter', tabindex: '0' });
  const [before, after] = /** @type {[Area, Area]} */ (one.children.slice(at, at + 2));
  const [first, second] = /** @type {[number, number]} */ (one.sizes.slice(at, at + 2));
  const attributes = {
    role: 'separator',
    'aria-orientation': one.split === 'row' ? 'vertical' : 'horizontal',
    'aria-valuemin': '0',
    'aria-valuemax': String(PERCENT),
    'aria-valuenow': String(Math.round(first * PERCENT)),
    'aria-label': `Resize ${nameOf(before)} and ${nameOf(after)}`,
    'data-split': one.id,
    'data-index': String(at),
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
  const id = `split-${one.id}`;
  const made = document.getElementById(id) ?? el(document, 'div', { id });
  made.className = `split ${one.split}`;
  const parts = one.children.map((child, at) => {
    const drawn = drawArea(view, child, held);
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
 * @returns {HTMLElement}
 */
function drawArea(view, area, held) {
  return isSplit(area) ? drawSplit(view, area, held) : drawGroup(view, area, held);
}

/** @param {View} view */
function arrange(view) {
  const { state } = view;
  const tracing = state.panes.length > 0;
  if (tracing && !state.tracing) {
    state.layout = reveal(state.layout, TRACES);
  }
  state.tracing = tracing;
  const kept = JSON.stringify(state.layout);
  if (kept !== state.arranged) {
    state.arranged = kept;
    const held = new Map(NAMES.map((name) => [name, element(view.document, name)]));
    const root = drawArea(view, state.layout.root, held);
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
  const lost = state.node && front?.active === name && front.panels.includes(DETAIL);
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
  if (list.children.length !== NAMES.length) {
    const made = NAMES.map((name) =>
      el(document, 'button', { type: 'button', 'data-panel': name, onclick: () => flip(view, name) }, titleOf(name)),
    );
    list.replaceChildren(...made);
  }
  const lone = NAMES.length - hidden.length === 1;
  for (const choice of list.children) {
    const name = String(choice.getAttribute('data-panel'));
    const shown = !hidden.includes(name);
    choice.setAttribute('aria-pressed', String(shown));
    choice.setAttribute('title', shown ? `Hide ${titleOf(name)}` : `Show ${titleOf(name)} again`);
    choice.toggleAttribute('disabled', lone && shown);
  }
  element(document, 'panels').textContent = hidden.length > 0 ? `Panels · ${hidden.length} hidden` : 'Panels';
}

/**
 * @param {View} view
 * @param {boolean} open
 */
function showMenu(view, open) {
  element(view.document, 'panel-list').hidden = !open;
  element(view.document, 'panels').setAttribute('aria-expanded', String(open));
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
 * @param {boolean} shown
 */
function showForm(view, shown) {
  const { document } = view;
  element(document, 'adding').hidden = !shown;
  element(document, 'plus').setAttribute('aria-expanded', String(shown));
  if (shown) {
    field(document, 'folder').focus();
  }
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
  const tabs = [.../** @type {Element} */ (chosen.parentElement).children];
  const at = tabs.indexOf(chosen);
  const ways = new Map([
    ['ArrowRight', tabs[(at + 1) % tabs.length]],
    ['ArrowLeft', tabs[(at + tabs.length - 1) % tabs.length]],
    ['Home', tabs[0]],
    ['End', tabs.at(-1)],
  ]);
  const next = ways.get(event.key)?.getAttribute('data-panel');
  if (next === undefined || next === null) {
    return;
  }
  event.preventDefault();
  select(view, next);
  element(view.document, `tab-${next}`).focus();
}

/** @param {View} view */
function listenFrame(view) {
  const { document } = view;
  element(document, 'tiles').addEventListener('keydown', (event) => walk(view, /** @type {KeyboardEvent} */ (event)));
  element(document, 'plus').addEventListener('click', () =>
    showForm(view, element(document, 'adding').hasAttribute('hidden')),
  );
  listenMenu(view);
  element(document, 'setup-show').addEventListener('click', () => showPanel(view, SCHEDULER));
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

export { arrange, listenFrame, showForm, showPanel };
