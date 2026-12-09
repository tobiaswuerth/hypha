import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened } from './fake.js';
import { needed, text } from './dom.js';

test('the form for a goal is open while the project has none, and folded away once it has one', async () => {
  const none = like({ nodes: [], links: [] });
  const page = await opened({ '/api/look': () => ({ body: none }) });
  assert.equal(needed(page.window, '#goaling-fold').hasAttribute('open'), true);
  assert.equal(text(page.window, '#drive-state'), 'paused');
  assert.equal(text(page.window, '#spent'), '0 of 30 runs spent');
  const goals = await opened();
  assert.equal(needed(goals.window, '#goaling-fold').hasAttribute('open'), false);
});
