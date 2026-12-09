import assert from 'node:assert/strict';
import { test } from 'node:test';
import { placed, PULLS } from '../place.js';

const OPEN = { bound: [], least: [] };

/**
 * @param {number[][]} rows
 * @param {{ from: number, to: number, weight: number }[]} links
 * @param {number[]} cells
 * @param {import('../place.js').Course[]} courses
 */
function put(rows, links, cells, courses) {
  return placed({ rows, arcs: links, cells, courses, fence: OPEN }, Number(PULLS[0]));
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

test('the dummy points of one long arc stand on one line when there is room, and each as near it as its row lets it when there is none', () => {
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
    [{ from: 0, to: 5, middle: [1, 3] }],
  );
  assert.equal(free[1], free[3]);
  assert.ok(free.every(Number.isInteger));
  const tight = put(
    [[4], [0, 1], [2, 3], [5]],
    [
      ...arcs([
        [4, 1],
        [1, 2],
        [2, 5],
      ]),
      ...arcs([[0, 3]], 8),
    ],
    [190, 10, 10, 190, 190, 190],
    [{ from: 4, to: 5, middle: [1, 2] }],
  );
  assert.ok(Number(tight[1]) - Number(tight[0]) >= 100);
  assert.ok(Number(tight[3]) - Number(tight[2]) >= 100);
  assert.notEqual(tight[1], tight[2]);
});

test('a strong pull to the middle moves the boxes, while the point of a wire stays on the line between its ends', () => {
  const x = placed(
    {
      rows: [[0, 1], [2], [3, 4]],
      arcs: arcs(
        [
          [1, 2],
          [2, 4],
          [0, 3],
        ],
        2,
      ),
      cells: [190, 190, 10, 190, 190],
      courses: [{ from: 1, to: 4, middle: [2] }],
      fence: OPEN,
    },
    Number(PULLS.at(-1)),
  );
  assert.equal(x[1], x[4]);
  assert.equal(x[2], x[1]);
});
test('the point of a wire stands at the middle of its ends when its row has room, a whole number also between two', () => {
  const x = put(
    [[0, 1], [2], [3]],
    [
      ...arcs(
        [
          [0, 2],
          [2, 3],
        ],
        2,
      ),
      ...arcs([[1, 3]], 8),
    ],
    [190, 193, 10, 190],
    [{ from: 0, to: 3, middle: [2] }],
  );
  assert.equal(Math.abs(Number(x[0]) + Number(x[3])) % 2, 1);
  assert.equal(x[2], Math.round((Number(x[0]) + Number(x[3])) / 2));
  assert.ok(x.every(Number.isInteger));
});

test('the point of a wire keeps half of both cells away from a box beside it, also when that half is not whole', () => {
  const x = put(
    [[0], [1, 2, 4], [3]],
    [
      ...arcs(
        [
          [0, 1],
          [1, 3],
        ],
        2,
      ),
      ...arcs(
        [
          [0, 4],
          [4, 3],
        ],
        8,
      ),
    ],
    [190, 10, 191, 190, 190],
    [{ from: 0, to: 3, middle: [1] }],
  );
  assert.ok(Number(x[0]) > Number(x[2]), `${x[0]} right of ${x[2]}`);
  assert.equal(Number(x[2]) - Number(x[1]), 101);
  assert.ok(x.every(Number.isInteger));
});
test('a long wire that a box pushes aside in one row stands aside in every row, on one line, not back and forth', () => {
  const x = put(
    [[0], [1], [3, 2], [4], [5]],
    [
      ...arcs(
        [
          [0, 1],
          [1, 2],
          [2, 4],
          [4, 5],
        ],
        2,
      ),
      ...arcs(
        [
          [0, 3],
          [3, 5],
        ],
        8,
      ),
    ],
    [190, 10, 10, 190, 10, 190],
    [{ from: 0, to: 5, middle: [1, 2, 4] }],
  );
  assert.ok(Number(x[2]) - Number(x[3]) >= 100);
  assert.deepEqual([x[1], x[4]], [x[2], x[2]]);
});

test('a long wire held to one place in one row by the boxes on both sides stands there in every row', () => {
  const x = put(
    [[0], [1], [3, 2, 4], [5]],
    [
      ...arcs(
        [
          [0, 1],
          [1, 2],
          [2, 5],
        ],
        2,
      ),
      ...arcs([[2, 3]], 8),
      ...arcs([[0, 4]], 1),
    ],
    [190, 10, 10, 190, 190, 190],
    [{ from: 0, to: 5, middle: [1, 2] }],
  );
  assert.equal(Number(x[2]) - Number(x[3]), 100);
  assert.equal(Number(x[4]) - Number(x[2]), 100);
  assert.notEqual(x[2], Math.round((Number(x[0]) + Number(x[5])) / 2));
  assert.equal(x[1], x[2]);
});

test('a long wire that no one place suits in every row passes each row as near the middle of its ends as it can', () => {
  const x = put(
    [[0], [1, 2, 3], [5, 4], [6]],
    [
      ...arcs(
        [
          [0, 1],
          [1, 4],
          [4, 6],
        ],
        2,
      ),
      ...arcs(
        [
          [0, 2],
          [0, 3],
        ],
        8,
      ),
      ...arcs([[6, 5]], 1),
    ],
    [190, 10, 190, 190, 10, 190, 190],
    [{ from: 0, to: 6, middle: [1, 4] }],
  );
  assert.equal(Number(x[2]) - Number(x[1]), 100);
  assert.ok(Number(x[5]) + 100 > Number(x[2]) - 100);
  assert.equal(x[4], Math.round((Number(x[0]) + Number(x[6])) / 2));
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
  const loose = placed({ rows, arcs: links, cells, courses: [], fence: OPEN }, Number(PULLS[0]));
  const tight = placed({ rows, arcs: links, cells, courses: [], fence: OPEN }, Number(PULLS.at(-1)));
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
