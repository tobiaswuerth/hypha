import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart, room } from '../graph.js';
import { like, sample } from './fake.js';

/** @typedef {import('../graph.js').Chart} Chart */
/** @typedef {import('../shapes.js').Spot} Spot */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const ACROSS = 5;
const GOAL = 'g-z88t';
const HALF_BOX = { task: [84, 30], note: [17, 17], target: [30, 30], start: [24, 24] };
const LABEL = { wide: 85, high: 8, below: 46 };
const COUNT = /×(?<count>\d+)$/u;

/** @param {string} id */
function found(id) {
  const one = sample.nodes.find((each) => each.id === id);
  if (one === undefined) {
    throw new Error(`no node ${id} in the sample`);
  }
  return one;
}

/**
 * @param {number} count
 * @param {[number, number][]} blocks
 * @param {number} notes
 * @returns {Snapshot}
 */
function plan(count, blocks, notes = 0) {
  const ids = Array.from({ length: count }, (_, at) => `t-${String(at).padStart(4, '0')}`);
  const tasks = ids.map((id, at) => ({ ...found('t-wy7d'), id, title: `Task ${at}`, createdSeq: 100 + at }));
  const owners = [...ids, GOAL];
  const findings = Array.from({ length: notes }, (_, at) => ({
    ...found('f-z88t'),
    id: `f-${String(at).padStart(4, '0')}`,
    createdSeq: 300 + at,
  }));
  const links = [
    ...ids.map((source) => ({ source, relation: 'part_of', target: GOAL, label: '' })),
    ...blocks.map(([from, to]) => ({ source: ids[from] ?? '', relation: 'blocks', target: ids[to] ?? '', label: '' })),
    ...findings.map((one, at) => ({
      source: one.id,
      relation: 'derived_from',
      target: owners[at % owners.length] ?? '',
      label: '',
    })),
  ];
  return like({ nodes: [found(GOAL), ...tasks, ...findings], links, blocked: [] });
}

/**
 * @param {Snapshot} snapshot
 * @param {number} across
 * @returns {Chart}
 */
function drawn(snapshot, across = ACROSS) {
  return chart(snapshot, found(GOAL), {}, across);
}

/** @param {Chart} made */
function tasksOf(made) {
  return made.spots.filter((spot) => spot.shape === 'task');
}

/**
 * @param {Map<string, number>} xs
 * @param {[number, number][]} blocks
 */
function crossings(xs, blocks) {
  const wire = (/** @type {[number, number]} */ [from, to]) => [
    xs.get(`t-${String(from).padStart(4, '0')}`) ?? 0,
    xs.get(`t-${String(to).padStart(4, '0')}`) ?? 0,
  ];
  const lines = blocks.map(wire);
  return lines
    .flatMap((one, at) => lines.slice(at + 1).map((other) => [one, other]))
    .filter(
      ([one = [0, 0], other = [0, 0]]) => ((one[0] ?? 0) - (other[0] ?? 0)) * ((one[1] ?? 0) - (other[1] ?? 0)) < 0,
    ).length;
}

/** @param {Spot} spot */
function reach(spot) {
  const [wide = 0, high = 0] = HALF_BOX[/** @type {keyof typeof HALF_BOX} */ (spot.shape)] ?? [];
  return { x: spot.x, y: spot.y, wide, high };
}

test('a plan flows from the start at the top, over its layers as rows, to the target at the bottom', () => {
  const made = drawn(
    plan(4, [
      [0, 1],
      [1, 2],
      [0, 3],
    ]),
  );
  const at = new Map(made.spots.map((spot) => [spot.key, spot]));
  const y = (/** @type {string} */ key) => Number(at.get(key)?.y);
  const x = (/** @type {string} */ key) => Number(at.get(key)?.x);
  assert.equal(y('start:g-z88t'), 50);
  assert.deepEqual([y('t-0000'), y('t-0001'), y('t-0002'), y('g-z88t')], [148, 252, 356, 460]);
  assert.equal(y('t-0003'), y('t-0001'));
  assert.ok(x('t-0000') > Math.min(x('t-0001'), x('t-0003')) && x('t-0000') < Math.max(x('t-0001'), x('t-0003')));
  assert.equal(x('t-0001'), x('t-0002'));
});

test('a layer wider than the room wraps into balanced rows that each fit it', () => {
  const made = drawn(plan(5, []), 2);
  const rows = Map.groupBy(tasksOf(made), (spot) => spot.y);
  assert.deepEqual(
    [...rows.values()].map((row) => row.length),
    [2, 1, 2],
  );
  assert.ok(made.width <= 2 * 190 + 12);
});

test('a room for fewer than two tasks still holds two, and the width of a body says how many fit', () => {
  const rows = new Set(tasksOf(drawn(plan(4, []), 0)).map((spot) => spot.y));
  assert.equal(rows.size, 2);
  assert.deepEqual([0, 500, 1100, 1400].map(room), [2, 2, 5, 6]);
});

test('tasks are ordered by the middle of the tasks that block them, so that fewer wires cross', () => {
  /** @type {[number, number][]} */
  const blocks = [
    [0, 5],
    [1, 4],
    [2, 3],
  ];
  const made = drawn(plan(6, blocks));
  const xs = new Map(tasksOf(made).map((spot) => [spot.key, spot.x]));
  assert.equal(crossings(xs, blocks), 0);
  const creation = new Map([...xs, ['t-0003', 1], ['t-0004', 2], ['t-0005', 3]]);
  assert.equal(crossings(creation, blocks), 3);
});

test('tasks that block each other in a loop are all placed, and both waits are drawn', () => {
  const made = drawn(
    plan(3, [
      [0, 1],
      [1, 0],
    ]),
  );
  assert.equal(tasksOf(made).length, 3);
  assert.deepEqual(
    made.wires.filter((wire) => wire.tone !== 'flow').map((wire) => `${wire.from.key} > ${wire.to.key}`),
    ['t-0000 > t-0001', 't-0001 > t-0000'],
  );
});

test('no two spots of a plan of twelve tasks, with blocks and thirty notes, overlap, and every note is counted', () => {
  const snapshot = plan(
    12,
    [
      [0, 4],
      [1, 4],
      [2, 5],
      [4, 8],
      [5, 8],
      [5, 9],
      [8, 11],
      [9, 11],
      [3, 10],
    ],
    30,
  );
  const made = drawn(snapshot, 3);
  const target = made.spots.filter((spot) => spot.shape === 'target');
  const labels = target.map((spot) => ({ x: spot.x, y: spot.y + LABEL.below, wide: LABEL.wide, high: LABEL.high }));
  const boxes = [...made.spots.map(reach), ...labels];
  const touching = boxes.flatMap((one, at) =>
    boxes
      .slice(at + 1)
      .filter(
        (other) =>
          Math.abs(one.x - other.x) < one.wide + other.wide && Math.abs(one.y - other.y) < one.high + other.high,
      ),
  );
  assert.deepEqual(touching, []);
  const piles = made.spots.filter((spot) => spot.shape === 'note');
  assert.equal(made.spots.length, 1 + 12 + 1 + piles.length);
  const counted = piles.map((spot) => Number(COUNT.exec(spot.label)?.groups?.['count'] ?? 1));
  assert.equal(
    counted.reduce((sum, each) => sum + each, 0),
    30,
  );
  assert.ok(made.height > Math.max(...made.spots.map((spot) => spot.y)));
});
