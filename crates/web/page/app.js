import { call, look, Refused } from './api.js';
import { draw, drawProjects, element, linked } from './draw.js';
import { clock, pieces, signature } from './model.js';

/** @typedef {import('./types.js').Host} Host */
/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Hello} Hello */
/** @typedef {import('./types.js').Told} Told */

const POLL_MS = 2000;
const PROJECTS = 'hypha.projects';
const CURRENT = 'hypha.current';

/**
 * @param {Storage} storage
 * @returns {string[]}
 */
function remembered(storage) {
  try {
    const list = JSON.parse(storage.getItem(PROJECTS) ?? '[]');
    return Array.isArray(list) ? list.filter((one) => typeof one === 'string') : [];
  } catch {
    return [];
  }
}

/** @param {View} view */
function remember(view) {
  const { host, state } = view;
  host.localStorage.setItem(PROJECTS, JSON.stringify(state.projects));
  if (state.current === null) {
    host.localStorage.removeItem(CURRENT);
  } else {
    host.localStorage.setItem(CURRENT, state.current);
  }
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
 * @param {string} text
 */
async function copy(view, text) {
  try {
    await view.host.navigator.clipboard.writeText(text);
    live(view, 'copied the command', false);
  } catch {
    live(view, 'could not copy: select the command and copy it by hand', true);
  }
}

/**
 * @param {View} view
 * @param {string} project
 */
function adopt(view, project) {
  if (!view.state.projects.includes(project)) {
    view.state.projects.push(project);
  }
}

/**
 * @param {View} view
 * @param {string} project
 */
async function choose(view, project) {
  adopt(view, project);
  Object.assign(view.state, { current: project, snapshot: null, signature: '', seen: 0, actor: null });
  remember(view);
  drawProjects(view);
  await refresh(view);
}

/**
 * @param {View} view
 * @param {string} project
 */
async function forget(view, project) {
  const { state } = view;
  state.projects = state.projects.filter((one) => one !== project);
  if (state.current === project) {
    Object.assign(state, { current: state.projects[0] ?? null, snapshot: null, signature: '', seen: 0 });
    element(view.document, 'view').hidden = true;
  }
  remember(view);
  drawProjects(view);
  await refresh(view);
}

/** @param {View} view */
function typed(view) {
  return /** @type {HTMLInputElement} */ (element(view.document, 'folder'));
}

/**
 * @param {View} view
 * @param {globalThis.Event} event
 */
async function open(view, event) {
  event.preventDefault();
  const wanted = typed(view).value.trim();
  if (wanted === '') {
    say(view, 'Type a folder first, like C:\\work\\shop or /home/me/shop.', true);
    return;
  }
  try {
    const seen = await look(view, wanted);
    typed(view).value = '';
    say(view, '', false);
    await choose(view, seen.project);
  } catch (failure) {
    const missing = failure instanceof Refused && failure.code === 'missing';
    const hint = missing ? `\nClick Create to start a project in ${wanted}.` : '';
    say(view, String(failure) + hint, true);
  }
}

/** @param {View} view */
async function create(view) {
  const wanted = typed(view).value.trim();
  if (wanted === '') {
    say(view, 'Type the folder to create the project in first.', true);
    return;
  }
  try {
    const created = /** @type {Told} */ (await call(view, '/api/init', { folder: wanted }));
    typed(view).value = '';
    say(view, created.text, false);
    const seen = await look(view, wanted);
    await choose(view, seen.project);
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/** @param {View} view */
function naming(view) {
  return /** @type {HTMLInputElement} */ (element(view.document, 'agent-name'));
}

/**
 * @param {View} view
 * @param {Event} event
 */
async function launch(view, event) {
  event.preventDefault();
  const name = naming(view).value.trim();
  if (name === '') {
    say(view, 'Type a name for the new agent first, like a or review-bot.', true);
    return;
  }
  try {
    const started = /** @type {Told} */ (await call(view, '/api/run', { folder: view.state.current, name }));
    naming(view).value = '';
    say(view, started.text, false);
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/**
 * @param {View} view
 * @param {string} name
 */
async function halt(view, name) {
  if (!view.host.confirm(`Stop ${name}? Its command ends; its claims stay until their leases run out.`)) {
    return;
  }
  try {
    const asked = /** @type {Told} */ (await call(view, '/api/stop', { folder: view.state.current, name }));
    say(view, asked.text, false);
  } catch (failure) {
    say(view, String(failure), true);
  }
}
/** @param {View} view */
async function stop(view) {
  if (!view.host.confirm('Stop hypha web? The agents keep working; only this view closes.')) {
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

/**
 * @param {View} view
 * @param {string} id
 */
async function show(view, id) {
  try {
    const shown = /** @type {Told} */ (await call(view, '/api/show', { folder: view.state.current, id }));
    element(view.document, 'detail-title').textContent = id;
    element(view.document, 'detail-text').replaceChildren(...linked(view, pieces(shown.text)));
    element(view.document, 'detail').hidden = false;
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/**
 * @param {View} view
 * @param {string | null} actor
 */
function filter(view, actor) {
  view.state.actor = view.state.actor === actor ? null : actor;
  draw(view);
}

/**
 * @param {View} view
 * @param {string} kind
 */
function pick(view, kind) {
  view.state.kind = kind;
  draw(view);
}

/** @param {View} view */
async function refresh(view) {
  const { state } = view;
  const project = state.current;
  if (project === null || state.stopped) {
    return;
  }
  try {
    const seen = await look(view, project);
    if (project !== state.current || state.stopped) {
      return;
    }
    live(view, `live · change ${seen.seq} · ${clock(seen.now)}`, false);
    state.snapshot = seen;
    const now = signature(seen);
    if (now !== state.signature) {
      state.signature = now;
      draw(view);
    }
  } catch (failure) {
    if (!state.stopped) {
      live(view, `offline: ${String(failure)}`, true);
    }
  }
}

/** @param {View} view */
async function tick(view) {
  if (!view.document.hidden) {
    await refresh(view);
  }
  if (!view.state.stopped) {
    view.host.setTimeout(() => tick(view), POLL_MS);
  }
}

/** @param {View} view */
function listen(view) {
  const { document } = view;
  const close = () => {
    element(document, 'detail').hidden = true;
  };
  element(document, 'adding').addEventListener('submit', (event) => open(view, event));
  element(document, 'create').addEventListener('click', () => create(view));
  element(document, 'stop').addEventListener('click', () => stop(view));
  element(document, 'close').addEventListener('click', close);
  element(document, 'notice').addEventListener('click', () => say(view, '', false));
  element(document, 'launching').addEventListener('submit', (event) => launch(view, event));
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      close();
    }
  });
  document.addEventListener('visibilitychange', () => refresh(view));
}

/**
 * @param {View} view
 * @param {string} here
 */
async function greet(view, here) {
  try {
    const seen = await look(view, here);
    adopt(view, seen.project);
    view.state.current ??= seen.project;
  } catch {
    if (view.state.current === null) {
      say(
        view,
        `No project in ${here} or above it: type a folder above and click Open, or Create to start one.`,
        false,
      );
    }
  }
  remember(view);
  drawProjects(view);
  await refresh(view);
}

/** @param {View} view */
async function begin(view) {
  listen(view);
  drawProjects(view);
  if (view.token === '') {
    say(view, 'Open the address that hypha web printed, with its #token at the end.', true);
    return;
  }
  try {
    const hello = /** @type {Hello} */ (await call(view, '/api/hello', {}));
    await greet(view, hello.folder);
  } catch (failure) {
    live(view, `offline: ${String(failure)}`, true);
  }
  view.host.setTimeout(() => tick(view), POLL_MS);
}

/** @param {Host} host */
function start(host) {
  /** @type {View} */
  const view = {
    host,
    document: host.document,
    token: host.location.hash.slice(1),
    state: {
      projects: remembered(host.localStorage),
      current: host.localStorage.getItem(CURRENT),
      snapshot: null,
      signature: '',
      seen: 0,
      actor: null,
      kind: 'finding',
      stopped: false,
    },
    acts: {
      show: (id) => show(view, id),
      choose: (project) => choose(view, project),
      forget: (project) => forget(view, project),
      filter: (actor) => filter(view, actor),
      pick: (kind) => pick(view, kind),
      copy: (text) => copy(view, text),
      halt: (name) => halt(view, name),
    },
  };
  return begin(view);
}

export { CURRENT, POLL_MS, PROJECTS, start };
