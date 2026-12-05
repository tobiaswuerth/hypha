import assert from 'node:assert/strict';
import { test } from 'node:test';
import { shrunk } from '../cells.js';
import { GAP, layout } from '../layered.js';
import { MOST_SWEEPS, SWEEP_WORK } from '../order.js';
import { PLACE_WORK, PULLS, SOLVE_WORK, SWEEPS } from '../place.js';

const TASK = { wide: 168, up: 30, down: 30 };
const NOTE = { wide: 26, up: 13, down: 13 };
const FOOT = { wide: 60, up: 30, down: 60 };
const BUDGET = 950;

/** @param {number} seed */
function dice(seed) {
  let state = seed;
  return () => {
    state = (state * 1664525 + 1013904223) % 4294967296;
    return state / 4294967296;
  };
}

/** @param {number} count */
function dense(count) {
  const next = dice(7);
  const boxes = [...Array(count).keys()].map(() => (next() < 0.7 ? TASK : NOTE));
  /** @type {{ from: number, to: number, weight: number }[]} */
  const arcs = [];
  for (let to = 1; to < count; to += 1) {
    for (let at = 0; at < Math.floor(next() * 3) + 1; at += 1) {
      const from = Math.floor(next() * to);
      if (!arcs.some((arc) => arc.from === from && arc.to === to)) {
        arcs.push({ from, to, weight: 4 });
      }
    }
  }
  return { boxes: [...boxes, FOOT], arcs, foot: count };
}

test('a bound is the most while the work fits, then shrinks with the size, and never reaches nothing', () => {
  assert.equal(shrunk(10, 100, 3000), 10);
  assert.equal(shrunk(10, 300, 3000), 10);
  assert.equal(shrunk(10, 1500, 3000), 2);
  assert.equal(shrunk(10, 1_000_000, 3000), 1);
  assert.equal(shrunk(4, 1500, 3000), 2);
});

test('the sweeps, rounds and pulls of a plan with many dummy points are fewer than those of a small one', () => {
  assert.ok(shrunk(MOST_SWEEPS, 1500, SWEEP_WORK) < shrunk(MOST_SWEEPS, 100, SWEEP_WORK));
  assert.ok(shrunk(SWEEPS, 1500, PLACE_WORK) < shrunk(SWEEPS, 100, PLACE_WORK));
  assert.ok(shrunk(PULLS.length, 1500, SOLVE_WORK) < PULLS.length);
  assert.equal(shrunk(PULLS.length, 100, SOLVE_WORK), PULLS.length);
});

test('a dense plan of 300 nodes with long arcs is laid out within the sweeps its size allows, without overlap', () => {
  const { boxes, arcs, foot } = dense(300);
  const laid = layout(boxes, arcs, BUDGET, foot);
  const nodes = laid.rows.flat().length;
  assert.ok(nodes > 800);
  assert.ok(laid.sweeps <= shrunk(MOST_SWEEPS, nodes, SWEEP_WORK));
  assert.ok(laid.sweeps < MOST_SWEEPS);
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
  assert.deepEqual(layout(boxes, arcs, BUDGET, foot), laid);
});
