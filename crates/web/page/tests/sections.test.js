import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clock } from '../model.js';
import { all, click, like, opened, sample, text } from './fake.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */

const ASKED = /^asked a's run to stop/u;

/** @param {Snapshot} seen */
function showing(seen) {
  return opened({ '/api/look': () => ({ body: seen }) });
}

test('an empty project says so in every section', async () => {
  const empty = like({
    nodes: [],
    links: [],
    agents: [],
    checkpoints: [],
    changes: [],
    ready: [],
    blocked: [],
    concerns: [],
  });
  const page = await showing(empty);
  assert.equal(text(page.window, '#needs-body'), 'Nothing needs you now.');
  assert.equal(text(page.window, '#agents-body'), 'No agent has called yet.');
  assert.equal(
    text(page.window, '#goals-body'),
    'No goals or tasks yet: add a goal with hypha add goal "<what to reach>" --criterion "<how to tell>".',
  );
  assert.equal(text(page.window, '#knowledge-body .empty'), 'No findings yet.');
  assert.equal(text(page.window, '#activity-body'), 'Nothing happened yet.');
});

test('the agents show who plans, who went quiet and whose lease ran out', async () => {
  const later = sample.now + 2 * 86_400;
  const page = await showing(like({ now: later, planner: { owner: 'p', until: later + 600 } }));
  assert.equal(text(page.window, '#agents-body p.small'), 'p plans what comes next, 10 min left');
  assert.deepEqual(all(page.window, '#agents-body .agent.quiet .name'), ['b']);
  assert.deepEqual(all(page.window, '#agents-body .claim .trouble'), ['lease ran out 1 d ago']);
});

test('a card says nothing more when there is nothing more to say', async () => {
  const plain = like({});
  const tidy = plain.nodes.find((node) => node.id === 't-tdsh');
  assert.ok(tidy);
  tidy.area = '';
  const page = await showing(plain);
  const card = page.window.document.querySelector('#goals-body .goal:last-child .card');
  assert.equal(card?.children.length, 1);
  assert.equal(card?.textContent, 't-tdsh Tidy the logs');
});

test('an agent filters the activity to what it did, until everyone is shown again', async () => {
  const page = await opened();
  await click(page.window, '#agents-body .agent:last-child .name');
  assert.equal(text(page.window, '#activity-body p.small'), 'Only what b did. Show everyone');
  assert.deepEqual([...new Set(all(page.window, '#activity-body li .actor'))], ['b']);
  assert.deepEqual(all(page.window, '#activity-body .actor.on').length, 4);
  await click(page.window, '#activity-body p.small button');
  assert.equal(all(page.window, '#activity-body li').length, 22);
  await click(page.window, '#activity-body li:first-child .actor');
  assert.equal(text(page.window, '#activity-body p.small'), 'Only what human did. Show everyone');
  await click(page.window, '#activity-body li:first-child .actor');
  assert.equal(all(page.window, '#activity-body li').length, 22);
});

test('a change reads when, who and what on one line, and the node it touched on the next', async () => {
  const page = await opened();
  const rows = page.window.document.querySelectorAll('#activity-body li');
  const lines = [...rows].slice(0, 2).map((row) => [...row.children].map((line) => line.textContent));
  assert.deepEqual(lines, [
    [`${clock(sample.now)} human hint`, 'h-z88t Look at the parser first'],
    [`${clock(sample.now)} a link`, 'q-z88t Which database do we target first? derived_from t-wy7d'],
  ]);
});

test('a tab of the knowledge lists its kind, or says there is none yet', async () => {
  const page = await opened();
  await click(page.window, '#knowledge-body .tabs button:nth-child(2)');
  assert.deepEqual(all(page.window, '#knowledge-body .tabs .on'), ['hypotheses 1']);
  assert.deepEqual(all(page.window, '#knowledge-body li .id'), ['hy-z88t']);
  assert.deepEqual(all(page.window, '#knowledge-body li .tag'), ['open', 'untested']);
  await click(page.window, '#knowledge-body .tabs button:nth-child(5)');
  assert.equal(text(page.window, '#knowledge-body .empty'), 'No summaries yet.');
});

test('a run shows its command with Stop, and a run asked to stop says so', async () => {
  const seen = like({
    runs: [
      { name: 'a', command: 'claude', startedAt: sample.now - 300, stop: false },
      { name: 'r', command: 'codex', startedAt: sample.now - 60, stop: true },
    ],
  });
  const asked = { body: { text: "asked a's run to stop: hypha run ends its command within seconds\n" } };
  const page = await opened({ '/api/look': () => ({ body: seen }), '/api/stop': () => asked });
  assert.deepEqual(all(page.window, '#agents-body .run'), [
    'runs claude · started 5 min ago Stop',
    'runs codex · started 1 min ago stopping',
  ]);
  await click(page.window, '#agents-body .halt');
  const stopping = page.calls.find((one) => one.path === '/api/stop');
  assert.equal(stopping?.body.name, 'a');
  assert.match(text(page.window, '#notice'), ASKED);
});
