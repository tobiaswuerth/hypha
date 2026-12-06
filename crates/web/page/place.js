import { cell, meter } from './cells.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {{ total: number, mass: number, count: number }} Block */
/** @typedef {{ bound: import('./nest.js').Chain[], least: { left: number, right: number, gap: number }[] }} Fence */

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
 * @param {import('./nest.js').Chain[]} bound
 * @param {number[]} x
 */
function heads(bound, x) {
  /** @type {Map<number, number>} */
  const owner = new Map();
  /** @type {Map<number, number>} */
  const aim = new Map();
  for (const chain of bound) {
    const head = cell(chain.nodes, 0);
    const values = chain.nodes.map((node) => Math.round(cell(x, node)));
    for (const node of chain.nodes) {
      owner.set(node, head);
    }
    aim.set(head, chain.side < 0 ? Math.min(...values) : Math.max(...values));
  }
  return { owner, aim };
}

/**
 * @param {number[][]} rows
 * @param {number[]} cells
 * @param {number[]} x
 * @param {Fence} fence
 */
function settled(rows, cells, x, { bound, least }) {
  const { owner, aim } = heads(bound, x);
  const of = (/** @type {number} */ node) => owner.get(node) ?? node;
  /** @type {Map<number, [number, number][]>} */
  const after = new Map();
  /** @type {Map<number, number>} */
  const waiting = new Map();
  const link = (/** @type {number} */ from, /** @type {number} */ to, /** @type {number} */ gap) => {
    const list = after.get(from) ?? [];
    list.push([to, gap]);
    after.set(from, list);
    waiting.set(to, (waiting.get(to) ?? 0) + 1);
  };
  for (const row of rows) {
    for (let at = 1; at < row.length; at += 1) {
      const [left, right] = [cell(row, at - 1), cell(row, at)];
      link(of(left), of(right), Math.ceil((cell(cells, left) + cell(cells, right)) / HALF));
    }
  }
  for (const { left, right, gap } of least) {
    link(of(left), of(right), gap);
  }
  const value = new Map(rows.flat().map((node) => [of(node), aim.get(of(node)) ?? Math.round(cell(x, node))]));
  const queue = [...value.keys()].filter((node) => !waiting.has(node));
  for (const node of queue) {
    for (const [next, gap] of after.get(node) ?? []) {
      value.set(next, Math.max(Number(value.get(next)), Number(value.get(node)) + gap));
      waiting.set(next, Number(waiting.get(next)) - 1);
      if (waiting.get(next) === 0) {
        queue.push(next);
      }
    }
  }
  for (const node of rows.flat()) {
    x[node] = Number(value.get(of(node)));
  }
}

/**
 * @param {{ rows: number[][], arcs: Arc[], cells: number[], chains: number[][], fence: Fence }} plan
 * @param {number} centre
 * @returns {number[]}
 */
export function placed({ rows, arcs, cells, chains, fence }, centre) {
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
  settled(rows, cells, x, fence);
  return x;
}
