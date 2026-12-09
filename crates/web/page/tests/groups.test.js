import assert from 'node:assert/strict';
import { test } from 'node:test';
import { meter } from '../cells.js';
import { DUMMY } from '../dummies.js';
import { BORDER, GAP, HEADER, layout, LEAST_FRAME, MARGIN, PAD } from '../layered.js';
import { ancestry, ROOT } from '../nest.js';
import { SWEEP_WORK } from '../order.js';
import { PLACE_WORK, SOLVE_WORK } from '../place.js';

/** @typedef {{ wide: number, up: number, down: number }} Box */
/** @typedef {{ from: number, to: number, weight: number }} Arc */
/** @typedef {{ left: number, right: number, top: number, bottom: number }} Bounds */
/** @typedef {{ boxes: Box[], arcs: Arc[], nest: { parent: number[], of: number[] } }} Plan */

const TASK = { wide: 168, up: 30, down: 30 };
const NOTE = { wide: 26, up: 13, down: 13 };
const BUDGET = 950;
const WINDOW = 8;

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
 * @param {number} degree
 * @param {number} groups
 * @returns {Plan}
 */
function plan(count, seed, degree, groups) {
  const next = dice(seed);
  const boxes = [...Array(count).keys()].map(() => (next() < 0.75 ? TASK : NOTE));
  /** @type {Arc[]} */
  const arcs = [];
  for (let to = 1; to < count; to += 1) {
    for (let at = 0; at < degree; at += 1) {
      const from = Math.max(0, to - 1 - Math.floor(next() * WINDOW));
      if (next() < 0.6 && !arcs.some((arc) => arc.from === from && arc.to === to)) {
        arcs.push({ from, to, weight: 4 });
      }
    }
  }
  const parent = [...Array(groups).keys()].map((group) =>
    group === 0 || next() < 0.4 ? ROOT : Math.floor(next() * group),
  );
  const of = boxes.map(() => (next() < 0.2 ? ROOT : Math.floor(next() * groups)));
  return { boxes, arcs, nest: { parent, of } };
}

/**
 * @param {Bounds} one
 * @param {Bounds} other
 */
function overlap(one, other) {
  return one.left < other.right && other.left < one.right && one.top < other.bottom && other.top < one.bottom;
}

/**
 * @param {Plan} made
 * @param {import('../layered.js').Laid} laid
 * @returns {string[]}
 */
function faults({ boxes, nest }, laid) {
  const found = /** @type {string[]} */ ([]);
  const box = (/** @type {number} */ node) => {
    const { wide, up, down } = /** @type {Box} */ (boxes[node]);
    const [x, y] = [Number(laid.x[node]), Number(laid.y[node])];
    return { left: x - wide / 2, right: x + wide / 2, top: y - up, bottom: y + down };
  };
  for (const [group, frame] of laid.frames.entries()) {
    if (frame === null) {
      continue;
    }
    if (frame.right - frame.left < LEAST_FRAME || frame.left < MARGIN || frame.right > laid.width - MARGIN) {
      found.push(`group ${group} is ${frame.right - frame.left} wide from ${frame.left} in ${laid.width}`);
    }
    if (frame.top < 0 || frame.bottom > laid.height) {
      found.push(`group ${group} reaches past the height`);
    }
    for (const node of boxes.keys()) {
      const own = box(node);
      const member = ancestry(nest.parent, nest.of[node] ?? ROOT).includes(group);
      const inside =
        own.left >= frame.left + PAD &&
        own.right <= frame.right - PAD &&
        own.top >= frame.top + HEADER &&
        own.bottom <= frame.bottom - PAD;
      if (member ? !inside : overlap(own, frame)) {
        found.push(`node ${node} ${member ? 'leaves' : 'overlaps'} group ${group}`);
      }
    }
    for (const [other, there] of laid.frames.entries()) {
      if (there === null || other === group) {
        continue;
      }
      const within = ancestry(nest.parent, other).includes(group);
      const nested =
        there.left >= frame.left + BORDER &&
        there.right <= frame.right - BORDER &&
        there.top >= frame.top + HEADER &&
        there.bottom <= frame.bottom - PAD;
      if (within ? !nested : !ancestry(nest.parent, group).includes(other) && overlap(frame, there)) {
        found.push(`group ${other} ${within ? 'leaves' : 'overlaps'} group ${group}`);
      }
    }
  }
  return found;
}

test('in many random plans no group overlaps another, a nested group stays inside its parent, and every node inside its groups only', () => {
  for (let seed = 1; seed <= 60; seed += 1) {
    const made = plan(8 + ((seed * 7) % 40), seed, 1 + (seed % 4), 1 + (seed % 7));
    const laid = layout(made.boxes, made.arcs, BUDGET, made.nest);
    assert.deepEqual(faults(made, laid), [], `seed ${seed}`);
    assert.ok(
      made.arcs.every((arc) => Number(laid.y[arc.to]) > Number(laid.y[arc.from])),
      `seed ${seed}`,
    );
    assert.deepEqual(layout(made.boxes, made.arcs, BUDGET, made.nest), laid, `seed ${seed}`);
  }
});

/**
 * @param {Plan} made
 * @param {import('../layered.js').Laid} laid
 * @returns {string[]}
 */
function astray({ boxes, arcs }, laid) {
  const found = /** @type {string[]} */ ([]);
  const clear = (/** @type {number} */ cell) => Math.ceil((cell + DUMMY) / 2);
  for (const [at, arc] of arcs.entries()) {
    const route = laid.routes[at] ?? [];
    const ends = [Number(laid.x[arc.from]), Number(laid.x[arc.to])];
    const [low, high] = [Math.min(...ends), Math.max(...ends)];
    const tight = route.some(([x, y]) => {
      const toward = Math.sign(Math.min(Math.max(x, low), high) - x);
      const things = [
        ...boxes.flatMap((box, node) =>
          laid.y[node] === y ? [{ at: Number(laid.x[node]), near: clear(box.wide + GAP) }] : [],
        ),
        ...laid.routes.flatMap((other, index) =>
          index === at ? [] : (other ?? []).flatMap(([there, row]) => (row === y ? [{ at: there, near: DUMMY }] : [])),
        ),
        ...laid.frames.flatMap((frame) =>
          frame !== null && frame.top < y && y < frame.bottom
            ? [
                { at: frame.left, near: clear(BORDER) },
                { at: frame.right, near: clear(BORDER) },
              ]
            : [],
        ),
      ];
      for (const thing of things.filter((each) => Math.abs(each.at - x) < each.near)) {
        found.push(`arc ${arc.from}->${arc.to} passes ${x} within ${thing.near} of ${thing.at}`);
      }
      return (
        toward !== 0 && things.some((thing) => toward * (thing.at - x) > 0 && toward * (thing.at - x) <= thing.near)
      );
    });
    if (!tight && route.some(([x]) => x < low || x > high)) {
      found.push(`arc ${arc.from}->${arc.to} from ${ends.join(' to ')} passes ${route.map(([x]) => x).join(', ')}`);
    }
  }
  return found;
}

test('in many random plans every wire passes between the places of its ends, or as near as its rows let it, and clear of all that stands in them', () => {
  for (let seed = 1; seed <= 60; seed += 1) {
    const made = plan(8 + ((seed * 7) % 40), seed, 1 + (seed % 4), 1 + (seed % 7));
    assert.deepEqual(astray(made, layout(made.boxes, made.arcs, BUDGET, made.nest)), [], `seed ${seed}`);
  }
});

test('a wire between two tasks of one goal that stand one above the other runs straight down past a row empty in the goal', () => {
  const arcs = [
    { from: 0, to: 1, weight: 4 },
    { from: 0, to: 2, weight: 4 },
    { from: 0, to: 3, weight: 4 },
    { from: 2, to: 4, weight: 4 },
  ];
  const laid = layout([TASK, TASK, TASK, TASK, TASK], arcs, 500, {
    parent: [ROOT, ROOT, ROOT],
    of: [0, ROOT, 0, 1, 0],
  });
  assert.equal(laid.x[0], laid.x[2]);
  assert.deepEqual(laid.routes[1], [[laid.x[0], laid.y[1]]]);
  const [[across = 0] = []] = laid.routes[2] ?? [];
  assert.ok(across >= Number(laid.x[0]) && across <= Number(laid.x[3]), `${across}`);
});

test('a narrow budget wraps the rows of a grouped plan and still keeps its groups apart', () => {
  for (let seed = 61; seed <= 70; seed += 1) {
    const made = plan(60, seed, 1, 5);
    const laid = layout(made.boxes, made.arcs, 400, made.nest);
    assert.deepEqual(faults(made, laid), [], `seed ${seed}`);
  }
});

test('each group is a frame with room for its header above its first row, and a group without members has none', () => {
  const laid = layout([TASK, TASK], [], BUDGET, { parent: [ROOT, 0, ROOT], of: [1, ROOT] });
  const [outer, inner, empty] = laid.frames;
  assert.equal(empty, null);
  assert.equal(Number(inner?.top) - Number(outer?.top), HEADER);
  assert.equal(Number(laid.y[0]) - TASK.up - Number(inner?.top), HEADER);
  assert.equal(Number(outer?.bottom) - Number(inner?.bottom), PAD);
  assert.equal(Number(laid.y[0]) + TASK.down + PAD, inner?.bottom);
  assert.equal(Number(inner?.left) - Number(outer?.left), BORDER);
  assert.equal(Number(outer?.right) - Number(inner?.right), BORDER);
});

test('a node without wires stands in the top row of its group, beside the first of its members that have one', () => {
  const arcs = [
    { from: 0, to: 1, weight: 4 },
    { from: 1, to: 2, weight: 4 },
  ];
  const laid = layout([TASK, TASK, TASK, NOTE, NOTE], arcs, BUDGET, { parent: [ROOT], of: [ROOT, 0, 0, 0, ROOT] });
  assert.equal(laid.y[3], laid.y[1]);
  assert.equal(laid.y[4], laid.y[0]);
});

test('a dense grouped plan is laid out within the bound of work that holds for a plain one, and grows slower than its edges', () => {
  /** @param {Plan} made */
  const spent = ({ boxes, arcs, nest }) => {
    const before = meter.units;
    layout(boxes, arcs, BUDGET, nest);
    return meter.units - before;
  };
  const small = spent(plan(200, 3, 8, 12));
  const large = spent(plan(800, 3, 8, 40));
  const dense = spent(plan(500, 5, 8, 30));
  assert.ok(large < 3 * small, `${large} against ${small}`);
  assert.ok(dense < 3 * (SWEEP_WORK + SOLVE_WORK + PLACE_WORK), `${dense}`);
});

test('a wrapped layer puts a group that goes on below in its last row, so that nothing has to stand beside its frame', () => {
  const boxes = [TASK, TASK, TASK, TASK, TASK, TASK];
  const nest = { parent: [ROOT], of: [0, 0, 0, ROOT, ROOT, ROOT] };
  const laid = layout(boxes, [{ from: 0, to: 2, weight: 4 }], 400, nest);
  const frame = laid.frames[0];
  const loose = [3, 4, 5].map((node) => Number(laid.y[node]) + TASK.down);
  assert.ok(Number(frame?.top) > Math.max(...loose));
  assert.equal(laid.y[0], laid.y[1]);
  assert.ok(laid.width < 3 * 190 + 2 * BORDER);
});
