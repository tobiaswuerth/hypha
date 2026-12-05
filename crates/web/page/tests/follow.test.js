import assert from 'node:assert/strict';
import { test } from 'node:test';
import { click, needed, tap } from './dom.js';
import { like, opened, sample } from './fake.js';

/** @typedef {import('happy-dom').Window} Window */

const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', endedAt: 0, ending: '', result: '', startedAt: 0 };
const NOW = sample.now;
const RUN = { command: 'agent', startedAt: NOW - 60, stop: false, minutes: 5 };
const A = { ...JOB, startedAt: NOW - 60 };
const B = { ...JOB, n: 4, name: 'b', startedAt: NOW - 50 };
const C = { ...JOB, n: 5, name: 'c', startedAt: NOW - 5 };
const OLD = { ...JOB, n: 2, name: 'z', startedAt: NOW - 900, endedAt: NOW - 600, ending: 'z ended with exit code 0' };
const KEY = 'hypha.follow';

/** @param {import('../types.js').Snapshot['jobs']} jobs */
function having(jobs) {
  const runs = jobs.filter((job) => job.endedAt === 0).map((job) => ({ ...RUN, name: job.name }));
  return like({ jobs, runs });
}

/** @param {Window} window */
function panes(window) {
  return [...window.document.querySelectorAll('#panes .pane')].map((pane) => pane.id);
}

/** @param {Window} window */
function pressed(window) {
  return needed(window, '#follow').getAttribute('aria-pressed');
}

/**
 * @param {Record<string, string>} stored
 * @param {Record<string, import('./fake.js').Route>} routes
 */
async function watching(stored = {}, routes = {}) {
  const seen = { now: having([A, B, OLD]) };
  const page = await opened(
    {
      '/api/look': () => ({ body: seen.now }),
      '/api/trace': (body) => ({ body: { text: 'a line\n', next: Number(body['from']) + 7, more: false } }),
      ...routes,
    },
    { stored },
  );
  return { ...page, seen };
}

test('turning Follow live runs on opens the trace of every live run and no other', async () => {
  const page = await watching();
  assert.deepEqual(panes(page.window), []);
  assert.equal(pressed(page.window), 'false');
  await click(page.window, '#follow');
  assert.equal(pressed(page.window), 'true');
  assert.deepEqual(panes(page.window), ['pane-3', 'pane-4']);
});

test('a run that ends closes its pane on the next look, and a new run opens one', async () => {
  const page = await watching();
  await click(page.window, '#follow');
  page.seen.now = having([{ ...A, endedAt: NOW - 1, ending: 'a ended with exit code 0' }, B, C]);
  await page.timers[0]?.();
  assert.deepEqual(panes(page.window), ['pane-4', 'pane-5']);
});

test('a trace the user opened by hand stays until it is closed by hand', async () => {
  const page = await watching();
  await tap(page.window, '#runs-body li:last-child', 'Trace');
  await click(page.window, '#follow');
  assert.deepEqual(panes(page.window), ['pane-2', 'pane-3', 'pane-4']);
  page.seen.now = having([{ ...A, endedAt: NOW - 1, ending: 'a ended with exit code 0' }, B, OLD]);
  await page.timers[0]?.();
  assert.deepEqual(panes(page.window), ['pane-2', 'pane-4']);
});

test('a pane the user opened for a live run stays when the run ends', async () => {
  const page = await watching();
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.deepEqual(panes(page.window), ['pane-3']);
  await click(page.window, '#follow');
  page.seen.now = having([{ ...A, endedAt: NOW - 1, ending: 'a ended with exit code 0' }, B]);
  await page.timers[0]?.();
  assert.deepEqual(panes(page.window), ['pane-3', 'pane-4']);
});

test('turning it off leaves the open panes as they are', async () => {
  const page = await watching();
  await click(page.window, '#follow');
  await click(page.window, '#follow');
  assert.equal(pressed(page.window), 'false');
  page.seen.now = having([{ ...A, endedAt: NOW - 1, ending: 'a ended with exit code 0' }, C]);
  await page.timers[0]?.();
  assert.deepEqual(panes(page.window), ['pane-3', 'pane-4']);
});

test('the browser remembers the toggle, and what is unreadable counts as off', async () => {
  const on = await watching({ [KEY]: 'true' });
  assert.equal(pressed(on.window), 'true');
  assert.deepEqual(panes(on.window), ['pane-3', 'pane-4']);
  assert.equal(on.window.localStorage.getItem(KEY), 'true');
  await click(on.window, '#follow');
  assert.equal(on.window.localStorage.getItem(KEY), 'false');
  const off = await watching({ [KEY]: 'maybe' });
  assert.equal(pressed(off.window), 'false');
  assert.deepEqual(panes(off.window), []);
});
