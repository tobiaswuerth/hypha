import { element, field } from './draw.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Side} Side */

const SIDE = 'hypha.side';
const NODE = 'detail';
const KEPT = ['knowledge', 'shifts', 'activity', 'setup'];
const TABS = [...KEPT, NODE];
const USUAL = 'knowledge';

/**
 * @param {Storage} storage
 * @returns {Side}
 */
function sideKept(storage) {
  let kept = {};
  try {
    kept = JSON.parse(storage.getItem(SIDE) ?? '{}') ?? {};
  } catch {
    kept = {};
  }
  const { open, tab } = /** @type {Record<string, unknown>} */ (kept);
  const wanted = KEPT.find((name) => name === tab) ?? USUAL;
  return { open: typeof open === 'boolean' ? open : true, tab: wanted, kept: wanted, node: false };
}

/** @param {View} view */
function paintSide(view) {
  const { document, state } = view;
  const { open, tab, node } = state.side;
  element(document, 'side').classList.toggle('collapsed', !open);
  element(document, 'tabs').hidden = !open;
  const toggle = element(document, 'side-toggle');
  toggle.setAttribute('aria-expanded', String(open));
  toggle.textContent = open ? '»' : '«';
  toggle.title = open ? 'Fold the panel away' : 'Show the panel';
  for (const name of TABS) {
    const chosen = name === tab;
    const button = element(document, `tab-${name}`);
    button.hidden = !node && name === NODE;
    button.setAttribute('aria-selected', String(chosen));
    button.tabIndex = chosen ? 0 : -1;
    element(document, name).hidden = !open || !chosen;
  }
}

/** @param {View} view */
function remember(view) {
  const { open, kept } = view.state.side;
  view.host.localStorage.setItem(SIDE, JSON.stringify({ open, tab: kept }));
}

/**
 * @param {View} view
 * @param {string} name
 */
function select(view, name) {
  const { side } = view.state;
  side.tab = name;
  side.kept = name === NODE ? side.kept : name;
  paintSide(view);
  remember(view);
}

/** @param {View} view */
function openNode(view) {
  Object.assign(view.state.side, { open: true, node: true, tab: NODE });
  paintSide(view);
}

/** @param {View} view */
function closeNode(view) {
  const { side } = view.state;
  side.node = false;
  side.tab = side.tab === NODE ? side.kept : side.tab;
  paintSide(view);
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
  const { document, state } = view;
  const names = TABS.filter((name) => !element(document, `tab-${name}`).hidden);
  const at = names.indexOf(state.side.tab);
  const ways = new Map([
    ['ArrowRight', names[(at + 1) % names.length]],
    ['ArrowLeft', names[(at + names.length - 1) % names.length]],
    ['Home', names[0]],
    ['End', names.at(-1)],
  ]);
  const next = ways.get(event.key);
  if (next === undefined) {
    return;
  }
  event.preventDefault();
  select(view, next);
  element(document, `tab-${next}`).focus();
}

/** @param {View} view */
function listenFrame(view) {
  const { document, state } = view;
  for (const name of TABS) {
    element(document, `tab-${name}`).addEventListener('click', () => select(view, name));
  }
  element(document, 'tabs').addEventListener('keydown', (event) => walk(view, /** @type {KeyboardEvent} */ (event)));
  element(document, 'side-toggle').addEventListener('click', () => {
    state.side.open = !state.side.open;
    paintSide(view);
    remember(view);
  });
  element(document, 'plus').addEventListener('click', () =>
    showForm(view, element(document, 'adding').hasAttribute('hidden')),
  );
  paintSide(view);
}

export { closeNode, listenFrame, openNode, SIDE, showForm, sideKept };
