import assert from 'node:assert/strict';
import { test } from 'node:test';
import { meter } from '../cells.js';
import { aimsOf, homes, LOOSE, NOGOAL, running, subgoals, under } from '../homes.js';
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
 * @returns {GraphNode}
 */
function made(template, id, seq) {
  return { ...found(template), id, createdSeq: 500 + seq, claim: null };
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

test('a task is at home in the goal it is part of, and one that is part of none stands in no goal', () => {
  const home = homes(sample);
  assert.deepEqual(
    ['t-wy7d', 't-cvzs', 't-z88t', 't-tdsh'].map((id) => home.get(id)),
    ['g-z88t', 'g-z88t', 'g-z88t', NOGOAL],
  );
});

test('a task of no goal is at home where it follows from, through a finding, another such task or the goal itself', () => {
  const snapshot = with_(
    [
      made('t-tdsh', 't-aaaa', 1),
      made('t-tdsh', 't-bbbb', 2),
      made('t-tdsh', 't-cccc', 3),
      made('t-tdsh', 't-dddd', 4),
      made('t-tdsh', 't-ffff', 5),
    ],
    [
      ['t-aaaa', 'derived_from', 'f-z88t'],
      ['t-bbbb', 'derived_from', 't-aaaa'],
      ['t-cccc', 'derived_from', 'g-wy7d'],
      ['t-dddd', 'derived_from', 't-eeee'],
      ['t-eeee', 'derived_from', 't-dddd'],
      ['t-ffff', 'derived_from', 'd-z88t'],
    ],
  );
  const home = homes(snapshot);
  assert.deepEqual(
    ['t-aaaa', 't-bbbb', 't-cccc', 't-dddd', 't-ffff'].map((id) => home.get(id)),
    ['g-z88t', 'g-z88t', 'g-wy7d', NOGOAL, NOGOAL],
  );
});

test('a goal that is part of another is its sub-goal, and the tasks under it count for both', () => {
  const snapshot = with_(
    [
      made('g-z88t', 'g-sub1', 1),
      made('g-z88t', 'g-sub2', 2),
      made('g-z88t', 'g-sub0', 0),
      made('t-tdsh', 't-deep', 3),
      made('t-tdsh', 't-near', 4),
    ],
    [
      ['g-sub0', 'part_of', 'g-z88t'],
      ['g-sub1', 'part_of', 'g-z88t'],
      ['g-sub2', 'part_of', 'g-sub1'],
      ['t-deep', 'part_of', 'g-sub2'],
      ['t-near', 'part_of', 'g-sub1'],
    ],
  );
  const top = found('g-z88t');
  assert.deepEqual(
    subgoals(snapshot, top).map((goal) => goal.id),
    ['g-sub0', 'g-sub1'],
  );
  assert.deepEqual(
    subgoals(snapshot, snapshot.nodes.find((one) => one.id === 'g-sub1') ?? top).map((goal) => goal.id),
    ['g-sub2'],
  );
  assert.deepEqual(
    under(snapshot, top)
      .map((task) => task.id)
      .sort((one, other) => one.localeCompare(other)),
    ['t-cvzs', 't-deep', 't-near', 't-wy7d', 't-z88t'],
  );
  assert.deepEqual(
    under(snapshot, snapshot.nodes.find((one) => one.id === 'g-sub2') ?? top).map((task) => task.id),
    ['t-deep'],
  );
});

test('a goal with no task under it has none', () => {
  assert.deepEqual(under(sample, found('g-wy7d')), []);
});

test('goals that are part of each other in a loop do not hang the walk up', () => {
  const snapshot = with_(
    [made('g-z88t', 'g-loop1', 1), made('g-z88t', 'g-loop2', 2), made('t-tdsh', 't-loop', 3)],
    [
      ['g-loop1', 'part_of', 'g-loop2'],
      ['g-loop2', 'part_of', 'g-loop1'],
      ['t-loop', 'part_of', 'g-loop1'],
    ],
  );
  const first = snapshot.nodes.find((one) => one.id === 'g-loop1') ?? found('g-z88t');
  assert.deepEqual(
    under(snapshot, first).map((task) => task.id),
    ['t-loop'],
  );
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

test('the goals are the real ones first and a goal for what has none last, and only when something has none', () => {
  const all = aimsOf(sample, '');
  assert.deepEqual(
    all.goals.map((goal) => goal.id),
    ['g-z88t', 'g-wy7d', NOGOAL],
  );
  assert.equal(all.chosen?.id, 'g-z88t');
  assert.equal(aimsOf(sample, NOGOAL).chosen, LOOSE);
  assert.equal(aimsOf(sample, 'g-z88t').chosen?.id, 'g-z88t');
  assert.equal(aimsOf(sample, 'g-none').chosen?.id, 'g-z88t');
  const tidy = with_([], [['t-tdsh', 'part_of', 'g-z88t']]);
  assert.deepEqual(
    aimsOf(tidy, '').goals.map((goal) => goal.id),
    ['g-z88t', 'g-wy7d'],
  );
  const bare = like({ nodes: sample.nodes.filter((one) => one.kind !== 'goal'), links: [] });
  assert.equal(aimsOf(bare, '').chosen, LOOSE);
  assert.equal(aimsOf(like({ nodes: [], links: [] }), '').chosen, null);
});

/** @param {number} count */
function derivedChain(count) {
  const tasks = Array.from({ length: count }, (_, at) => made('t-tdsh', `t-${String(at).padStart(4, '0')}`, at));
  const links = tasks.slice(1).map((one, at) => ['t-' + String(at).padStart(4, '0'), 'derived_from', one.id]);
  return with_(tasks, [...links, [tasks.at(-1)?.id ?? '', 'part_of', 'g-z88t']]);
}

/**
 * @param {Snapshot} snapshot
 * @returns {number}
 */
function steps(snapshot) {
  const before = meter.homes;
  homes(snapshot);
  return meter.homes - before;
}

test('the homes of a long chain of tasks that follow each other grow in work with the chain, not with its square', () => {
  const small = steps(derivedChain(250));
  const large = steps(derivedChain(1000));
  assert.ok(small > 0);
  assert.ok(large <= 5 * small);
  assert.equal(homes(derivedChain(40)).get('t-0000'), 'g-z88t');
});

test('the homes of a plan are found once, however many goals, sub-goals and tasks ask for them', () => {
  const nodes = Array.from({ length: 60 }, (_, at) => made('g-z88t', `g-${String(at).padStart(4, '0')}`, at));
  const tasks = nodes.map((_, at) => made('t-tdsh', `t-${String(at).padStart(4, '0')}`, 100 + at));
  const links = [
    ...nodes.map((one) => [one.id, 'part_of', 'g-z88t']),
    ...tasks.map((one, at) => [one.id, 'part_of', nodes[at]?.id ?? '']),
  ];
  const snapshot = with_([...nodes, ...tasks], links);
  const top = found('g-z88t');
  const before = meter.homes;
  homes(snapshot);
  const once = meter.homes - before;
  for (const sub of subgoals(snapshot, top)) {
    under(snapshot, sub);
  }
  running(snapshot);
  aimsOf(snapshot, '');
  assert.equal(meter.homes - before, once);
  assert.equal(homes(snapshot), homes(snapshot));
});
