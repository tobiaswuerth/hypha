import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { layout } from '../layered.js';
import { NO_NEST } from '../nest.js';
import { blocks, packed, SPACE, shelves } from '../pack.js';
import { opened } from './fake.js';
import { click, mouse, needed } from './dom.js';
import { sprawl } from './sprawl.js';

/** @typedef {import('../graph.js').Group} Group */
/** @typedef {import('../layered.js').Box} Box */

const ACROSS = 5;
const WIDE = 1100;
const TALL = 700;
const PLAN = sprawl({ goals: 30, tasks: 600, seed: 7, running: 3 });
const BOX = { wide: 168, up: 30, down: 30 };
const HALF = 2;

/**
 * @param {Group} one
 * @param {Group} other
 */
function apart(one, other) {
  return (
    one.x + one.width <= other.x ||
    other.x + other.width <= one.x ||
    one.y + one.height <= other.y ||
    other.y + other.height <= one.y
  );
}

/** @param {{ width: number, height: number }} made */
function fitted(made) {
  return Math.max(made.width / WIDE, made.height / TALL);
}

test('packed, each top goal is laid out on its own and the goals stand in rows, apart, so that the whole map shows at twice the size or more', () => {
  const aspect = TALL / WIDE;
  const whole = chart(PLAN, {}, ACROSS, { folded: [], notes: true, packed: false, aspect });
  const tight = chart(PLAN, {}, ACROSS, { folded: [], notes: true, packed: true, aspect });
  assert.equal(tight.spots.length, whole.spots.length);
  const tops = tight.groups.filter((group) => group.depth === 1);
  assert.ok(tops.length > 3);
  for (const [at, one] of tops.entries()) {
    for (const other of tops.slice(at + 1)) {
      assert.ok(apart(one, other), `${one.id} and ${other.id} overlap`);
    }
  }
  assert.ok(fitted(tight) < fitted(whole) / HALF, `${fitted(tight)} against ${fitted(whole)}`);
  assert.ok(tight.width * tight.height < whole.width * whole.height);
  const taller = chart(PLAN, {}, ACROSS, { folded: [], notes: true, packed: true, aspect: aspect * 4 });
  assert.ok(taller.height / taller.width > tight.height / tight.width);
});

test('shelves put blocks in rows at the width that lets the whole fit the shape of the map body at the largest size', () => {
  const sizes = [
    { width: 100, height: 50 },
    { width: 100, height: 80 },
    { width: 100, height: 20 },
    { width: 100, height: 20 },
  ];
  assert.deepEqual(shelves(sizes, 1), [
    { x: 0, y: 0 },
    { x: 100 + SPACE, y: 0 },
    { x: 0, y: 80 + SPACE },
    { x: 100 + SPACE, y: 80 + SPACE },
  ]);
  assert.deepEqual(shelves([{ width: 500, height: 10 }], 1), [{ x: 0, y: 0 }]);
});

test('the blocks are the top goals in their order and then the nodes of no goal, each with the arcs inside it', () => {
  const nest = { parent: [-1, 0, -1], of: [1, -1, 2, 0] };
  const arcs = [
    { from: 0, to: 3, weight: 1 },
    { from: 1, to: 2, weight: 1 },
  ];
  assert.deepEqual(blocks(nest, 4, arcs), [
    { nodes: [0, 3], groups: [0, 1], arcs: [0] },
    { nodes: [2], groups: [2], arcs: [] },
    { nodes: [1], groups: [], arcs: [] },
  ]);
  assert.deepEqual(blocks(NO_NEST, 2, arcs), [{ nodes: [0, 1], groups: [], arcs: [] }]);
});

test('a packed plan keeps the routes inside a block, leaves an arc between blocks straight and a short one without a route', () => {
  const nest = { parent: [-1, -1, -1, 0], of: [0, 0, 0, 1] };
  const arcs = [
    { from: 0, to: 1, weight: 1 },
    { from: 1, to: 2, weight: 1 },
    { from: 0, to: 2, weight: 1, short: true },
    { from: 0, to: 3, weight: 1 },
    { from: 2, to: 3, weight: 1, short: true },
  ];
  const laid = packed([BOX, BOX, BOX, BOX], arcs, { budget: 950, nest, aspect: 1, lay: layout });
  assert.deepEqual(laid.routes[0], []);
  assert.equal(laid.routes[2], null);
  assert.deepEqual(laid.routes[3], []);
  assert.equal(laid.routes[4], null);
  assert.equal(laid.frames[2], null);
  assert.equal(laid.frames[3], null);
  assert.ok(laid.frames[0] !== null && laid.frames[1] !== null);
  assert.deepEqual(
    laid.rows.flat().sort((one, other) => one - other),
    [0, 1, 2, 3],
  );
  assert.ok(laid.width > Math.max(...laid.x));
  const pair = { parent: [-1, -1], of: [0, 1, 1, 1] };
  const chain = [
    { from: 1, to: 2, weight: 1 },
    { from: 2, to: 3, weight: 1 },
    { from: 1, to: 3, weight: 1 },
  ];
  const apartLaid = packed([BOX, BOX, BOX, BOX], chain, { budget: 950, nest: pair, aspect: 1, lay: layout });
  const alone = layout(
    [BOX, BOX, BOX],
    [
      { from: 0, to: 1, weight: 1 },
      { from: 1, to: 2, weight: 1 },
      { from: 0, to: 2, weight: 1 },
    ],
    950,
    { parent: [-1], of: [0, 0, 0] },
  );
  const by = [Number(apartLaid.x[1]) - Number(alone.x[0]), Number(apartLaid.y[1]) - Number(alone.y[0])];
  assert.ok(by.some((each) => each > 0));
  const [ax = 0, ay = 0] = alone.routes[2]?.[0] ?? [];
  assert.deepEqual(apartLaid.routes[2]?.[0], [ax + Number(by[0]), ay + Number(by[1])]);
  /** @type {typeof layout} */
  const passing = (boxes, wired, budget, inner) => ({
    ...layout(boxes, wired, budget, inner),
    passes: wired.map(() => [[ax, ay]]),
  });
  const passed = packed([BOX, BOX, BOX, BOX], chain, { budget: 950, nest: pair, aspect: 1, lay: passing });
  assert.deepEqual(passed.passes[2], [[ax + Number(by[0]), ay + Number(by[1])]]);
  const long = packed(
    [BOX, BOX, BOX],
    [
      { from: 0, to: 1, weight: 1 },
      { from: 1, to: 2, weight: 1 },
      { from: 0, to: 2, weight: 1 },
    ],
    { budget: 950, nest: NO_NEST, aspect: 1, lay: layout },
  );
  assert.equal(long.routes[2]?.length, 1);
});

test('Pack goals switches the arrangement, shows the whole map and is kept for the project', async () => {
  const page = await opened({ '/api/look': () => ({ body: PLAN }) });
  const before = needed(page.window, '#map-body svg').getAttribute('viewBox');
  await mouse(page.window, '#map-body svg', 'wheel', { deltaY: -120 });
  await click(page.window, '#map-packed');
  const packedView = needed(page.window, '#map-body svg').getAttribute('viewBox');
  await click(page.window, '#map-fit');
  assert.equal(needed(page.window, '#map-body svg').getAttribute('viewBox'), packedView);
  assert.equal(needed(page.window, '#map-packed').getAttribute('aria-pressed'), 'true');
  assert.notEqual(needed(page.window, '#map-body svg').getAttribute('viewBox'), before);
  assert.equal(page.host.localStorage.getItem('hypha.map:/home/me/shop'), '{"folded":[],"notes":true,"packed":true}');
});
