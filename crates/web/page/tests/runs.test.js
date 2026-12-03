import assert from 'node:assert/strict';
import { test } from 'node:test';
import { digest, MOST_TOLD_CHARS } from '../digest.js';
import { aims, clock, driving, shifts } from '../model.js';
import { like, sample } from './fake.js';

const NOW = sample.now;

test('the scheduler reads as on or paused, with its agents, its runs and its last word', () => {
  assert.deepEqual(driving(sample), { on: false, state: 'paused', line: '1 at once · 0 of 30 runs spent', said: '' });
  const drive = { ...sample.drive, on: true, agents: 3, spent: 7, said: 'started a8', saidAt: NOW - 60 };
  assert.deepEqual(driving(like({ drive })), {
    on: true,
    state: 'on',
    line: '3 at once · 7 of 30 runs spent',
    said: `${clock(NOW - 60)} started a8`,
  });
});

test('a run reads as running, as how it ended, or as ended without a word', () => {
  const job = { name: 'a7', role: 'work', node: 't-wy7d', startedAt: NOW - 120, ending: '', result: '' };
  const seen = like({
    runs: [{ name: 'a7', command: 'agent', startedAt: NOW - 120, stop: false }],
    jobs: [
      { ...job, n: 7, endedAt: 0 },
      { ...job, n: 6, name: 'a6', role: 'plan', node: '', endedAt: 0 },
      { ...job, n: 5, name: 'a5', endedAt: NOW - 60, ending: 'a5 ended with exit code 0', result: 'concluded' },
    ],
  });
  assert.deepEqual(shifts(seen), [
    { n: 7, label: '#7 a7 · work', node: 't-wy7d', state: 'running for 2 min', hint: '' },
    { n: 6, label: '#6 a6 · plan', node: '', state: 'ended without a word', hint: '' },
    { n: 5, label: '#5 a5 · work', node: 't-wy7d', state: 'concluded after 1 min', hint: 'a5 ended with exit code 0' },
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

test('what a run writes reads line by line: structured lines as what they say, the rest as it is', () => {
  const lines = [
    '{"type":"said","message":{"content":[{"type":"text","text":"Reading the parser"}]}}',
    '{"type":"call","name":"shell","input":{"command":"cargo test","timeout":5}}',
    '{"type":"usage","tokens":12,"id":"x-1"}',
    '{"text":"no type here"}',
    'plain words',
    '',
    '42',
    'null',
    '{broken',
    '["content", {"result": "done"}]',
  ];
  assert.equal(
    digest(lines.join('\n'), false),
    [
      'said: Reading the parser',
      'call: shell cargo test',
      'no type here',
      'plain words',
      '42',
      'null',
      '{broken',
      'done',
      '',
    ].join('\n'),
  );
  assert.equal(digest('{"text":"kept as written"}\n', true), '{"text":"kept as written"}\n');
});

test('what a call was given is told whole, and a text that a line holds twice is told once', () => {
  const lines = [
    '{"type":"said","message":{"content":[{"type":"call","name":"add","input":{"kind":"task","title":"Parse tables","deep":{"criterion":"a test passes"},"count":3}}]}}',
    '{"type":"heard","message":{"content":[{"type":"answer","content":"added t-0001"}]},"result":"added t-0001","id":"x-2"}',
    '{"type":"call","name":"shell","arguments":{"cwd":"src"}}',
  ];
  assert.equal(
    digest(lines.join('\n'), false),
    ['said: add task Parse tables a test passes', 'heard: added t-0001', 'call: shell src', ''].join('\n'),
  );
});

test('a long text in what a run writes is cut', () => {
  const long = JSON.stringify({ result: 'x'.repeat(MOST_TOLD_CHARS + 50) });
  assert.equal(digest(long, false), `${'x'.repeat(MOST_TOLD_CHARS)}…\n`);
});
