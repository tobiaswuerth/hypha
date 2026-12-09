import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { focused, shownOf } from '../folds.js';
import { SHOWS } from '../map.js';
import { like, opened, SHOP, sample } from './fake.js';
import { all, click, mouse, needed } from './dom.js';
import { JOB, nested, RUN, SHOW, spotOf } from './nested.js';

/** @typedef {import('happy-dom').Window} Window */
/** @typedef {import('../types.js').Shown} Shown */

const ACROSS = 5;
const COUNTED = /^g-sub1 · open\nTitle of g-sub1\n2 tasks: 1 running, 1 ready\n/u;
const HELD = /^spot fold working held hue-\d$/u;
const KEPT = `${SHOWS}${SHOP}`;
const FOLDED = '#map-body .spot[data-key="fold:g-sub1"]';
const TOGGLE = '#map-body .frame[data-key="group:g-sub1"] .toggle';
const STATES = {
  ...sample.states,
  't-s1': { name: 'running', ids: [], by: 'a', count: 0 },
  't-s2': { name: 'ready', ids: [], by: '', count: 0 },
};

/**
 * @param {Partial<Shown>} change
 * @returns {Shown & { aspect: number }}
 */
function seen(change) {
  return { folded: [], notes: true, packed: false, aspect: 1, ...change };
}

/** @param {Record<string, string>} [stored] */
function folding(stored = {}) {
  const snapshot = nested({ runs: [RUN], jobs: [JOB], states: STATES });
  return opened({ '/api/look': () => ({ body: snapshot }), ...SHOW }, { stored });
}

/** @param {Window} window */
function keys(window) {
  return all(window, '#map-body [data-key]').length === 0
    ? []
    : [...window.document.querySelectorAll('#map-body [data-key]')].map((one) => String(one.getAttribute('data-key')));
}

/** @param {Window} window */
function viewBox(window) {
  return String(needed(window, '#map-body svg').getAttribute('viewBox')).split(' ').map(Number);
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} key
 */
async function typed(window, selector, key) {
  needed(window, selector).dispatchEvent(new window.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
  await mouse(window, '#map-body', 'mousemove');
}

test('a folded goal is one node in place of its frame, counting the states of its tasks, and the waits of its tasks end at it', () => {
  const snapshot = nested({ states: STATES });
  snapshot.links.push({ source: 't-s2', relation: 'blocks', target: 't-orph', label: '' });
  const drawn = chart(snapshot, {}, ACROSS, seen({ folded: ['g-sub1'] }));
  assert.ok(!drawn.groups.some((group) => group.id === 'g-sub1'));
  assert.ok(!drawn.spots.some((spot) => spot.id === 't-s1' || spot.id === 't-s2'));
  const fold = spotOf(drawn, 'fold:g-sub1');
  assert.deepEqual(
    [fold.shape, fold.tone, fold.members, fold.tally, fold.caption],
    [
      'fold',
      'working',
      ['t-s1', 't-s2'],
      [
        ['working', 1],
        ['ready', 1],
      ],
      '1 running · 1 ready',
    ],
  );
  assert.match(fold.hint, COUNTED);
  const ends = drawn.wires.map((wire) => `${wire.from.key} ${wire.to.key} ${wire.tone}`);
  assert.ok(ends.includes('fold:g-sub1 t-z88t waiting'));
  assert.ok(ends.includes('fold:g-sub1 t-orph waiting'));
  const parent = drawn.groups.find((group) => group.id === 'g-z88t');
  assert.ok(parent !== undefined && fold.x > parent.x && fold.x < parent.x + parent.width);
});

test('a folded goal folds the goals inside it, and its notes merge into it', () => {
  const snapshot = nested({ states: STATES });
  snapshot.links.push(
    { source: 'f-wy7d', relation: 'derived_from', target: 't-s1', label: '' },
    { source: 't-tdsh', relation: 'derived_from', target: 'f-wy7d', label: '' },
  );
  const drawn = chart(snapshot, {}, ACROSS, seen({ folded: ['g-z88t', 'g-sub1'] }));
  assert.deepEqual(
    drawn.spots.filter((spot) => spot.shape === 'fold').map((spot) => [spot.key, spot.members.length]),
    [['fold:g-z88t', 5]],
  );
  assert.ok(!drawn.spots.some((spot) => spot.id === 'f-wy7d' || spot.id === 'f-z88t'));
  assert.ok(drawn.wires.some((wire) => wire.from.key === 'fold:g-z88t' && wire.to.key === 't-tdsh'));
  assert.deepEqual(
    drawn.groups.map((group) => group.id),
    ['g-wy7d'],
  );
});

test('with the notes hidden the map draws no note, and a task that follows a finding follows the task it came from', () => {
  const snapshot = nested();
  snapshot.links.push(
    { source: 't-z88t', relation: 'derived_from', target: 'f-z88t', label: '' },
    { source: 'f-wy7d', relation: 'derived_from', target: 'g-wy7d', label: '' },
  );
  const full = chart(snapshot, {}, ACROSS, seen({}));
  assert.ok(full.spots.some((spot) => spot.shape === 'note'));
  const bare = chart(snapshot, {}, ACROSS, seen({ notes: false }));
  assert.deepEqual(
    bare.spots.filter((spot) => spot.shape === 'note'),
    [],
  );
  assert.ok(
    bare.wires.some((wire) => wire.from.key === 't-cvzs' && wire.to.key === 't-z88t' && wire.tone === 'derived'),
  );
});

test('the − of a frame folds its goal into a node that wears the ring and the sign of the run at work in it', async () => {
  const page = await folding();
  const box = viewBox(page.window);
  await mouse(page.window, TOGGLE, 'mousedown', { clientX: 5, clientY: 5 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 60, clientY: 5 });
  assert.deepEqual(viewBox(page.window), box);
  await click(page.window, TOGGLE);
  assert.ok(!keys(page.window).includes('group:g-sub1'));
  const fold = needed(page.window, FOLDED);
  assert.match(String(fold.getAttribute('class')), HELD);
  assert.equal(fold.querySelector('text.key')?.textContent, 'g-sub1 · 2 tasks');
  assert.ok(fold.querySelector('.ring') !== null && fold.querySelector('svg.icon.working') !== null);
  assert.deepEqual(
    [...fold.querySelectorAll('rect.share')].map((one) => [
      one.getAttribute('class'),
      one.getAttribute('x'),
      one.getAttribute('width'),
    ]),
    [
      ['share working', '-75', '75'],
      ['share ready', '0', '75'],
    ],
  );
  assert.equal(page.host.localStorage.getItem(KEPT), '{"folded":["g-sub1"],"notes":true,"packed":false}');
  await mouse(page.window, FOLDED, 'mousedown', { clientX: 5, clientY: 5 });
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.ok(keys(page.window).includes('group:g-sub1'));
  assert.equal(page.host.localStorage.getItem(KEPT), '{"folded":[],"notes":true,"packed":false}');
  assert.deepEqual(page.sent('/api/show'), []);
});

test('the keyboard folds a goal with Enter on its −, and unfolds it with the space bar on its node; other keys do nothing', async () => {
  const page = await folding();
  await typed(page.window, TOGGLE, 'a');
  assert.ok(keys(page.window).includes('group:g-sub1'));
  await typed(page.window, TOGGLE, 'Enter');
  assert.equal(needed(page.window, FOLDED).getAttribute('role'), 'button');
  assert.equal(needed(page.window, FOLDED).getAttribute('tabindex'), '0');
  await typed(page.window, FOLDED, 'x');
  assert.ok(keys(page.window).includes('fold:g-sub1'));
  await typed(page.window, FOLDED, ' ');
  assert.ok(keys(page.window).includes('group:g-sub1'));
});

test('the buttons of the map fold every sub-goal at once and unfold all, and a folded goal is kept for the project', async () => {
  const page = await folding();
  await click(page.window, '#fold-all');
  assert.ok(keys(page.window).includes('fold:g-sub1'));
  assert.ok(keys(page.window).includes('group:g-z88t'));
  const again = await folding({ [KEPT]: String(page.host.localStorage.getItem(KEPT)) });
  assert.ok(keys(again.window).includes('fold:g-sub1'));
  await click(again.window, '#unfold-all');
  assert.ok(keys(again.window).includes('group:g-sub1'));
  assert.ok(!keys(again.window).some((key) => key.startsWith('fold:')));
});

test('the notes toggle hides and shows the notes, says so with its pressed state, and is kept for the project', async () => {
  const page = await folding();
  assert.equal(needed(page.window, '#map-notes').getAttribute('aria-pressed'), 'true');
  assert.ok(all(page.window, '#map-body .spot.note').length > 0);
  await click(page.window, '#map-notes');
  assert.equal(needed(page.window, '#map-notes').getAttribute('aria-pressed'), 'false');
  assert.equal(all(page.window, '#map-body .spot.note').length, 0);
  assert.equal(page.host.localStorage.getItem(KEPT), '{"folded":[],"notes":false,"packed":false}');
  await click(page.window, '#map-notes');
  assert.ok(all(page.window, '#map-body .spot.note').length > 0);
});

test('what was kept of the map that is not a goal list or a switch is ignored, and a stored text that is no record too', async () => {
  const odd = await folding({ [KEPT]: '{"folded":["g-sub1",3,"g-sub1"],"notes":"no","packed":1}' });
  assert.ok(keys(odd.window).includes('fold:g-sub1'));
  assert.equal(needed(odd.window, '#map-notes').getAttribute('aria-pressed'), 'true');
  assert.equal(needed(odd.window, '#map-packed').getAttribute('aria-pressed'), 'false');
  const broken = await folding({ [KEPT]: '{folded' });
  assert.ok(keys(broken.window).includes('group:g-sub1'));
  const empty = await folding({ [KEPT]: '{"folded":"g-sub1"}' });
  assert.ok(keys(empty.window).includes('group:g-sub1'));
});

test('the link of a task in a folded goal unfolds the goals around it and centres the map on it', async () => {
  const page = await folding({ [KEPT]: '{"folded":["g-z88t"]}' });
  assert.ok(!keys(page.window).includes('t-s1'));
  await click(page.window, '#agents-body .card .claim button');
  assert.ok(keys(page.window).includes('t-s1'));
  const [x = 0, y = 0, width = 0, height = 0] = viewBox(page.window);
  const at = String(needed(page.window, '#map-body .spot[data-key="t-s1"]').getAttribute('transform'));
  assert.equal(at, `translate(${x + width / 2} ${y + height / 2})`);
  assert.equal(page.host.localStorage.getItem(KEPT), '{"folded":[],"notes":true,"packed":false}');
});

test('a goals tab of a folded goal, or of a goal inside one, centres the map on the node it is folded into', async () => {
  const page = await folding({ [KEPT]: '{"folded":["g-z88t"]}' });
  const tab = [...page.window.document.querySelectorAll('#goals-body .tabs button')].find((one) =>
    one.textContent?.startsWith('g-sub1'),
  );
  tab?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  await mouse(page.window, '#map-body', 'mousemove');
  const [x = 0, y = 0, width = 0, height = 0] = viewBox(page.window);
  const at = String(needed(page.window, '#map-body .spot[data-key="fold:g-z88t"]').getAttribute('transform'));
  assert.equal(at, `translate(${x + width / 2} ${y + height / 2})`);
});

test('Focus goal folds every goal beside the chosen one and those beside its parents, and keeps what is inside it', async () => {
  const page = await folding();
  await mouse(page.window, '#map-body .frame[data-key="group:g-sub1"]', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseup');
  await click(page.window, '#map-focus');
  assert.equal(page.host.localStorage.getItem(KEPT), '{"folded":["g-wy7d"],"notes":true,"packed":false}');
  assert.ok(keys(page.window).includes('group:g-sub1'));
  assert.ok(keys(page.window).includes('fold:g-wy7d'));
  await click(page.window, '#unfold-all');
  await mouse(page.window, '#map-body .frame[data-key="group:g-z88t"]', 'mousedown');
  await mouse(page.window, '#map-body svg', 'mouseup');
  await click(page.window, '#map-focus');
  assert.ok(keys(page.window).includes('group:g-sub1'));
});

test('Fit shows the whole map again after a zoom', async () => {
  const page = await folding();
  const whole = viewBox(page.window);
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: -120 });
  assert.notDeepEqual(viewBox(page.window), whole);
  await click(page.window, '#map-fit');
  assert.deepEqual(viewBox(page.window), whole);
});

test('Focus goal in a project without goals folds nothing and moves nothing', async () => {
  const bare = like({ nodes: sample.nodes.filter((node) => node.kind !== 'goal') });
  const page = await opened({ '/api/look': () => ({ body: bare }) });
  const box = viewBox(page.window);
  await click(page.window, '#map-focus');
  assert.deepEqual(viewBox(page.window), box);
  assert.equal(page.host.localStorage.getItem(KEPT), '{"folded":[],"notes":true,"packed":false}');
});

test('a node dragged to the side widens its frame in place, and the title of the frame shows more of itself', async () => {
  const snapshot = nested({ states: STATES });
  const goal = snapshot.nodes.find((node) => node.id === 'g-wy7d');
  if (goal !== undefined) {
    goal.title = 'Document the importer for every operator who runs it at night';
  }
  const page = await opened({ '/api/look': () => ({ body: snapshot }), ...SHOW });
  const title = () => needed(page.window, '#map-body .frame[data-key="group:g-wy7d"] text.title').textContent;
  const before = title();
  const svg = needed(page.window, '#map-body svg');
  await mouse(page.window, '#map-body .spot[data-key="empty:g-wy7d"]', 'mousedown', { clientX: 0, clientY: 0 });
  await mouse(page.window, '#map-body svg', 'mousemove', { clientX: 600, clientY: 0 });
  await mouse(page.window, '#map-body svg', 'mouseup');
  assert.equal(needed(page.window, '#map-body svg'), svg);
  assert.ok(String(title()).length > String(before).length, `${title()} after ${before}`);
});

test('a stored choice of the map is read field by field, each wrong or missing field as its default', () => {
  assert.deepEqual(shownOf('{"folded":["g-1",3,"g-1"],"notes":"no","packed":1}'), {
    folded: ['g-1'],
    notes: true,
    packed: false,
  });
  assert.deepEqual(shownOf('{"notes":false,"packed":true}'), { folded: [], notes: false, packed: true });
  assert.deepEqual(shownOf(null), { folded: [], notes: true, packed: false });
});

test('focus on a goal the map does not draw keeps what was folded', () => {
  assert.deepEqual(focused(nested(), 'g-none', ['g-wy7d', 'g-sub1']), ['g-wy7d', 'g-sub1']);
  assert.deepEqual(focused(nested(), 'g-sub1', []), ['g-wy7d']);
});

test('a goal that holds nothing but a folded sub-goal holds its node, and is not said to have no tasks', () => {
  const snapshot = nested({ states: STATES });
  const [goal] = snapshot.nodes.filter((node) => node.id === 'g-wy7d');
  if (goal !== undefined) {
    snapshot.nodes.push(
      { ...goal, id: 'g-low', title: 'Low', createdSeq: 900 },
      { ...goal, id: 't-low', kind: 'task', createdSeq: 901 },
    );
  }
  snapshot.links.push(
    { source: 'g-low', relation: 'part_of', target: 'g-wy7d', label: '' },
    { source: 't-low', relation: 'part_of', target: 'g-low', label: '' },
  );
  const drawn = chart(snapshot, {}, ACROSS, seen({ folded: ['g-low'] }));
  assert.ok(drawn.spots.some((spot) => spot.key === 'fold:g-low'));
  assert.ok(!drawn.spots.some((spot) => spot.key === 'empty:g-wy7d'));
});
