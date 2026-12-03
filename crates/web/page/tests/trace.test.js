import assert from 'node:assert/strict';
import { test } from 'node:test';
import { click, field, like, needed, opened, SHOP, sample, settle, shown, tap, text } from './fake.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('./fake.js').Reply} Reply */

const SPOKEN = '{"type":"assistant","message":{"content":[{"type":"text","text":"reading the parser"}]}}\n';
const FIRST = `${SPOKEN}plain line\n`;
const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', endedAt: 0, ending: '', result: '' };
const RUNNING = like({
  runs: [{ name: 'a', command: 'agent', startedAt: sample.now - 300, stop: false }],
  jobs: [{ ...JOB, startedAt: sample.now - 300 }],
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
async function written(window) {
  field(window, '#raw').checked = true;
  needed(window, '#raw').dispatchEvent(new window.Event('change'));
  await settle();
}

test('Trace on a run shows what its command writes, part by part, in short', async () => {
  const page = await running();
  await tap(page.window, '#runs-body', 'Trace');
  assert.ok(shown(page.window, '#detail'));
  assert.ok(shown(page.window, '#rawing'));
  assert.equal(text(page.window, '#detail-title'), 'What #3 a · work writes');
  assert.equal(text(page.window, '#detail-text'), 'assistant: reading the parser\nplain line\nsecond part\n');
  assert.deepEqual(page.sent('/api/trace'), [
    { folder: SHOP, run: 3, from: 0 },
    { folder: SHOP, run: 3, from: 100 },
  ]);
});

test('the trace grows with each look while it is open, and not after it is closed', async () => {
  const page = await running();
  await tap(page.window, '#agents-body .run', 'Trace');
  assert.equal(text(page.window, '#detail-title'), 'What a · work t-wy7d writes');
  await page.timers[0]?.();
  assert.equal(text(page.window, '#detail-text'), 'assistant: reading the parser\nplain line\nsecond part\nlater\n');
  await click(page.window, '#close');
  await page.timers[1]?.();
  assert.equal(page.sent('/api/trace').length, 3);
});

test('as written shows the trace as the command wrote it, and does nothing while no trace is open', async () => {
  const page = await running();
  await written(page.window);
  assert.deepEqual(page.sent('/api/trace'), []);
  field(page.window, '#raw').checked = false;
  await tap(page.window, '#runs-body', 'Trace');
  await written(page.window);
  assert.equal(text(page.window, '#detail-text'), `${FIRST}second part\n`);
  assert.deepEqual(
    page.sent('/api/trace').map((sent) => sent['from']),
    [0, 100, 0, 100],
  );
});

test('a trace that cannot be read says why, and is not asked for again', async () => {
  const gone = { status: 422, body: { error: 'run 3 kept no trace: start it again', code: 'missing' } };
  const page = await running({ '/api/trace': () => gone });
  await tap(page.window, '#runs-body', 'Trace');
  assert.equal(text(page.window, '#notice'), 'run 3 kept no trace: start it again');
  await page.timers[0]?.();
  assert.equal(page.sent('/api/trace').length, 1);
});

test('a part that arrives after the trace was closed is dropped, and a node shown instead stays', async () => {
  /** @type {((reply: Reply) => void)[]} */
  const held = [];
  /** @type {Route} */
  const slow = () =>
    new Promise((resolve) => {
      held.push(resolve);
    });
  const show = () => ({ body: { text: 't-wy7d task claimed' } });
  const page = await running({ '/api/trace': slow, '/api/show': show });
  await tap(page.window, '#runs-body', 'Trace');
  await click(page.window, '#agents-body .claim .id');
  held[0]?.({ body: { text: FIRST, next: 100, more: false } });
  await settle();
  assert.equal(text(page.window, '#detail-title'), 't-wy7d');
  assert.equal(text(page.window, '#detail-text'), 't-wy7d task claimed');
  assert.ok(!shown(page.window, '#rawing'));
});
