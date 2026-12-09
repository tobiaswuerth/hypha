import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { opened } from './fake.js';
import { all, mouse, needed } from './dom.js';
import { scaleOf, wireIn } from '../sight.js';
import { sprawl } from './sprawl.js';

/** @typedef {import('happy-dom').Window} Window */

const BIG = sprawl({ goals: 30, tasks: 600, seed: 7, running: 3 });
const WIDE = 1100;
const TALL = 700;
const SVG = '#map-body svg';
const ZOOMS_TO_READ = 24;
const BOARD = readFileSync(new URL('../board.css', import.meta.url), 'utf8');
const UNDASHED = '.map.plain .wire,\n.map.plain .spot rect,\n.map.plain .spot circle {\n  stroke-dasharray: none;\n}';

/** @param {Window} window */
function counting(window) {
  const { document } = window;
  const made = { count: 0 };
  const create = document.createElementNS.bind(document);
  Object.defineProperty(document, 'createElementNS', {
    configurable: true,
    value: (/** @type {string} */ space, /** @type {string} */ tag) => {
      made.count += 1;
      return create(space, tag);
    },
  });
  return made;
}

async function large() {
  const page = await opened({ '/api/look': () => ({ body: BIG }) });
  const body = needed(page.window, '#map-body');
  Object.defineProperty(body, 'clientWidth', { value: WIDE });
  Object.defineProperty(body, 'clientHeight', { value: TALL });
  page.window.document.getElementById('tidy')?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  return { ...page, made: counting(page.window) };
}

/** @param {Window} window */
function viewBox(window) {
  return String(needed(window, SVG).getAttribute('viewBox'));
}

/** @param {Window} window */
async function readable(window) {
  for (let step = 0; step < ZOOMS_TO_READ; step += 1) {
    await mouse(window, SVG, 'wheel', { deltaY: -120 });
  }
}

test('a pan, a wheel zoom and a drag of a node on a large map build no element, and move what they move', async () => {
  const page = await large();
  const box = viewBox(page.window);
  await mouse(page.window, SVG, 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, SVG, 'mousemove', { clientX: 140, clientY: 90 });
  await mouse(page.window, SVG, 'mouseup');
  await mouse(page.window, SVG, 'wheel', { deltaY: 120 });
  await mouse(page.window, SVG, 'wheel', { deltaY: -120 });
  assert.notEqual(viewBox(page.window), box);
  const spot = `#map-body .spot[data-key="${needed(page.window, '#map-body .spot.task').getAttribute('data-key')}"]`;
  const at = needed(page.window, spot).getAttribute('transform');
  await mouse(page.window, spot, 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, SVG, 'mousemove', { clientX: 130, clientY: 120 });
  await mouse(page.window, SVG, 'mouseup');
  assert.notEqual(needed(page.window, spot).getAttribute('transform'), at);
  assert.equal(page.made.count, 0);
  await page.timers[0]?.();
  page.window.document.getElementById('map-fit')?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  assert.equal(page.made.count, 0);
});

test('a large map seen whole draws each node as its shape and its hover text alone, since no text on it could be read', async () => {
  const page = await large();
  const spots = all(page.window, '#map-body .spot').length;
  const wires = all(page.window, '#map-body .wire').length;
  const frames = all(page.window, '#map-body .frame').length;
  const drawn = all(page.window, '#map-body *').length;
  assert.ok(spots > 900);
  assert.equal(all(page.window, '#map-body .spot text').length, 0);
  assert.equal(all(page.window, '#map-body .wire.note').length, 0);
  assert.ok(drawn <= spots * 3 + wires + frames * 6 + 10, `${drawn} elements for ${spots} nodes`);
});

test('zoomed in until its text reads, the map draws only what lies about the view, and the text of each node', async () => {
  const page = await large();
  const every = all(page.window, '#map-body .spot').length;
  await readable(page.window);
  const near = all(page.window, '#map-body .spot').length;
  assert.ok(near > 0);
  assert.ok(near * 4 < every, `${near} of ${every} nodes drawn`);
  assert.ok(all(page.window, '#map-body .spot.task text.key').length > 0);
  assert.ok(all(page.window, '#map-body .wire.note').length > 0);
});

test('a pan that leaves what was drawn about the view draws the map once more, and a short one does not', async () => {
  const page = await large();
  await readable(page.window);
  page.made.count = 0;
  await mouse(page.window, SVG, 'mousedown', { clientX: 500, clientY: 300 });
  await mouse(page.window, SVG, 'mousemove', { clientX: 520, clientY: 300 });
  assert.equal(page.made.count, 0);
  await mouse(page.window, SVG, 'mousemove', { clientX: 520 + WIDE * 20, clientY: 300 });
  await mouse(page.window, SVG, 'mouseup');
  assert.equal(all(page.window, SVG).length, 1);
  assert.ok(page.made.count > 0);
});

test('a map seen whole dashes no wire and no node, since the browser paints every dash of every long wire', async () => {
  const page = await large();
  assert.equal(needed(page.window, SVG).getAttribute('class'), 'map plain');
  assert.ok(BOARD.includes(UNDASHED));
  await readable(page.window);
  assert.equal(needed(page.window, SVG).getAttribute('class'), 'map');
});

test('the scale of a view is the larger of its two, so that the whole view fits the body', () => {
  assert.equal(scaleOf({ x: 0, y: 0, width: 100, height: 100 }, { width: 10, height: 50 }), 10);
  assert.equal(scaleOf({ x: 0, y: 0, width: 100, height: 100 }, { width: 50, height: 10 }), 10);
  assert.equal(scaleOf({ x: 0, y: 0, width: 100, height: 100 }, { width: 0, height: 0 }), 100);
});

test('a wire is drawn with the view when any stretch of it passes through, whichever end lies outside', () => {
  const end = (/** @type {number} */ x) => ({ key: '', x, y: 0, tall: 0 });
  const window = { x: 500, y: -50, width: 100, height: 100 };
  assert.ok(wireIn({ from: end(0), to: end(1000), tone: '', via: [] }, window));
  assert.ok(wireIn({ from: end(1000), to: end(0), tone: '', via: [] }, window));
  assert.ok(!wireIn({ from: end(0), to: end(400), tone: '', via: [[450, 300]] }, window));
});
