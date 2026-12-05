import {
  activity,
  basename,
  clock,
  lane,
  needs,
  pieces,
  planning,
  shelf,
  stateLabel,
  timing,
  tone,
  workers,
} from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./model.js').Piece} Piece */
/** @typedef {import('./model.js').Need} Need */
/** @typedef {import('./model.js').Work} Work */
/** @typedef {import('./model.js').Running} Running */
/** @typedef {import('./model.js').Event} Event */
/** @typedef {import('./model.js').Timing} Timing */
/** @typedef {Node | string | null} Child */
/** @typedef {Record<string, string | ((event: globalThis.Event) => unknown)>} Props */

const LISTENS = 'on';

/**
 * @param {Document} document
 * @param {string} id
 */
function element(document, id) {
  const found = /** @type {HTMLElement | null} */ (document.querySelector(`#${id}`));
  if (found === null) {
    throw new Error(`the page has no element #${id}: reload it from the address hypha serve printed`);
  }
  return found;
}

/**
 * @param {Document} document
 * @param {string} id
 */
function field(document, id) {
  return /** @type {HTMLInputElement} */ (element(document, id));
}

/**
 * @param {Document} document
 * @param {string} id
 */
function fold(document, id) {
  return /** @type {HTMLDetailsElement} */ (element(document, id));
}

/**
 * @template {Element} Made
 * @param {Made} made
 * @param {Props} props
 * @param {(Child | Child[])[]} children
 */
function dress(made, props, children) {
  for (const [key, value] of Object.entries(props)) {
    if (typeof value === 'function') {
      made.addEventListener(key.slice(LISTENS.length), value);
    } else {
      made.setAttribute(key, value);
    }
  }
  made.append(...children.flat().filter((child) => child !== null));
  return made;
}

/**
 * @param {Document} document
 * @param {string} tag
 * @param {Props} props
 * @param {...(Child | Child[])} children
 */
function el(document, tag, props, ...children) {
  return dress(document.createElement(tag), props, children);
}

/**
 * @param {View} view
 * @param {string} text
 * @param {boolean} failed
 */
function say(view, text, failed) {
  const notice = element(view.document, 'notice');
  notice.hidden = text === '';
  notice.textContent = text;
  notice.classList.toggle('failed', failed);
}

/**
 * @param {View} view
 * @param {string} text
 * @param {boolean} offline
 */
function live(view, text, offline) {
  const shown = element(view.document, 'live');
  shown.textContent = text;
  shown.classList.toggle('offline', offline);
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
 * @param {string} label
 * @param {() => unknown} pressed
 */
function button(view, label, pressed) {
  return el(view.document, 'button', { type: 'button', onclick: pressed }, label);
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
 * @param {number} run
 */
function traceButton(view, run) {
  const open = view.state.panes.some((pane) => pane.run === run);
  const title = open ? 'Close this trace' : 'Open what it writes and the processes it started';
  const props = { type: 'button', class: open ? 'on' : '', 'aria-pressed': String(open), title };
  return el(view.document, 'button', { ...props, onclick: () => view.acts.trace(run) }, 'Trace');
}

/**
 * @param {View} view
 * @param {Element} shown
 * @param {Timing} told
 */
function fillClock(view, shown, told) {
  const { document } = view;
  const props = { class: told.late ? 'late' : '', max: String(told.max), value: String(told.value), title: told.text };
  const bar = told.max === 0 ? null : el(document, 'progress', props);
  shown.replaceChildren(
    ...[bar, el(document, 'span', { class: 'small muted' }, told.text)].filter((one) => one !== null),
  );
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 * @param {number} run
 */
function clockOf(view, seen, run) {
  const shown = el(view.document, 'span', { class: 'clock', 'data-job': String(run) });
  fillClock(view, shown, timing(seen, run));
  return shown;
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function tune(view, seen) {
  for (const shown of view.document.querySelectorAll('.clock[data-job]')) {
    fillClock(view, shown, timing(seen, Number(shown.getAttribute('data-job'))));
  }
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
 * @param {string} id
 */
function stated(view, id) {
  const { snapshot } = view.state;
  const state = snapshot === null ? undefined : snapshot.states[id];
  if (state === undefined) {
    return [];
  }
  const label = el(view.document, 'span', { class: `state ${lane(state)}` }, linked(view, pieces(stateLabel(state))));
  return [label, '\n'];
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

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function draw(view, seen) {
  element(view.document, 'view').hidden = false;
  view.document.title = `hypha · ${basename(seen.project)}`;
  drawNeeds(view, seen);
  drawAgents(view, seen);
  drawKnowledge(view, seen);
  drawActivity(view, seen);
  view.state.seen = Math.max(view.state.seen, seen.seq);
}

/**
 * @param {View} view
 * @param {Need} need
 */
function wanted(view, need) {
  const { document } = view;
  const hand =
    need.handover.length > 0
      ? [' ', button(view, 'Decide yourself', () => view.acts.leave(need.question, need.handover))]
      : [];
  const way =
    need.question === ''
      ? command(view, need.command)
      : [button(view, 'Answer', () => view.acts.ask(need.question)), ...hand];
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
function drawNeeds(view, seen) {
  const rows = needs(seen).map((need) => wanted(view, need));
  const listed =
    rows.length > 0 ? el(view.document, 'ul', { class: 'rows' }, rows) : empty(view, 'Nothing needs you now.');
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
 * @param {Snapshot} seen
 * @param {string} name
 * @param {Running} run
 */
function ran(view, seen, name, run) {
  const { document } = view;
  const end = run.stopping
    ? el(document, 'span', { class: 'muted' }, 'stopping')
    : el(
        document,
        'button',
        { type: 'button', class: 'halt', title: `End ${name}'s command`, onclick: () => view.acts.halt(name) },
        'Stop',
      );
  const [time, trace] = run.job === 0 ? [run.since, null] : [clockOf(view, seen, run.job), traceButton(view, run.job)];
  return el(
    document,
    'div',
    { class: 'run small', title: run.since },
    linked(view, pieces(run.doing)),
    ' ',
    time,
    ' ',
    trace,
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
    const running = worker.run === null ? null : ran(view, seen, worker.name, worker.run);
    return el(document, 'div', { class: worker.quiet ? 'agent quiet' : 'agent' }, heading, running, held);
  });
  const planner = planning(seen);
  const plan = planner === '' ? null : el(document, 'p', { class: 'small' }, planner);
  fill(view, 'agents', [plan, ...(rows.length > 0 ? rows : [empty(view, 'No agent is at work.')])]);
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
  const everyone = button(view, 'Show everyone', () => view.acts.filter(null));
  const only =
    state.actor === null ? null : el(document, 'p', { class: 'small' }, `Only what ${state.actor} did. `, everyone);
  fill(view, 'activity', [
    only,
    rows.length > 0 ? el(document, 'ol', { class: 'rows' }, rows) : empty(view, 'Nothing happened yet.'),
  ]);
}

export {
  button,
  clockOf,
  draw,
  drawProjects,
  dress,
  el,
  element,
  empty,
  field,
  fill,
  fold,
  idButton,
  linked,
  live,
  say,
  stated,
  traceButton,
  tune,
};
