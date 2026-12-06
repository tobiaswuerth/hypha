import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened, SHOP, sample } from './fake.js';
import { all, click, field, needed, send, text, type } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('../types.js').GraphNode} GraphNode */

const FIELDS = ['#target', '#check', '#origin'];
const TYPED = {
  '#target': ' Ship the importer ',
  '#check': 'the release notes name it',
  '#origin': 'The importer runs, nothing is packaged.',
};

/** @returns {GraphNode} */
function goal() {
  const [first] = sample.nodes.filter((node) => node.kind === 'goal');
  if (first === undefined) {
    throw new Error('the sample has no goal');
  }
  return {
    ...first,
    id: 'g-ship',
    title: 'Ship the importer',
    criterion: 'the release notes name it',
    body: 'The importer runs, nothing is packaged.',
    createdSeq: 23,
  };
}

/** @param {string} told */
async function adding(told) {
  const seen = { now: sample };
  /** @type {Route} */
  const add = () => {
    seen.now = like({ seq: 23, nodes: [goal(), ...sample.nodes] });
    return { body: { text: told } };
  };
  return await opened({ '/api/look': () => ({ body: seen.now }), '/api/do': add });
}

test('the goals are tabs, the first open one is chosen, and it says its target, its check and its start', async () => {
  const page = await opened();
  assert.deepEqual(all(page.window, '#goals-body .tabs button'), ['g-z88t open · 1 running', 'g-wy7d open']);
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-z88t open · 1 running']);
  assert.deepEqual(all(page.window, '#goals-body p'), [
    'Target g-z88t Cut the import time below 2 s',
    'Reached when: a 10k-row import takes under 2 s',
    'No starting point is written.',
  ]);
  assert.equal(needed(page.window, '#goals-body .tabs button').getAttribute('title'), 'Cut the import time below 2 s');
});

test('a tab chooses its goal, marks its frame and centres the map on it, and a closed goal off the map moves nothing', async () => {
  const page = await opened();
  await click(page.window, '#goals-body .tabs button:nth-child(2)');
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-wy7d open']);
  assert.equal(text(page.window, '#goals-body p'), 'Target g-wy7d Document the importer');
  assert.deepEqual(all(page.window, '#map-body .frame.chosen .key'), ['g-wy7d · open']);
  assert.equal(needed(page.window, '#map-body svg').getAttribute('viewBox'), '194 -147 1100 440');
  const met = like({});
  const done = met.nodes.find((node) => node.id === 'g-z88t');
  if (done !== undefined) {
    done.status = 'met';
  }
  const closed = await opened({ '/api/look': () => ({ body: met }) });
  const before = needed(closed.window, '#map-body svg').getAttribute('viewBox');
  await click(closed.window, '#goals-body .tabs button:nth-child(2)');
  assert.deepEqual(all(closed.window, '#goals-body .tabs .on'), ['g-z88t met · 1 running']);
  assert.deepEqual(all(closed.window, '#map-body .frame.chosen'), []);
  assert.equal(needed(closed.window, '#map-body svg').getAttribute('viewBox'), before);
});

test('a goal typed in is added with its check and its start, and becomes the one shown', async () => {
  const page = await adding('added g-ship "Ship the importer"\n');
  type(page.window, TYPED);
  await send(page.window, '#goaling');
  const wanted = {
    kind: 'goal',
    title: 'Ship the importer',
    criterion: 'the release notes name it',
    body: 'The importer runs, nothing is packaged.',
  };
  assert.deepEqual(page.sent('/api/do'), [{ folder: SHOP, verb: 'add', arguments: wanted }]);
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-ship open']);
  assert.deepEqual(all(page.window, '#goals-body p').slice(1), [
    'Reached when: the release notes name it',
    'Start: The importer runs, nothing is packaged.',
  ]);
  assert.deepEqual(
    FIELDS.map((selector) => field(page.window, selector).value),
    ['', '', ''],
  );
});

test('a goal without a start is added without one, and an answer that names no goal keeps the one shown', async () => {
  const page = await adding('added\n');
  type(page.window, { ...TYPED, '#origin': '  ' });
  await send(page.window, '#goaling');
  assert.deepEqual(page.sent('/api/do')[0]?.['arguments'], {
    kind: 'goal',
    title: 'Ship the importer',
    criterion: 'the release notes name it',
  });
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-z88t open · 1 running']);
});

test('a goal that is refused stays typed in, and the page says why', async () => {
  const refused = { status: 422, body: { error: 'a goal needs a criterion: add --criterion', code: 'invalid' } };
  const page = await opened({ '/api/do': () => refused });
  type(page.window, { '#target': 'Ship the importer' });
  await send(page.window, '#goaling');
  assert.equal(text(page.window, '#notice'), 'a goal needs a criterion: add --criterion');
  assert.equal(field(page.window, '#target').value, 'Ship the importer');
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-z88t open · 1 running']);
});
