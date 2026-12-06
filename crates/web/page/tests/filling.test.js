import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NAMES } from '../tiles.js';
import { click, needed, opened } from './fake.js';

/** @typedef {import('happy-dom').Window} Window */

const WHOLE = '1 1 0px';
const LONE = { version: 1, root: { id: 'g1', panels: NAMES, active: 'map', folded: false } };
const HALVES = {
  version: 1,
  root: {
    id: 's1',
    split: 'row',
    sizes: [0.5, 0.5],
    children: [
      { id: 'g1', panels: NAMES.slice(0, 6), active: 'needs', folded: false },
      { id: 'g2', panels: NAMES.slice(6), active: 'knowledge', folded: false },
    ],
  },
};

/** @param {unknown} layout */
function stored(layout) {
  return { '/api/arrangement': () => ({ body: { layout, source: 'project', message: '' } }) };
}

/** @param {Window} window */
function root(window) {
  const [only, ...rest] = needed(window, '#tiles').children;
  assert.equal(rest.length, 0);
  return /** @type {HTMLElement} */ (/** @type {unknown} */ (only));
}

test('the outermost area grows to the whole width and height of the window, whatever it holds', async () => {
  const page = await opened();
  assert.equal(root(page.window).id, 'split-s1');
  assert.equal(root(page.window).style.flex, WHOLE);
});

test('a stored layout of one area fills the window, folded or not', async () => {
  const page = await opened(stored(LONE));
  assert.equal(root(page.window).id, 'group-g1');
  assert.equal(root(page.window).style.flex, WHOLE);
  await click(page.window, '#group-g1 .group-fold');
  assert.ok(root(page.window).classList.contains('folded'));
  assert.equal(root(page.window).style.flex, WHOLE);
});

test('an area that was a part and becomes the whole after a reset fills the window instead of keeping its share', async () => {
  const page = await opened({
    ...stored(HALVES),
    '/api/arrangement-reset': () => ({ body: { layout: LONE, source: 'default', message: '' } }),
  });
  assert.equal(needed(page.window, '#group-g1').style.flex, '500 1 0px');
  await click(page.window, '#layout-reset');
  assert.equal(root(page.window).id, 'group-g1');
  assert.equal(root(page.window).style.flex, WHOLE);
});
