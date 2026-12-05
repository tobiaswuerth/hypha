import { button, command, el, element, empty, idButton, linked, section } from './draw.js';
import { activity, basename, clock, pieces, shelf, tone } from './model.js';
import { needs } from './needs.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./model.js').Need} Need */
/** @typedef {import('./model.js').Event} Event */

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
export function draw(view, seen) {
  element(view.document, 'view').hidden = false;
  view.document.title = `hypha · ${basename(seen.project)}`;
  drawNeeds(view, seen);
  drawKnowledge(view, seen);
  drawActivity(view, seen);
  view.state.seen = Math.max(view.state.seen, seen.seq);
}

/**
 * @param {View} view
 * @param {Need} need
 */
export function wanted(view, need) {
  const { document } = view;
  const way =
    need.question === '' ? command(view, need.command) : [button(view, 'Answer', () => view.acts.ask(need.question))];
  return el(
    document,
    'li',
    {},
    el(document, 'span', { class: 'tag trouble' }, need.label),
    el(document, 'span', {}, linked(view, need.subject), ' ', way),
  );
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
export function drawNeeds(view, seen) {
  const found = needs(seen);
  section(view, 'needs', found, () => {
    const rows = found.map((need) => wanted(view, need));
    return [rows.length > 0 ? el(view.document, 'ul', { class: 'rows' }, rows) : empty(view, 'Nothing needs you now.')];
  });
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
export function drawKnowledge(view, seen) {
  const shown = shelf(seen, view.state.kind);
  section(view, 'knowledge', shown, () => shelved(view, shown));
}

/**
 * @param {View} view
 * @param {ReturnType<typeof shelf>} shown
 */
export function shelved(view, shown) {
  const { document } = view;
  const { tabs, rows, noun } = shown;
  const buttons = tabs.map((tab) =>
    el(
      document,
      'button',
      { type: 'button', class: tab.on ? 'on' : '', onclick: () => view.acts.pick(tab.kind) },
      tab.label,
    ),
  );
  const listed = rows.map((row) =>
    el(
      document,
      'li',
      {},
      idButton(view, row.node.id),
      el(document, 'span', { class: `tag ${tone(row.node.status)}` }, row.node.status),
      el(document, 'span', {}, row.node.title),
      row.flags.map((flag) => el(document, 'span', { class: flag === 'review' ? 'tag review' : 'tag trouble' }, flag)),
      el(document, 'span', { class: 'muted small' }, row.node.author),
    ),
  );
  const list = listed.length > 0 ? el(document, 'ul', { class: 'rows' }, listed) : empty(view, `No ${noun} yet.`);
  return [el(document, 'div', { class: 'tabs' }, buttons), list];
}

/**
 * @param {View} view
 * @param {Event} event
 */
export function happened(view, event) {
  const { document, state } = view;
  const { change, title } = event;
  const fresh = state.seen > 0 && change.seq > state.seen;
  const actor = el(
    document,
    'span',
    { class: state.actor === change.actor ? 'actor on' : 'actor', onclick: () => view.acts.filter(change.actor) },
    change.actor,
  );
  const detail =
    change.detail === ''
      ? []
      : [' ', el(document, 'span', { class: 'muted small' }, linked(view, pieces(change.detail)))];
  const when = el(
    document,
    'div',
    { class: 'meta small' },
    el(document, 'span', { class: 'muted' }, clock(change.at)),
    ' ',
    actor,
    ` ${change.operation}`,
  );
  const what = el(document, 'div', {}, idButton(view, change.entity), ` ${title}`, detail);
  return el(document, 'li', { class: fresh ? 'event fresh' : 'event' }, when, what);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
export function drawActivity(view, seen) {
  const { document, state } = view;
  const events = activity(seen, state.actor);
  section(view, 'activity', [events, state.actor, state.seen], () => {
    const rows = events.map((event) => happened(view, event));
    const everyone = button(view, 'Show everyone', () => view.acts.filter(null));
    const only =
      state.actor === null ? null : el(document, 'p', { class: 'small' }, `Only what ${state.actor} did. `, everyone);
    return [only, rows.length > 0 ? el(document, 'ol', { class: 'rows' }, rows) : empty(view, 'Nothing happened yet.')];
  });
}
