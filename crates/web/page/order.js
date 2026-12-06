import { cell, meter } from './cells.js';
import { ancestry, ROOT } from './nest.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {import('./nest.js').Tree} Tree */
/** @typedef {{ rows: number[][], crossings: number, sweeps: number }} Ordered */

export const MOST_SWEEPS = 12;
export const PATIENCE = 3;
export const MOST_SWAPS = 4;
export const SWEEP_WORK = 200_000;
const NONE = -1;
const PAIR = 2;

/**
 * @param {number[]} values
 * @returns {number}
 */
export function median(values) {
  const size = values.length;
  const middle = Math.floor(size / PAIR);
  if (size === 0) {
    return NONE;
  }
  if (size === PAIR) {
    return (cell(values, 0) + cell(values, 1)) / PAIR;
  }
  if (size % PAIR === 1) {
    return cell(values, middle);
  }
  const left = cell(values, middle - 1) - cell(values, 0);
  const right = cell(values, size - 1) - cell(values, middle);
  const both = left + right;
  return both === 0
    ? cell(values, middle - 1)
    : (cell(values, middle - 1) * right + cell(values, middle) * left) / both;
}

/**
 * @param {number[][]} rows
 * @returns {number[]}
 */
function slots(rows) {
  const at = /** @type {number[]} */ ([]);
  for (const row of rows) {
    for (const [index, node] of row.entries()) {
      at[node] = index;
    }
  }
  return at;
}

/**
 * @param {number[]} values
 * @returns {number}
 */
function inversions(values) {
  let total = 0;
  let steps = values.length;
  /** @type {(list: number[]) => number[]} */
  const merge = (list) => {
    if (list.length < PAIR) {
      return list;
    }
    const middle = Math.floor(list.length / PAIR);
    const [left, right] = [merge(list.slice(0, middle)), merge(list.slice(middle))];
    const sorted = [];
    let [low, high] = [0, 0];
    while (low < left.length && high < right.length) {
      steps += 1;
      if (cell(left, low) <= cell(right, high)) {
        sorted.push(cell(left, low));
        low += 1;
      } else {
        total += left.length - low;
        sorted.push(cell(right, high));
        high += 1;
      }
    }
    return [...sorted, ...left.slice(low), ...right.slice(high)];
  };
  merge(values);
  meter.units += steps;
  return total;
}

/**
 * @param {number[][]} rows
 * @param {number[][]} below
 */
export function crossings(rows, below) {
  const at = slots(rows);
  let total = 0;
  for (const row of rows) {
    const targets = row.flatMap((node) =>
      cell(below, node)
        .map((other) => cell(at, other))
        .sort((one, two) => one - two),
    );
    total += inversions(targets);
  }
  return total;
}
/**
 * @param {number} group
 */
function itemOf(group) {
  return -2 - group;
}

/**
 * @param {number[]} items
 * @param {(item: number) => number} key
 * @param {Map<number, number>} first
 * @param {Map<number, number>} before
 * @returns {number[]}
 */
function arranged(items, key, first, before) {
  const keys = new Map(items.map((item) => [item, key(item)]));
  const valued = (/** @type {number} */ item) => Number(keys.get(item));
  const free = items
    .filter((item) => valued(item) !== NONE)
    .sort((one, other) => valued(one) - valued(other) || Number(first.get(one)) - Number(first.get(other)));
  const next = free.values();
  const sorted = items.map((item) => (valued(item) === NONE ? item : Number(next.next().value)));
  const held = (/** @type {number} */ item) => item < ROOT && before.has(itemOf(item));
  const rank = (/** @type {number} */ item) => Number(before.get(itemOf(item)));
  const kept = sorted
    .filter(held)
    .sort((one, other) => rank(one) - rank(other))
    .values();
  return sorted.map((item) => (held(item) ? Number(kept.next().value) : item));
}

/**
 * @param {number[]} row
 * @param {Tree} tree
 * @returns {Map<number, number>}
 */
export function firsts(row, { of, parent }) {
  const found = new Map();
  for (const [slot, node] of row.entries()) {
    for (const group of ancestry(parent, cell(of, node)).filter((each) => !found.has(each))) {
      found.set(group, slot);
    }
  }
  return found;
}

/**
 * @param {number[]} row
 * @param {(node: number) => number} value
 * @param {Tree} tree
 * @param {Map<number, number>} before
 * @returns {number[]}
 */
export function grouped(row, value, tree, before) {
  const { of, parent, side } = tree;
  meter.units += row.length;
  if (row.every((node) => cell(of, node) === ROOT)) {
    return arranged(row, value, new Map(row.map((node, slot) => [node, slot])), before);
  }
  /** @type {Map<number, number[]>} */
  const members = new Map();
  /** @type {Map<number, number[]>} */
  const ends = new Map();
  /** @type {Map<number, [number, number]>} */
  const sums = new Map();
  const first = new Map();
  const keys = new Map();
  const join = (/** @type {number} */ group, /** @type {number} */ item, /** @type {number} */ slot) => {
    const list = members.get(group) ?? [];
    list.push(item);
    members.set(group, list);
    first.set(item, slot);
  };
  for (const [slot, node] of row.entries()) {
    const home = cell(of, node);
    const chain = ancestry(parent, home);
    for (const group of chain.filter((each) => !first.has(itemOf(each)))) {
      join(cell(parent, group), itemOf(group), slot);
    }
    if (cell(side, node) === 0) {
      join(home, node, slot);
      const key = value(node);
      keys.set(node, key);
      for (const group of key === NONE ? [] : chain) {
        const [sum, count] = sums.get(group) ?? [0, 0];
        sums.set(group, [sum + key, count + 1]);
      }
    } else {
      const pair = ends.get(home) ?? [];
      pair[cell(side, node) < 0 ? 0 : 1] = node;
      ends.set(home, pair);
    }
  }
  const key = (/** @type {number} */ item) => {
    if (item > ROOT) {
      return Number(keys.get(item));
    }
    const [sum, count] = sums.get(itemOf(item)) ?? [NONE, 1];
    return sum / count;
  };
  /** @type {(group: number) => number[]} */
  const expand = (group) => {
    const [left, right] = ends.get(group) ?? [];
    const inner = arranged(members.get(group) ?? [], key, first, before).flatMap((item) =>
      item < ROOT ? expand(itemOf(item)) : [item],
    );
    return [...(left === undefined ? [] : [left]), ...inner, ...(right === undefined ? [] : [right])];
  };
  return expand(ROOT);
}

/**
 * @param {number[][]} rows
 * @param {number[][]} near
 * @param {boolean} down
 * @param {Tree} tree
 * @returns {number[][]}
 */
function swept(rows, near, down, tree) {
  const at = slots(rows);
  const result = rows.map((row) => [...row]);
  const order = down ? [...rows.keys()] : [...rows.keys()].reverse();
  let before = new Map();
  for (const index of order) {
    const value = (/** @type {number} */ node) => {
      meter.units += cell(near, node).length;
      return median(
        cell(near, node)
          .map((other) => cell(at, other))
          .sort((one, other) => one - other),
      );
    };
    const row = grouped(cell(result, index), value, tree, before);
    before = firsts(row, tree);
    result[index] = row;
    for (const [place, node] of row.entries()) {
      at[node] = place;
    }
  }
  return result;
}

/**
 * @param {number[][]} near
 * @param {number[]} at
 * @param {number} left
 * @param {number} right
 */
function apart(near, at, left, right) {
  let total = 0;
  meter.units += cell(near, left).length * cell(near, right).length;
  for (const one of cell(near, left)) {
    for (const other of cell(near, right)) {
      total += Number(cell(at, one) > cell(at, other));
    }
  }
  return total;
}

/**
 * @param {number[][]} rows
 * @param {number[][]} above
 * @param {number[][]} below
 * @param {{ limit: number, free: (left: number, right: number) => boolean }} bounds
 * @returns {number[][]}
 */
export function transposed(rows, above, below, { limit, free }) {
  const result = rows.map((row) => [...row]);
  const at = slots(result);
  const cost = (/** @type {number} */ left, /** @type {number} */ right) =>
    apart(above, at, left, right) + apart(below, at, left, right);
  for (let pass = 0; pass < MOST_SWAPS && (pass === 0 || meter.units < limit); pass += 1) {
    let swapped = false;
    for (const row of result) {
      for (let place = 0; place + 1 < row.length; place += 1) {
        const [left, right] = [cell(row, place), cell(row, place + 1)];
        if (free(left, right) && cost(right, left) < cost(left, right)) {
          [row[place], row[place + 1]] = [right, left];
          [at[left], at[right]] = [place + 1, place];
          swapped = true;
        }
      }
    }
    if (!swapped) {
      break;
    }
  }
  return result;
}

/**
 * @param {number[][]} rows
 * @param {Arc[]} arcs
 * @param {number} count
 * @param {Tree} tree
 * @returns {Ordered}
 */
export function ordered(rows, arcs, count, tree) {
  const above = Array.from({ length: count }, () => /** @type {number[]} */ ([]));
  const below = Array.from({ length: count }, () => /** @type {number[]} */ ([]));
  for (const arc of arcs) {
    cell(above, arc.to).push(arc.from);
    cell(below, arc.from).push(arc.to);
  }
  const free = (/** @type {number} */ left, /** @type {number} */ right) =>
    cell(tree.side, left) === 0 && cell(tree.side, right) === 0 && cell(tree.of, left) === cell(tree.of, right);
  let best = { rows, crossings: crossings(rows, below) };
  let current = rows;
  let [stale, sweeps] = [0, 0];
  const limit = meter.units + SWEEP_WORK;
  while (sweeps < MOST_SWEEPS && best.crossings > 0 && stale < PATIENCE && (sweeps === 0 || meter.units < limit)) {
    sweeps += 1;
    const down = sweeps % PAIR === 1;
    current = transposed(swept(current, down ? above : below, down, tree), above, below, { limit, free });
    const found = crossings(current, below);
    stale = found < best.crossings ? 0 : stale + 1;
    best = found < best.crossings ? { rows: current, crossings: found } : best;
  }
  return { ...best, sweeps };
}
