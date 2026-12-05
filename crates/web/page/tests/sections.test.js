import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clock } from '../model.js';
import { all, click, text } from './dom.js';
import { like, opened, sample } from './fake.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */

const NO_GOAL =
  'No goal yet: add one under Goals, saying what to reach, how to tell that it is reached and where the project stands, then press Start.';
const NO_RUN = 'No run yet: set the command and press Start, and hypha serve starts the agents.';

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
  assert.equal(text(page.window, '#agents-body'), 'No agent is at work.');
  assert.equal(text(page.window, '#goals-body'), '');
  assert.equal(text(page.window, '#map-body'), NO_GOAL);
  assert.equal(text(page.window, '#runs-body'), NO_RUN);
  assert.equal(text(page.window, '#knowledge-body .empty'), 'No findings yet.');
  assert.equal(text(page.window, '#activity-body'), 'Nothing happened yet.');
});

test('the agents show who plans, who went quiet and whose lease ran out', async () => {
  const later = sample.now + 2 * 86_400;
  const page = await showing(like({ now: later, planner: { owner: 'p', until: later + 600 } }));
  assert.equal(text(page.window, '#agents-body p.small'), 'p plans what comes next, 10 min left');
  assert.deepEqual(all(page.window, '#agents-body .agent.quiet .name'), ['b']);
  assert.deepEqual(all(page.window, '#agents-body .claim .trouble'), ['reservation ran out 1 d ago']);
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

test('a finding in review is flagged in the colour of review, and any other trouble with it in the colour of trouble', async () => {
  const seen = like({
    nodes: sample.nodes.map((one) => (one.id === 'f-z88t' ? { ...one, review: true } : one)),
    concerns: [{ trouble: 'UNPROVEN', subject: 'f-z88t has no evidence', command: 'hypha show f-z88t', asking: true }],
  });
  const page = await showing(seen);
  const flags = [...page.window.document.querySelectorAll('#knowledge-body li')]
    .filter((row) => row.textContent?.includes('f-z88t'))
    .flatMap((row) => [...row.querySelectorAll('.tag')])
    .map((tag) => `${tag.textContent} ${tag.getAttribute('class')}`);
  assert.deepEqual(flags, ['stated tag ready', 'review tag review', 'unproven tag trouble']);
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

test('an agent that runs shows its job with Trace and Stop, and one asked to stop says so', async () => {
  const job = { n: 3, name: 'a', role: 'work', node: 't-wy7d', endedAt: 0, ending: '', result: '' };
  const seen = like({
    runs: [
      { name: 'a', command: 'agent', startedAt: sample.now - 300, stop: false, minutes: 5 },
      { name: 'r', command: 'helper', startedAt: sample.now - 60, stop: true, minutes: 5 },
    ],
    jobs: [{ ...job, startedAt: sample.now - 300 }],
  });
  const page = await showing(seen);
  assert.deepEqual(all(page.window, '#agents-body .agent .name'), ['a', 'r', 'b']);
  assert.deepEqual(all(page.window, '#agents-body .card .claim'), ['t-wy7d Profile the importer']);
  assert.deepEqual(all(page.window, '#agents-body .card .clock'), ['5:00 of 5 min \u00b7 out of time']);
  assert.deepEqual(all(page.window, '#agents-body .card .doing'), ['no milestone yet', 'starts']);
  assert.deepEqual(all(page.window, '#agents-body .card .top .muted'), ['work', '', 'stopping']);
  assert.deepEqual(all(page.window, '#agents-body .card .top button'), ['Trace', 'Stop']);
  assert.deepEqual(
    [...page.window.document.querySelectorAll('#agents-body .card')].map((card) => card.className),
    ['agent card hue-0 is-working', 'agent card hue-1 is-waiting'],
  );
  assert.deepEqual(
    [...page.window.document.querySelectorAll('#agents-body .card svg.icon')].map((icon) =>
      icon.getAttribute('aria-label'),
    ),
    ['working', 'waiting'],
  );
  assert.deepEqual(all(page.window, '#agents-body .card .id'), ['t-wy7d']);
  assert.deepEqual(all(page.window, '#runs-body li span'), ['#3 a · work', 'running for 5 min']);
});
