import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { brief } from '../shapes.js';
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

test('the chart runs from the start over the tasks to the target, with what the tasks left below them', () => {
  const made = chart(sample, node(sample, 'g-z88t'), {}, ACROSS);
  assert.deepEqual(
    made.spots.map((spot) => [spot.key, spot.shape, spot.tone, spot.x, spot.y, spot.label]),
    [
      ['start:g-z88t', 'start', 'flow', 209, 50, 'Start'],
      ['t-z88t', 'task', 'waiting', 90, 252, 'Batch the inserts'],
      ['t-wy7d', 'task', 'working', 114, 148, 'Profile the importer'],
      ['t-cvzs', 'task', 'review', 304, 148, 'Write the benchmark'],
      ['f-z88t', 'note', 'ready', 304, 252, 'F'],
      ['q-z88t', 'note', 'ready', 209, 252, 'Q'],
      ['g-z88t', 'target', 'ready', 197, 356, 'Cut the import time bel…'],
    ],
  );
  assert.deepEqual(
    made.wires.map((wire) => `${wire.from.key} > ${wire.to.key} ${wire.tone}`),
    [
      't-wy7d > t-z88t waiting',
      't-cvzs > f-z88t note',
      't-wy7d > q-z88t note',
      'start:g-z88t > t-wy7d flow',
      'start:g-z88t > t-cvzs flow',
    ],
  );
  assert.deepEqual([made.width, made.height], [394, 426]);
  const [begin, blocked, , , , question, target] = made.spots;
  assert.equal(begin?.id, 'g-z88t');
  assert.equal(begin?.hint, 'Where the project stands\nNo starting point is written.');
  assert.equal(
    blocked?.hint,
    't-z88t · open\nBatch the inserts\nwaits on t-wy7d\nimport\ndone when: the import benchmark passes',
  );
  assert.deepEqual(
    made.spots.filter((spot) => spot.shape === 'task').map((spot) => spot.caption),
    ['waits on t-wy7d', 'running: a', 'in review: 1 finding'],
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
      ['start:g-wy7d', 36, 50],
      ['g-wy7d', 36, 148],
    ],
  );
  assert.deepEqual(made.wires, []);
  assert.equal(made.spots[0]?.hint, 'Where the project stands\nNothing is written down yet');
  assert.deepEqual([made.width, made.height], [72, 218]);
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
  assert.deepEqual(at.get('t-wy7d'), [10, 20, 'done']);
  assert.deepEqual(at.get('q-z88t'), [209, 252, 'ready']);
  assert.deepEqual(at.get('f-z88t'), [7, 8, 'ready']);
  assert.deepEqual(at.get('d-z88t'), [90, 339, 'ready']);
  assert.deepEqual(at.get('t-z88t'), [90, 252, 'ready']);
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

test('a met goal takes a wire only from the done tasks that no done task follows from, past the rows between', () => {
  const met = like({});
  node(met, 'g-z88t').status = 'met';
  for (const task of ['t-wy7d', 't-cvzs', 't-z88t']) {
    node(met, task).status = 'done';
  }
  assert.deepEqual(intoTarget(met, 'g-z88t'), ['t-z88t', 't-cvzs']);
  const made = chart(met, node(met, 'g-z88t'), {}, ACROSS);
  const long = made.wires.find((wire) => wire.from.key === 't-cvzs' && wire.to.key === 'g-z88t');
  assert.deepEqual(long?.via, [[286, 252]]);
  const reopened = structuredClone(met);
  node(reopened, 't-z88t').status = 'open';
  assert.deepEqual(intoTarget(reopened, 'g-z88t'), ['t-wy7d', 't-cvzs']);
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
