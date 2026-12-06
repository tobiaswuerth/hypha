import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened } from './fake.js';
import { all, click, needed } from './dom.js';

/** @typedef {import('happy-dom').Window} Window */

const USUAL = [-125, -78, 1100, 440];
const GOAL = 'g-z88t';

/** @param {string} id */
function found(id) {
  const one = like({}).nodes.find((each) => each.id === id);
  if (one === undefined) {
    throw new Error(`no node ${id} in the sample`);
  }
  return one;
}

/** @param {Window} window */
function frame(window) {
  return String(needed(window, '#map-body svg').getAttribute('viewBox')).split(' ').map(Number);
}

/** @param {Window} window */
function heights(window) {
  const spots = [...window.document.querySelectorAll('#map-body .spot.task')];
  return new Set(spots.map((one) => one.getAttribute('transform')?.split(' ')[1]));
}

/**
 * @param {Window} window
 * @param {number} width
 * @param {number} height
 */
async function sized(window, width, height) {
  const box = needed(window, '#map-body');
  Object.defineProperty(box, 'clientWidth', { value: width, configurable: true });
  Object.defineProperty(box, 'clientHeight', { value: height, configurable: true });
  await click(window, '#tidy');
}

test('the least frame is the size of the map body, and the old size stands for a body with none', async () => {
  const page = await opened();
  assert.deepEqual(frame(page.window), USUAL);
  await sized(page.window, 600, 900);
  assert.deepEqual(frame(page.window), [-77.5, -251, 600, 900]);
  await sized(page.window, 0, 0);
  assert.deepEqual(frame(page.window), USUAL);
});

test('a step with more tasks than the width of the body holds wraps into rows', async () => {
  const goal = found(GOAL);
  const template = found('t-wy7d');
  const tasks = ['a', 'b', 'c', 'd', 'e', 'f'].map((id, at) => ({ ...template, id: `t-${id}`, createdSeq: 100 + at }));
  const links = tasks.map((one) => ({ source: one.id, relation: 'part_of', target: GOAL, label: '' }));
  const wrapped = like({ nodes: [goal, ...tasks], links, blocked: [] });
  const page = await opened({ '/api/look': () => ({ body: wrapped }) });
  assert.equal(all(page.window, '#map-body .spot.task').length, 6);
  assert.equal(heights(page.window).size, 2);
  await sized(page.window, 400, 900);
  assert.equal(heights(page.window).size, 3);
});
