import { aims, goalOf, stateOf } from './model.js';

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

/**
 * @param {Snapshot} snapshot
 * @returns {{ nodes: Map<string, GraphNode>, parents: Map<string, string> }}
 */
function tree(snapshot) {
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const parts = snapshot.links.filter((link) => link.relation === 'part_of');
  return { nodes, parents: new Map(parts.map((link) => [link.source, link.target])) };
}

/**
 * @param {Snapshot} snapshot
 * @returns {Map<string, string>}
 */
export function homes(snapshot) {
  const { nodes, parents } = tree(snapshot);
  const origins = snapshot.links.filter((link) => link.relation === 'derived_from');
  const home = new Map(
    snapshot.nodes.filter((node) => node.kind === 'task').map((task) => [task.id, goalOf(task.id, parents, nodes)]),
  );
  const reached = (/** @type {string} */ id) => {
    const seen = new Set();
    for (let at = id; at !== '' && !seen.has(at); at = origins.find((link) => link.source === at)?.target ?? '') {
      seen.add(at);
      if (nodes.get(at)?.kind === 'goal') {
        return at;
      }
      if (home.get(at)) {
        return String(home.get(at));
      }
    }
    return '';
  };
  let changed = true;
  while (changed) {
    changed = false;
    for (const task of [...home.keys()].filter((id) => home.get(id) === '')) {
      const found = origins.filter((link) => link.source === task).map((link) => reached(link.target));
      const goal = found.find((id) => id !== '');
      if (goal !== undefined) {
        home.set(task, goal);
        changed = true;
      }
    }
  }
  return new Map([...home].map(([task, goal]) => [task, goal === '' ? NOGOAL : goal]));
}

/**
 * @param {ReturnType<typeof tree>} held
 * @param {string} id
 * @returns {string[]}
 */
function above({ nodes, parents }, id) {
  const chain = /** @type {string[]} */ ([]);
  for (let at = id; at !== '' && !chain.includes(at); at = goalOf(at, parents, nodes)) {
    chain.push(at);
  }
  return chain;
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @returns {GraphNode[]}
 */
export function subgoals(snapshot, goal) {
  const { nodes, parents } = tree(snapshot);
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
  const held = tree(snapshot);
  return [...homes(snapshot)]
    .filter(([, home]) => above(held, home).includes(goal.id))
    .map(([task]) => /** @type {GraphNode} */ (held.nodes.get(task)));
}

/**
 * @param {Snapshot} snapshot
 * @returns {Map<string, number>}
 */
export function running(snapshot) {
  const held = tree(snapshot);
  const counts = new Map();
  for (const [task, home] of homes(snapshot)) {
    if (stateOf(snapshot, /** @type {GraphNode} */ (held.nodes.get(task))).name === 'running') {
      for (const goal of above(held, home)) {
        counts.set(goal, (counts.get(goal) ?? 0) + 1);
      }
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
