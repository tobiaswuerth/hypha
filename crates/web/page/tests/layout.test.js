import assert from 'node:assert/strict';
import { test } from 'node:test';
import { field, like, needed, opened, sample, send, text } from './fake.js';

/** @param {import('happy-dom').Window} window */
function folded(window) {
  return ['#drive', '#roles', '#goaling-fold'].map((selector) => needed(window, selector).hasAttribute('open'));
}

test('the scheduler stays open while the project has no command, and folds away once it has one', async () => {
  const bare = await opened();
  assert.deepEqual(folded(bare.window), [true, false, false]);
  const driven = like({ drive: { ...sample.drive, command: 'agent {brief}', on: true, agents: 3, spent: 4 } });
  const page = await opened({ '/api/look': () => ({ body: driven }) });
  assert.deepEqual(folded(page.window), [false, false, false]);
  assert.equal(text(page.window, '#drive-state'), 'on');
  assert.equal(needed(page.window, '#drive-state').title, '3 at once · 4 of 30 runs spent');
  assert.equal(text(page.window, '#spent'), '4 of 30');
  assert.equal(field(page.window, '#agents').value, '3');
});

test('the scheduler stays as it is when the command is set from it, so that Pause stays in view', async () => {
  const seen = { now: like({}) };
  const page = await opened({ '/api/look': () => ({ body: seen.now }), '/api/do': () => ({ body: { text: 'kept' } }) });
  assert.deepEqual(folded(page.window), [true, false, false]);
  await send(page.window, '#driving');
  seen.now = like({ drive: { ...sample.drive, command: 'agent {brief}', on: true } });
  await page.timers[0]?.();
  assert.deepEqual(folded(page.window), [true, false, false]);
  assert.equal(field(page.window, '#command').value, 'agent {brief}');
});

test('the form for a goal is open while the project has none, and folded away once it has one', async () => {
  const none = like({ nodes: [], links: [] });
  const page = await opened({ '/api/look': () => ({ body: none }) });
  assert.deepEqual(folded(page.window), [true, false, true]);
  assert.equal(text(page.window, '#drive-state'), 'paused');
  assert.equal(text(page.window, '#spent'), '0 of 30');
});
