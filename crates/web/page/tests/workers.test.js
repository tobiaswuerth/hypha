import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HUMAN } from '../model.js';
import { noted, outline, planning, workers } from '../runs.js';
import fixture from './fixture.json' with { type: 'json' };

/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('../types.js').GraphNode} GraphNode */

/** @type {Snapshot} */
const sample = fixture;
const NOW = sample.now;

/** @returns {Snapshot} */
function copy() {
  return structuredClone(sample);
}

const DECIDED = /decided: keep the parser\nunsure: the index$/u;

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

test('a checkpoint reads as its age and the notes it has', () => {
  const [checkpoint] = sample.checkpoints;
  assert.equal(noted(undefined, NOW), 'no checkpoint yet');
  assert.equal(
    noted(checkpoint, NOW + 120),
    'checkpoint 2 min ago\ndone: timed the parser and the inserts\nremaining: profile the index rebuild',
  );
  assert.ok(checkpoint);
  const full = { ...checkpoint, decisions: 'keep the parser', uncertain: 'the index' };
  assert.match(noted(full, NOW), DECIDED);
});

test('the agents read newest first with their work; an owner who never called shows, the human only with work', () => {
  const crowd = copy();
  crowd.now = NOW + 2 * 86_400;
  crowd.agents.push({ name: 'c', lastAt: NOW - 86_400 });
  const idle = structuredClone(crowd);
  idle.agents.push({ name: HUMAN, lastAt: NOW });
  assert.deepEqual(
    workers(idle).map((worker) => worker.name),
    ['a', 'b', 'c'],
  );
  const tidy = node(crowd, 't-tdsh');
  tidy.status = 'claimed';
  tidy.claim = { owner: HUMAN, leaseUntil: NOW + 60, takenAt: NOW + 30 };
  const seen = workers(crowd);
  assert.deepEqual(
    seen.map((worker) => [worker.name, worker.quiet, worker.work.length]),
    [
      ['human', false, 1],
      ['a', false, 1],
      ['b', true, 0],
      ['c', true, 0],
    ],
  );
  const [work] = seen[1]?.work ?? [];
  assert.equal(work?.lease, 'reservation ran out 1 d ago');
  assert.equal(work?.lapsed, true);
  assert.equal(seen[0]?.seen, 'last call 1 d ago');
  const fresh = workers(sample);
  assert.equal(fresh[0]?.work[0]?.lease, 'reserved for 1 h more');
  assert.equal(fresh[0]?.work[0]?.lapsed, false);
});

test('who plans reads while the planning lease lasts', () => {
  const planned = copy();
  assert.equal(planning(planned), '');
  planned.planner = { owner: 'p', until: NOW + 600 };
  assert.equal(planning(planned), 'p plans what comes next, 10 min left');
  planned.planner.until = NOW;
  assert.equal(planning(planned), '');
});

test('a run shows on its agent with its job, and an agent whose run ended leaves the list', () => {
  const running = copy();
  running.now = NOW + 2 * 86_400;
  running.runs = [
    { name: 'b', command: 'agent', startedAt: running.now - 300, stop: false, minutes: 5 },
    { name: 'r', command: 'helper --auto', startedAt: running.now - 60, stop: true, minutes: 5 },
  ];
  const job = { n: 4, name: 'b', role: 'work', node: 't-tdsh', startedAt: running.now - 300, endedAt: 0 };
  const over = { n: 3, name: 'c', role: 'plan', node: '', startedAt: NOW, endedAt: NOW + 60 };
  running.jobs = [
    { ...job, ending: '', result: '' },
    { ...over, ending: 'c ended with exit code 0', result: 'planned' },
  ];
  running.agents.push({ name: 'c', lastAt: NOW + 60 });
  assert.deepEqual(
    workers(running).map((worker) => [worker.name, worker.quiet]),
    [
      ['r', false],
      ['a', false],
      ['b', false],
    ],
  );
});

test('processes are indented by how many of the others they descend from, and a cycle ends the climb', () => {
  const at = (/** @type {number} */ pid, /** @type {number} */ parent) => ({
    pid,
    parent,
    name: `p${pid}`,
    seconds: pid,
  });
  assert.deepEqual(
    outline([at(10, 1), at(11, 10), at(12, 11), at(13, 10)]).map((one) => [one.pid, one.depth]),
    [
      [10, 0],
      [11, 1],
      [12, 2],
      [13, 1],
    ],
  );
  assert.deepEqual(
    outline([at(20, 21), at(21, 20)]).map((one) => one.depth),
    [1, 1],
  );
  assert.deepEqual(outline([at(30, 30)]), [{ pid: 30, name: 'p30', seconds: 30, depth: 0 }]);
  assert.deepEqual(outline([]), []);
});
