import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened } from './fake.js';
import { all, click, mouse, needed, settle, text } from './dom.js';

/** @typedef {import('../types.js').TaskState} TaskState */

const SHOW = {
  '/api/show': (/** @type {Record<string, unknown>} */ body) => ({ body: { text: `${String(body['id'])} shown` } }),
};

/**
 * @param {string} name
 * @param {Partial<TaskState>} more
 * @returns {TaskState}
 */
function state(name, more = {}) {
  return { name, ids: [], by: '', count: 0, ...more };
}

/** @param {string} key */
function spot(key) {
  return `#map-body .spot[data-key="${key}"]`;
}

/**
 * @param {import('happy-dom').Window} window
 * @param {string} key
 */
async function pressed(window, key) {
  await mouse(window, spot(key), 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(window, '#map-body svg', 'mouseup');
}

test('a task that waits says on the map and in its detail what it waits on, and the id leads on', async () => {
  const page = await opened(SHOW);
  assert.equal(text(page.window, `${spot('t-z88t')} text.state`), 'waits on t-wy7d');
  await pressed(page.window, 't-z88t');
  assert.equal(text(page.window, '#detail-head .chip'), 'waits on t-wy7d');
  assert.equal(needed(page.window, '#detail-head .chip').getAttribute('class'), 'chip waiting');
  assert.deepEqual(all(page.window, '#detail-head .chip .id'), ['t-wy7d']);
  assert.equal(text(page.window, '#detail-text .record pre'), 't-z88t shown');
  await click(page.window, '#detail-head .chip .id');
  assert.equal(text(page.window, '#detail-title'), 't-wy7d');
  assert.equal(text(page.window, '#detail-head .chip'), 'running: a');
  assert.deepEqual(all(page.window, '#detail-head .chip .id'), []);
});

test('each state of a task has its label and its colour on the map, and the long ones are cut to one id', async () => {
  /** @type {[TaskState, string, string][]} */
  const cases = [
    [state('planning'), 'waits for planning', 'ready'],
    [state('stuck', { ids: ['q-9k2m'] }), 'stuck on question q-9k2m', 'stuck'],
    [state('waits', { ids: ['t-1a2b', 'g-3c4d', 'q-5e6f'] }), 'waits on t-1a2b +2', 'waiting'],
    [state('deadlocked', { ids: ['t-1a2b', 'g-3c4d'] }), 'deadlocked with t-1a2b +1', 'stuck'],
    [state('moot'), 'moot: its goals are over', 'dropped'],
    [state('later'), 'later', 'later'],
    [state('review', { count: 2 }), 'in review: 2 findings', 'review'],
    [state('ready'), 'ready', 'ready'],
  ];
  const shown = cases.map(async ([named, label, colour]) => {
    const seen = like({});
    seen.states['t-z88t'] = named;
    const page = await opened({ ...SHOW, '/api/look': () => ({ body: seen }) });
    return [
      text(page.window, `${spot('t-z88t')} text.state`),
      needed(page.window, spot('t-z88t')).classList.contains(colour),
      label,
    ];
  });
  const found = await Promise.all(shown);
  assert.deepEqual(
    found.map(([said, coloured, label]) => [said === label, coloured]),
    cases.map(() => [true, true]),
  );
});

test('the detail of a task that is stuck names the question, as a link, and a hint carries the whole state', async () => {
  const seen = like({});
  seen.states['t-z88t'] = state('stuck', { ids: ['q-z88t'] });
  const page = await opened({ ...SHOW, '/api/look': () => ({ body: seen }) });
  await pressed(page.window, 't-z88t');
  assert.deepEqual(all(page.window, '#detail-head .chip .id'), ['q-z88t']);
  assert.equal(text(page.window, '#detail-head .chip'), 'stuck on question q-z88t');
  assert.ok(text(page.window, `${spot('t-z88t')} title`).includes('stuck on question q-z88t'));
});

test('the detail of a task in a cycle of waiting names every task it is deadlocked with, as links', async () => {
  const seen = like({});
  seen.states['t-z88t'] = state('deadlocked', { ids: ['t-wy7d', 'g-3c4d'] });
  const page = await opened({ ...SHOW, '/api/look': () => ({ body: seen }) });
  await pressed(page.window, 't-z88t');
  assert.equal(text(page.window, '#detail-head .chip'), 'deadlocked with t-wy7d, g-3c4d');
  assert.deepEqual(all(page.window, '#detail-head .chip .id'), ['t-wy7d', 'g-3c4d']);
});

test('a node that is no task shows its status, and a stale button of a project that was left only the full record', async () => {
  const page = await opened({ ...SHOW, '/api/forget': () => ({ body: { projects: [] } }) });
  await click(page.window, '#needs-body .id');
  assert.equal(text(page.window, '#detail-head .chip'), 'open');
  assert.equal(needed(page.window, '#detail-head .chip').getAttribute('class'), 'chip ready');
  assert.equal(text(page.window, '#detail-text .record pre'), 'q-z88t shown');
  const stale = needed(page.window, '#activity-body .id');
  await click(page.window, '#projects .project button:last-child');
  stale.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  await settle();
  assert.equal(text(page.window, '#detail-text .record[open] pre'), `${stale.textContent} shown`);
  assert.equal(page.window.document.querySelector('#detail-text .facts, #detail-head .chip'), null);
  assert.deepEqual(page.sent('/api/show').at(-1), { folder: null, id: stale.textContent });
});
