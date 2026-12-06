import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { like, sample } from './fake.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const GOAL = 'g-z88t';
const OTHER = 'g-wy7d';
const ACROSS = 5;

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
function spawned(template, id, seq, status = 'open') {
  return { ...found(template), id, title: `Title of ${id}`, createdSeq: 600 + seq, claim: null, status };
}

/** @param {string} seed */
function dice(seed) {
  let state = [...seed].reduce((sum, character) => sum * 31 + character.charCodeAt(0), 7) % 4294967296;
  return () => {
    state = (state * 1664525 + 1013904223) % 4294967296;
    return state / 4294967296;
  };
}

/** @param {Snapshot} snapshot */
function mapOf(snapshot) {
  const made = chart(snapshot, {}, ACROSS);
  return {
    keys: made.spots.map((spot) => spot.key),
    wires: made.wires.map((wire) => `${wire.from.key} > ${wire.to.key}`),
    tones: new Map(made.wires.map((wire) => [`${wire.from.key} > ${wire.to.key}`, wire.tone])),
  };
}

/**
 * @param {GraphNode[]} tasks
 * @param {string[][]} links
 * @returns {Snapshot}
 */
function holding(tasks, links) {
  return like({
    nodes: [found(GOAL), found(OTHER), ...tasks, spawned('g-z88t', 'g-sub1', 1)],
    links: [
      ...links.map(([source = '', relation = '', target = '']) => ({ source, relation, target, label: '' })),
      { source: 'g-sub1', relation: 'part_of', target: GOAL, label: '' },
    ],
    blocked: [],
    states: {},
  });
}

test('a wait between a task of a sub-goal and a task of its parent is a wire between the two tasks, also where it closes a loop', () => {
  const tasks = ['t-s1', 't-s2', 't-top'].map((id, at) => spawned('t-tdsh', id, 10 + at));
  const snapshot = holding(tasks, [
    ['t-s1', 'part_of', 'g-sub1'],
    ['t-s2', 'part_of', 'g-sub1'],
    ['t-top', 'part_of', GOAL],
    ['t-s1', 'blocks', 't-top'],
    ['t-top', 'blocks', 't-s2'],
  ]);
  const { wires } = mapOf(snapshot);
  assert.ok(wires.includes('t-s1 > t-top'));
  assert.ok(wires.includes('t-top > t-s2'));
  assert.ok(!wires.some((wire) => wire.includes('group:')));
});

test('tasks that wait on each other in a real loop are both waits on the map', () => {
  const tasks = ['t-a', 't-b'].map((id, at) => spawned('t-tdsh', id, 10 + at));
  const snapshot = holding(tasks, [
    ['t-a', 'part_of', GOAL],
    ['t-b', 'part_of', GOAL],
    ['t-a', 'blocks', 't-b'],
    ['t-b', 'blocks', 't-a'],
  ]);
  const { wires } = mapOf(snapshot);
  assert.ok(wires.includes('t-a > t-b'));
  assert.ok(wires.includes('t-b > t-a'));
});

test('a wait across two goals is an ordinary wire, settled once its blocker is done, and none runs from a task the map leaves out', () => {
  const tasks = ['t-mine', 't-done', 't-theirs', 't-gone'].map((id, at) =>
    spawned('t-tdsh', id, 10 + at, id === 't-done' ? 'done' : 'open'),
  );
  const snapshot = holding(tasks, [
    ['t-mine', 'part_of', GOAL],
    ['t-done', 'part_of', GOAL],
    ['t-theirs', 'part_of', OTHER],
    ['t-gone', 'part_of', 'g-closed'],
    ['t-mine', 'blocks', 't-theirs'],
    ['t-done', 'blocks', 't-theirs'],
    ['t-gone', 'blocks', 't-theirs'],
  ]);
  snapshot.nodes.push(spawned('g-z88t', 'g-closed', 30, 'met'));
  const { keys, tones } = mapOf(snapshot);
  assert.equal(tones.get('t-mine > t-theirs'), 'waiting');
  assert.equal(tones.get('t-done > t-theirs'), 'settled');
  assert.ok(!keys.includes('t-gone'));
  assert.ok(![...tones.keys()].some((wire) => wire.startsWith('t-gone')));
});

test('in many random plans every wait between two drawn tasks, in a goal, a sub-goal, another goal or none, is a wire between them', () => {
  const next = dice('waits');
  for (let trial = 0; trial < 40; trial += 1) {
    const count = 8;
    const where = [GOAL, 'g-sub1', OTHER, ''];
    const tasks = Array.from({ length: count }, (_, at) =>
      spawned('t-tdsh', `t-${String(at).padStart(2, '0')}`, 10 + at, next() < 0.25 ? 'done' : 'open'),
    );
    const home = tasks.map(() => where[Math.floor(next() * where.length)] ?? '');
    const blocks = Array.from({ length: 10 }, () => [Math.floor(next() * count), Math.floor(next() * count)]).filter(
      ([from, to]) => from !== to,
    );
    const links = [
      ...tasks.flatMap((one, at) => (home[at] === '' ? [] : [[one.id, 'part_of', String(home[at])]])),
      ...blocks.map(([from = 0, to = 0]) => [tasks[from]?.id ?? '', 'blocks', tasks[to]?.id ?? '']),
    ];
    const { keys, wires } = mapOf(holding(tasks, links));
    const faults = blocks.flatMap(([from = 0, to = 0]) => {
      const [one, other] = [tasks[from]?.id ?? '', tasks[to]?.id ?? ''];
      return [
        ...(keys.includes(one) && keys.includes(other) ? [] : [`${trial}: ${one} and ${other} are not both drawn`]),
        ...(wires.includes(`${one} > ${other}`) ? [] : [`${trial}: no wire ${one} > ${other}`]),
      ];
    });
    assert.deepEqual(faults, []);
  }
});
