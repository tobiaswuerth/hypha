import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HUES } from '../model.js';
import { cards, holders, hued, timing } from '../cards.js';
import { like, sample } from './fake.js';

const NOW = sample.now;
const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', startedAt: NOW - 300, endedAt: 0, ending: '', result: '' };
const RUN = { name: 'a', command: 'agent', startedAt: NOW - 300, stop: false, minutes: 5 };
const [A, B, C] = [
  { run: RUN, job: JOB },
  { run: { ...RUN, name: 'b', startedAt: NOW - 200 }, job: { ...JOB, n: 4, name: 'b', startedAt: NOW - 200 } },
  { run: { ...RUN, name: 'c', startedAt: NOW - 100 }, job: { ...JOB, n: 5, name: 'c', startedAt: NOW - 100 } },
];
const ENDED = { ...JOB, n: 2, name: 'z', startedAt: NOW - 900, endedAt: NOW - 600, result: 'concluded' };

/** @param {{ run: typeof RUN, job: typeof JOB }[]} live */
function having(live, extra = {}) {
  return like({ runs: live.map((one) => one.run), jobs: live.map((one) => one.job), ...extra });
}

test('the live runs take colours in the order they started, the lowest free one first', () => {
  assert.deepEqual(hued(having([C, A, B]), {}), { a: 0, b: 1, c: 2 });
  assert.equal(HUES, 8);
});

test('a run keeps its colour for its life, also when the runs before it end and leave the list', () => {
  const kept = hued(having([A, B]), {});
  assert.deepEqual(kept, { a: 0, b: 1 });
  assert.deepEqual(hued(having([B, C]), kept), { b: 1, c: 0 });
  assert.deepEqual(hued(having([B]), { ...kept, gone: 5 }), { b: 1 });
});

test('a colour that its run left is used again, and when every colour is taken the least used one is shared', () => {
  const many = Array.from({ length: HUES + 2 }, (_, at) => ({
    run: { ...RUN, name: `r${at}`, startedAt: NOW - 1000 + at },
    job: { ...JOB, n: 10 + at, name: `r${at}`, startedAt: NOW - 1000 + at },
  }));
  const seen = hued(having(many), {});
  assert.deepEqual(Object.values(seen), [0, 1, 2, 3, 4, 5, 6, 7, 0, 1]);
  const free = hued(having([A, C]), { a: 0 });
  assert.deepEqual(free, { a: 0, c: 1 });
});

test('a run that ended takes a colour for its card but holds none back from the runs that start', () => {
  const seen = hued(like({ runs: [B.run], jobs: [ENDED, B.job] }), {});
  assert.deepEqual(seen, { z: 0, b: 0 });
});

test('a card for each live run stands in the order the runs started, with its task and its colour', () => {
  const seen = having([C, A, B]);
  const shown = cards(seen, hued(seen, {}), [], false);
  assert.deepEqual(
    shown.map((one) => [one.n, one.name, one.role, one.node, one.title, one.hue, one.state, one.live]),
    [
      [3, 'a', 'work', 't-wy7d', 'Profile the importer', 0, 'working', true],
      [4, 'b', 'work', 't-wy7d', 'Profile the importer', 1, 'working', true],
      [5, 'c', 'work', 't-wy7d', 'Profile the importer', 2, 'working', true],
    ],
  );
});

test('a run that has no job yet, or was told to stop, waits', () => {
  const seen = like({ runs: [RUN, { ...B.run, stop: true }], jobs: [{ ...B.job, endedAt: 0 }] });
  const shown = cards(seen, hued(seen, {}), [], false);
  assert.deepEqual(
    shown.map((one) => [one.name, one.n, one.role, one.node, one.title, one.state, one.stopping]),
    [
      ['a', 0, '', '', '', 'waiting', false],
      ['b', 4, 'work', 't-wy7d', 'Profile the importer', 'waiting', true],
    ],
  );
});

test('a run whose task waits on a task that is not settled is blocked, and is not once that is settled', () => {
  const blocking = (/** @type {string} */ status) =>
    having([A], {
      blocked: [{ task: 't-wy7d', blockers: ['t-tdsh', 'missing'] }],
      nodes: sample.nodes.map((node) => (node.id === 't-tdsh' ? { ...node, status } : node)),
    });
  const states = (/** @type {import('../types.js').Snapshot} */ seen) =>
    cards(seen, hued(seen, {}), [], false).map((one) => one.state);
  assert.deepEqual(states(blocking('open')), ['blocked']);
  assert.deepEqual(states(blocking('done')), ['working']);
  assert.deepEqual(states(having([A], { blocked: [{ task: 't-other', blockers: ['t-tdsh'] }] })), ['working']);
});

test('a run whose trace ends in a call that says what blocks it is blocked, until it does something else', () => {
  const seen = having([A]);
  const hues = hued(seen, {});
  const state = (/** @type {string[]} */ marks) =>
    cards(
      seen,
      hues,
      [
        {
          run: 3,
          auto: false,
          marks: marks.map((what) => ({ what, kind: what.startsWith('thought') ? 'thinking' : 'hypha' })),
        },
      ],
      false,
    ).map((one) => one.state);
  assert.deepEqual(state(['claimed a task', 'blocked by the schema is settled']), ['blocked']);
  assert.deepEqual(state(['blocked by the schema is settled', 'checkpoint']), ['working']);
  assert.deepEqual(state(['blocked by the schema is settled', 'thought: what now']), ['blocked']);
  assert.deepEqual(state([]), ['working']);
  const held = holders(like({ ...seen, states: { 't-wy7d': { name: 'running', ids: [], by: 'a', count: 0 } } }), hues, [
    { run: 3, auto: false, marks: [{ what: 'blocked by x', kind: 'hypha' }] },
  ]);
  assert.deepEqual(
    [...held.values()].map((one) => one.state),
    ['blocked'],
  );
});

test('a run that ended is a card only while its trace is open, and not when following already closed it', () => {
  const seen = like({ runs: [B.run], jobs: [B.job, ENDED, { ...ENDED, n: 1, name: 'y', result: 'nothing' }] });
  const hues = hued(seen, {});
  const names = (/** @type {{ run: number, auto: boolean }[]} */ panes, following = false) =>
    cards(seen, hues, panes, following).map((one) => `${one.name} ${one.state}`);
  assert.deepEqual(names([]), ['b working']);
  assert.deepEqual(
    names([
      { run: 2, auto: false },
      { run: 1, auto: true },
    ]),
    ['y failed', 'z done', 'b working'],
  );
  assert.deepEqual(
    names(
      [
        { run: 2, auto: false },
        { run: 1, auto: true },
      ],
      true,
    ),
    ['z done', 'b working'],
  );
  assert.deepEqual(names([{ run: 99, auto: false }]), ['b working']);
});

test('a card of a run with no colour kept and no task in the graph has the first colour and no title', () => {
  const seen = like({
    runs: [A.run],
    jobs: [
      { ...A.job, node: '' },
      { ...ENDED, node: 't-gone' },
    ],
  });
  const shown = cards(seen, {}, [{ run: 2, auto: false }], false);
  assert.deepEqual(
    shown.map((one) => [one.name, one.hue, one.title, one.node]),
    [
      ['z', 0, '', 't-gone'],
      ['a', 0, '', ''],
    ],
  );
});

test('every ending that leaves the task as it was is a cross, and every other ending is a check', () => {
  const ends = [
    'concluded',
    'dropped',
    'planned',
    'reviewed',
    'tidied',
    'decided',
    'left',
    'returned',
    'nothing',
    'unplanned',
    'unreviewed',
    'untidied',
    'silent',
    'lost',
  ];
  const jobs = ends.map((result, at) => ({ ...ENDED, n: 20 + at, name: `e${at}`, startedAt: NOW - 800 + at, result }));
  const seen = like({ runs: [], jobs });
  const shown = cards(
    seen,
    hued(seen, {}),
    jobs.map((job) => ({ run: job.n, auto: false })),
    false,
  );
  assert.deepEqual(
    shown.map((one) => one.state),
    [...Array(7).fill('done'), ...Array(7).fill('failed')],
  );
});

test('a task that a live run holds is drawn with its colour, and shows whether the run works or is blocked', () => {
  const seen = having([A, { run: B.run, job: { ...B.job, node: 't-tdsh' } }], {
    blocked: [{ task: 't-wy7d', blockers: ['t-tdsh'] }],
    states: {
      ...sample.states,
      't-tdsh': { name: 'running', ids: [], by: 'b', count: 0 },
      't-z88t': { name: 'running', ids: [], by: 'human', count: 0 },
    },
    nodes: sample.nodes,
  });
  const found = holders(seen, hued(seen, {}), []);
  assert.deepEqual(Object.fromEntries(found), {
    't-wy7d': { hue: 0, state: 'blocked', by: 'a' },
    't-tdsh': { hue: 1, state: 'working', by: 'b' },
  });
});

test('the minutes a run has left are said beside the minutes it used', () => {
  const seen = having([A]);
  assert.equal(timing(seen, 3).text, '5:00 of 5 min · out of time');
  const early = like({ runs: [RUN], jobs: [{ ...JOB, startedAt: NOW - 61 }] });
  assert.equal(timing(early, 3).text, '1:01 of 5 min · 4 min left');
  const near = like({ runs: [RUN], jobs: [{ ...JOB, startedAt: NOW - 290 }] });
  assert.equal(timing(near, 3).text, '4:50 of 5 min · 1 min left');
});
