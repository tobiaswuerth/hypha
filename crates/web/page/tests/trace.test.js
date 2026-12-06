import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MOST_ROWS } from '../dock.js';
import { all, click, needed, settle, shown, tap, text } from './dom.js';
import { like, opened, SHOP, sample } from './fake.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('./fake.js').Reply} Reply */

const SPOKEN = '{"type":"assistant","message":{"content":[{"type":"text","text":"reading the parser"}]}}\n';
const THOUGHT = '{"type":"assistant","message":{"content":[{"type":"thinking","thinking":"hm"}]}}\n';
const FIRST = `${SPOKEN}${THOUGHT}plain line\n`;
const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', endedAt: 0, ending: '', result: '' };
const ENDED = { ...JOB, n: 2, name: 'b', endedAt: sample.now - 60, ending: 'b ended', result: 'concluded' };
const RUNNING = like({
  runs: [{ name: 'a', command: 'agent', startedAt: sample.now - 300, stop: false, minutes: 5 }],
  jobs: [
    { ...JOB, startedAt: sample.now - 300 },
    { ...ENDED, startedAt: sample.now - 600 },
  ],
});

/** @type {Route} */
const traced = (body) => {
  if (body['from'] === 0) {
    return { body: { text: FIRST, next: 100, more: true } };
  }
  return body['from'] === 100
    ? { body: { text: 'second part\n', next: 112, more: false } }
    : { body: { text: 'later\n', next: 118, more: false } };
};

/** @param {Record<string, Route>} routes */
function running(routes = {}) {
  return opened({ '/api/look': () => ({ body: RUNNING }), '/api/trace': traced, ...routes });
}

/** @param {import('happy-dom').Window} window */
function opens(window) {
  return all(window, '#panes .pane').length;
}

/**
 * @param {import('happy-dom').Window} window
 * @param {string} selector
 */
function classes(window, selector) {
  return [...window.document.querySelectorAll(selector)].map((one) => one.className);
}

test('Trace on a run opens a pane in the dock that shows what its command writes, part by part, in short', async () => {
  const page = await running();
  assert.ok(!shown(page.window, '#dock'));
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  await tap(page.window, '#head-3', 'All');
  assert.ok(shown(page.window, '#dock'));
  assert.equal(text(page.window, '#head-3 strong'), 'a');
  assert.equal(text(page.window, '#head-3 .task'), 'work t-wy7d Profile the importer');
  assert.deepEqual(all(page.window, '#events-3 .event'), ['reading the parser', 'hm', 'plain line', 'second part']);
  assert.deepEqual(classes(page.window, '#events-3 .event'), [
    'event text',
    'event thinking',
    'event plain',
    'event plain',
  ]);
  assert.deepEqual(page.sent('/api/trace'), [
    { folder: SHOP, run: 3, from: 0 },
    { folder: SHOP, run: 3, from: 100 },
  ]);
});

test('Trace is pressed while its pane is open, and pressing it again, or the cross, closes the pane', async () => {
  const page = await running();
  const pressed = () =>
    [...page.window.document.querySelectorAll('#agents-body .card button, #runs-body li:first-child button')]
      .filter((one) => one.textContent === 'Trace')
      .map((one) => one.getAttribute('aria-pressed'));
  assert.deepEqual(pressed(), ['false', 'false']);
  await tap(page.window, '#agents-body .card', 'Trace');
  assert.deepEqual(pressed(), ['true', 'true']);
  assert.equal(opens(page.window), 1);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.equal(opens(page.window), 0);
  assert.ok(!shown(page.window, '#dock'));
  assert.deepEqual(pressed(), ['false', 'false']);
  await tap(page.window, '#agents-body .card', 'Trace');
  await click(page.window, '#head-3 .close');
  assert.equal(opens(page.window), 0);
  assert.ok(!shown(page.window, '#dock'));
});

test('several traces are open at once, each read from its own place, and one closes without the other', async () => {
  const page = await running();
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  await tap(page.window, '#runs-body li:last-child', 'Trace');
  assert.equal(opens(page.window), 2);
  assert.deepEqual(all(page.window, '#panes .head strong'), ['b', 'a']);
  await page.timers[0]?.();
  const asked = page.sent('/api/trace').map((sent) => [sent['run'], sent['from']]);
  assert.deepEqual(asked.slice(0, 4), [
    [3, 0],
    [3, 100],
    [2, 0],
    [2, 100],
  ]);
  assert.deepEqual(asked.slice(4), [[3, 112]]);
  await tap(page.window, '#head-3', 'All');
  assert.equal(text(page.window, '#events-3 .event:last-child'), 'later');
  await click(page.window, '#head-3 .close');
  assert.deepEqual(all(page.window, '#panes .head strong'), ['b']);
  assert.ok(shown(page.window, '#dock'));
  await page.timers[1]?.();
  assert.equal(page.sent('/api/trace').length, 5);
});

test('a run that ended is read to its end and then left alone, and a run that goes on is read at each look', async () => {
  const page = await running();
  await tap(page.window, '#runs-body li:last-child', 'Trace');
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.equal(page.sent('/api/trace').length, 4);
  await page.timers[0]?.();
  await page.timers[1]?.();
  assert.deepEqual(
    page
      .sent('/api/trace')
      .slice(4)
      .map((sent) => sent['run']),
    [3, 3],
  );
});

test('a trace that cannot be read says why in its pane and as a notice, and is not asked for again', async () => {
  const gone = { status: 422, body: { error: 'run 3 kept no trace: start it again', code: 'missing' } };
  const page = await running({ '/api/trace': () => gone });
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.equal(text(page.window, '#notice'), 'run 3 kept no trace: start it again');
  assert.equal(text(page.window, '#strip-3'), 'run 3 kept no trace: start it again');
  assert.ok(shown(page.window, '#strip-3'));
  await page.timers[0]?.();
  assert.equal(page.sent('/api/trace').length, 1);
});

test('a trace whose read fails on the way says so once, is read again at each look, and drops the note once read', async () => {
  const failing = ['Failed to fetch', 'Failed to fetch'];
  /** @type {Route} */
  const flaky = (body) => {
    const failure = failing.shift();
    if (failure !== undefined) {
      throw new TypeError(failure);
    }
    return traced(body);
  };
  const page = await running({ '/api/trace': flaky });
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.equal(text(page.window, '#strip-3'), 'TypeError: Failed to fetch');
  assert.equal(text(page.window, '#notice'), 'TypeError: Failed to fetch');
  await click(page.window, '#notice');
  await page.timers[0]?.();
  assert.equal(page.sent('/api/trace').length, 2);
  assert.ok(!shown(page.window, '#notice'));
  await page.timers[1]?.();
  assert.equal(page.sent('/api/trace').length, 4);
  assert.notEqual(text(page.window, '#strip-3'), 'TypeError: Failed to fetch');
});

test('a part that arrives after the pane was closed is dropped', async () => {
  /** @type {((reply: Reply) => void)[]} */
  const held = [];
  /** @type {Route} */
  const slow = () =>
    new Promise((resolve) => {
      held.push(resolve);
    });
  const page = await running({ '/api/trace': slow });
  const opening = tap(page.window, '#runs-body li:first-child', 'Trace');
  await settle();
  await click(page.window, '#head-3 .close');
  held[0]?.({ body: { text: FIRST, next: 100, more: true } });
  await opening;
  await settle();
  assert.equal(opens(page.window), 0);
  assert.equal(page.sent('/api/trace').length, 1);
});

test('a pane is not read twice at once', async () => {
  /** @type {((reply: Reply) => void)[]} */
  const held = [];
  /** @type {Route} */
  const slow = () =>
    new Promise((resolve) => {
      held.push(resolve);
    });
  const page = await running({ '/api/trace': slow });
  const opening = tap(page.window, '#runs-body li:first-child', 'Trace');
  await settle();
  await page.timers[0]?.();
  assert.equal(page.sent('/api/trace').length, 1);
  held[0]?.({ body: { text: 'one\n', next: 4, more: false } });
  await opening;
  await settle();
  await tap(page.window, '#head-3', 'All');
  assert.deepEqual(all(page.window, '#events-3 .event'), ['one']);
});

test('a line that is not yet whole waits for the rest of it in the next read', async () => {
  const parts = ['{"type":"text","te', 'xt":"whole"}\nnext', ' line\n'];
  let at = 0;
  /** @type {Route} */
  const slicing = () => {
    const part = parts[at] ?? '';
    at += 1;
    return { body: { text: part, next: at * 10, more: false } };
  };
  const page = await running({ '/api/trace': slicing });
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  await tap(page.window, '#head-3', 'All');
  assert.deepEqual(all(page.window, '#events-3 .event'), []);
  await page.timers[0]?.();
  assert.deepEqual(all(page.window, '#events-3 .event'), ['whole']);
  await page.timers[1]?.();
  assert.deepEqual(all(page.window, '#events-3 .event'), ['whole', 'next line']);
});

test('as written and thinking redraw the lines the pane holds, without asking the server again', async () => {
  const page = await running();
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  await tap(page.window, '#head-3', 'All');
  const toggles = () => [...page.window.document.querySelectorAll('#head-3 button[aria-pressed]')];
  assert.deepEqual(
    toggles().map((one) => [one.textContent, one.getAttribute('aria-pressed')]),
    [
      ['All', 'true'],
      ['thinking', 'true'],
      ['as written', 'false'],
    ],
  );
  assert.deepEqual(all(page.window, '#events-3 .event'), ['reading the parser', 'hm', 'plain line', 'second part']);
  await tap(page.window, '#head-3', 'thinking');
  assert.deepEqual(all(page.window, '#events-3 .event'), ['reading the parser', 'plain line', 'second part']);
  await tap(page.window, '#head-3', 'thinking');
  await tap(page.window, '#head-3', 'as written');
  assert.deepEqual(
    all(page.window, '#events-3 .event').map((one) => one.slice(0, 16)),
    ['{"type":"assista', '{"type":"assista', 'plain line', 'second part'],
  );
  assert.deepEqual(
    toggles().map((one) => one.getAttribute('aria-pressed')),
    ['true', 'true', 'true'],
  );
  await tap(page.window, '#head-3', 'as written');
  assert.deepEqual(all(page.window, '#events-3 .event'), ['reading the parser', 'hm', 'plain line', 'second part']);
  assert.equal(page.sent('/api/trace').length, 2);
});

test('a failed result is marked in its row', async () => {
  const failure = '{"type":"tool_result","is_error":true,"content":"boom"}\n';
  const page = await running({ '/api/trace': () => ({ body: { text: failure, next: 9, more: false } }) });
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  await tap(page.window, '#head-3', 'All');
  assert.equal(text(page.window, '#events-3 .event.result.error'), 'boom');
});

test('a result opens on click, and a pane keeps only the newest rows it can hold', async () => {
  const result = '{"type":"tool_result","tool_use_id":"x","content":"ok\\nmore lines"}\n';
  const flood = `${'row\n'.repeat(MOST_ROWS + 5)}last\n`;
  const page = await running({ '/api/trace': () => ({ body: { text: result + flood, next: 9, more: false } }) });
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  await tap(page.window, '#head-3', 'All');
  const rows = [...page.window.document.querySelectorAll('#events-3 .event')];
  assert.equal(rows.length, MOST_ROWS);
  assert.equal(rows.at(-1)?.textContent, 'last');
  assert.equal(rows.at(0)?.tagName, 'DIV');
  await tap(page.window, '#head-3', 'as written');
  assert.equal(page.window.document.querySelectorAll('#events-3 .event').length, MOST_ROWS);
  const small = await running({ '/api/trace': () => ({ body: { text: result, next: 9, more: false } }) });
  await tap(small.window, '#runs-body li:first-child', 'Trace');
  await tap(small.window, '#head-3', 'All');
  const folded = needed(small.window, '#events-3 details.event.result');
  assert.equal(text(small.window, '#events-3 summary'), 'ok');
  assert.equal(folded.querySelector('pre')?.textContent, 'ok\nmore lines');
  assert.ok(!folded.hasAttribute('open'));
});
