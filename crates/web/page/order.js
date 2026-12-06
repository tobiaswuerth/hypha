import { cell, meter } from './cells.js';

/** @typedef {import('./cells.js').Arc} Arc */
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
 * @param {number[]} row
 * @param {(node: number) => number} value
 * @param {number[]} at
 * @returns {number[]}
 */
function resorted(row, value, at) {
  const keys = new Map(row.map((node) => [node, value(node)]));
  const key = (/** @type {number} */ node) => Number(keys.get(node));
  const free = row
    .filter((node) => key(node) !== NONE)
    .sort((one, other) => key(one) - key(other) || cell(at, one) - cell(at, other));
  meter.units += row.length;
  const next = free.values();
  return row.map((node) => (key(node) === NONE ? node : Number(next.next().value)));
}

/**
 * @param {number[][]} rows
 * @param {number[][]} near
 * @param {boolean} down
 * @returns {number[][]}
 */
function swept(rows, near, down) {
  const at = slots(rows);
  const result = rows.map((row) => [...row]);
  const order = down ? [...rows.keys()] : [...rows.keys()].reverse();
  for (const index of order) {
    const value = (/** @type {number} */ node) => {
      meter.units += cell(near, node).length;
      return median(
        cell(near, node)
          .map((other) => cell(at, other))
          .sort((one, other) => one - other),
      );
    };
    const row = resorted(cell(result, index), value, at);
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
 * @param {number} limit
 * @returns {number[][]}
 */
export function transposed(rows, above, below, limit) {
  const result = rows.map((row) => [...row]);
  const at = slots(result);
  const cost = (/** @type {number} */ left, /** @type {number} */ right) =>
    apart(above, at, left, right) + apart(below, at, left, right);
  for (let pass = 0; pass < MOST_SWAPS && (pass === 0 || meter.units < limit); pass += 1) {
    let swapped = false;
    for (const row of result) {
      for (let place = 0; place + 1 < row.length; place += 1) {
        const [left, right] = [cell(row, place), cell(row, place + 1)];
        if (cost(right, left) < cost(left, right)) {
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
 * @returns {Ordered}
 */
export function ordered(rows, arcs, count) {
  const above = Array.from({ length: count }, () => /** @type {number[]} */ ([]));
  const below = Array.from({ length: count }, () => /** @type {number[]} */ ([]));
  for (const arc of arcs) {
    cell(above, arc.to).push(arc.from);
    cell(below, arc.from).push(arc.to);
  }
  let best = { rows, crossings: crossings(rows, below) };
  let current = rows;
  let [stale, sweeps] = [0, 0];
  const limit = meter.units + SWEEP_WORK;
  while (sweeps < MOST_SWEEPS && best.crossings > 0 && stale < PATIENCE && (sweeps === 0 || meter.units < limit)) {
    sweeps += 1;
    const down = sweeps % PAIR === 1;
    current = transposed(swept(current, down ? above : below, down), above, below, limit);
    const found = crossings(current, below);
    stale = found < best.crossings ? 0 : stale + 1;
    best = found < best.crossings ? { rows: current, crossings: found } : best;
  }
  return { ...best, sweeps };
}
