import { perform } from './acts.js';
import { element, field, say } from './draw.js';
import { driving } from './runs.js';
import { openSettings } from './settings.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */

const MOST_AGENTS = 16;
const SILENT = 'The scheduler has said nothing yet';
const OUT_OF_RANGE = `Agents at once is a whole number from 1 to ${MOST_AGENTS}.`;
const STARTED = 'Started: agents start as work is due.';
const PAUSED = 'Paused: no further agent starts, and those at work finish their job.';

/**
 * @param {View} view
 * @param {string} short
 * @returns {import('./acts.js').Teller}
 */
function briefly(view, short) {
  return (ok, text) => say(view, ok ? short : text, !ok);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawBar(view, seen) {
  const { document, state } = view;
  const told = driving(seen);
  element(document, 'cockpit').hidden = false;
  element(document, 'start').hidden = told.on;
  element(document, 'pause').hidden = !told.on;
  const pill = element(document, 'drive-state');
  pill.textContent = told.state;
  pill.className = told.on ? 'tag working' : 'tag settled';
  pill.title = told.said === '' ? SILENT : told.said;
  element(document, 'drive-said').textContent = told.said === '' ? SILENT : told.said;
  element(document, 'crew').textContent = told.crew;
  element(document, 'spent').textContent = `${told.spent} runs spent`;
  element(document, 'setup').hidden = seen.drive.command !== '';
  const agents = field(document, 'agents');
  if (document.activeElement !== agents) {
    agents.value = String(seen.drive.agents);
  }
  const project = String(state.current);
  if (!state.greeted.includes(project)) {
    state.greeted.push(project);
    if (seen.drive.command === '') {
      openSettings(view, 'scheduler', element(document, 'settings-open'));
    }
  }
}

/**
 * @param {View} view
 * @param {number} agents
 */
async function steer(view, agents) {
  field(view.document, 'agents').value = String(agents);
  await perform(view, 'drive', { agents }, (ok, text) => {
    if (!ok) {
      say(view, text, true);
    }
  });
}

/**
 * @param {View} view
 * @param {number} by
 */
async function step(view, by) {
  const next = Number(field(view.document, 'agents').value) + by;
  if (next >= 1 && next <= MOST_AGENTS) {
    await steer(view, next);
  }
}

/** @param {View} view */
async function typed(view) {
  const wanted = Number(field(view.document, 'agents').value);
  if (Number.isInteger(wanted) && wanted >= 1 && wanted <= MOST_AGENTS) {
    await steer(view, wanted);
    return;
  }
  say(view, OUT_OF_RANGE, true);
  field(view.document, 'agents').value = String(/** @type {Snapshot} */ (view.state.snapshot).drive.agents);
}

/** @param {View} view */
function toggleSaid(view) {
  const said = element(view.document, 'drive-said');
  said.hidden = !said.hidden;
  element(view.document, 'drive-state').setAttribute('aria-expanded', String(!said.hidden));
}

/** @param {View} view */
function listenBar(view) {
  const { document } = view;
  /**
   * @param {string} id
   * @param {string} kind
   * @param {() => unknown} heard
   */
  const on = (id, kind, heard) => element(document, id).addEventListener(kind, heard);
  on('start', 'click', () => perform(view, 'drive', { start: true }, briefly(view, STARTED)));
  on('pause', 'click', () => perform(view, 'drive', { pause: true }, briefly(view, PAUSED)));
  on('agents', 'focus', () => {
    field(document, 'agents').dataset['held'] = field(document, 'agents').value;
  });
  on('agents', 'blur', () => {
    const agents = field(document, 'agents');
    if (agents.value === agents.dataset['held']) {
      agents.value = String(/** @type {Snapshot} */ (view.state.snapshot).drive.agents);
    }
  });
  on('fewer', 'click', () => step(view, -1));
  on('more', 'click', () => step(view, 1));
  on('agents', 'change', () => typed(view));
  on('drive-state', 'click', () => toggleSaid(view));
  on('setup-show', 'click', () => openSettings(view, 'scheduler', element(document, 'setup-show')));
}

export { drawBar, listenBar };
