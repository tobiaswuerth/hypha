import assert from 'node:assert/strict';
import { test } from 'node:test';
import { move, usual } from '../tiles.js';
import { like, opened, sample, SHOP } from './fake.js';
import { all, click, needed, settle, text } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */

const DRIVEN = like({ drive: { ...sample.drive, command: 'agent {brief}' } });
const MOVED = move(usual(), 'goals', 'g4', 'center');
const FAILED = {
  status: 422,
  body: { error: 'the layout is refused: its version is not 1: reload the page and arrange it again' },
};

/**
 * @param {Record<string, Route>} [routes]
 * @param {import('./fake.js').Options} [options]
 */
function driven(routes = {}, options = {}) {
  return opened({ '/api/look': () => ({ body: DRIVEN }), ...routes }, options);
}

/** @param {unknown} layout */
function stored(layout) {
  return { '/api/arrangement': () => ({ body: { layout, source: 'project', message: '' } }) };
}

/** @param {import('happy-dom').Window} window */
function mapTabs(window) {
  return all(window, '#group-g4 [role="tab"]');
}

test('a project opens with the layout the server keeps for it', async () => {
  const page = await driven(stored(MOVED));
  assert.deepEqual(mapTabs(page.window), ['Map', 'Flow', 'Goals']);
  assert.equal(page.window.document.getElementById('group-g2'), null);
  assert.deepEqual(page.sent('/api/arrangement'), [{ folder: SHOP }]);
  assert.equal(text(page.window, '#notice'), '');
});

test('without a stored layout the built-in one is used, and nothing is said', async () => {
  const page = await driven();
  assert.deepEqual(mapTabs(page.window), ['Map', 'Flow']);
  assert.ok(needed(page.window, '#notice').hasAttribute('hidden'));
});

test('a stored layout that names no panel the page knows falls back to the built-in one with a message', async () => {
  const page = await driven(stored({ version: 7, root: {} }));
  assert.deepEqual(mapTabs(page.window), ['Map', 'Flow']);
  assert.equal(
    text(page.window, '#notice'),
    'the stored layout names no panel this page knows: the built-in layout applies',
  );
  assert.ok(needed(page.window, '#notice').classList.contains('failed'));
});

test('a layout from an older version of the page is mended: panels it lacks come back beside their kin', async () => {
  const old = JSON.parse(JSON.stringify(usual()));
  old.root.children[0].children[2].panels = ['knowledge', 'shifts', 'nowhere'];
  const page = await driven(stored(old));
  assert.deepEqual(all(page.window, '#group-g5 [role="tab"]').slice(0, 3), ['Knowledge', 'Runs', 'Activity']);
  assert.equal(all(page.window, '.group [role="tab"]').length, 9);
});

test('the message of the server is shown, whether or not a layout came with it', async () => {
  const message = 'the layout of this project, .hypha/layout.json, is broken (not JSON): the default layout applies';
  const page = await driven({ '/api/arrangement': () => ({ body: { layout: usual(), source: 'default', message } }) });
  assert.equal(text(page.window, '#notice'), message);
  assert.ok(needed(page.window, '#notice').classList.contains('failed'));
  const bare = await driven({ '/api/arrangement': () => ({ body: { layout: null, source: 'none', message } }) });
  assert.equal(text(bare.window, '#notice'), message);
});

test('a layout that cannot be read from the server leaves the built-in one and says why', async () => {
  const page = await driven({ '/api/arrangement': () => FAILED });
  assert.deepEqual(mapTabs(page.window), ['Map', 'Flow']);
  assert.ok(text(page.window, '#notice').startsWith('the layout is refused'));
});

test('Save as default sends the layout that is shown and tells what it did', async () => {
  const page = await driven({
    ...stored(MOVED),
    '/api/arrangement-default': () => ({
      body: { text: 'kept this layout as the default of every project without its own' },
    }),
  });
  await click(page.window, '#layout-save');
  assert.deepEqual(page.sent('/api/arrangement-default'), [{ layout: MOVED }]);
  assert.equal(text(page.window, '#notice'), 'kept this layout as the default of every project without its own');
  assert.ok(!needed(page.window, '#notice').classList.contains('failed'));
});

test('Save as default that the server refuses says so', async () => {
  const page = await driven({ '/api/arrangement-default': () => FAILED });
  await click(page.window, '#layout-save');
  assert.ok(text(page.window, '#notice').startsWith('the layout is refused'));
  assert.ok(needed(page.window, '#notice').classList.contains('failed'));
});

test('Reset layout drops what the project keeps and shows the default again', async () => {
  const page = await driven({
    ...stored(MOVED),
    '/api/arrangement-reset': () => ({ body: { layout: usual(), source: 'default', message: '' } }),
  });
  assert.deepEqual(mapTabs(page.window), ['Map', 'Flow', 'Goals']);
  await click(page.window, '#layout-reset');
  assert.deepEqual(page.sent('/api/arrangement-reset'), [{ folder: SHOP }]);
  assert.deepEqual(mapTabs(page.window), ['Map', 'Flow']);
  assert.equal(text(page.window, '#notice'), 'this project follows the default layout again');
  assert.ok(!needed(page.window, '#notice').classList.contains('failed'));
});

test('Reset layout shows the message of the server when the default itself is broken, and a refusal as it is', async () => {
  const message =
    'the default layout, layout.json in the home folder of hypha, is broken (not JSON): the built-in layout applies';
  const page = await driven({ '/api/arrangement-reset': () => ({ body: { layout: null, source: 'none', message } }) });
  await click(page.window, '#layout-reset');
  assert.equal(text(page.window, '#notice'), message);
  assert.ok(needed(page.window, '#notice').classList.contains('failed'));
  const refused = await driven({ '/api/arrangement-reset': () => FAILED });
  await click(refused.window, '#layout-reset');
  assert.ok(text(refused.window, '#notice').startsWith('the layout is refused'));
});

test('without a project, Reset layout and a click on a tab call nothing', async () => {
  const none = { body: { folder: '/home/me', version: '0.1.0', projects: [] } };
  const page = await opened({ '/api/hello': () => none });
  await click(page.window, '#layout-reset');
  await click(page.window, '#tab-shifts');
  assert.deepEqual(
    page.calls.map((one) => one.path).filter((path) => path.startsWith('/api/arrangement')),
    [],
  );
  assert.equal(needed(page.window, '#tab-shifts').getAttribute('aria-selected'), 'true');
});

test('changes made while a save is under way are saved once more, last, and a failed save says so', async () => {
  /** @type {(() => void)[]} */
  const gates = [];
  const waiting = () =>
    new Promise((resolve) => {
      gates.push(() => resolve({ body: { text: 'kept' } }));
    });
  const page = await driven({ '/api/arrangement-keep': () => /** @type {never} */ (waiting()) });
  await click(page.window, '#tab-shifts');
  await click(page.window, '#tab-activity');
  await click(page.window, '#tab-knowledge');
  assert.equal(page.sent('/api/arrangement-keep').length, 1);
  gates.shift()?.();
  await settle();
  await settle();
  assert.equal(page.sent('/api/arrangement-keep').length, 2);
  const layouts = page.sent('/api/arrangement-keep').map((one) => JSON.stringify(one['layout']));
  assert.ok(layouts[0]?.includes('"active":"shifts"'));
  assert.ok(layouts[1]?.includes('"active":"knowledge"'));
  gates.shift()?.();
  await settle();
  assert.equal(page.sent('/api/arrangement-keep').length, 2);
  const failing = await driven({ '/api/arrangement-keep': () => FAILED });
  await click(failing.window, '#tab-shifts');
  assert.ok(text(failing.window, '#notice').startsWith('the layout is refused'));
  await click(failing.window, '#tab-activity');
  assert.equal(failing.sent('/api/arrangement-keep').length, 2);
});

test('the page does not keep layouts in the browser any more', async () => {
  const page = await driven();
  await click(page.window, '#tab-shifts');
  const keys = Array.from({ length: page.window.localStorage.length }, (_, at) => page.window.localStorage.key(at));
  assert.deepEqual(
    keys.filter((key) => ['hypha.side', 'hypha.folds', 'hypha.dock'].includes(String(key))),
    [],
  );
});
