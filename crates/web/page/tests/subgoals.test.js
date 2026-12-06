import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { like, opened, sample } from './fake.js';
import { all, click, mouse, needed, text } from './dom.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const NOW = sample.now;
const OPENS = /Click to open its map/u;
const JOB = { n: 3, name: 'a', role: 'work', node: 't-s1', startedAt: NOW - 300, endedAt: 0, ending: '', result: '' };
const RUN = { name: 'a', command: 'agent', startedAt: NOW - 300, stop: false, minutes: 5 };

/** @param {string} id */
function found(id) {
  const one = sample.nodes.find((each) => each.id === id);
  if (one === undefined) {
    throw new Error(`no node ${id} in the sample`);
  }
  return one;
}

/**
 * @param {string} template
 * @param {string} id
 * @param {number} seq
 * @returns {GraphNode}
 */
function made(template, id, seq) {
  return { ...found(template), id, title: `Title of ${id}`, createdSeq: 600 + seq, claim: null };
}

/** @param {Record<string, unknown>} more */
function nested(more = {}) {
  const links = [
    ['g-sub1', 'part_of', 'g-z88t'],
    ['g-sub1', 'blocks', 't-z88t'],
    ['t-s1', 'part_of', 'g-sub1'],
    ['t-s2', 'part_of', 'g-sub1'],
    ['t-orph', 'derived_from', 't-wy7d'],
  ].map(([source = '', relation = '', target = '']) => ({ source, relation, target, label: '' }));
  return like({
    nodes: [
      ...sample.nodes,
      made('g-z88t', 'g-sub1', 1),
      made('t-tdsh', 't-s1', 2),
      made('t-tdsh', 't-s2', 3),
      made('t-tdsh', 't-orph', 4),
    ],
    links: [...sample.links, ...links],
    states: { ...sample.states, 't-s1': { name: 'running', ids: [], by: 'a', count: 0 } },
    ...more,
  });
}

/** @param {import('happy-dom').Window} window */
function keys(window) {
  return [...window.document.querySelectorAll('#map-body .spot')].map((spot) => spot.getAttribute('data-key'));
}

const SHOW = {
  '/api/show': (/** @type {Record<string, unknown>} */ body) => ({ body: { text: `${String(body['id'])} shown` } }),
};

test('a sub-goal is a node of its parent goal, with the count and states of its tasks, and it blocks the task it was made for', () => {
  const snapshot = nested();
  const drawn = chart(snapshot, found('g-z88t'), {}, 5);
  const group = drawn.spots.find((spot) => spot.shape === 'group');
  assert.equal(group?.key, 'group:g-sub1');
  assert.equal(group?.caption, '2 tasks: 1 running, 1 open');
  assert.match(String(group?.hint), OPENS);
  assert.ok(
    drawn.wires.some((wire) => wire.from.key === 'group:g-sub1' && wire.to.key === 't-z88t' && wire.tone === 'waiting'),
  );
  assert.ok(!drawn.spots.some((spot) => spot.key === 't-s1'));
  const quiet = like({ ...snapshot, states: {} });
  assert.equal(chart(quiet, found('g-z88t'), {}, 5).spots.find((spot) => spot.shape === 'group')?.tone, 'ready');
  const empty = nested();
  empty.links = empty.links.filter((link) => link.relation !== 'part_of' || link.target !== 'g-sub1');
  assert.equal(
    chart(empty, found('g-z88t'), {}, 5).spots.find((spot) => spot.shape === 'group')?.caption,
    'no tasks yet',
  );
});

test('a sub-goal is lit while a task under it runs, grey when closed, and says one task in the singular', () => {
  const snapshot = nested();
  const lit = chart(snapshot, found('g-z88t'), {}, 5).spots.find((spot) => spot.shape === 'group');
  assert.equal(lit?.tone, 'working');
  const one = nested();
  one.links = one.links.filter((link) => link.source !== 't-s2');
  one.states = {};
  const closed = one.nodes.find((each) => each.id === 'g-sub1');
  if (closed !== undefined) {
    closed.status = 'met';
  }
  const small = chart(one, found('g-z88t'), {}, 5).spots.find((spot) => spot.shape === 'group');
  assert.equal(small?.caption, '1 task: 1 open');
  assert.equal(small?.tone, 'done');
});

test('a task that follows from a task of the goal, though part of none, stands on the map of that goal', () => {
  const snapshot = nested();
  const drawn = chart(snapshot, found('g-z88t'), {}, 5);
  assert.ok(drawn.spots.some((spot) => spot.key === 't-orph'));
  assert.ok(
    drawn.wires.some((wire) => wire.from.key === 't-wy7d' && wire.to.key === 't-orph' && wire.tone === 'derived'),
  );
});

test('the goals rail counts the running tasks of each goal, with those of its sub-goals', async () => {
  const page = await opened({ '/api/look': () => ({ body: nested() }), ...SHOW });
  assert.deepEqual(all(page.window, '#goals-body .tabs button'), [
    'g-z88t open · 2 running',
    'g-wy7d open',
    'g-sub1 open · 1 running',
    'no-goal open',
  ]);
});

test('a click on a sub-goal opens its map, and the tab of the tasks that stand in no goal draws them under a target of no goal', async () => {
  const page = await opened({ '/api/look': () => ({ body: nested() }), ...SHOW });
  assert.ok(keys(page.window).includes('group:g-sub1'));
  await mouse(page.window, '#map-body .spot.group', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-sub1 open · 1 running']);
  assert.deepEqual(keys(page.window), ['start:g-sub1', 't-s1', 't-s2', 'g-sub1']);
  await click(page.window, '#goals-body .tabs button:last-child');
  assert.deepEqual(keys(page.window), ['start:no-goal', 't-tdsh', 'no-goal']);
  await mouse(page.window, '#map-body .spot.target', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.deepEqual(page.sent('/api/show'), []);
  await mouse(page.window, '#map-body .spot.task', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.equal(text(page.window, '#detail-head .chip'), 'ready');
  assert.equal(text(page.window, '#detail-text .record pre'), 't-tdsh shown');
});

test('the link of the task a live run holds shows its goal, centres the map on it and opens it', async () => {
  const snapshot = nested({ runs: [RUN], jobs: [JOB] });
  const page = await opened({ '/api/look': () => ({ body: snapshot }), ...SHOW });
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-z88t open · 2 running']);
  await click(page.window, '#agents-body .card .claim button');
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-sub1 open · 1 running']);
  assert.deepEqual(
    page.sent('/api/show').map((body) => body['id']),
    ['t-s1'],
  );
  const [x = 0, y = 0, width = 0, height = 0] = String(needed(page.window, '#map-body svg').getAttribute('viewBox'))
    .split(' ')
    .map(Number);
  const spot = String(needed(page.window, '#map-body .spot[data-key="t-s1"]').getAttribute('transform'));
  assert.equal(spot, `translate(${x + width / 2} ${y + height / 2})`);
});

test('the link of a task that no map holds, or of a snapshot that is gone, opens the task and moves nothing', async () => {
  const page = await opened({
    '/api/look': () => ({ body: like({ runs: [RUN], jobs: [{ ...JOB, node: 't-none' }] }) }),
    ...SHOW,
  });
  await click(page.window, '#agents-body .card .claim button');
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-z88t open · 1 running']);
  assert.deepEqual(
    page.sent('/api/show').map((body) => body['id']),
    ['t-none'],
  );
});
