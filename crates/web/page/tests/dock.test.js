import assert from 'node:assert/strict';
import { test } from 'node:test';
import { KEPT, LEAST_HEIGHT, NUDGE } from '../dock.js';
import { all, click, like, mouse, needed, opened, press, sample, settle, shown, tap, text } from './fake.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('happy-dom').Window} Window */

const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', endedAt: 0, ending: '', result: '' };
const RUNNING = like({
  runs: [{ name: 'a', command: 'agent', startedAt: sample.now - 60, stop: false, minutes: 5 }],
  jobs: [{ ...JOB, startedAt: sample.now - 60 }],
});

/** @type {Route} */
const traced = (body) => ({
  body: { text: `line ${String(body['from'])}\n`, next: Number(body['from']) + 1, more: false },
});

/** @param {Record<string, Route>} routes */
function running(routes = {}) {
  return opened({ '/api/look': () => ({ body: RUNNING }), '/api/trace': traced, ...routes });
}

/** @param {Window} window */
async function open(window) {
  await tap(window, '#runs-body li:first-child', 'Trace');
  await tap(window, '#head-3', 'All');
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {Record<string, number>} metrics
 */
function measured(window, selector, metrics) {
  const list = needed(window, selector);
  for (const [name, value] of Object.entries(metrics)) {
    Object.defineProperty(list, name, { value, writable: true, configurable: true });
  }
  return list;
}

/** @param {Window} window */
function scrolling(window) {
  needed(window, '#events-3').dispatchEvent(new window.Event('scroll'));
  return settle();
}

test('a pane follows the end of what a run writes while the reader is at the end', async () => {
  const page = await running();
  await open(page.window);
  const list = measured(page.window, '#events-3', { scrollHeight: 1000, clientHeight: 200, scrollTop: 790 });
  await page.timers[0]?.();
  await page.frame();
  assert.equal(list.scrollTop, 1000);
  assert.ok(!shown(page.window, '#news-3'));
});

test('a pane that follows its end keeps following when its strip takes room from it', async () => {
  const page = await running();
  await open(page.window);
  measured(page.window, '#events-3', { scrollHeight: 1000, clientHeight: 200, scrollTop: 800 });
  const list = measured(page.window, '#events-3', { clientHeight: 150 });
  await page.timers[0]?.();
  await page.frame();
  assert.equal(list.scrollTop, 1000);
  assert.ok(!shown(page.window, '#news-3'));
});

test('a pane the reader scrolled up keeps its place, counts what came and jumps down on request', async () => {
  const page = await running();
  await open(page.window);
  const list = measured(page.window, '#events-3', { scrollHeight: 1000, clientHeight: 200, scrollTop: 100 });
  await scrolling(page.window);
  await page.timers[0]?.();
  assert.equal(list.scrollTop, 100);
  assert.ok(shown(page.window, '#news-3'));
  assert.equal(text(page.window, '#news-3'), '↓ 1 new');
  await page.timers[1]?.();
  assert.equal(text(page.window, '#news-3'), '↓ 2 new');
  assert.equal(list.scrollTop, 100);
  await scrolling(page.window);
  assert.equal(text(page.window, '#news-3'), '↓ 2 new');
  await click(page.window, '#news-3');
  assert.equal(list.scrollTop, 1000);
  assert.ok(!shown(page.window, '#news-3'));
});

test('a reader who scrolls back to the end follows again and loses the count', async () => {
  const page = await running();
  await open(page.window);
  const list = measured(page.window, '#events-3', { scrollHeight: 1000, clientHeight: 200, scrollTop: 100 });
  await scrolling(page.window);
  await page.timers[0]?.();
  assert.ok(shown(page.window, '#news-3'));
  list.scrollTop = 790;
  await scrolling(page.window);
  assert.ok(!shown(page.window, '#news-3'));
  await page.timers[1]?.();
  await page.frame();
  assert.equal(list.scrollTop, 1000);
});

test('redrawing the lines of a pane keeps the place of a reader who scrolled up', async () => {
  const page = await running();
  await open(page.window);
  const list = measured(page.window, '#events-3', { scrollHeight: 1000, clientHeight: 200, scrollTop: 100 });
  await scrolling(page.window);
  await tap(page.window, '#head-3', 'thinking');
  assert.equal(list.scrollTop, 100);
  list.scrollTop = 790;
  await scrolling(page.window);
  await tap(page.window, '#head-3', 'thinking');
  assert.equal(list.scrollTop, 1000);
});

test('the time of a run moves with each look: a bar, and a warning in its last fifth', async () => {
  const seen = { now: RUNNING.now };
  const page = await running({ '/api/look': () => ({ body: { ...RUNNING, now: seen.now } }) });
  await open(page.window);
  const bars = () =>
    [...page.window.document.querySelectorAll('progress')].map((bar) => [
      Number(bar.getAttribute('value')),
      Number(bar.getAttribute('max')),
      bar.className,
    ]);
  assert.deepEqual(bars(), [
    [60, 300, ''],
    [60, 300, ''],
  ]);
  assert.equal(text(page.window, '#agents-body .clock'), '1:00 of 5 min · 4 min left');
  seen.now += 30;
  await page.timers[0]?.();
  assert.equal(text(page.window, '#agents-body .clock'), '1:30 of 5 min · 4 min left');
  assert.equal(text(page.window, '#head-3 .clock'), '1:30 of 5 min · 4 min left');
  seen.now += 200;
  await page.timers[1]?.();
  assert.deepEqual(bars(), [
    [290, 300, 'late'],
    [290, 300, 'late'],
  ]);
});

test('a pane of a run that is at work shows it, and one of a run that ended says how it ended', async () => {
  const ended = { ...JOB, n: 2, name: 'b', endedAt: sample.now - 30, ending: 'b ended', result: 'concluded' };
  const seen = like({ ...RUNNING, jobs: [...RUNNING.jobs, { ...ended, startedAt: sample.now - 200 }] });
  const page = await running({ '/api/look': () => ({ body: seen }) });
  await open(page.window);
  await tap(page.window, '#runs-body li:last-child', 'Trace');
  assert.ok(needed(page.window, '#pane-3').classList.contains('live'));
  assert.ok(!needed(page.window, '#pane-2').classList.contains('live'));
  assert.equal(text(page.window, '#head-2 .clock'), 'concluded after 2 min');
});

test('the processes of a run show under its head, each indented below the one that started it', async () => {
  const tree = [
    { pid: 10, parent: 1, name: 'sh', seconds: 75 },
    { pid: 11, parent: 10, name: 'cargo', seconds: 12 },
  ];
  const reads = [{ processes: tree }, { processes: [] }, {}];
  let at = 0;
  /** @type {Route} */
  const answering = () => {
    const more = reads[at] ?? {};
    at += 1;
    return { body: { text: '', next: at, more: false, ...more } };
  };
  const page = await running({ '/api/trace': answering });
  await open(page.window);
  assert.ok(shown(page.window, '#strip-3'));
  assert.deepEqual(all(page.window, '#strip-3 .chip'), ['sh 10 · 1 min', 'cargo 11 · 12 s']);
  assert.deepEqual(
    [...page.window.document.querySelectorAll('#strip-3 .chip')].map(
      (chip) => /** @type {import('happy-dom').HTMLElement} */ (chip).style.marginLeft,
    ),
    ['0px', '12px'],
  );
  await page.timers[0]?.();
  assert.equal(text(page.window, '#strip-3'), 'no process running');
  assert.ok(shown(page.window, '#strip-3'));
  await page.timers[1]?.();
  assert.ok(!shown(page.window, '#strip-3'));
});

test('a pane shows no strip until a read tells its processes', async () => {
  const page = await running();
  await open(page.window);
  assert.ok(!shown(page.window, '#strip-3'));
});

test('the dock grows and shrinks with its handle, within the window, and keeps its height for the next visit', async () => {
  const page = await running();
  await open(page.window);
  const dock = measured(page.window, '#dock', { offsetHeight: 400 });
  await mouse(page.window, '#dock', 'mousemove', { clientY: 450 });
  assert.equal(dock.style.height, '');
  await mouse(page.window, '#dock-grip', 'mousedown', { clientY: 500 });
  await mouse(page.window, '#dock', 'mousemove', { clientY: 450 });
  assert.equal(dock.style.height, '450px');
  await mouse(page.window, '#dock', 'mousemove', { clientY: 0 });
  assert.equal(dock.style.height, '800px');
  await mouse(page.window, '#dock', 'mousemove', { clientY: 5000 });
  assert.equal(dock.style.height, `${LEAST_HEIGHT}px`);
  assert.equal(page.window.localStorage.getItem(KEPT), null);
  await mouse(page.window, '#dock', 'mouseup');
  assert.equal(page.window.localStorage.getItem(KEPT), String(LEAST_HEIGHT));
  await mouse(page.window, '#dock', 'mousemove', { clientY: 100 });
  assert.equal(dock.style.height, `${LEAST_HEIGHT}px`);
  await mouse(page.window, '#dock', 'mouseup');
});

test('the handle of the dock also moves with the arrow keys, and ignores other keys', async () => {
  const page = await running();
  await open(page.window);
  const dock = measured(page.window, '#dock', { offsetHeight: 400 });
  const grip = needed(page.window, '#dock-grip');
  /** @param {string} key */
  const keyed = async (key) => {
    grip.dispatchEvent(new page.window.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
    await settle();
  };
  await keyed('ArrowUp');
  assert.equal(dock.style.height, `${400 + NUDGE}px`);
  Object.defineProperty(dock, 'offsetHeight', { value: 400 + NUDGE, configurable: true });
  await keyed('ArrowDown');
  assert.equal(dock.style.height, '400px');
  await keyed('Enter');
  assert.equal(dock.style.height, '400px');
  assert.equal(page.window.localStorage.getItem(KEPT), '400');
});

test('the dock opens at the height it was left at, and at its usual height when that is unreadable', async () => {
  const kept = await opened({}, { stored: { [KEPT]: '420' } });
  assert.equal(needed(kept.window, '#dock').style.height, '420px');
  const loose = await opened({}, { stored: { [KEPT]: '5000' } });
  assert.equal(needed(loose.window, '#dock').style.height, '800px');
  const broken = await opened({}, { stored: { [KEPT]: 'tall' } });
  assert.equal(needed(broken.window, '#dock').style.height, '');
  const none = await opened({});
  assert.equal(needed(none.window, '#dock').style.height, '');
});

test('opening another project, or forgetting this one, closes every pane', async () => {
  const page = await running({ '/api/forget': () => ({ body: { projects: [] } }) });
  await open(page.window);
  assert.ok(shown(page.window, '#dock'));
  await click(page.window, '#projects .project button:first-child');
  assert.ok(!shown(page.window, '#dock'));
  assert.equal(all(page.window, '#panes .pane').length, 0);
  await open(page.window);
  assert.ok(shown(page.window, '#dock'));
  await click(page.window, '#projects .project button:last-child');
  assert.ok(!shown(page.window, '#dock'));
  assert.equal(all(page.window, '#panes .pane').length, 0);
});

test('Escape closes the node that is shown, and leaves the traces open', async () => {
  const page = await running({ '/api/show': () => ({ body: { text: 't-wy7d task claimed' } }) });
  await open(page.window);
  await click(page.window, '#agents-body .claim .id');
  assert.ok(shown(page.window, '#detail'));
  await press(page.window, 'Escape');
  assert.ok(!shown(page.window, '#detail'));
  assert.ok(shown(page.window, '#dock'));
});

test('Close all closes every open trace as each close control would, and hides the dock', async () => {
  const both = like({
    runs: RUNNING.runs,
    jobs: [
      { ...JOB, startedAt: sample.now - 60 },
      { ...JOB, n: 4, startedAt: sample.now - 30 },
    ],
  });
  const page = await opened({ '/api/look': () => ({ body: both }), '/api/trace': traced });
  await tap(page.window, '#runs-body li:nth-child(1)', 'Trace');
  await tap(page.window, '#runs-body li:nth-child(2)', 'Trace');
  assert.equal(all(page.window, '#panes .pane').length, 2);
  assert.equal(needed(page.window, '#dock-all').getAttribute('title'), 'Close every open trace');
  await click(page.window, '#dock-all');
  assert.equal(all(page.window, '#panes .pane').length, 0);
  assert.ok(!shown(page.window, '#dock'));
});
