import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened, sample } from './fake.js';
import { needed } from './dom.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */

/** @type {import('./fake.js').Route} */
function trace(body) {
  const n = Number(body['from'] ?? 0);
  return { body: { text: '', next: n + 1, more: false } };
}

/** @param {Snapshot} first */
async function watching(first) {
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

/** @param {import('happy-dom').Window} window */
function drawn(window) {
  const svg = needed(window, '#map-body svg');
  return {
    svg,
    keys: [...svg.querySelectorAll('.spot')].map((spot) => spot.getAttribute('data-key')),
    wires: svg.querySelectorAll('path.wire').length,
    classes: [...svg.querySelectorAll('.spot')].map((spot) => spot.getAttribute('class')),
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {Partial<Snapshot>} more
 * @returns {Snapshot}
 */
function later(snapshot, more) {
  return like({ ...snapshot, seq: snapshot.seq + 1, ...more });
}

/** @param {string} id */
function found(id) {
  const one = sample.nodes.find((each) => each.id === id);
  if (one === undefined) {
    throw new Error(`no node ${id} in the sample`);
  }
  return one;
}

test('a new task of the shown goal repaints the map on the next look, with the task in it', async () => {
  const page = await watching(sample);
  const before = drawn(page.window);
  const task = { ...found('t-tdsh'), id: 't-new1', createdSeq: 900 };
  const link = { source: 't-new1', relation: 'part_of', target: 'g-z88t', label: '' };
  await page.look(later(sample, { nodes: [...sample.nodes, task], links: [...sample.links, link] }));
  const after = drawn(page.window);
  assert.ok(after.svg !== before.svg);
  assert.ok(!before.keys.includes('t-new1') && after.keys.includes('t-new1'));
});

test('a new link between tasks repaints the map on the next look, with a wire more', async () => {
  const page = await watching(sample);
  const before = drawn(page.window);
  const link = { source: 't-cvzs', relation: 'blocks', target: 't-z88t', label: '' };
  await page.look(later(sample, { links: [...sample.links, link] }));
  const after = drawn(page.window);
  assert.ok(after.svg !== before.svg);
  assert.equal(after.wires, before.wires + 1);
});

test('a change of status repaints the map on the next look, in the colour of the new state', async () => {
  const page = await watching(sample);
  const before = drawn(page.window);
  const nodes = sample.nodes.map((one) => (one.id === 't-cvzs' ? { ...one, status: 'open' } : one));
  const states = { ...sample.states, 't-cvzs': { name: 'ready', ids: [], by: '', count: 0 } };
  await page.look(later(sample, { nodes, states }));
  const after = drawn(page.window);
  assert.ok(after.svg !== before.svg);
  assert.notDeepEqual(after.classes, before.classes);
});

test('a new finding of a task of the shown goal repaints the map on the next look, as one spot more', async () => {
  const page = await watching(sample);
  const before = drawn(page.window);
  const finding = { ...found('f-z88t'), id: 'f-new1', kind: 'decision', createdSeq: 901 };
  const link = { source: 'f-new1', relation: 'derived_from', target: 't-wy7d', label: '' };
  await page.look(later(sample, { nodes: [...sample.nodes, finding], links: [...sample.links, link] }));
  const after = drawn(page.window);
  assert.ok(after.svg !== before.svg);
  assert.equal(after.keys.length, before.keys.length + 1);
});

test('a look in which nothing the map draws changed leaves the map as it was', async () => {
  const page = await watching(sample);
  const before = drawn(page.window);
  const changes = [{ seq: 99, at: sample.now, actor: 'a', entity: 't-tdsh', operation: 'update', detail: '' }];
  await page.look(later(sample, { changes: [...changes, ...sample.changes] }));
  assert.ok(drawn(page.window).svg === before.svg);
});
