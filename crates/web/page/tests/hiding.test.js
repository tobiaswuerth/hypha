import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NAMES, PANELS } from '../tiles.js';
import { like, opened, sample } from './fake.js';
import { all, click, needed, press, shown, tap, text } from './dom.js';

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
  await press(page.window, 'Escape');
  assert.ok(!shown(page.window, '#panel-list'));
  assert.equal(needed(page.window, '#panels').getAttribute('aria-expanded'), 'false');
  await click(page.window, '#panels');
  await click(page.window, '#panels');
  assert.ok(!shown(page.window, '#panel-list'));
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
