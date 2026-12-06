import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened, sample } from './fake.js';
import { all, click, needed, tap, text } from './dom.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('happy-dom').Window} Window */

const NOW = sample.now;
const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', startedAt: NOW - 300, endedAt: 0, ending: '', result: '' };
const RUN = { name: 'a', command: 'agent', startedAt: NOW - 300, stop: false, minutes: 5 };
const A = { run: RUN, job: JOB };
const B = {
  run: { ...RUN, name: 'b', startedAt: NOW - 200 },
  job: { ...JOB, n: 4, name: 'b', node: 't-tdsh', startedAt: NOW - 200 },
};
const C = {
  run: { ...RUN, name: 'c', startedAt: NOW - 100 },
  job: { ...JOB, n: 5, name: 'c', node: 't-cvzs', startedAt: NOW - 100 },
};
const DONE = { ...JOB, n: 2, name: 'z', startedAt: NOW - 900, endedAt: NOW - 600, result: 'concluded' };
const CHECKPOINTED = /^checkpoint under 1 min ago/u;
const HELD = /held by a: working/u;
const DRAWN = '#agents-body *, #panes *, #map-body *';
const FOLLOWING = { 'hypha.follow': 'true' };
const HYPHA = '{"type":"tool_use","name":"mcp__hypha__checkpoint","input":{"done":"timed the parser"}}\n';

/** @param {{ run: typeof RUN, job: typeof JOB }[]} live */
function having(live, changes = {}) {
  return like({ runs: live.map((one) => one.run), jobs: live.map((one) => one.job), ...changes });
}

/**
 * @param {Snapshot} first
 * @param {Record<string, string>} [stored]
 */
async function watching(first, stored = {}) {
  const seen = { now: first };
  const page = await opened(
    {
      '/api/look': () => ({ body: seen.now }),
      '/api/trace': (body) => ({
        body: { text: body['from'] === 0 ? HYPHA : '', next: HYPHA.length, more: false },
      }),
    },
    { stored },
  );
  let looks = 0;
  const look = async (/** @type {Snapshot} */ next) => {
    seen.now = next;
    await page.timers[looks]?.();
    looks += 1;
  };
  return { ...page, look };
}

/**
 * @param {Window} window
 * @param {string} selector
 */
function classes(window, selector) {
  return [...window.document.querySelectorAll(selector)].map((one) => one.getAttribute('class'));
}

test('each live run is a card in the order the runs started, with its colour, its task, its time and what it does now', async () => {
  const page = await watching(having([C, A, B]), FOLLOWING);
  assert.deepEqual(all(page.window, '#agents-body .card .name'), ['a', 'b', 'c']);
  assert.deepEqual(classes(page.window, '#agents-body .card'), [
    'agent card hue-0 is-working',
    'agent card hue-1 is-working',
    'agent card hue-2 is-working',
  ]);
  assert.deepEqual(all(page.window, '#agents-body .card .claim'), [
    't-wy7d Profile the importer',
    't-tdsh Tidy the logs',
    't-cvzs Write the benchmark',
  ]);
  assert.deepEqual(all(page.window, '#agents-body .card .clock'), [
    '5:00 of 5 min · out of time',
    '3:20 of 5 min · 2 min left',
    '1:40 of 5 min · 4 min left',
  ]);
  assert.deepEqual(all(page.window, '#agents-body .card .doing'), [
    'checkpoint: timed the parser',
    'checkpoint: timed the parser',
    'checkpoint: timed the parser',
  ]);
  assert.equal(page.window.document.querySelectorAll('#agents-body .card progress').length, 3);
});

test('a run shows no reservation of its task, and an agent that nobody drives shows it with its checkpoint', async () => {
  const run = await watching(having([A]));
  assert.deepEqual(all(run.window, '#agents-body .card .claim'), ['t-wy7d Profile the importer']);
  assert.deepEqual(all(run.window, '#agents-body .note'), []);
  assert.ok(!text(run.window, '#agents-body').includes('reserved'));
  const hand = await watching(like({}));
  assert.deepEqual(all(hand.window, '#agents-body .claim .muted'), ['reserved for 1 h more']);
  assert.match(text(hand.window, '#agents-body .note'), CHECKPOINTED);
});

test('the name of a card filters the activity to what that agent did', async () => {
  const page = await watching(having([A, B]));
  await tap(page.window, '#agents-body .card:nth-child(2)', 'Trace');
  await click(page.window, '#agents-body .card:nth-child(2) .name');
  assert.equal(text(page.window, '#activity-body p.small'), 'Only what b did. Show everyone');
});

test('a card says no milestone yet until its trace holds one, and then what its run did last', async () => {
  const page = await watching(having([A]));
  assert.deepEqual(all(page.window, '#agents-body .card .doing'), ['no milestone yet']);
  await tap(page.window, '#agents-body .card', 'Trace');
  assert.deepEqual(all(page.window, '#agents-body .card .doing'), ['checkpoint: timed the parser']);
});

test('the traces in the dock stand in the order of the cards and repeat each card in their head', async () => {
  const page = await watching(having([C, A, B]), FOLLOWING);
  assert.deepEqual(
    all(page.window, '#panes .pane').map((_, at) => page.window.document.querySelectorAll('#panes .pane')[at]?.id),
    ['pane-3', 'pane-4', 'pane-5'],
  );
  assert.deepEqual(classes(page.window, '#panes .pane'), ['pane hue-0 live', 'pane hue-1 live', 'pane hue-2 live']);
  assert.deepEqual(all(page.window, '#panes .head strong'), ['a', 'b', 'c']);
  assert.deepEqual(all(page.window, '#panes .head .task'), [
    'work t-wy7d Profile the importer',
    'work t-tdsh Tidy the logs',
    'work t-cvzs Write the benchmark',
  ]);
  assert.deepEqual(
    [...page.window.document.querySelectorAll('#panes .head svg.icon')].map((one) => one.getAttribute('aria-label')),
    ['working', 'working', 'working'],
  );
  assert.equal(page.window.document.querySelectorAll('#panes .head progress').length, 3);
});

test('a pane opened out of order is put where its card stands', async () => {
  const page = await watching(having([A, B, C]));
  await tap(page.window, '#agents-body .card:nth-child(3)', 'Trace');
  await tap(page.window, '#agents-body .card:nth-child(1)', 'Trace');
  await tap(page.window, '#agents-body .card:nth-child(2)', 'Trace');
  assert.deepEqual(all(page.window, '#panes .head strong'), ['a', 'b', 'c']);
});

test('a run keeps its colour for its life, and the colour of an ended run goes to the next run that starts', async () => {
  const page = await watching(having([A, B]));
  assert.deepEqual(classes(page.window, '#agents-body .card'), [
    'agent card hue-0 is-working',
    'agent card hue-1 is-working',
  ]);
  await page.look(having([B]));
  assert.deepEqual(classes(page.window, '#agents-body .card'), ['agent card hue-1 is-working']);
  await page.look(having([B, C]));
  assert.deepEqual(classes(page.window, '#agents-body .card'), [
    'agent card hue-1 is-working',
    'agent card hue-0 is-working',
  ]);
});

test('an agent that waits or is blocked has its own icon on its card, on its pane and on its task in the map', async () => {
  const waiting = { run: { ...B.run, stop: true }, job: B.job };
  const blocked = having([A, waiting], {
    blocked: [{ task: 't-wy7d', blockers: ['t-tdsh'] }],
    states: { ...sample.states, 't-z88t': { name: 'running', ids: [], by: 'b', count: 0 } },
  });
  const page = await watching(blocked, FOLLOWING);
  const icons = (/** @type {string} */ where) =>
    [...page.window.document.querySelectorAll(`${where} svg.icon`)].map((one) => one.getAttribute('class'));
  assert.deepEqual(icons('#agents-body .card'), ['icon blocked', 'icon waiting']);
  assert.deepEqual(icons('#panes .head'), ['icon blocked', 'icon waiting']);
  assert.deepEqual(classes(page.window, '#agents-body .card'), [
    'agent card hue-0 is-blocked',
    'agent card hue-1 is-waiting',
  ]);
  assert.deepEqual(
    icons('#map-body .spot').sort((one, other) => String(one).localeCompare(String(other))),
    ['icon blocked', 'icon working'],
  );
});

test('a task that a live run holds is drawn in its colour with its icon, and the others are not', async () => {
  const page = await watching(having([A]));
  const held = page.window.document.querySelectorAll('#map-body .spot.held');
  assert.equal(held.length, 1);
  const [one] = [...held];
  assert.equal(one?.getAttribute('data-key'), 't-wy7d');
  assert.equal(one?.getAttribute('class'), 'spot task working held hue-0');
  assert.equal(one?.querySelector('svg.icon')?.getAttribute('class'), 'icon working');
  assert.deepEqual(
    [...(one?.querySelectorAll('rect') ?? [])].map((each) => each.getAttribute('class')),
    ['ring', null],
  );
  assert.equal(page.window.document.querySelectorAll('#map-body .spot:not(.held) rect.ring').length, 0);
  assert.match(one?.querySelector('title')?.textContent ?? '', HELD);
  assert.equal(page.window.document.querySelectorAll('#map-body .spot svg.icon').length, 1);
  const quiet = await watching(like({}));
  assert.equal(quiet.window.document.querySelectorAll('#map-body .spot.held').length, 0);
});

test('a run that ended fades and stays while its trace is open, and goes when following has closed that trace', async () => {
  const both = having([A, B]);
  const page = await watching(both, FOLLOWING);
  assert.deepEqual(all(page.window, '#agents-body .card .name'), ['a', 'b']);
  await page.look(like({ runs: [A.run], jobs: [A.job, { ...B.job, endedAt: NOW - 10, result: 'concluded' }] }));
  assert.deepEqual(all(page.window, '#agents-body .card .name'), ['a']);
  assert.deepEqual(all(page.window, '#panes .head strong'), ['a']);

  const by = await watching(having([A, B]));
  await tap(by.window, '#agents-body .card:nth-child(2)', 'Trace');
  await by.look(like({ runs: [A.run], jobs: [A.job, { ...B.job, endedAt: NOW - 10, result: 'concluded' }] }));
  assert.deepEqual(classes(by.window, '#agents-body .card'), [
    'agent card hue-0 is-working',
    'agent card hue-1 is-done over',
  ]);
  assert.deepEqual(
    [...by.window.document.querySelectorAll('#agents-body .card:nth-child(2) svg.icon')].map((one) =>
      one.getAttribute('aria-label'),
    ),
    ['finished'],
  );
  assert.equal(by.window.document.querySelectorAll('#agents-body .card:nth-child(2) .halt').length, 0);
  assert.equal(text(by.window, '#agents-body .card:nth-child(2) .clock'), 'concluded after 3 min');
  assert.equal(text(by.window, '#agents-body .card:nth-child(2) .doing'), 'checkpoint: timed the parser');
});

test('a run that ended without a result is a cross, and one that left no job in the list has no icon in its pane', async () => {
  const lost = like({ runs: [], jobs: [{ ...DONE, result: 'silent' }] });
  const page = await watching(lost);
  await tap(page.window, '#runs-body li', 'Trace');
  assert.deepEqual(classes(page.window, '#agents-body .card'), ['agent card hue-0 is-failed over']);
  assert.equal(page.window.document.querySelectorAll('#panes .head svg.icon.failed').length, 1);
  assert.deepEqual(all(page.window, '#runs-body .stuck'), ['silent after 5 min']);
  const none = await watching(like({}));
  assert.deepEqual(all(none.window, '#agents-body .card'), []);
});

test('a look that changes nothing the agents, the panes and the map show builds none of them again', async () => {
  const page = await watching(having([A, B]), FOLLOWING);
  const before = {
    cards: [...page.window.document.querySelectorAll('#agents-body > *')],
    heads: [...page.window.document.querySelectorAll('#panes .head > *')],
    map: needed(page.window, '#map-body svg'),
    count: page.window.document.querySelectorAll(DRAWN).length,
  };
  const unrelated = having([A, B], {
    seq: sample.seq + 1,
    nodes: [...sample.nodes, { ...sample.nodes[0], id: 'h-new1', title: 'Another hint' }],
  });
  await page.look(unrelated);
  assert.deepEqual([...page.window.document.querySelectorAll('#agents-body > *')], before.cards);
  assert.deepEqual([...page.window.document.querySelectorAll('#panes .head > *')], before.heads);
  assert.equal(needed(page.window, '#map-body svg'), before.map);
  assert.equal(page.window.document.querySelectorAll(DRAWN).length, before.count);
});

test('a look that changes one agent builds that card again and no other', async () => {
  const page = await watching(having([A, B]));
  const [first, second] = [...page.window.document.querySelectorAll('#agents-body .card')];
  const retitled = having([A, B], {
    nodes: sample.nodes.map((node) => (node.id === 't-tdsh' ? { ...node, title: 'Tidy the logs again' } : node)),
  });
  await page.look(retitled);
  const [now, later] = [...page.window.document.querySelectorAll('#agents-body .card')];
  assert.equal(now, first);
  assert.notEqual(later, second);
  assert.equal(text(page.window, '#agents-body .card:nth-child(2) .claim'), 't-tdsh Tidy the logs again');
});

test('the clocks move in place from one look to the next', async () => {
  const page = await watching(having([A, B]), FOLLOWING);
  const bars = [...page.window.document.querySelectorAll('progress')];
  const before = bars.map((bar) => bar.getAttribute('value'));
  await page.look(having([A, B], { now: NOW + 30 }));
  const now = [...page.window.document.querySelectorAll('progress')];
  assert.deepEqual(now, bars);
  assert.notDeepEqual(
    now.map((bar) => bar.getAttribute('value')),
    before,
  );
});
