import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hung, STACK_FROM } from '../notes.js';
import { like, sample } from './fake.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */

const GOAL = 'g-z88t';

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
 * @param {string[]} stated
 * @param {string[][]} links
 */
function setting(stated, links) {
  const kinds = { f: 'f-z88t', q: 'q-z88t', d: 'd-z88t', t: 't-tdsh' };
  const nodes = stated.map((id, at) => made(kinds[/** @type {keyof typeof kinds} */ (id.slice(0, 1))], id, at));
  const snapshot = like({
    nodes: [found(GOAL), found('t-wy7d'), found('t-cvzs'), ...nodes],
    links: links.map(([source = '', relation = '', target = '']) => ({ source, relation, target, label: '' })),
  });
  const tasks = snapshot.nodes.filter(
    (one) => one.kind === 'task' && one.id.startsWith('t-') && !stated.includes(one.id),
  );
  return { snapshot, tasks: [...tasks, ...nodes.filter((one) => one.kind === 'task')], goal: found(GOAL) };
}

/** @param {ReturnType<typeof hung>} items */
function shown(items) {
  return items.map((item) => [item.key, item.parent, item.owner, item.chain, item.nodes.length]);
}

test('what a task left hangs from it, one item for each note', () => {
  const { snapshot, tasks, goal } = setting(
    ['f-0001', 'q-0001'],
    [
      ['f-0001', 'derived_from', 't-wy7d'],
      ['q-0001', 'derived_from', 't-cvzs'],
    ],
  );
  assert.deepEqual(shown(hung(snapshot, tasks, [goal])), [
    ['f-0001', 't-wy7d', 't-wy7d', false, 1],
    ['q-0001', 't-cvzs', 't-cvzs', false, 1],
  ]);
});

test('notes of one kind that hang from one node pile into a stack once there are enough, named by the oldest', () => {
  assert.equal(STACK_FROM, 2);
  const { snapshot, tasks, goal } = setting(
    ['f-0001', 'f-0002', 'f-0003', 'q-0001', 'f-0004'],
    [
      ['f-0001', 'derived_from', 't-wy7d'],
      ['f-0002', 'derived_from', 't-wy7d'],
      ['f-0003', 'derived_from', 't-wy7d'],
      ['q-0001', 'derived_from', 't-wy7d'],
      ['f-0004', 'derived_from', 't-cvzs'],
    ],
  );
  const items = hung(snapshot, tasks, [goal]);
  assert.deepEqual(shown(items), [
    ['f-0001', 't-wy7d', 't-wy7d', false, 3],
    ['q-0001', 't-wy7d', 't-wy7d', false, 1],
    ['f-0004', 't-cvzs', 't-cvzs', false, 1],
  ]);
  assert.deepEqual(
    items[0]?.nodes.map((one) => one.id),
    ['f-0001', 'f-0002', 'f-0003'],
  );
});

test('a finding that a task follows from stands alone in the chain, and a note that follows it hangs from it', () => {
  const { snapshot, tasks, goal } = setting(
    ['f-0001', 'f-0002', 'f-0003'],
    [
      ['f-0001', 'derived_from', 't-wy7d'],
      ['t-z88t', 'derived_from', 'f-0001'],
      ['f-0002', 'derived_from', 'f-0001'],
      ['f-0003', 'derived_from', 't-wy7d'],
    ],
  );
  assert.deepEqual(shown(hung(snapshot, tasks, [goal])), [
    ['f-0001', 't-wy7d', 't-wy7d', true, 1],
    ['f-0002', 'f-0001', 't-wy7d', false, 1],
    ['f-0003', 't-wy7d', 't-wy7d', false, 1],
  ]);
});

test('a note of the goal hangs from the goal, also when a task follows from it, and a tied note from what it is tied to', () => {
  const { snapshot, tasks, goal } = setting(
    ['f-0001', 'd-0001', 'f-0002'],
    [
      ['f-0001', 'derived_from', GOAL],
      ['t-wy7d', 'derived_from', 'f-0001'],
      ['d-0001', 'relates', 't-cvzs'],
      ['f-0002', 'derived_from', 'f-0001'],
    ],
  );
  assert.deepEqual(shown(hung(snapshot, tasks, [goal])), [
    ['f-0001', GOAL, GOAL, false, 2],
    ['d-0001', 't-cvzs', 't-cvzs', false, 1],
  ]);
});

test('a note that follows from notes in a loop, or from nothing of the goal, is placed by its ties or not at all', () => {
  const { snapshot, tasks, goal } = setting(
    ['f-0001', 'f-0002', 'f-0003', 'f-0004'],
    [
      ['f-0001', 'derived_from', 'f-0002'],
      ['f-0002', 'derived_from', 'f-0001'],
      ['f-0001', 'supports', 't-cvzs'],
      ['f-0003', 'derived_from', 't-tdsh'],
      ['f-0004', 'derived_from', 'f-0003'],
    ],
  );
  assert.deepEqual(shown(hung(snapshot, tasks, [goal])), [['f-0001', 't-cvzs', 't-cvzs', false, 1]]);
});
