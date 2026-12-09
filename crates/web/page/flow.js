import { el, element, field, say, unchanged } from './draw.js';
import { nameOf, playbookLine } from './figures.js';
import { drawChart, markOpen } from './flowchart.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Editing} Editing */
/** @typedef {import('./types.js').Playbook} Playbook */
/** @typedef {import('./types.js').Flowing} Flowing */

const NO_BOOK = 'no playbook saved yet: name this setup and press Export';
const NO_NAME = 'Type a name for the playbook first, like calm.';

/** @param {View} view */
function showing(view) {
  return !view.document.hidden && !element(view.document, 'flow').hidden;
}

/** @param {View} view */
function books(view) {
  return view.state.flowing?.playbooks ?? [];
}

/** @param {View} view */
function picked(view) {
  return /** @type {HTMLSelectElement} */ (element(view.document, 'flow-playbook')).value;
}

/** @param {View} view */
function syncBar(view) {
  const { document } = view;
  const book = books(view).find((one) => one.name === picked(view));
  element(document, 'flow-playbook-line').textContent = book === undefined ? NO_BOOK : playbookLine(book);
  const unusable = book === undefined || book.problem !== '';
  field(document, 'flow-apply').disabled = unusable;
  field(document, 'flow-default').disabled = unusable;
  const replacing = books(view).some((one) => one.name === field(document, 'flow-name').value.trim());
  element(document, 'flow-export').textContent = replacing ? 'Replace' : 'Export';
}

/**
 * @param {View} view
 * @param {Playbook[]} listed
 */
function drawBar(view, listed) {
  const { document } = view;
  const select = /** @type {HTMLSelectElement} */ (element(document, 'flow-playbook'));
  if (!unchanged(select, JSON.stringify(listed.map((one) => [one.name, one.default])))) {
    const kept = select.value;
    select.replaceChildren(
      ...listed.map((one) =>
        el(document, 'option', { value: one.name }, one.default ? `${one.name} (default)` : one.name),
      ),
    );
    const wanted = listed.find((one) => one.name === kept) ?? listed.find((one) => one.default) ?? listed[0];
    select.value = wanted?.name ?? '';
  }
  syncBar(view);
}

/** @param {View} view */
function drawEditor(view) {
  const { document, state } = view;
  const form = element(document, 'flow-editing');
  form.hidden = state.editing === null;
  if (state.editing === null) {
    form.removeAttribute('data-for');
    return;
  }
  const { bound, owner } = state.editing;
  const input = field(document, 'flow-value');
  if (form.getAttribute('data-for') !== `${owner}/${bound.key}`) {
    form.setAttribute('data-for', `${owner}/${bound.key}`);
    const usual = /** @type {Flowing} */ (state.flowing).policy.find((one) => one.key === bound.key);
    const unit = bound.unit === 'count' ? '' : ` ${bound.unit}`;
    const fallback = usual === undefined ? '' : `; default ${usual.default}`;
    element(document, 'flow-title').textContent = `${nameOf(bound.key)} · ${bound.source} · ${owner}`;
    element(document, 'flow-help').textContent = `${bound.meaning} (${bound.least} to ${bound.most}${unit}${fallback})`;
    input.min = String(bound.least);
    input.max = String(bound.most);
    input.value = String(bound.value);
  }
  element(document, 'flow-reset').hidden = bound.source !== 'policy';
  element(document, 'flow-fault').textContent = state.fault;
}

/** @param {View} view */
function drawLine(view) {
  const button = element(view.document, 'flow-follows');
  button.setAttribute('aria-pressed', String(view.state.follows));
  button.classList.toggle('on', view.state.follows);
}

/**
 * @param {View} view
 * @param {string} name
 */
function open(view, name) {
  const role = view.state.roles.find((one) => one.name === name);
  if (role !== undefined) {
    view.acts.settings('roles');
    view.acts.edit(role);
  }
}

/**
 * @param {View} view
 * @param {Editing} editing
 */
function edit(view, editing) {
  Object.assign(view.state, { editing, fault: '' });
  drawEditor(view);
  markOpen(view);
  field(view.document, 'flow-value').focus();
}

/** @param {View} view */
function close(view) {
  Object.assign(view.state, { editing: null, fault: '' });
  drawEditor(view);
  markOpen(view);
}

/** @param {View} view */
function drawFlow(view) {
  const { flowing } = view.state;
  if (flowing === null || !showing(view)) {
    return;
  }
  drawLine(view);
  drawBar(view, flowing.playbooks);
  drawEditor(view);
  drawChart(view, flowing, { edit: (editing) => edit(view, editing), open: (name) => open(view, name) });
  markOpen(view);
}

/** @param {View} view */
function clearFlow(view) {
  const { document } = view;
  element(document, 'flow-body').replaceChildren();
  unchanged(element(document, 'flow-body'), '');
  const select = element(document, 'flow-playbook');
  select.replaceChildren();
  unchanged(select, '');
  element(document, 'flow-playbook-line').textContent = '';
  field(document, 'flow-name').value = '';
  drawEditor(view);
}

/**
 * @param {View} view
 * @param {globalThis.Event} event
 */
async function submit(view, event) {
  event.preventDefault();
  const editing = /** @type {Editing} */ (view.state.editing);
  const { least, most } = editing.bound;
  const raw = field(view.document, 'flow-value').value.trim();
  const value = Number(raw);
  if (raw === '' || !Number.isInteger(value) || value < least || value > most) {
    view.state.fault = `write a whole number from ${least} to ${most}`;
    drawEditor(view);
    return;
  }
  await view.acts.limit(editing, value);
}

/** @param {View} view */
async function exporting(view) {
  const name = field(view.document, 'flow-name').value.trim();
  if (name === '') {
    say(view, NO_NAME, true);
    return;
  }
  await view.acts.shelve(
    'export',
    name,
    books(view).some((one) => one.name === name),
  );
}

/** @param {View} view */
function listenFlow(view) {
  /**
   * @param {string} id
   * @param {string} kind
   * @param {(event: globalThis.Event) => unknown} heard
   */
  const on = (id, kind, heard) => element(view.document, id).addEventListener(kind, heard);
  on('flow-follows', 'click', () => {
    view.state.follows = !view.state.follows;
    drawFlow(view);
  });
  on('flow-playbook', 'change', () => syncBar(view));
  on('flow-name', 'input', () => syncBar(view));
  on('flow-apply', 'click', () => view.acts.shelve('apply', picked(view), false));
  on('flow-default', 'click', () => view.acts.shelve('default', picked(view), false));
  on('flow-export', 'click', () => exporting(view));
  on('flow-editing', 'submit', (event) => submit(view, event));
  on('flow-reset', 'click', () => view.acts.restore(/** @type {Editing} */ (view.state.editing)));
  on('flow-cancel', 'click', () => close(view));
}

export { clearFlow, drawFlow, listenFlow, showing };
