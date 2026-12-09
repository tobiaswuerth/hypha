import { call } from './api.js';
import { element, field, say } from './draw.js';
import { ID } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Given} Given */
/** @typedef {import('./types.js').Told} Told */
/** @typedef {(ok: boolean, text: string) => void} Teller */
/** @typedef {import('./types.js').Role} Role */
/** @typedef {import('./types.js').Roles} Roles */
/** @typedef {import('./types.js').Templates} Templates */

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
 * @returns {Teller}
 */
function notice(view) {
  return (ok, text) => say(view, text, !ok);
}

/**
 * @param {View} view
 * @param {string} verb
 * @param {Given} wanted
 * @param {Teller} [told]
 * @returns {Promise<{ ok: boolean, text: string }>}
 */
async function attempt(view, verb, wanted, told = notice(view)) {
  view.state.epoch += 1;
  try {
    const body = { folder: view.state.current, verb, arguments: wanted };
    const reply = /** @type {Told} */ (await call(view, '/api/do', body));
    told(true, reply.text);
    await view.acts.refresh();
    return { ok: true, text: reply.text };
  } catch (failure) {
    told(false, String(failure));
    return { ok: false, text: String(failure) };
  }
}

/**
 * @param {View} view
 * @param {string} verb
 * @param {Given} wanted
 * @param {Teller} [told]
 * @returns {Promise<string | null>}
 */
async function perform(view, verb, wanted, told = notice(view)) {
  const done = await attempt(view, verb, wanted, told);
  return done.ok ? done.text : null;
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
    view.state.ignored = listed.ignored;
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/** @param {View} view */
async function offer(view) {
  try {
    const listed = /** @type {Templates} */ (await call(view, '/api/templates', {}));
    view.state.templates = listed.templates;
    if (listed.problem) {
      say(view, listed.problem, true);
    }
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

export { answer, attempt, ask, edit, enrol, enroll, given, keepRole, offer, perform, plan, save, typed, unask, unedit };
