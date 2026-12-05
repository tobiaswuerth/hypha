import { attempt, enroll, keepRole, perform } from './acts.js';
import { flowing } from './api.js';
import { say } from './draw.js';
import { drawFlow, showing } from './flow.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Given} Given */
/** @typedef {import('./types.js').Editing} Editing */

const FLOW_SECONDS = 5;
const ROLE = 'role:';

/**
 * @param {View} view
 * @param {boolean} [force]
 */
async function flow(view, force = false) {
  const { state } = view;
  const [project, seen] = [state.current, state.snapshot];
  if (force) {
    state.flowAt = Number.NEGATIVE_INFINITY;
  }
  if (project === null || seen === null || !showing(view)) {
    return;
  }
  if (Math.abs(seen.now - state.flowAt) < FLOW_SECONDS) {
    drawFlow(view);
    return;
  }
  if (state.flowBusy) {
    return;
  }
  Object.assign(state, { flowBusy: true, flowAt: seen.now });
  try {
    const answer = await flowing(view, project);
    if (project === state.current) {
      state.flowing = answer;
      drawFlow(view);
    }
  } catch (failure) {
    say(view, String(failure), true);
  } finally {
    if (project === state.current) {
      state.flowBusy = false;
    }
  }
}

/**
 * @param {Editing} editing
 * @param {number} value
 * @returns {[string, Given]}
 */
function change(editing, value) {
  const { key, source } = editing.bound;
  if (source === 'policy') {
    return ['policy', { set: [`${key}=${value}`] }];
  }
  return ['drive', { [key.replaceAll('_', '-')]: value }];
}

/**
 * @param {View} view
 * @param {() => Promise<{ ok: boolean, text: string }>} send
 */
async function settle(view, send) {
  const done = await send();
  const { state } = view;
  if (done.ok) {
    Object.assign(state, { editing: null, fault: '' });
    await flow(view, true);
  } else {
    state.fault = done.text;
  }
  drawFlow(view);
}

/**
 * @param {View} view
 * @param {Editing} editing
 * @param {number} value
 */
async function limit(view, editing, value) {
  const [verb, wanted] = change(editing, value);
  const name = editing.owner.slice(ROLE.length);
  const minutes = async () => {
    try {
      await keepRole(view, name, { minutes: String(value) });
      view.acts.paint();
      return { ok: true, text: '' };
    } catch (failure) {
      say(view, String(failure), true);
      return { ok: false, text: String(failure) };
    }
  };
  await settle(view, editing.bound.source === 'role' ? minutes : () => attempt(view, verb, wanted));
}

/**
 * @param {View} view
 * @param {Editing} editing
 */
async function restore(view, editing) {
  await settle(view, () => attempt(view, 'policy', { reset: [editing.bound.key] }));
}

/**
 * @param {string} verb
 * @param {string} name
 * @param {boolean} replace
 */
function worried(verb, name, replace) {
  if (replace) {
    return `Replace the playbook ${name} with this project's setup?`;
  }
  const apply = `Apply the playbook ${name}? It writes its policy, drive settings and roles into this project; what it leaves out stays.`;
  return verb === 'apply' ? apply : '';
}

/**
 * @param {View} view
 * @param {string} verb
 * @param {string} name
 * @param {boolean} replace
 */
async function shelve(view, verb, name, replace) {
  const question = worried(verb, name, replace);
  if (question !== '' && !view.host.confirm(question)) {
    return;
  }
  const wanted = replace ? { [verb]: name, replace: true } : { [verb]: name };
  if ((await perform(view, 'playbook', wanted)) === null) {
    return;
  }
  if (verb === 'apply') {
    await enroll(view);
    view.acts.paint();
  }
  await flow(view, true);
}

export { flow, limit, restore, shelve };
