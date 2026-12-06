import assert from 'node:assert/strict';
import { test } from 'node:test';
import { GAP, layout, MARGIN } from '../layered.js';
import { MOST_SWEEPS } from '../order.js';

const TASK = { wide: 168, up: 30, down: 30 };
const NOTE = { wide: 26, up: 13, down: 13 };
const FOOT = { wide: 60, up: 30, down: 60 };
const COLUMN = 190;
const BUDGET = 5 * COLUMN;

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
 * @param {number} seed
 * @param {number} reach
 */
function random(count, seed, reach) {
  const next = dice(seed);
  const boxes = [...Array(count).keys()].map(() => (next() < 0.7 ? TASK : NOTE));
  /** @type {{ from: number, to: number, weight: number, short?: boolean }[]} */
  const arcs = [];
  for (let to = 1; to < count; to += 1) {
    const parents = Math.floor(next() * 3);
    for (let at = 0; at < parents; at += 1) {
      const from = Math.max(0, to - 1 - Math.floor(next() * reach));
      if (!arcs.some((arc) => arc.from === from && arc.to === to)) {
        arcs.push({ from, to, weight: 4 });
      }
    }
  }
  return { boxes: [...boxes, FOOT], arcs, foot: count };
}

/**
 * @param {{ x: number[], y: number[] }} laid
 * @param {{ wide: number }[]} boxes
 */
function overlaps(laid, boxes) {
  const found = [];
  for (const [one, y] of laid.y.entries()) {
    for (const [other, there] of laid.y.entries()) {
      const near = Math.abs(Number(laid.x[one]) - Number(laid.x[other]));
      const apart = (Number(boxes[one]?.wide) + Number(boxes[other]?.wide)) / 2 + GAP;
      if (one < other && y === there && near < apart) {
        found.push([one, other]);
      }
    }
  }
  return found;
}

test('a task, the finding it left and the task that follows the finding stand in three layers, top down', () => {
  const laid = layout(
    [TASK, NOTE, TASK, FOOT],
    [
      { from: 0, to: 1, weight: 4 },
      { from: 1, to: 2, weight: 4 },
    ],
    BUDGET,
    3,
  );
  const [first = 0, second = 0, third = 0, foot = 0] = laid.y;
  assert.ok(first < second && second < third && third < foot);
});

test('a blocker stands above what waits on it, however the arcs are listed', () => {
  const arcs = [
    { from: 2, to: 1, weight: 4 },
    { from: 1, to: 0, weight: 4 },
  ];
  const laid = layout([TASK, TASK, TASK, FOOT], arcs, BUDGET, 3);
  assert.ok(Number(laid.y[2]) < Number(laid.y[1]) && Number(laid.y[1]) < Number(laid.y[0]));
});

test('in many random plans no two boxes overlap, every arc points down and the same plan is drawn the same', () => {
  for (let seed = 1; seed <= 24; seed += 1) {
    const { boxes, arcs, foot } = random(6 + seed, seed, 1 + (seed % 5));
    const laid = layout(boxes, arcs, BUDGET, foot);
    assert.deepEqual(overlaps(laid, boxes), [], `seed ${seed}`);
    assert.ok(
      arcs.every((arc) => Number(laid.y[arc.to]) > Number(laid.y[arc.from])),
      `seed ${seed}`,
    );
    assert.ok(
      laid.x.every((x, at) => x - Number(boxes[at]?.wide) / 2 >= MARGIN),
      `seed ${seed}`,
    );
    assert.ok(
      laid.x.every((x, at) => x + Number(boxes[at]?.wide) / 2 + MARGIN <= laid.width),
      `seed ${seed}`,
    );
    assert.deepEqual(layout(boxes, arcs, BUDGET, foot), laid);
  }
});

test('a plan wider than the budget is drawn narrower by pulling its nodes to the middle, still without overlap', () => {
  const { boxes, arcs, foot } = random(40, 11, 4);
  const roomy = layout(boxes, arcs, 100 * COLUMN, foot);
  const tight = layout(boxes, arcs, 2 * COLUMN, foot);
  assert.ok(tight.width <= roomy.width);
  assert.deepEqual(overlaps(tight, boxes), []);
});

test('the target stands alone in the last row, centred when nothing runs into it', () => {
  const { boxes, arcs, foot } = random(12, 3, 3);
  const laid = layout(boxes, arcs, BUDGET, foot);
  const others = laid.y.filter((_, at) => at !== foot);
  assert.ok(Number(laid.y[foot]) > Math.max(...others));
  const left = Math.min(...laid.x.filter((_, at) => at !== foot).map((x, at) => x - Number(boxes[at]?.wide) / 2));
  const right = Math.max(...laid.x.filter((_, at) => at !== foot).map((x, at) => x + Number(boxes[at]?.wide) / 2));
  assert.ok(Math.abs(Number(laid.x[foot]) - (left + right) / 2) <= 1);
});

test('an arc into the target is routed past the rows between, and its points stand on one line', () => {
  const arcs = [
    { from: 0, to: 1, weight: 4 },
    { from: 1, to: 2, weight: 4 },
    { from: 2, to: 3, weight: 4 },
    { from: 0, to: 4, weight: 1 },
  ];
  const laid = layout([TASK, TASK, TASK, TASK, FOOT], arcs, BUDGET, 4);
  const via = laid.routes[3] ?? [];
  assert.equal(via.length, 3);
  assert.equal(new Set(via.map(([x]) => x)).size, 1);
  assert.deepEqual(
    via.map(([, y]) => y),
    [laid.y[1], laid.y[2], laid.y[3]],
  );
  assert.deepEqual(laid.routes[0], []);
});

test('an arc marked short is dropped when it would span rows, and kept when it does not', () => {
  const arcs = [
    { from: 0, to: 1, weight: 4 },
    { from: 1, to: 2, weight: 4 },
    { from: 0, to: 2, weight: 1, short: true },
    { from: 0, to: 1, weight: 1, short: true },
  ];
  const laid = layout([TASK, TASK, TASK, FOOT], arcs, BUDGET, 3);
  assert.deepEqual(laid.routes, [[], [], null, []]);
});

test('a row wider than the budget wraps into rows, balanced, and stays inside the budget', () => {
  const boxes = [...Array(12).fill(TASK), FOOT];
  const laid = layout(boxes, [], BUDGET, 12);
  const rows = Map.groupBy(laid.y.slice(0, 12), (y) => y);
  assert.deepEqual(
    [...rows.values()].map((row) => row.length),
    [4, 4, 4],
  );
  assert.ok(laid.width <= 4 * COLUMN + 2 * MARGIN);
});

test('one more task changes no order within a row, moves no task by more than half a column and few to another row', () => {
  for (const seed of [5, 6, 7, 8]) {
    const { boxes, arcs, foot } = random(30, seed, 3);
    const before = layout(boxes, arcs, BUDGET, foot);
    const more = [...boxes.slice(0, foot), TASK, FOOT];
    const grown = layout(more, [...arcs, { from: 7, to: foot, weight: 4 }], BUDGET, foot + 1);
    const tasks = [...Array(foot).keys()];
    const drift = tasks.map((at) => Number(grown.x[at]) - Number(before.x[at])).sort((one, other) => one - other);
    const usual = Number(drift[foot / 2]);
    assert.ok(
      drift.every((each) => Math.abs(each - usual) < COLUMN / 2),
      `seed ${seed}`,
    );
    assert.ok(tasks.filter((at) => grown.y[at] !== before.y[at]).length <= foot / 3, `seed ${seed}`);
    const swapped = tasks.flatMap((one) =>
      tasks
        .filter((other) => other > one && before.y[one] === before.y[other] && grown.y[one] === grown.y[other])
        .filter(
          (other) =>
            Math.sign(Number(before.x[one]) - Number(before.x[other])) !==
            Math.sign(Number(grown.x[one]) - Number(grown.x[other])),
        ),
    );
    assert.deepEqual(swapped, [], `seed ${seed}`);
  }
});

test('crossings are few on a plan with two chains that share a join, and the sweeps stay within the most', () => {
  const arcs = [
    { from: 0, to: 2, weight: 4 },
    { from: 1, to: 3, weight: 4 },
    { from: 2, to: 4, weight: 4 },
    { from: 3, to: 4, weight: 4 },
    { from: 0, to: 3, weight: 4 },
  ];
  const laid = layout([TASK, TASK, TASK, TASK, TASK, FOOT], arcs, BUDGET, 5);
  assert.ok(laid.crossings <= 1);
  const big = random(300, 9, 4);
  assert.ok(layout(big.boxes, big.arcs, BUDGET, big.foot).sweeps <= MOST_SWEEPS);
});
