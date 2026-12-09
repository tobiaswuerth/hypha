import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart, room } from '../graph.js';
import { route } from '../route.js';
import { sprawl } from './sprawl.js';

/** @typedef {import('../graph.js').Wire} Wire */
/** @typedef {import('../shapes.js').Spot} Spot */

const WIDE = { task: 168, fold: 168, empty: 140 };
const STEPS = 40;
const ACROSS = 1400;

/** @param {Spot} spot */
function half(spot) {
  return (WIDE[/** @type {keyof typeof WIDE} */ (spot.shape)] ?? spot.r * 2) / 2;
}

/**
 * @param {string} path
 * @returns {[number, number][]}
 */
function sampled(path) {
  const [startX = 0, startY = 0, ...pieces] = (path.match(/-?[\d.]+/gu) ?? []).map(Number);
  const points = /** @type {[number, number][]} */ ([]);
  let [lastX, lastY] = [startX, startY];
  for (let piece = 0; piece + 5 < pieces.length; piece += 6) {
    const [x1 = 0, y1 = 0, x2 = 0, y2 = 0, x3 = 0, y3 = 0] = pieces.slice(piece, piece + 6);
    for (let step = 1; step < STEPS; step += 1) {
      const [t, u] = [step / STEPS, 1 - step / STEPS];
      points.push([
        u * u * u * lastX + 3 * u * u * t * x1 + 3 * u * t * t * x2 + t * t * t * x3,
        u * u * u * lastY + 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t * y3,
      ]);
    }
    [lastX, lastY] = [x3, y3];
  }
  return points;
}

/**
 * @param {Wire} wire
 * @param {Spot[]} spots
 */
function routedThrough(wire, spots) {
  const passed = [...new Set(spots.map((spot) => spot.y))].filter((y) => y > wire.from.y && y < wire.to.y);
  const band = (/** @type {number} */ y) => Math.max(...spots.filter((spot) => spot.y === y).map((spot) => spot.tall));
  return wire.to.y > wire.from.y && passed.every((y) => wire.via.some(([, at]) => Math.abs(at - y) <= band(y)));
}

/** @param {import('../graph.js').Chart} made */
function entered({ spots, wires }) {
  const found = new Set();
  for (const wire of wires.filter((each) => routedThrough(each, spots))) {
    const near = spots.filter((spot) => spot.y + spot.tall > wire.from.y && spot.y - spot.tall < wire.to.y);
    for (const [x, y] of sampled(route(wire))) {
      const hit = near.find(
        (spot) =>
          spot.key !== wire.from.key &&
          spot.key !== wire.to.key &&
          Math.abs(x - spot.x) < half(spot) - 1 &&
          Math.abs(y - spot.y) < spot.tall - 1,
      );
      if (hit !== undefined) {
        found.add(`${wire.from.key}->${wire.to.key} enters ${hit.key}`);
      }
    }
  }
  return [...found];
}

/** @param {import('../graph.js').Chart} made */
function rising({ spots, wires }) {
  return wires
    .filter((wire) => routedThrough(wire, spots))
    .flatMap((wire) => {
      const numbers = (route(wire).match(/-?[\d.]+/gu) ?? []).map(Number);
      const ends = numbers.filter((_, at) => at === 1 || (at > 1 && (at - 1) % 6 === 0));
      return ends.some((y, at) => at > 0 && y < Number(ends[at - 1])) ? [`${wire.from.key}->${wire.to.key}`] : [];
    });
}

test('in many random projects every wire that passes rows only goes down, from its start through its points to its end', () => {
  for (let seed = 1; seed <= 12; seed += 1) {
    const made = chart(sprawl({ goals: 3 + (seed % 4), tasks: 30 + seed * 4, seed, running: 2 }), {}, room(ACROSS));
    assert.deepEqual(rising(made), [], `seed ${seed}`);
  }
});

test('in many random projects no wire enters a box on its way down, as it bends only between the rows', () => {
  for (let seed = 1; seed <= 12; seed += 1) {
    const made = chart(sprawl({ goals: 3 + (seed % 4), tasks: 30 + seed * 4, seed, running: 2 }), {}, room(ACROSS));
    assert.deepEqual(entered(made), [], `seed ${seed}`);
  }
});

test('in projects with more long waits than dummy points every wire that goes down past rows has a point in each row it passes, clear of the boxes', () => {
  for (let seed = 1; seed <= 6; seed += 1) {
    const made = chart(sprawl({ goals: 2, tasks: 120 + seed * 20, seed, running: 2 }), {}, room(ACROSS));
    const { spots, wires } = made;
    const keys = new Set(spots.map((spot) => spot.key));
    const unrouted = wires
      .filter((wire) => keys.has(wire.from.key) && keys.has(wire.to.key) && wire.to.y > wire.from.y)
      .filter((wire) => !routedThrough(wire, spots))
      .map((wire) => `${wire.from.key}->${wire.to.key}`);
    assert.deepEqual(unrouted, [], `seed ${seed}`);
    assert.deepEqual(entered(made), [], `seed ${seed}`);
    assert.deepEqual(rising(made), [], `seed ${seed}`);
  }
});
