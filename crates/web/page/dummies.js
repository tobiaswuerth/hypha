import { cell } from './cells.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {[number, number]} Span */

export const DUMMY = 10;
export const DUMMIES_PER_NODE = 4;
export const MOST_FAN = 8;
const HALF = 2;
const WEIGHTS = [1, 2, 8];

/**
 * @param {Arc[]} arcs
 * @param {number[]} where
 * @param {number} count
 * @returns {Set<Arc>}
 */
export function allowed(arcs, where, count) {
  const span = (/** @type {Arc} */ arc) => cell(where, arc.to) - cell(where, arc.from);
  const longest = arcs
    .filter((arc) => span(arc) > 1 && arc.short !== true)
    .sort((one, other) => span(one) - span(other));
  const chosen = new Set();
  const fan = new Map();
  let spent = 0;
  for (const arc of longest) {
    if (spent + span(arc) - 1 > DUMMIES_PER_NODE * count) {
      break;
    }
    const ends = [`from ${arc.from}`, `to ${arc.to}`];
    if (ends.every((end) => (fan.get(end) ?? 0) < MOST_FAN)) {
      spent += span(arc) - 1;
      for (const end of ends) {
        fan.set(end, (fan.get(end) ?? 0) + 1);
      }
      chosen.add(arc);
    }
  }
  return chosen;
}

/**
 * @param {number[]} layer
 * @param {Arc[]} arcs
 * @returns {number[]}
 */
export function passing(layer, arcs) {
  const delta = layer.map(() => 0);
  for (const arc of arcs) {
    const [from, to] = [cell(layer, arc.from), cell(layer, arc.to)];
    if (to - from > 1) {
      delta[from + 1] = cell(delta, from + 1) + 1;
      delta[to] = cell(delta, to) - 1;
    }
  }
  let running = 0;
  return delta.map((each) => {
    running += each;
    return running;
  });
}

/**
 * @param {Arc} arc
 * @param {number[]} rowOf
 * @param {number[]} cells
 * @param {Set<Arc>} routed
 * @returns {number[] | null}
 */
function dummies(arc, rowOf, cells, routed) {
  const span = cell(rowOf, arc.to) - cell(rowOf, arc.from);
  if (arc.short === true && span > 1) {
    return null;
  }
  if (span > 1 && !routed.has(arc)) {
    return [];
  }
  const first = cells.length;
  const middle = Array.from({ length: span - 1 }, (_, at) => first + at);
  for (const [at, dummy] of middle.entries()) {
    rowOf[dummy] = cell(rowOf, arc.from) + 1 + at;
    cells[dummy] = DUMMY;
  }
  return middle;
}

/**
 * @param {Arc[]} arcs
 * @param {number[]} rowOf
 * @param {number[]} cells
 * @param {number} count
 */
export function chained(arcs, rowOf, cells, count) {
  const links = /** @type {Arc[]} */ ([]);
  const routed = allowed(arcs, rowOf, count);
  const plan = arcs.map((arc) => dummies(arc, rowOf, cells, routed));
  for (const [at, arc] of arcs.entries()) {
    const middle = cell(plan, at);
    const straight = cell(rowOf, arc.to) - cell(rowOf, arc.from) > 1 && !routed.has(arc);
    const ends = middle === null || straight ? [] : [arc.from, ...middle, arc.to];
    for (let step = 0; step + 1 < ends.length; step += 1) {
      const thin = Number(step > 0) + Number(step + HALF < ends.length);
      links.push({ from: cell(ends, step), to: cell(ends, step + 1), weight: arc.weight * cell(WEIGHTS, thin) });
    }
  }
  const courses = arcs.flatMap((arc, at) => {
    const middle = cell(plan, at);
    return middle === null ? [] : [{ from: arc.from, to: arc.to, middle }];
  });
  return { links, courses, plan };
}

/**
 * @param {number[]} row
 * @param {number[]} cells
 * @param {number[]} x
 * @returns {Span[]}
 */
function open(row, cells, x) {
  const cuts = row.flatMap((node) => [
    cell(x, node) - cell(cells, node) / HALF,
    cell(x, node) + cell(cells, node) / HALF,
  ]);
  const ends = [Number.NEGATIVE_INFINITY, ...cuts, Number.POSITIVE_INFINITY];
  return Array.from(
    { length: ends.length / HALF },
    (_, at) => /** @type {Span} */ ([cell(ends, at * HALF), cell(ends, at * HALF + 1)]),
  );
}
/**
 * @param {Span[]} one
 * @param {Span[]} other
 * @returns {Span[]}
 */
function meet(one, other) {
  const both = /** @type {Span[]} */ ([]);
  let [here, there] = [0, 0];
  while (here < one.length && there < other.length) {
    const [[low, high], [least, most]] = [cell(one, here), cell(other, there)];
    if (Math.max(low, least) <= Math.min(high, most)) {
      both.push([Math.max(low, least), Math.min(high, most)]);
    }
    if (high < most) {
      here += 1;
    } else {
      there += 1;
    }
  }
  return both;
}

/**
 * @param {Span[]} free
 * @param {number} aim
 */
function nearest(free, aim) {
  return free
    .map(([low, high]) => Math.min(Math.max(aim, low), high))
    .reduce((best, each) => (Math.abs(each - aim) < Math.abs(best - aim) ? each : best));
}

/**
 * @param {Arc[]} arcs
 * @param {{ rows: number[][], rowOf: number[], cells: number[], x: number[], plan: (number[] | null)[] }} laid
 * @returns {number[][]}
 */
export function passes(arcs, { rows, rowOf, cells, x, plan }) {
  const free = rows.map((row) => open(row, cells, x));
  return arcs.map((arc, at) => {
    const [top, bottom] = [cell(rowOf, arc.from), cell(rowOf, arc.to)];
    if (cell(plan, at)?.length !== 0 || bottom - top < HALF) {
      return [];
    }
    const passed = free.slice(top + 1, bottom);
    const [start, end] = [cell(x, arc.from), cell(x, arc.to)];
    const column = nearest(passed.reduce(meet), (start + end) / HALF);
    if (column >= Math.min(start, end) && column <= Math.max(start, end)) {
      return passed.map(() => column);
    }
    return passed.map((spans, row) => nearest(spans, start + ((end - start) * (row + 1)) / (passed.length + 1)));
  });
}
