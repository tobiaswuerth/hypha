import { call } from './api.js';
import { element, field, say } from './draw.js';
import { ID } from './model.js';
import { digest } from './digest.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Given} Given */
/** @typedef {import('./types.js').Told} Told */
/** @typedef {import('./types.js').Role} Role */
/** @typedef {import('./types.js').Roles} Roles */
/** @typedef {import('./types.js').Traced} Traced */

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
 * @returns {Promise<string | null>}
 */
async function perform(view, verb, wanted) {
  try {
    const body = { folder: view.state.current, verb, arguments: wanted };
    const told = /** @type {Told} */ (await call(view, '/api/do', body));
    say(view, told.text, false);
    await view.acts.refresh();
    return told.text;
  } catch (failure) {
    say(view, String(failure), true);
    return null;
  }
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
 * @param {object} change
 */
async function enrol(view, change) {
  const { state } = view;
  try {
    const body = { folder: state.current, name: state.role, ...change };
    const kept = /** @type {Role} */ (await call(view, '/api/role', body));
    state.roles = state.roles.map((role) => (role.name === kept.name ? kept : role));
    unedit(view);
    say(view, `Kept the role ${kept.name}: its next run uses it.`, false);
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

/** @param {View} view */
async function pull(view) {
  const { state, document } = view;
  const { watch } = state;
  if (watch === null) {
    return;
  }
  try {
    const body = { folder: state.current, run: watch.run, from: watch.next };
    const read = /** @type {Traced} */ (await call(view, '/api/trace', body));
    if (state.watch !== watch) {
      return;
    }
    const text = element(document, 'detail-text');
    text.append(digest(read.text, watch.raw));
    text.scrollTop = text.scrollHeight;
    watch.next = read.next;
    if (read.more) {
      await pull(view);
    }
  } catch (failure) {
    state.watch = null;
    say(view, String(failure), true);
  }
}

/**
 * @param {View} view
 * @param {number} run
 */
async function reread(view, run) {
  view.state.watch = { run, next: 0, raw: field(view.document, 'raw').checked };
  element(view.document, 'detail-text').replaceChildren();
  await pull(view);
}

/**
 * @param {View} view
 * @param {number} run
 * @param {string} title
 */
async function follow(view, run, title) {
  const { document } = view;
  element(document, 'detail-title').textContent = `What ${title} writes`;
  element(document, 'rawing').hidden = false;
  element(document, 'detail').hidden = false;
  await reread(view, run);
}

/** @param {View} view */
async function retrace(view) {
  const { watch } = view.state;
  if (watch !== null) {
    await reread(view, watch.run);
  }
}

export { answer, ask, drive, edit, enrol, enroll, follow, perform, plan, pull, retrace, save, step, unask, unedit };
