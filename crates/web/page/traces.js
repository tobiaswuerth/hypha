import { call, Refused } from './api.js';
import { split } from './digest.js';
import { drawStrip, MOST_ROWS, take } from './dock.js';
import { element, say } from './draw.js';
import { timing } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Traced} Traced */
/** @typedef {import('./types.js').Pane} Pane */

const FOLLOW = 'hypha.follow';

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
    if (pane.failed !== '') {
      pane.failed = '';
      drawStrip(view, pane);
    }
  } catch (failure) {
    const told = String(failure);
    if (pane.failed !== told) {
      say(view, told, true);
    }
    Object.assign(pane, { done: failure instanceof Refused, failed: told });
    drawStrip(view, pane);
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
    top: 0,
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

export { follow, followKept, pull, showFollow, toggleFollow, trace };
