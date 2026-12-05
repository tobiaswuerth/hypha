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
  needs,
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

test('the human is asked the open questions to them and the concerns', () => {
  const asked = copy();
  const settled = { ...node(asked, 'q-z88t'), id: 'q-0001', status: 'answered' };
  const elsewhere = { ...node(asked, 'q-z88t'), id: 'q-0002', recipient: 'b' };
  asked.nodes.push(settled, elsewhere);
  const told = needs(asked);
  assert.deepEqual(
    told.map((need) => need.label),
    ['QUESTION', 'EVIDENCE', 'VERIFY', 'UNTESTED'],
  );
  assert.deepEqual(told[0], {
    label: 'QUESTION',
    subject: [{ id: 'q-z88t' }, ' "Which database do we target first?" asked by a'],
    command: 'hypha add decision "<answer>" --link answers:q-z88t',
    question: 'q-z88t',
    handover: [],
  });
  assert.equal(told[1]?.question, '');
  assert.deepEqual(told[1]?.handover, []);
  assert.equal(told[1]?.command, 'hypha update f-wy7d --refs <file#L10-20>');
});

/**
 * @param {Snapshot} snapshot
 * @param {Partial<import('../types.js').Deciding>} [asking]
 */
function driven(snapshot, asking = {}) {
  snapshot.drive.on = true;
  snapshot.deciding = [{ question: 'q-z88t', runs: 0, most: 2, yours: false, ...asking }];
  return snapshot;
}

test('while the project is driven, a question reaches the human once the decide runs left it open', () => {
  const waiting = driven(copy());
  assert.deepEqual(
    needs(waiting).map((need) => need.label),
    ['EVIDENCE', 'VERIFY', 'UNTESTED'],
  );
  const once = driven(copy(), { runs: 1 });
  assert.equal(needs(once).length, 3);
  const left = needs(driven(copy(), { runs: 2 }));
  assert.deepEqual(left[0], {
    label: 'QUESTION',
    subject: [{ id: 'q-z88t' }, ' "Which database do we target first?" asked by a, left open by 2 decide runs'],
    command: 'hypha add decision "<answer>" --link answers:q-z88t',
    question: 'q-z88t',
    handover: ['yours'],
  });
});

test('a question the human handed to the decide runs shows again after its extra run and offers no hand-over', () => {
  const yours = driven(copy(), { runs: 2, most: 3, yours: true });
  assert.equal(needs(yours).length, 3);
  const spent = driven(copy(), { runs: 3, most: 3, yours: true });
  const [asked] = needs(spent);
  assert.deepEqual(asked?.subject, [
    { id: 'q-z88t' },
    ' "Which database do we target first?" asked by a, left open by 3 decide runs after you left it to them',
  ]);
  assert.deepEqual(asked?.handover, []);
});

test('a hand-over keeps the tags the question has', () => {
  const tagged = driven(copy(), { runs: 2 });
  node(tagged, 'q-z88t').tags = ['database'];
  assert.deepEqual(needs(tagged)[0]?.handover, ['database', 'yours']);
});

test('only a driven project asks the human the questions to all, and a question without a count is asked at once', () => {
  const everyone = copy();
  node(everyone, 'q-z88t').recipient = 'all';
  assert.equal(needs(everyone).length, 3);
  const spent = driven(everyone, { runs: 2 });
  assert.equal(needs(spent)[0]?.label, 'QUESTION');
  const uncounted = driven(copy());
  uncounted.deciding = [];
  const [asked] = needs(uncounted);
  assert.deepEqual(asked?.subject, [{ id: 'q-z88t' }, ' "Which database do we target first?" asked by a']);
  assert.deepEqual(asked?.handover, []);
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
    { ...NONE, name: 'stuck', ids: ['q-9k2m'] },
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
    'stuck on question q-9k2m',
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
  marked.concerns.push({ trouble: 'SUMMARY', subject: 'area import', command: 'hypha add summary' });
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
