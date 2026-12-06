import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened, SHOP, sample } from './fake.js';
import { all, tap, text } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */

const LEFT_OPEN = /^QUESTION.*q-z88t.*asked by a, left open by 2 decide runs/u;
const HANDED = /after you left it to them/u;
const REFUSED = /q-z88t is no question/u;
const UPDATED = { body: { text: 'updated q-z88t\n' } };

/**
 * @param {Partial<import('../types.js').Deciding>} asking
 * @param {string[]} [tags]
 */
function driven(asking, tags = []) {
  const seen = like({
    drive: { ...sample.drive, on: true },
    deciding: [{ question: 'q-z88t', runs: 2, most: 2, yours: false, ...asking }],
    nodes: sample.nodes.map((node) => (node.id === 'q-z88t' ? { ...node, tags } : node)),
  });
  return seen;
}

/**
 * @param {import('../types.js').Snapshot} seen
 * @param {Record<string, Route>} [routes]
 */
function looked(seen, routes = {}) {
  return opened({ '/api/look': () => ({ body: seen }), ...routes });
}

test('a question the decide runs left open shows in Needs you with Answer and Decide yourself', async () => {
  const page = await looked(driven({}));
  const [first = ''] = all(page.window, '#needs-body li');
  assert.match(first, LEFT_OPEN);
  assert.deepEqual(
    [...page.window.document.querySelectorAll('#needs-body li:first-child button')].map((one) => one.textContent),
    ['q-z88t', 'Answer', 'Decide yourself'],
  );
});

test('a question the decide runs have not left open yet is not asked of the human', async () => {
  const page = await looked(driven({ runs: 1 }));
  assert.ok(!text(page.window, '#needs-body').includes('q-z88t'));
});

test('Decide yourself sends the question to all with the tag yours, and keeps its other tags', async () => {
  const page = await looked(driven({}, ['database']), { '/api/do': () => UPDATED });
  await tap(page.window, '#needs-body li:first-child', 'Decide yourself');
  const wanted = { id: 'q-z88t', to: 'all', tags: ['database', 'yours'] };
  assert.deepEqual(page.sent('/api/do'), [{ folder: SHOP, verb: 'update', arguments: wanted }]);
  assert.equal(text(page.window, '#notice'), 'updated q-z88t\n');
});

test('a question that was left to the decide runs offers no second hand-over once they left it open', async () => {
  const page = await looked(driven({ runs: 3, most: 3, yours: true }));
  const buttons = [...page.window.document.querySelectorAll('#needs-body li:first-child button')];
  assert.deepEqual(
    buttons.map((one) => one.textContent),
    ['q-z88t', 'Answer'],
  );
  assert.match(text(page.window, '#needs-body li:first-child'), HANDED);
});

test('a project nobody drives asks the question at once and offers Answer alone', async () => {
  const page = await opened();
  const buttons = [...page.window.document.querySelectorAll('#needs-body li:first-child button')];
  assert.deepEqual(
    buttons.map((one) => one.textContent),
    ['q-z88t', 'Answer'],
  );
});

test('a refused hand-over is shown and the question stays listed', async () => {
  const page = await looked(driven({}), {
    '/api/do': () => ({ status: 422, body: { error: 'q-z88t is no question', code: 'argument' } }),
  });
  await tap(page.window, '#needs-body li:first-child', 'Decide yourself');
  assert.match(text(page.window, '#notice'), REFUSED);
  assert.ok(text(page.window, '#needs-body').includes('q-z88t'));
});
