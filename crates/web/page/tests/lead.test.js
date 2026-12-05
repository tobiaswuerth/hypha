import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { like, sample } from './fake.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */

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
 * @param {string[]} tasks
 * @param {string[]} findings
 * @param {string[][]} derived
 * @returns {Snapshot}
 */
function follow(tasks, findings, derived) {
  const made = tasks.map((id, at) => ({ ...found('t-wy7d'), id, createdSeq: 100 + at }));
  const kept = findings.map((id, at) => ({ ...found('f-z88t'), id, createdSeq: 200 + at }));
  const links = [
    ...tasks.map((source) => ({ source, relation: 'part_of', target: GOAL, label: '' })),
    ...derived.map(([source = '', target = ''], at) => ({
      source,
      relation: 'derived_from',
      target,
      label: String(at),
    })),
  ];
  return like({ nodes: [found(GOAL), ...made, ...kept], links, blocked: [] });
}

/** @param {Snapshot} snapshot */
function drawn(snapshot) {
  const made = chart(snapshot, found(GOAL), {}, 5);
  const at = new Map(made.spots.map((spot) => [spot.key, spot]));
  const wires = made.wires.map((wire) => `${wire.from.key} > ${wire.to.key} ${wire.tone}`);
  return { at, wires };
}

test('a task that follows a finding of another task stands below it, with a wire from the finding', () => {
  const { at, wires } = drawn(
    follow(
      ['t-1', 't-2'],
      ['f-1'],
      [
        ['f-1', 't-1'],
        ['t-2', 'f-1'],
      ],
    ),
  );
  assert.ok(Number(at.get('t-2')?.y) > Number(at.get('t-1')?.y));
  assert.equal(at.get('f-1')?.shape, 'note');
  assert.deepEqual(wires, ['start:g-z88t > t-1 flow', 't-2 > g-z88t flow', 'f-1 > t-2 derived', 't-1 > f-1 note']);
});

test('a task that follows two tasks stands below both, and only roots hang off the start', () => {
  const { at, wires } = drawn(
    follow(
      ['t-1', 't-2', 't-3', 't-4'],
      [],
      [
        ['t-3', 't-1'],
        ['t-3', 't-2'],
        ['t-4', GOAL],
      ],
    ),
  );
  const rows = ['t-1', 't-2', 't-3'].map((id) => Number(at.get(id)?.y));
  assert.ok(Number(rows[2]) > Number(rows[0]) && Number(rows[2]) > Number(rows[1]));
  assert.deepEqual(wires, [
    'start:g-z88t > t-1 flow',
    'start:g-z88t > t-2 flow',
    'start:g-z88t > t-4 flow',
    't-4 > g-z88t flow',
    't-3 > g-z88t flow',
    't-1 > t-3 derived',
    't-2 > t-3 derived',
  ]);
});

test('what does not follow a task of the goal leaves no wire, also a task that follows its own finding', () => {
  const { wires } = drawn(
    follow(
      ['t-1', 't-2'],
      ['f-1', 'f-2', 'f-3'],
      [
        ['f-1', 't-1'],
        ['t-1', 'f-1'],
        ['t-2', 'f-2'],
        ['t-2', 'f-3'],
        ['f-3', GOAL],
      ],
    ),
  );
  assert.deepEqual(
    wires.filter((wire) => wire.endsWith('derived')),
    [],
  );
});
