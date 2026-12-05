import assert from 'node:assert/strict';
import { test } from 'node:test';
import { follows, lay, pointAt } from '../lanes.js';
import flowing from '../../tests/flowing.json' with { type: 'json' };

/** @typedef {import('../types.js').Flow} Flow */
/** @typedef {import('../types.js').Transition} Transition */
/** @typedef {import('../lanes.js').Box} Box */

/** @type {Flow} */
const FLOW = /** @type {Flow} */ (flowing.flow);
const laid = lay(FLOW);

/** @param {string} id */
function box(id) {
  const found = laid.boxes.find((one) => one.id === id);
  if (found === undefined) {
    throw new Error(`no box ${id}`);
  }
  return found;
}

/**
 * @param {Box} one
 * @param {Box} other
 */
function apart(one, other) {
  return (
    one.x + one.width <= other.x ||
    other.x + other.width <= one.x ||
    one.y + one.height <= other.y ||
    other.y + other.height <= one.y
  );
}

test('every node of the flow gets one box, and no two boxes touch', () => {
  assert.deepEqual(
    laid.boxes.map((one) => one.id),
    FLOW.nodes.map((one) => one.id),
  );
  for (const [at, one] of laid.boxes.entries()) {
    for (const other of laid.boxes.slice(at + 1)) {
      assert.ok(apart(one, other), `${one.id} and ${other.id} overlap`);
    }
  }
});

test('states stand left, roles in the middle, effects and then actions right, and the rests below them all', () => {
  const edge = (/** @type {string} */ kind) => laid.boxes.filter((one) => one.kind === kind);
  const right = (/** @type {Box[]} */ some) => Math.max(...some.map((one) => one.x + one.width));
  const left = (/** @type {Box[]} */ some) => Math.min(...some.map((one) => one.x));
  assert.ok(right(edge('state')) < left(edge('role')));
  assert.ok(right(edge('role')) < left(edge('effect')));
  assert.ok(right(edge('effect')) < left(edge('action')));
  const bottom = Math.max(...laid.boxes.filter((one) => one.kind !== 'rest').map((one) => one.y + one.height));
  assert.ok(left(edge('rest')) >= 0);
  for (const one of edge('rest')) {
    assert.ok(one.y > bottom, `${one.id} stands among the others`);
  }
});

test('the states keep the order the scheduler tries them in, and a role stands near the states that call it', () => {
  const ids = ['state:held', 'state:unreviewed', 'state:asked', 'state:unplanned', 'state:ready', 'state:news'];
  const ys = ids.map((id) => box(id).y);
  assert.deepEqual(
    ys,
    [...ys].sort((one, other) => one - other),
  );
  assert.ok(box('role:review').y < box('role:decide').y);
  assert.ok(box('role:decide').y < box('role:tidy').y);
});

test('a state to a role is numbered by its order, the others by none, and a long label is cut with its full text kept', () => {
  const wires = laid.wires.filter((one) => one.kind === 'order');
  assert.deepEqual(
    wires.map((one) => one.order),
    FLOW.edges.filter((one) => one.from.startsWith('state:') && one.to.startsWith('role:')).map((one) => one.order),
  );
  assert.ok(wires.every((one) => one.order > 0 && one.tag.length === 2));
  const long = laid.wires.find((one) => one.title.startsWith('takes the planning lease'));
  assert.ok(long);
  assert.ok(long.label.endsWith('…') && long.label.length <= 30);
  assert.equal(long.title, 'takes the planning lease and plans on from the news');
  const otherwise = laid.wires.find((one) => one.from === 'state:held' && one.to === 'state:unreviewed');
  assert.equal(otherwise?.kind, 'otherwise');
  assert.equal(otherwise?.label, '');
});

test('each edge is classified by what it joins', () => {
  const kinds = new Set(laid.wires.map((one) => one.kind));
  assert.deepEqual(
    [...kinds].sort((one, other) => one.localeCompare(other)),
    ['calls', 'gate', 'order', 'otherwise', 'rest', 'return', 'writes'],
  );
  const some = (/** @type {string} */ from, /** @type {string} */ to) =>
    laid.wires.find((one) => one.from === from && one.to === to)?.kind;
  assert.equal(some('role:plan', 'action:add'), 'calls');
  assert.equal(some('role:work', 'effect:finding'), 'writes');
  assert.equal(some('effect:finding', 'state:unreviewed'), 'return');
  assert.equal(some('effect:question', 'rest:human'), 'rest');
});

test('an effect feeds back into its state by a curve that rises above every box and ends at the state', () => {
  const returns = laid.wires.filter((one) => one.kind === 'return');
  assert.ok(returns.length > 10);
  const top = Math.min(...laid.boxes.map((one) => one.y));
  for (const wire of returns) {
    const [start = [0, 0], up = [0, 0], , end = [0, 0]] = wire.points;
    const effect = box(wire.from);
    const state = box(wire.to);
    assert.equal(start[0] >= effect.x && start[0] <= effect.x + effect.width, true);
    assert.equal(start[1], effect.y);
    assert.ok(up[1] < top, `${wire.from} to ${wire.to} does not rise above the boxes`);
    assert.equal(end[0], state.x);
    assert.ok(wire.d.startsWith('M') && wire.d.includes('C'));
  }
  const lanes = new Set(returns.map((one) => one.points[1]?.[1]));
  assert.equal(lanes.size, returns.length, 'two returns share one lane');
});

test('every limit of a node and of an edge has a seat inside its box or beside its edge, and no two seats of a node touch', () => {
  const limits = FLOW.nodes.reduce((sum, one) => sum + one.limits.length, 0);
  const onNodes = laid.boxes.reduce((sum, one) => sum + one.seats.length, 0);
  assert.equal(onNodes, limits);
  for (const one of laid.boxes) {
    for (const seat of one.seats) {
      assert.ok(seat.x >= one.x && seat.x + seat.width <= one.x + one.width, `${seat.bound.key} leaves ${one.id}`);
      assert.ok(seat.y >= one.y && seat.y + seat.height <= one.y + one.height, `${seat.bound.key} leaves ${one.id}`);
    }
    for (const [at, seat] of one.seats.entries()) {
      for (const other of one.seats.slice(at + 1)) {
        const separate =
          seat.x + seat.width <= other.x ||
          other.x + other.width <= seat.x ||
          seat.y + seat.height <= other.y ||
          other.y + other.height <= seat.y;
        assert.ok(separate, `${seat.bound.key} touches ${other.bound.key} in ${one.id}`);
      }
    }
  }
  const onEdges = laid.wires.reduce((sum, one) => sum + one.seats.length, 0);
  assert.equal(
    onEdges,
    FLOW.edges.reduce((sum, one) => sum + one.limits.length, 0),
  );
});

test('a role box keeps room under its seats for its figures', () => {
  for (const one of laid.boxes.filter((each) => each.kind === 'role')) {
    const lowest = Math.max(one.y, ...one.seats.map((seat) => seat.y + seat.height));
    assert.ok(one.stats !== null && one.stats.y >= lowest, `${one.id} has no room for its figures`);
    assert.ok(one.stats.y + one.stats.height <= one.y + one.height);
  }
  assert.ok(laid.boxes.filter((each) => each.kind !== 'role').every((one) => one.stats === null));
});

test('the view box holds every box and every curve, and the layout is the same each time', () => {
  const [x, y, width, height] = laid.view;
  for (const one of laid.boxes) {
    assert.ok(one.x >= x && one.y >= y && one.x + one.width <= x + width && one.y + one.height <= y + height, one.id);
  }
  for (const wire of laid.wires) {
    for (const [px, py] of wire.points) {
      assert.ok(px >= x && px <= x + width && py >= y && py <= y + height, `${wire.from} to ${wire.to}`);
    }
  }
  assert.deepEqual(lay(FLOW), laid);
});

test('a point on a curve is the start at nought, the end at one and between them elsewhere', () => {
  /** @type {[number, number][]} */
  const points = [
    [0, 0],
    [0, 10],
    [10, 10],
    [10, 0],
  ];
  assert.deepEqual(pointAt(points, 0), [0, 0]);
  assert.deepEqual(pointAt(points, 1), [10, 0]);
  assert.deepEqual(pointAt(points, 0.5), [5, 7.5]);
});

test('an empty flow lays out as nothing at all', () => {
  const none = lay({ nodes: [], edges: [] });
  assert.deepEqual([none.boxes, none.wires], [[], []]);
  assert.equal(none.view.length, 4);
});

test('the transitions between roles become arcs on the right of the role boxes, wider where they are more frequent', () => {
  /** @type {Transition[]} */
  const seen = [
    { from: 'work', to: 'review', count: 9, meanGapSeconds: 30 },
    { from: 'review', to: 'work', count: 1, meanGapSeconds: 60 },
    { from: 'work', to: 'work', count: 4, meanGapSeconds: 5 },
    { from: 'work', to: 'gone', count: 2, meanGapSeconds: 5 },
  ];
  const arcs = follows(laid, seen);
  assert.equal(arcs.length, 3, 'a role the flow does not know has no arc');
  const [heavy, light, itself] = arcs;
  assert.ok((heavy?.width ?? 0) > (light?.width ?? 0));
  assert.equal(heavy?.id, 'work>review');
  assert.equal(itself?.id, 'work>work');
  const edge = box('role:work').x + box('role:work').width;
  for (const arc of arcs) {
    assert.ok(
      arc.points.every(([px]) => px >= edge),
      `${arc.id} runs inside the role boxes`,
    );
  }
  assert.notDeepEqual(heavy?.points, light?.points, 'the way back runs apart from the way there');
  assert.deepEqual(follows(laid, []), []);
});

test('the limits of an edge stand in the free space beside it, over no box', () => {
  const seats = laid.wires.flatMap((wire) => wire.seats);
  assert.ok(seats.length > 10);
  const crowded = seats.flatMap((seat) =>
    laid.boxes
      .filter(
        (one) =>
          !(
            seat.x + seat.width <= one.x ||
            one.x + one.width <= seat.x ||
            seat.y + seat.height <= one.y ||
            one.y + one.height <= seat.y
          ),
      )
      .map((one) => `${seat.bound.key} of ${seat.owner} over ${one.id}`),
  );
  assert.deepEqual(crowded, []);
});
