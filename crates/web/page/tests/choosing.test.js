import assert from 'node:assert/strict';
import { test } from 'node:test';
import { groups, NAMES, usual } from '../tiles.js';
import { BARN, like, looking, opened, SHOP, sample } from './fake.js';
import { all, click, mouse, needed, press, settle, shown, text } from './dom.js';

/** @typedef {import('happy-dom').Window} Window */
/** @typedef {import('../types.js').Layout} Layout */

const TASK = '#map-body .spot[data-key="t-wy7d"]';
const OTHER = '#map-body .spot[data-key="q-z88t"]';
const DRIVEN = like({ drive: { ...sample.drive, command: 'agent {brief}' } });

/**
 * @param {Layout | null} [layout]
 * @param {import('./fake.js').Route} [show]
 */
async function chosen(layout = null, show = (body) => ({ body: { text: `${String(body['id'])} shown` } })) {
  const page = await opened({
    '/api/look': () => ({ body: DRIVEN }),
    '/api/show': show,
    '/api/arrangement': () => ({ body: { layout, source: 'project', message: '' } }),
  });
  const box = needed(page.window, '#map-body');
  Object.defineProperty(box, 'clientWidth', { value: 1100 });
  Object.defineProperty(box, 'clientHeight', { value: 440 });
  return page;
}

/** @param {Window} window */
function side(window) {
  return all(window, '#group-g5 [role="tab"]');
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {[number, number]} from
 * @param {[number, number]} to
 */
async function pressed(window, selector, from, to = from) {
  await mouse(window, selector, 'mousedown', { clientX: from[0], clientY: from[1] });
  if (to !== from) {
    await mouse(window, '#map-body svg', 'mousemove', { clientX: to[0], clientY: to[1] });
  }
  await mouse(window, '#map-body svg', 'mouseup', { clientX: to[0], clientY: to[1] });
}

test('the Node tab shows only while a node is chosen, and its group shows the tab it showed before', async () => {
  const page = await chosen();
  assert.deepEqual(side(page.window), ['Knowledge', 'Runs', 'Activity']);
  await click(page.window, '#tab-activity');
  await pressed(page.window, TASK, [100, 100]);
  assert.deepEqual(side(page.window), ['Knowledge', 'Runs', 'Activity', 'Node']);
  assert.equal(needed(page.window, '#tab-detail').getAttribute('aria-selected'), 'true');
  assert.equal(text(page.window, '#detail-text .record pre'), 't-wy7d shown');
  await click(page.window, '#close');
  assert.deepEqual(side(page.window), ['Knowledge', 'Runs', 'Activity']);
  assert.equal(needed(page.window, '#tab-activity').getAttribute('aria-selected'), 'true');
  assert.equal(shown(page.window, '#activity'), true);
  assert.ok(!all(page.window, '#panel-list button').includes('Node'));
  await pressed(page.window, TASK, [100, 100]);
  assert.ok(all(page.window, '#panel-list button').includes('Node'));
});

test('two quick clicks on a node choose it and let it go, whatever order the answers come in', async () => {
  /** @type {(() => void)[]} */
  const gates = [];
  const page = await chosen(
    null,
    (body) =>
      new Promise((resolve) => {
        gates.push(() => resolve({ body: { text: `${String(body['id'])} shown` } }));
      }),
  );
  await pressed(page.window, TASK, [100, 100]);
  await pressed(page.window, TASK, [100, 100]);
  for (const gate of gates.splice(0)) {
    gate();
  }
  await settle();
  assert.equal(shown(page.window, '#detail'), false);
  await pressed(page.window, TASK, [100, 100]);
  await pressed(page.window, OTHER, [100, 100]);
  for (const gate of gates.splice(0).reverse()) {
    gate();
  }
  await settle();
  assert.equal(text(page.window, '#detail-text .record pre'), 'q-z88t shown');
});

test('after Escape closed the settings and Escape let a node go, the next click chooses it and the one after lets it go', async () => {
  const page = await chosen();
  await click(page.window, '#settings-open');
  await press(page.window, 'Escape');
  await pressed(page.window, TASK, [100, 100]);
  await press(page.window, 'Escape');
  await pressed(page.window, TASK, [100, 100]);
  assert.equal(shown(page.window, '#detail'), true);
  await pressed(page.window, TASK, [100, 100]);
  assert.equal(shown(page.window, '#detail'), false);
});

test('a node chosen before a switch to another project and back is no longer chosen', async () => {
  const page = await opened({
    '/api/hello': () => ({ body: { folder: '/home/me', version: '0.1.0', projects: [SHOP, BARN] } }),
    '/api/look': looking({ [SHOP]: DRIVEN, [BARN]: like({ ...DRIVEN, project: BARN }) }),
    '/api/show': (body) => ({ body: { text: `${String(body['id'])} shown` } }),
  });
  await click(page.window, '#needs-body .id');
  assert.equal(shown(page.window, '#detail'), true);
  await click(page.window, '#projects .project:nth-child(2) button');
  await click(page.window, '#projects .project:first-child button');
  assert.equal(page.window.document.querySelector('#tab-detail'), null);
  assert.equal(shown(page.window, '#detail'), false);
});

test('a second click on the chosen node, a click on the background or Escape unchooses it; a pan and another node do not', async () => {
  const page = await chosen();
  await click(page.window, '#tab-activity');
  await pressed(page.window, TASK, [100, 100]);
  await pressed(page.window, TASK, [100, 100]);
  assert.equal(shown(page.window, '#detail'), false);
  await pressed(page.window, TASK, [100, 100]);
  await pressed(page.window, '#map-body svg', [300, 300], [303, 302]);
  assert.equal(shown(page.window, '#detail'), false);
  await pressed(page.window, TASK, [100, 100]);
  await pressed(page.window, '#map-body svg', [300, 300], [320, 300]);
  assert.equal(shown(page.window, '#detail'), true);
  await pressed(page.window, OTHER, [100, 100]);
  assert.equal(text(page.window, '#detail-text .record pre'), 'q-z88t shown');
  await press(page.window, 'Escape');
  assert.equal(shown(page.window, '#detail'), false);
  assert.deepEqual(side(page.window), ['Knowledge', 'Runs', 'Activity']);
  assert.equal(needed(page.window, '#tab-activity').getAttribute('aria-selected'), 'true');
  await pressed(page.window, TASK, [100, 100]);
  await click(page.window, '#tab-shifts');
  await press(page.window, 'Escape');
  assert.deepEqual(side(page.window), ['Knowledge', 'Runs', 'Activity']);
  assert.equal(shown(page.window, '#shifts'), true);
});

test('a layout kept while a node was chosen opens on the first tab of that group, since no node is chosen yet', async () => {
  const kept = structuredClone(usual());
  const area = groups(kept.root).find((one) => one.id === 'g5');
  assert.ok(area);
  area.active = 'detail';
  const page = await chosen(kept);
  assert.deepEqual(area && all(page.window, '#group-g5 [role="tab"]'), ['Knowledge', 'Runs', 'Activity']);
  assert.equal(needed(page.window, '#tab-knowledge').getAttribute('aria-selected'), 'true');
  assert.equal(shown(page.window, '#knowledge'), true);
  assert.equal(needed(page.window, '#bar-s2-1').getAttribute('aria-label'), 'Resize Map and Knowledge');
});

test('a chosen node shows its tab in the group where it last stood, and a group of the Node alone keeps it', async () => {
  /** @type {Layout} */
  const moved = {
    version: 1,
    root: {
      id: 's1',
      split: 'row',
      sizes: [0.5, 0.5],
      children: [
        { id: 'g1', panels: NAMES.filter((name) => name !== 'detail'), active: 'map', folded: false },
        { id: 'g2', panels: ['detail'], active: 'detail', folded: false },
      ],
    },
  };
  const page = await chosen(moved);
  assert.deepEqual(all(page.window, '#group-g2 [role="tab"]'), ['Node']);
  assert.equal(shown(page.window, '#detail'), true);
  await pressed(page.window, TASK, [100, 100]);
  assert.equal(text(page.window, '#detail-text .record pre'), 't-wy7d shown');
  assert.equal(needed(page.window, '#group-g1').querySelector('#tab-detail'), null);
});
