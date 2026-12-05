import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { aimsOf } from '../homes.js';
import { all, like, mouse, opened, sample } from './fake.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const BATCH = /Batch the inserts/u;
const GOAL = /^g-z88t/u;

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
function spawned(template, id, seq) {
  return { ...found(template), id, title: `Title of ${id}`, createdSeq: 600 + seq, claim: null };
}

/** @param {string[][]} more */
function crossing(...more) {
  const links = [['g-sub1', 'part_of', 'g-z88t'], ['t-s1', 'part_of', 'g-sub1'], ...more].map(
    ([source = '', relation = '', target = '']) => ({ source, relation, target, label: '' }),
  );
  return like({
    nodes: [...sample.nodes, spawned('g-z88t', 'g-sub1', 1), spawned('t-tdsh', 't-s1', 2)],
    links: [...sample.links, ...links],
  });
}

/**
 * @param {Snapshot} snapshot
 * @param {string} goal
 */
function mapOf(snapshot, goal) {
  const chosen = aimsOf(snapshot, goal).chosen ?? found(goal);
  const drawn = chart(snapshot, chosen, {}, 5);
  const keys = drawn.spots.map((spot) => spot.key);
  const wires = drawn.wires.map((wire) => `${wire.from.key} > ${wire.to.key} ${wire.tone}`);
  return { drawn, keys, wires };
}

test('a task in a sub-goal that blocks a task of the parent goal is a wire from the sub-goal box to that task', () => {
  const { wires } = mapOf(crossing(['t-s1', 'blocks', 't-z88t']), 'g-z88t');
  assert.ok(wires.includes('group:g-sub1 > t-z88t waiting'));
});

test('on the map of the sub-goal that blocker waits on a stand-in for the parent task, with its id and state', () => {
  const { drawn, keys, wires } = mapOf(crossing(['t-s1', 'blocks', 't-z88t']), 'g-sub1');
  assert.ok(keys.includes('away:t-z88t'));
  assert.ok(wires.includes('t-s1 > away:t-z88t waiting'));
  const away = drawn.spots.find((spot) => spot.key === 'away:t-z88t');
  assert.equal(away?.shape, 'away');
  assert.equal(away?.id, 't-z88t');
  assert.equal(away?.caption, 'waits on t-wy7d');
  assert.match(String(away?.hint), BATCH);
});

test('a task of no goal that waits on a task of a goal, or is waited on by one, shows that wait on both maps', () => {
  const snapshot = like({
    links: [
      ...sample.links,
      { source: 't-wy7d', relation: 'blocks', target: 't-tdsh', label: '' },
      { source: 't-tdsh', relation: 'blocks', target: 't-cvzs', label: '' },
    ],
  });
  const goal = mapOf(snapshot, 'g-z88t');
  assert.ok(goal.keys.includes('away:t-tdsh'));
  assert.ok(goal.wires.includes('t-wy7d > away:t-tdsh waiting'));
  assert.ok(goal.wires.includes('away:t-tdsh > t-cvzs waiting'));
  const loose = mapOf(snapshot, 'no-goal');
  assert.deepEqual(
    loose.keys.filter((key) => key.startsWith('away:')).sort((one, other) => one.localeCompare(other)),
    ['away:t-cvzs', 'away:t-wy7d'],
  );
  assert.ok(loose.wires.includes('away:t-wy7d > t-tdsh waiting'));
  assert.ok(loose.wires.includes('t-tdsh > away:t-cvzs waiting'));
});

test('a wait between two tasks that this map draws neither of adds no stand-in', () => {
  const apart = like({
    links: [...sample.links, { source: 't-tdsh', relation: 'blocks', target: 't-z88t', label: '' }],
  });
  const { keys } = mapOf(apart, 'g-wy7d');
  assert.deepEqual(
    keys.filter((key) => key.startsWith('away:')),
    [],
  );
});

test('a click on a stand-in opens the map of its task and centres it there, without asking for the task', async () => {
  const snapshot = crossing(['t-s1', 'blocks', 't-z88t']);
  const page = await opened({ '/api/look': () => ({ body: snapshot }) });
  await mouse(page.window, '#map-body .spot.group', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.equal(all(page.window, '#goals-body .tabs .on').length, 1);
  await mouse(page.window, '#map-body .spot.away', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.match(String(all(page.window, '#goals-body .tabs .on')[0]), GOAL);
  assert.deepEqual(page.sent('/api/show'), []);
  assert.equal(page.window.document.querySelectorAll('#map-body .spot.task[data-key="t-z88t"]').length, 1);
});
