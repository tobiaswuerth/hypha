import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dossier, LONG_CHARS, LONG_LINES, OPEN_MOST } from '../detail.js';
import { clock } from '../model.js';
import { like, sample } from './fake.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../detail.js').Dossier} Dossier */

/**
 * @param {Snapshot} snapshot
 * @param {string} id
 * @returns {Dossier}
 */
function read(snapshot, id) {
  const found = dossier(snapshot, id);
  if (found === null) {
    throw new Error(`no dossier for ${id}`);
  }
  return found;
}

/** @param {Dossier} found */
function facts(found) {
  return Object.fromEntries(
    found.facts.map((one) => [
      one.label,
      one.value.map((piece) => (typeof piece === 'string' ? piece : `[${piece.id}]`)).join(''),
    ]),
  );
}

/** @param {Dossier} found */
function kinships(found) {
  return found.kinships.map((one) => [one.name, one.links.map((link) => link.id), one.open]);
}

/**
 * @param {string} id
 * @param {Partial<GraphNode>} changes
 */
function changed(id, changes) {
  return like({ nodes: sample.nodes.map((node) => (node.id === id ? { ...node, ...changes } : node)) });
}

test('a claimed task reads as its state, what it is done when, who holds it until when, its last checkpoint and its links', () => {
  const found = read(like({}), 't-wy7d');
  assert.equal(found.kind, 'task');
  assert.equal(found.title, 'Profile the importer');
  assert.deepEqual(found.state, ['running: a']);
  assert.equal(found.tone, 'working');
  const lease = sample.nodes.find((node) => node.id === 't-wy7d')?.claim?.leaseUntil ?? 0;
  assert.deepEqual(facts(found), {
    'Done when': 'the import benchmark passes',
    Area: 'import',
    'Held by': `a until ${clock(lease)}, reserved for 1 h more`,
    Checkpoint: 'timed the parser and the inserts · under 1 min ago',
    By: 'human, under 1 min ago',
  });
  assert.deepEqual(kinships(found), [
    ['Part of', ['g-z88t'], true],
    ['Blocks', ['t-z88t'], true],
    ['Source of', ['q-z88t'], true],
  ]);
  assert.deepEqual(found.kinships.at(0)?.links.at(0), {
    id: 'g-z88t',
    kind: 'goal',
    status: 'open',
    tone: 'ready',
    title: 'Cut the import time below 2 s',
    label: '',
  });
  assert.deepEqual(
    found.history.map((change) => change.seq),
    [12, 11, 7, 6, 5],
  );
  assert.equal(found.long, false);
});

test('a task that waits names what it waits on with the titles, and one stuck or deadlocked names its blockers too', () => {
  const waiting = read(like({}), 't-z88t');
  assert.equal(facts(waiting)['Waits on'], '[t-wy7d] Profile the importer');
  assert.equal(waiting.tone, 'waiting');
  assert.deepEqual(kinships(waiting), [
    ['Part of', ['g-z88t'], true],
    ['Blocked by', ['t-wy7d'], true],
  ]);
  const stuck = like({});
  stuck.states['t-z88t'] = { name: 'stuck', ids: ['q-z88t', 'q-gone'], by: '', count: 0 };
  assert.equal(facts(read(stuck, 't-z88t'))['Stuck on'], '[q-z88t] Which database do we target first?; [q-gone]');
  stuck.states['t-z88t'] = { name: 'deadlocked', ids: ['t-wy7d'], by: '', count: 0 };
  assert.equal(facts(read(stuck, 't-z88t'))['Deadlocked with'], '[t-wy7d] Profile the importer');
});

test('review marks gather the re-check, the findings in review and the troubles of the node', () => {
  assert.equal(facts(read(like({}), 't-cvzs'))['Review'], '1 finding in review');
  const two = like({});
  two.states['t-cvzs'] = { name: 'review', ids: [], by: '', count: 2 };
  assert.equal(facts(read(two, 't-cvzs'))['Review'], '2 findings in review');
  assert.equal(facts(read(like({}), 'f-wy7d'))['Review'], 'evidence');
  assert.equal(
    facts(read(changed('f-wy7d', { review: true }), 'f-wy7d'))['Review'],
    'marked for a re-check · evidence',
  );
  assert.equal(facts(read(like({}), 'd-z88t'))['Review'], undefined);
  const loose = like({
    concerns: [{ trouble: 'STALE', subject: 'the planner went quiet', command: 'hypha orient', asking: true }],
  });
  assert.equal(facts(read(loose, 'f-wy7d'))['Review'], undefined);
});

test('a node that is no task shows its status in the colour of its tone, and the facts its kind has', () => {
  const finding = read(like({}), 'f-z88t');
  assert.deepEqual(finding.state, ['stated']);
  assert.equal(finding.tone, 'ready');
  assert.deepEqual(finding.refs, ['bench/import_10k.txt']);
  assert.deepEqual(kinships(finding), [['Derived from', ['t-cvzs'], true]]);
  const question = read(like({}), 'q-z88t');
  assert.deepEqual(facts(question), { Area: 'import', 'Asked of': 'human', By: 'a, under 1 min ago' });
  const goal = read(like({}), 'g-z88t');
  assert.equal(facts(goal)['Reached when'], 'a 10k-row import takes under 2 s');
  assert.deepEqual(kinships(goal), [['Parts', ['t-z88t', 't-wy7d', 't-cvzs'], true]]);
  assert.equal(
    facts(read(changed('hy-z88t', { criterion: 'two runs agree' }), 'hy-z88t'))['Holds when'],
    'two runs agree',
  );
  assert.equal(
    facts(read(changed('d-z88t', { criterion: 'the cache fits' }), 'd-z88t'))['Criterion'],
    'the cache fits',
  );
  assert.equal(read(changed('g-z88t', { status: 'met' }), 'g-z88t').tone, 'done');
});

test('a priority other than the usual one, the tags and a checkpoint with only what remains are facts too', () => {
  const high = read(changed('t-tdsh', { priority: 1, tags: ['ops', 'logs'] }), 't-tdsh');
  assert.equal(facts(high)['Priority'], 'p1, high');
  assert.equal(facts(high)['Tags'], 'ops, logs');
  assert.equal(facts(read(changed('t-tdsh', { priority: 3 }), 't-tdsh'))['Priority'], 'p3, low');
  const kept = {
    task: 't-wy7d',
    agent: 'a',
    done: '',
    remaining: 'profile the index rebuild',
    decisions: '',
    uncertain: '',
  };
  const remaining = like({ checkpoints: [{ ...kept, at: sample.now - 120 }] });
  assert.equal(facts(read(remaining, 't-wy7d'))['Checkpoint'], 'remaining: profile the index rebuild · 2 min ago');
  assert.equal(facts(read(like({ checkpoints: [] }), 't-wy7d'))['Checkpoint'], undefined);
});

test('links of a relation the page does not know, and links to nodes it has not, are grouped by their name', () => {
  const strange = like({
    links: [
      { source: 't-wy7d', relation: 'mentions', target: 'x-gone', label: 'see the log' },
      { source: 'g-wy7d', relation: 'mentions', target: 't-wy7d', label: '' },
    ],
  });
  const found = read(strange, 't-wy7d');
  assert.deepEqual(kinships(found), [
    ['mentions', ['x-gone'], true],
    ['mentions (to it)', ['g-wy7d'], true],
  ]);
  assert.deepEqual(found.kinships.at(0)?.links.at(0), {
    id: 'x-gone',
    kind: '',
    status: '',
    tone: 'ready',
    title: '',
    label: 'see the log',
  });
});

test('a group of more links than fit at a glance starts folded', () => {
  const parts = Array.from({ length: OPEN_MOST + 1 }, (_, at) => ({
    source: `t-${String(at).padStart(4, '0')}`,
    relation: 'part_of',
    target: 'g-wy7d',
    label: '',
  }));
  assert.deepEqual(kinships(read(like({ links: parts }), 'g-wy7d')).at(0)?.[2], false);
});

test('a body is long past its characters or its lines, and a node the snapshot lacks has no dossier', () => {
  assert.equal(read(changed('d-z88t', { body: 'x'.repeat(LONG_CHARS + 1) }), 'd-z88t').long, true);
  assert.equal(read(changed('d-z88t', { body: 'x'.repeat(LONG_CHARS) }), 'd-z88t').long, false);
  assert.equal(read(changed('d-z88t', { body: '\n'.repeat(LONG_LINES) }), 'd-z88t').long, true);
  assert.equal(dossier(like({}), 't-gone'), null);
});
