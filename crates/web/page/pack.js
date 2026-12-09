import { cell } from './cells.js';
import { ancestry, ROOT } from './nest.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {import('./cells.js').Point} Point */
/** @typedef {import('./nest.js').Nest} Nest */
/** @typedef {import('./layered.js').Box} Box */
/** @typedef {import('./layered.js').Laid} Laid */
/** @typedef {import('./layered.js').Bounds} Bounds */
/** @typedef {(boxes: Box[], arcs: Arc[], budget: number, nest: Nest) => Laid} Lay */
/** @typedef {{ nodes: number[], groups: number[], arcs: number[] }} Block */
/** @typedef {{ x: number, y: number }} Offset */

export const SPACE = 60;

/**
 * @param {Nest} nest
 * @param {number} count
 * @param {Arc[]} arcs
 * @returns {Block[]}
 */
export function blocks(nest, count, arcs) {
  const top = (/** @type {number} */ group) => ancestry(nest.parent, group).at(-1) ?? ROOT;
  const of = [...Array(count).keys()].map((node) => top(nest.of[node] ?? ROOT));
  const tops = [...new Set(of)];
  const keys = [
    ...tops.filter((key) => key !== ROOT).sort((one, other) => one - other),
    ...tops.filter((key) => key === ROOT),
  ];
  return keys.map((key) => ({
    nodes: of.flatMap((each, node) => (each === key ? [node] : [])),
    groups: nest.parent.flatMap((_, group) => (key !== ROOT && top(group) === key ? [group] : [])),
    arcs: arcs.flatMap((arc, at) => (cell(of, arc.from) === key && cell(of, arc.to) === key ? [at] : [])),
  }));
}

/**
 * @param {{ width: number, height: number }[]} sizes
 * @param {number} wide
 */
function rowsUpTo(sizes, wide) {
  let [x, y, tall, right] = [0, 0, 0, 0];
  const at = sizes.map((size) => {
    if (x + size.width > wide) {
      [x, y, tall] = [0, y + tall + SPACE, 0];
    }
    const place = { x, y };
    right = Math.max(right, x + size.width);
    x += size.width + SPACE;
    tall = Math.max(tall, size.height);
    return place;
  });
  return { at, width: right, height: y + tall };
}

/**
 * @param {{ width: number, height: number }[]} sizes
 * @param {number} aspect
 * @returns {Offset[]}
 */
export function shelves(sizes, aspect) {
  let reach = 0;
  const widths = sizes.map((size) => {
    reach += size.width + SPACE;
    return reach - SPACE;
  });
  const tried = widths.map((wide) => {
    const made = rowsUpTo(sizes, wide);
    return { ...made, cost: Math.max(made.width, made.height / aspect) };
  });
  const best = tried.reduce((one, other) => (other.cost < one.cost ? other : one));
  return best.at;
}

/**
 * @param {Bounds | null} frame
 * @param {Offset} by
 * @returns {Bounds | null}
 */
function moved(frame, by) {
  return frame === null
    ? null
    : { left: frame.left + by.x, right: frame.right + by.x, top: frame.top + by.y, bottom: frame.bottom + by.y };
}

/**
 * @param {Block} block
 * @param {{ boxes: Box[], arcs: Arc[], nest: Nest }} whole
 * @returns {{ boxes: Box[], arcs: Arc[], nest: Nest }}
 */
function part(block, { boxes, arcs, nest }) {
  const node = new Map(block.nodes.map((each, at) => [each, at]));
  const group = new Map(block.groups.map((each, at) => [each, at]));
  return {
    boxes: block.nodes.map((each) => cell(boxes, each)),
    arcs: block.arcs.map((at) => {
      const arc = cell(arcs, at);
      return { ...arc, from: Number(node.get(arc.from)), to: Number(node.get(arc.to)) };
    }),
    nest: {
      parent: block.groups.map((each) => group.get(cell(nest.parent, each)) ?? ROOT),
      of: block.nodes.map((each) => group.get(nest.of[each] ?? ROOT) ?? ROOT),
    },
  };
}

/**
 * @param {Box[]} boxes
 * @param {Arc[]} arcs
 * @param {{ budget: number, nest: Nest, aspect: number, lay: Lay }} how
 * @returns {Laid}
 */
export function packed(boxes, arcs, { budget, nest, aspect, lay }) {
  const parts = blocks(nest, boxes.length, arcs);
  const laid = parts.map((block) => {
    const { boxes: some, arcs: wired, nest: inner } = part(block, { boxes, arcs, nest });
    return lay(some, wired, budget, inner);
  });
  const at = shelves(laid, aspect);
  const x = boxes.map(() => 0);
  const y = boxes.map(() => 0);
  /** @type {(Point[] | null)[]} */
  const routes = arcs.map((arc) => (arc.short === true ? null : []));
  /** @type {Point[][]} */
  const passed = arcs.map(() => []);
  /** @type {(Bounds | null)[]} */
  const frames = nest.parent.map(() => null);
  const rows = /** @type {number[][]} */ ([]);
  for (const [index, block] of parts.entries()) {
    const [one, by] = [cell(laid, index), cell(at, index)];
    for (const [local, node] of block.nodes.entries()) {
      x[node] = cell(one.x, local) + by.x;
      y[node] = cell(one.y, local) + by.y;
    }
    const moving = (/** @type {Point[]} */ points) =>
      points.map(([px, py]) => /** @type {Point} */ ([px + by.x, py + by.y]));
    for (const [local, arc] of block.arcs.entries()) {
      const route = cell(one.routes, local);
      routes[arc] = route === null ? null : moving(route);
      passed[arc] = moving(cell(one.passes, local));
    }
    for (const [local, group] of block.groups.entries()) {
      frames[group] = moved(cell(one.frames, local), by);
    }
    rows.push(
      ...one.rows.map((row) => row.filter((node) => node < block.nodes.length).map((node) => cell(block.nodes, node))),
    );
  }
  return {
    x,
    y,
    routes,
    passes: passed,
    width: Math.max(...laid.map((one, index) => one.width + cell(at, index).x)),
    height: Math.max(...laid.map((one, index) => one.height + cell(at, index).y)),
    crossings: laid.reduce((sum, one) => sum + one.crossings, 0),
    sweeps: Math.max(...laid.map((one) => one.sweeps)),
    rows,
    frames,
  };
}
