import { activity, basename, boards, clock, facts, needs, pieces, planning, shelf, tone, workers } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Piece} Piece */
/** @typedef {import('./model.js').Work} Work */
/** @typedef {import('./model.js').Running} Running */
/** @typedef {import('./model.js').Board} Board */
/** @typedef {import('./model.js').Event} Event */
/** @typedef {Node | string | null} Child */
/** @typedef {Record<string, string | ((event: globalThis.Event) => unknown)>} Props */

/**
 * @param {Document} document
 * @param {string} id
 */
function element(document, id) {
  const found = /** @type {HTMLElement | null} */ (document.querySelector(`#${id}`));
  if (found === null) {
    throw new Error(`the page has no element #${id}: reload it from the address hypha web printed`);
  }
  return found;
}

/**
 * @param {Document} document
 * @param {string} tag
 * @param {Props} props
 * @param {...(Child | Child[])} children
 */
function el(document, tag, props, ...children) {
  const made = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (typeof value === 'function') {
      made.addEventListener(key.slice(2), value);
    } else {
      made.setAttribute(key, value);
    }
  }
  made.append(...children.flat().filter((child) => child !== null));
  return made;
}

/**
 * @param {View} view
 * @param {string} section
 * @param {Child[]} children
 */
function fill(view, section, children) {
  element(view.document, `${section}-body`).replaceChildren(...children.filter((child) => child !== null));
}

/**
 * @param {View} view
 * @param {string} text
 */
function empty(view, text) {
  return el(view.document, 'p', { class: 'empty' }, text);
}

/**
 * @param {View} view
 * @param {string} id
 */
function idButton(view, id) {
  const shown = () => view.acts.show(id);
  return el(view.document, 'button', { class: 'id', type: 'button', title: `Show ${id}`, onclick: shown }, id);
}

/**
 * @param {View} view
 * @param {Piece[]} parts
 */
function linked(view, parts) {
  return parts.map((part) => (typeof part === 'string' ? part : idButton(view, part.id)));
}

/**
 * @param {View} view
 * @param {string} text
 */
function command(view, text) {
  const copied = () => view.acts.copy(text);
  return el(view.document, 'span', { class: 'command', title: 'Click to copy', onclick: copied }, text);
}

/** @param {View} view */
function drawProjects(view) {
  const { state, document } = view;
  const tabs = state.projects.map((project) =>
    el(
      document,
      'span',
      { class: project === state.current ? 'project current' : 'project' },
      el(
        document,
        'button',
        { type: 'button', title: project, onclick: () => view.acts.choose(project) },
        basename(project),
      ),
      el(
        document,
        'button',
        { type: 'button', title: `Forget ${project}`, onclick: () => view.acts.forget(project) },
        '×',
      ),
    ),
  );
  element(document, 'projects').replaceChildren(...tabs);
}

/** @param {View} view */
function draw(view) {
  const seen = view.state.snapshot;
  if (seen === null) {
    return;
  }
  element(view.document, 'view').hidden = false;
  view.document.title = `hypha · ${basename(seen.project)}`;
  drawNeeds(view, seen);
  drawAgents(view, seen);
  drawGoals(view, seen);
  drawKnowledge(view, seen);
  drawActivity(view, seen);
  view.state.seen = Math.max(view.state.seen, seen.seq);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawNeeds(view, seen) {
  const { document } = view;
  const rows = needs(seen).map((need) =>
    el(
      document,
      'li',
      {},
      el(document, 'span', { class: 'tag trouble' }, need.label),
      el(document, 'span', {}, linked(view, need.subject), ' ', command(view, need.command)),
    ),
  );
  const listed = rows.length > 0 ? el(document, 'ul', { class: 'rows' }, rows) : empty(view, 'Nothing needs you now.');
  fill(view, 'needs', [listed]);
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
 * @param {string} name
 * @param {Running} run
 */
function ran(view, name, run) {
  const { document } = view;
  const end = run.stopping
    ? el(document, 'span', { class: 'muted' }, 'stopping')
    : el(
        document,
        'button',
        { type: 'button', class: 'halt', title: `End ${name}'s command`, onclick: () => view.acts.halt(name) },
        'Stop',
      );
  return el(
    document,
    'div',
    { class: 'run small' },
    'runs ',
    el(document, 'code', {}, run.command),
    ` · ${run.since} `,
    end,
  );
}
/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawAgents(view, seen) {
  const { document } = view;
  const rows = workers(seen).map((worker) => {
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
    const running = worker.run === null ? null : ran(view, worker.name, worker.run);
    return el(document, 'div', { class: worker.quiet ? 'agent quiet' : 'agent' }, heading, running, held);
  });
  const planner = planning(seen);
  const plan = planner === '' ? null : el(document, 'p', { class: 'small' }, planner);
  fill(view, 'agents', [plan, ...(rows.length > 0 ? rows : [empty(view, 'No agent has called yet.')])]);
}

/**
 * @param {View} view
 * @param {GraphNode} task
 * @param {string} lane
 * @param {Snapshot} seen
 */
function card(view, task, lane, seen) {
  const { document } = view;
  const said = facts(task, seen);
  const title = el(
    document,
    'div',
    {},
    idButton(view, task.id),
    ' ',
    el(document, 'span', { class: 'title' }, task.title),
  );
  const more = said === '' ? null : el(document, 'div', { class: 'small muted' }, linked(view, pieces(said)));
  return el(document, 'div', { class: `card ${lane} ${task.status}` }, title, more);
}

/**
 * @param {View} view
 * @param {Board} board
 * @param {Snapshot} seen
 */
function boarded(view, board, seen) {
  const { document } = view;
  const { goal } = board;
  const title =
    goal === null
      ? el(document, 'header', {}, el(document, 'h3', { class: 'muted' }, 'Tasks without a goal'))
      : el(
          document,
          'header',
          {},
          idButton(view, goal.id),
          el(document, 'h3', {}, goal.title),
          el(document, 'span', { class: `tag ${tone(goal.status)}` }, goal.status),
          el(document, 'span', { class: 'muted small' }, `${board.settled} of ${board.total} tasks settled`),
        );
  const lanes = board.lanes.map((lane) =>
    el(
      document,
      'div',
      { class: 'lane' },
      el(document, 'h4', { class: lane.name }, `${lane.label} ${lane.tasks.length}`),
      lane.tasks.map((task) => card(view, task, lane.name, seen)),
    ),
  );
  const body = board.total > 0 ? el(document, 'div', { class: 'lanes' }, lanes) : empty(view, 'No tasks yet.');
  return el(document, 'div', { class: 'goal' }, title, body);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawGoals(view, seen) {
  const shown = boards(seen).map((board) => boarded(view, board, seen));
  const none = empty(
    view,
    'No goals or tasks yet: add a goal with hypha add goal "<what to reach>" --criterion "<how to tell>".',
  );
  fill(view, 'goals', shown.length > 0 ? shown : [none]);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawKnowledge(view, seen) {
  const { document } = view;
  const { tabs, rows, noun } = shelf(seen, view.state.kind);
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
      row.flags.map((flag) => el(document, 'span', { class: 'tag trouble' }, flag)),
      el(document, 'span', { class: 'muted small' }, row.node.author),
    ),
  );
  const list = listed.length > 0 ? el(document, 'ul', { class: 'rows' }, listed) : empty(view, `No ${noun} yet.`);
  fill(view, 'knowledge', [el(document, 'div', { class: 'tabs' }, buttons), list]);
}

/**
 * @param {View} view
 * @param {Event} event
 */
function happened(view, event) {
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
function drawActivity(view, seen) {
  const { document, state } = view;
  const rows = activity(seen, state.actor).map((event) => happened(view, event));
  const everyone = el(document, 'button', { type: 'button', onclick: () => view.acts.filter(null) }, 'Show everyone');
  const only =
    state.actor === null ? null : el(document, 'p', { class: 'small' }, `Only what ${state.actor} did. `, everyone);
  fill(view, 'activity', [
    only,
    rows.length > 0 ? el(document, 'ol', { class: 'rows' }, rows) : empty(view, 'Nothing happened yet.'),
  ]);
}

export { draw, drawProjects, el, element, idButton, linked };
