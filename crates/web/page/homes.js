import { meter } from './cells.js';
import { CLOSED, goalOf, stateOf } from './model.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {{ goals: GraphNode[], parent: Map<string, string>, home: Map<string, string>, members: Map<string, GraphNode[]> }} Nesting */

/** @type {WeakMap<Snapshot, Nesting>} */
const held = new WeakMap();

/**
 * @param {Map<string, string>} wholes
 * @param {string} id
 * @returns {string[]}
 */
function above(wholes, id) {
  const chain = /** @type {string[]} */ ([]);
  for (let at = wholes.get(id) ?? ''; at !== '' && !chain.includes(at); at = String(wholes.get(at))) {
    chain.push(at);
  }
  return chain;
}

/**
 * @param {GraphNode[]} goals
 * @param {(id: string) => string} goalAbove
 * @returns {Map<string, string>}
 */
function treeOf(goals, goalAbove) {
  const wholes = new Map(goals.map((goal) => [goal.id, goalAbove(goal.id)]));
  return new Map(
    goals.map((goal) => {
      const whole = String(wholes.get(goal.id));
      return [goal.id, above(wholes, whole).includes(goal.id) || whole === goal.id ? '' : whole];
    }),
  );
}

/**
 * @param {Snapshot} snapshot
 * @returns {Nesting}
 */
export function nesting(snapshot) {
  const kept = held.get(snapshot);
  if (kept !== undefined) {
    return kept;
  }
  meter.homes += 1;
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const parts = snapshot.links.filter((link) => link.relation === 'part_of');
  const parents = new Map(parts.map((link) => [link.source, link.target]));
  const all = snapshot.nodes
    .filter((node) => node.kind === 'goal')
    .sort((one, other) => one.createdSeq - other.createdSeq);
  const tree = treeOf(all, (id) => goalOf(id, parents, nodes));
  const status = new Map(all.map((goal) => [goal.id, goal.status]));
  const open = (/** @type {string} */ id) => !CLOSED.includes(String(status.get(id)));
  const lit = all.filter((goal) => [goal.id, ...above(tree, goal.id)].some(open));
  const drawn = new Set(lit.flatMap((goal) => [goal.id, ...above(tree, goal.id)]));
  const parent = new Map([...drawn].map((id) => [id, String(tree.get(id))]));
  for (const [id, whole] of parent) {
    parent.set(id, drawn.has(whole) ? whole : '');
  }
  const home = new Map();
  /** @type {Map<string, GraphNode[]>} */
  const members = new Map();
  for (const task of snapshot.nodes.filter((node) => node.kind === 'task')) {
    const goal = goalOf(task.id, parents, nodes);
    if (goal === '' || drawn.has(goal)) {
      home.set(task.id, goal);
    }
    for (const id of goal === '' ? [] : [goal, ...above(tree, goal)]) {
      const list = members.get(id) ?? [];
      list.push(task);
      members.set(id, list);
    }
  }
  const made = { goals: all.filter((goal) => drawn.has(goal.id)), parent, home, members };
  held.set(snapshot, made);
  return made;
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @returns {GraphNode[]}
 */
export function under(snapshot, goal) {
  return nesting(snapshot).members.get(goal.id) ?? [];
}

/**
 * @param {Snapshot} snapshot
 * @returns {Map<string, number>}
 */
export function running(snapshot) {
  const counts = new Map();
  for (const [goal, tasks] of nesting(snapshot).members) {
    const live = tasks.filter((task) => stateOf(snapshot, task).name === 'running').length;
    if (live > 0) {
      counts.set(goal, live);
    }
  }
  return counts;
}
