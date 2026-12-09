import assert from 'node:assert/strict';
import { test } from 'node:test';
import { SHOWS } from '../map.js';
import { BARN, like, opened, SHOP, sample } from './fake.js';
import { click, mouse, needed } from './dom.js';
import { nested, SHOW } from './nested.js';

/** @typedef {import('happy-dom').Window} Window */

const NO_GOAL = /^No goal yet/u;
const TOOLS = ['map-fit', 'map-focus', 'fold-all', 'unfold-all', 'map-notes', 'map-packed'];
const UNFOCUSED = 'The chosen goal is not on the map: choose an open goal under Goals to focus on it';
const KEPT = `${SHOWS}${SHOP}`;
const STATES = {
  ...sample.states,
  't-s1': { name: 'running', ids: [], by: 'a', count: 0 },
  't-s2': { name: 'ready', ids: [], by: '', count: 0 },
};

/** @param {Window} window */
function viewBox(window) {
  return String(needed(window, '#map-body svg').getAttribute('viewBox')).split(' ').map(Number);
}

/**
 * @param {Window} window
 * @param {string} selector
 */
async function pressedAnyway(window, selector) {
  const button = needed(window, selector);
  button.removeAttribute('disabled');
  await click(window, selector);
  button.setAttribute('disabled', '');
}

test('Focus goal in a project without goals is off, and folds, keeps and moves nothing', async () => {
  const bare = like({ nodes: sample.nodes.filter((node) => node.kind !== 'goal') });
  const page = await opened({ '/api/look': () => ({ body: bare }) });
  const box = viewBox(page.window);
  assert.equal(needed(page.window, '#map-focus').hasAttribute('disabled'), true);
  await pressedAnyway(page.window, '#map-focus');
  assert.deepEqual(viewBox(page.window), box);
  assert.equal(page.host.localStorage.getItem(KEPT), null);
});

test('with the open project forgotten the map is empty, its buttons are off and do nothing, and nothing is kept for no project', async () => {
  const page = await opened({ ...SHOW, '/api/forget': () => ({ body: { projects: [] } }) });
  /** @type {string[]} */
  const errors = [];
  page.window.addEventListener('error', (event) => errors.push(String(Reflect.get(event, 'error'))));
  await click(page.window, '#projects .project button:last-child');
  assert.equal(needed(page.window, '#map-body').childElementCount, 0);
  for (const id of TOOLS) {
    assert.equal(needed(page.window, `#${id}`).hasAttribute('disabled'), true, id);
    await pressedAnyway(page.window, `#${id}`);
  }
  assert.deepEqual(errors, []);
  assert.equal(needed(page.window, '#map-body').childElementCount, 0);
  const stored = Array.from({ length: page.host.localStorage.length }, (_, at) => page.host.localStorage.key(at));
  assert.deepEqual(
    stored.filter((key) => String(key).startsWith(SHOWS)),
    [],
  );
});

test('Focus goal is off while the chosen goal is not on the map, and says why, and on again for a goal it draws', async () => {
  const snapshot = nested({ states: STATES });
  const dropped = snapshot.nodes.find((node) => node.id === 'g-wy7d');
  if (dropped !== undefined) {
    dropped.status = 'dropped';
  }
  const page = await opened({ '/api/look': () => ({ body: snapshot }), ...SHOW });
  const focus = needed(page.window, '#map-focus');
  assert.equal(focus.hasAttribute('disabled'), false);
  const usual = focus.getAttribute('title');
  const tab = (/** @type {string} */ id) =>
    [...page.window.document.querySelectorAll('#goals-body .tabs button')].find((one) =>
      one.textContent?.startsWith(id),
    );
  tab('g-wy7d')?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  await mouse(page.window, '#map-body', 'mousemove');
  assert.equal(focus.hasAttribute('disabled'), true);
  assert.equal(focus.getAttribute('title'), UNFOCUSED);
  const box = viewBox(page.window);
  await pressedAnyway(page.window, '#map-focus');
  assert.deepEqual(viewBox(page.window), box);
  assert.equal(page.host.localStorage.getItem(KEPT), null);
  tab('g-sub1')?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  await mouse(page.window, '#map-body', 'mousemove');
  assert.equal(focus.hasAttribute('disabled'), false);
  assert.equal(focus.getAttribute('title'), usual);
});

test('while another project opens, the map is empty and its buttons are off, until its first look draws it', async () => {
  /** @type {(value: { body: unknown }) => void} */
  let answer = () => undefined;
  const waiting = new Promise((resolve) => {
    answer = resolve;
  });
  const page = await opened({
    '/api/hello': () => ({ body: { folder: SHOP, version: '0.1.0', projects: [SHOP, BARN] } }),
    '/api/look': (body) => (String(body['folder']) === BARN ? waiting : { body: sample }),
  });
  assert.equal(needed(page.window, '#map-fit').hasAttribute('disabled'), false);
  const opening = click(page.window, '#projects .project:last-child button:first-child');
  await mouse(page.window, '#map-body', 'mousemove');
  assert.equal(needed(page.window, '#map-body').childElementCount, 0);
  assert.ok(TOOLS.every((id) => needed(page.window, `#${id}`).hasAttribute('disabled')));
  answer({ body: like({ project: BARN }) });
  await opening;
  await mouse(page.window, '#map-body', 'mousemove');
  assert.equal(needed(page.window, '#map-body').childElementCount, 1);
  assert.equal(needed(page.window, '#map-fit').hasAttribute('disabled'), false);
});

test('a project whose map says it has no goal yet says so again after another project with the same words opened', async () => {
  const page = await opened({
    '/api/hello': () => ({ body: { folder: SHOP, version: '0.1.0', projects: [SHOP, BARN] } }),
    '/api/look': (body) => ({ body: like({ project: String(body['folder']), nodes: [], links: [] }) }),
  });
  const told = needed(page.window, '#map-body').textContent;
  assert.match(String(told), NO_GOAL);
  await click(page.window, '#projects .project:last-child button:first-child');
  await mouse(page.window, '#map-body', 'mousemove');
  assert.equal(needed(page.window, '#map-body').textContent, told);
});
