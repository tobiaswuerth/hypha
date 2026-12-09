import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parse } from '../stored.js';
import { areas, isSplit } from '../tiles.js';
import { frame, like, opened, sample } from './fake.js';
import { click, measure, needed, pointer, press, settle } from './dom.js';

/** @typedef {import('happy-dom').Window} Window */

const DRIVEN = like({ drive: { ...sample.drive, command: 'agent {brief}' } });
const BAR = '#bar-s2-1';

async function laid() {
  const page = await opened({ '/api/look': () => ({ body: DRIVEN }) });
  measure(page.window, '#group-g4', { left: 250, top: 0, width: 500, height: 600 });
  measure(page.window, '#group-g5', { left: 756, top: 0, width: 250, height: 600 });
  measure(page.window, '#group-g1', { left: 0, top: 0, width: 250, height: 200 });
  measure(page.window, '#group-g2', { left: 0, top: 206, width: 250, height: 200 });
  return page;
}

/** @param {Window} window */
function styles(window) {
  return [...window.document.querySelectorAll('[style]')].map((one) => [one.id, one.getAttribute('style')]);
}

/** @param {{ sent: (path: string) => Record<string, unknown>[] }} page */
function sizes(page) {
  const [last] = page.sent('/api/arrangement-keep').slice(-1);
  const layout = parse(last?.['layout']);
  const split = layout === null ? undefined : areas(layout.root).find((area) => area.id === 's2');
  return split !== undefined && isSplit(split) ? split.sizes : [];
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} key
 * @param {boolean} [shift]
 */
async function keyed(window, selector, key, shift = false) {
  const event = new window.KeyboardEvent('keydown', { key, shiftKey: shift, bubbles: true, cancelable: true });
  needed(window, selector).dispatchEvent(event);
  await settle();
  return event.defaultPrevented;
}

test('a splitter has the roles of a window splitter, with the size of the area before it', async () => {
  const page = await laid();
  const bar = needed(page.window, BAR);
  assert.equal(bar.getAttribute('role'), 'separator');
  assert.equal(bar.getAttribute('aria-orientation'), 'vertical');
  assert.equal(bar.getAttribute('aria-valuenow'), '50');
  assert.equal(bar.getAttribute('aria-label'), 'Resize Map and Knowledge');
  assert.equal(bar.getAttribute('tabindex'), '0');
  assert.equal(needed(page.window, '#bar-s1-0').getAttribute('aria-orientation'), 'horizontal');
});

test('a drag of a splitter changes only the sizes of the two areas beside it, in one frame for any number of moves', async () => {
  const page = await laid();
  const before = styles(page.window);
  await pointer(page.window, BAR, 'pointerdown', { x: 753 });
  for (const x of [740, 700, 653]) {
    await pointer(page.window, BAR, 'pointermove', { x });
  }
  assert.equal(page.frames.length, 1);
  assert.deepEqual(styles(page.window), before);
  assert.ok(page.window.document.body.classList.contains('sizing-row'));
  await frame(page);
  const after = styles(page.window);
  const changed = after.filter(([, style], at) => before[at]?.[1] !== style).map(([id]) => id);
  assert.deepEqual(changed, ['group-g4', 'group-g5']);
  assert.equal(needed(page.window, '#group-g4').style.flexGrow, '400');
  assert.equal(needed(page.window, '#group-g5').style.flexGrow, '350');
  assert.deepEqual(page.sent('/api/arrangement-keep'), []);
});

test('the map is drawn once when the drag ends, and the sizes are kept for the project', async () => {
  const page = await laid();
  const map = needed(page.window, '#map-body svg');
  const box = map.getAttribute('viewBox');
  await pointer(page.window, BAR, 'pointerdown', { x: 753 });
  await pointer(page.window, BAR, 'pointermove', { x: 653 });
  await frame(page);
  assert.equal(needed(page.window, '#map-body svg').getAttribute('viewBox'), box);
  Object.defineProperty(needed(page.window, '#map-body'), 'clientWidth', { value: 1300, configurable: true });
  await pointer(page.window, BAR, 'pointerup', { x: 653 });
  assert.notEqual(needed(page.window, '#map-body svg').getAttribute('viewBox'), box);
  assert.ok(!page.window.document.body.classList.contains('sizing-row'));
  assert.deepEqual(
    sizes(page).map((size) => Math.round(size * 1000) / 1000),
    [0.25, 0.4, 0.35],
  );
  assert.equal(page.sent('/api/arrangement-keep').length, 1);
  assert.equal(needed(page.window, BAR).getAttribute('aria-valuenow'), '40');
  await pointer(page.window, BAR, 'pointermove', { x: 500 });
  assert.deepEqual(page.frames, []);
});

test('an area keeps its least size, and a drag that ends where it began keeps nothing', async () => {
  const page = await laid();
  await pointer(page.window, BAR, 'pointerdown', { x: 753 });
  await pointer(page.window, BAR, 'pointermove', { x: -5000 });
  await frame(page);
  assert.equal(needed(page.window, '#group-g4').style.flexGrow, '96');
  await pointer(page.window, BAR, 'pointermove', { x: 753 });
  await pointer(page.window, BAR, 'pointerup', { x: 753 });
  assert.equal(page.sent('/api/arrangement-keep').length, 0);
});

test('a frame that comes after the release finds nothing to do', async () => {
  const page = await laid();
  await pointer(page.window, BAR, 'pointerdown', { x: 753 });
  await pointer(page.window, BAR, 'pointermove', { x: 700 });
  await pointer(page.window, BAR, 'pointerup', { x: 700 });
  assert.equal(page.sent('/api/arrangement-keep').length, 1);
  await frame(page);
  assert.equal(page.sent('/api/arrangement-keep').length, 1);
});

test('Escape and a cancelled pointer give the areas back the sizes they had', async () => {
  const page = await laid();
  for (const end of ['escape', 'cancel']) {
    await pointer(page.window, BAR, 'pointerdown', { x: 753 });
    await pointer(page.window, BAR, 'pointermove', { x: 653 });
    await frame(page);
    assert.equal(needed(page.window, '#group-g4').style.flexGrow, '400');
    await (end === 'escape' ? press(page.window, 'Escape') : pointer(page.window, BAR, 'pointercancel'));
    assert.equal(needed(page.window, '#group-g4').style.flexGrow, '500');
    assert.equal(needed(page.window, '#group-g5').style.flexGrow, '250');
    assert.ok(!page.window.document.body.classList.contains('sizing-row'));
    await pointer(page.window, BAR, 'pointerup', { x: 653 });
  }
  assert.deepEqual(page.sent('/api/arrangement-keep'), []);
});

test('a splitter between areas that are not measured, or a press with the wrong button, grabs nothing', async () => {
  const page = await opened({ '/api/look': () => ({ body: DRIVEN }) });
  await pointer(page.window, BAR, 'pointerdown', { x: 753 });
  await pointer(page.window, BAR, 'pointermove', { x: 653 });
  assert.deepEqual(page.frames, []);
  const wrong = await laid();
  await pointer(wrong.window, BAR, 'pointerdown', { x: 753, button: 2 });
  await pointer(wrong.window, BAR, 'pointermove', { x: 653 });
  assert.deepEqual(wrong.frames, []);
});

test('a splitter of a column resizes by height', async () => {
  const page = await laid();
  measure(page.window, '#split-s2', { left: 0, top: 0, width: 1000, height: 500 });
  measure(page.window, '#group-g6', { left: 0, top: 506, width: 1000, height: 30 });
  await pointer(page.window, '#bar-s3-0', 'pointerdown', { y: 203 });
  await pointer(page.window, '#bar-s3-0', 'pointermove', { y: 253 });
  await frame(page);
  assert.ok(page.window.document.body.classList.contains('sizing-column'));
  assert.equal(needed(page.window, '#group-g1').style.flexGrow, '468.75');
  await pointer(page.window, '#bar-s3-0', 'pointerup', { y: 253 });
  assert.equal(page.sent('/api/arrangement-keep').length, 1);
});

test('the arrow keys along a splitter move it by two percent, ten with Shift, and no other key does', async () => {
  const page = await laid();
  assert.equal(await keyed(page.window, BAR, 'ArrowRight'), true);
  assert.deepEqual(
    sizes(page).map((size) => Math.round(size * 1000) / 1000),
    [0.25, 0.52, 0.23],
  );
  assert.equal(needed(page.window, BAR).getAttribute('aria-valuenow'), '52');
  await keyed(page.window, BAR, 'ArrowLeft', true);
  assert.deepEqual(
    sizes(page).map((size) => Math.round(size * 1000) / 1000),
    [0.25, 0.42, 0.33],
  );
  assert.equal(page.sent('/api/arrangement-keep').length, 2);
  assert.equal(await keyed(page.window, BAR, 'ArrowUp'), false);
  assert.equal(await keyed(page.window, BAR, 'Enter'), false);
  assert.equal(await keyed(page.window, '#goals-body', 'ArrowRight'), false);
  assert.equal(await keyed(page.window, '#bar-s3-0', 'ArrowDown'), true);
  assert.equal(await keyed(page.window, '#bar-s3-0', 'ArrowLeft'), false);
  assert.equal(page.sent('/api/arrangement-keep').length, 3);
  for (let times = 0; times < 12; times += 1) {
    await keyed(page.window, BAR, 'ArrowRight', true);
  }
  assert.deepEqual(
    sizes(page).map((size) => Math.round(size * 1000) / 1000),
    [0.25, 0.7, 0.05],
  );
});

test('a key press moves one splitter in the page and touches the styles of the two areas beside it only', async () => {
  const page = await laid();
  const before = styles(page.window);
  await keyed(page.window, BAR, 'ArrowRight');
  const changed = styles(page.window)
    .filter(([, style], at) => before[at]?.[1] !== style)
    .map(([id]) => id);
  assert.deepEqual(changed, ['group-g4', 'group-g5']);
  await click(page.window, '#tab-activity');
});
