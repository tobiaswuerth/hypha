/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Claim} Claim */
/** @typedef {import('./types.js').Checkpoint} Checkpoint */
/** @typedef {import('./types.js').Change} Change */
/** @typedef {GraphNode & { claim: Claim }} Held */
/** @typedef {string | { id: string }} Piece */
/** @typedef {{ label: string, subject: Piece[], command: string }} Need */
/** @typedef {{ task: Held, lease: string, lapsed: boolean, note: string }} Work */
/** @typedef {{ command: string, since: string, stopping: boolean }} Running */
/** @typedef {{ name: string, seen: string, quiet: boolean, work: Work[], run: Running | null }} Worker */
/** @typedef {{ name: string, label: string, tasks: GraphNode[] }} Lane */
/** @typedef {{ goal: GraphNode | null, settled: number, total: number, lanes: Lane[] }} Board */
/** @typedef {{ kind: string, label: string, on: boolean }} Tab */
/** @typedef {{ node: GraphNode, flags: string[] }} Row */
/** @typedef {{ change: Change, title: string }} Event */

export const HUMAN = 'human';
export const MINUTE = 60;
export const HOUR = 3600;
export const DAY = 86_400;
export const MILLISECONDS = 1000;
export const USUAL_PRIORITY = 2;
export const KINDS = ['finding', 'hypothesis', 'decision', 'question', 'summary', 'hint'];
export const LANES = [
  { name: 'ready', label: 'Ready' },
  { name: 'working', label: 'Working' },
  { name: 'blocked', label: 'Blocked' },
  { name: 'settled', label: 'Done' },
];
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
export const HELD = ['verified', 'supported', 'current', 'active'];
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
export function clock(seconds) {
  return new Date(seconds * MILLISECONDS).toLocaleTimeString([], { hour12: false });
}

/** @param {number} left */
export function lease(left) {
  return left > 0 ? `${ago(left)} left` : `lease ran out ${ago(-left)} ago`;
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
  if (CLOSED.includes(status)) {
    return 'settled';
  }
  return HELD.includes(status) ? 'ready' : 'working';
}

/** @param {string} path */
export function basename(path) {
  return path.split(SEPARATOR).filter(Boolean).pop() ?? path;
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
  const asked = snapshot.nodes
    .filter((node) => node.kind === 'question' && node.status === 'open' && node.recipient === HUMAN)
    .map((node) => ({
      label: 'QUESTION',
      subject: pieces(`${node.id} "${node.title}" asked by ${node.author}`),
      command: `hypha add decision "<answer>" --link answers:${node.id}`,
    }));
  const concerns = snapshot.concerns.map((concern) => ({
    label: concern.trouble,
    subject: pieces(concern.subject),
    command: concern.command,
  }));
  return [...asked, ...concerns];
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
  const runs = new Map(snapshot.runs.map((run) => [run.name, run]));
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
      const run = runs.get(name);
      const running =
        run === undefined
          ? null
          : { command: run.command, since: `started ${ago(now - run.startedAt)} ago`, stopping: run.stop };
      const quiet = now - when > DAY && work.length === 0 && running === null;
      return { name, seen: `last call ${ago(now - when)} ago`, quiet, work, run: running };
    })
    .filter((worker) => worker.name !== HUMAN || worker.work.length > 0);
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
 * @param {GraphNode} task
 * @param {Set<string>} blocked
 */
export function lane(task, blocked) {
  if (CLOSED.includes(task.status)) {
    return 'settled';
  }
  if (task.status === 'claimed') {
    return 'working';
  }
  return blocked.has(task.id) ? 'blocked' : 'ready';
}

/**
 * @param {Snapshot} snapshot
 * @returns {GraphNode[]}
 */
export function ranked(snapshot) {
  const rank = (/** @type {GraphNode} */ task) => {
    const place = snapshot.ready.indexOf(task.id);
    return place < 0 ? snapshot.ready.length : place;
  };
  return snapshot.nodes
    .filter((node) => node.kind === 'task')
    .sort(
      (one, other) => rank(one) - rank(other) || one.priority - other.priority || one.createdSeq - other.createdSeq,
    );
}

/**
 * @param {Snapshot} snapshot
 * @returns {Board[]}
 */
export function boards(snapshot) {
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const parts = snapshot.links.filter((link) => link.relation === 'part_of');
  const parents = new Map(parts.map((link) => [link.source, link.target]));
  const blocked = new Set(snapshot.blocked.map((one) => one.task));
  /** @type {Map<string, GraphNode[]>} */
  const groups = new Map();
  for (const task of ranked(snapshot)) {
    const goal = goalOf(task.id, parents, nodes);
    groups.set(goal, [...(groups.get(goal) ?? []), task]);
  }
  /**
   * @param {GraphNode | null} goal
   * @param {GraphNode[]} members
   * @returns {Board}
   */
  const board = (goal, members) => ({
    goal,
    settled: members.filter((task) => CLOSED.includes(task.status)).length,
    total: members.length,
    lanes: LANES.map(({ name, label }) => ({
      name,
      label,
      tasks: members.filter((task) => lane(task, blocked) === name),
    })),
  });
  const closed = (/** @type {GraphNode} */ goal) => Number(CLOSED.includes(goal.status));
  const goals = snapshot.nodes
    .filter((node) => node.kind === 'goal')
    .sort((one, other) => closed(one) - closed(other) || one.createdSeq - other.createdSeq);
  const made = goals.map((goal) => board(goal, groups.get(goal.id) ?? []));
  const loose = groups.get('');
  return loose === undefined ? made : [...made, board(null, loose)];
}

/**
 * @param {GraphNode} task
 * @param {Snapshot} snapshot
 */
export function facts(task, snapshot) {
  const said = [];
  if (held(task)) {
    said.push(`${task.claim.owner}, ${lease(task.claim.leaseUntil - snapshot.now)}`);
  }
  const blockers = snapshot.blocked.find((one) => one.task === task.id)?.blockers ?? [];
  if (blockers.length > 0) {
    said.push(`after ${blockers.join(', ')}`);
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
  return JSON.stringify({ ...snapshot, now: Math.floor(snapshot.now / MINUTE) });
}
