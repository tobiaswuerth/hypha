import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PLACES } from '../map.js';
import { like, opened, SHOP, sample } from './fake.js';
import { all, click, mouse, needed, text } from './dom.js';

/** @typedef {import('happy-dom').Window} Window */

const HINTED = /^g-z88t · open\nCut the import time below 2 s\n/u;
const KEPT = `${PLACES}${SHOP}`;
const USUAL = [-125, -78, 1100, 440];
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

test('the map draws each goal as a frame around its tasks and notes, and a task of no goal beside them, each with its hint', async () => {
  const page = await mapped();
  const spots = [...page.window.document.querySelectorAll('#map-body .spot')];
  assert.deepEqual(
    spots.map((spot) => [spot.getAttribute('class'), spot.getAttribute('transform')]),
    [
      ['spot task waiting', 'translate(112 208)'],
      ['spot task working', 'translate(136 82)'],
      ['spot task review', 'translate(326 82)'],
      ['spot task ready', 'translate(538 82)'],
      ['spot note ready', 'translate(326 208)'],
      ['spot note ready', 'translate(231 208)'],
      ['spot empty later', 'translate(736 82)'],
    ],
  );
  const frames = [...page.window.document.querySelectorAll('#map-body .frame')];
  assert.deepEqual(
    frames.map((one) => [
      one.getAttribute('class'),
      one.getAttribute('data-key'),
      ...['x', 'y', 'width', 'height'].map((name) => one.querySelector('rect')?.getAttribute(name)),
    ]),
    [
      ['frame working chosen', 'group:g-z88t', '6', '12', '426', '248'],
      ['frame ready', 'group:g-wy7d', '644', '12', '200', '122'],
    ],
  );
  assert.deepEqual(all(page.window, '#map-body .frame text'), [
    'Cut the import time below 2 s',
    'g-z88t · open',
    'Document the importer',
    'g-wy7d · open',
  ]);
  assert.match(text(page.window, '#map-body .frame title'), HINTED);
  assert.equal(needed(page.window, '#map-body .frame text.title').getAttribute('x'), '18');
  assert.deepEqual(all(page.window, '#map-body .spot.empty text'), ['no tasks yet']);
  assert.deepEqual(frame(page.window), USUAL);
  assert.equal(all(page.window, '#map-body path.wire').length, 3);
  assert.equal(
    needed(page.window, '#map-body path.wire.waiting').getAttribute('d'),
    'M136 112 C136 141.5 112 141.5 112 171',
  );
  assert.equal(
    text(page.window, `${TASK} title`),
    't-wy7d · claimed\nProfile the importer\nrunning: a\na, reserved for 1 h more · import\ndone when: the import benchmark passes',
  );
  assert.deepEqual(all(page.window, '#map-body .spot.task text.state'), [
    'waits on t-wy7d',
    'running: a',
    'in review: 1 finding',
    'ready',
  ]);
});

test('the legend names each state with the colour and the sign the map gives it', async () => {
  const page = await opened();
  const keys = [...page.window.document.querySelectorAll('.legend .key')].map((one) => [
    one.textContent,
    one.getAttribute('class'),
  ]);
  assert.deepEqual(keys, [
    ['ready', 'key ready'],
    ['working', 'key working'],
    ['waiting', 'key waiting'],
    ['needs you', 'key stuck'],
    ['in review', 'key review'],
    ['done', 'key done'],
    ['later', 'key later'],
  ]);
});

test('a click on a node shows it, and one on the line of a goal without tasks shows that goal', async () => {
  const page = await mapped();
  await mouse(page.window, TASK, 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.equal(text(page.window, '#detail-head .chip'), 'running: a');
  assert.equal(text(page.window, '#detail-text .record pre'), 't-wy7d shown');
  await mouse(page.window, '#map-body .spot.empty', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseleave');
  assert.equal(text(page.window, '#detail-text .record pre'), 'g-wy7d shown');
  assert.equal(page.host.localStorage.getItem(KEPT), null);
});

test('a node dragged stays where it is dropped, with its wires, also after the page is opened again', async () => {
  const page = await mapped();
  await mouse(page.window, TASK, 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 130, clientY: 120 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 140, clientY: 100 });
  assert.equal(at(page.window, 't-wy7d'), 'translate(176 82)');
  assert.equal(
    needed(page.window, '#map-body path.wire.waiting').getAttribute('d'),
    'M176 112 C176 141.5 112 141.5 112 171',
  );
  assert.equal(at(page.window, 'q-z88t'), 'translate(231 208)');
  assert.deepEqual(frame(page.window), USUAL);
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.equal(page.host.localStorage.getItem(KEPT), '{"t-wy7d":[176,82]}');
  assert.deepEqual(page.sent('/api/show'), []);
  const again = await mapped({ [KEPT]: '{"t-wy7d":[176,82]}' });
  assert.equal(at(again.window, 't-wy7d'), 'translate(176 82)');
});

test('the background dragged pans the map, and a pointer that only passes moves nothing', async () => {
  const page = await mapped();
  const drawn = needed(page.window, '#map-body svg');
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 500, clientY: 500 });
  assert.equal(needed(page.window, '#map-body svg'), drawn);
  await mouse(page.window, '#map-body svg', 'mousedown', { clientX: 100, clientY: 100 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 130, clientY: 120 });
  assert.deepEqual(frame(page.window), [-155, -98, 1100, 440]);
  await mouse(page.window, '#map-body svg', 'mouseup');
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.deepEqual(page.sent('/api/show'), []);
  assert.equal(page.host.localStorage.getItem(KEPT), null);
  assert.equal(at(page.window, 't-wy7d'), 'translate(136 82)');
});

test('the wheel zooms about the middle of the map, out and in', async () => {
  const page = await mapped();
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: 120 });
  const [x = 0, y = 0, width = 0, height = 0] = frame(page.window);
  assert.ok(Math.abs(width - 1298) < NEAR && Math.abs(height - 519.2) < NEAR);
  assert.ok(Math.abs(x + width / 2 - 425) < NEAR && Math.abs(y + height / 2 - 142) < NEAR);
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: -120 });
  const [, , narrower = 0] = frame(page.window);
  assert.ok(Math.abs(narrower - 1298 * 0.85) < NEAR);
});

test('Tidy puts every node and the view back where the layout places them', async () => {
  const page = await mapped({ [KEPT]: '{"t-wy7d":[400,50]}' });
  assert.equal(at(page.window, 't-wy7d'), 'translate(400 50)');
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: 120 });
  await click(page.window, '#tidy');
  assert.equal(at(page.window, 't-wy7d'), 'translate(136 82)');
  assert.deepEqual(frame(page.window), USUAL);
  assert.equal(page.host.localStorage.getItem(KEPT), null);
});

test('places that were not kept by the map are ignored', async () => {
  const junk = '{"t-wy7d":"left","t-z88t":[1],"t-cvzs":[1,"a"],"q-z88t":[300,300]}';
  const mixed = await mapped({ [KEPT]: junk });
  assert.deepEqual(
    ['t-wy7d', 't-z88t', 't-cvzs', 'q-z88t'].map((key) => at(mixed.window, key)),
    ['translate(136 82)', 'translate(112 208)', 'translate(326 82)', 'translate(300 300)'],
  );
  const broken = await mapped({ [KEPT]: '{broken' });
  assert.equal(at(broken.window, 't-wy7d'), 'translate(136 82)');
  const nothing = await mapped({ [KEPT]: 'null' });
  assert.equal(at(nothing.window, 't-wy7d'), 'translate(136 82)');
});

test('a project whose goals are all closed says so on the map, and its tasks of no goal still stand there, outside any frame', async () => {
  const closed = like({});
  for (const goal of closed.nodes.filter((node) => node.kind === 'goal')) {
    goal.status = 'met';
  }
  const page = await opened({ '/api/look': () => ({ body: closed }) });
  assert.deepEqual(
    [...page.window.document.querySelectorAll('#map-body .spot')].map((spot) => spot.getAttribute('data-key')),
    ['t-tdsh'],
  );
  assert.deepEqual(all(page.window, '#map-body .frame'), []);
  const ended = like({ nodes: closed.nodes.filter((node) => node.id !== 't-tdsh') });
  const empty = await opened({ '/api/look': () => ({ body: ended }) });
  assert.equal(
    text(empty.window, '#map-body'),
    'Every goal is met or dropped: add the next one under Goals, saying what to reach, how to tell that it is reached and where the project stands.',
  );
});

test('a project without goals draws its tasks of no goal and marks no frame', async () => {
  const loose = like({ nodes: sample.nodes.filter((node) => node.kind !== 'goal'), links: [] });
  const page = await opened({ '/api/look': () => ({ body: loose }) });
  assert.equal(all(page.window, '#map-body .spot.task').length, 4);
  assert.deepEqual(all(page.window, '#map-body .frame'), []);
  assert.deepEqual(all(page.window, '#goals-body .tabs button'), []);
});
