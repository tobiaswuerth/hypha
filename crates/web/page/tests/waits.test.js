import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { like, sample } from './fake.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const GOAL = 'g-z88t';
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

/**
 * @param {Snapshot} snapshot
 * @param {string} goal
 */
function mapOf(snapshot, goal = GOAL) {
  const made = chart(snapshot, found(goal), {}, ACROSS);
  return {
    keys: made.spots.map((spot) => spot.key),
    wires: made.wires.map((wire) => `${wire.from.key} > ${wire.to.key}`),
  };
}

/**
 * @param {GraphNode[]} tasks
 * @param {string[][]} links
 * @returns {Snapshot}
 */
function holding(tasks, links) {
  return like({
    nodes: [found(GOAL), ...tasks, spawned('g-z88t', 'g-sub1', 1)],
    links: [
      ...links.map(([source = '', relation = '', target = '']) => ({ source, relation, target, label: '' })),
      { source: 'g-sub1', relation: 'part_of', target: GOAL, label: '' },
    ],
    blocked: [],
    states: {},
  });
}

test('two waits that make a loop once a sub-goal is one box are both drawn, and the waiting task is no start', () => {
  const tasks = ['t-s1', 't-s2', 't-top'].map((id, at) => spawned('t-tdsh', id, 10 + at));
  const snapshot = holding(tasks, [
    ['t-s1', 'part_of', 'g-sub1'],
    ['t-s2', 'part_of', 'g-sub1'],
    ['t-top', 'part_of', GOAL],
    ['t-s1', 'blocks', 't-top'],
    ['t-top', 'blocks', 't-s2'],
  ]);
  const { wires } = mapOf(snapshot);
  assert.ok(wires.includes('group:g-sub1 > t-top'));
  assert.ok(wires.includes('t-top > group:g-sub1'));
  assert.ok(!wires.includes(`start:${GOAL} > t-top`));
});

test('tasks that wait on each other in a real loop are both waits on the map and neither is a start', () => {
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
  assert.deepEqual(
    wires.filter((wire) => wire.startsWith('start:') && wire.endsWith('t-a')),
    [],
  );
  assert.ok(!wires.includes(`start:${GOAL} > t-b`));
});

test('in many random plans every wait between two drawn things is a wire, and no waiting task is given a start', () => {
  const next = dice('waits');
  for (let trial = 0; trial < 40; trial += 1) {
    const count = 8;
    const where = ['goal', 'sub', 'loose'];
    const tasks = Array.from({ length: count }, (_, at) =>
      spawned('t-tdsh', `t-${String(at).padStart(2, '0')}`, 10 + at, next() < 0.25 ? 'done' : 'open'),
    );
    const home = tasks.map(() => where[Math.floor(next() * 3)]);
    const blocks = Array.from({ length: 10 }, () => [Math.floor(next() * count), Math.floor(next() * count)]).filter(
      ([from, to]) => from !== to,
    );
    const links = [
      ...tasks.flatMap((one, at) =>
        home[at] === 'loose' ? [] : [[one.id, 'part_of', home[at] === 'goal' ? GOAL : 'g-sub1']],
      ),
      ...blocks.map(([from = 0, to = 0]) => [tasks[from]?.id ?? '', 'blocks', tasks[to]?.id ?? '']),
    ];
    const { keys, wires } = mapOf(holding(tasks, links));
    const key = (/** @type {number} */ at) => {
      const id = tasks[at]?.id ?? '';
      return home[at] === 'goal' ? id : home[at] === 'sub' ? 'group:g-sub1' : `away:${id}`;
    };
    const faults = blocks.flatMap(([from = 0, to = 0]) => {
      const open = tasks[from]?.status === 'open' && tasks[to]?.status === 'open';
      const [one, other] = [key(from), key(to)];
      const both = one.startsWith('away:') && other.startsWith('away:');
      const owed = open && one !== other && !both;
      const lacking = [
        ...(owed && !(keys.includes(one) && keys.includes(other))
          ? [`${trial}: ${one} and ${other} are not both drawn`]
          : []),
        ...(owed && !wires.includes(`${one} > ${other}`) ? [`${trial}: no wire ${one} > ${other}`] : []),
        ...(owed && wires.includes(`start:${GOAL} > ${other}`) ? [`${trial}: ${other} is given a start`] : []),
      ];
      return lacking;
    });
    assert.deepEqual(faults, []);
  }
});

test('a task of another goal that is settled is no wait and gets no stand-in, and a stand-in is never a start', () => {
  const tasks = ['t-done', 't-open', 't-mine'].map((id, at) =>
    spawned('t-tdsh', id, 10 + at, id === 't-done' ? 'done' : 'open'),
  );
  const snapshot = holding(tasks, [
    ['t-mine', 'part_of', GOAL],
    ['t-done', 'blocks', 't-mine'],
    ['t-open', 'blocks', 't-mine'],
  ]);
  const { keys, wires } = mapOf(snapshot);
  assert.ok(keys.includes('away:t-open'));
  assert.ok(!keys.includes('away:t-done'));
  assert.ok(wires.includes('away:t-open > t-mine'));
  assert.ok(!wires.some((wire) => wire.startsWith(`start:${GOAL} > away:`)));
});
