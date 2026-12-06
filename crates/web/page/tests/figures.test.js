import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chipOf, endingShares, lasted, liveOf, playbookLine, statsLine } from '../figures.js';
import { like } from './fake.js';

/** @typedef {import('../types.js').Bound} Bound */
/** @typedef {import('../types.js').Playbook} Playbook */
/** @typedef {import('../types.js').RoleStats} RoleStats */

/**
 * @param {Partial<Bound>} changes
 * @returns {Bound}
 */
function bound(changes) {
  return {
    key: 'reviews',
    value: 2,
    unit: 'count',
    source: 'policy',
    editable: true,
    least: 0,
    most: 10,
    meaning: 'review runs a finding gets before it stays unverified',
    ...changes,
  };
}

test('a chip names the limit and its value, in the unit a reader thinks in', () => {
  assert.equal(chipOf(bound({})).text, 'reviews 2');
  assert.equal(chipOf(bound({ key: 'plan_seconds', unit: 'seconds', value: 600 })).text, 'plan 10 min');
  assert.equal(chipOf(bound({ key: 'idle_seconds', unit: 'seconds', value: 86_400 })).text, 'idle 24 h');
  assert.equal(chipOf(bound({ key: 'summary_after', value: 10 })).text, 'summary after 10');
  assert.equal(
    chipOf(bound({ key: 'run_beat', unit: 'milliseconds', value: 1000, source: 'fixed' })).text,
    'run beat 1 s',
  );
  assert.equal(chipOf(bound({ key: 'minutes', unit: 'minutes', value: 5, source: 'role' })).text, 'minutes 5 min');
});

test('a chip says whether it can be edited, and a fixed one says why it cannot', () => {
  const open = chipOf(bound({}));
  assert.equal(open.editable, true);
  assert.equal(open.title, 'review runs a finding gets before it stays unverified (0 to 10)');
  const fixed = chipOf(
    bound({ key: 'beat', unit: 'seconds', value: 3, source: 'fixed', editable: false, least: 3, most: 3 }),
  );
  assert.equal(fixed.editable, false);
  assert.ok(fixed.title.includes('fixed'));
});

test('a time is told in the two units that read best', () => {
  assert.equal(lasted(0), '0 s');
  assert.equal(lasted(45.4), '45 s');
  assert.equal(lasted(200), '3 min 20 s');
  assert.equal(lasted(180), '3 min');
  assert.equal(lasted(7260), '2 h 1 min');
  assert.equal(lasted(7200), '2 h');
});

test('the figures of a role read as runs, live runs and times, or say that it has not run', () => {
  /** @type {RoleStats} */
  const none = { role: 'plan', runs: 0, live: 0, endings: [], meanSeconds: 0, medianSeconds: 0 };
  assert.deepEqual(statsLine(none), ['no run yet', '']);
  const some = { ...none, runs: 12, live: 2, meanSeconds: 200, medianSeconds: 90 };
  assert.deepEqual(statsLine(some), ['12 runs · 2 live', 'mean 3 min 20 s · median 1 min 30 s']);
  assert.deepEqual(statsLine({ ...some, runs: 1, live: 0 }), ['1 run', 'mean 3 min 20 s · median 1 min 30 s']);
});

test('the endings of a role become shares of its runs that sum to one, each toned by what it left', () => {
  /** @type {RoleStats} */
  const stats = {
    role: 'work',
    runs: 4,
    live: 0,
    endings: [
      { result: 'concluded', count: 2 },
      { result: 'returned', count: 1 },
      { result: 'silent', count: 1 },
    ],
    meanSeconds: 0,
    medianSeconds: 0,
  };
  const shares = endingShares(stats);
  assert.deepEqual(
    shares.map((one) => [one.result, one.share, one.tone]),
    [
      ['concluded', 0.5, 'kept'],
      ['returned', 0.25, 'lost'],
      ['silent', 0.25, 'silent'],
    ],
  );
  assert.deepEqual(endingShares({ ...stats, endings: [] }), []);
});

test('the live runs of a role come from the look, each with the colour of its agent', () => {
  /** @type {import('../types.js').Run[]} */
  const runs = [
    { name: 'a1', command: '', startedAt: 10, stop: false, minutes: 5 },
    { name: 'a2', command: '', startedAt: 20, stop: false, minutes: 5 },
  ];
  /** @type {import('../types.js').Job[]} */
  const jobs = [
    { n: 1, name: 'a1', role: 'work', node: '', startedAt: 10, endedAt: 0, ending: '', result: '' },
    { n: 2, name: 'a2', role: 'plan', node: '', startedAt: 20, endedAt: 0, ending: '', result: '' },
    { n: 3, name: 'a3', role: 'work', node: '', startedAt: 5, endedAt: 30, ending: '', result: 'concluded' },
  ];
  const seen = like({ runs, jobs });
  assert.deepEqual(liveOf(seen, 'work', { a1: 3, a2: 4 }), [{ name: 'a1', hue: 3 }]);
  assert.deepEqual(liveOf(seen, 'plan', { a1: 3 }), [{ name: 'a2', hue: 0 }]);
  assert.deepEqual(liveOf(seen, 'tidy', {}), []);
});

test('a playbook reads as what it holds, and a broken one as its problem', () => {
  /** @type {Playbook} */
  const book = {
    name: 'calm',
    default: false,
    problem: '',
    policy: { reviews: 3, tasks: 2 },
    drive: { agents: 2, runs: null, checkSeconds: 90, model: 'small' },
    roles: ['work'],
  };
  assert.equal(playbookLine(book), '2 limits · agents 2 · check 1 min 30 s · model small · roles: work');
  assert.equal(
    playbookLine({ ...book, drive: { ...book.drive, runs: 40 } }),
    '2 limits · agents 2 · runs 40 · check 1 min 30 s · model small · roles: work',
  );
  assert.equal(
    playbookLine({
      ...book,
      policy: {},
      drive: { agents: null, runs: null, checkSeconds: null, model: null },
      roles: [],
    }),
    'holds nothing',
  );
  assert.equal(playbookLine({ ...book, problem: 'line 2: no value' }), 'line 2: no value');
  assert.equal(
    playbookLine({ ...book, drive: { ...book.drive, model: '' } }),
    '2 limits · agents 2 · check 1 min 30 s · roles: work',
  );
});
