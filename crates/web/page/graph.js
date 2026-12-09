import { cell } from './cells.js';
import { SHOWN } from './folds.js';
import { gathered, groupEnd, linked } from './gather.js';
import { under } from './homes.js';
import { HEADER, layout, MARGIN, PAD } from './layered.js';
import { ancestry } from './nest.js';
import { packed } from './pack.js';
import { acyclic } from './rank.js';
import { ARROW, DERIVED, fitted, goalDrawn, NOTE } from './shapes.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Shown} Shown */
/** @typedef {Shown & { aspect: number }} Seen */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {import('./shapes.js').Spot} Spot */
/** @typedef {import('./shapes.js').Drawn} Drawn */
/** @typedef {import('./shapes.js').Header} Header */
/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {import('./layered.js').Laid} Laid */
/** @typedef {import('./layered.js').Bounds} Bounds */
/** @typedef {import('./nest.js').Nest} Nest */
/** @typedef {{ key: string, x: number, y: number, tall: number }} End */
/** @typedef {{ from: End, to: End, tone: string, via: [number, number][] }} Wire */
/** @typedef {Header & { x: number, y: number, width: number, height: number, depth: number }} Group */
/** @typedef {{ spots: Spot[], wires: Wire[], groups: Group[], width: number, height: number }} Chart */
/** @typedef {import('./gather.js').Tie} Tie */
/** @typedef {import('./layered.js').Box} Box */
/** @typedef {{ drawn: Drawn[], heads: Header[], nest: Nest, wired: Arc[], back: Arc[], ties: Tie[], tones: Map<Arc, string>, laid: Laid | null }} Plan */

export const COLUMN = 190;
export const INSET = 12;
export const EDGE = 90;
export const TOP = 12;
export const FOOT = 24;
export const TOGGLE = 16;
const HALF = 2;
const MOST_KEPT = 8;
const MOST_BLOCKS = 256;
const BOLD = 1.2;
const WIDE = { task: 168, fold: 168, empty: 140 };
/** @type {Seen} */
const WHOLE = { ...SHOWN, aspect: 1 };
/** @type {WeakMap<Snapshot, Map<string, Plan>>} */
const plans = new WeakMap();
/** @type {Map<string, Laid>} */
const layouts = new Map();
/** @type {Map<string, Laid>} */
const pieces = new Map();

/** @param {number} width */
export function room(width) {
  return Math.max(HALF, Math.floor((width - EDGE * HALF - COLUMN / HALF) / COLUMN) + 1);
}

/** @param {Drawn} drawn */
function boxOf(drawn) {
  return {
    wide: WIDE[/** @type {keyof typeof WIDE} */ (drawn.shape)] ?? drawn.r * HALF,
    up: drawn.tall,
    down: drawn.tall,
  };
}

/**
 * @param {Map<string, Laid>} kept
 * @param {number} most
 * @returns {(boxes: Box[], wired: Arc[], budget: number, nest: Nest) => Laid}
 */
function cached(kept, most) {
  return (boxes, wired, budget, nest) => {
    const key = JSON.stringify([
      boxes,
      wired.map((arc) => [arc.from, arc.to, arc.weight, arc.short === true]),
      budget,
      nest,
    ]);
    const found = kept.get(key);
    if (found !== undefined) {
      return found;
    }
    const laid = layout(boxes, wired, budget, nest);
    kept.set(key, laid);
    if (kept.size > most) {
      kept.delete(String(kept.keys().next().value));
    }
    return laid;
  };
}

const whole = cached(layouts, MOST_KEPT);
const block = cached(pieces, MOST_BLOCKS);

/**
 * @param {Drawn[]} drawn
 * @param {Arc[]} wired
 * @param {{ budget: number, nest: Nest, seen: Seen }} how
 * @returns {Laid}
 */
function laidOut(drawn, wired, { budget, nest, seen }) {
  const boxes = drawn.map(boxOf);
  return seen.packed
    ? packed(boxes, wired, { budget, nest, aspect: seen.aspect, lay: block })
    : whole(boxes, wired, budget, nest);
}

/**
 * @param {Snapshot} snapshot
 * @param {number} across
 * @param {Seen} seen
 * @returns {Plan}
 */
function planned(snapshot, across, seen) {
  const held = gathered(snapshot, seen);
  const { arcs, tones, ties } = linked(snapshot, held);
  const count = held.drawn.length;
  const wired = acyclic(count, arcs);
  const kept = new Set(wired);
  return {
    drawn: held.drawn,
    heads: held.goals.map((goal) => goalDrawn(snapshot, goal, under(snapshot, goal))),
    nest: held.nest,
    wired,
    back: arcs.filter((arc) => !kept.has(arc) && arc.quiet !== true),
    ties,
    tones,
    laid:
      count === 0
        ? null
        : laidOut(held.drawn, wired, { budget: Math.max(HALF, across) * COLUMN, nest: held.nest, seen }),
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {number} across
 * @param {Seen} seen
 * @returns {Plan}
 */
function remembered(snapshot, across, seen) {
  const kept = plans.get(snapshot) ?? new Map();
  plans.set(snapshot, kept);
  const key = JSON.stringify([across, seen.folded, seen.notes, seen.packed, seen.packed ? seen.aspect : 0]);
  const found = kept.get(key) ?? planned(snapshot, across, seen);
  kept.set(key, found);
  return found;
}

/**
 * @param {Bounds[]} parts
 * @returns {Bounds}
 */
function around(parts) {
  return {
    left: Math.min(...parts.map((part) => part.left)),
    right: Math.max(...parts.map((part) => part.right)),
    top: Math.min(...parts.map((part) => part.top)),
    bottom: Math.max(...parts.map((part) => part.bottom)),
  };
}

/**
 * @param {Plan} plan
 * @param {Spot[]} spots
 * @param {Laid} laid
 * @returns {Group[]}
 */
function framed({ heads, nest }, spots, laid) {
  const depth = heads.map((_, group) => ancestry(nest.parent, group).length);
  const boxes = /** @type {Bounds[]} */ ([]);
  const padded = (/** @type {Bounds} */ part) => ({
    left: part.left - PAD,
    right: part.right + PAD,
    top: part.top - HEADER,
    bottom: part.bottom + PAD,
  });
  const deepest = [...heads.keys()].sort((one, other) => cell(depth, other) - cell(depth, one));
  const held = Map.groupBy(spots, (_, node) => nest.of[node]);
  const inner = Map.groupBy(heads.keys(), (group) => nest.parent[group]);
  for (const group of deepest) {
    const frame = /** @type {Bounds} */ (cell(laid.frames, group));
    const members = (held.get(group) ?? []).map((spot) => {
      const wide = boxOf(spot).wide / HALF;
      return { left: spot.x - wide, right: spot.x + wide, top: spot.y - spot.tall, bottom: spot.y + spot.tall };
    });
    const nested = (inner.get(group) ?? []).map((other) => cell(boxes, other));
    boxes[group] = around([
      { ...frame, top: frame.top + TOP, bottom: frame.bottom + TOP },
      ...[...members, ...nested].map(padded),
    ]);
  }
  return heads
    .map((head, group) => {
      const box = cell(boxes, group);
      const sizes = { width: box.right - box.left, height: box.bottom - box.top };
      const label = fitted(head.label, (sizes.width - INSET * HALF - TOGGLE) / BOLD);
      return { ...head, label, x: box.left, y: box.top, ...sizes, depth: cell(depth, group) };
    })
    .sort((one, other) => one.depth - other.depth);
}

/**
 * @param {Drawn[]} drawn
 * @param {Laid} laid
 * @returns {(y: number) => number}
 */
function bands(drawn, laid) {
  const reach = new Map();
  for (const [at, each] of drawn.entries()) {
    const y = cell(laid.y, at) + TOP;
    reach.set(y, Math.max(reach.get(y) ?? 0, each.tall));
  }
  return (y) => reach.get(y) ?? 0;
}
/**
 * @param {Wire} wire
 * @param {(y: number) => number} band
 * @returns {Wire}
 */
function cleared(wire, band) {
  const { from, to } = wire;
  const head = band(from.y) > from.tall ? [[from.x, from.y + band(from.y)]] : [];
  const tail = band(to.y) > to.tall + ARROW ? [[to.x, to.y - band(to.y)]] : [];
  const passed = wire.via.flatMap(([x, y]) => [
    [x, y - band(y)],
    [x, y + band(y)],
  ]);
  return { ...wire, via: /** @type {[number, number][]} */ ([...head, ...passed, ...tail]) };
}

/**
 * @param {Snapshot} snapshot
 * @param {Record<string, Place>} places
 * @param {number} across
 * @param {Seen} [seen]
 * @returns {Chart}
 */
export function chart(snapshot, places, across, seen = WHOLE) {
  const plan = remembered(snapshot, across, seen);
  const { drawn, wired, back, tones, laid, ties } = plan;
  if (laid === null) {
    return { spots: [], wires: [], groups: [], width: 0, height: 0 };
  }
  const spots = drawn.map((each, at) => {
    const [x, y] = places[each.key] ?? [cell(laid.x, at), cell(laid.y, at) + TOP];
    return { ...each, x, y };
  });
  const groups = framed(plan, spots, laid);
  const byKey = new Map(groups.map((each) => [each.key, each]));
  const frameOf = (/** @type {number} */ end) => /** @type {Group} */ (byKey.get(cell(plan.heads, groupEnd(end)).key));
  const middle = (/** @type {number} */ end) => {
    if (end >= 0) {
      return cell(spots, end).x;
    }
    const box = frameOf(end);
    return box.x + box.width / HALF;
  };
  const edge = (/** @type {number} */ end, /** @type {boolean} */ tail, /** @type {number} */ toward) => {
    if (end >= 0) {
      return cell(spots, end);
    }
    const box = frameOf(end);
    const x = Math.min(Math.max(toward, box.x + PAD), box.x + box.width - PAD);
    return { key: box.key, x, y: tail ? box.y + box.height : box.y, tall: 0 };
  };
  const band = bands(drawn, laid);
  const routed = wired.flatMap((arc, at) => {
    const route = laid.routes[at];
    return route === null || route === undefined || arc.quiet === true
      ? []
      : [
          cleared(
            {
              from: cell(spots, arc.from),
              to: cell(spots, arc.to),
              tone: String(tones.get(arc)),
              via: (route.length > 0 ? route : cell(laid.passes, at)).map(
                ([x, y]) => /** @type {[number, number]} */ ([x, y + TOP]),
              ),
            },
            band,
          ),
        ];
  });
  const straight = (/** @type {End} */ from, /** @type {End} */ to, /** @type {string} */ tone) => ({
    from,
    to,
    tone,
    via: [],
  });
  const waits = back
    .filter((arc) => tones.get(arc) !== DERIVED && tones.get(arc) !== NOTE)
    .map((arc) => straight(cell(spots, arc.from), cell(spots, arc.to), String(tones.get(arc))));
  const tied = ties.map((tie) =>
    straight(edge(tie.from, true, middle(tie.to)), edge(tie.to, false, middle(tie.from)), tie.tone),
  );
  const right = [
    ...spots.map((spot) => spot.x + boxOf(spot).wide / HALF),
    ...groups.map((each) => each.x + each.width),
  ];
  const bottom = [...spots.map((spot) => spot.y + spot.tall), ...groups.map((each) => each.y + each.height)];
  return {
    spots,
    wires: [...routed, ...waits, ...tied],
    groups,
    width: Math.max(laid.width, ...right.map((each) => each + MARGIN)),
    height: Math.max(laid.height + TOP, ...bottom) + FOOT,
  };
}
