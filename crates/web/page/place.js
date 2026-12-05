import { cell, meter } from './cells.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {{ total: number, mass: number, count: number }} Block */

export const SWEEPS = 10;
export const PLACE_WORK = 20_000;
export const SOLVE_WORK = 40_000;
const HALF = 2;
export const PULLS = [0.001, 2, 8, 32, 128, 512];

/**
 * @param {number[]} row
 * @param {number[]} cells
 * @returns {number[]}
 */
function offsets(row, cells) {
  let sum = 0;
  return row.map((node, at) => {
    sum += at === 0 ? 0 : (cell(cells, cell(row, at - 1)) + cell(cells, node)) / HALF;
    return sum;
  });
}

/**
 * @param {Block[]} blocks
 * @param {Block} next
 */
function pooled(blocks, next) {
  blocks.push(next);
  while (blocks.length > 1) {
    const [low, high] = [cell(blocks, blocks.length - 2), cell(blocks, blocks.length - 1)];
    if (high.total / high.mass >= low.total / low.mass) {
      break;
    }
    blocks.splice(-2, 2, {
      total: low.total + high.total,
      mass: low.mass + high.mass,
      count: low.count + high.count,
    });
  }
}

/**
 * @param {number[]} row
 * @param {{ cells: number[], x: number[], near: Arc[][] }} held
 * @param {number} centre
 */
function squeeze(row, { cells, x, near }, centre) {
  const shifts = offsets(row, cells);
  meter.units += row.length;
  /** @type {Block[]} */
  const blocks = [];
  for (const [at, node] of row.entries()) {
    const pulls = cell(near, node);
    meter.units += pulls.length;
    const mass = pulls.reduce((sum, arc) => sum + arc.weight, centre);
    const pulled = pulls.reduce((sum, arc) => sum + arc.weight * cell(x, arc.from === node ? arc.to : arc.from), 0);
    pooled(blocks, { total: pulled - mass * cell(shifts, at), mass, count: 1 });
  }
  let at = 0;
  for (const block of blocks) {
    for (let each = 0; each < block.count; each += 1) {
      x[cell(row, at)] = block.total / block.mass + cell(shifts, at);
      at += 1;
    }
  }
}

/**
 * @param {number[][]} rows
 * @param {number[]} cells
 * @param {number[]} x
 * @param {number[][]} chains
 */
function straightened(rows, cells, x, chains) {
  const where = /** @type {[number, number][]} */ ([]);
  for (const [at, row] of rows.entries()) {
    for (const [place, node] of row.entries()) {
      where[node] = [at, place];
    }
  }
  const room = (/** @type {number} */ node, /** @type {number} */ aim) => {
    const [at, place] = cell(where, node);
    const row = cell(rows, at);
    const [left, right] = [row[place - 1], row[place + 1]];
    const fits = (/** @type {number | undefined} */ other, /** @type {number} */ side) =>
      other === undefined || side * (cell(x, other) - aim) >= (cell(cells, other) + cell(cells, node)) / HALF;
    return fits(left, -1) && fits(right, 1);
  };
  for (const chain of chains) {
    const aim = chain.reduce((sum, node) => sum + cell(x, node), 0) / chain.length;
    if (chain.every((node) => room(node, aim))) {
      for (const node of chain) {
        x[node] = aim;
      }
    }
  }
}

/**
 * @param {number[][]} rows
 * @param {number[]} cells
 * @param {number[]} x
 */
function settled(rows, cells, x) {
  for (const row of rows) {
    let edge = Number.NEGATIVE_INFINITY;
    for (const [at, node] of row.entries()) {
      const least =
        at === 0 ? Number.NEGATIVE_INFINITY : edge + (cell(cells, cell(row, at - 1)) + cell(cells, node)) / HALF;
      x[node] = Math.max(Math.round(cell(x, node)), Math.ceil(least));
      edge = cell(x, node);
    }
  }
}

/**
 * @param {{ rows: number[][], arcs: Arc[], cells: number[], chains: number[][] }} plan
 * @param {number} centre
 * @returns {number[]}
 */
export function placed({ rows, arcs, cells, chains }, centre) {
  const near = cells.map(() => /** @type {Arc[]} */ ([]));
  for (const arc of arcs) {
    cell(near, arc.from).push(arc);
    cell(near, arc.to).push(arc);
  }
  const x = cells.map(() => 0);
  for (const row of rows) {
    const shifts = offsets(row, cells);
    for (const [at, node] of row.entries()) {
      x[node] = cell(shifts, at) - cell(shifts, row.length - 1) / HALF;
    }
  }
  const stop = meter.units + PLACE_WORK;
  for (let sweep = 0; sweep < SWEEPS && (sweep === 0 || meter.units < stop); sweep += 1) {
    for (const row of rows) {
      squeeze(row, { cells, x, near }, centre);
    }
    for (const row of [...rows].reverse()) {
      squeeze(row, { cells, x, near }, centre);
    }
  }
  straightened(rows, cells, x, chains);
  settled(rows, cells, x);
  return x;
}
