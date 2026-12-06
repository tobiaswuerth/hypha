import assert from 'node:assert/strict';
import { test } from 'node:test';
import { measured, open, running } from './dockkit.js';
import { click, needed, settle, shown, tap, text } from './dom.js';
import { frame, resized } from './fake.js';

/** @typedef {import('happy-dom').Window} Window */

const BOTTOM = { scrollHeight: 1000, clientHeight: 200, scrollTop: 800 };
const UP = 100;

/**
 * @param {Window} window
 * @param {string} kind
 */
function input(window, kind) {
  needed(window, '#events-3').dispatchEvent(new window.Event(kind, { bubbles: true }));
}

/** @param {Window} window */
function scrolled(window) {
  input(window, 'scroll');
  return settle();
}

/** @param {Window} window */
async function lifted(window) {
  input(window, 'wheel');
  await scrolled(window);
}

/** @param {Window} window */
async function opened(window) {
  await open(window);
  return measured(window, '#events-3', BOTTOM);
}

/** @param {{ timers: (() => void)[], frames: (() => void)[], window: Window }} page */
async function read(page) {
  await page.timers.shift()?.();
  await frame(page);
}

test('a pane follows the end of what a run writes while the reader is at the end', async () => {
  const page = await running();
  const list = await opened(page.window);
  await read(page);
  assert.equal(list.scrollTop, 1000);
  assert.ok(!shown(page.window, '#news-3'));
});

test('a pane that follows its end keeps following when its strip takes room from it', async () => {
  const page = await running();
  await open(page.window);
  measured(page.window, '#events-3', BOTTOM);
  const list = measured(page.window, '#events-3', { clientHeight: 150 });
  await read(page);
  assert.equal(list.scrollTop, 1000);
  assert.ok(!shown(page.window, '#news-3'));
});

test('a pane keeps following when its rows grow after it pinned itself, as rows do when they come into view', async () => {
  const page = await running();
  const list = await opened(page.window);
  await read(page);
  measured(page.window, '#events-3', { scrollHeight: 1400 });
  await scrolled(page.window);
  await read(page);
  assert.equal(list.scrollTop, 1400);
  assert.ok(!shown(page.window, '#news-3'));
});

test('a pane that trims its oldest rows at the cap keeps following', async () => {
  const many = Array.from({ length: 250 }, (_, at) => `row ${at}`).join('\n');
  const page = await running({ '/api/trace': () => ({ body: { text: `${many}\n`, next: 250, more: false } }) });
  const list = await opened(page.window);
  await read(page);
  assert.equal(list.childElementCount, 200);
  measured(page.window, '#events-3', { scrollHeight: 700 });
  list.scrollTop = 450;
  await scrolled(page.window);
  await frame(page);
  assert.equal(list.scrollTop, 700);
  await read(page);
  assert.equal(list.scrollTop, 700);
  assert.ok(!shown(page.window, '#news-3'));
});

test('a pane pins itself again when a row changes size without any new line', async () => {
  const page = await running();
  const list = await opened(page.window);
  await read(page);
  measured(page.window, '#events-3', { scrollHeight: 1300 });
  await resized(page);
  await frame(page);
  assert.equal(list.scrollTop, 1300);
});

test('a pane watches its list and each of its rows for a change of size', async () => {
  const page = await running({ '/api/trace': () => ({ body: { text: 'a\nb\n', next: 2, more: false } }) });
  await open(page.window);
  const list = needed(page.window, '#events-3');
  const targets = page.watchers.flatMap((one) => [...one.targets]);
  assert.ok(targets.includes(list));
  assert.ok([...list.children].every((one) => targets.includes(one)));
  assert.equal(list.childElementCount, 2);
});

test('the scroll of the pane itself is not the reader: a scroll the reader did not make leaves the pane following', async () => {
  const page = await running();
  const list = await opened(page.window);
  list.scrollTop = UP;
  await scrolled(page.window);
  assert.ok(!shown(page.window, '#news-3'));
  await frame(page);
  assert.equal(list.scrollTop, 1000);
});

test('a reader who scrolls up, by wheel, touch or key, stops the following and keeps their place', async () => {
  for (const kind of ['wheel', 'touchmove', 'keydown']) {
    const page = await running();
    const list = await opened(page.window);
    list.scrollTop = UP;
    input(page.window, kind);
    await scrolled(page.window);
    await read(page);
    assert.equal(list.scrollTop, UP, kind);
    assert.ok(shown(page.window, '#news-3'), kind);
  }
});

test('a reader who holds the scrollbar stops the following', async () => {
  const page = await running();
  const list = await opened(page.window);
  input(page.window, 'pointerdown');
  await frame(page);
  list.scrollTop = UP;
  await scrolled(page.window);
  await read(page);
  assert.equal(list.scrollTop, UP);
  assert.ok(shown(page.window, '#news-3'));
});

test('a press that is let go outside the list is not a reader holding it', async () => {
  const page = await running();
  const list = await opened(page.window);
  input(page.window, 'pointerdown');
  page.window.document.dispatchEvent(new page.window.Event('pointercancel'));
  list.scrollTop = UP;
  await scrolled(page.window);
  await frame(page);
  assert.equal(list.scrollTop, 1000);
});

test('what a reader did a frame ago does not make a later scroll theirs', async () => {
  const page = await running();
  const list = await opened(page.window);
  input(page.window, 'wheel');
  input(page.window, 'wheel');
  await frame(page);
  list.scrollTop = UP;
  await scrolled(page.window);
  await frame(page);
  assert.equal(list.scrollTop, 1000);
});

test('a wheel turned up stops the following at once, though its scroll comes frames later as a smooth scroll does', async () => {
  const page = await running();
  const list = await opened(page.window);
  await read(page);
  needed(page.window, '#events-3').dispatchEvent(new page.window.WheelEvent('wheel', { deltaY: -UP, bubbles: true }));
  assert.ok(shown(page.window, '#news-3'));
  await resized(page);
  await frame(page);
  for (const top of [990, 900, UP]) {
    list.scrollTop = top;
    await scrolled(page.window);
    await frame(page);
  }
  await read(page);
  assert.equal(list.scrollTop, UP);
  assert.ok(shown(page.window, '#news-3'));
});

test('a wheel turned up stops the following though the browser scrolled the list before the wheel was heard', async () => {
  const page = await running();
  const list = await opened(page.window);
  await read(page);
  list.scrollTop = 0;
  needed(page.window, '#events-3').dispatchEvent(new page.window.WheelEvent('wheel', { deltaY: -UP, bubbles: true }));
  await scrolled(page.window);
  await read(page);
  assert.equal(list.scrollTop, 0);
  assert.ok(shown(page.window, '#news-3'));
});

test('a key that pages up stops the following at once, and another key waits for its scroll', async () => {
  const page = await running();
  const list = await opened(page.window);
  await read(page);
  const pressed = (/** @type {string} */ key) =>
    needed(page.window, '#events-3').dispatchEvent(new page.window.KeyboardEvent('keydown', { key, bubbles: true }));
  pressed('End');
  assert.ok(!shown(page.window, '#news-3'));
  pressed('PageUp');
  assert.ok(shown(page.window, '#news-3'));
  list.scrollTop = UP;
  await scrolled(page.window);
  await read(page);
  assert.equal(list.scrollTop, UP);
});

test('a wheel turned up over a pane already at its top leaves it following', async () => {
  const page = await running();
  const list = await opened(page.window);
  list.scrollTop = 0;
  needed(page.window, '#events-3').dispatchEvent(new page.window.WheelEvent('wheel', { deltaY: -UP, bubbles: true }));
  assert.ok(!shown(page.window, '#news-3'));
  await read(page);
  assert.equal(list.scrollTop, 1000);
});

test('a pane the reader scrolled up counts what came, offers to follow, and jumps down on request', async () => {
  const page = await running();
  const list = await opened(page.window);
  list.scrollTop = UP;
  await lifted(page.window);
  assert.equal(text(page.window, '#news-3'), '↓ follow');
  await read(page);
  assert.equal(list.scrollTop, UP);
  assert.equal(text(page.window, '#news-3'), '↓ 1 new');
  await read(page);
  measured(page.window, '#events-3', { scrollHeight: 1500 });
  await resized(page);
  await frame(page);
  assert.equal(list.scrollTop, UP);
  assert.equal(text(page.window, '#news-3'), '↓ 2 new');
  await click(page.window, '#news-3');
  assert.equal(list.scrollTop, 1500);
  assert.ok(!shown(page.window, '#news-3'));
  await read(page);
  assert.equal(list.scrollTop, 1500);
});

test('a reader who scrolls back to the end follows again and loses the count', async () => {
  const page = await running();
  const list = await opened(page.window);
  list.scrollTop = UP;
  await lifted(page.window);
  await read(page);
  assert.ok(shown(page.window, '#news-3'));
  list.scrollTop = 790;
  await lifted(page.window);
  assert.ok(!shown(page.window, '#news-3'));
  await read(page);
  assert.equal(list.scrollTop, 1000);
});

test('redrawing the lines of a pane keeps the place of a reader who scrolled up', async () => {
  const page = await running();
  const list = await opened(page.window);
  list.scrollTop = UP;
  await lifted(page.window);
  await tap(page.window, '#head-3', 'thinking');
  assert.equal(list.scrollTop, UP);
  list.scrollTop = 790;
  await lifted(page.window);
  await tap(page.window, '#head-3', 'thinking');
  assert.equal(list.scrollTop, 1000);
});
