/** @typedef {import('./model.js').Snapshot} Snapshot */
/** @typedef {import('./model.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Job} Job */
/** @typedef {import('./model.js').Run} Run */
/** @typedef {import('./model.js').Spawned} Spawned */
/** @typedef {import('./model.js').Shift} Shift */
/** @typedef {import('./model.js').Timing} Timing */
/** @typedef {import('./model.js').Branch} Branch */
/** @typedef {import('./model.js').Titled} Titled */
/** @typedef {import('./model.js').Card} Card */
/** @typedef {import('./model.js').Holder} Holder */
/** @typedef {import('./model.js').Opened} Opened */

import { BLOCKED_BY, CLOSED, FRUITLESS, HUES, LAST_SHARE, MINUTE, ago, clock, timer } from './model.js';

/** @param {Snapshot} snapshot */
export function driving(snapshot) {
  const { drive } = snapshot;
  const line = `${drive.agents} at once · ${drive.spent} of ${drive.runs} runs spent`;
  const said = drive.said === '' ? '' : `${clock(drive.saidAt)} ${drive.said}`;
  return { on: drive.on, state: drive.on ? 'on' : 'paused', line, spent: `${drive.spent} of ${drive.runs}`, said };
}

/**
 * @param {Job} job
 * @param {boolean} running
 */
function finished(job, running) {
  if (job.endedAt > 0) {
    return `${job.result} after ${ago(job.endedAt - job.startedAt)}`;
  }
  return running ? '' : 'ended without a word';
}

/**
 * @param {Snapshot} snapshot
 * @returns {Shift[]}
 */
export function shifts(snapshot) {
  const running = new Set(snapshot.runs.map((run) => run.name));
  return snapshot.jobs.map((job) => {
    const label = `#${job.n} ${job.name} · ${job.role}`;
    const over = finished(job, running.has(job.name));
    const state = over === '' ? `running for ${ago(snapshot.now - job.startedAt)}` : over;
    const failed = job.endedAt === 0 ? !running.has(job.name) : FRUITLESS.includes(job.result);
    return { n: job.n, label, node: job.node, state, hint: job.ending, failed };
  });
}

/**
 * @param {Snapshot} snapshot
 * @param {number} n
 * @returns {Timing}
 */
export function timing(snapshot, n) {
  const none = { text: '', value: 0, max: 0, late: false, live: false };
  const job = snapshot.jobs.find((one) => one.n === n);
  if (job === undefined) {
    return none;
  }
  const run = snapshot.runs.find((one) => one.name === job.name);
  if (run === undefined || job.endedAt > 0) {
    return { ...none, text: finished(job, run !== undefined) };
  }
  const elapsed = Math.max(0, snapshot.now - job.startedAt);
  const total = run.minutes * MINUTE;
  if (total === 0) {
    return { ...none, text: `running for ${ago(elapsed)}`, live: true };
  }
  const left = total > elapsed ? `${Math.ceil((total - elapsed) / MINUTE)} min left` : 'out of time';
  const text = `${timer(elapsed)} of ${run.minutes} min · ${left}`;
  const late = (total - elapsed) * LAST_SHARE <= total;
  return { text, value: Math.min(elapsed, total), max: total, late, live: true };
}

/**
 * @param {Snapshot} snapshot
 * @param {number} n
 */
export function ended(snapshot, n) {
  return snapshot.jobs.some((job) => job.n === n && job.endedAt > 0);
}

/**
 * @param {Snapshot} snapshot
 * @param {number} n
 * @returns {Titled}
 */
export function titled(snapshot, n) {
  const job = snapshot.jobs.find((one) => one.n === n);
  return job === undefined
    ? { name: `run ${n}`, role: '', node: '' }
    : { name: job.name, role: job.role, node: job.node };
}

/**
 * @param {Spawned} one
 * @param {Map<number, Spawned>} byPid
 */
function depth(one, byPid) {
  const seen = new Set([one.pid]);
  let count = 0;
  for (let up = byPid.get(one.parent); up !== undefined && !seen.has(up.pid); up = byPid.get(up.parent)) {
    seen.add(up.pid);
    count += 1;
  }
  return count;
}

/**
 * @param {Spawned[]} processes
 * @returns {Branch[]}
 */
export function outline(processes) {
  const byPid = new Map(processes.map((one) => [one.pid, one]));
  return processes.map((one) => ({ pid: one.pid, name: one.name, seconds: one.seconds, depth: depth(one, byPid) }));
}

/**
 * @param {Snapshot} snapshot
 * @param {string} wanted
 * @returns {{ goals: GraphNode[], chosen: GraphNode | null }}
 */
export function aims(snapshot, wanted) {
  const closed = (/** @type {GraphNode} */ goal) => Number(CLOSED.includes(goal.status));
  const goals = snapshot.nodes
    .filter((node) => node.kind === 'goal')
    .sort((one, other) => closed(one) - closed(other) || one.createdSeq - other.createdSeq);
  return { goals, chosen: goals.find((goal) => goal.id === wanted) ?? goals[0] ?? null };
}

/**
 * @param {number[]} used
 * @returns {number}
 */
function leastUsed(used) {
  const counts = Array.from({ length: HUES }, (_, hue) => used.filter((each) => each === hue).length);
  return counts.indexOf(Math.min(...counts));
}

/**
 * @param {Snapshot} snapshot
 * @param {Record<string, number>} kept
 * @returns {Record<string, number>}
 */
export function hued(snapshot, kept) {
  const live = new Set(snapshot.runs.map((run) => run.name));
  const starts = new Map(snapshot.jobs.map((job) => [job.name, job.startedAt]));
  for (const run of snapshot.runs) {
    starts.set(run.name, run.startedAt);
  }
  const order = [...starts]
    .sort(([one, early], [other, late]) => early - late || one.localeCompare(other))
    .map(([name]) => name);
  const known = new Map(order.filter((name) => Object.hasOwn(kept, name)).map((name) => [name, Number(kept[name])]));
  for (const name of order.filter((each) => !known.has(each))) {
    known.set(name, leastUsed([...known].filter(([other]) => live.has(other)).map(([, hue]) => hue)));
  }
  return Object.fromEntries(order.map((name) => [name, Number(known.get(name))]));
}

/**
 * @param {Snapshot} snapshot
 * @param {string} task
 */
function obstructed(snapshot, task) {
  const unsettled = new Set(snapshot.nodes.filter((node) => !CLOSED.includes(node.status)).map((node) => node.id));
  return snapshot.blocked.some((one) => one.task === task && one.blockers.some((id) => unsettled.has(id)));
}

/**
 * @param {Snapshot} snapshot
 * @param {Record<string, number>} hues
 * @param {Run} run
 * @param {Opened[]} panes
 * @returns {Card}
 */
function going(snapshot, hues, run, panes) {
  const job = snapshot.jobs.find((one) => one.name === run.name && one.endedAt === 0);
  const waiting = job === undefined || run.stop;
  const [role, node, n] = job === undefined ? ['', '', 0] : [job.role, job.node, job.n];
  const said = (/** @type {{ kind: string }} */ mark) => mark.kind === 'thinking' || mark.kind === 'said';
  const last = panes.find((pane) => pane.run === n)?.marks?.findLast((mark) => !said(mark))?.what ?? '';
  const stuck = obstructed(snapshot, node) || last.startsWith(BLOCKED_BY);
  const state = waiting ? 'waiting' : stuck ? 'blocked' : 'working';
  const title = snapshot.nodes.find((one) => one.id === node)?.title ?? '';
  const hue = hues[run.name] ?? 0;
  return { n, name: run.name, role, node, title, hue, state, live: true, stopping: run.stop, started: run.startedAt };
}

/**
 * @param {Snapshot} snapshot
 * @param {Record<string, number>} hues
 * @param {Job} job
 * @returns {Card}
 */
function gone(snapshot, hues, job) {
  const title = snapshot.nodes.find((one) => one.id === job.node)?.title ?? '';
  const state = FRUITLESS.includes(job.result) ? 'failed' : 'done';
  const { n, name, role, node } = job;
  return {
    n,
    name,
    role,
    node,
    title,
    hue: hues[name] ?? 0,
    state,
    live: false,
    stopping: false,
    started: job.startedAt,
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {Record<string, number>} hues
 * @param {Opened[]} panes
 * @param {boolean} following
 * @returns {Card[]}
 */
export function cards(snapshot, hues, panes, following) {
  const live = new Set(snapshot.runs.map((run) => run.name));
  const shown = (/** @type {Job} */ job) =>
    job.endedAt > 0 && !live.has(job.name) && panes.some((pane) => pane.run === job.n && !(following && pane.auto));
  return [
    ...snapshot.runs.map((run) => going(snapshot, hues, run, panes)),
    ...snapshot.jobs.filter(shown).map((job) => gone(snapshot, hues, job)),
  ].sort((one, other) => one.started - other.started || one.n - other.n);
}

/**
 * @param {Snapshot} snapshot
 * @param {Record<string, number>} hues
 * @param {Opened[]} panes
 * @returns {Map<string, Holder>}
 */
export function holders(snapshot, hues, panes) {
  const live = new Map(cards(snapshot, hues, panes, false).map((one) => [one.name, one]));
  const taken = Object.entries(snapshot.states).flatMap(([id, state]) => {
    const card = state.name === 'running' ? live.get(state.by) : undefined;
    return card === undefined
      ? []
      : [[id, { hue: card.hue, state: card.state === 'blocked' ? 'blocked' : 'working', by: card.name }]];
  });
  return new Map(/** @type {[string, Holder][]} */ (taken));
}
