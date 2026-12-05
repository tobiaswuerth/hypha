import {
  button,
  clockOf,
  el,
  element,
  empty,
  field,
  fold,
  icon,
  idButton,
  keyed,
  linked,
  section,
  traceButton,
} from './draw.js';
import { aims, cards, driving, hued, pieces, planning, shifts, workers } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').Pane} Pane */
/** @typedef {import('./model.js').Card} Card */
/** @typedef {import('./model.js').Shift} Shift */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Worker} Worker */
/** @typedef {import('./model.js').Work} Work */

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
  section(view, 'drive', told, () => [el(document, 'p', {}, tag, ` ${told.line}`), said]);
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
  section(view, 'goals', [goals, chosen?.id], () => goaled(view, goals, chosen));
  if (goals.length === 0) {
    fold(document, 'goaling-fold').open = true;
  }
}

/**
 * @param {View} view
 * @param {GraphNode[]} goals
 * @param {GraphNode | null} chosen
 */
function goaled(view, goals, chosen) {
  const { document } = view;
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
  return [el(document, 'div', { class: 'tabs' }, tabs), ...about];
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawRuns(view, seen) {
  const found = shifts(seen);
  section(view, 'runs', [found, view.state.panes.map((pane) => pane.run)], () => ran(view, found));
}

/**
 * @param {View} view
 * @param {Shift[]} found
 */
function ran(view, found) {
  const { document } = view;
  const rows = found.map((shift) =>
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
  return [rows.length > 0 ? el(document, 'ul', { class: 'rows' }, rows) : none];
}

/** @param {View} view */
function drawRoles(view) {
  section(view, 'roles', view.state.roles, () => roled(view));
}

/** @param {View} view */
function roled(view) {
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
  return [el(document, 'ul', { class: 'rows' }, rows)];
}

/**
 * @param {Pane | undefined} pane
 * @param {Card} one
 * @returns {string}
 */
function doing(pane, one) {
  if (one.n === 0) {
    return 'starts';
  }
  return pane?.marks.at(-1)?.label ?? (one.live ? 'no milestone yet' : '');
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
function tellDoing(view, pane) {
  const shown = view.document.querySelector(`.doing[data-run="${pane.run}"]`);
  const label = pane.marks.at(-1)?.label;
  if (shown !== null && label !== undefined && shown.textContent !== label) {
    shown.textContent = label;
  }
}

/**
 * @param {View} view
 * @param {Card} one
 */
function stopping(view, one) {
  if (!one.live) {
    return null;
  }
  const { document } = view;
  const halt = () => view.acts.halt(one.name);
  return one.stopping
    ? el(document, 'span', { class: 'muted' }, 'stopping')
    : el(
        document,
        'button',
        { type: 'button', class: 'halt', title: `End ${one.name}'s command`, onclick: halt },
        'Stop',
      );
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 * @param {Card} one
 */
function drawCard(view, seen, one) {
  const { document, state } = view;
  const pane = state.panes.find((each) => each.run === one.n);
  const named = el(
    document,
    'span',
    { class: 'actor name', title: 'Show what it did', onclick: () => view.acts.filter(one.name) },
    one.name,
  );
  const top = el(
    document,
    'div',
    { class: 'top' },
    icon(document, one.state),
    named,
    el(document, 'span', { class: 'muted small' }, one.role),
    one.n === 0 ? null : traceButton(view, one.n),
    stopping(view, one),
  );
  const task =
    one.node === '' ? null : el(document, 'div', { class: 'claim' }, idButton(view, one.node), ` ${one.title}`);
  const time = one.n === 0 ? null : el(document, 'div', { class: 'meter' }, clockOf(view, seen, one.n));
  const said = el(document, 'div', { class: 'doing small', 'data-run': String(one.n) }, doing(pane, one));
  const mood = `agent card hue-${one.hue} ${one.state}${one.live ? '' : ' over'}`;
  return el(document, 'div', { class: mood }, top, task, time, said);
}

/**
 * @param {View} view
 * @param {Work} work
 */
function working(view, work) {
  const { document } = view;
  return [
    el(
      document,
      'div',
      { class: 'claim' },
      idButton(view, work.task.id),
      ` ${work.task.title} `,
      el(document, 'span', { class: work.lapsed ? 'trouble small' : 'muted small' }, work.lease),
    ),
    el(document, 'div', { class: 'note' }, work.note),
  ];
}

/**
 * @param {View} view
 * @param {Worker} worker
 */
function drawWorker(view, worker) {
  const { document } = view;
  const named = el(
    document,
    'span',
    { class: 'actor name', title: 'Show what it did', onclick: () => view.acts.filter(worker.name) },
    worker.name,
  );
  const held =
    worker.work.length > 0
      ? worker.work.flatMap((work) => working(view, work))
      : el(document, 'div', { class: 'claim muted small' }, 'holds no task');
  const heading = el(document, 'div', {}, named, ' ', el(document, 'span', { class: 'muted small' }, worker.seen));
  return el(document, 'div', { class: worker.quiet ? 'agent quiet' : 'agent' }, heading, held);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawAgents(view, seen) {
  const { document, state } = view;
  const shown = cards(seen, state.hues, state.panes, state.following);
  const names = new Set(shown.map((one) => one.name));
  const planner = planning(seen);
  const entries = [
    ...(planner === ''
      ? []
      : [{ id: 'plan', key: planner, make: () => el(document, 'p', { class: 'small' }, planner) }]),
    ...shown.map((one) => {
      const key = JSON.stringify([one, state.panes.some((pane) => pane.run === one.n)]);
      return { id: `card-${one.name}`, key, make: () => drawCard(view, seen, one) };
    }),
    ...workers(seen)
      .filter((worker) => !names.has(worker.name))
      .map((worker) => ({
        id: `agent-${worker.name}`,
        key: JSON.stringify(worker),
        make: () => drawWorker(view, worker),
      })),
  ];
  const none = { id: 'none', key: '', make: () => empty(view, 'No agent is at work.') };
  keyed(
    element(document, 'agents-body'),
    entries.length > 0 && entries.some((entry) => entry.id !== 'plan') ? entries : [...entries, none],
  );
}
/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawPanels(view, seen) {
  view.state.hues = hued(seen, view.state.hues);
  drawAgents(view, seen);
  drawDrive(view, seen);
  drawGoals(view, seen);
  drawRuns(view, seen);
  drawRoles(view);
}

export { chooseTemplate, drawPanels, FOLDS, foldsKept, listenFolds, tellDoing };
