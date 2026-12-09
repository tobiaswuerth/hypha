import assert from 'node:assert/strict';
import { test } from 'node:test';
import { passes } from '../dummies.js';

const TASK = 190;

/**
 * @param {[number, number, number][][]} rows
 * @returns {number[]}
 */
function through(rows) {
  const flat = rows.flat();
  const cells = flat.map(([, , wide]) => wide);
  const x = flat.map(([, at]) => at);
  const ids = rows.map((row) => row.map(([node]) => node));
  const rowOf = flat.map(([node]) => ids.findIndex((row) => row.includes(node)));
  const [first, last] = [0, flat.length - 1];
  const [found = []] = passes([{ from: first, to: last, weight: 1 }], { rows: ids, rowOf, cells, x, plan: [[]] });
  return found;
}

test('a long wire with no dummy points passes the seam between two touching boxes when that is its straight line', () => {
  const rows = [
    [[0, 0, TASK]],
    [
      [1, -95, TASK],
      [2, 95, TASK],
    ],
    [
      [3, -95, TASK],
      [4, 95, TASK],
    ],
    [[5, 0, TASK]],
  ];
  assert.deepEqual(through(/** @type {[number, number, number][][]} */ (rows)), [0, 0]);
});

test('a long wire passes beside the last box of a row when its ends stand beyond it', () => {
  const rows = [[[0, 500, TASK]], [[1, 0, TASK]], [[2, 500, TASK]]];
  assert.deepEqual(through(/** @type {[number, number, number][][]} */ (rows)), [500]);
});

test('a long wire stands on one line in the gap that every row leaves nearest the middle of its ends', () => {
  const rows = [[[0, 0, TASK]], [[1, 0, TASK]], [[2, 200, TASK]], [[3, 200, TASK]]];
  assert.deepEqual(through(/** @type {[number, number, number][][]} */ (rows)), [100, 100]);
});

test('a long wire takes a common line at one of its ends, and not when the line lies outside them', () => {
  const at = [[[0, 0, TASK]], [[1, 195, 390]], [[2, 100, TASK]], [[3, 200, TASK]]];
  assert.deepEqual(through(/** @type {[number, number, number][][]} */ (at)), [0, 0]);
  const apart = [[[0, 0, TASK]], [[1, 0, TASK]], [[2, 30, TASK]], [[3, 60, TASK]]];
  assert.deepEqual(through(/** @type {[number, number, number][][]} */ (apart)), [95, 125]);
});

test('a long wire takes a common line that is only a seam wide, though one row has a nearer gap of its own', () => {
  const rows = [
    [[0, 0, TASK]],
    [
      [1, -45, TASK],
      [2, 145, TASK],
    ],
    [
      [3, -45, TASK],
      [4, 90, 80],
      [5, 235, TASK],
    ],
    [[6, 200, TASK]],
  ];
  assert.deepEqual(through(/** @type {[number, number, number][][]} */ (rows)), [50, 50]);
});

test('a long wire takes the common line at its larger end, and of two gaps as near as each other the left one', () => {
  const larger = [[[0, 0, TASK]], [[1, -195, 390]], [[2, -100, TASK]], [[3, -200, TASK]]];
  assert.deepEqual(through(/** @type {[number, number, number][][]} */ (larger)), [0, 0]);
  const even = [[[0, 0, TASK]], [[1, 0, TASK]], [[2, 0, TASK]]];
  assert.deepEqual(through(/** @type {[number, number, number][][]} */ (even)), [-95]);
});

test('a short arc, an arc between neighbouring rows and an arc with dummy points get no passes', () => {
  const cells = [TASK, TASK, TASK];
  const x = [0, 0, 0];
  const rows = [[0], [1], [2]];
  const rowOf = [0, 1, 2];
  const arcs = [
    { from: 0, to: 2, weight: 1 },
    { from: 0, to: 1, weight: 1 },
    { from: 0, to: 2, weight: 1 },
  ];
  assert.deepEqual(passes(arcs, { rows, rowOf, cells, x, plan: [null, [], [9]] }), [[], [], []]);
});
