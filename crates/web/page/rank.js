import { around, cell, meter } from './cells.js';

/** @typedef {import('./cells.js').Arc} Arc */

export const MOST_MOVED = 24;

/**
 * @param {number} count
 * @param {Arc[]} arcs
 * @returns {Arc[]}
 */
export function acyclic(count, arcs) {
  const { out } = around(count, arcs);
  const state = new Array(count).fill(0);
  const closing = new Set();
  const walk = (/** @type {number} */ first) => {
    /** @type {[number, number][]} */
    const path = [[first, 0]];
    state[first] = 1;
    while (path.length > 0) {
      const top = cell(path, path.length - 1);
      const arc = cell(out, top[0])[top[1]];
      meter.units += 1;
      if (arc === undefined) {
        state[top[0]] = 2;
        path.pop();
      } else {
        top[1] += 1;
        if (state[arc.to] === 1) {
          closing.add(arc);
        } else if (state[arc.to] === 0) {
          state[arc.to] = 1;
          path.push([arc.to, 0]);
        }
      }
    }
  };
  for (let first = 0; first < count; first += 1) {
    if (state[first] === 0) {
      walk(first);
    }
  }
  return arcs.filter((arc) => !closing.has(arc));
}
/**
 * @param {number} count
 * @param {Arc[]} arcs
 * @returns {number[]}
 */
function deepest(count, arcs) {
  const { into, out } = around(count, arcs);
  const waiting = into.map((arcsInto) => arcsInto.length);
  const layer = new Array(count).fill(0);
  const queue = [...waiting.keys()].filter((node) => cell(waiting, node) === 0);
  for (const node of queue) {
    for (const arc of cell(out, node)) {
      layer[arc.to] = Math.max(cell(layer, arc.to), cell(layer, node) + 1);
      waiting[arc.to] = cell(waiting, arc.to) - 1;
      if (cell(waiting, arc.to) === 0) {
        queue.push(arc.to);
      }
    }
  }
  return layer;
}

/**
 * @param {number[]} layer
 * @param {Arc[][]} near
 * @param {number} node
 * @param {number} step
 * @returns {Set<number>}
 */
function cluster(layer, near, node, step) {
  const members = new Set([node]);
  for (const member of members) {
    for (const arc of cell(near, member)) {
      const other = step > 0 ? arc.to : arc.from;
      if (cell(layer, other) === cell(layer, member) + step) {
        members.add(other);
      }
    }
    if (members.size > MOST_MOVED) {
      return new Set();
    }
  }
  return members;
}

/**
 * @param {{ into: Arc[][], out: Arc[][] }} around
 * @param {Set<number>} members
 * @param {number} step
 */
function change({ into, out }, members, step) {
  let total = 0;
  for (const member of members) {
    for (const arc of cell(out, member)) {
      total -= members.has(arc.to) ? 0 : step * arc.weight;
    }
    for (const arc of cell(into, member)) {
      total += members.has(arc.from) ? 0 : step * arc.weight;
    }
  }
  return total;
}

/**
 * @param {number} count
 * @param {Arc[]} arcs
 * @returns {number[]}
 */
export function ranks(count, arcs) {
  const layer = deepest(count, arcs);
  const near = around(count, arcs);
  const moves = /** @type {[number, Arc[][]][]} */ ([
    [1, near.out],
    [-1, near.into],
  ]);
  const queue = [...layer.keys()];
  const queued = new Set(queue);
  for (const node of queue) {
    queued.delete(node);
    for (const [step, side] of moves) {
      const members = cluster(layer, side, node, step);
      if (change(near, members, step) < 0) {
        for (const member of members) {
          layer[member] = cell(layer, member) + step;
          const touching = [
            ...cell(near.out, member).map((arc) => arc.to),
            ...cell(near.into, member).map((arc) => arc.from),
          ];
          for (const other of [member, ...touching].filter((each) => !queued.has(each))) {
            queued.add(other);
            queue.push(other);
          }
        }
      }
    }
  }
  const top = Math.min(...layer);
  return layer.map((each) => each - top);
}
