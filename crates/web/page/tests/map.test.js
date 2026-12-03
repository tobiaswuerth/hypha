import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PLACES } from '../map.js';
import { all, click, mouse, needed, opened, SHOP, text } from './fake.js';

/** @typedef {import('happy-dom').Window} Window */

const KEPT = `${PLACES}${SHOP}`;
const USUAL = [-115, -43, 1100, 440];
const TASK = '#map-body .spot[data-key="t-wy7d"]';
const NEAR = 1e-9;

/** @param {Window} window */
function frame(window) {
  return String(needed(window, '#map-body svg').getAttribute('viewBox')).split(' ').map(Number);
}

/**
 * @param {Window} window
 * @param {string} key
 */
function at(window, key) {
  return needed(window, `#map-body .spot[data-key="${key}"]`).getAttribute('transform');
}

/** @param {Record<string, string>} stored */
async function mapped(stored = {}) {
  const page = await opened({ '/api/show': (body) => ({ body: { text: `${String(body['id'])} shown` } }) }, { stored });
  const box = needed(page.window, '#map-body');
  Object.defineProperty(box, 'clientWidth', { value: 1100 });
  Object.defineProperty(box, 'clientHeight', { value: 440 });
  return page;
}

test('the map draws the start, the tasks, the target and what the tasks left, each with its hint', async () => {
  const page = await mapped();
  const spots = [...page.window.document.querySelectorAll('#map-body .spot')];
  assert.deepEqual(
    spots.map((spot) => [spot.getAttribute('class'), spot.getAttribute('transform')]),
    [
      ['spot start flow', 'translate(90 150)'],
      ['spot task blocked', 'translate(550 150)'],
      ['spot task working', 'translate(320 90)'],
      ['spot task settled', 'translate(320 210)'],
      ['spot target working', 'translate(780 150)'],
      ['spot note working', 'translate(320 144)'],
      ['spot note working', 'translate(320 264)'],
    ],
  );
  assert.deepEqual(frame(page.window), USUAL);
  assert.equal(all(page.window, '#map-body path.wire').length, 7);
  assert.equal(needed(page.window, '#map-body path.wire.blocked').getAttribute('d'), 'M320 90 L435 120 L550 150');
  assert.equal(
    text(page.window, `${TASK} title`),
    't-wy7d · claimed\nProfile the importer\na, 1 h left · import\ndone when: the import benchmark passes',
  );
  assert.deepEqual(all(page.window, `${TASK} text`), ['t-wy7d', 'Profile the importer']);
  assert.equal(all(page.window, `${TASK} rect`).length, 1);
  assert.equal(needed(page.window, '#map-body .spot.target circle').getAttribute('r'), '30');
});

test('a click on a node shows it, also on the start, which is its goal', async () => {
  const page = await mapped();
  await mouse(page.window, TASK, 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.equal(text(page.window, '#detail-text'), 't-wy7d shown');
  await mouse(page.window, '#map-body .spot.start', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseleave');
  assert.equal(text(page.window, '#detail-text'), 'g-z88t shown');
  assert.equal(page.host.localStorage.getItem(KEPT), null);
});

test('a node dragged stays where it is dropped, with its wires, also after the page is opened again', async () => {
  const page = await mapped();
  await mouse(page.window, TASK, 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 130, clientY: 120 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 140, clientY: 100 });
  assert.equal(at(page.window, 't-wy7d'), 'translate(360 90)');
  assert.equal(needed(page.window, '#map-body path.wire.blocked').getAttribute('d'), 'M360 90 L455 120 L550 150');
  assert.equal(at(page.window, 'q-z88t'), 'translate(360 144)');
  assert.deepEqual(frame(page.window), USUAL);
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.equal(page.host.localStorage.getItem(KEPT), '{"t-wy7d":[360,90]}');
  assert.deepEqual(page.sent('/api/show'), []);
  const again = await mapped({ [KEPT]: '{"t-wy7d":[360,90]}' });
  assert.equal(at(again.window, 't-wy7d'), 'translate(360 90)');
});

test('the background dragged pans the map, and a pointer that only passes moves nothing', async () => {
  const page = await mapped();
  const drawn = needed(page.window, '#map-body svg');
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 500, clientY: 500 });
  assert.equal(needed(page.window, '#map-body svg'), drawn);
  await mouse(page.window, '#map-body svg', 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 130, clientY: 120 });
  assert.deepEqual(frame(page.window), [-145, -63, 1100, 440]);
  await mouse(page.window, '#map-body svg', 'mouseup');
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.deepEqual(page.sent('/api/show'), []);
  assert.equal(page.host.localStorage.getItem(KEPT), null);
  assert.equal(at(page.window, 't-wy7d'), 'translate(320 90)');
});

test('the wheel zooms about the middle of the map, out and in', async () => {
  const page = await mapped();
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: 120 });
  const [x = 0, y = 0, width = 0, height = 0] = frame(page.window);
  assert.ok(Math.abs(width - 1298) < NEAR && Math.abs(height - 519.2) < NEAR);
  assert.ok(Math.abs(x + width / 2 - 435) < NEAR && Math.abs(y + height / 2 - 177) < NEAR);
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: -120 });
  const [, , narrower = 0] = frame(page.window);
  assert.ok(Math.abs(narrower - 1298 * 0.85) < NEAR);
});

test('Tidy puts every node and the view back where the layout places them', async () => {
  const page = await mapped({ [KEPT]: '{"t-wy7d":[400,50]}' });
  assert.equal(at(page.window, 't-wy7d'), 'translate(400 50)');
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: 120 });
  await click(page.window, '#tidy');
  assert.equal(at(page.window, 't-wy7d'), 'translate(320 90)');
  assert.deepEqual(frame(page.window), USUAL);
  assert.equal(page.host.localStorage.getItem(KEPT), null);
});

test('places that were not kept by the map are ignored', async () => {
  const junk = '{"t-wy7d":"left","t-z88t":[1],"t-cvzs":[1,"a"],"q-z88t":[300,300]}';
  const mixed = await mapped({ [KEPT]: junk });
  assert.deepEqual(
    ['t-wy7d', 't-z88t', 't-cvzs', 'q-z88t'].map((key) => at(mixed.window, key)),
    ['translate(320 90)', 'translate(550 150)', 'translate(320 210)', 'translate(300 300)'],
  );
  const broken = await mapped({ [KEPT]: '{broken' });
  assert.equal(at(broken.window, 't-wy7d'), 'translate(320 90)');
  const nothing = await mapped({ [KEPT]: 'null' });
  assert.equal(at(nothing.window, 't-wy7d'), 'translate(320 90)');
});
