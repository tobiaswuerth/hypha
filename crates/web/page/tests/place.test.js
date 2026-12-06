import assert from 'node:assert/strict';
import { test } from 'node:test';
import { placed, PULLS } from '../place.js';

const OPEN = { bound: [], least: [] };

/**
 * @param {number[][]} rows
 * @param {{ from: number, to: number, weight: number }[]} links
 * @param {number[]} cells
 * @param {number[][]} chains
 */
function put(rows, links, cells, chains) {
  return placed({ rows, arcs: links, cells, chains, fence: OPEN }, Number(PULLS[0]));
}

/**
 * @param {[number, number][]} pairs
 * @param {number} weight
 */
function arcs(pairs, weight = 1) {
  return pairs.map(([from, to]) => ({ from, to, weight }));
}

test('a child stands under its only parent, and a parent in the middle of its children', () => {
  const lone = put([[0], [1]], arcs([[0, 1]]), [190, 190], []);
  assert.equal(lone[0], lone[1]);
  const x = put(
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
  const x = put(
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
  const x = put([[0, 1], []], arcs([]), [190, 190], []);
  assert.deepEqual(x, [-95, 95]);
});

test('the dummy points of one long arc stand on one line when there is room, and stay put when there is none', () => {
  const free = put(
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
  const tight = put(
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

test('a stronger pull to the middle brings the nodes of a plan closer together, and never overlaps them', () => {
  const rows = [
    [0, 1, 2],
    [3, 4, 5],
  ];
  const links = arcs(
    [
      [0, 5],
      [2, 3],
    ],
    2,
  );
  const cells = [190, 190, 190, 190, 190, 190];
  const loose = placed({ rows, arcs: links, cells, chains: [], fence: OPEN }, Number(PULLS[0]));
  const tight = placed({ rows, arcs: links, cells, chains: [], fence: OPEN }, Number(PULLS.at(-1)));
  const span = (/** @type {number[]} */ x) => Math.max(...x) - Math.min(...x);
  assert.ok(span(tight) <= span(loose));
  assert.ok(Number(tight[1]) - Number(tight[0]) >= 190);
});

test('every place is a whole number, and the same input gives the same places', () => {
  const rows = [
    [0, 1, 2],
    [3, 4],
  ];
  const cells = [190, 48, 190, 190, 48];
  const first = put(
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
    put(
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
