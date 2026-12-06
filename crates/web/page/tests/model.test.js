import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  activity,
  ago,
  basename,
  clock,
  facts,
  goalOf,
  HOUR,
  held,
  lane,
  lease,
  pieces,
  plural,
  shelf,
  signature,
  stateLabel,
  stateOf,
  tone,
  within,
} from '../model.js';
import fixture from './fixture.json' with { type: 'json' };

/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('../types.js').GraphNode} GraphNode */

/** @type {Snapshot} */
const sample = fixture;
const NOW = sample.now;
const NONE = { name: '', ids: [], by: '', count: 0 };

/** @returns {Snapshot} */
function copy() {
  return structuredClone(sample);
}

/**
 * @param {Snapshot} snapshot
 * @param {string} id
 */
function node(snapshot, id) {
  const found = snapshot.nodes.find((one) => one.id === id);
  if (found === undefined) {
    throw new Error(`no node ${id} in the snapshot`);
  }
  return found;
}

test('a span reads in the largest whole unit and never below zero', () => {
  const spans = [-5, 0, 59, 60, 3599, 3600, 86_399, 86_400, 200_000].map(ago);
  assert.deepEqual(spans, [
    'under 1 min',
    'under 1 min',
    'under 1 min',
    '1 min',
    '59 min',
    '1 h',
    '23 h',
    '1 d',
    '2 d',
  ]);
});

test('a lease reads as the time left, or how long ago it ran out', () => {
  assert.equal(lease(2 * HOUR), 'reserved for 2 h more');
  assert.equal(lease(0), 'reservation ran out under 1 min ago');
  assert.equal(lease(-HOUR), 'reservation ran out 1 h ago');
});

test('a time of day reads as the local clock', () => {
  assert.equal(clock(NOW), new Date(NOW * 1000).toLocaleTimeString([], { hour12: false }));
});

test('a kind reads in its plural', () => {
  assert.deepEqual(['finding', 'hypothesis', 'summary'].map(plural), ['findings', 'hypotheses', 'summaries']);
});

test('a status reads as done, neutral, faded, retracted or later, never as work', () => {
  assert.deepEqual(['done', 'verified', 'met', 'answered', 'open', 'stated', 'supported', 'later'].map(tone), [
    'done',
    'done',
    'done',
    'done',
    'ready',
    'ready',
    'ready',
    'later',
  ]);
  assert.deepEqual(['retracted', 'refuted', 'superseded', 'expired', 'dropped'].map(tone), [
    'retracted',
    'retracted',
    'dropped',
    'dropped',
    'dropped',
  ]);
});

test('a folder is named by its last part', () => {
  assert.deepEqual(['C:\\work\\shop', '/home/me/shop/', '/'].map(basename), ['shop', 'shop', '/']);
});

test('a folder is within a project when it is the project or below it, not when its name only starts alike', () => {
  const cases = /** @type {[string, string][]} */ ([
    ['/home/me/shop', '/home/me/shop'],
    ['/home/me/shop/src', '/home/me/shop'],
    ['C:\\work\\shop\\src', 'C:\\work\\shop'],
    ['C:\\work', 'C:\\'],
    ['/home/me/shop-old/src', '/home/me/shop'],
    ['/home/me/shop2', '/home/me/shop'],
    ['/home/me', '/home/me/shop'],
  ]);
  assert.deepEqual(
    cases.map(([folder, project]) => within(folder, project)),
    [true, true, true, true, false, false, false],
  );
});

test('a text splits into its words and the ids in it', () => {
  assert.deepEqual(pieces('t-wy7d blocks t-z88t'), [{ id: 't-wy7d' }, ' blocks ', { id: 't-z88t' }]);
  assert.deepEqual(pieces('see hy-z88t.'), ['see ', { id: 'hy-z88t' }, '.']);
  assert.deepEqual(pieces('nothing to link in x-1234 or t-12345'), ['nothing to link in x-1234 or t-12345']);
  assert.deepEqual(pieces(''), []);
});

test('a task is held while it is claimed by someone', () => {
  const claimed = node(sample, 't-wy7d');
  assert.equal(held(claimed), true);
  assert.equal(held({ ...claimed, claim: null }), false);
  assert.equal(held(node(sample, 't-z88t')), false);
});

test('a task belongs to the goal above it, however deep, and to none past a loop', () => {
  /** @type {Map<string, GraphNode>} */
  const nodes = new Map(sample.nodes.map((one) => [one.id, one]));
  const parents = new Map([
    ['t-0001', 't-0002'],
    ['t-0002', 'g-z88t'],
    ['t-0003', 't-0004'],
    ['t-0004', 't-0003'],
    ['t-0005', 'g-gone'],
  ]);
  assert.deepEqual(
    ['t-0001', 't-0003', 't-0005', 't-0006'].map((id) => goalOf(id, parents, nodes)),
    ['g-z88t', '', '', ''],
  );
});

test('a task stands in the lane its state gives', () => {
  const lanes = ['t-cvzs', 't-wy7d', 't-z88t', 't-tdsh'].map((id) => lane(stateOf(sample, node(sample, id))));
  assert.deepEqual(lanes, ['review', 'working', 'waiting', 'ready']);
  const names = ['ready', 'running', 'waits', 'planning', 'stuck', 'moot', 'later', 'review', 'done', 'dropped'];
  assert.deepEqual(
    names.map((name) => lane({ ...NONE, name })),
    ['ready', 'working', 'waiting', 'ready', 'stuck', 'dropped', 'later', 'review', 'done', 'dropped'],
  );
  assert.equal(lane({ ...NONE, name: 'unheard-of' }), 'working');
});

test('a task the snapshot names no state for shows its status as its state', () => {
  const task = node(sample, 't-tdsh');
  assert.deepEqual(stateOf({ ...sample, states: {} }, task), { ...NONE, name: 'open' });
  assert.deepEqual(stateOf(sample, task), { ...NONE, name: 'ready' });
});

test('a state reads as a short label that names what it waits on, with the ids to follow', () => {
  const said = [
    { ...NONE, name: 'ready' },
    { ...NONE, name: 'running', by: 'a1' },
    { ...NONE, name: 'waits', ids: ['g-1a2b'] },
    { ...NONE, name: 'waits', ids: ['t-1a2b', 'g-3c4d', 'q-5e6f'] },
    { ...NONE, name: 'planning' },
    { ...NONE, name: 'stuck', count: 2 },
    { ...NONE, name: 'moot' },
    { ...NONE, name: 'later' },
    { ...NONE, name: 'review', count: 1 },
    { ...NONE, name: 'review', count: 2 },
    { ...NONE, name: 'done' },
    { ...NONE, name: 'dropped' },
  ].map((state) => stateLabel(state));
  assert.deepEqual(said, [
    'ready',
    'running: a1',
    'waits on g-1a2b',
    'waits on t-1a2b, g-3c4d, q-5e6f',
    'waits for planning',
    'stuck: no result after 2 runs',
    'moot: its goals are over',
    'later',
    'in review: 1 finding',
    'in review: 2 findings',
    'done',
    'dropped',
  ]);
  assert.equal(stateLabel({ ...NONE, name: 'waits', ids: ['t-1a2b', 'g-3c4d', 'q-5e6f'] }, 1), 'waits on t-1a2b +2');
  assert.equal(stateLabel({ ...NONE, name: 'waits', ids: ['t-1a2b'] }, 1), 'waits on t-1a2b');
});

test('a card says who holds the task, its priority and its area', () => {
  assert.equal(facts(node(sample, 't-wy7d'), sample), 'a, reserved for 1 h more · import');
  assert.equal(facts(node(sample, 't-z88t'), sample), 'import');
  assert.equal(facts(node(sample, 't-cvzs'), sample), 'p1 · import');
  assert.equal(facts({ ...node(sample, 't-tdsh'), area: '' }, sample), '');
});

test('a task that a live run holds names its holder and no reservation, since the clock of the run ends it first', () => {
  const mine = copy();
  mine.runs = [{ name: 'a', command: 'agent', startedAt: NOW - 60, stop: false, minutes: 5 }];
  assert.equal(facts(node(mine, 't-wy7d'), mine), 'a · import');
  const strange = copy();
  strange.runs = [{ name: 'b', command: 'agent', startedAt: NOW - 60, stop: false, minutes: 5 }];
  assert.equal(facts(node(strange, 't-wy7d'), strange), 'a, reserved for 1 h more · import');
});

test('the shelf lists a kind newest first with its marks and counts every kind', () => {
  const marked = copy();
  node(marked, 'f-wy7d').review = true;
  marked.concerns.push({ trouble: 'SUMMARY', subject: 'area import', command: 'hypha add summary', asking: true });
  const { tabs, rows, noun } = shelf(marked, 'finding');
  assert.deepEqual(
    tabs.map((tab) => [tab.label, tab.on]),
    [
      ['findings 2', true],
      ['hypotheses 1', false],
      ['decisions 1', false],
      ['questions 1', false],
      ['summaries 0', false],
      ['hints 1', false],
    ],
  );
  assert.equal(noun, 'findings');
  assert.deepEqual(
    rows.map((row) => [row.node.id, row.flags]),
    [
      ['f-wy7d', ['review', 'evidence']],
      ['f-z88t', ['verify']],
    ],
  );
  const decided = shelf(marked, 'decision');
  assert.deepEqual(
    decided.rows.map((row) => [row.node.id, row.flags]),
    [['d-z88t', []]],
  );
  assert.equal(decided.noun, 'decisions');
});

test('the activity is every change, or those of one actor, each with the title of its node', () => {
  const all = activity(sample, null);
  assert.equal(all.length, sample.changes.length);
  assert.deepEqual(all[0], { change: sample.changes[0], title: 'Look at the parser first' });
  const gone = copy();
  gone.changes.push({ seq: 23, at: NOW, actor: 'b', entity: 't-gone', operation: 'edit', detail: '' });
  const of = activity(gone, 'b');
  assert.deepEqual(
    of.map((event) => [event.change.seq, event.title]),
    [
      [16, 'Write the benchmark'],
      [15, 'Row-by-row inserts take 80% of the import time'],
      [14, 'Row-by-row inserts take 80% of the import time'],
      [13, 'Write the benchmark'],
      [23, ''],
    ],
  );
});

test('the signature changes with the content and each minute, not with each second', () => {
  const later = { ...sample, now: sample.now + 30 };
  assert.equal(signature(later), signature(sample));
  assert.notEqual(signature({ ...sample, now: sample.now + 60 }), signature(sample));
  assert.equal(signature({ ...sample, seq: 23 }), signature(sample));
  const renewed = copy();
  for (const each of renewed.nodes) {
    if (each.claim !== null) {
      each.claim.leaseUntil += 2;
    }
  }
  assert.equal(signature(renewed), signature(sample));
  const retitled = copy();
  const [first] = retitled.nodes;
  assert.ok(first);
  first.title = 'Another title';
  assert.notEqual(signature(retitled), signature(sample));
});
