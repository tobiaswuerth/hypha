import { cell } from './cells.js';

/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {{ parent: number[], of: number[] }} Nest */
/** @typedef {{ of: number[], parent: number[], side: number[] }} Tree */
/** @typedef {{ top: number, bottom: number }} Span */
/** @typedef {{ nodes: number[], side: number, group: number }} Chain */

export const ROOT = -1;
export const LEFT = -1;
export const RIGHT = 1;
/** @type {Nest} */
export const NO_NEST = { parent: [], of: [] };
/** @type {WeakMap<number[], Map<number, number[]>>} */
const known = new WeakMap();

/**
 * @param {number[]} parent
 * @param {number} group
 * @returns {number[]}
 */
export function ancestry(parent, group) {
  const kept = known.get(parent) ?? new Map();
  known.set(parent, kept);
  const found = kept.get(group);
  if (found !== undefined) {
    return found;
  }
  const chain = /** @type {number[]} */ ([]);
  for (let at = group; at !== ROOT && !chain.includes(at); at = cell(parent, at)) {
    chain.push(at);
  }
  kept.set(group, chain);
  return chain;
}

/**
 * @param {number[]} list
 * @param {number} item
 */
function before(list, item) {
  const at = list.indexOf(item);
  return list.slice(0, at === -1 ? list.length : at);
}

/**
 * @param {Nest} nest
 * @param {number[]} rowOf
 * @param {number} count
 * @returns {Span[]}
 */
export function spans(nest, rowOf, count) {
  const found = nest.parent.map(() => ({ top: Number.POSITIVE_INFINITY, bottom: Number.NEGATIVE_INFINITY }));
  for (let node = 0; node < count; node += 1) {
    const row = cell(rowOf, node);
    for (const group of ancestry(nest.parent, nest.of[node] ?? ROOT)) {
      const span = cell(found, group);
      span.top = Math.min(span.top, row);
      span.bottom = Math.max(span.bottom, row);
    }
  }
  return found;
}

/**
 * @param {number[]} parent
 * @param {number[]} of
 * @param {Span[]} reach
 * @param {Arc} arc
 * @returns {(row: number) => number}
 */
export function passage(parent, of, reach, arc) {
  const up = ancestry(parent, cell(of, arc.from));
  const down = ancestry(parent, cell(of, arc.to));
  const common = up.find((group) => down.includes(group)) ?? ROOT;
  const leaving = before(up, common);
  const entering = before(down, common).reverse();
  return (row) => {
    const still = leaving.find((group) => cell(reach, group).bottom >= row);
    let chosen = still ?? common;
    for (const group of still === undefined ? entering : []) {
      if (cell(reach, group).top > row) {
        break;
      }
      chosen = group;
    }
    return chosen;
  };
}

/**
 * @param {Span[]} reach
 * @param {{ rowOf: number[], cells: number[], tree: Tree, width: number }} held
 * @returns {Chain[]}
 */
export function bordered(reach, { rowOf, cells, tree, width }) {
  const chains = /** @type {Chain[]} */ ([]);
  for (const [group, span] of reach.entries()) {
    for (const side of span.top <= span.bottom ? [LEFT, RIGHT] : []) {
      const nodes = /** @type {number[]} */ ([]);
      for (let row = span.top; row <= span.bottom; row += 1) {
        const node = cells.length;
        cells[node] = width;
        rowOf[node] = row;
        tree.of[node] = group;
        tree.side[node] = side;
        nodes.push(node);
      }
      chains.push({ nodes, side, group });
    }
  }
  return chains;
}

/**
 * @param {Span[]} reach
 * @param {number[]} parent
 * @param {'top' | 'bottom'} edge
 * @returns {number[]}
 */
export function levels(reach, parent, edge) {
  const depth = reach.map((_, group) => ancestry(parent, group).length);
  const deepest = [...reach.keys()].sort((one, other) => cell(depth, other) - cell(depth, one) || one - other);
  const level = reach.map(() => 1);
  for (const group of deepest) {
    const above = cell(parent, group);
    if (above !== ROOT && cell(reach, above)[edge] === cell(reach, group)[edge]) {
      level[above] = Math.max(cell(level, above), cell(level, group) + 1);
    }
  }
  return level;
}
