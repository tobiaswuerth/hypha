import assert from 'node:assert/strict';
import { test } from 'node:test';
import { meter } from '../cells.js';
import { nesting, running, under } from '../homes.js';
import { like, sample } from './fake.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */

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
 * @param {string} status
 * @returns {GraphNode}
 */
function made(template, id, seq, status = found(template).status) {
  return { ...found(template), id, createdSeq: 500 + seq, claim: null, status };
}

/**
 * @param {GraphNode[]} nodes
 * @param {string[][]} links
 * @returns {Snapshot}
 */
function with_(nodes, links) {
  return like({
    nodes: [...sample.nodes, ...nodes],
    links: [
      ...sample.links,
      ...links.map(([source = '', relation = '', target = '']) => ({ source, relation, target, label: '' })),
    ],
  });
}

/** @param {Snapshot} snapshot */
function drawn(snapshot) {
  const { goals, parent } = nesting(snapshot);
  return goals.map((goal) => `${goal.id} in ${parent.get(goal.id) || 'none'}`);
}

test('a task is at home in the goal it is part of, through the tasks it is part of, and one that is part of none in no goal', () => {
  const snapshot = with_(
    [made('t-tdsh', 't-part', 1), made('t-tdsh', 't-free', 2)],
    [
      ['t-part', 'part_of', 't-z88t'],
      ['t-free', 'derived_from', 't-wy7d'],
    ],
  );
  const { home } = nesting(snapshot);
  assert.deepEqual(
    ['t-wy7d', 't-cvzs', 't-z88t', 't-part', 't-tdsh', 't-free'].map((id) => home.get(id)),
    ['g-z88t', 'g-z88t', 'g-z88t', 'g-z88t', '', ''],
  );
});

test('the open goals are drawn, oldest first, each sub-goal inside its parent whatever its state, and a closed goal on its own is not', () => {
  const snapshot = with_(
    [
      made('g-z88t', 'g-sub1', 1),
      made('g-z88t', 'g-sub2', 2, 'met'),
      made('g-z88t', 'g-done', 3, 'met'),
      made('g-z88t', 'g-late', 4),
      made('t-tdsh', 't-gone', 5, 'done'),
      made('g-z88t', 'g-past', 6, 'dropped'),
      made('t-tdsh', 't-past', 7, 'done'),
    ],
    [
      ['g-sub1', 'part_of', 'g-z88t'],
      ['g-sub2', 'part_of', 'g-sub1'],
      ['g-late', 'part_of', 'g-done'],
      ['t-gone', 'part_of', 'g-done'],
      ['t-past', 'part_of', 'g-past'],
    ],
  );
  assert.deepEqual(drawn(snapshot), [
    'g-z88t in none',
    'g-wy7d in none',
    'g-sub1 in g-z88t',
    'g-sub2 in g-sub1',
    'g-done in none',
    'g-late in g-done',
  ]);
  assert.equal(nesting(snapshot).home.get('t-gone'), 'g-done');
  assert.equal(nesting(snapshot).home.has('t-past'), false);
});

test('goals that are part of each other in a loop each stand on their own, and do not hang the walk up', () => {
  const snapshot = with_(
    [
      made('g-z88t', 'g-loop1', 1),
      made('g-z88t', 'g-loop2', 2),
      made('g-z88t', 'g-self', 3),
      made('t-tdsh', 't-loop', 4),
    ],
    [
      ['g-loop1', 'part_of', 'g-loop2'],
      ['g-loop2', 'part_of', 'g-loop1'],
      ['g-self', 'part_of', 'g-self'],
      ['t-loop', 'part_of', 'g-loop1'],
    ],
  );
  assert.deepEqual(drawn(snapshot).slice(2), ['g-loop1 in none', 'g-loop2 in none', 'g-self in none']);
  const first = snapshot.nodes.find((one) => one.id === 'g-loop1') ?? found('g-z88t');
  assert.deepEqual(
    under(snapshot, first).map((task) => task.id),
    ['t-loop'],
  );
});

test('the tasks under a goal are those of its sub-goals too, and a goal with no task under it has none', () => {
  const snapshot = with_(
    [made('g-z88t', 'g-sub1', 1), made('t-tdsh', 't-deep', 2)],
    [
      ['g-sub1', 'part_of', 'g-z88t'],
      ['t-deep', 'part_of', 'g-sub1'],
    ],
  );
  assert.deepEqual(
    under(snapshot, found('g-z88t'))
      .map((task) => task.id)
      .sort((one, other) => one.localeCompare(other)),
    ['t-cvzs', 't-deep', 't-wy7d', 't-z88t'],
  );
  assert.deepEqual(under(sample, found('g-wy7d')), []);
});

test('the running tasks are counted for their goal and for every goal above it', () => {
  const snapshot = with_(
    [made('g-z88t', 'g-sub1', 1), made('t-tdsh', 't-deep', 2)],
    [
      ['g-sub1', 'part_of', 'g-z88t'],
      ['t-deep', 'part_of', 'g-sub1'],
    ],
  );
  snapshot.states['t-deep'] = { name: 'running', ids: [], by: 'b', count: 0 };
  assert.deepEqual(
    [...running(snapshot)].sort(([one], [other]) => one.localeCompare(other)),
    [
      ['g-sub1', 1],
      ['g-z88t', 2],
    ],
  );
  assert.deepEqual([...running(sample)], [['g-z88t', 1]]);
  assert.deepEqual([...running(like({ states: {} }))], []);
});

test('the nesting of a plan is found once, however many goals, sub-goals and tasks ask for it', () => {
  const nodes = Array.from({ length: 60 }, (_, at) => made('g-z88t', `g-${String(at).padStart(4, '0')}`, at));
  const tasks = nodes.map((_, at) => made('t-tdsh', `t-${String(at).padStart(4, '0')}`, 100 + at));
  const links = [
    ...nodes.map((one) => [one.id, 'part_of', 'g-z88t']),
    ...tasks.map((one, at) => [one.id, 'part_of', nodes[at]?.id ?? '']),
  ];
  const snapshot = with_([...nodes, ...tasks], links);
  const before = meter.homes;
  for (const goal of nodes) {
    under(snapshot, goal);
  }
  running(snapshot);
  nesting(snapshot);
  assert.equal(meter.homes - before, 1);
  assert.equal(nesting(snapshot), nesting(snapshot));
});
