import assert from 'node:assert/strict';
import { test } from 'node:test';
import { SIDE } from '../frame.js';
import { click, needed, opened, press, send, settle, shown, submit, type } from './fake.js';

const TABS = ['knowledge', 'shifts', 'activity', 'setup', 'detail'];
const SHOW = () => ({ body: { text: 't-wy7d task claimed' } });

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
 * @param {string} tab
 * @param {string} key
 */
async function keyed(window, tab, key) {
  const event = new window.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true });
  needed(window, `#tab-${tab}`).dispatchEvent(event);
  await settle();
  return event.defaultPrevented;
}

test('the side panel opens on Knowledge, with tabs that name their panels and show one at a time', async () => {
  const page = await opened();
  assert.equal(needed(page.window, '#tabs').getAttribute('role'), 'tablist');
  for (const name of TABS) {
    const tab = needed(page.window, `#tab-${name}`);
    assert.equal(tab.getAttribute('role'), 'tab');
    assert.equal(tab.getAttribute('aria-controls'), name);
    assert.equal(needed(page.window, `#${name}`).getAttribute('role'), 'tabpanel');
    assert.equal(needed(page.window, `#${name}`).getAttribute('aria-labelledby'), `tab-${name}`);
  }
  assert.deepEqual(selected(page.window), ['knowledge']);
  assert.deepEqual(panels(page.window), ['knowledge']);
  assert.ok(!shown(page.window, '#tab-detail'));
  await click(page.window, '#tab-activity');
  assert.deepEqual(selected(page.window), ['activity']);
  assert.deepEqual(panels(page.window), ['activity']);
  await click(page.window, '#tab-setup');
  assert.deepEqual(panels(page.window), ['setup']);
});

test('the selected tab survives a reload, and unreadable memory is ignored', async () => {
  const page = await opened();
  await click(page.window, '#tab-shifts');
  const kept = String(page.window.localStorage.getItem(SIDE));
  assert.deepEqual(JSON.parse(kept), { open: true, tab: 'shifts' });
  const again = await opened({}, { stored: { [SIDE]: kept } });
  assert.deepEqual(selected(again.window), ['shifts']);
  for (const bad of ['nonsense', '[1]', 'null', '{"tab":"detail","open":"yes"}', '{"tab":"nowhere"}']) {
    const other = await opened({}, { stored: { [SIDE]: bad } });
    assert.deepEqual(selected(other.window), ['knowledge']);
    assert.ok(shown(other.window, '#knowledge'));
  }
});

test('the arrow keys, Home and End move from tab to tab and wrap around', async () => {
  const page = await opened();
  assert.equal(await keyed(page.window, 'knowledge', 'ArrowRight'), true);
  assert.deepEqual(selected(page.window), ['shifts']);
  assert.equal(page.window.document.activeElement?.id, 'tab-shifts');
  await keyed(page.window, 'shifts', 'ArrowLeft');
  await keyed(page.window, 'knowledge', 'ArrowLeft');
  assert.deepEqual(selected(page.window), ['setup']);
  await keyed(page.window, 'setup', 'ArrowRight');
  assert.deepEqual(selected(page.window), ['knowledge']);
  await keyed(page.window, 'knowledge', 'End');
  assert.deepEqual(selected(page.window), ['setup']);
  await keyed(page.window, 'setup', 'Home');
  assert.deepEqual(selected(page.window), ['knowledge']);
  assert.equal(await keyed(page.window, 'knowledge', 'a'), false);
  assert.deepEqual(selected(page.window), ['knowledge']);
  assert.equal(needed(page.window, '#tab-knowledge').getAttribute('tabindex'), '0');
  assert.equal(needed(page.window, '#tab-setup').getAttribute('tabindex'), '-1');
});

test('the panel folds away to a strip, which keeps the map wide, and unfolds again, also after a reload', async () => {
  const page = await opened();
  const toggle = needed(page.window, '#side-toggle');
  assert.equal(toggle.getAttribute('aria-expanded'), 'true');
  assert.ok(!needed(page.window, '#side').classList.contains('collapsed'));
  await click(page.window, '#side-toggle');
  assert.equal(toggle.getAttribute('aria-expanded'), 'false');
  assert.ok(needed(page.window, '#side').classList.contains('collapsed'));
  assert.deepEqual(panels(page.window), []);
  assert.ok(!shown(page.window, '#tabs'));
  const kept = String(page.window.localStorage.getItem(SIDE));
  assert.deepEqual(JSON.parse(kept), { open: false, tab: 'knowledge' });
  const again = await opened({}, { stored: { [SIDE]: kept } });
  assert.ok(needed(again.window, '#side').classList.contains('collapsed'));
  assert.deepEqual(panels(again.window), []);
  await click(again.window, '#side-toggle');
  assert.deepEqual(panels(again.window), ['knowledge']);
  assert.ok(shown(again.window, '#tabs'));
});

test('a clicked id opens the Node tab, also in a folded panel, and its close returns to the tab before', async () => {
  const page = await opened({ '/api/show': SHOW });
  await click(page.window, '#tab-activity');
  await click(page.window, '#side-toggle');
  await click(page.window, '#agents-body .claim .id');
  assert.ok(!needed(page.window, '#side').classList.contains('collapsed'));
  assert.ok(shown(page.window, '#tab-detail'));
  assert.deepEqual(selected(page.window), ['detail']);
  assert.deepEqual(panels(page.window), ['detail']);
  assert.equal(needed(page.window, '#tab-detail').textContent, 'Node');
  assert.deepEqual(JSON.parse(String(page.window.localStorage.getItem(SIDE))), { open: false, tab: 'activity' });
  await click(page.window, '#tab-knowledge');
  assert.deepEqual(panels(page.window), ['knowledge']);
  assert.ok(shown(page.window, '#tab-detail'));
  await click(page.window, '#tab-detail');
  assert.deepEqual(panels(page.window), ['detail']);
  await click(page.window, '#close');
  assert.deepEqual(selected(page.window), ['knowledge']);
  assert.ok(!shown(page.window, '#tab-detail'));
  await click(page.window, '#agents-body .claim .id');
  await click(page.window, '#tab-setup');
  await press(page.window, 'Escape');
  assert.deepEqual(selected(page.window), ['setup']);
  assert.ok(!shown(page.window, '#tab-detail'));
});

test('the arrow keys also reach the Node tab while a node is open', async () => {
  const page = await opened({ '/api/show': SHOW });
  await click(page.window, '#agents-body .claim .id');
  await keyed(page.window, 'detail', 'ArrowRight');
  assert.deepEqual(selected(page.window), ['knowledge']);
  await keyed(page.window, 'knowledge', 'ArrowLeft');
  assert.deepEqual(selected(page.window), ['detail']);
  await keyed(page.window, 'detail', 'Home');
  await keyed(page.window, 'knowledge', 'End');
  assert.deepEqual(selected(page.window), ['detail']);
});

test('changing the project closes the Node tab', async () => {
  const page = await opened({ '/api/show': SHOW });
  await click(page.window, '#tab-activity');
  await click(page.window, '#agents-body .claim .id');
  await click(page.window, '#projects .project button');
  assert.ok(!shown(page.window, '#tab-detail'));
  assert.deepEqual(selected(page.window), ['activity']);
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
