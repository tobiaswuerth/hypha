import { call } from './api.js';
import { dossier } from './detail.js';
import { el, element, idButton, linked, say } from './draw.js';
import { arrange, showPanel } from './frame.js';
import { unhidden } from './hiding.js';
import { clock, pieces } from './model.js';
import { activate, groupOf } from './tiles.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Group} Group */
/** @typedef {import('./types.js').Told} Told */
/** @typedef {import('./detail.js').Dossier} Dossier */

const DETAIL = 'detail';
const WEB = /^https?:\/\/\S+$/iu;

/**
 * @param {View} view
 * @param {string} id
 * @param {Dossier | null} found
 */
function head(view, id, found) {
  const { document } = view;
  const title = el(document, 'strong', { id: 'detail-title' }, id);
  if (found === null) {
    return [el(document, 'div', { class: 'line' }, title)];
  }
  const kind = el(document, 'span', { class: 'kind' }, found.kind);
  const chip = el(document, 'span', { class: `chip ${found.tone}` }, linked(view, found.state));
  return [el(document, 'div', { class: 'line' }, kind, title, chip), el(document, 'h3', {}, found.title)];
}

/**
 * @param {View} view
 * @param {string} text
 */
function ref(view, text) {
  const { document } = view;
  return WEB.test(text)
    ? el(document, 'a', { class: 'ref', href: text, target: '_blank', rel: 'noopener noreferrer' }, text)
    : el(document, 'span', { class: 'ref' }, linked(view, pieces(text)));
}

/**
 * @param {View} view
 * @param {Dossier} found
 */
function facts(view, found) {
  const { document } = view;
  const rows = found.facts.flatMap((one) => [
    el(document, 'dt', {}, one.label),
    el(document, 'dd', {}, linked(view, one.value)),
  ]);
  const refs =
    found.refs.length === 0
      ? []
      : [
          el(document, 'dt', {}, 'Refs'),
          el(
            document,
            'dd',
            { class: 'refs' },
            found.refs.map((one) => ref(view, one)),
          ),
        ];
  return el(document, 'dl', { class: 'facts' }, rows, refs);
}

/**
 * @param {Element} text
 * @param {Element} more
 */
function unfold(text, more) {
  const open = !text.classList.toggle('clamped');
  more.setAttribute('aria-expanded', String(open));
  more.textContent = open ? 'Show less' : 'Show all';
}

/**
 * @param {View} view
 * @param {Dossier} found
 * @returns {Element[]}
 */
function body(view, found) {
  const { document } = view;
  if (found.body === '') {
    return [];
  }
  const text = el(document, 'p', { class: found.long ? 'body clamped' : 'body' }, linked(view, pieces(found.body)));
  if (!found.long) {
    return [text];
  }
  const props = {
    type: 'button',
    class: 'more',
    'aria-expanded': 'false',
    onclick: (/** @type {globalThis.Event} */ event) => unfold(text, /** @type {Element} */ (event.currentTarget)),
  };
  return [text, el(document, 'button', props, 'Show all')];
}

/**
 * @param {View} view
 * @param {string} name
 * @param {number} count
 */
function summary(view, name, count) {
  const { document } = view;
  return el(document, 'summary', {}, `${name} `, el(document, 'span', { class: 'count' }, String(count)));
}

/**
 * @param {View} view
 * @param {Dossier} found
 */
function kinships(view, found) {
  const { document } = view;
  return found.kinships.map((kinship) => {
    const rows = kinship.links.map((one) =>
      el(
        document,
        'li',
        {},
        idButton(view, one.id),
        el(document, 'span', { class: 'kind muted small' }, one.kind),
        one.status === '' ? null : el(document, 'span', { class: `tag ${one.tone}` }, one.status),
        el(document, 'span', {}, one.title),
        one.label === '' ? null : el(document, 'span', { class: 'muted small' }, one.label),
      ),
    );
    const props = kinship.open ? { class: 'kin', open: '' } : { class: 'kin' };
    const list = el(document, 'ul', { class: 'rows' }, rows);
    return el(document, 'details', props, summary(view, kinship.name, kinship.links.length), list);
  });
}

/**
 * @param {View} view
 * @param {Dossier} found
 * @returns {Element[]}
 */
function history(view, found) {
  const { document } = view;
  if (found.history.length === 0) {
    return [];
  }
  const rows = found.history.map((change) =>
    el(
      document,
      'li',
      {},
      el(document, 'span', { class: 'muted small' }, clock(change.at)),
      el(document, 'span', { class: 'actor' }, change.actor),
      el(document, 'span', {}, change.operation),
      el(document, 'span', { class: 'muted small' }, linked(view, pieces(change.detail))),
    ),
  );
  const list = el(document, 'ol', { class: 'rows' }, rows);
  return [el(document, 'details', { class: 'history' }, summary(view, 'History', rows.length), list)];
}

/**
 * @param {View} view
 * @param {string} text
 * @param {boolean} open
 */
function record(view, text, open) {
  const { document } = view;
  const props = open ? { class: 'record', open: '' } : { class: 'record' };
  const told = el(document, 'pre', {}, linked(view, pieces(text)));
  return el(document, 'details', props, el(document, 'summary', {}, 'Full record'), told);
}

/**
 * @param {View} view
 * @param {string} id
 * @param {string} text
 */
function fillNode(view, id, text) {
  const { document, state } = view;
  const found = state.snapshot === null ? null : dossier(state.snapshot, id);
  element(document, 'detail-head').replaceChildren(...head(view, id, found));
  const parts =
    found === null
      ? [record(view, text, true)]
      : [
          facts(view, found),
          ...body(view, found),
          ...kinships(view, found),
          ...history(view, found),
          record(view, text, false),
        ];
  element(document, 'detail-text').replaceChildren(...parts);
}

/**
 * @param {View} view
 * @param {string} id
 */
function openNode(view, id) {
  const { state } = view;
  state.layout = unhidden(state.layout, DETAIL);
  if (state.chosen === '') {
    state.before = /** @type {Group} */ (groupOf(state.layout, DETAIL)).active;
  }
  state.chosen = id;
  showPanel(view, DETAIL);
  view.acts.remap();
}

/** @param {View} view */
function closeNode(view) {
  const { state } = view;
  state.asked = '';
  if (state.chosen === '') {
    return;
  }
  state.chosen = '';
  element(view.document, 'detail-head').replaceChildren();
  element(view.document, 'detail-text').replaceChildren();
  if (groupOf(state.layout, DETAIL)?.active === DETAIL && state.before !== '') {
    state.layout = activate(state.layout, state.before);
  }
  arrange(view);
  view.acts.remap();
}

/**
 * @param {View} view
 * @param {string} id
 */
async function show(view, id) {
  const { state } = view;
  state.asked = id;
  try {
    const shown = /** @type {Told} */ (await call(view, '/api/show', { folder: state.current, id }));
    if (state.asked !== id) {
      return;
    }
    state.asked = '';
    fillNode(view, id, shown.text);
    openNode(view, id);
  } catch (failure) {
    if (state.asked === id) {
      state.asked = '';
      say(view, String(failure), true);
    }
  }
}

export { closeNode, show };
