import assert from 'node:assert/strict';
import { test } from 'node:test';
import { meter } from '../cells.js';
import { DUMMIES_PER_NODE, MOST_FAN } from '../dummies.js';
import { GAP, layout, ROW_GAP, SUB_GAP } from '../layered.js';
import { NO_NEST } from '../nest.js';
import { MOST_SWEEPS, SWEEP_WORK } from '../order.js';
import { PLACE_WORK, SOLVE_WORK } from '../place.js';

const TASK = { wide: 168, up: 30, down: 30 };
const NOTE = { wide: 26, up: 13, down: 13 };
const BUDGET = 950;
const WINDOW = 10;

/** @param {number} seed */
function dice(seed) {
  let state = seed;
  return () => {
    state = (state * 1664525 + 1013904223) % 4294967296;
    return state / 4294967296;
  };
}

/**
 * @param {number} count
 * @param {number} degree
 */
function plan(count, degree) {
  const next = dice(7);
  const boxes = [...Array(count).keys()].map(() => (next() < 0.7 ? TASK : NOTE));
  /** @type {{ from: number, to: number, weight: number }[]} */
  const arcs = [];
  for (let to = 1; to < count; to += 1) {
    for (let at = 0; at < degree; at += 1) {
      const from = Math.max(0, to - 1 - Math.floor(next() * WINDOW));
      if (!arcs.some((arc) => arc.from === from && arc.to === to)) {
        arcs.push({ from, to, weight: 4 });
      }
    }
  }
  return { boxes, arcs };
}

/** @param {{ boxes: { wide: number, up: number, down: number }[], arcs: { from: number, to: number, weight: number }[] }} made */
function measured({ boxes, arcs }) {
  const before = meter.units;
  const laid = layout(boxes, arcs, BUDGET, NO_NEST);
  return { laid, spent: meter.units - before };
}

test('a dense plan does fewer sweeps than a sparse one, so that the work stays bounded by its edges', () => {
  const sparse = measured(plan(300, 2));
  const dense = measured(plan(500, 8));
  assert.ok(sparse.laid.sweeps > dense.laid.sweeps);
  assert.ok(dense.laid.sweeps < MOST_SWEEPS);
  assert.ok(dense.spent < 3 * (SWEEP_WORK + SOLVE_WORK + PLACE_WORK));
});

test('the work of a layout grows far slower than the edges of a dense plan', () => {
  const small = measured(plan(200, 8));
  const large = measured(plan(800, 8));
  assert.ok(large.spent < 3 * small.spent);
  assert.ok(large.spent < 3 * (SWEEP_WORK + SOLVE_WORK + PLACE_WORK));
});

test('the sweeps of the dense plan stop once the work they may use is spent, and not before the first', () => {
  const dense = measured(plan(500, 8));
  assert.ok(dense.laid.sweeps >= 1);
  assert.ok(dense.laid.sweeps <= MOST_SWEEPS);
  assert.deepEqual(layout(plan(500, 8).boxes, plan(500, 8).arcs, BUDGET, NO_NEST), dense.laid);
});

test('a dense plan of 300 nodes is laid out without overlap, with every arc pointing down', () => {
  const { boxes, arcs } = plan(300, 4);
  const laid = layout(boxes, arcs, BUDGET, NO_NEST);
  assert.ok(laid.rows.flat().length > 400);
  assert.ok(arcs.every((arc) => Number(laid.y[arc.to]) > Number(laid.y[arc.from])));
  const touching = laid.y.flatMap((y, one) =>
    laid.y
      .map((there, other) => ({ other, there }))
      .filter(
        ({ other, there }) =>
          other > one &&
          there === y &&
          Math.abs(Number(laid.x[one]) - Number(laid.x[other])) <
            (Number(boxes[one]?.wide) + Number(boxes[other]?.wide)) / 2 + GAP,
      ),
  );
  assert.deepEqual(touching, []);
});

test('arcs get dummy points shortest first until a few for each node are spent, and the longer ones get none', () => {
  const rows = 40;
  const boxes = Array(rows).fill(TASK);
  const chain = [...Array(rows - 1).keys()].map((at) => ({ from: at, to: at + 1, weight: 4 }));
  const long = [...Array(rows - 3).keys()].map((at) => ({ from: 0, to: at + 3, weight: 4 }));
  const laid = layout(boxes, [...chain, ...long], BUDGET, NO_NEST);
  const points = laid.routes.map((route) => route?.length ?? 0);
  const total = points.reduce((sum, count) => sum + count, 0);
  assert.ok(total <= DUMMIES_PER_NODE * rows);
  assert.equal(laid.routes.slice(rows - 1).filter((route) => (route?.length ?? 0) > 0).length, MOST_FAN);
  assert.equal(laid.routes[rows - 1]?.length, 2);
  assert.equal(laid.routes[rows + 4]?.length, 7);
  assert.deepEqual(laid.routes.at(-1), []);
});

test('an arc beyond the budget of dummy points passes each row between its ends in a gap clear of what stands there', () => {
  const rows = 40;
  const boxes = Array(rows).fill(TASK);
  const chain = [...Array(rows - 1).keys()].map((at) => ({ from: at, to: at + 1, weight: 4 }));
  const long = [...Array(rows - 3).keys()].map((at) => ({ from: 0, to: at + 3, weight: 4 }));
  const arcs = [...chain, ...long];
  const laid = layout(boxes, arcs, BUDGET, NO_NEST);
  const beyond = arcs.map((_, at) => at).filter((at) => laid.routes[at]?.length === 0 && at >= rows - 1);
  assert.ok(beyond.length > 20);
  for (const at of beyond) {
    const { from, to } = /** @type {{ from: number, to: number }} */ (arcs[at]);
    const passes = laid.passes[at] ?? [];
    assert.deepEqual(
      passes.map(([, y]) => y),
      laid.y.slice(from + 1, to),
      `arc ${from}->${to}`,
    );
    for (const [x, y] of passes) {
      const near = laid.y.flatMap((there, node) =>
        there === y && Math.abs(Number(laid.x[node]) - x) < (TASK.wide + GAP) / 2 ? [node] : [],
      );
      assert.deepEqual(near, [], `arc ${from}->${to} at ${x},${y}`);
    }
  }
  assert.deepEqual(laid.passes[0], []);
  assert.deepEqual(laid.passes[rows - 1], []);
});

test('a plan of the usual shape routes every arc through one dummy point for each row it passes', () => {
  const { boxes, arcs } = plan(150, 2);
  const laid = layout(boxes, arcs, BUDGET, NO_NEST);
  const rows = [...new Set(laid.y)].sort((one, other) => one - other);
  const at = (/** @type {number} */ node) => rows.indexOf(Number(laid.y[node]));
  const lacking = arcs.filter((arc, index) => laid.routes[index]?.length !== at(arc.to) - at(arc.from) - 1);
  assert.deepEqual(lacking, []);
});
test('a wide layer is wrapped into rows that leave room for the dummy points that pass through, and stays near the budget', () => {
  const boxes = Array(80).fill(TASK);
  const above = [...Array(20).keys()].map((at) => ({ from: at, to: 20 + at, weight: 4 }));
  const across = [...Array(60).keys()].map((at) => ({ from: at % 20, to: 20 + (at % 40), weight: 1 }));
  const laid = layout(
    boxes,
    [...above, ...across].filter((arc) => arc.from !== arc.to),
    BUDGET,
    NO_NEST,
  );
  assert.ok(laid.rows.length > 10);
  assert.ok(laid.width < 2.5 * BUDGET);
});

test('the rows of one wrapped layer stand closer together than the layers do', () => {
  const boxes = Array(11).fill(TASK);
  const laid = layout(boxes, [{ from: 0, to: 10, weight: 4 }], 2 * 190, NO_NEST);
  const ys = [...new Set(laid.y.slice(0, 10))].sort((one, other) => one - other);
  const gaps = ys.slice(1).map((y, at) => y - Number(ys[at]));
  assert.ok(gaps.length >= 3);
  assert.ok(gaps.every((gap) => gap === TASK.up + TASK.down + SUB_GAP));
  const after = Number(laid.y[10]) - Math.max(...ys);
  assert.equal(after, TASK.up + TASK.down + ROW_GAP);
});
