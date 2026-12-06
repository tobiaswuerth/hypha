import assert from 'node:assert/strict';
import { test } from 'node:test';
import { needs } from '../model.js';
import fixture from './fixture.json' with { type: 'json' };

/** @typedef {import('../types.js').Snapshot} Snapshot */

/** @type {Snapshot} */
const sample = fixture;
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
