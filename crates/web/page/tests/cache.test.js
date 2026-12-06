import assert from 'node:assert/strict';
import { test } from 'node:test';
import { meter } from '../cells.js';
import { chart } from '../graph.js';
import { mouse, needed } from './dom.js';
import { like, opened, sample } from './fake.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */

const ACROSS = 5;

/** @param {Snapshot} snapshot */
function goalOf(snapshot) {
  return /** @type {import('../types.js').GraphNode} */ (snapshot.nodes.find((one) => one.id === 'g-z88t'));
}

/**
 * @param {() => unknown} work
 * @returns {number}
 */
function layouts(work) {
  const before = meter.layouts;
  work();
  return meter.layouts - before;
}

test('the same plan is laid out once, whatever places the nodes were dragged to and however often it is drawn', () => {
  const snapshot = like({});
  const goal = goalOf(snapshot);
  const first = layouts(() => chart(snapshot, goal, {}, ACROSS));
  assert.equal(first, 1);
  assert.equal(
    layouts(() => {
      chart(snapshot, goal, { 't-wy7d': [10, 20] }, ACROSS);
      chart(snapshot, goal, { 't-wy7d': [30, 40], 'q-z88t': [1, 2] }, ACROSS);
      chart(snapshot, goal, {}, ACROSS);
    }),
    0,
  );
});

test('a look that changed nothing the layout depends on is not laid out again, and one that did is', () => {
  const goal = goalOf(sample);
  chart(like({}), goal, {}, ACROSS);
  const renamed = like({});
  const task = renamed.nodes.find((one) => one.id === 't-wy7d');
  if (task !== undefined) {
    task.title = 'Another title';
  }
  assert.equal(
    layouts(() => chart(renamed, goal, {}, ACROSS)),
    0,
  );
  const linked = like({});
  linked.links.push({ source: 't-cvzs', relation: 'blocks', target: 't-z88t', label: '' });
  assert.equal(
    layouts(() => chart(linked, goal, {}, ACROSS)),
    1,
  );
  assert.equal(
    layouts(() => chart(linked, goal, {}, ACROSS - 2)),
    1,
  );
});

test('the layouts of many plans are kept only up to a few, the oldest first out', () => {
  const goal = goalOf(sample);
  for (let across = 2; across < 14; across += 1) {
    chart(like({}), goal, {}, across);
  }
  assert.equal(
    layouts(() => chart(like({}), goal, {}, 13)),
    0,
  );
  assert.equal(
    layouts(() => chart(like({}), goal, {}, 2)),
    1,
  );
});

test('a drag, a wheel zoom and a look that changed nothing lay the map out no more than once', async () => {
  const page = await opened();
  const base = meter.layouts;
  const graph = '#map-body .spot[data-key="t-wy7d"]';
  const before = needed(page.window, graph).getAttribute('transform');
  await mouse(page.window, graph, 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 130, clientY: 120 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 140, clientY: 100 });
  await mouse(page.window, '#map-body svg', 'mouseup');
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: 120 });
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: -120 });
  assert.equal(meter.layouts, base);
  assert.notEqual(needed(page.window, graph).getAttribute('transform'), before);
  await page.timers[0]?.();
  assert.equal(meter.layouts, base);
});
