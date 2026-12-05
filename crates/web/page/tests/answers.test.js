import assert from 'node:assert/strict';
import { test } from 'node:test';
import { click, field, send, shown, tap, text, type } from './dom.js';
import { opened, SHOP } from './fake.js';

const ADDED = { body: { text: 'added d-wy7d "SQLite first"\n' } };

/** @param {Record<string, import('./fake.js').Route>} routes */
async function asked(routes = {}) {
  const page = await opened(routes);
  await tap(page.window, '#needs-body li:first-child', 'Answer');
  return page;
}

test('a question to the human is answered in the view: Answer opens the form for it', async () => {
  const page = await opened();
  assert.ok(!shown(page.window, '#answering'));
  await tap(page.window, '#needs-body li:first-child', 'Answer');
  assert.ok(shown(page.window, '#answering'));
  assert.equal(text(page.window, '#asked'), 'Your answer to q-z88t');
});

test('the answer is added as a decision that answers the question, and the form closes', async () => {
  const page = await asked({ '/api/do': () => ADDED });
  type(page.window, { '#answer': ' SQLite first ', '#answer-more': 'The cache already uses it.' });
  await send(page.window, '#answering');
  const wanted = {
    kind: 'decision',
    title: 'SQLite first',
    body: 'The cache already uses it.',
    link: ['answers:q-z88t'],
  };
  assert.deepEqual(page.sent('/api/do'), [{ folder: SHOP, verb: 'add', arguments: wanted }]);
  assert.equal(text(page.window, '#notice'), 'added d-wy7d "SQLite first"\n');
  assert.ok(!shown(page.window, '#answering'));
  assert.deepEqual([field(page.window, '#answer').value, field(page.window, '#answer-more').value], ['', '']);
});

test('an answer needs no details', async () => {
  const page = await asked({ '/api/do': () => ADDED });
  type(page.window, { '#answer': 'SQLite first' });
  await send(page.window, '#answering');
  assert.deepEqual(page.sent('/api/do')[0]?.['arguments'], {
    kind: 'decision',
    title: 'SQLite first',
    link: ['answers:q-z88t'],
  });
});

test('Cancel closes the form, and an answer that is refused stays typed in', async () => {
  const page = await asked();
  type(page.window, { '#answer': 'SQLite first' });
  await send(page.window, '#answering');
  assert.equal(text(page.window, '#notice'), 'TypeError: Failed to fetch');
  assert.ok(shown(page.window, '#answering'));
  assert.equal(field(page.window, '#answer').value, 'SQLite first');
  await click(page.window, '#unask');
  assert.ok(!shown(page.window, '#answering'));
});
