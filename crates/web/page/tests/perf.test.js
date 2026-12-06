import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MOST_ROWS } from '../dock.js';
import { clock } from '../model.js';
import { frame, like, opened, sample } from './fake.js';
import { needed } from './dom.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('./fake.js').Route} Route */

const NOW = sample.now;
const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', startedAt: NOW - 100, endedAt: 0, ending: '', result: '' };
const RUN = { name: 'a', command: 'agent', startedAt: NOW - 100, stop: false, minutes: 5 };
const OTHER = { run: { ...RUN, name: 'b' }, job: { ...JOB, n: 4, name: 'b', node: 't-tdsh' } };
const LIVE = like({ runs: [RUN, OTHER.run], jobs: [JOB, OTHER.job] });
const BODIES = ['needs', 'goals', 'agents', 'knowledge', 'activity', 'runs', 'drive', 'roles', 'map'];
const CALL = '{"type":"tool_use","name":"shell","input":{"command":"make"}}\n';

/**
 * @param {string} text
 * @returns {Route}
 */
function later(text) {
  /** @type {Map<unknown, number>} */
  const reads = new Map();
  return (body) => {
    const n = reads.get(body['run']) ?? 0;
    reads.set(body['run'], n + 1);
    return { body: { text: n === 0 ? '' : text, next: n + 1, more: false } };
  };
}

/** @param {import('happy-dom').Window} window */
function everything(window) {
  return [...window.document.querySelectorAll('#view *, #dock *')];
}

/** @param {import('happy-dom').Window} window */
function parts(window) {
  return Object.fromEntries(
    [...BODIES.map((name) => `${name}-body`), 'panes'].map((id) => [id, [...needed(window, `#${id}`).children]]),
  );
}

/**
 * @param {Snapshot} first
 * @param {Route} [trace]
 */
async function watching(first, trace = later('')) {
  const seen = { now: first };
  const page = await opened(
    { '/api/look': () => ({ body: seen.now }), '/api/trace': trace },
    { stored: { 'hypha.follow': 'true' } },
  );
  let looks = 0;
  const look = async (/** @type {Snapshot} */ next) => {
    seen.now = next;
    await page.timers[looks]?.();
    looks += 1;
  };
  return { ...page, look };
}

/**
 * @param {Snapshot} seen
 * @param {number} by
 */
function renewed(seen, by) {
  const next = structuredClone(seen);
  next.now += by;
  next.seq += 1;
  for (const node of next.nodes) {
    if (node.claim !== null) {
      node.claim.leaseUntil += by;
    }
  }
  return next;
}

test('a look in which only the leases and the change counter moved replaces no element of any section', async () => {
  const page = await watching(LIVE);
  const before = everything(page.window);
  assert.ok(before.length > 100);
  await page.look(renewed(LIVE, 2));
  const after = everything(page.window);
  assert.equal(after.length, before.length);
  assert.ok(after.every((one, at) => one === before[at]));
});

test('a look with a new finding replaces the sections that show it, and no other', async () => {
  const page = await watching(LIVE);
  const before = parts(page.window);
  const [finding] = sample.nodes.filter((one) => one.kind === 'finding');
  assert.ok(finding);
  const node = { ...finding, id: 'f-new1', title: 'A new finding' };
  const change = { seq: 23, at: NOW, actor: 'a', entity: 'f-new1', operation: 'add', detail: '' };
  await page.look(like({ ...LIVE, seq: 23, nodes: [...LIVE.nodes, node], changes: [change, ...LIVE.changes] }));
  const after = parts(page.window);
  const replaced = Object.keys(before).filter((id) => before[id]?.some((one, at) => one !== after[id]?.[at]));
  assert.deepEqual(
    replaced.sort((one, other) => one.localeCompare(other)),
    ['activity-body', 'knowledge-body'],
  );
});

test('a pane scrolls once for all the lines of one read, in the frame that follows, and not while it fills', async () => {
  const fifty = CALL.repeat(50);
  const page = await watching(LIVE, later(fifty));
  const reads = { 3: 0, 4: 0 };
  for (const run of [3, 4]) {
    const list = needed(page.window, `#events-${run}`);
    Object.defineProperty(list, 'scrollHeight', {
      configurable: true,
      get: () => {
        reads[/** @type {3 | 4} */ (run)] += 1;
        return 1000;
      },
    });
  }
  await frame(page);
  assert.deepEqual(reads, { 3: 1, 4: 1 });
  Object.assign(reads, { 3: 0, 4: 0 });
  await page.look(LIVE);
  assert.equal(needed(page.window, '#events-3').childElementCount, 50);
  assert.deepEqual(reads, { 3: 0, 4: 0 });
  assert.equal(page.frames.length, 1);
  await frame(page);
  assert.deepEqual(reads, { 3: 1, 4: 1 });
  assert.equal(needed(page.window, '#events-3').scrollTop, 1000);
});

test('a pane closed before the frame comes is not scrolled', async () => {
  const page = await watching(LIVE, later(CALL));
  await frame(page);
  await page.look(LIVE);
  const list = needed(page.window, '#events-3');
  let reads = 0;
  Object.defineProperty(list, 'scrollHeight', {
    configurable: true,
    get: () => {
      reads += 1;
      return 1000;
    },
  });
  needed(page.window, '#head-3 .close').dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  await frame(page);
  assert.equal(reads, 0);
});

test('a pane holds at most its cap of rows however many lines come, in the summary and in every line', async () => {
  const page = await watching(LIVE, later(CALL.repeat(3000)));
  await page.look(LIVE);
  assert.equal(needed(page.window, '#events-3').childElementCount, MOST_ROWS);
  const every = await watching(LIVE, later('row\n'.repeat(3000)));
  needed(every.window, '#head-3 button:not(.id)').dispatchEvent(
    new every.window.MouseEvent('click', { bubbles: true }),
  );
  await every.look(LIVE);
  assert.equal(needed(every.window, '#events-3').childElementCount, MOST_ROWS);
  assert.ok(MOST_ROWS <= 300);
});

test('the clock of a look is told with one formatter, the same as the time of the machine reads', () => {
  for (const at of [0, 59, 3600, NOW, NOW + 86_399]) {
    assert.equal(clock(at), new Date(at * 1000).toLocaleTimeString([], { hour12: false }));
  }
});
