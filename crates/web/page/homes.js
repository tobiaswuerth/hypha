import { meter } from './cells.js';
import { goalOf, stateOf } from './model.js';
import { aims } from './runs.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */

export const NOGOAL = 'no-goal';

/** @type {GraphNode} */
export const LOOSE = {
  id: NOGOAL,
  kind: 'goal',
  status: 'open',
  title: 'Tasks that belong to no goal',
  body: '',
  criterion: 'every task stands under a goal: give it one with --parent',
  refs: [],
  area: '',
  tags: [],
  priority: 0,
  author: '',
  recipient: '',
  createdAt: 0,
  createdSeq: Number.MAX_SAFE_INTEGER,
  updatedAt: 0,
  review: false,
  claim: null,
};

/** @typedef {{ nodes: Map<string, GraphNode>, parents: Map<string, string>, homes: Map<string, string>, members: Map<string, GraphNode[]> }} Held */

/** @type {WeakMap<Snapshot, Held>} */
const held = new WeakMap();

/**
 * @param {Map<string, GraphNode>} nodes
 * @param {Map<string, string>} parents
 * @param {string} id
 * @returns {string[]}
 */
function above(nodes, parents, id) {
  const chain = /** @type {string[]} */ ([]);
  for (let at = id; at !== '' && !chain.includes(at); at = goalOf(at, parents, nodes)) {
    chain.push(at);
  }
  return chain;
}

/**
 * @param {Snapshot} snapshot
 * @param {Map<string, GraphNode>} nodes
 * @param {Map<string, string>} parents
 * @returns {Map<string, string>}
 */
function settled(snapshot, nodes, parents) {
  const value = new Map(
    snapshot.nodes
      .filter((node) => node.kind === 'goal')
      .map((goal) => /** @type {[string, string]} */ ([goal.id, goal.id])),
  );
  const tasks = snapshot.nodes.filter((node) => node.kind === 'task');
  for (const task of tasks) {
    const goal = goalOf(task.id, parents, nodes);
    if (goal !== '') {
      value.set(task.id, goal);
    }
  }
  const sources = Map.groupBy(
    snapshot.links.filter((link) => link.relation === 'derived_from'),
    (link) => link.target,
  );
  const queue = [...value.keys()];
  for (const at of queue) {
    meter.homes += 1;
    for (const link of sources.get(at) ?? []) {
      if (!value.has(link.source) && nodes.get(link.source)?.kind !== 'goal') {
        value.set(link.source, String(value.get(at)));
        queue.push(link.source);
      }
    }
  }
  return new Map(tasks.map((task) => [task.id, value.get(task.id) ?? NOGOAL]));
}

/**
 * @param {Snapshot} snapshot
 * @returns {Held}
 */
function holding(snapshot) {
  const kept = held.get(snapshot);
  if (kept !== undefined) {
    return kept;
  }
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const parts = snapshot.links.filter((link) => link.relation === 'part_of');
  const parents = new Map(parts.map((link) => [link.source, link.target]));
  const where = settled(snapshot, nodes, parents);
  /** @type {Map<string, GraphNode[]>} */
  const members = new Map();
  for (const [task, home] of where) {
    for (const goal of above(nodes, parents, home)) {
      const list = members.get(goal) ?? [];
      list.push(/** @type {GraphNode} */ (nodes.get(task)));
      members.set(goal, list);
    }
  }
  const made = { nodes, parents, homes: where, members };
  held.set(snapshot, made);
  return made;
}

/**
 * @param {Snapshot} snapshot
 * @returns {Map<string, string>}
 */
export function homes(snapshot) {
  return holding(snapshot).homes;
}
/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @returns {GraphNode[]}
 */
export function subgoals(snapshot, goal) {
  const { nodes, parents } = holding(snapshot);
  return snapshot.nodes
    .filter((node) => node.kind === 'goal' && goalOf(node.id, parents, nodes) === goal.id)
    .sort((one, other) => one.createdSeq - other.createdSeq);
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @returns {GraphNode[]}
 */
export function under(snapshot, goal) {
  return holding(snapshot).members.get(goal.id) ?? [];
}

/**
 * @param {Snapshot} snapshot
 * @returns {Map<string, number>}
 */
export function running(snapshot) {
  const counts = new Map();
  for (const [goal, tasks] of holding(snapshot).members) {
    const live = tasks.filter((task) => stateOf(snapshot, task).name === 'running').length;
    if (live > 0) {
      counts.set(goal, live);
    }
  }
  return counts;
}
/**
 * @param {Snapshot} snapshot
 * @param {string} wanted
 * @returns {{ goals: GraphNode[], chosen: GraphNode | null }}
 */
export function aimsOf(snapshot, wanted) {
  const { goals } = aims(snapshot, '');
  const loose = [...homes(snapshot).values()].includes(NOGOAL);
  const all = loose ? [...goals, LOOSE] : goals;
  return { goals: all, chosen: all.find((goal) => goal.id === wanted) ?? goals[0] ?? all[0] ?? null };
}
