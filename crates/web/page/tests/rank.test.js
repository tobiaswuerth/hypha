import assert from 'node:assert/strict';
import { test } from 'node:test';
import { meter } from '../cells.js';
import { acyclic, MOST_MOVED, ranks } from '../rank.js';

/**
 * @param {[number, number][]} pairs
 * @param {number} weight
 */
function arcs(pairs, weight = 1) {
  return pairs.map(([from, to]) => ({ from, to, weight }));
}

/**
 * @param {number[]} layer
 * @param {{ from: number, to: number, weight: number }[]} all
 */
function length(layer, all) {
  return all.reduce((sum, arc) => sum + arc.weight * (Number(layer[arc.to]) - Number(layer[arc.from])), 0);
}

test('a chain gets one layer a step, and nothing needs layers', () => {
  assert.deepEqual(
    ranks(
      4,
      arcs([
        [0, 1],
        [1, 2],
        [2, 3],
      ]),
    ),
    [0, 1, 2, 3],
  );
  assert.deepEqual(ranks(0, []), []);
  assert.deepEqual(ranks(2, []), [0, 0]);
});

test('an arc that closes a cycle is the one dropped, and the others stay', () => {
  const loop = arcs([
    [0, 1],
    [1, 2],
    [2, 0],
    [2, 3],
  ]);
  const kept = acyclic(4, loop);
  assert.deepEqual(kept, [loop[0], loop[1], loop[3]]);
  assert.deepEqual(
    acyclic(
      3,
      arcs([
        [0, 1],
        [1, 2],
        [0, 2],
      ]),
    ).length,
    3,
  );
  assert.deepEqual(
    acyclic(
      2,
      arcs([
        [1, 0],
        [0, 1],
      ]),
    ),
    [{ from: 0, to: 1, weight: 1 }],
  );
});

test('a task with no prerequisites stands just above what it feeds, not at the top', () => {
  const all = arcs([
    [0, 1],
    [1, 2],
    [2, 3],
    [3, 4],
    [5, 4],
  ]);
  const layer = ranks(6, all);
  assert.equal(layer[5], 3);
  assert.equal(length(layer, all), 5);
});

test('a node that more arcs leave than enter moves down towards its successors, and one the other way up', () => {
  const all = arcs([
    [0, 1],
    [1, 2],
    [2, 3],
    [3, 4],
    [0, 5],
    [5, 4],
    [6, 5],
  ]);
  const layer = ranks(7, all);
  assert.ok(Number(layer[5]) < Number(layer[4]));
  assert.ok(
    layer.every((each, at) => all.filter((arc) => arc.to === at).every((arc) => Number(layer[arc.from]) < each)),
  );
  const wide = arcs([
    [0, 1],
    [0, 2],
    [0, 3],
    [1, 4],
    [2, 4],
    [3, 4],
    [5, 4],
  ]);
  assert.equal(ranks(6, wide)[5], 1);
});

test('a group of tight nodes moves together when that shortens more arcs than it lengthens', () => {
  const all = arcs([
    [0, 1],
    [1, 2],
    [2, 3],
    [3, 4],
    [4, 5],
    [6, 7],
    [7, 8],
    [6, 9],
    [8, 5],
    [9, 5],
  ]);
  const layer = ranks(10, all);
  assert.equal(length(layer, all), 11);
});

test('a group larger than the most that is moved stays where it is', () => {
  const size = MOST_MOVED + 6;
  const chain = Array.from({ length: size }, (_, at) => /** @type {[number, number]} */ ([at, at + 1]));
  const lead = arcs([...chain, [size + 1, size]]);
  const layer = ranks(size + 2, lead);
  assert.equal(layer[size + 1], size - 1);
});

test('a chain of ten thousand arcs is checked for loops without recursion, in steps that grow with its length', () => {
  const chain = Array.from({ length: 10_000 }, (_, at) => ({ from: at, to: at + 1, weight: 1 }));
  const before = meter.units;
  assert.equal(acyclic(10_001, chain).length, 10_000);
  const once = meter.units - before;
  assert.ok(once > 0 && once <= 4 * 10_001);
  const loop = [...chain.slice(0, 5000), { from: 5000, to: 0, weight: 1 }];
  assert.equal(acyclic(5001, loop).length, 5000);
});
