import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { brief } from '../shapes.js';
import { like, sample } from './fake.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('../graph.js').Group} Group */

const NIGHT = /for every operator who runs it at night/u;
const STARTED = /no tasks yet\nmet when: .*\nstart: Nothing is written down yet$/u;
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

/**
 * @param {import('../graph.js').Chart} made
 * @param {string} key
 * @returns {Group}
 */
function group(made, key) {
  const found = made.groups.find((one) => one.key === key);
  if (found === undefined) {
    throw new Error(`no group ${key} in the chart`);
  }
  return found;
}

test('a long title is cut for its label', () => {
  assert.equal(brief('Batch the inserts'), 'Batch the inserts');
  assert.equal(brief('Cut the import time below 2 s'), 'Cut the import time bel…');
});

test('the project is one chart: each open goal a frame around its tasks and notes, and a task of no goal outside every frame', () => {
  const made = chart(sample, {}, ACROSS);
  assert.deepEqual(
    made.spots.map((spot) => [spot.key, spot.shape, spot.tone, spot.x, spot.y, spot.label]),
    [
      ['t-z88t', 'task', 'waiting', 112, 208, 'Batch the inserts'],
      ['t-wy7d', 'task', 'working', 136, 82, 'Profile the importer'],
      ['t-cvzs', 'task', 'review', 326, 82, 'Write the benchmark'],
      ['t-tdsh', 'task', 'ready', 538, 82, 'Tidy the logs'],
      ['f-z88t', 'note', 'ready', 326, 208, 'F'],
      ['q-z88t', 'note', 'ready', 231, 208, 'Q'],
      ['empty:g-wy7d', 'empty', 'later', 736, 82, 'no tasks yet'],
    ],
  );
  assert.deepEqual(
    made.groups.map((one) => [
      one.key,
      one.tone,
      one.x,
      one.y,
      one.width,
      one.height,
      one.depth,
      one.label,
      one.caption,
    ]),
    [
      ['group:g-z88t', 'working', 6, 12, 426, 248, 1, 'Cut the import time below 2 s', 'g-z88t · open'],
      ['group:g-wy7d', 'ready', 644, 12, 200, 122, 1, 'Document the importer', 'g-wy7d · open'],
    ],
  );
  assert.deepEqual(
    made.wires.map((wire) => `${wire.from.key} > ${wire.to.key} ${wire.tone}`),
    ['t-wy7d > t-z88t waiting', 't-cvzs > f-z88t note', 't-wy7d > q-z88t note'],
  );
  assert.deepEqual([made.width, made.height], [850, 284]);
  const loose = made.spots.find((spot) => spot.key === 't-tdsh');
  assert.ok(made.groups.every((one) => Number(loose?.x) + 84 <= one.x || Number(loose?.x) - 84 >= one.x + one.width));
  assert.equal(
    group(made, 'group:g-z88t').hint,
    [
      'g-z88t · open',
      'Cut the import time below 2 s',
      '3 tasks: 1 review, 1 running, 1 waits',
      'met when: a 10k-row import takes under 2 s',
      'No starting point is written.',
    ].join('\n'),
  );
  assert.equal(
    made.spots[0]?.hint,
    't-z88t · open\nBatch the inserts\nwaits on t-wy7d\nimport\ndone when: the import benchmark passes',
  );
  assert.deepEqual(
    made.spots.filter((spot) => spot.shape === 'task').map((spot) => spot.caption),
    ['waits on t-wy7d', 'running: a', 'in review: 1 finding', 'ready'],
  );
});

test('a goal without tasks is a frame that says so, and says where its project starts, with a title cut to its width', () => {
  const told = like({});
  node(told, 'g-wy7d').body = 'Nothing is written down yet';
  node(told, 'g-wy7d').title = 'Document the importer for every operator who runs it at night';
  const made = chart(told, {}, ACROSS);
  const empty = made.spots.find((spot) => spot.key === 'empty:g-wy7d');
  assert.equal(empty?.id, 'g-wy7d');
  assert.equal(
    empty?.hint,
    'g-wy7d · open\nDocument the importer for every operator who runs it at night\nno tasks yet: a planner adds them',
  );
  assert.match(group(made, 'group:g-wy7d').hint, STARTED);
  assert.equal(group(made, 'group:g-wy7d').label, 'Document the importer f…');
  assert.match(group(made, 'group:g-wy7d').hint, NIGHT);
});

test('a node that was moved stays where it was put, its frame grows to hold it, and a settled task frees the one after it', () => {
  const settled = like({ blocked: [] });
  node(settled, 't-wy7d').status = 'done';
  node(settled, 't-wy7d').claim = null;
  settled.states['t-wy7d'] = { name: 'done', ids: [], by: '', count: 0 };
  settled.states['t-z88t'] = { name: 'ready', ids: [], by: '', count: 0 };
  settled.links.push({ source: 't-z88t', relation: 'relates', target: 'd-z88t', label: '' });
  const places = {
    't-wy7d': /** @type {[number, number]} */ ([10, 600]),
    'f-z88t': /** @type {[number, number]} */ ([7, 8]),
  };
  const made = chart(settled, places, ACROSS);
  const at = new Map(made.spots.map((spot) => [spot.key, [spot.x, spot.y, spot.tone]]));
  assert.deepEqual(at.get('t-wy7d'), [10, 600, 'done']);
  assert.deepEqual(at.get('f-z88t'), [7, 8, 'ready']);
  assert.deepEqual(at.get('d-z88t')?.slice(1), [295, 'ready']);
  assert.ok(
    made.wires.some((wire) => wire.from.key === 't-wy7d' && wire.to.key === 't-z88t' && wire.tone === 'settled'),
  );
  const frame = group(made, 'group:g-z88t');
  assert.ok(frame.x <= 10 - 84 - 22 && frame.y + frame.height >= 600 + 30 + 22);
  assert.ok(frame.y <= 8 - 13 - 40);
  assert.ok(made.height >= 600 + 30 + 22);
});

test('a closed goal and its tasks are left out, while a closed sub-goal of an open goal stays inside it in the colour of its end', () => {
  const closed = like({});
  node(closed, 'g-z88t').status = 'met';
  const shown = chart(closed, {}, ACROSS);
  assert.deepEqual(
    shown.groups.map((one) => one.key),
    ['group:g-wy7d'],
  );
  assert.deepEqual(
    shown.spots.map((spot) => spot.key),
    ['t-tdsh', 'empty:g-wy7d'],
  );
  const nested = like({});
  node(nested, 'g-z88t').status = 'dropped';
  nested.links.push({ source: 'g-z88t', relation: 'part_of', target: 'g-wy7d', label: '' });
  const inner = group(chart(nested, {}, ACROSS), 'group:g-z88t');
  assert.deepEqual([inner.tone, inner.depth], ['dropped', 2]);
});

test('a project with nothing open has an empty chart', () => {
  const made = chart(like({ nodes: [], links: [] }), {}, ACROSS);
  assert.deepEqual(made, { spots: [], wires: [], groups: [], width: 0, height: 0 });
});
