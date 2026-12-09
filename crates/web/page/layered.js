import { around, cell, meter } from './cells.js';
import { allowed, chained, DUMMY, passes, passing } from './dummies.js';
import { ancestry, bordered, levels, passage, ROOT, spans } from './nest.js';
import { firsts, grouped, ordered } from './order.js';
import { placed, PULLS, SOLVE_WORK } from './place.js';
import { ranks } from './rank.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {import('./cells.js').Point} Point */
/** @typedef {import('./nest.js').Nest} Nest */
/** @typedef {import('./nest.js').Tree} Tree */
/** @typedef {import('./nest.js').Span} Span */
/** @typedef {import('./nest.js').Chain} Chain */
/** @typedef {{ wide: number, up: number, down: number }} Box */
/** @typedef {{ left: number, right: number, top: number, bottom: number }} Bounds */
/** @typedef {{ x: number[], y: number[], routes: (Point[] | null)[], passes: Point[][], width: number, height: number, crossings: number, sweeps: number, rows: number[][], frames: (Bounds | null)[] }} Laid */

export const GAP = 22;
export const ROW_GAP = 44;
export const SUB_GAP = 14;
export const MARGIN = 6;
export const BORDER = GAP;
export const PAD = (BORDER + GAP) / 2;
export const HEADER = 40;
export const LEAST_FRAME = 200;
const HALF = 2;
const CHAIN_WEIGHT = 8;

/**
 * @param {number[]} order
 * @param {Tree} tree
 * @param {Map<number, number>} before
 */
function regrouped(order, tree, before) {
  const slot = new Map(order.map((node, at) => [node, at]));
  return grouped(order, (node) => Number(slot.get(node)), tree, before);
}

/**
 * @param {number[]} layer
 * @param {Arc[][]} into
 * @param {Tree} tree
 * @returns {number[][]}
 */
function stacked(layer, into, tree) {
  const groups = /** @type {number[][]} */ ([]);
  const slot = /** @type {number[]} */ ([]);
  const buckets = Map.groupBy(layer.keys(), (node) => cell(layer, node));
  let before = new Map();
  const deepest = Math.max(...layer);
  for (let depth = 0; depth <= deepest; depth += 1) {
    const key = (/** @type {number} */ node) => {
      const sources = cell(into, node).map((arc) => cell(slot, arc.from));
      return sources.length === 0 ? 0 : sources.reduce((sum, at) => sum + at, 0) / sources.length;
    };
    const members = /** @type {number[]} */ (buckets.get(depth));
    const keys = new Map(members.map((node) => [node, key(node)]));
    const sorted = members.sort((one, other) => Number(keys.get(one)) - Number(keys.get(other)) || one - other);
    const group = regrouped(sorted, tree, before);
    before = firsts(group, tree);
    groups.push(group);
    for (const [at, node] of group.entries()) {
      slot[node] = at;
    }
  }
  return groups;
}

/**
 * @param {number[]} deep
 * @param {Arc[]} arcs
 * @param {Tree} tree
 * @returns {number[]}
 */
function lifted(deep, arcs, { of, parent }) {
  const wired = new Set(arcs.flatMap((arc) => [arc.from, arc.to]));
  const top = new Map();
  for (const [node, rank] of deep.entries()) {
    for (const group of wired.has(node) ? ancestry(parent, cell(of, node)) : []) {
      top.set(group, Math.min(top.get(group) ?? rank, rank));
    }
  }
  return deep.map((rank, node) => (wired.has(node) ? rank : (top.get(cell(of, node)) ?? rank)));
}

/**
 * @param {number[]} layer
 * @param {Tree} tree
 * @returns {(node: number) => number}
 */
function leaning(layer, { of, parent }) {
  const reach = spans({ parent, of }, layer, layer.length);
  return (node) => {
    const outer = ancestry(parent, cell(of, node)).at(-1);
    const span = outer === undefined ? { top: cell(layer, node), bottom: cell(layer, node) } : cell(reach, outer);
    return Number(span.bottom > cell(layer, node)) - Number(span.top < cell(layer, node));
  };
}

/**
 * @param {number[][]} groups
 * @param {Box[]} boxes
 * @param {{ budget: number, through: number[], lean: (node: number) => number }} room
 * @returns {{ row: number[], joined: boolean }[]}
 */
function wrapped(groups, boxes, { budget, through, lean }) {
  return groups.flatMap((layer, depth) => {
    const wide = Math.max(budget / HALF, budget - cell(through, depth) * DUMMY);
    const total = layer.reduce((sum, node) => sum + cell(boxes, node).wide + GAP, 0);
    const count = Math.max(1, Math.ceil(total / wide));
    const group = count === 1 ? layer : [...layer].sort((one, other) => lean(one) - lean(other));
    const costs = group.map((node) => cell(boxes, node).wide + GAP);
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
 * @param {Span[]} reach
 * @param {number[]} parent
 * @param {number} rows
 */
function bands(reach, parent, rows) {
  const tops = levels(reach, parent, 'top');
  const bottoms = levels(reach, parent, 'bottom');
  const above = Array.from({ length: rows }, () => 0);
  const below = Array.from({ length: rows }, () => 0);
  for (const [group, span] of reach.entries()) {
    if (span.top <= span.bottom) {
      above[span.top] = Math.max(cell(above, span.top), cell(tops, group) * HEADER);
      below[span.bottom] = Math.max(cell(below, span.bottom), cell(bottoms, group) * PAD);
    }
  }
  return { above, below, tops, bottoms };
}

/**
 * @param {number[][]} rows
 * @param {Box[]} boxes
 * @param {{ joined: boolean[], above: number[], below: number[] }} room
 * @returns {{ y: number[], height: number, reach: (row: number, side: 'up' | 'down') => number }}
 */
function heights(rows, boxes, { joined, above, below }) {
  const reach = (/** @type {number} */ row, /** @type {'up' | 'down'} */ side) =>
    Math.max(...cell(rows, row).map((node) => cell(boxes, node)[side]));
  const y = /** @type {number[]} */ ([]);
  let at = 0;
  for (const index of rows.keys()) {
    const gap = cell(joined, index) ? SUB_GAP : ROW_GAP;
    const after = index === 0 ? 0 : reach(index - 1, 'down') + cell(below, index - 1) + gap;
    at += after + cell(above, index) + reach(index, 'up');
    y.push(at);
  }
  const last = rows.length - 1;
  return { y, height: at + reach(last, 'down') + cell(below, last), reach };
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
 * @param {Chain[]} chains
 * @returns {Arc[]}
 */
function fenced(chains) {
  return chains.flatMap(({ nodes }) =>
    nodes.slice(1).map((node, at) => ({ from: cell(nodes, at), to: node, weight: CHAIN_WEIGHT })),
  );
}

/**
 * @param {Box[]} boxes
 * @param {Arc[]} arcs
 * @param {number} budget
 * @param {Nest} nest
 * @returns {Laid}
 */
export function layout(boxes, arcs, budget, nest) {
  meter.layouts += 1;
  const count = boxes.length;
  /** @type {Tree} */
  const tree = { of: boxes.map((_, node) => nest.of[node] ?? ROOT), parent: nest.parent, side: boxes.map(() => 0) };
  const deep = lifted(ranks(count, arcs), arcs, tree);
  const used = [...new Set(deep)].sort((one, other) => one - other);
  const dense = new Map(used.map((each, at) => [each, at]));
  const layer = deep.map((each) => Number(dense.get(each)));
  const wrap = wrapped(stacked(layer, around(count, arcs).into, tree), boxes, {
    budget,
    through: passing(layer, [...allowed(arcs, layer, count)]),
    lean: leaning(layer, tree),
  });
  const rows = wrap.map((each) => each.row);
  const rowOf = /** @type {number[]} */ ([]);
  for (const [at, row] of rows.entries()) {
    for (const node of row) {
      rowOf[node] = at;
    }
  }
  const reach = spans(nest, rowOf, count);
  const cells = boxes.map((box) => box.wide + GAP);
  const { links, courses, plan } = chained(arcs, rowOf, cells, count);
  for (const [at, middle] of plan.entries()) {
    const where = passage(tree.parent, tree.of, reach, cell(arcs, at));
    for (const dummy of middle ?? []) {
      tree.of[dummy] = where(cell(rowOf, dummy));
      tree.side[dummy] = 0;
    }
  }
  const bound = bordered(reach, { rowOf, cells, tree, width: BORDER });
  const full = rows.map((row) => [...row]);
  for (let node = count; node < cells.length; node += 1) {
    cell(full, cell(rowOf, node)).push(node);
  }
  let before = new Map();
  const start = full.map((row) => {
    const next = regrouped(row, tree, before);
    before = firsts(next, tree);
    return next;
  });
  const edges = [...links, ...fenced(bound)];
  const order = ordered(start, edges, cells.length, tree);
  const pulls = arcs
    .filter((arc) => arc.short === true && cell(rowOf, arc.to) - cell(rowOf, arc.from) > 1)
    .map((arc) => ({ from: arc.from, to: arc.to, weight: arc.weight }));
  const lines = bound.flatMap((chain) => chain.nodes);
  const least = bound
    .filter((chain) => chain.side < 0)
    .map((chain, at) => ({
      left: cell(chain.nodes, 0),
      right: cell(cell(bound, at * HALF + 1).nodes, 0),
      gap: LEAST_FRAME,
    }));
  const real = [...boxes.keys()];
  const reachOf = (/** @type {number[]} */ at, /** @type {number} */ node, /** @type {number} */ side) =>
    cell(at, node) + (side * cell(boxes, node).wide) / HALF;
  const edge = (/** @type {number[]} */ at, /** @type {number} */ side) => [
    ...real.map((node) => side * reachOf(at, node, side)),
    ...lines.map((node) => side * cell(at, node)),
  ];
  const extent = (/** @type {number[]} */ at) => Math.max(...edge(at, 1)) + Math.max(...edge(at, -1));
  const x = narrowest(budget, extent, (centre) =>
    placed({ rows: order.rows, arcs: [...edges, ...pulls], cells, courses, fence: { bound, least } }, centre),
  );
  const { above, below, tops, bottoms } = bands(reach, tree.parent, rows.length);
  const { y, height, reach: tall } = heights(rows, boxes, { joined: wrap.map((each) => each.joined), above, below });
  const shift = MARGIN + Math.max(...edge(x, -1));
  const frames = reach.map((span, group) => {
    const sides = bound.filter((chain) => chain.group === group).map((chain) => cell(x, cell(chain.nodes, 0)) + shift);
    return sides.length === 0
      ? null
      : {
          left: cell(sides, 0),
          right: cell(sides, 1),
          top: cell(y, span.top) - tall(span.top, 'up') - cell(tops, group) * HEADER,
          bottom: cell(y, span.bottom) + tall(span.bottom, 'down') + cell(bottoms, group) * PAD,
        };
  });
  return {
    x: real.map((node) => cell(x, node) + shift),
    y: real.map((node) => cell(y, cell(rowOf, node))),
    routes: plan.map((middle) =>
      middle === null ? null : middle.map((node) => [cell(x, node) + shift, cell(y, cell(rowOf, node))]),
    ),
    passes: passes(arcs, { rows: order.rows, rowOf, cells, x, plan }).map((across, at) =>
      across.map((place, row) => [place + shift, cell(y, cell(rowOf, cell(arcs, at).from) + 1 + row)]),
    ),
    width: Math.max(...edge(x, 1)) + shift + MARGIN,
    height,
    crossings: order.crossings,
    sweeps: order.sweeps,
    rows: order.rows,
    frames,
  };
}
