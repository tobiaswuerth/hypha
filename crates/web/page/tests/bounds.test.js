import assert from 'node:assert/strict';
import { test } from 'node:test';
import { meter } from '../cells.js';
import { DUMMIES_PER_NODE, GAP, layout, MOST_FAN, ROW_GAP, SUB_GAP } from '../layered.js';
import { MOST_SWEEPS, SWEEP_WORK } from '../order.js';
import { PLACE_WORK, SOLVE_WORK } from '../place.js';

const TASK = { wide: 168, up: 30, down: 30 };
const NOTE = { wide: 26, up: 13, down: 13 };
const FOOT = { wide: 60, up: 30, down: 60 };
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
  return { boxes: [...boxes, FOOT], arcs, foot: count };
}

/** @param {{ boxes: { wide: number, up: number, down: number }[], arcs: { from: number, to: number, weight: number }[], foot: number }} made */
function measured({ boxes, arcs, foot }) {
  const before = meter.units;
  const laid = layout(boxes, arcs, BUDGET, foot);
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
  assert.deepEqual(layout(plan(500, 8).boxes, plan(500, 8).arcs, BUDGET, 500), dense.laid);
});

test('a dense plan of 300 nodes is laid out without overlap, with every arc pointing down', () => {
  const { boxes, arcs, foot } = plan(300, 4);
  const laid = layout(boxes, arcs, BUDGET, foot);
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

test('arcs get dummy points shortest first until a few for each node are spent, and the longer ones are routed straight', () => {
  const rows = 40;
  const boxes = [...Array(rows).fill(TASK), FOOT];
  const chain = [...Array(rows - 1).keys()].map((at) => ({ from: at, to: at + 1, weight: 4 }));
  const long = [...Array(rows - 3).keys()].map((at) => ({ from: 0, to: at + 3, weight: 4 }));
  const laid = layout(boxes, [...chain, ...long], BUDGET, rows);
  const points = laid.routes.map((route) => route?.length ?? 0);
  const total = points.reduce((sum, count) => sum + count, 0);
  assert.ok(total <= DUMMIES_PER_NODE * (rows + 1));
  assert.equal(laid.routes.slice(rows - 1).filter((route) => (route?.length ?? 0) > 0).length, MOST_FAN);
  assert.equal(laid.routes[rows - 1]?.length, 2);
  assert.equal(laid.routes[rows + 4]?.length, 7);
  assert.deepEqual(laid.routes.at(-1), []);
});

test('a plan of the usual shape routes every arc through one dummy point for each row it passes', () => {
  const { boxes, arcs, foot } = plan(150, 2);
  const laid = layout(boxes, arcs, BUDGET, foot);
  const rows = [...new Set(laid.y)].sort((one, other) => one - other);
  const at = (/** @type {number} */ node) => rows.indexOf(Number(laid.y[node]));
  const lacking = arcs.filter((arc, index) => laid.routes[index]?.length !== at(arc.to) - at(arc.from) - 1);
  assert.deepEqual(lacking, []);
});
test('a wide layer is wrapped into rows that leave room for the dummy points that pass through, and stays near the budget', () => {
  const boxes = [...Array(60).fill(TASK), ...Array(20).fill(TASK), FOOT];
  const above = [...Array(20).keys()].map((at) => ({ from: at, to: 20 + at, weight: 4 }));
  const across = [...Array(60).keys()].map((at) => ({ from: at % 20, to: 20 + (at % 40), weight: 1 }));
  const laid = layout(
    boxes,
    [...above, ...across].filter((arc) => arc.from !== arc.to),
    BUDGET,
    80,
  );
  assert.ok(laid.rows.length > 10);
  assert.ok(laid.width < 2.5 * BUDGET);
});

test('the rows of one wrapped layer stand closer together than the layers do', () => {
  const boxes = [...Array(11).fill(TASK), FOOT];
  const laid = layout(boxes, [{ from: 0, to: 10, weight: 4 }], 2 * 190, 11);
  const ys = [...new Set(laid.y.slice(0, 10))].sort((one, other) => one - other);
  const gaps = ys.slice(1).map((y, at) => y - Number(ys[at]));
  assert.ok(gaps.length >= 3);
  assert.ok(gaps.every((gap) => gap === TASK.up + TASK.down + SUB_GAP));
  const after = Number(laid.y[10]) - Math.max(...ys);
  assert.equal(after, TASK.up + TASK.down + ROW_GAP);
});
