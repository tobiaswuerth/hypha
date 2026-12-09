import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { PAD } from '../layered.js';
import { like, opened } from './fake.js';
import { all, click, mouse, needed, text } from './dom.js';
import { boxOf, frameOf, holds, JOB, nested, RUN, SHOW, spotOf } from './nested.js';

const TWO = /2 tasks: 1 running, 1 open/u;
const ONE = /1 task: 1 open/u;
test('a sub-goal is a frame inside the frame of its parent, around its own tasks, with a wire to the task it blocks', () => {
  const drawn = chart(nested(), {}, 5);
  const [parent, inner] = [frameOf(drawn, 'group:g-z88t'), frameOf(drawn, 'group:g-sub1')];
  assert.deepEqual([parent.depth, inner.depth], [1, 2]);
  assert.ok(holds(parent, inner));
  assert.ok(holds(inner, boxOf(spotOf(drawn, 't-s1'))));
  assert.ok(holds(inner, boxOf(spotOf(drawn, 't-s2'))));
  assert.ok(!holds(inner, boxOf(spotOf(drawn, 't-z88t'))));
  assert.ok(holds(parent, boxOf(spotOf(drawn, 't-z88t'))));
  const wire = drawn.wires.find((each) => each.from.key === 'group:g-sub1');
  const toward = Math.min(Math.max(spotOf(drawn, 't-z88t').x, inner.x + PAD), inner.x + inner.width - PAD);
  assert.deepEqual(
    [wire?.to.key, wire?.tone, wire?.via, wire?.from.x, wire?.from.y],
    ['t-z88t', 'waiting', [], toward, inner.y + inner.height],
  );
  assert.ok(spotOf(drawn, 't-z88t').y - 30 > inner.y + inner.height);
  assert.equal(inner.caption, 'g-sub1 · open');
  assert.match(inner.hint, TWO);
});

test('a sub-goal is lit while a task under it runs, and once closed it takes the colour of its end and settles its wire', () => {
  assert.equal(frameOf(chart(nested(), {}, 5), 'group:g-sub1').tone, 'working');
  const quiet = nested({ states: {} });
  assert.equal(frameOf(chart(quiet, {}, 5), 'group:g-sub1').tone, 'ready');
  const met = nested({ states: {} });
  const sub = met.nodes.find((each) => each.id === 'g-sub1');
  if (sub !== undefined) {
    sub.status = 'met';
  }
  met.links = met.links.filter((link) => link.source !== 't-s2');
  const drawn = chart(met, {}, 5);
  assert.equal(frameOf(drawn, 'group:g-sub1').tone, 'done');
  assert.match(frameOf(drawn, 'group:g-sub1').hint, ONE);
  assert.ok(drawn.wires.some((wire) => wire.from.key === 'group:g-sub1' && wire.tone === 'settled'));
});

test('a wait on a goal runs into the top of its frame, and a wait between a goal and its own task draws nothing', () => {
  const snapshot = nested();
  snapshot.links.push(
    { source: 't-tdsh', relation: 'blocks', target: 'g-wy7d', label: '' },
    { source: 'g-wy7d', relation: 'blocks', target: 'g-sub1', label: '' },
    { source: 't-s1', relation: 'blocks', target: 'g-sub1', label: '' },
    { source: 't-gone', relation: 'blocks', target: 'g-sub1', label: '' },
  );
  const drawn = chart(snapshot, {}, 5);
  const target = frameOf(drawn, 'group:g-wy7d');
  const into = drawn.wires.find((wire) => wire.to.key === 'group:g-wy7d');
  const toward = Math.min(Math.max(spotOf(drawn, 't-tdsh').x, target.x + PAD), target.x + target.width - PAD);
  assert.deepEqual([into?.from.key, into?.to.x, into?.to.y], ['t-tdsh', toward, target.y]);
  assert.ok(toward > target.x && toward < target.x + target.width);
  assert.ok(drawn.wires.some((wire) => wire.from.key === 'group:g-wy7d' && wire.to.key === 'group:g-sub1'));
  assert.ok(!drawn.wires.some((wire) => wire.from.key === 't-s1' && wire.to.key === 'group:g-sub1'));
});

test('a task that follows from a task of a goal, but is part of none, stands outside every frame with its wire', () => {
  const drawn = chart(nested(), {}, 5);
  const orphan = boxOf(spotOf(drawn, 't-orph'));
  assert.ok(drawn.groups.every((group) => !holds(group, orphan)));
  assert.ok(
    drawn.wires.some((wire) => wire.from.key === 't-wy7d' && wire.to.key === 't-orph' && wire.tone === 'derived'),
  );
});

test('the goals rail counts the running tasks of each goal, with those of its sub-goals, and has no tab for tasks of no goal', async () => {
  const page = await opened({ '/api/look': () => ({ body: nested() }), ...SHOW });
  assert.deepEqual(all(page.window, '#goals-body .tabs button'), [
    'g-z88t open · 2 running',
    'g-wy7d open',
    'g-sub1 open · 1 running',
  ]);
});

test('a click on a frame chooses its goal, marks the frame and opens the goal, and a drag on a frame pans the map', async () => {
  const page = await opened({ '/api/look': () => ({ body: nested() }), ...SHOW });
  assert.deepEqual(all(page.window, '#map-body .frame.chosen .key'), ['g-z88t · open']);
  await mouse(page.window, '#map-body .frame[data-key="group:g-sub1"]', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-sub1 open · 1 running']);
  assert.deepEqual(all(page.window, '#map-body .frame.chosen .key'), ['g-sub1 · open']);
  assert.equal(text(page.window, '#detail-text .record pre'), 'g-sub1 shown');
  const before = String(needed(page.window, '#map-body svg').getAttribute('viewBox'));
  await mouse(page.window, '#map-body .frame[data-key="group:g-wy7d"]', 'mousedown', { clientX: 10, clientY: 10 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 30, clientY: 10 });
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.notEqual(String(needed(page.window, '#map-body svg').getAttribute('viewBox')), before);
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-sub1 open · 1 running']);
  assert.deepEqual(
    page.sent('/api/show').map((body) => body['id']),
    ['g-sub1'],
  );
});

test('the link of the task a live run holds centres the map on it and opens it, and leaves the goal chosen as it was', async () => {
  const snapshot = nested({ runs: [RUN], jobs: [JOB] });
  const page = await opened({ '/api/look': () => ({ body: snapshot }), ...SHOW });
  await click(page.window, '#agents-body .card .claim button');
  assert.deepEqual(all(page.window, '#goals-body .tabs .on'), ['g-z88t open · 2 running']);
  assert.deepEqual(
    page.sent('/api/show').map((body) => body['id']),
    ['t-s1'],
  );
  const [x = 0, y = 0, width = 0, height = 0] = String(needed(page.window, '#map-body svg').getAttribute('viewBox'))
    .split(' ')
    .map(Number);
  const spot = String(needed(page.window, '#map-body .spot[data-key="t-s1"]').getAttribute('transform'));
  assert.equal(spot, `translate(${x + width / 2} ${y + height / 2})`);
});

test('the link of a task that the map does not draw opens the task and moves nothing', async () => {
  const page = await opened({
    '/api/look': () => ({ body: like({ runs: [RUN], jobs: [{ ...JOB, node: 't-none' }] }) }),
    ...SHOW,
  });
  const before = String(needed(page.window, '#map-body svg').getAttribute('viewBox'));
  await click(page.window, '#agents-body .card .claim button');
  assert.equal(String(needed(page.window, '#map-body svg').getAttribute('viewBox')), before);
  assert.deepEqual(
    page.sent('/api/show').map((body) => body['id']),
    ['t-none'],
  );
});
