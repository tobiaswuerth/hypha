/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Claim} Claim */
/** @typedef {import('./types.js').Checkpoint} Checkpoint */
/** @typedef {import('./types.js').Change} Change */
/** @typedef {import('./types.js').Job} Job */
/** @typedef {import('./types.js').Run} Run */
/** @typedef {import('./types.js').Spawned} Spawned */
/** @typedef {import('./types.js').TaskState} TaskState */
/** @typedef {GraphNode & { claim: Claim }} Held */
/** @typedef {string | { id: string }} Piece */
/** @typedef {import('./types.js').Deciding} Deciding */
/** @typedef {{ label: string, subject: Piece[], command: string, question: string, handover: string[] }} Need */
/** @typedef {{ task: Held, lease: string, lapsed: boolean, note: string }} Work */
/** @typedef {{ name: string, seen: string, quiet: boolean, work: Work[] }} Worker */
/** @typedef {{ n: number, label: string, node: string, state: string, hint: string, failed: boolean }} Shift */
/** @typedef {{ kind: string, label: string, on: boolean }} Tab */
/** @typedef {{ text: string, value: number, max: number, late: boolean, live: boolean }} Timing */
/** @typedef {{ pid: number, name: string, seconds: number, depth: number }} Branch */
/** @typedef {{ name: string, role: string, node: string }} Titled */
/** @typedef {{ node: GraphNode, flags: string[] }} Row */
/** @typedef {'working' | 'waiting' | 'blocked' | 'done' | 'failed'} CardState */
/** @typedef {{ n: number, name: string, role: string, node: string, title: string, hue: number, state: CardState, live: boolean, stopping: boolean, started: number }} Card */
/** @typedef {{ hue: number, state: 'working' | 'blocked', by: string }} Holder */
/** @typedef {{ run: number, auto: boolean, marks?: { kind: string, what: string }[] }} Opened */
/** @typedef {{ change: Change, title: string }} Event */

export const HUMAN = 'human';
export const EVERYONE = 'all';
export const YOURS = 'yours';
export const MINUTE = 60;
export const HOUR = 3600;
export const DAY = 86_400;
export const MILLISECONDS = 1000;
export const LAST_SHARE = 5;
export const CLOCK_DIGITS = 2;
export const USUAL_PRIORITY = 2;
export const HUES = 8;
export const BLOCKED_BY = 'blocked by';
export const FRUITLESS = ['returned', 'nothing', 'unplanned', 'unreviewed', 'untidied', 'silent', 'lost'];
export const KINDS = ['finding', 'hypothesis', 'decision', 'question', 'summary', 'hint'];
export const CLOSED = [
  'met',
  'dropped',
  'done',
  'superseded',
  'retracted',
  'refuted',
  'expired',
  'acknowledged',
  'answered',
];
/** @type {Record<string, string>} */
export const TONES = {
  verified: 'done',
  met: 'done',
  done: 'done',
  answered: 'done',
  acknowledged: 'done',
  retracted: 'retracted',
  refuted: 'retracted',
  superseded: 'dropped',
  expired: 'dropped',
  dropped: 'dropped',
  later: 'later',
};
/** @type {Record<string, string>} */
export const LANES = {
  ready: 'ready',
  running: 'working',
  waits: 'waiting',
  stuck: 'stuck',
  planning: 'ready',
  moot: 'dropped',
  later: 'later',
  review: 'review',
  done: 'done',
  dropped: 'dropped',
};
const TIMES = new Intl.DateTimeFormat([], { hour12: false, hour: 'numeric', minute: 'numeric', second: 'numeric' });
export const ID = /\b(?:hy|[gtqfdhs])-[0-9a-z]{4}\b/gu;
export const SEPARATOR = /[\\/]/u;

/** @param {number} seconds */
export function ago(seconds) {
  const whole = Math.max(0, Math.round(seconds));
  if (whole < MINUTE) {
    return 'under 1 min';
  }
  if (whole < HOUR) {
    return `${Math.floor(whole / MINUTE)} min`;
  }
  if (whole < DAY) {
    return `${Math.floor(whole / HOUR)} h`;
  }
  return `${Math.floor(whole / DAY)} d`;
}

/** @param {number} seconds */
export function timer(seconds) {
  const whole = Math.max(0, Math.floor(seconds));
  const rest = String(whole % MINUTE).padStart(CLOCK_DIGITS, '0');
  return `${Math.floor(whole / MINUTE)}:${rest}`;
}

/** @param {number} seconds */
export function span(seconds) {
  const whole = Math.max(0, Math.round(seconds));
  if (whole < MINUTE) {
    return `${whole} s`;
  }
  return whole < HOUR ? `${Math.floor(whole / MINUTE)} min` : `${Math.floor(whole / HOUR)} h`;
}

/** @param {number} seconds */
export function clock(seconds) {
  return TIMES.format(seconds * MILLISECONDS);
}

/** @param {number} left */
export function lease(left) {
  return left > 0 ? `reserved for ${ago(left)} more` : `reservation ran out ${ago(-left)} ago`;
}

/** @param {string} kind */
export function plural(kind) {
  if (kind.endsWith('is')) {
    return `${kind.slice(0, -2)}es`;
  }
  if (kind.endsWith('y')) {
    return `${kind.slice(0, -1)}ies`;
  }
  return `${kind}s`;
}

/** @param {string} status */
export function tone(status) {
  return TONES[status] ?? 'ready';
}

/** @param {string} path */
export function basename(path) {
  return path.split(SEPARATOR).filter(Boolean).pop() ?? path;
}

/**
 * @param {string} folder
 * @param {string} project
 */
export function within(folder, project) {
  const rest = folder.slice(project.length);
  const parted = rest === '' || SEPARATOR.test(rest.charAt(0)) || SEPARATOR.test(project.slice(-1));
  return folder.startsWith(project) && parted;
}

/**
 * @param {string} text
 * @returns {Piece[]}
 */
export function pieces(text) {
  /** @type {Piece[]} */
  const found = [];
  let last = 0;
  for (const match of text.matchAll(ID)) {
    found.push(text.slice(last, match.index), { id: match[0] });
    last = match.index + match[0].length;
  }
  found.push(text.slice(last));
  return found.filter((piece) => piece !== '');
}

/**
 * @param {Snapshot} snapshot
 * @returns {Need[]}
 */
export function needs(snapshot) {
  const driven = snapshot.drive.on;
  const counts = new Map(snapshot.deciding.map((count) => [count.question, count]));
  const asked = snapshot.nodes
    .filter((node) => node.kind === 'question' && node.status === 'open' && toHuman(node, driven))
    .flatMap((node) => {
      const count = driven ? counts.get(node.id) : undefined;
      if (count !== undefined && count.runs < count.most) {
        return [];
      }
      return [
        {
          label: 'QUESTION',
          subject: pieces(`${node.id} "${node.title}" asked by ${node.author}${reported(count)}`),
          command: `hypha add decision "<answer>" --link answers:${node.id}`,
          question: node.id,
          handover: count === undefined || count.yours ? [] : [...node.tags, YOURS],
        },
      ];
    });
  const concerns = snapshot.concerns.map((concern) => ({
    label: concern.trouble,
    subject: pieces(concern.subject),
    command: concern.command,
    question: '',
    handover: [],
  }));
  return [...asked, ...concerns];
}

/**
 * @param {GraphNode} node
 * @param {boolean} driven
 */
function toHuman(node, driven) {
  return node.recipient === HUMAN || (driven && node.recipient === EVERYONE);
}

/** @param {Deciding | undefined} count */
function reported(count) {
  if (count === undefined) {
    return '';
  }
  const handed = count.yours ? ' after you left it to them' : '';
  return `, left open by ${count.runs} decide runs${handed}`;
}

/**
 * @param {GraphNode} node
 * @returns {node is Held}
 */
export function held(node) {
  return node.status === 'claimed' && node.claim !== null;
}

/**
 * @param {Checkpoint | undefined} checkpoint
 * @param {number} at
 */
export function noted(checkpoint, at) {
  if (checkpoint === undefined) {
    return 'no checkpoint yet';
  }
  const said = [
    ['done', checkpoint.done],
    ['remaining', checkpoint.remaining],
    ['decided', checkpoint.decisions],
    ['unsure', checkpoint.uncertain],
  ]
    .filter(([, text]) => text !== '')
    .map(([label, text]) => `${label}: ${text}`);
  return [`checkpoint ${ago(at - checkpoint.at)} ago`, ...said].join('\n');
}

/**
 * @param {Snapshot} snapshot
 * @returns {Worker[]}
 */
export function workers(snapshot) {
  const { now } = snapshot;
  const claimed = snapshot.nodes.filter(held);
  const notes = new Map(snapshot.checkpoints.map((checkpoint) => [checkpoint.task, checkpoint]));
  const last = new Map(snapshot.agents.map((agent) => [agent.name, agent.lastAt]));
  for (const task of claimed) {
    if (!last.has(task.claim.owner)) {
      last.set(task.claim.owner, task.claim.takenAt);
    }
  }
  const running = new Set(snapshot.runs.map((run) => run.name));
  const past = new Set(snapshot.jobs.filter((job) => job.endedAt > 0).map((job) => job.name));
  for (const run of snapshot.runs) {
    if (!last.has(run.name)) {
      last.set(run.name, run.startedAt);
    }
  }
  return [...last]
    .sort(([, one], [, other]) => other - one)
    .map(([name, when]) => {
      const work = claimed
        .filter((task) => task.claim.owner === name)
        .map((task) => ({
          task,
          lease: lease(task.claim.leaseUntil - now),
          lapsed: task.claim.leaseUntil <= now,
          note: noted(notes.get(task.id), now),
        }));
      const quiet = now - when > DAY && work.length === 0 && !running.has(name);
      return { name, seen: `last call ${ago(now - when)} ago`, quiet, work };
    })
    .filter(
      (worker) =>
        worker.work.length > 0 || running.has(worker.name) || !(worker.name === HUMAN || past.has(worker.name)),
    );
}

/** @param {Snapshot} snapshot */
export function planning(snapshot) {
  const { planner, now } = snapshot;
  if (planner === null || planner.until <= now) {
    return '';
  }
  return `${planner.owner} plans what comes next, ${ago(planner.until - now)} left`;
}

/**
 * @param {string} id
 * @param {Map<string, string>} parents
 * @param {Map<string, GraphNode>} nodes
 */
export function goalOf(id, parents, nodes) {
  const visited = new Set();
  for (let at = parents.get(id); at !== undefined && !visited.has(at); at = parents.get(at)) {
    visited.add(at);
    if (nodes.get(at)?.kind === 'goal') {
      return at;
    }
  }
  return '';
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} task
 * @returns {TaskState}
 */
export function stateOf(snapshot, task) {
  return snapshot.states[task.id] ?? { name: task.status, ids: [], by: '', count: 0 };
}

/** @param {TaskState} state */
export function lane(state) {
  return LANES[state.name] ?? 'working';
}

/**
 * @param {TaskState} state
 * @param {number} most
 */
export function stateLabel(state, most = state.ids.length) {
  const shown = state.ids.slice(0, most).join(', ');
  const hidden = state.ids.length - most;
  const ids = hidden > 0 ? `${shown} +${hidden}` : shown;
  switch (state.name) {
    case 'running':
      return `running: ${state.by}`;
    case 'waits':
      return `waits on ${ids}`;
    case 'planning':
      return 'waits for planning';
    case 'stuck':
      return `stuck: no result after ${state.count} runs`;
    case 'moot':
      return 'moot: its goals are over';
    case 'review':
      return `in review: ${state.count} ${state.count === 1 ? 'finding' : 'findings'}`;
    default:
      return state.name;
  }
}

/**
 * @param {GraphNode} task
 * @param {Snapshot} snapshot
 */
export function facts(task, snapshot) {
  const said = [];
  if (held(task)) {
    const { owner, leaseUntil } = task.claim;
    const driven = snapshot.runs.some((run) => run.name === owner);
    said.push(driven ? owner : `${owner}, ${lease(leaseUntil - snapshot.now)}`);
  }
  if (task.priority !== USUAL_PRIORITY) {
    said.push(`p${task.priority}`);
  }
  if (task.area !== '') {
    said.push(task.area);
  }
  return said.join(' · ');
}

/**
 * @param {Snapshot} snapshot
 * @param {string} kind
 * @returns {{ tabs: Tab[], rows: Row[], noun: string }}
 */
export function shelf(snapshot, kind) {
  /** @type {Map<string, string[]>} */
  const flags = new Map();
  for (const concern of snapshot.concerns) {
    const [id = ''] = concern.subject.match(ID) ?? [];
    flags.set(id, [...(flags.get(id) ?? []), concern.trouble.toLowerCase()]);
  }
  const tabs = KINDS.map((each) => {
    const count = snapshot.nodes.filter((node) => node.kind === each).length;
    return { kind: each, label: `${plural(each)} ${count}`, on: each === kind };
  });
  const rows = snapshot.nodes
    .filter((node) => node.kind === kind)
    .sort((one, other) => other.createdSeq - one.createdSeq)
    .map((node) => ({ node, flags: [...(node.review ? ['review'] : []), ...(flags.get(node.id) ?? [])] }));
  return { tabs, rows, noun: plural(kind) };
}

/**
 * @param {Snapshot} snapshot
 * @param {string | null} actor
 * @returns {Event[]}
 */
export function activity(snapshot, actor) {
  const titles = new Map(snapshot.nodes.map((node) => [node.id, node.title]));
  return snapshot.changes
    .filter((change) => actor === null || change.actor === actor)
    .map((change) => ({ change, title: titles.get(change.entity) ?? '' }));
}

/** @param {Snapshot} snapshot */
export function signature(snapshot) {
  const steady = (/** @type {string} */ key, /** @type {unknown} */ value) =>
    key === 'leaseUntil' ? undefined : value;
  return JSON.stringify({ ...snapshot, seq: 0, now: Math.floor(snapshot.now / MINUTE) }, steady);
}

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
