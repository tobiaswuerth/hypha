import { around, cell, meter } from './cells.js';
import { ordered } from './order.js';
import { placed, PULLS, SOLVE_WORK } from './place.js';
import { ranks } from './rank.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {import('./cells.js').Point} Point */
/** @typedef {{ wide: number, up: number, down: number }} Box */
/** @typedef {{ x: number[], y: number[], routes: (Point[] | null)[], width: number, height: number, crossings: number, sweeps: number, rows: number[][] }} Laid */

export const GAP = 22;
export const ROW_GAP = 44;
export const SUB_GAP = 14;
export const DUMMY = 10;
export const MARGIN = 6;
export const DUMMIES_PER_NODE = 4;
export const MOST_FAN = 8;
const HALF = 2;
const WEIGHTS = [1, 2, 8];

/**
 * @param {number[]} layer
 * @param {Arc[][]} into
 * @returns {number[][]}
 */
function stacked(layer, into) {
  const groups = Array.from(
    { length: Math.max(0, ...layer.map((each) => each + 1)) },
    () => /** @type {number[]} */ ([]),
  );
  const slot = /** @type {number[]} */ ([]);
  const buckets = Map.groupBy(layer.keys(), (node) => cell(layer, node));
  for (const [depth, group] of groups.entries()) {
    const key = (/** @type {number} */ node) => {
      const sources = cell(into, node).map((arc) => cell(slot, arc.from));
      return sources.length === 0 ? 0 : sources.reduce((sum, at) => sum + at, 0) / sources.length;
    };
    const members = /** @type {number[]} */ (buckets.get(depth));
    const keys = new Map(members.map((node) => [node, key(node)]));
    group.push(...members.sort((one, other) => Number(keys.get(one)) - Number(keys.get(other)) || one - other));
    for (const [at, node] of group.entries()) {
      slot[node] = at;
    }
  }
  return groups;
}

/**
 * @param {Arc[]} arcs
 * @param {number[]} where
 * @param {number} count
 * @returns {Set<Arc>}
 */
function allowed(arcs, where, count) {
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
function passing(layer, arcs) {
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
 * @param {number[][]} groups
 * @param {Box[]} boxes
 * @param {{ budget: number, through: number[] }} room
 * @returns {{ row: number[], joined: boolean }[]}
 */
function wrapped(groups, boxes, { budget, through }) {
  return groups.flatMap((group, depth) => {
    const wide = Math.max(budget / HALF, budget - cell(through, depth) * DUMMY);
    const costs = group.map((node) => cell(boxes, node).wide + GAP);
    const total = costs.reduce((sum, each) => sum + each, 0);
    const count = Math.max(1, Math.ceil(total / wide));
    const parts = Array.from({ length: count }, () => /** @type {number[]} */ ([]));
    let before = 0;
    for (const [at, node] of group.entries()) {
      const cost = cell(costs, at);
      cell(parts, Math.min(count - 1, Math.floor(((before + cost / HALF) * count) / total))).push(node);
      before += cost;
    }
    return parts.filter((part) => part.length > 0).map((row, at) => ({ row, joined: at > 0 }));
  });
}

/**
 * @param {number[][]} rows
 * @param {Box[]} boxes
 * @param {boolean[]} joined
 * @returns {{ y: number[], height: number }}
 */
function heights(rows, boxes, joined) {
  const reach = (/** @type {number[]} */ row, /** @type {'up' | 'down'} */ side) =>
    Math.max(...row.map((node) => cell(boxes, node)[side]));
  const y = /** @type {number[]} */ ([]);
  let at = 0;
  for (const [index, row] of rows.entries()) {
    const gap = cell(joined, index) ? SUB_GAP : ROW_GAP;
    at += index === 0 ? reach(row, 'up') : reach(cell(rows, index - 1), 'down') + gap + reach(row, 'up');
    y.push(at);
  }
  return { y, height: at + reach(cell(rows, rows.length - 1), 'down') };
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
function chained(arcs, rowOf, cells, count) {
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
  const chains = plan.filter((middle) => middle !== null && middle.length > 1);
  return { links, chains: /** @type {number[][]} */ (chains), plan };
}

/**
 * @param {number} budget
 * @param {(at: number[]) => number} extent
 * @param {(centre: number) => number[]} solve
 * @returns {number[]}
 */
function narrowest(budget, extent, solve) {
  const stop = meter.units + SOLVE_WORK;
  let x = solve(cell(PULLS, 0));
  for (const centre of PULLS.slice(1)) {
    if (extent(x) <= budget || meter.units >= stop) {
      break;
    }
    x = solve(centre);
  }
  return x;
}
/**
 * @param {Box[]} boxes
 * @param {Arc[]} arcs
 * @param {number} budget
 * @param {number} foot
 * @returns {Laid}
 */
export function layout(boxes, arcs, budget, foot) {
  meter.layouts += 1;
  const count = boxes.length;
  const body = arcs.filter((arc) => arc.to !== foot);
  const deep = ranks(count, body);
  const used = [...new Set(deep)].sort((one, other) => one - other);
  const dense = new Map(used.map((each, at) => [each, at]));
  const layer = deep.map((each) => Number(dense.get(each)));
  layer[foot] = Math.max(0, ...layer.filter((_, node) => node !== foot)) + 1;
  const wrap = wrapped(stacked(layer, around(count, body).into), boxes, {
    budget,
    through: passing(layer, [...allowed(body, layer, count)]),
  });
  const rows = wrap.map((each) => each.row);
  const rowOf = /** @type {number[]} */ ([]);
  for (const [at, row] of rows.entries()) {
    for (const node of row) {
      rowOf[node] = at;
    }
  }
  const cells = boxes.map((box) => box.wide + GAP);
  const { links, chains, plan } = chained(arcs, rowOf, cells, count);
  const full = rows.map((row) => [...row]);
  for (let node = count; node < cells.length; node += 1) {
    cell(full, cell(rowOf, node)).push(node);
  }
  const order = ordered(full, links, cells.length);
  const real = [...boxes.keys()];
  const reach = (/** @type {number[]} */ at, /** @type {number} */ node, /** @type {number} */ side) =>
    cell(at, node) + (side * cell(boxes, node).wide) / HALF;
  const extent = (/** @type {number[]} */ at) =>
    Math.max(...real.map((node) => reach(at, node, 1))) - Math.min(...real.map((node) => reach(at, node, -1)));
  const x = narrowest(budget, extent, (centre) => placed({ rows: order.rows, arcs: links, cells, chains }, centre));
  const { y, height } = heights(
    rows,
    boxes,
    wrap.map((each) => each.joined),
  );
  const others = real.filter((node) => node !== foot);
  const left = Math.min(...others.map((node) => reach(x, node, -1)));
  const right = Math.max(...others.map((node) => reach(x, node, 1)));
  if (!arcs.some((arc) => arc.to === foot)) {
    x[foot] = Math.round((left + right) / HALF);
  }
  const shift = MARGIN - Math.min(left, reach(x, foot, -1));
  return {
    x: real.map((node) => cell(x, node) + shift),
    y: real.map((node) => cell(y, cell(rowOf, node))),
    routes: plan.map((middle) =>
      middle === null ? null : middle.map((node) => [cell(x, node) + shift, cell(y, cell(rowOf, node))]),
    ),
    width: Math.max(right, reach(x, foot, 1)) + shift + MARGIN,
    height,
    crossings: order.crossings,
    sweeps: order.sweeps,
    rows: order.rows,
  };
}
