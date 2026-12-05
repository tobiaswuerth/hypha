import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clock } from '../model.js';
import { aims, driving, shifts } from '../cards.js';
import { like, sample } from './fake.js';

const NOW = sample.now;

test('the scheduler reads as on or paused, with its agents, its runs and its last word', () => {
  assert.deepEqual(driving(sample), {
    on: false,
    state: 'paused',
    line: '1 at once · 0 of 30 runs spent',
    spent: '0 of 30',
    said: '',
  });
  const drive = { ...sample.drive, on: true, agents: 3, spent: 7, said: 'started a8', saidAt: NOW - 60 };
  assert.deepEqual(driving(like({ drive })), {
    on: true,
    state: 'on',
    line: '3 at once · 7 of 30 runs spent',
    spent: '7 of 30',
    said: `${clock(NOW - 60)} started a8`,
  });
});

test('a run reads as running, as how it ended, or as ended without a word', () => {
  const job = { name: 'a7', role: 'work', node: 't-wy7d', startedAt: NOW - 120, ending: '', result: '' };
  const seen = like({
    runs: [{ name: 'a7', command: 'agent', startedAt: NOW - 120, stop: false, minutes: 5 }],
    jobs: [
      { ...job, n: 7, endedAt: 0 },
      { ...job, n: 6, name: 'a6', role: 'plan', node: '', endedAt: 0 },
      { ...job, n: 5, name: 'a5', endedAt: NOW - 60, ending: 'a5 ended with exit code 0', result: 'concluded' },
      { ...job, n: 4, name: 'a4', endedAt: NOW - 30, ending: 'a4 ended with exit code 1', result: 'silent' },
    ],
  });
  assert.deepEqual(shifts(seen), [
    { n: 7, label: '#7 a7 · work', node: 't-wy7d', state: 'running for 2 min', hint: '', failed: false },
    { n: 6, label: '#6 a6 · plan', node: '', state: 'ended without a word', hint: '', failed: true },
    {
      n: 5,
      label: '#5 a5 · work',
      node: 't-wy7d',
      state: 'concluded after 1 min',
      hint: 'a5 ended with exit code 0',
      failed: false,
    },
    {
      n: 4,
      label: '#4 a4 · work',
      node: 't-wy7d',
      state: 'silent after 1 min',
      hint: 'a4 ended with exit code 1',
      failed: true,
    },
  ]);
});

test('the goals read open ones first, and the one asked for is chosen, else the first', () => {
  const met = like({});
  const first = met.nodes.find((node) => node.id === 'g-z88t');
  assert.ok(first);
  first.status = 'met';
  assert.deepEqual(
    aims(met, '').goals.map((goal) => goal.id),
    ['g-wy7d', 'g-z88t'],
  );
  assert.equal(aims(met, '').chosen?.id, 'g-wy7d');
  assert.equal(aims(met, 'g-z88t').chosen?.id, 'g-z88t');
  assert.equal(aims(met, 'g-gone').chosen?.id, 'g-wy7d');
  assert.deepEqual(aims(like({ nodes: [] }), ''), { goals: [], chosen: null });
});
