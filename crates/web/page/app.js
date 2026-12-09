import { answer, ask, drive, edit, enrol, perform, plan, save, step, unask, unedit } from './acts.js';
import { call, look } from './api.js';
import { keep, resetLayout, saveDefault } from './arrange.js';
import { drawDock, listenDock } from './dock.js';
import { listenDrag } from './drag.js';
import { element, live, say, tune } from './draw.js';
import { drawFlow, listenFlow } from './flow.js';
import { flow, limit, restore, shelve } from './flowacts.js';
import { SHOWN } from './folds.js';
import { arrange, listenFrame, showPanel } from './frame.js';
import { draw, drawProjects } from './lists.js';
import { focusGoal, fold, foldAll, seeAll, tidy, toggleNotes, togglePacked, unfold, unfoldAll } from './map.js';
import { clock, signature } from './model.js';
import { closeNode, show } from './nodetab.js';
import { chooseTemplate, drawPanels } from './panels.js';
import { choose, create, forget, greet, open } from './projects.js';
import { drawMap } from './sheet.js';
import { follow, followKept, pull, showFollow, toggleFollow, trace } from './traces.js';
import { usual } from './tiles.js';

/** @typedef {import('./types.js').Host} Host */
/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Hello} Hello */
/** @typedef {import('./types.js').Told} Told */

const POLL_MS = 1000;
const QUIT =
  'Stop hypha serve? This view closes and no further agent starts, and an agent still at work may be ended with it: pause first, and stop once the agents are done, to let them finish.';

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

/** @param {View} view */
function paint(view) {
  const seen = view.state.snapshot;
  if (seen === null) {
    return;
  }
  draw(view, seen);
  drawPanels(view, seen);
  drawMap(view, seen);
  drawDock(view, seen);
  drawFlow(view);
}

/** @param {View} view */
function remap(view) {
  const seen = view.state.snapshot;
  if (seen !== null) {
    drawMap(view, seen);
  }
}

/**
 * @param {View} view
 * @param {string} name
 */
async function halt(view, name) {
  if (view.host.confirm(`Stop ${name}? Its command ends, and its task is handed back with a checkpoint.`)) {
    await perform(view, 'stop', { name });
  }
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
async function refresh(view) {
  const { state } = view;
  const project = state.current;
  if (project === null || state.stopped) {
    return;
  }
  try {
    const seen = await look(view, project, state.snapshot);
    if (project !== state.current || state.stopped) {
      return;
    }
    live(view, `live · change ${seen.seq} · ${clock(seen.now)}`, false);
    state.snapshot = seen;
    tune(view, seen);
    const now = signature(seen);
    if (now !== state.signature) {
      state.signature = now;
      paint(view);
    }
    await follow(view);
    await flow(view);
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
    await pull(view);
  }
  if (!view.state.stopped) {
    view.host.setTimeout(() => tick(view), POLL_MS);
  }
}

/** @param {View} view */
function listen(view) {
  const { document } = view;
  /**
   * @param {string} id
   * @param {string} kind
   * @param {(event: globalThis.Event) => unknown} heard
   */
  const on = (id, kind, heard) => element(document, id).addEventListener(kind, heard);
  on('adding', 'submit', (event) => open(view, event));
  on('create', 'click', () => create(view));
  on('stop', 'click', () => stop(view));
  on('close', 'click', () => closeNode(view));
  on('notice', 'click', () => say(view, '', false));
  on('driving', 'submit', (event) => {
    event.preventDefault();
    return drive(view, {});
  });
  on('follow', 'click', () => toggleFollow(view));
  on('template', 'change', () => chooseTemplate(view));
  on('start', 'click', () => drive(view, { start: true }));
  on('pause', 'click', () => perform(view, 'drive', { pause: true }));
  on('fewer', 'click', () => step(view, -1));
  on('more', 'click', () => step(view, 1));
  on('goaling', 'submit', (event) => plan(view, event));
  on('answering', 'submit', (event) => answer(view, event));
  on('unask', 'click', () => unask(view));
  on('roling', 'submit', (event) => save(view, event));
  on('role-reset', 'click', () => enrol(view, { reset: true }));
  on('role-cancel', 'click', () => unedit(view));
  on('layout-save', 'click', () => saveDefault(view));
  on('layout-reset', 'click', () => resetLayout(view));
  on('tidy', 'click', () => {
    tidy(view);
    paint(view);
  });
  on('map-fit', 'click', () => seeAll(view));
  on('map-focus', 'click', () => focusGoal(view));
  on('fold-all', 'click', () => foldAll(view));
  on('unfold-all', 'click', () => unfoldAll(view));
  on('map-notes', 'click', () => toggleNotes(view));
  on('map-packed', 'click', () => togglePacked(view));
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && view.state.moving === null && view.state.sizing === null) {
      closeNode(view);
    }
  });
  document.addEventListener('visibilitychange', () => refresh(view));
  listenDock(view);
  listenFlow(view);
  listenFrame(view);
  listenDrag(view);
}

/** @param {View} view */
async function begin(view) {
  listen(view);
  showFollow(view);
  drawProjects(view);
  if (view.token === '') {
    say(view, 'Open the address that hypha serve printed, with its #token at the end.', true);
    return;
  }
  try {
    const hello = /** @type {Hello} */ (await call(view, '/api/hello', {}));
    await greet(view, hello);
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
      projects: [],
      current: null,
      snapshot: null,
      signature: '',
      seen: 0,
      actor: null,
      kind: 'finding',
      stopped: false,
      goal: '',
      filled: false,
      folded: false,
      layout: usual(),
      node: false,
      before: '',
      tracing: false,
      arranged: '',
      saving: false,
      pending: false,
      dropped: false,
      moving: null,
      roles: [],
      ignored: [],
      templates: [],
      role: '',
      asking: '',
      panes: [],
      following: followKept(host.localStorage),
      hues: {},
      sizing: null,
      places: {},
      shown: { ...SHOWN },
      frame: null,
      drag: null,
      flowing: null,
      flowAt: 0,
      flowBusy: false,
      follows: false,
      editing: null,
      fault: '',
    },
    acts: {
      show: (id) => show(view, id),
      choose: (project) => choose(view, project),
      forget: (project) => forget(view, project),
      filter: (actor) => {
        view.state.actor = view.state.actor === actor ? null : actor;
        paint(view);
      },
      pick: (kind) => {
        view.state.kind = kind;
        paint(view);
      },
      copy: (text) => copy(view, text),
      halt: (name) => halt(view, name),
      refresh: () => refresh(view),
      paint: () => {
        paint(view);
        arrange(view);
      },
      aim: (goal) => {
        view.state.goal = goal;
        paint(view);
      },
      ask: (question) => ask(view, question),
      edit: (role) => edit(view, role),
      trace: (run) => trace(view, run),
      remap: () => remap(view),
      keep: () => keep(view),
      panel: (name) => showPanel(view, name),
      flow: (force) => flow(view, force),
      limit: (editing, value) => limit(view, editing, value),
      restore: (editing) => restore(view, editing),
      shelve: (verb, name, replace) => shelve(view, verb, name, replace),
      fold: (goal) => fold(view, goal),
      unfold: (goal) => unfold(view, goal),
    },
  };
  return begin(view);
}

export { POLL_MS, start };
