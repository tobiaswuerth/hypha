import { given, perform, typed } from './acts.js';
import { call } from './api.js';
import { resetBuiltIn, resetLayout, saveDefault } from './arrange.js';
import { button, el, element, field, live, say, section } from './draw.js';
import { closeMenu } from './frame.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').DriveDefault} DriveDefault */
/** @typedef {import('./types.js').Defaulted} Defaulted */
/** @typedef {import('./types.js').Told} Told */
/** @typedef {import('./acts.js').Teller} Teller */

const SECTIONS = ['scheduler', 'roles', 'layout', 'server'];
const OTHER = 'other';
const MOST_COMMAND_CHARS = 4000;
const TOLD = ['driving-told', 'mine-told'];
const FOCUSABLE = 'select, input, textarea, button:not([disabled])';
const NO_DEFAULT =
  'No default of yours yet: Save as my default keeps this setup for new projects and for those opened without a command.';
const QUIT =
  'Stop hypha serve? This view closes and no further agent starts, and an agent still at work may be ended with it: pause first, and stop once the agents are done, to let them finish.';
/** @type {Record<string, [number, number]>} */
const WAYS = { ArrowDown: [1, 0], ArrowUp: [-1, 0], Home: [0, 0], End: [0, -1] };

/** @param {View} view */
function dialog(view) {
  return /** @type {HTMLDialogElement} */ (element(view.document, 'settings'));
}

/** @param {View} view */
function isOpen(view) {
  return dialog(view).open;
}

/**
 * @param {View} view
 * @param {string} name
 */
function showSection(view, name) {
  const { document } = view;
  for (const each of SECTIONS) {
    const chosen = each === name;
    element(document, `settings-${each}`).hidden = !chosen;
    const tab = element(document, `settings-tab-${each}`);
    tab.setAttribute('aria-selected', String(chosen));
    tab.setAttribute('tabindex', chosen ? '0' : '-1');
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

/** @param {View} view */
function fillScheduler(view) {
  const { document, state } = view;
  const drive = state.snapshot?.drive;
  if (drive === undefined) {
    return;
  }
  field(document, 'command').value = drive.command;
  drawTemplates(view);
  field(document, 'model').value = drive.model;
  field(document, 'runs').value = String(drive.runs);
  field(document, 'check-seconds').value = String(drive.checkSeconds);
}

/** @param {View} view */
function scheduled(view) {
  return {
    ...given({ command: typed(view, 'command') }),
    model: typed(view, 'model'),
    runs: Number(typed(view, 'runs')),
    'check-seconds': Number(typed(view, 'check-seconds')),
  };
}

/**
 * @param {View} view
 * @param {string} id
 * @param {string} done
 * @returns {Teller}
 */
function teller(view, id, done) {
  return (ok, text) => {
    const told = element(view.document, id);
    told.textContent = ok ? done : text;
    told.classList.toggle('failed', !ok);
    told.hidden = false;
  };
}

/**
 * @param {View} view
 * @param {string} id
 * @param {string} done
 * @param {import('./types.js').Given} wanted
 */
async function steer(view, id, done, wanted) {
  const command = typed(view, 'command');
  if (command.length > MOST_COMMAND_CHARS) {
    const long = `the command is ${command.length} characters long: keep it to at most ${MOST_COMMAND_CHARS}, and put what does not fit in a script that it runs`;
    teller(view, id, done)(false, long);
    return false;
  }
  return (await perform(view, 'drive', wanted, teller(view, id, done))) !== null;
}

/** @param {View} view */
function drawMine(view) {
  const { document, state } = view;
  const { mine, mineProblem } = state;
  const text = mine === null ? NO_DEFAULT : `Your default: ${mine.text}.`;
  element(document, 'mine-text').textContent =
    mineProblem === '' ? text : `Your default cannot be read: ${mineProblem}`;
  element(document, 'mine-use').toggleAttribute('disabled', mine === null);
}

/** @param {View} view */
async function loadMine(view) {
  try {
    const answer = /** @type {DriveDefault} */ (await call(view, '/api/drive-default', {}));
    Object.assign(view.state, { mine: answer.default, mineProblem: '' });
  } catch (failure) {
    Object.assign(view.state, { mine: null, mineProblem: String(failure) });
  }
  drawMine(view);
}

/** @param {View} view */
async function saveMine(view) {
  if (await steer(view, 'mine-told', 'Kept as your default.', { ...scheduled(view), 'save-default': true })) {
    await loadMine(view);
  }
}

/** @param {View} view */
async function useMine(view) {
  const { text } = /** @type {Defaulted} */ (view.state.mine);
  const asked = `Write your default over this project's scheduler setup? ${text.charAt(0).toUpperCase()}${text.slice(1)}.`;
  const told = teller(view, 'mine-told', 'Took your default.');
  if (view.host.confirm(asked) && (await perform(view, 'drive', { 'use-default': true }, told)) !== null) {
    fillScheduler(view);
  }
}

/**
 * @param {View} view
 * @param {string} name
 * @param {HTMLElement | null} opener
 */
function openSettings(view, name, opener) {
  const box = dialog(view);
  if (!box.open) {
    closeMenu(view);
    for (const id of TOLD) {
      element(view.document, id).hidden = true;
    }
    view.state.opener = opener ?? /** @type {HTMLElement} */ (view.document.activeElement);
    fillScheduler(view);
    drawMine(view);
    box.showModal();
  }
  showSection(view, name);
  const first = element(view.document, `settings-${name}`).querySelector(FOCUSABLE);
  /** @type {HTMLElement} */ (first).focus();
}

/** @param {View} view */
function closeSettings(view) {
  dialog(view).close();
  /** @type {HTMLElement} */ (view.state.opener).focus();
  view.state.opener = null;
}

/**
 * @param {View} view
 * @param {globalThis.KeyboardEvent} event
 */
function walk(view, event) {
  const tab = /** @type {Element} */ (event.target);
  const way = WAYS[event.key];
  if (way === undefined) {
    return;
  }
  event.preventDefault();
  const at = SECTIONS.indexOf(String(tab.getAttribute('data-section')));
  const [by, fixed] = way;
  const next = by === 0 ? SECTIONS.at(fixed) : SECTIONS.at((at + by) % SECTIONS.length);
  showSection(view, String(next));
  element(view.document, `settings-tab-${next}`).focus();
}

/** @param {View} view */
function drawRoles(view) {
  section(view, 'roles', [view.state.roles, view.state.ignored], () => roled(view));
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
  const ignored = view.state.ignored.map((said) =>
    el(document, 'li', {}, el(document, 'span', { class: 'tag trouble' }, 'IGNORED'), el(document, 'span', {}, said)),
  );
  return [el(document, 'ul', { class: 'rows' }, [...rows, ...ignored])];
}

/** @param {View} view */
async function stop(view) {
  if (!view.host.confirm(QUIT)) {
    return;
  }
  try {
    const stopped = /** @type {Told} */ (await call(view, '/api/quit', {}));
    view.state.stopped = true;
    live(view, 'stopped', true);
    say(view, stopped.text, false);
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/** @param {View} view */
function listenSettings(view) {
  const { document } = view;
  /**
   * @param {string} id
   * @param {string} kind
   * @param {(event: globalThis.Event) => unknown} heard
   */
  const on = (id, kind, heard) => element(document, id).addEventListener(kind, heard);
  on('settings-open', 'click', () => openSettings(view, 'scheduler', element(document, 'settings-open')));
  on('settings-close', 'click', () => closeSettings(view));
  for (const name of SECTIONS) {
    on(`settings-tab-${name}`, 'click', () => showSection(view, name));
  }
  on('settings-tabs', 'keydown', (event) => walk(view, /** @type {KeyboardEvent} */ (event)));
  on('template', 'change', () => chooseTemplate(view));
  on('driving', 'submit', (event) => {
    event.preventDefault();
    return steer(view, 'driving-told', 'Kept the scheduler settings.', scheduled(view));
  });
  on('mine-save', 'click', () => saveMine(view));
  on('mine-use', 'click', () => useMine(view));
  on('layout-save', 'click', () => saveDefault(view));
  on('layout-reset', 'click', () => resetLayout(view));
  on('layout-builtin', 'click', () => resetBuiltIn(view));
  on('stop', 'click', () => stop(view));
}

export { closeSettings, drawRoles, isOpen, listenSettings, loadMine, openSettings };
