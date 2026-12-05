import { button, el, element, empty, field, fill, fold, idButton, linked, traceButton } from './draw.js';
import { aims, driving, pieces, shifts } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */

const FOLDS = 'hypha.folds';
const PANELS = ['needs', 'goals', 'workers', 'drive', 'roles'];
const OTHER = 'other';

/**
 * @param {Storage} storage
 * @returns {Record<string, boolean>}
 */
function foldsKept(storage) {
  try {
    const kept = JSON.parse(storage.getItem(FOLDS) ?? '{}');
    const whole = Object.entries(kept).filter(([id, open]) => PANELS.includes(id) && typeof open === 'boolean');
    return Object.fromEntries(whole);
  } catch {
    return {};
  }
}

/** @param {View} view */
function listenFolds(view) {
  const { document, state, host } = view;
  for (const id of PANELS) {
    const panel = fold(document, id);
    panel.open = state.folds[id] ?? panel.open;
    panel.addEventListener('toggle', () => {
      if (state.folds[id] !== panel.open) {
        state.folds[id] = panel.open;
        host.localStorage.setItem(FOLDS, JSON.stringify(state.folds));
      }
    });
  }
}

/** @param {View} view */
function showCommand(view) {
  const { document } = view;
  const other = field(document, 'template').value === OTHER;
  element(document, 'command-field').hidden = !other;
  const told = element(document, 'template-command');
  told.hidden = other;
  told.textContent = field(document, 'command').value;
}

/** @param {View} view */
function drawTemplates(view) {
  const { document, state } = view;
  const names = [...state.templates.map((template) => template.name), OTHER];
  element(document, 'template').replaceChildren(...names.map((name) => el(document, 'option', { value: name }, name)));
  const command = field(document, 'command').value.trim();
  const found = state.templates.find((template) => template.command === command);
  field(document, 'template').value = found?.name ?? OTHER;
  showCommand(view);
}

/** @param {View} view */
function chooseTemplate(view) {
  const chosen = field(view.document, 'template').value;
  const found = view.state.templates.find((template) => template.name === chosen);
  if (found !== undefined) {
    field(view.document, 'command').value = found.command;
  }
  showCommand(view);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawDrive(view, seen) {
  const { document, state } = view;
  const told = driving(seen);
  element(document, 'start').hidden = told.on;
  element(document, 'pause').hidden = !told.on;
  const said = told.said === '' ? null : el(document, 'p', { class: 'small muted said' }, told.said);
  const tag = el(document, 'span', { class: told.on ? 'tag ready' : 'tag settled' }, told.state);
  fill(view, 'drive', [el(document, 'p', {}, tag, ` ${told.line}`), said]);
  const pill = element(document, 'drive-state');
  pill.textContent = told.state;
  pill.className = told.on ? 'tag ready' : 'tag settled';
  pill.title = told.line;
  element(document, 'spent').textContent = told.spent;
  if (!state.folded) {
    state.folded = true;
    if (!('drive' in state.folds)) {
      state.folds['drive'] = seen.drive.command === '';
      fold(document, 'drive').open = state.folds['drive'];
    }
  }
  if (state.filled) {
    return;
  }
  state.filled = true;
  field(document, 'command').value = seen.drive.command;
  drawTemplates(view);
  field(document, 'model').value = seen.drive.model;
  field(document, 'agents').value = String(seen.drive.agents);
  field(document, 'runs').value = String(seen.drive.runs);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawGoals(view, seen) {
  const { document } = view;
  const { goals, chosen } = aims(seen, view.state.goal);
  const tabs = goals.map((goal) =>
    el(
      document,
      'button',
      { type: 'button', class: goal === chosen ? 'on' : '', title: goal.title, onclick: () => view.acts.aim(goal.id) },
      `${goal.id} ${goal.status}`,
    ),
  );
  const about =
    chosen === null
      ? []
      : [
          el(document, 'p', {}, el(document, 'strong', {}, 'Target '), idButton(view, chosen.id), ` ${chosen.title}`),
          el(document, 'p', { class: 'small' }, `Reached when: ${chosen.criterion}`),
          el(
            document,
            'p',
            { class: 'small muted' },
            chosen.body === '' ? 'No starting point is written.' : `Start: ${chosen.body}`,
          ),
        ];
  fill(view, 'goals', [el(document, 'div', { class: 'tabs' }, tabs), ...about]);
  if (goals.length === 0) {
    fold(document, 'goaling-fold').open = true;
  }
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawRuns(view, seen) {
  const { document } = view;
  const rows = shifts(seen).map((shift) =>
    el(
      document,
      'li',
      { title: shift.hint },
      el(document, 'span', { class: 'small' }, shift.label),
      linked(view, pieces(shift.node)),
      el(document, 'span', { class: 'muted small' }, shift.state),
      traceButton(view, shift.n),
    ),
  );
  const none = empty(view, 'No run yet: set the command and press Start, and hypha serve starts the agents.');
  fill(view, 'runs', [rows.length > 0 ? el(document, 'ul', { class: 'rows' }, rows) : none]);
}

/** @param {View} view */
function drawRoles(view) {
  const { document } = view;
  const rows = view.state.roles.map((role) =>
    el(
      document,
      'li',
      { title: role.summary },
      el(document, 'strong', {}, role.name),
      el(document, 'span', { class: 'muted small' }, role.when),
      el(document, 'span', { class: 'small' }, role.model === '' ? "the project's model" : role.model),
      role.edited ? el(document, 'span', { class: 'tag working' }, 'edited') : null,
      button(view, 'Edit', () => view.acts.edit(role)),
    ),
  );
  fill(view, 'roles', [el(document, 'ul', { class: 'rows' }, rows)]);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawPanels(view, seen) {
  drawDrive(view, seen);
  drawGoals(view, seen);
  drawRuns(view, seen);
  drawRoles(view);
}

export { chooseTemplate, drawPanels, FOLDS, foldsKept, listenFolds };
