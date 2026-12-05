import assert from 'node:assert/strict';
import { test } from 'node:test';
import { placed } from '../place.js';

/**
 * @param {[number, number][]} pairs
 * @param {number} weight
 */
function arcs(pairs, weight = 1) {
  return pairs.map(([from, to]) => ({ from, to, weight }));
}

test('a child stands under its only parent, and a parent in the middle of its children', () => {
  const lone = placed([[0], [1]], arcs([[0, 1]]), [190, 190], []);
  assert.equal(lone[0], lone[1]);
  const x = placed(
    [[0], [1, 2]],
    arcs([
      [0, 1],
      [0, 2],
    ]),
    [190, 190, 190],
    [],
  );
  assert.equal(Number(x[0]) * 2, Number(x[1]) + Number(x[2]));
  assert.equal(Number(x[2]) - Number(x[1]), 190);
});

test('two nodes of a row never come closer than their cells, whatever pulls them together', () => {
  const x = placed(
    [[0, 1], [2]],
    arcs(
      [
        [0, 2],
        [1, 2],
      ],
      8,
    ),
    [190, 48, 190],
    [],
  );
  assert.ok(Number(x[1]) - Number(x[0]) >= 119);
});

test('a node with no arcs stays where the row packs it, and an empty row is no trouble', () => {
  const x = placed([[0, 1], []], arcs([]), [190, 190], []);
  assert.deepEqual(x, [-95, 95]);
});

test('the dummy points of one long arc stand on one line when there is room, and stay put when there is none', () => {
  const free = placed(
    [[0], [1, 2], [3, 4], [5]],
    arcs([
      [0, 1],
      [1, 3],
      [3, 5],
      [0, 2],
      [2, 4],
      [4, 5],
    ]),
    [190, 10, 190, 10, 190, 190],
    [[1, 3]],
  );
  assert.equal(free[1], free[3]);
  const tight = placed(
    [
      [0, 1],
      [2, 3],
    ],
    arcs(
      [
        [0, 3],
        [1, 2],
      ],
      8,
    ),
    [190, 10, 10, 190],
    [[1, 2]],
  );
  assert.ok(Number(tight[1]) - Number(tight[0]) >= 100);
  assert.ok(Number(tight[3]) - Number(tight[2]) >= 100);
  assert.notEqual(tight[1], tight[2]);
});

test('every place is a whole number, and the same input gives the same places', () => {
  const rows = [
    [0, 1, 2],
    [3, 4],
  ];
  const cells = [190, 48, 190, 190, 48];
  const first = placed(
    rows,
    arcs([
      [0, 3],
      [1, 3],
      [2, 4],
    ]),
    cells,
    [],
  );
  assert.ok(first.every(Number.isInteger));
  assert.deepEqual(
    placed(
      rows,
      arcs([
        [0, 3],
        [1, 3],
        [2, 4],
      ]),
      cells,
      [],
    ),
    first,
  );
});
