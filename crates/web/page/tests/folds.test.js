import assert from 'node:assert/strict';
import { test } from 'node:test';
import { FOLDS } from '../panels.js';
import { click, like, needed, opened, sample } from './fake.js';

const PANELS = ['needs', 'workers', 'shifts', 'goals', 'drive', 'roles', 'activity'];
const USUAL = [true, true, true, true, true, false, true];

/** @param {import('happy-dom').Window} window */
function states(window) {
  return PANELS.map((id) => needed(window, `#${id}`).hasAttribute('open'));
}

test('every panel of the sidebar folds on a click of its heading and unfolds on another', async () => {
  const page = await opened();
  assert.deepEqual(states(page.window), USUAL);
  for (const id of PANELS) {
    assert.equal(needed(page.window, `#${id}`).tagName, 'DETAILS');
    assert.ok(needed(page.window, `#${id}`).classList.contains('fold'));
  }
  await click(page.window, '#goals > summary');
  assert.equal(needed(page.window, '#goals').hasAttribute('open'), false);
  await click(page.window, '#goals > summary');
  assert.equal(needed(page.window, '#goals').hasAttribute('open'), true);
});

test('which panels are folded survives a reload, and a redraw leaves them as they are', async () => {
  const page = await opened();
  await click(page.window, '#goals > summary');
  await click(page.window, '#roles > summary');
  const kept = String(page.window.localStorage.getItem(FOLDS));
  assert.deepEqual(JSON.parse(kept), { drive: true, goals: false, roles: true });
  const changed = like({ drive: { ...sample.drive, spent: 5 } });
  const again = await opened({ '/api/look': () => ({ body: changed }) }, { stored: { [FOLDS]: kept } });
  const wanted = [true, true, true, false, true, true, true];
  assert.deepEqual(states(again.window), wanted);
  await again.timers[0]?.();
  assert.deepEqual(states(again.window), wanted);
});

test('a remembered state of the scheduler wins over its default, and unreadable memory is ignored', async () => {
  const closed = await opened({}, { stored: { [FOLDS]: '{"drive":false}' } });
  assert.equal(needed(closed.window, '#drive').hasAttribute('open'), false);
  const opens = await opened({}, { stored: { [FOLDS]: '{"drive":true}' } });
  assert.equal(needed(opens.window, '#drive').hasAttribute('open'), true);
  const broken = await opened({}, { stored: { [FOLDS]: 'nonsense' } });
  assert.deepEqual(states(broken.window), USUAL);
  const odd = await opened({}, { stored: { [FOLDS]: '[1]' } });
  assert.deepEqual(states(odd.window), USUAL);
});
