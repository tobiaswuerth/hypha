import assert from 'node:assert/strict';
import { test } from 'node:test';
import { activate, move, usual } from '../tiles.js';
import { like, opened, sample } from './fake.js';
import { field, needed, send, shown, text } from './dom.js';

const SHARED = activate(move(usual(), 'drive', 'g5', 'center'), 'knowledge');
const STORED = { '/api/arrangement': () => ({ body: { layout: SHARED, source: 'default', message: '' } }) };

/** @param {import('happy-dom').Window} window */
function shownPanels(window) {
  return ['drive', 'knowledge'].filter((id) => shown(window, `#${id}`));
}

test('the scheduler, a tab beside the knowledge, shows while the project has no command, and stays out of the way once it has one', async () => {
  const bare = await opened(STORED);
  assert.deepEqual(shownPanels(bare.window), ['drive']);
  const driven = like({ drive: { ...sample.drive, command: 'agent {brief}', on: true, agents: 3, spent: 4 } });
  const page = await opened({ '/api/look': () => ({ body: driven }), ...STORED });
  assert.deepEqual(shownPanels(page.window), ['knowledge']);
  assert.equal(text(page.window, '#drive-state'), 'on');
  assert.equal(needed(page.window, '#drive-state').title, '3 at once · 4 of 30 runs spent');
  assert.equal(text(page.window, '#spent'), '4 of 30');
  assert.equal(field(page.window, '#agents').value, '3');
});

test('the scheduler stays as it is when the command is set from it, so that Pause stays in view', async () => {
  const seen = { now: like({}) };
  const page = await opened({
    '/api/look': () => ({ body: seen.now }),
    '/api/do': () => ({ body: { text: 'kept' } }),
    ...STORED,
  });
  assert.deepEqual(shownPanels(page.window), ['drive']);
  await send(page.window, '#driving');
  seen.now = like({ drive: { ...sample.drive, command: 'agent {brief}', on: true } });
  await page.timers[0]?.();
  assert.deepEqual(shownPanels(page.window), ['drive']);
  assert.equal(field(page.window, '#command').value, 'agent {brief}');
});

test('the form for a goal is open while the project has none, and folded away once it has one', async () => {
  const none = like({ nodes: [], links: [] });
  const page = await opened({ '/api/look': () => ({ body: none }) });
  assert.equal(needed(page.window, '#goaling-fold').hasAttribute('open'), true);
  assert.equal(text(page.window, '#drive-state'), 'paused');
  assert.equal(text(page.window, '#spent'), '0 of 30');
  const goals = await opened();
  assert.equal(needed(goals.window, '#goaling-fold').hasAttribute('open'), false);
});
