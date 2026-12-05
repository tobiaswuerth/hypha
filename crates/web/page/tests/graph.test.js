import assert from 'node:assert/strict';
import { test } from 'node:test';
import { brief, chart, columns } from '../graph.js';
import { like, sample } from './fake.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const ACROSS = 5;

/**
 * @param {Snapshot} snapshot
 * @param {string} id
 * @returns {GraphNode}
 */
function node(snapshot, id) {
  const found = snapshot.nodes.find((one) => one.id === id);
  if (found === undefined) {
    throw new Error(`no node ${id} in the snapshot`);
  }
  return found;
}

test('a long title is cut for its label', () => {
  assert.equal(brief('Batch the inserts'), 'Batch the inserts');
  assert.equal(brief('Cut the import time below 2 s'), 'Cut the import time bel…');
});

test('a task stands one column after the last task that blocks it, also around a loop', () => {
  const tasks = ['t-0001', 't-0002', 't-0003', 't-0004'].map((id) => ({ ...node(sample, 't-tdsh'), id }));
  const chain = new Set(['t-0001 t-0002', 't-0002 t-0003', 't-0001 t-0003', 't-9999 t-0004']);
  assert.deepEqual(
    [...columns(tasks, chain)],
    [
      ['t-0001', 1],
      ['t-0002', 2],
      ['t-0003', 3],
      ['t-0004', 1],
    ],
  );
  const loop = new Set(['t-0001 t-0002', 't-0002 t-0001']);
  assert.ok([...columns(tasks, loop).values()].every((column) => column <= tasks.length));
  assert.deepEqual([...columns([], chain)], []);
});

test('the chart runs from the start over the tasks to the target, with what the tasks left beside them', () => {
  const made = chart(sample, node(sample, 'g-z88t'), {}, ACROSS);
  assert.deepEqual(
    made.spots.map((spot) => [spot.key, spot.shape, spot.tone, spot.x, spot.y, spot.label]),
    [
      ['start:g-z88t', 'start', 'flow', 185, 50, 'Start'],
      ['t-wy7d', 'task', 'working', 90, 154, 'Profile the importer'],
      ['t-cvzs', 'task', 'settled', 280, 154, 'Write the benchmark'],
      ['t-z88t', 'task', 'blocked', 185, 258, 'Batch the inserts'],
      ['g-z88t', 'target', 'working', 185, 362, 'Cut the import time bel…'],
      ['q-z88t', 'note', 'working', 90, 208, 'Q'],
      ['f-z88t', 'note', 'working', 280, 208, 'F'],
    ],
  );
  assert.deepEqual(
    made.wires.map((wire) => `${wire.from.key} > ${wire.to.key} ${wire.tone}`),
    [
      'start:g-z88t > t-wy7d flow',
      'start:g-z88t > t-cvzs flow',
      't-wy7d > t-z88t blocked',
      't-wy7d > q-z88t note',
      't-cvzs > f-z88t note',
    ],
  );
  assert.deepEqual([made.width, made.height], [370, 432]);
  const [begin, , , blocked, target, question] = made.spots;
  assert.equal(begin?.id, 'g-z88t');
  assert.equal(begin?.hint, 'Where the project stands\nNo starting point is written.');
  assert.equal(
    blocked?.hint,
    't-z88t · open\nBatch the inserts\nwaits on t-wy7d\nimport\ndone when: the import benchmark passes',
  );
  assert.deepEqual(
    made.spots.filter((spot) => spot.shape === 'task').map((spot) => spot.caption),
    ['running: a', 'in review: 1 finding', 'waits on t-wy7d'],
  );
  assert.equal(
    target?.hint,
    'g-z88t · open\nCut the import time below 2 s\nmet when: a 10k-row import takes under 2 s',
  );
  assert.equal(question?.hint, 'q-z88t · question · open\nWhich database do we target first?');
});

test('a goal without tasks stands apart from its target, and says where it starts', () => {
  const told = like({});
  node(told, 'g-wy7d').body = 'Nothing is written down yet';
  const made = chart(told, node(told, 'g-wy7d'), {}, ACROSS);
  assert.deepEqual(
    made.spots.map((spot) => [spot.key, spot.x, spot.y]),
    [
      ['start:g-wy7d', 90, 50],
      ['g-wy7d', 90, 154],
    ],
  );
  assert.deepEqual(
    made.wires.map((wire) => `${wire.from.key} > ${wire.to.key} ${wire.tone}`),
    [],
  );
  assert.equal(made.spots[0]?.hint, 'Where the project stands\nNothing is written down yet');
  assert.deepEqual([made.width, made.height], [180, 224]);
});

test('a node that was moved stays where it was put, and a settled task frees the one after it', () => {
  const settled = like({ blocked: [] });
  node(settled, 't-wy7d').status = 'done';
  node(settled, 't-wy7d').claim = null;
  settled.states['t-wy7d'] = { name: 'done', ids: [], by: '', count: 0 };
  settled.states['t-z88t'] = { name: 'ready', ids: [], by: '', count: 0 };
  settled.links.push({ source: 't-z88t', relation: 'relates', target: 'd-z88t', label: '' });
  const places = {
    't-wy7d': /** @type {[number, number]} */ ([10, 20]),
    'f-z88t': /** @type {[number, number]} */ ([7, 8]),
  };
  const made = chart(settled, node(settled, 'g-z88t'), places, ACROSS);
  const at = new Map(made.spots.map((spot) => [spot.key, [spot.x, spot.y, spot.tone]]));
  assert.deepEqual(at.get('t-wy7d'), [10, 20, 'settled']);
  assert.deepEqual(at.get('q-z88t'), [10, 74, 'working']);
  assert.deepEqual(at.get('f-z88t'), [7, 8, 'working']);
  assert.deepEqual(at.get('d-z88t'), [185, 312, 'ready']);
  assert.deepEqual(at.get('t-z88t'), [185, 258, 'ready']);
  assert.ok(
    made.wires.some((wire) => wire.from.key === 't-wy7d' && wire.to.key === 't-z88t' && wire.tone === 'settled'),
  );
});

/**
 * @param {Snapshot} snapshot
 * @param {string} goal
 * @returns {string[]}
 */
function intoTarget(snapshot, goal) {
  const made = chart(snapshot, node(snapshot, goal), {}, ACROSS);
  return made.wires.filter((wire) => wire.to.key === goal).map((wire) => wire.from.key);
}

test('an open goal floats: no wire runs into its target, whatever its tasks have done', () => {
  const open = like({});
  for (const task of ['t-wy7d', 't-cvzs', 't-z88t']) {
    node(open, task).status = 'done';
  }
  assert.deepEqual(intoTarget(open, 'g-z88t'), []);
});

test('a met goal takes a wire only from the done tasks that no done task follows from', () => {
  const met = like({});
  node(met, 'g-z88t').status = 'met';
  for (const task of ['t-wy7d', 't-cvzs', 't-z88t']) {
    node(met, task).status = 'done';
  }
  met.links.push({ source: 't-z88t', relation: 'derived_from', target: 't-wy7d', label: '' });
  assert.deepEqual(intoTarget(met, 'g-z88t'), ['t-cvzs', 't-z88t']);
  node(met, 't-z88t').status = 'open';
  assert.deepEqual(intoTarget(met, 'g-z88t'), ['t-wy7d', 't-cvzs']);
});

test('a met goal without tasks joins its start and its target', () => {
  const met = like({});
  node(met, 'g-wy7d').status = 'met';
  const made = chart(met, node(met, 'g-wy7d'), {}, ACROSS);
  assert.deepEqual(
    made.wires.map((wire) => `${wire.from.key} > ${wire.to.key}`),
    ['start:g-wy7d > g-wy7d'],
  );
});
