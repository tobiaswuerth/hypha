import { enroll, offer } from './acts.js';
import { call, Refused } from './api.js';
import { load } from './arrange.js';
import { clearDock } from './dock.js';
import { element, field, say } from './draw.js';
import { clearFlow } from './flow.js';
import { drawProjects } from './lists.js';
import { placed, shownAt, unplace } from './map.js';
import { within } from './model.js';
import { closeNode } from './nodetab.js';
import { loadMine } from './settings.js';
import { clearMap } from './sheet.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Hello} Hello */
/** @typedef {import('./types.js').Opened} Opened */
/** @typedef {import('./types.js').Listed} Listed */
/** @typedef {import('./types.js').Told} Told */

const CURRENT = 'hypha.current';
const DEFAULT_SAID = /^(took your default|your default scheduler setup was not taken|the default playbook)/u;
const OVERLAYS = ['answering', 'roling'];
const NO_PROJECT = "No project yet: type a project's folder above and click Open, or Create to start one in it.";

/**
 * @param {View} view
 * @param {boolean} shown
 */
function showForm(view, shown) {
  const { document } = view;
  element(document, 'adding').hidden = !shown;
  element(document, 'plus').setAttribute('aria-expanded', String(shown));
  if (shown) {
    field(document, 'folder').focus();
  }
}

/** @param {View} view */
function listenProjects(view) {
  const { document } = view;
  element(document, 'plus').addEventListener('click', () =>
    showForm(view, element(document, 'adding').hasAttribute('hidden')),
  );
}

/**
 * @param {View} view
 * @param {string} project
 */
async function choose(view, project) {
  const { host, document } = view;
  Object.assign(view.state, {
    current: project,
    snapshot: null,
    signature: '',
    seen: 0,
    actor: null,
    goal: '',
    roles: [],
    role: '',
    asking: '',
    panes: [],
    hues: {},
    places: placed(host.localStorage, project),
    shown: shownAt(host.localStorage, project),
    frame: null,
    drag: null,
    before: '',
    flowing: null,
    flowAt: 0,
    flowBusy: false,
    editing: null,
    fault: '',
  });
  clearDock(view);
  clearFlow(view);
  clearMap(view);
  closeNode(view);
  host.localStorage.setItem(CURRENT, project);
  for (const id of OVERLAYS) {
    element(document, id).hidden = true;
  }
  drawProjects(view);
  await enroll(view);
  await offer(view);
  await loadMine(view);
  await load(view);
  await view.acts.refresh();
}

/**
 * @param {View} view
 * @param {string} project
 */
async function forget(view, project) {
  const { state, host } = view;
  try {
    const listed = /** @type {Listed} */ (await call(view, '/api/forget', { folder: project }));
    unplace(view, project);
    state.projects = listed.projects;
    if (state.current === project) {
      Object.assign(state, { current: null, snapshot: null, signature: '', panes: [] });
      clearDock(view);
      clearMap(view);
      host.localStorage.removeItem(CURRENT);
      element(view.document, 'view').hidden = true;
    }
    drawProjects(view);
    const [next] = state.projects;
    if (state.current === null && next !== undefined) {
      await choose(view, next);
    }
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/**
 * @param {View} view
 * @param {string} folder
 */
async function enter(view, folder) {
  const opened = /** @type {Opened} */ (await call(view, '/api/open', { folder }));
  field(view.document, 'folder').value = '';
  view.state.projects = opened.projects;
  await choose(view, opened.project);
  showForm(view, false);
  if (opened.took !== '') {
    say(view, opened.took, false);
  }
}

/**
 * @param {View} view
 * @param {globalThis.Event} event
 */
async function open(view, event) {
  event.preventDefault();
  const wanted = field(view.document, 'folder').value.trim();
  if (wanted === '') {
    say(view, 'Type a folder first, like C:\\work\\shop or /home/me/shop.', true);
    return;
  }
  try {
    say(view, '', false);
    await enter(view, wanted);
  } catch (failure) {
    const missing = failure instanceof Refused && failure.code === 'missing';
    const hint = missing ? `\nClick Create to start a project in ${wanted}.` : '';
    say(view, String(failure) + hint, true);
  }
}

/** @param {View} view */
async function create(view) {
  const wanted = field(view.document, 'folder').value.trim();
  if (wanted === '') {
    say(view, 'Type the folder to create the project in first.', true);
    return;
  }
  try {
    const body = { folder: wanted, verb: 'init', arguments: {} };
    const created = /** @type {Told} */ (await call(view, '/api/do', body));
    await enter(view, wanted);
    const lines = created.text.split('\n');
    const kept = lines.slice(1).filter((line) => DEFAULT_SAID.test(line));
    say(view, [...lines.slice(0, 1), ...kept].join('\n'), false);
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/**
 * @param {View} view
 * @param {Hello} hello
 */
async function greet(view, hello) {
  const { state, host } = view;
  state.projects = hello.projects;
  const here = hello.projects.find((project) => within(hello.folder, project));
  const first = [host.localStorage.getItem(CURRENT), here, ...hello.projects]
    .filter((one) => typeof one === 'string')
    .find((one) => hello.projects.includes(one));
  if (first === undefined) {
    drawProjects(view);
    showForm(view, true);
    say(view, NO_PROJECT, false);
    return;
  }
  await choose(view, first);
}

export { CURRENT, choose, create, forget, greet, listenProjects, open };
