import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HUMAN, held } from '../model.js';
import { needs, noted, planning, workers } from '../needs.js';
import fixture from './fixture.json' with { type: 'json' };

/** @typedef {import('../types.js').Snapshot} Snapshot */

/** @type {Snapshot} */
const sample = fixture;
const NOW = sample.now;
const DECIDED = /decided: keep the parser\nunsure: the index$/u;
const ASKED = [{ id: 'q-z88t' }, ' "Which database do we target first?" asked by a'];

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
    subject: ASKED,
    command: 'hypha add decision "<answer>" --link answers:q-z88t',
    question: 'q-z88t',
  });
  assert.equal(told[1]?.question, '');
  assert.equal(told[1]?.command, 'hypha update f-wy7d --refs <file#L10-20>');
});

test('a question to the human is asked at once, driven or not, and one to all only while driven', () => {
  const driven = copy();
  driven.drive.on = true;
  assert.deepEqual(needs(driven)[0]?.subject, ASKED);
  const everyone = copy();
  node(everyone, 'q-z88t').recipient = 'all';
  assert.deepEqual(
    needs(everyone).map((need) => need.label),
    ['EVIDENCE', 'VERIFY', 'UNTESTED'],
  );
  everyone.drive.on = true;
  assert.deepEqual(needs(everyone)[0]?.subject, ASKED);
});

test('a task that stays stuck after a planning round is listed with the concerns as a task to open, split or drop', () => {
  const stuck = copy();
  stuck.concerns.push({
    trouble: 'STUCK',
    subject: 't-tdsh "Profile the importer" · 2 runs without a result, and a planning round left it as it was',
    command:
      'hypha add task "<part>" --parent t-tdsh --criterion "<how to tell>", or hypha update t-tdsh --status dropped',
    asking: true,
  });
  const listed = needs(stuck).find((need) => need.label === 'STUCK');
  assert.deepEqual(listed?.subject[0], { id: 't-tdsh' });
  assert.equal(listed?.question, '');
  assert.ok(listed?.command.includes('--status dropped'));
});

test('a finding or a mark that a driven project does not ask the human about stays out of Needs you', () => {
  const quiet = copy();
  for (const concern of quiet.concerns) {
    concern.asking = concern.trouble !== 'VERIFY';
  }
  assert.deepEqual(
    needs(quiet).map((need) => need.label),
    ['QUESTION', 'EVIDENCE', 'UNTESTED'],
  );
  assert.deepEqual(
    sample.concerns.map((concern) => concern.trouble),
    ['EVIDENCE', 'VERIFY', 'UNTESTED'],
  );
});

test('a task is held while it is claimed by someone', () => {
  const claimed = node(sample, 't-wy7d');
  assert.equal(held(claimed), true);
  assert.equal(held({ ...claimed, claim: null }), false);
  assert.equal(held(node(sample, 't-z88t')), false);
});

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

test('who plans reads while the planning lease lasts', () => {
  const planned = copy();
  assert.equal(planning(planned), '');
  planned.planner = { owner: 'p', until: NOW + 600 };
  assert.equal(planning(planned), 'p plans what comes next, 10 min left');
  planned.planner.until = NOW;
  assert.equal(planning(planned), '');
});
