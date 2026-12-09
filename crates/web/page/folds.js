import { nesting } from './homes.js';
import { aims } from './runs.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Shown} Shown */

/** @type {Shown} */
export const SHOWN = { folded: [], notes: true, packed: false };

/**
 * @param {string | null} text
 * @returns {Shown}
 */
export function shownOf(text) {
  try {
    const kept = JSON.parse(text ?? '{}');
    const folded = Array.isArray(kept.folded)
      ? kept.folded.filter((/** @type {unknown} */ id) => typeof id === 'string')
      : [];
    return {
      folded: [...new Set(/** @type {string[]} */ (folded))],
      notes: typeof kept.notes === 'boolean' ? kept.notes : SHOWN.notes,
      packed: typeof kept.packed === 'boolean' ? kept.packed : SHOWN.packed,
    };
  } catch {
    return { ...SHOWN };
  }
}

/**
 * @param {Map<string, string>} parent
 * @param {string} id
 * @returns {string[]}
 */
export function chainOf(parent, id) {
  const chain = /** @type {string[]} */ ([]);
  for (let at = id; at !== '' && !chain.includes(at); at = parent.get(at) ?? '') {
    chain.push(at);
  }
  return chain;
}

/**
 * @param {GraphNode[]} goals
 * @param {Map<string, string>} parent
 * @param {string[]} folded
 * @returns {Map<string, string>}
 */
export function foldsOf(goals, parent, folded) {
  const shut = new Set(folded);
  const folds = new Map();
  for (const goal of goals) {
    const outer = chainOf(parent, goal.id).findLast((id) => shut.has(id));
    if (outer !== undefined) {
      folds.set(goal.id, outer);
    }
  }
  return folds;
}

/**
 * @param {Snapshot} snapshot
 * @returns {string[]}
 */
export function subgoals(snapshot) {
  const { goals, parent } = nesting(snapshot);
  return goals.filter((goal) => parent.get(goal.id) !== '').map((goal) => goal.id);
}

/**
 * @param {Snapshot} snapshot
 * @param {string} wanted
 */
export function chosenGoal(snapshot, wanted) {
  return aims(snapshot, wanted).chosen?.id ?? '';
}

/**
 * @param {Snapshot} snapshot
 * @param {string} goal
 */
export function focusable(snapshot, goal) {
  return nesting(snapshot).parent.has(goal);
}

/**
 * @param {Snapshot} snapshot
 * @param {string} goal
 * @param {string[]} folded
 * @returns {string[]}
 */
export function focused(snapshot, goal, folded) {
  const { goals, parent } = nesting(snapshot);
  if (!focusable(snapshot, goal)) {
    return folded;
  }
  const chain = chainOf(parent, goal);
  const around = new Set(['', ...chain.slice(1)]);
  return goals.map((one) => one.id).filter((id) => !chain.includes(id) && around.has(String(parent.get(id))));
}

/**
 * @param {Snapshot} snapshot
 * @param {string[]} folded
 * @param {string} id
 * @returns {string[]}
 */
export function opened(snapshot, folded, id) {
  const { parent, home } = nesting(snapshot);
  const open = new Set(chainOf(parent, home.get(id) ?? id));
  return folded.filter((one) => !open.has(one));
}
