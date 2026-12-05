import { cell, shrunk } from './cells.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {{ rows: number[][], crossings: number, sweeps: number }} Ordered */

export const MOST_SWEEPS = 12;
export const PATIENCE = 3;
export const MOST_SWAPS = 4;
export const SWEEP_WORK = 6000;
export const SWAP_WORK = 3000;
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
 * @param {number[][]} rows
 * @param {number[][]} below
 */
export function crossings(rows, below) {
  const at = slots(rows);
  const wide = Math.max(1, ...rows.map((row) => row.length));
  let total = 0;
  for (const row of rows) {
    const seen = new Array(wide).fill(0);
    const targets = row.flatMap((node) =>
      cell(below, node)
        .map((other) => cell(at, other))
        .sort((one, two) => one - two),
    );
    for (const target of targets.reverse()) {
      total += seen.slice(0, target).reduce((sum, count) => sum + count, 0);
      seen[target] += 1;
    }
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
  const free = row
    .filter((node) => value(node) !== NONE)
    .sort((one, other) => value(one) - value(other) || cell(at, one) - cell(at, other));
  const next = free.values();
  return row.map((node) => (value(node) === NONE ? node : Number(next.next().value)));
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
    const value = (/** @type {number} */ node) =>
      median(
        cell(near, node)
          .map((other) => cell(at, other))
          .sort((one, other) => one - other),
      );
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
 * @param {number} passes
 * @returns {number[][]}
 */
export function transposed(rows, above, below, passes) {
  const result = rows.map((row) => [...row]);
  const at = slots(result);
  const cost = (/** @type {number} */ left, /** @type {number} */ right) =>
    apart(above, at, left, right) + apart(below, at, left, right);
  for (let pass = 0; pass < passes; pass += 1) {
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
  const most = shrunk(MOST_SWEEPS, count, SWEEP_WORK);
  const passes = shrunk(MOST_SWAPS, count, SWAP_WORK);
  while (sweeps < most && best.crossings > 0 && stale < PATIENCE) {
    sweeps += 1;
    const down = sweeps % PAIR === 1;
    current = transposed(swept(current, down ? above : below, down), above, below, passes);
    const found = crossings(current, below);
    stale = found < best.crossings ? 0 : stale + 1;
    best = found < best.crossings ? { rows: current, crossings: found } : best;
  }
  return { ...best, sweeps };
}
