import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parse } from '../stored.js';
import { areas, groupOf, isSplit } from '../tiles.js';
import { frame, like, opened, sample } from './fake.js';
import { click, measure, needed, pointer, press, shown } from './dom.js';

/** @typedef {import('happy-dom').Window} Window */

const DRIVEN = like({ drive: { ...sample.drive, command: 'agent {brief}' } });
const STAGE = { left: 0, top: 0, width: 1000, height: 800 };
const MAP = { left: 300, top: 100, width: 400, height: 300 };

async function laid() {
  const page = await opened({ '/api/look': () => ({ body: DRIVEN }) });
  measure(page.window, '#tiles', STAGE);
  measure(page.window, '#view', STAGE);
  measure(page.window, '#group-g4', MAP);
  return page;
}

/** @param {{ sent: (path: string) => Record<string, unknown>[] }} page */
function lastKept(page) {
  const [last] = page.sent('/api/arrangement-keep').slice(-1);
  return /** @type {import('../types.js').Layout} */ (parse(last?.['layout']));
}

/**
 * @param {Window} window
 * @param {string} over
 * @param {number} x
 * @param {number} y
 */
async function carry(window, over, x, y) {
  await pointer(window, '#tab-goals', 'pointerdown', { x: 10, y: 10 });
  await pointer(window, over, 'pointermove', { x, y });
}

/** @param {Window} window */
function overlay(window) {
  const { style } = needed(window, '#drop');
  return [style.left, style.top, style.width, style.height, shown(window, '#drop')];
}

test('a panel dragged onto the middle of an area becomes a tab of it, and is not rebuilt on the way', async () => {
  const page = await laid();
  const goals = needed(page.window, '#goals');
  const body = needed(page.window, '#goals-body');
  await carry(page.window, '#group-g4 .group-panels', 500, 250);
  assert.ok(page.window.document.body.classList.contains('moving'));
  assert.equal(page.frames.length, 1);
  await frame(page);
  assert.deepEqual(overlay(page.window), ['300px', '100px', '400px', '300px', true]);
  await pointer(page.window, '#group-g4 .group-panels', 'pointerup', { x: 500, y: 250 });
  assert.ok(!page.window.document.body.classList.contains('moving'));
  assert.ok(!shown(page.window, '#drop'));
  assert.deepEqual(
    [...page.window.document.querySelectorAll('#group-g4 [role="tab"]')].map((tab) => tab.textContent),
    ['Map', 'Flow', 'Goals'],
  );
  assert.equal(page.window.document.getElementById('group-g2'), null);
  assert.equal(needed(page.window, '#goals'), goals);
  assert.equal(needed(page.window, '#goals-body'), body);
  assert.equal(needed(page.window, '#goals').hidden, false);
  assert.equal(needed(page.window, '#map').hidden, true);
  assert.equal(page.sent('/api/arrangement-keep').length, 1);
  assert.equal(groupOf(lastKept(page), 'goals')?.id, 'g4');
});

test('the click that ends a drag selects nothing, and the next click works again', async () => {
  const page = await laid();
  await carry(page.window, '#group-g4 .group-panels', 500, 250);
  await pointer(page.window, '#group-g4 .group-panels', 'pointerup', { x: 500, y: 250 });
  await click(page.window, '#tab-goals');
  assert.equal(page.sent('/api/arrangement-keep').length, 1);
  assert.equal(needed(page.window, '#goals').hidden, false);
  await click(page.window, '#tab-map');
  assert.equal(page.sent('/api/arrangement-keep').length, 2);
  assert.equal(needed(page.window, '#map').hidden, false);
});

test('a panel dragged to an edge of an area docks beside it, and the drop shows the half it takes', async () => {
  const page = await laid();
  await carry(page.window, '#group-g4 .group-panels', 310, 250);
  await frame(page);
  assert.deepEqual(overlay(page.window), ['300px', '100px', '200px', '300px', true]);
  await pointer(page.window, '#group-g4 .group-panels', 'pointerup', { x: 310, y: 250 });
  const layout = lastKept(page);
  const beside = areas(layout.root).find(
    (area) => isSplit(area) && area.children.some((child) => !isSplit(child) && child.panels.includes('map')),
  );
  assert.ok(beside && isSplit(beside));
  assert.deepEqual(
    beside.children.map((child) => (isSplit(child) ? '' : child.panels.join('+'))),
    ['', 'goals', 'map+flow', 'knowledge+shifts+activity+roles+detail'],
  );
});

test('a drop on the heading of an area makes a tab even near an edge, and one on the window edge docks across it', async () => {
  const page = await laid();
  await carry(page.window, '#group-g4 .group-bar', 310, 105);
  await frame(page);
  assert.deepEqual(overlay(page.window), ['300px', '100px', '400px', '300px', true]);
  await carry(page.window, '#group-g4 .group-panels', 5, 400);
  await frame(page);
  assert.deepEqual(overlay(page.window), ['0px', '0px', '250px', '800px', true]);
  await pointer(page.window, '#group-g4 .group-panels', 'pointerup', { x: 5, y: 400 });
  const layout = lastKept(page);
  assert.ok(isSplit(layout.root));
  assert.equal(layout.root.split, 'row');
  assert.deepEqual(layout.root.sizes, [0.25, 0.75]);
});

test('a drop that lands on no area, or a drag that is short, changes nothing', async () => {
  const page = await laid();
  await carry(page.window, '#tiles', 500, 400);
  await frame(page);
  assert.ok(!shown(page.window, '#drop'));
  await pointer(page.window, '#tiles', 'pointerup', { x: 500, y: 400 });
  await carry(page.window, '#tab-goals', 12, 12);
  assert.ok(!page.window.document.body.classList.contains('moving'));
  await pointer(page.window, '#tab-goals', 'pointerup', { x: 12, y: 12 });
  await pointer(page.window, '#tab-goals', 'pointerdown', { x: 12, y: 12, button: 2 });
  await pointer(page.window, '#group-g4 .group-panels', 'pointermove', { x: 500, y: 250 });
  await pointer(page.window, '#group-g4 .group-panels', 'pointerup', { x: 500, y: 250 });
  assert.equal(page.sent('/api/arrangement-keep').length, 0);
  assert.ok(page.window.document.getElementById('group-g2'));
});

test('a drop on an area the panel is alone in changes nothing', async () => {
  const page = await laid();
  measure(page.window, '#group-g2', { left: 0, top: 0, width: 300, height: 300 });
  await carry(page.window, '#group-g2 .group-panels', 150, 150);
  await pointer(page.window, '#group-g2 .group-panels', 'pointerup', { x: 150, y: 150 });
  assert.equal(page.sent('/api/arrangement-keep').length, 0);
});

test('Escape ends a drag without a drop and without closing the node that is shown', async () => {
  const page = await opened({
    '/api/look': () => ({ body: DRIVEN }),
    '/api/show': () => ({ body: { text: 't-wy7d task claimed' } }),
  });
  measure(page.window, '#tiles', STAGE);
  measure(page.window, '#view', STAGE);
  measure(page.window, '#group-g4', MAP);
  await click(page.window, '#agents-body .claim .id');
  await carry(page.window, '#group-g4 .group-panels', 500, 250);
  await frame(page);
  assert.ok(shown(page.window, '#drop'));
  await press(page.window, 'Escape');
  assert.ok(!page.window.document.body.classList.contains('moving'));
  assert.ok(!shown(page.window, '#drop'));
  assert.equal(needed(page.window, '#tab-detail').getAttribute('aria-selected'), 'true');
  await pointer(page.window, '#group-g4 .group-panels', 'pointerup', { x: 500, y: 250 });
  assert.equal(page.window.document.getElementById('group-g2')?.id, 'group-g2');
  await carry(page.window, '#group-g4 .group-panels', 500, 250);
  await pointer(page.window, '#group-g4 .group-panels', 'pointercancel');
  assert.ok(!page.window.document.body.classList.contains('moving'));
});

test('a frame that comes after the drop does nothing, and many moves wait for one frame', async () => {
  const page = await laid();
  await carry(page.window, '#group-g4 .group-panels', 500, 250);
  await pointer(page.window, '#group-g4 .group-panels', 'pointermove', { x: 520, y: 260 });
  await pointer(page.window, '#group-g4 .group-panels', 'pointermove', { x: 540, y: 270 });
  assert.equal(page.frames.length, 1);
  await pointer(page.window, '#group-g4 .group-panels', 'pointerup', { x: 540, y: 270 });
  await frame(page);
  assert.ok(!shown(page.window, '#drop'));
});

test('a window that is not measured has no edge to dock to', async () => {
  const page = await opened({ '/api/look': () => ({ body: DRIVEN }) });
  measure(page.window, '#group-g4', MAP);
  await carry(page.window, '#group-g4 .group-panels', 5, 5);
  await frame(page);
  assert.deepEqual(overlay(page.window), ['300px', '100px', '200px', '300px', true]);
});
