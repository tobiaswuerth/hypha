import assert from 'node:assert/strict';
import { test } from 'node:test';
import { crossings, median, MOST_SWEEPS, ordered, transposed } from '../order.js';

/**
 * @param {[number, number][]} pairs
 * @returns {{ from: number, to: number, weight: number }[]}
 */
function arcs(pairs) {
  return pairs.map(([from, to]) => ({ from, to, weight: 1 }));
}

/** @param {number} count */
function flat(count) {
  return { of: Array(count).fill(-1), parent: [], side: Array(count).fill(0) };
}

const FREE = () => true;

/**
 * @param {number} count
 * @param {[number, number][]} pairs
 */
function below(count, pairs) {
  const list = Array.from({ length: count }, () => /** @type {number[]} */ ([]));
  for (const [from, to] of pairs) {
    list[from]?.push(to);
  }
  return list;
}

test('the median of the places of the neighbours is the middle one, the mean of two, or weighted towards the tighter side', () => {
  assert.equal(median([]), -1);
  assert.equal(median([4]), 4);
  assert.equal(median([1, 2, 9]), 2);
  assert.equal(median([2, 6]), 4);
  assert.equal(median([0, 4, 5, 9]), 4.5);
  assert.equal(median([0, 1, 5, 10]).toFixed(2), '1.67');
  assert.equal(median([3, 3, 3, 3]), 3);
});

test('two neighbours that stand the wrong way round are swapped by a transposition, and right ones are not', () => {
  const above = [[], [], [0], [1]];
  const lower = [[2], [3], [], []];
  assert.equal(
    crossings(
      transposed(
        [
          [0, 1],
          [3, 2],
        ],
        above,
        lower,
        { limit: Number.POSITIVE_INFINITY, free: FREE },
      ),
      lower,
    ),
    0,
  );
  assert.deepEqual(
    transposed(
      [
        [0, 1],
        [2, 3],
      ],
      above,
      lower,
      { limit: Number.POSITIVE_INFINITY, free: FREE },
    ),
    [
      [0, 1],
      [2, 3],
    ],
  );
});

test('crossings counts each pair of arcs between two rows that swap places, and not arcs that share an end', () => {
  const pairs = /** @type {[number, number][]} */ ([
    [0, 4],
    [1, 3],
    [2, 3],
    [2, 5],
  ]);
  assert.equal(
    crossings(
      [
        [0, 1, 2],
        [3, 4, 5],
      ],
      below(6, pairs),
    ),
    2,
  );
  assert.equal(
    crossings(
      [
        [0, 1, 2],
        [4, 3, 5],
      ],
      below(6, pairs),
    ),
    0,
  );
  assert.equal(crossings([[0]], below(1, [])), 0);
});

test('the sweeps untangle a reversed pair of rows, within the most sweeps', () => {
  const pairs = /** @type {[number, number][]} */ ([
    [0, 5],
    [1, 4],
    [2, 3],
  ]);
  const done = ordered(
    [
      [0, 1, 2],
      [3, 4, 5],
    ],
    arcs(pairs),
    6,
    flat(6),
  );
  assert.equal(done.crossings, 0);
  assert.deepEqual(done.rows, [
    [0, 1, 2],
    [5, 4, 3],
  ]);
  assert.ok(done.sweeps >= 1 && done.sweeps <= MOST_SWEEPS);
});

test('rows without a crossing are left alone and no sweep is spent', () => {
  const rows = [
    [0, 1],
    [2, 3],
  ];
  const done = ordered(
    rows,
    arcs([
      [0, 2],
      [1, 3],
    ]),
    4,
    flat(4),
  );
  assert.deepEqual([done.rows, done.crossings, done.sweeps], [rows, 0, 0]);
});

test('a node without neighbours keeps its place while the others are ordered around it', () => {
  const pairs = /** @type {[number, number][]} */ ([
    [0, 4],
    [1, 3],
  ]);
  const done = ordered(
    [
      [0, 1],
      [3, 5, 4],
    ],
    arcs(pairs),
    6,
    flat(6),
  );
  assert.deepEqual(done.rows[1], [4, 5, 3]);
});

test('the sweeps stop after the most sweeps on a graph that cannot be untangled', () => {
  const pairs = /** @type {[number, number][]} */ (
    [0, 1, 2, 3].flatMap((from) => [4, 5, 6, 7].map((to) => [from, to]))
  );
  const done = ordered(
    [
      [0, 1, 2, 3],
      [4, 5, 6, 7],
    ],
    arcs(pairs),
    8,
    flat(8),
  );
  assert.ok(done.sweeps <= MOST_SWEEPS);
  assert.equal(done.crossings, 36);
});

test('three rows are swept down and then up, so that the middle row follows both its neighbours', () => {
  const pairs = /** @type {[number, number][]} */ ([
    [0, 3],
    [1, 4],
    [3, 7],
    [4, 6],
  ]);
  const done = ordered(
    [
      [0, 1],
      [3, 4],
      [6, 7],
    ],
    arcs(pairs),
    8,
    flat(8),
  );
  assert.equal(done.crossings, 0);
});
