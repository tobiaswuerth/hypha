import { call } from './api.js';
import { split } from './digest.js';
import { drawStrip, MOST_ROWS, take } from './dock.js';
import { element, field, say } from './draw.js';
import { EVERYONE, ID, timing } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Given} Given */
/** @typedef {import('./types.js').Told} Told */
/** @typedef {import('./types.js').Role} Role */
/** @typedef {import('./types.js').Roles} Roles */
/** @typedef {import('./types.js').Templates} Templates */
/** @typedef {import('./types.js').Traced} Traced */
/** @typedef {import('./types.js').Pane} Pane */

const FOLLOW = 'hypha.follow';
const FIRST = new RegExp(ID.source, 'u');

/**
 * @param {Given} fields
 * @returns {Given}
 */
function given(fields) {
  return Object.fromEntries(Object.entries(fields).filter(([, value]) => value !== ''));
}

/**
 * @param {View} view
 * @param {string} id
 */
function typed(view, id) {
  return field(view.document, id).value.trim();
}

/**
 * @param {View} view
 * @param {string[]} ids
 */
function cleared(view, ids) {
  for (const id of ids) {
    field(view.document, id).value = '';
  }
}

/**
 * @param {View} view
 * @param {string} verb
 * @param {Given} wanted
 * @returns {Promise<{ ok: boolean, text: string }>}
 */
async function attempt(view, verb, wanted) {
  try {
    const body = { folder: view.state.current, verb, arguments: wanted };
    const told = /** @type {Told} */ (await call(view, '/api/do', body));
    say(view, told.text, false);
    await view.acts.refresh();
    return { ok: true, text: told.text };
  } catch (failure) {
    say(view, String(failure), true);
    return { ok: false, text: String(failure) };
  }
}

/**
 * @param {View} view
 * @param {string} verb
 * @param {Given} wanted
 * @returns {Promise<string | null>}
 */
async function perform(view, verb, wanted) {
  const done = await attempt(view, verb, wanted);
  return done.ok ? done.text : null;
}

/**
 * @param {View} view
 * @param {Given} more
 */
async function drive(view, more) {
  const settings = {
    ...given({ command: typed(view, 'command') }),
    model: typed(view, 'model'),
    agents: Number(typed(view, 'agents')),
    runs: Number(typed(view, 'runs')),
  };
  if ((await perform(view, 'drive', { ...settings, ...more })) !== null) {
    view.state.filled = false;
  }
}

/**
 * @param {View} view
 * @param {number} by
 */
async function step(view, by) {
  const agents = field(view.document, 'agents');
  agents.value = String(Math.max(1, Number(agents.value) + by));
  await drive(view, {});
}

/**
 * @param {View} view
 * @param {Event} event
 */
async function plan(view, event) {
  event.preventDefault();
  const wanted = {
    kind: 'goal',
    title: typed(view, 'target'),
    criterion: typed(view, 'check'),
    body: typed(view, 'origin'),
  };
  const told = await perform(view, 'add', given(wanted));
  if (told === null) {
    return;
  }
  cleared(view, ['target', 'check', 'origin']);
  const [id = ''] = FIRST.exec(told) ?? [];
  view.acts.aim(id);
}

/**
 * @param {View} view
 * @param {string} question
 */
function ask(view, question) {
  view.state.asking = question;
  element(view.document, 'asked').textContent = `Your answer to ${question}`;
  element(view.document, 'answering').hidden = false;
}

/** @param {View} view */
function unask(view) {
  view.state.asking = '';
  element(view.document, 'answering').hidden = true;
}

/**
 * @param {View} view
 * @param {Event} event
 */
async function answer(view, event) {
  event.preventDefault();
  const wanted = {
    kind: 'decision',
    title: typed(view, 'answer'),
    body: typed(view, 'answer-more'),
    link: [`answers:${view.state.asking}`],
  };
  if ((await perform(view, 'add', given(wanted))) !== null) {
    cleared(view, ['answer', 'answer-more']);
    unask(view);
  }
}

/**
 * @param {View} view
 * @param {string} question
 * @param {string[]} tags
 */
async function leave(view, question, tags) {
  await perform(view, 'update', { id: question, to: EVERYONE, tags });
}

/** @param {View} view */
async function enroll(view) {
  try {
    const listed = /** @type {Roles} */ (await call(view, '/api/roles', { folder: view.state.current }));
    view.state.roles = listed.roles;
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/**
 * @param {Storage} storage
 * @returns {boolean}
 */
function followKept(storage) {
  return storage.getItem(FOLLOW) === 'true';
}

/** @param {View} view */
function showFollow(view) {
  const button = element(view.document, 'follow');
  button.setAttribute('aria-pressed', String(view.state.following));
  button.classList.toggle('on', view.state.following);
}

/** @param {View} view */
async function follow(view) {
  const { state } = view;
  const seen = state.snapshot;
  if (!state.following || seen === null) {
    return;
  }
  const live = seen.jobs.filter((job) => timing(seen, job.n).live).map((job) => job.n);
  const over = state.panes.filter((pane) => pane.auto && !live.includes(pane.run));
  const fresh = live.filter((run) => !state.panes.some((pane) => pane.run === run));
  await Promise.all([...over.map((pane) => trace(view, pane.run)), ...fresh.map((run) => trace(view, run, true))]);
}

/** @param {View} view */
async function toggleFollow(view) {
  const { state, host } = view;
  state.following = !state.following;
  host.localStorage.setItem(FOLLOW, String(state.following));
  showFollow(view);
  await follow(view);
}

/** @param {View} view */
async function offer(view) {
  try {
    const listed = /** @type {Templates} */ (await call(view, '/api/templates', {}));
    view.state.templates = listed.templates;
  } catch (failure) {
    view.state.templates = [];
    say(view, String(failure), true);
  }
}

/**
 * @param {View} view
 * @param {Role} role
 */
function edit(view, role) {
  const { document } = view;
  view.state.role = role.name;
  element(document, 'role-title').textContent = `Role ${role.name}: ${role.summary}`;
  field(document, 'role-model').value = role.model;
  field(document, 'role-minutes').value = String(role.minutes);
  field(document, 'role-arguments').value = role.arguments;
  field(document, 'role-actions').value = role.actions;
  field(document, 'role-prompt').value = role.prompt;
  element(document, 'roling').hidden = false;
}

/** @param {View} view */
function unedit(view) {
  view.state.role = '';
  element(view.document, 'roling').hidden = true;
}

/**
 * @param {View} view
 * @param {string} name
 * @param {object} change
 */
async function keepRole(view, name, change) {
  const { state } = view;
  const body = { folder: state.current, name, ...change };
  const kept = /** @type {Role} */ (await call(view, '/api/role', body));
  state.roles = state.roles.map((role) => (role.name === kept.name ? kept : role));
  say(view, `Kept the role ${kept.name}: its next run uses it.`, false);
}

/**
 * @param {View} view
 * @param {object} change
 */
async function enrol(view, change) {
  try {
    await keepRole(view, view.state.role, change);
    unedit(view);
    view.acts.paint();
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/**
 * @param {View} view
 * @param {Event} event
 */
async function save(view, event) {
  event.preventDefault();
  await enrol(view, {
    model: typed(view, 'role-model'),
    minutes: typed(view, 'role-minutes'),
    arguments: typed(view, 'role-arguments'),
    actions: typed(view, 'role-actions'),
    prompt: field(view.document, 'role-prompt').value,
  });
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @param {Traced} read
 */
function absorb(view, pane, read) {
  const { lines, pending } = split(pane.pending, read.text);
  pane.pending = pending;
  pane.next = read.next;
  pane.processes = read.processes;
  pane.lines.push(...lines);
  pane.lines.splice(0, Math.max(0, pane.lines.length - MOST_ROWS));
  take(view, pane, lines);
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
async function pullOne(view, pane) {
  const { state } = view;
  if (pane.busy || pane.done) {
    return;
  }
  pane.busy = true;
  try {
    let more = true;
    while (more) {
      const over = pane.over;
      const body = { folder: state.current, run: pane.run, from: pane.next };
      const read = /** @type {Traced} */ (await call(view, '/api/trace', body));
      if (!state.panes.includes(pane)) {
        return;
      }
      absorb(view, pane, read);
      more = read.more;
      pane.done = over && !more;
    }
  } catch (failure) {
    Object.assign(pane, { done: true, failed: String(failure) });
    drawStrip(view, pane);
    say(view, String(failure), true);
  } finally {
    pane.busy = false;
  }
}

/** @param {View} view */
async function pull(view) {
  await Promise.all(view.state.panes.map((pane) => pullOne(view, pane)));
}

/**
 * @param {View} view
 * @param {number} run
 * @param {boolean} [auto]
 */
async function trace(view, run, auto = false) {
  const { state } = view;
  const open = state.panes.find((each) => each.run === run);
  if (open !== undefined) {
    state.panes = state.panes.filter((each) => each !== open);
    view.acts.paint();
    return;
  }
  /** @type {Pane} */
  const pane = {
    run,
    auto,
    next: 0,
    raw: false,
    thinking: true,
    all: false,
    pending: '',
    lines: [],
    marks: [],
    unseen: 0,
    follows: true,
    reading: false,
    held: false,
    busy: false,
    over: false,
    done: false,
    failed: '',
    processes: undefined,
  };
  state.panes.push(pane);
  view.acts.paint();
  await pullOne(view, pane);
}

export {
  answer,
  attempt,
  ask,
  drive,
  edit,
  enrol,
  enroll,
  follow,
  followKept,
  keepRole,
  leave,
  offer,
  perform,
  plan,
  pull,
  save,
  showFollow,
  step,
  toggleFollow,
  trace,
  unask,
  unedit,
};
