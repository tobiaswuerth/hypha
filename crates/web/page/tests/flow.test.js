import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart, room } from '../graph.js';
import { like, sample } from './fake.js';

/** @typedef {import('../graph.js').Chart} Chart */
/** @typedef {import('../graph.js').Spot} Spot */
/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const ACROSS = 5;
const GOAL = 'g-z88t';
const HALF_BOX = { task: [84, 23], note: [13, 13], target: [30, 30], start: [24, 24] };
const LABEL = { wide: 85, high: 8, below: 46 };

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
  const at = new Map(made.spots.map((spot) => [spot.key, [spot.x, spot.y]]));
  assert.deepEqual(at.get('start:g-z88t'), [185, 50]);
  assert.deepEqual(at.get('t-0000'), [185, 154]);
  assert.deepEqual(at.get('t-0001'), [90, 258]);
  assert.deepEqual(at.get('t-0003'), [280, 258]);
  assert.deepEqual(at.get('t-0002'), [185, 362]);
  assert.deepEqual(at.get('g-z88t'), [185, 466]);
  assert.deepEqual([made.width, made.height], [370, 536]);
});

test('a layer wider than the room wraps into rows, each further row staggered by half a column', () => {
  const made = drawn(plan(5, []), 2);
  assert.deepEqual(
    tasksOf(made).map((spot) => [spot.x, spot.y]),
    [
      [90, 154],
      [280, 154],
      [185, 258],
      [375, 258],
      [185, 362],
    ],
  );
  assert.equal(made.width, 465);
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
  const slots = ['t-0003', 't-0004', 't-0005'].map((key) => xs.get(key) ?? 0).sort((one, other) => one - other);
  const creation = new Map([...xs, ['t-0003', slots[0] ?? 0], ['t-0004', slots[1] ?? 0], ['t-0005', slots[2] ?? 0]]);
  assert.equal(crossings(creation, blocks), 3);
  assert.equal(crossings(xs, blocks), 0);
});

test('tasks that block each other in a loop are all placed', () => {
  const made = drawn(
    plan(3, [
      [0, 1],
      [1, 0],
    ]),
  );
  assert.equal(tasksOf(made).length, 3);
});

test('no two spots of a plan of twelve tasks, with blocks and notes, overlap', () => {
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
  assert.equal(made.spots.length, 1 + 12 + 1 + 30);
  assert.ok(made.height > Math.max(...made.spots.map((spot) => spot.y)));
});
