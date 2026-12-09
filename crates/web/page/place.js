import { cell, meter } from './cells.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {{ total: number, mass: number, count: number }} Block */
/** @typedef {{ bound: import('./nest.js').Chain[], least: { left: number, right: number, gap: number }[] }} Fence */
/** @typedef {{ from: number, to: number, middle: number[] }} Course */
/** @typedef {{ cells: number[], x: number[], near: Arc[][] }} Held */
/** @typedef {{ mass: number, at: (node: number) => number, low: number, high: number }} Rest */
/** @typedef {{ nodes: number[], left: number | undefined, right: number | undefined }} Run */
/** @typedef {{ nodes: number[], low: number, high: number }} Room */

export const SWEEPS = 10;
export const PLACE_WORK = 20_000;
export const SOLVE_WORK = 40_000;
const HALF = 2;
const PAIR = 2;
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
 * @param {number} value
 * @param {number} low
 * @param {number} high
 */
function between(value, low, high) {
  return Math.min(Math.max(value, low), high);
}

/**
 * @param {number[]} run
 * @param {Held} held
 * @param {Rest} rest
 */
function fitted(run, { cells, x, near }, rest) {
  const shifts = offsets(run, cells);
  meter.units += run.length;
  /** @type {Block[]} */
  const blocks = [];
  for (const [at, node] of run.entries()) {
    const pulls = cell(near, node);
    meter.units += pulls.length;
    const mass = pulls.reduce((sum, arc) => sum + arc.weight, rest.mass);
    const pulled = pulls.reduce(
      (sum, arc) => sum + arc.weight * cell(x, arc.from === node ? arc.to : arc.from),
      rest.mass * rest.at(node),
    );
    pooled(blocks, { total: pulled - mass * cell(shifts, at), mass, count: 1 });
  }
  const top = rest.high - cell(shifts, run.length - 1);
  let at = 0;
  for (const block of blocks) {
    const place = between(block.total / block.mass, rest.low, top);
    for (let each = 0; each < block.count; each += 1) {
      x[cell(run, at)] = place + cell(shifts, at);
      at += 1;
    }
  }
}

/**
 * @param {number[]} row
 * @param {Held} held
 * @param {number} centre
 */
function squeeze(row, held, centre) {
  fitted(row, held, { mass: centre, at: () => 0, low: Number.NEGATIVE_INFINITY, high: Number.POSITIVE_INFINITY });
}

/**
 * @param {number[]} row
 * @param {Set<number>} free
 * @returns {Run[]}
 */
function runs(row, free) {
  const found = /** @type {Run[]} */ ([]);
  let start = 0;
  while (start < row.length) {
    let end = start;
    while (end < row.length && free.has(cell(row, end))) {
      end += 1;
    }
    if (end > start) {
      found.push({ nodes: row.slice(start, end), left: row[start - 1], right: row[end] });
    }
    start = end + 1;
  }
  return found;
}

/**
 * @param {number[][]} rows
 * @param {number[]} cells
 * @param {number[]} x
 * @param {Set<number>} free
 * @returns {{ rooms: Room[], reach: [number, number][] }}
 */
function spaces(rows, cells, x, free) {
  const gap = (/** @type {number} */ one, /** @type {number} */ other) =>
    Math.ceil((cell(cells, one) + cell(cells, other)) / HALF);
  const rooms = /** @type {Room[]} */ ([]);
  const reach = /** @type {[number, number][]} */ ([]);
  for (const row of rows) {
    for (const { nodes, left, right } of runs(row, free)) {
      const low = left === undefined ? Number.NEGATIVE_INFINITY : cell(x, left) + gap(left, cell(nodes, 0));
      const high =
        right === undefined ? Number.POSITIVE_INFINITY : cell(x, right) - gap(right, cell(nodes, nodes.length - 1));
      for (const node of nodes) {
        reach[node] = [low, high];
      }
      rooms.push({ nodes, low, high });
    }
  }
  return { rooms, reach };
}

/**
 * @param {number[][]} rows
 * @param {number[]} cells
 * @param {number[]} x
 * @param {Course[]} courses
 */
function aimed(rows, cells, x, courses) {
  const free = new Set(courses.flatMap((course) => course.middle));
  const { rooms, reach } = spaces(rows, cells, x, free);
  const target = [...x];
  for (const { from, to, middle } of courses) {
    const each = middle.map((node) => cell(reach, node));
    const low = Math.max(...each.map(([least]) => least));
    const high = Math.min(...each.map(([, most]) => most));
    const centre = (cell(x, from) + cell(x, to)) / HALF;
    const aim = low <= high ? between(centre, low, high) : centre;
    for (const node of middle) {
      target[node] = aim;
    }
  }
  const none = cells.map(() => /** @type {Arc[]} */ ([]));
  for (const { nodes, low, high } of rooms) {
    fitted(nodes, { cells, x, near: none }, { mass: 1, at: (node) => cell(target, node), low, high });
  }
  for (const node of free) {
    x[node] = Math.round(cell(x, node));
  }
}
/**
 * @param {number[][]} rows
 * @param {number[]} cells
 * @param {number[]} x
 * @param {Fence} fence
 */
function settled(rows, cells, x, { bound, least }) {
  const owner = cells.map((_, node) => node);
  const value = x.map((each) => Math.round(each));
  for (const chain of bound) {
    const head = cell(chain.nodes, 0);
    const values = chain.nodes.map((node) => cell(value, node));
    for (const node of chain.nodes) {
      owner[node] = head;
    }
    value[head] = chain.side < 0 ? Math.min(...values) : Math.max(...values);
  }
  const after = cells.map(() => /** @type {number[]} */ ([]));
  const waiting = cells.map(() => 0);
  const link = (/** @type {number} */ from, /** @type {number} */ to, /** @type {number} */ gap) => {
    cell(after, cell(owner, from)).push(cell(owner, to), gap);
    waiting[cell(owner, to)] = cell(waiting, cell(owner, to)) + 1;
  };
  for (const row of rows) {
    for (let at = 1; at < row.length; at += 1) {
      const [left, right] = [cell(row, at - 1), cell(row, at)];
      link(left, right, Math.ceil((cell(cells, left) + cell(cells, right)) / HALF));
    }
  }
  for (const { left, right, gap } of least) {
    link(left, right, gap);
  }
  const nodes = rows.flat();
  const queue = nodes.filter((node) => cell(owner, node) === node && cell(waiting, node) === 0);
  for (const node of queue) {
    const next = cell(after, node);
    for (let at = 0; at < next.length; at += PAIR) {
      const [to, gap] = [cell(next, at), cell(next, at + 1)];
      value[to] = Math.max(cell(value, to), cell(value, node) + gap);
      waiting[to] = cell(waiting, to) - 1;
      if (cell(waiting, to) === 0) {
        queue.push(to);
      }
    }
  }
  for (const node of nodes) {
    x[node] = cell(value, cell(owner, node));
  }
}

/**
 * @param {{ rows: number[][], arcs: Arc[], cells: number[], courses: Course[], fence: Fence }} plan
 * @param {number} centre
 * @returns {number[]}
 */
export function placed({ rows, arcs, cells, courses, fence }, centre) {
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
  const held = { cells, x, near };
  const stop = meter.units + PLACE_WORK;
  for (let sweep = 0; sweep < SWEEPS && (sweep === 0 || meter.units < stop); sweep += 1) {
    for (const row of rows) {
      squeeze(row, held, centre);
    }
    for (const row of [...rows].reverse()) {
      squeeze(row, held, centre);
    }
  }
  settled(rows, cells, x, fence);
  aimed(rows, cells, x, courses);
  return x;
}
