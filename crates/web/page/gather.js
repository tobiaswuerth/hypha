import { cell } from './cells.js';
import { foldsOf } from './folds.js';
import { nesting, under } from './homes.js';
import { CLOSED } from './model.js';
import { ancestry, ROOT } from './nest.js';
import { hung } from './notes.js';
import { DERIVED, emptyDrawn, foldDrawn, NOTE, noteDrawn, taskDrawn } from './shapes.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Link} Link */
/** @typedef {import('./types.js').Shown} Shown */
/** @typedef {import('./shapes.js').Drawn} Drawn */
/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {import('./nest.js').Nest} Nest */
/** @typedef {import('./notes.js').Item} Item */
/** @typedef {{ from: number, to: number, tone: string }} Tie */
/** @typedef {{ goals: GraphNode[], items: Item[], group: Map<string, number>, index: Map<string, number>, drawn: Drawn[], nest: Nest }} Held */

export const SOLID = 4;
export const WEAK = 1;

/** @param {number} group */
export function groupEnd(group) {
  return -2 - group;
}

/**
 * @param {Link} link
 * @param {Map<string, GraphNode>} nodes
 */
function holding(link, nodes) {
  return link.relation === 'blocks' || (link.relation === 'part_of' && nodes.get(link.target)?.kind === 'task');
}

/**
 * @param {Item[]} items
 * @param {(owner: string) => number | undefined} at
 * @returns {[string, number][]}
 */
function merged(items, at) {
  return items.flatMap((item) => {
    const into = at(item.owner);
    return into === undefined ? [] : item.nodes.map((note) => /** @type {[string, number]} */ ([note.id, into]));
  });
}

/**
 * @param {Snapshot} snapshot
 * @param {Shown} shown
 * @returns {Held}
 */
export function gathered(snapshot, shown) {
  const { goals: every, parent, home } = nesting(snapshot);
  const folds = foldsOf(every, parent, shown.folded);
  const goals = every.filter((goal) => !folds.has(goal.id));
  const shut = every.filter((goal) => folds.get(goal.id) === goal.id);
  const all = snapshot.nodes
    .filter((node) => node.kind === 'task' && home.has(node.id))
    .sort((one, other) => one.createdSeq - other.createdSeq);
  const tasks = all.filter((task) => !folds.has(String(home.get(task.id))));
  const kept = new Set([...tasks, ...goals].map((node) => node.id));
  const hanging = hung(snapshot, all, every);
  const items = shown.notes ? hanging.filter((item) => kept.has(item.owner)) : [];
  const group = new Map(goals.map((goal, at) => [goal.id, at]));
  const taskOf = new Map(tasks.map((task) => [task.id, group.get(String(home.get(task.id))) ?? ROOT]));
  const above = goals.map((goal) => group.get(String(parent.get(goal.id))) ?? ROOT);
  const of = [
    ...tasks.map((task) => Number(taskOf.get(task.id))),
    ...items.map((item) => (group.has(item.owner) ? Number(group.get(item.owner)) : Number(taskOf.get(item.owner)))),
  ];
  const filled = new Set(
    [...of, ...shut.map((goal) => group.get(String(parent.get(goal.id))) ?? ROOT)].flatMap((each) =>
      ancestry(above, each),
    ),
  );
  const empty = goals.filter((_, at) => !filled.has(at) && !above.includes(at));
  const first = tasks.length + items.length + empty.length;
  const index = new Map(tasks.map((task, at) => [task.id, at]));
  for (const [at, item] of items.entries()) {
    for (const note of item.nodes) {
      index.set(note.id, tasks.length + at);
    }
  }
  const foldAt = new Map(shut.map((goal, at) => [goal.id, first + at]));
  for (const [id, outer] of folds) {
    index.set(id, Number(foldAt.get(outer)));
  }
  for (const task of all.filter((one) => !index.has(one.id))) {
    index.set(task.id, Number(foldAt.get(String(folds.get(String(home.get(task.id)))))));
  }
  const drawnItems = new Set(items);
  for (const [id, into] of merged(
    hanging.filter((item) => !drawnItems.has(item)),
    (owner) => index.get(owner),
  )) {
    index.set(id, into);
  }
  return {
    goals,
    items,
    group,
    index,
    drawn: [
      ...tasks.map((task) => taskDrawn(snapshot, task)),
      ...items.map(noteDrawn),
      ...empty.map(emptyDrawn),
      ...shut.map((goal) => foldDrawn(snapshot, goal, under(snapshot, goal))),
    ],
    nest: {
      parent: above,
      of: [
        ...of,
        ...empty.map((goal) => Number(group.get(goal.id))),
        ...shut.map((goal) => group.get(String(parent.get(goal.id))) ?? ROOT),
      ],
    },
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {Held} held
 */
export function linked(snapshot, { items, group, index, nest }) {
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const inside = nest.parent.map(() => /** @type {number[]} */ ([]));
  for (const [node, home] of nest.of.entries()) {
    for (const each of ancestry(nest.parent, home)) {
      cell(inside, each).push(node);
    }
  }
  const endOf = (/** @type {string} */ id) => {
    const goal = group.get(id);
    return index.get(id) ?? (goal === undefined ? null : groupEnd(goal));
  };
  const spread = (/** @type {number} */ end) => (end >= 0 ? [end] : cell(inside, groupEnd(end)));
  /** @type {Arc[]} */
  const arcs = [];
  /** @type {Map<Arc, string>} */
  const tones = new Map();
  /** @type {Tie[]} */
  const ties = [];
  const seen = new Set();
  const connect = (/** @type {Arc} */ arc, /** @type {string} */ tone) => {
    if (arc.from !== arc.to && !seen.has(`${arc.from} ${arc.to}`)) {
      seen.add(`${arc.from} ${arc.to}`);
      arcs.push(arc);
      tones.set(arc, tone);
    }
  };
  const add = (/** @type {string} */ from, /** @type {string} */ to, /** @type {string} */ tone, weight = SOLID) => {
    const [tail, head] = [index.get(from), index.get(to)];
    if (tail !== undefined && head !== undefined) {
      connect({ from: tail, to: head, weight }, tone);
    }
  };
  const tie = (/** @type {Tie} */ wait, /** @type {number[]} */ tails, /** @type {number[]} */ heads) => {
    if (wait.from >= 0 && wait.to >= 0) {
      connect({ from: wait.from, to: wait.to, weight: SOLID }, wait.tone);
    } else if (!tails.some((tail) => heads.includes(tail))) {
      ties.push(wait);
      for (const tail of tails) {
        for (const head of heads) {
          connect({ from: tail, to: head, weight: WEAK, short: true, quiet: true }, wait.tone);
        }
      }
    }
  };
  for (const link of snapshot.links) {
    if (holding(link, nodes)) {
      const tone = CLOSED.includes(String(nodes.get(link.source)?.status)) ? 'settled' : 'waiting';
      const [from, to] = [endOf(link.source), endOf(link.target)];
      if (from !== null && to !== null) {
        tie({ from, to, tone }, spread(from), spread(to));
      }
    } else if (link.relation === 'derived_from' && nodes.get(link.source)?.kind === 'task') {
      add(link.target, link.source, DERIVED);
    }
  }
  for (const item of items) {
    add(item.parent, item.key, item.chain ? DERIVED : NOTE, item.chain ? SOLID : WEAK);
  }
  return { arcs, tones, ties };
}
