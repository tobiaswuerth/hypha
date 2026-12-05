import assert from 'node:assert/strict';
import { test } from 'node:test';
import { span, timer, timing } from '../model.js';
import { ended, titled } from '../runs.js';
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

const SPENT = { endedAt: 0, ending: '', result: '', node: 't-tdsh', role: 'work' };

/**
 * @param {number} now
 * @param {number} minutes
 * @returns {Snapshot}
 */
function leashed(now, minutes) {
  const seen = copy();
  seen.now = now;
  seen.runs = [{ name: 'a', command: 'agent', startedAt: NOW, stop: false, minutes }];
  seen.jobs = [
    { ...SPENT, n: 4, name: 'a', startedAt: NOW },
    { ...SPENT, n: 3, name: 'b', startedAt: NOW - 600, endedAt: NOW - 300, result: 'concluded' },
    { ...SPENT, n: 2, name: 'c', startedAt: NOW - 600 },
  ];
  return seen;
}

test('a time reads as minutes and seconds, or as seconds, minutes or hours', () => {
  assert.deepEqual([0, 5, 65, 600, -3].map(timer), ['0:00', '0:05', '1:05', '10:00', '0:00']);
  assert.deepEqual([0, 12, 59.6, 60, 3599, 3600, 7300, -1].map(span), [
    '0 s',
    '12 s',
    '1 min',
    '1 min',
    '59 min',
    '1 h',
    '2 h',
    '0 s',
  ]);
});

test('a run is timed against the minutes of its role, and warns in its last fifth', () => {
  assert.deepEqual(timing(leashed(NOW + 65, 5), 4), {
    text: '1:05 of 5 min · 4 min left',
    value: 65,
    max: 300,
    late: false,
    live: true,
  });
  assert.deepEqual(timing(leashed(NOW + 240, 5), 4), {
    text: '4:00 of 5 min · 1 min left',
    value: 240,
    max: 300,
    late: true,
    live: true,
  });
  assert.deepEqual(timing(leashed(NOW + 239, 5), 4).late, false);
  assert.deepEqual(timing(leashed(NOW + 400, 5), 4), {
    text: '6:40 of 5 min · out of time',
    value: 300,
    max: 300,
    late: true,
    live: true,
  });
  assert.deepEqual(timing(leashed(NOW - 5, 5), 4), {
    text: '0:00 of 5 min · 5 min left',
    value: 0,
    max: 300,
    late: false,
    live: true,
  });
});

test('a run whose role has no minutes, or that ended, or that no one knows, is told in words', () => {
  const none = { value: 0, max: 0, late: false };
  assert.deepEqual(timing(leashed(NOW + 180, 0), 4), { ...none, text: 'running for 3 min', live: true });
  assert.deepEqual(timing(leashed(NOW + 180, 5), 3), { ...none, text: 'concluded after 5 min', live: false });
  assert.deepEqual(timing(leashed(NOW + 180, 5), 2), { ...none, text: 'ended without a word', live: false });
  assert.deepEqual(timing(leashed(NOW + 180, 5), 99), { ...none, text: '', live: false });
});

test('a run is told by who runs it, in which role and on what, and by its number when it is gone', () => {
  const seen = leashed(NOW, 5);
  assert.deepEqual(titled(seen, 4), { name: 'a', role: 'work', node: 't-tdsh' });
  assert.deepEqual(titled(seen, 99), { name: 'run 99', role: '', node: '' });
  assert.deepEqual(
    [4, 3, 99].map((n) => ended(seen, n)),
    [false, true, false],
  );
});
