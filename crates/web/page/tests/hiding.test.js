import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hide } from '../hiding.js';
import { NAMES, PANELS, usual } from '../tiles.js';
import { all, click, needed, pointer, settle, shown, tap, text } from './dom.js';
import { like, opened, sample } from './fake.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('happy-dom').Window} Window */

const DRIVEN = like({ drive: { ...sample.drive, command: 'agent {brief}' } });
const SHOW = () => ({ body: { text: 't-wy7d task claimed' } });
const BAR = ['projects', 'plus', 'live', 'panels'];
const STEERING = ['drive-state', 'fewer', 'agents', 'more', 'spent', 'start', 'layout-save', 'layout-reset', 'stop'];
const EARLIER = {
  version: 1,
  root: {
    id: 's1',
    split: 'column',
    sizes: [0.625, 0.375],
    children: [
      {
        id: 's2',
        split: 'row',
        sizes: [0.25, 0.5, 0.25],
        children: [
          { id: 'g1', panels: ['needs', 'goals', 'workers'], active: 'needs', folded: false },
          { id: 'g4', panels: ['map', 'flow'], active: 'map', folded: false },
          {
            id: 'g5',
            panels: ['knowledge', 'shifts', 'activity', 'drive', 'roles', 'detail'],
            active: 'knowledge',
            folded: false,
          },
        ],
      },
      { id: 'g6', panels: ['traces'], active: 'traces', folded: true },
    ],
  },
};

/**
 * @param {unknown} layout
 * @param {Record<string, Route>} [more]
 */
function stored(layout, more = {}) {
  return opened({
    '/api/look': () => ({ body: DRIVEN }),
    '/api/arrangement': () => ({ body: { layout, source: 'default', message: '' } }),
    ...more,
  });
}

/** @param {{ sent: (path: string) => Record<string, unknown>[] }} page */
function lastKept(page) {
  const [last] = page.sent('/api/arrangement-keep').slice(-1);
  return /** @type {import('../types.js').Layout} */ (last?.['layout']);
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} key
 */
async function keyed(window, selector, key) {
  needed(window, selector).dispatchEvent(new window.KeyboardEvent('keydown', { key, bubbles: true }));
  await settle();
}

/**
 * @param {Window} window
 * @param {string} from
 * @param {string | null} to
 */
async function left(window, from, to) {
  const relatedTarget = to === null ? null : needed(window, to);
  needed(window, from).dispatchEvent(new window.FocusEvent('focusout', { bubbles: true, relatedTarget }));
  await settle();
}

/** @param {Window} window */
function pressed(window) {
  return all(window, '#panel-list button[aria-pressed="false"]');
}

test('the Drive panel and the Scheduler stand side by side on top, and the bar keeps the projects, the status and the menu', async () => {
  const page = await stored(null);
  assert.deepEqual(all(page.window, '#group-g7 [role="tab"]'), ['Drive']);
  assert.deepEqual(all(page.window, '#group-g8 [role="tab"]'), ['Scheduler']);
  assert.ok(shown(page.window, '#controls') && shown(page.window, '#drive'));
  const bar = needed(page.window, 'body > header');
  assert.deepEqual(
    BAR.filter((id) => bar.querySelector(`#${id}`) !== null),
    BAR,
  );
  assert.deepEqual(
    STEERING.filter((id) => needed(page.window, '#controls').querySelector(`#${id}`) !== null),
    STEERING,
  );
  assert.equal(bar.querySelector('#start, #stop, #layout-save'), null);
  assert.equal(needed(page.window, '#group-g7').getAttribute('data-group'), 'g7');
});

test('the menu of panels lists each as shown, hides one on a press, and shows it again beside its kin', async () => {
  const page = await stored(null);
  assert.ok(!shown(page.window, '#panel-list'));
  await click(page.window, '#panels');
  assert.ok(shown(page.window, '#panel-list'));
  assert.equal(needed(page.window, '#panels').getAttribute('aria-expanded'), 'true');
  assert.deepEqual(
    all(page.window, '#panel-list button'),
    PANELS.map((one) => one.title),
  );
  assert.deepEqual(pressed(page.window), []);
  await tap(page.window, '#panel-list', 'Goals');
  assert.equal(needed(page.window, '#goals').parentElement?.id, 'shelf');
  assert.equal(page.window.document.getElementById('group-g2'), null);
  assert.deepEqual(pressed(page.window), ['Goals']);
  assert.equal(text(page.window, '#panels'), 'Panels · 1 hidden');
  assert.equal(needed(page.window, '#panel-list [data-panel="goals"]').title, 'Show Goals again');
  assert.deepEqual(lastKept(page).hidden, ['goals']);
  assert.ok(shown(page.window, '#panel-list'));
  await tap(page.window, '#panel-list', 'Goals');
  assert.ok(shown(page.window, '#goals'));
  assert.equal(needed(page.window, '#tab-goals').getAttribute('aria-selected'), 'true');
  assert.equal(text(page.window, '#panels'), 'Panels');
  assert.equal(lastKept(page).hidden, undefined);
  await keyed(page.window, '#panel-list [data-panel="goals"]', 'Escape');
  assert.ok(!shown(page.window, '#panel-list'));
  assert.equal(needed(page.window, '#panels').getAttribute('aria-expanded'), 'false');
  assert.equal(page.window.document.activeElement?.id, 'panels');
  await click(page.window, '#panels');
  await click(page.window, '#panels');
  assert.ok(!shown(page.window, '#panel-list'));
});

test('the menu closes on a press outside it and when focus leaves it, and Escape there leaves an open node', async () => {
  const page = await stored(null, { '/api/show': SHOW });
  await click(page.window, '#panels');
  await pointer(page.window, '#panel-list [data-panel="goals"]', 'pointerdown');
  assert.ok(shown(page.window, '#panel-list'));
  await pointer(page.window, '#map-body', 'pointerdown');
  assert.ok(!shown(page.window, '#panel-list'));
  assert.equal(needed(page.window, '#panels').getAttribute('aria-expanded'), 'false');
  await pointer(page.window, '#map-body', 'pointerdown');
  assert.ok(!shown(page.window, '#panel-list'));
  await click(page.window, '#panels');
  await left(page.window, '#panel-list [data-panel="goals"]', '#panel-list [data-panel="map"]');
  assert.ok(shown(page.window, '#panel-list'));
  await left(page.window, '#panel-list [data-panel="map"]', '#tab-map');
  assert.ok(!shown(page.window, '#panel-list'));
  await click(page.window, '#panels');
  await left(page.window, '#panels', null);
  assert.ok(!shown(page.window, '#panel-list'));
  await click(page.window, '#agents-body .claim .id');
  await click(page.window, '#panels');
  await keyed(page.window, '#panels', 'Enter');
  assert.ok(shown(page.window, '#panel-list'));
  await keyed(page.window, '#panels', 'Escape');
  assert.ok(!shown(page.window, '#panel-list'));
  assert.ok(shown(page.window, '#detail'));
  await keyed(page.window, '#panels', 'Escape');
  assert.ok(!shown(page.window, '#detail'));
});

test('a toggle of the menu keeps the focus on its item, so that Space can press it again', async () => {
  const page = await stored(null);
  await click(page.window, '#panels');
  const item = needed(page.window, '#panel-list [data-panel="roles"]');
  item.focus();
  await click(page.window, '#panel-list [data-panel="roles"]');
  assert.equal(item.getAttribute('aria-pressed'), 'false');
  assert.equal(page.window.document.activeElement, item);
  assert.ok(item.isConnected);
  await click(page.window, '#panel-list [data-panel="roles"]');
  assert.equal(item.getAttribute('aria-pressed'), 'true');
  assert.equal(page.window.document.activeElement, item);
});

test('a hidden Scheduler stays hidden in a project with no command, and Drive offers to show it', async () => {
  const bare = like({ drive: { ...sample.drive, command: '' } });
  const hiding = await opened({
    '/api/look': () => ({ body: bare }),
    '/api/arrangement': () => ({ body: { layout: hide(usual(), 'drive'), source: 'project', message: '' } }),
  });
  assert.equal(needed(hiding.window, '#drive').parentElement?.id, 'shelf');
  assert.ok(shown(hiding.window, '#setup'));
  await click(hiding.window, '#setup-show');
  assert.ok(shown(hiding.window, '#drive'));
  assert.equal(needed(hiding.window, '#drive').closest('.group')?.id, 'group-g7');
  const plain = await opened({ '/api/look': () => ({ body: bare }) });
  assert.ok(shown(plain.window, '#drive') && shown(plain.window, '#setup'));
  const driven = await stored(null);
  assert.ok(!shown(driven.window, '#setup'));
});

test('hiding the tab in front of an open node brings the Node tab forward', async () => {
  const page = await stored(null, { '/api/show': SHOW });
  await click(page.window, '#agents-body .claim .id');
  await click(page.window, '#tab-knowledge');
  assert.ok(!shown(page.window, '#detail'));
  await click(page.window, '#panel-list [data-panel="knowledge"]');
  assert.ok(shown(page.window, '#detail'));
  assert.equal(needed(page.window, '#tab-detail').getAttribute('aria-selected'), 'true');
  await click(page.window, '#panel-list [data-panel="shifts"]');
  assert.ok(shown(page.window, '#detail'));
  await click(page.window, '#panel-list [data-panel="map"]');
  assert.ok(shown(page.window, '#flow') && shown(page.window, '#detail'));
  await click(page.window, '#close');
  await click(page.window, '#tab-activity');
  await click(page.window, '#panel-list [data-panel="activity"]');
  assert.equal(needed(page.window, '#tab-roles').getAttribute('aria-selected'), 'true');
});

test('the last panel that shows cannot be hidden', async () => {
  const hidden = NAMES.filter((name) => name !== 'map');
  const page = await stored({ version: 1, root: { id: 'g1', panels: ['map'], active: 'map', folded: false }, hidden });
  assert.equal(pressed(page.window).length, NAMES.length - 1);
  assert.ok(needed(page.window, '#panel-list [data-panel="map"]').hasAttribute('disabled'));
  assert.ok(!needed(page.window, '#panel-list [data-panel="goals"]').hasAttribute('disabled'));
  assert.equal(text(page.window, '#panels'), `Panels · ${NAMES.length - 1} hidden`);
});

test('a hidden Node panel comes back when an id is clicked, and closing it leaves the panel that came back', async () => {
  const layout = structuredClone(EARLIER);
  layout.root.children[0]?.children?.[2]?.panels?.pop();
  const page = await stored({ ...layout, hidden: ['detail'] }, { '/api/show': SHOW });
  assert.equal(needed(page.window, '#detail').parentElement?.id, 'shelf');
  await click(page.window, '#agents-body .claim .id');
  assert.ok(shown(page.window, '#detail'));
  assert.equal(needed(page.window, '#tab-detail').closest('.group')?.id, 'group-g5');
  assert.equal(needed(page.window, '#tab-detail').getAttribute('aria-selected'), 'true');
  await click(page.window, '#close');
  assert.equal(needed(page.window, '#tab-knowledge').getAttribute('aria-selected'), 'true');
  assert.ok(needed(page.window, '#tab-detail').closest('.group'));
});

test('a default layout saved before the Drive panel existed shows it across the top, over the areas it had', async () => {
  const page = await stored(EARLIER);
  const root = needed(page.window, '#tiles > .split');
  assert.ok(root.classList.contains('column'));
  assert.equal(root.firstElementChild?.querySelector('[role="tab"]')?.textContent, 'Drive');
  assert.ok(shown(page.window, '#controls'));
  assert.deepEqual(all(page.window, '#group-g5 [role="tab"]'), [
    'Knowledge',
    'Runs',
    'Activity',
    'Scheduler',
    'Roles',
    'Node',
  ]);
  assert.equal(needed(page.window, '#shelf').children.length, 0);
});
