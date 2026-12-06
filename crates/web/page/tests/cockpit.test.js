import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  click,
  like,
  needed,
  opened,
  press,
  SHOP,
  sample,
  send,
  settle,
  shown,
  submit,
  tap,
  text,
  type,
} from './fake.js';

/** @typedef {import('./fake.js').Route} Route */

const TABS = ['knowledge', 'shifts', 'activity', 'roles', 'detail'];
const SHOW = () => ({ body: { text: 't-wy7d task claimed' } });
const DRIVEN = like({ drive: { ...sample.drive, command: 'agent {brief}' } });

/** @param {Record<string, Route>} [routes] */
function driven(routes = {}) {
  return opened({ '/api/look': () => ({ body: DRIVEN }), ...routes });
}

/** @param {import('happy-dom').Window} window */
function selected(window) {
  return TABS.filter((name) => needed(window, `#tab-${name}`).getAttribute('aria-selected') === 'true');
}

/** @param {import('happy-dom').Window} window */
function panels(window) {
  return TABS.filter((name) => shown(window, `#${name}`));
}

/**
 * @param {import('happy-dom').Window} window
 * @param {string} from
 * @param {string} key
 */
async function keyed(window, from, key) {
  const event = new window.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true });
  needed(window, from).dispatchEvent(event);
  await settle();
  return event.defaultPrevented;
}

/** @param {{ sent: (path: string) => Record<string, unknown>[] }} page */
function kept(page) {
  return page.sent('/api/arrangement-keep');
}

test('the side area opens on Knowledge, with tabs that name their panels and show one at a time', async () => {
  const page = await driven();
  assert.equal(needed(page.window, '#tab-knowledge').parentElement?.getAttribute('role'), 'tablist');
  for (const name of TABS) {
    const tab = needed(page.window, `#tab-${name}`);
    assert.equal(tab.getAttribute('role'), 'tab');
    assert.equal(tab.getAttribute('aria-controls'), name);
    assert.equal(needed(page.window, `#${name}`).getAttribute('role'), 'tabpanel');
    assert.equal(needed(page.window, `#${name}`).getAttribute('aria-labelledby'), `tab-${name}`);
  }
  assert.deepEqual(selected(page.window), ['knowledge']);
  assert.deepEqual(panels(page.window), ['knowledge']);
  assert.equal(text(page.window, '#tab-shifts'), 'Runs');
  assert.equal(text(page.window, '#tab-drive'), 'Scheduler');
  await click(page.window, '#tab-activity');
  assert.deepEqual(selected(page.window), ['activity']);
  assert.deepEqual(panels(page.window), ['activity']);
  await click(page.window, '#tab-drive');
  assert.ok(shown(page.window, '#drive'));
  assert.deepEqual(panels(page.window), ['activity']);
});

test('the selected tab is kept for the project on the server, and a reload finds it again', async () => {
  const page = await driven();
  assert.deepEqual(kept(page), []);
  await click(page.window, '#tab-shifts');
  assert.equal(kept(page).length, 1);
  const [saved] = kept(page);
  assert.equal(saved?.['folder'], SHOP);
  const layout = saved?.['layout'];
  const again = await driven({ '/api/arrangement': () => ({ body: { layout, source: 'project', message: '' } }) });
  assert.deepEqual(selected(again.window), ['shifts']);
  assert.deepEqual(panels(again.window), ['shifts']);
  assert.deepEqual(kept(again), []);
});

test('the arrow keys, Home and End move from tab to tab and wrap around', async () => {
  const page = await driven();
  assert.equal(await keyed(page.window, '#tab-knowledge', 'ArrowRight'), true);
  assert.deepEqual(selected(page.window), ['shifts']);
  assert.equal(page.window.document.activeElement?.id, 'tab-shifts');
  await keyed(page.window, '#tab-shifts', 'ArrowLeft');
  await keyed(page.window, '#tab-knowledge', 'ArrowLeft');
  assert.deepEqual(selected(page.window), ['detail']);
  await keyed(page.window, '#tab-detail', 'ArrowRight');
  assert.deepEqual(selected(page.window), ['knowledge']);
  await keyed(page.window, '#tab-knowledge', 'End');
  assert.deepEqual(selected(page.window), ['detail']);
  await keyed(page.window, '#tab-detail', 'Home');
  assert.deepEqual(selected(page.window), ['knowledge']);
  assert.equal(await keyed(page.window, '#tab-knowledge', 'a'), false);
  assert.deepEqual(selected(page.window), ['knowledge']);
  assert.equal(needed(page.window, '#tab-knowledge').getAttribute('tabindex'), '0');
  assert.equal(needed(page.window, '#tab-roles').getAttribute('tabindex'), '-1');
  assert.equal(await keyed(page.window, '#goals-body', 'ArrowRight'), false);
  assert.deepEqual(selected(page.window), ['knowledge']);
});

test('an area folds away to its heading, which keeps the map wide, and unfolds on its button or on a tab', async () => {
  const page = await driven();
  const area = needed(page.window, '#group-g5');
  const toggle = area?.querySelector('.group-fold');
  assert.equal(toggle?.getAttribute('aria-expanded'), 'true');
  assert.ok(!area?.classList.contains('folded'));
  await click(page.window, '#group-g5 .group-fold');
  const folded = needed(page.window, '#group-g5');
  assert.ok(folded.classList.contains('folded'));
  assert.equal(folded.querySelector('.group-fold')?.getAttribute('aria-expanded'), 'false');
  assert.deepEqual(panels(page.window), []);
  assert.equal(kept(page).length, 1);
  await click(page.window, '#group-g5 .group-fold');
  assert.ok(!needed(page.window, '#group-g5').classList.contains('folded'));
  assert.deepEqual(panels(page.window), ['knowledge']);
  await click(page.window, '#group-g5 .group-fold');
  await click(page.window, '#tab-activity');
  assert.ok(!needed(page.window, '#group-g5').classList.contains('folded'));
  assert.deepEqual(panels(page.window), ['activity']);
});

test('a clicked id opens the Node tab, also in a folded area, and its close returns to the tab before', async () => {
  const page = await driven({ '/api/show': SHOW });
  assert.equal(text(page.window, '#detail-text'), '');
  await click(page.window, '#tab-activity');
  await click(page.window, '#group-g5 .group-fold');
  await click(page.window, '#agents-body .claim .id');
  assert.ok(!needed(page.window, '#group-g5').classList.contains('folded'));
  assert.deepEqual(selected(page.window), ['detail']);
  assert.deepEqual(panels(page.window), ['detail']);
  assert.equal(needed(page.window, '#tab-detail').textContent, 'Node');
  assert.equal(text(page.window, '#detail-title'), 't-wy7d');
  await click(page.window, '#tab-knowledge');
  assert.deepEqual(panels(page.window), ['knowledge']);
  await click(page.window, '#tab-detail');
  assert.deepEqual(panels(page.window), ['detail']);
  await click(page.window, '#close');
  assert.deepEqual(selected(page.window), ['knowledge']);
  assert.equal(text(page.window, '#detail-title'), '');
  assert.equal(text(page.window, '#detail-text'), '');
  await click(page.window, '#agents-body .claim .id');
  await click(page.window, '#tab-roles');
  await press(page.window, 'Escape');
  assert.deepEqual(selected(page.window), ['roles']);
  assert.equal(text(page.window, '#detail-text'), '');
  const before = kept(page).length;
  await press(page.window, 'Escape');
  assert.equal(kept(page).length, before);
});

test('changing the project closes the node that is shown, and shows the layout of that project', async () => {
  const page = await driven({ '/api/show': SHOW });
  await click(page.window, '#tab-activity');
  await click(page.window, '#agents-body .claim .id');
  assert.deepEqual(selected(page.window), ['detail']);
  await click(page.window, '#projects .project button');
  assert.equal(text(page.window, '#detail-text'), '');
  assert.deepEqual(selected(page.window), ['knowledge']);
});

test('the first trace opens the folded traces area, and a later fold stays while traces are open', async () => {
  const job = {
    n: 3,
    name: 'a',
    role: 'work',
    node: 't-wy7d',
    startedAt: sample.now - 60,
    endedAt: 0,
    ending: '',
    result: '',
  };
  const running = like({
    drive: DRIVEN.drive,
    runs: [{ name: 'a', command: 'agent', startedAt: sample.now - 60, stop: false, minutes: 5 }],
    jobs: [job],
  });
  const page = await opened({
    '/api/look': () => ({ body: running }),
    '/api/trace': () => ({ body: { text: '', next: 0, more: false } }),
  });
  const area = '#group-g6';
  assert.ok(needed(page.window, area).classList.contains('folded'));
  assert.ok(shown(page.window, '#dock') === false);
  assert.equal(text(page.window, '#traces-empty').slice(0, 14), 'No trace is op');
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.ok(!needed(page.window, area).classList.contains('folded'));
  assert.ok(shown(page.window, '#traces'));
  assert.ok(shown(page.window, '#dock'));
  await click(page.window, `${area} .group-fold`);
  assert.ok(needed(page.window, area).classList.contains('folded'));
  await page.timers[0]?.();
  assert.ok(needed(page.window, area).classList.contains('folded'));
  await click(page.window, '#dock-all');
  assert.ok(!shown(page.window, '#dock'));
});

test('the plus beside the projects shows the form to open or create one, and a project opened hides it again', async () => {
  const page = await opened();
  const plus = needed(page.window, '#plus');
  assert.ok(!shown(page.window, '#adding'));
  assert.equal(plus.getAttribute('aria-expanded'), 'false');
  await click(page.window, '#plus');
  assert.ok(shown(page.window, '#adding'));
  assert.equal(plus.getAttribute('aria-expanded'), 'true');
  assert.equal(page.window.document.activeElement?.id, 'folder');
  await click(page.window, '#plus');
  assert.ok(!shown(page.window, '#adding'));
  await click(page.window, '#plus');
  await submit(page.window, '/home/me/barn');
  assert.ok(shown(page.window, '#adding'));
  await submit(page.window, '/home/me/shop');
  assert.ok(!shown(page.window, '#adding'));
  assert.equal(plus.getAttribute('aria-expanded'), 'false');
});

test('without a project the form to open one is shown at once', async () => {
  const none = { body: { folder: '/home/me', version: '0.1.0', projects: [] } };
  const page = await opened({ '/api/hello': () => none });
  assert.ok(shown(page.window, '#adding'));
  type(page.window, { '#folder': '' });
  await send(page.window, '#adding');
  assert.ok(shown(page.window, '#adding'));
});
