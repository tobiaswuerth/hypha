import { cell } from './cells.js';
import { nesting, under } from './homes.js';
import { HEADER, layout, MARGIN, PAD } from './layered.js';
import { CLOSED } from './model.js';
import { ancestry, ROOT } from './nest.js';
import { hung } from './notes.js';
import { acyclic } from './rank.js';
import { DERIVED, emptyDrawn, fitted, goalDrawn, NOTE, noteDrawn, taskDrawn } from './shapes.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Link} Link */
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
/** @typedef {{ from: number, to: number, tone: string }} Tie */
/** @typedef {{ drawn: Drawn[], heads: Header[], nest: Nest, wired: Arc[], back: Arc[], ties: Tie[], tones: Map<Arc, string>, laid: Laid | null }} Plan */

export const COLUMN = 190;
export const INSET = 12;
export const EDGE = 90;
export const TOP = 12;
export const FOOT = 24;
export const SOLID = 4;
export const WEAK = 1;
const HALF = 2;
const MOST_KEPT = 8;
const BOLD = 1.2;
const WIDE = { task: 168, empty: 140 };
/** @type {WeakMap<Snapshot, Map<number, Plan>>} */
const plans = new WeakMap();
/** @type {Map<string, Laid>} */
const layouts = new Map();

/** @param {number} width */
export function room(width) {
  return Math.max(HALF, Math.floor((width - EDGE * HALF - COLUMN / HALF) / COLUMN) + 1);
}

/** @param {number} group */
function groupEnd(group) {
  return -2 - group;
}

/**
 * @param {Link} link
 * @param {Map<string, GraphNode>} nodes
 */
function holding(link, nodes) {
  return link.relation === 'blocks' || (link.relation === 'part_of' && nodes.get(link.target)?.kind === 'task');
}

/** @param {Drawn} drawn */
function boxOf(drawn) {
  return {
    wide: WIDE[/** @type {keyof typeof WIDE} */ (drawn.shape)] ?? drawn.r * HALF,
    up: drawn.tall,
    down: drawn.tall,
  };
}

/** @param {Snapshot} snapshot */
function gathered(snapshot) {
  const { goals, parent, home } = nesting(snapshot);
  const tasks = snapshot.nodes
    .filter((node) => node.kind === 'task' && home.has(node.id))
    .sort((one, other) => one.createdSeq - other.createdSeq);
  const items = hung(snapshot, tasks, goals);
  const group = new Map(goals.map((goal, at) => [goal.id, at]));
  const taskOf = new Map(tasks.map((task) => [task.id, group.get(String(home.get(task.id))) ?? ROOT]));
  const above = goals.map((goal) => group.get(String(parent.get(goal.id))) ?? ROOT);
  const of = [
    ...tasks.map((task) => Number(taskOf.get(task.id))),
    ...items.map((item) => (group.has(item.owner) ? Number(group.get(item.owner)) : Number(taskOf.get(item.owner)))),
  ];
  const filled = new Set(of.flatMap((each) => ancestry(above, each)));
  const empty = goals.filter((_, at) => !filled.has(at) && !above.includes(at));
  return {
    goals,
    tasks,
    items,
    group,
    drawn: [...tasks.map((task) => taskDrawn(snapshot, task)), ...items.map(noteDrawn), ...empty.map(emptyDrawn)],
    nest: { parent: above, of: [...of, ...empty.map((goal) => Number(group.get(goal.id)))] },
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {ReturnType<typeof gathered>} held
 */
function linked(snapshot, { tasks, items, group, nest }) {
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const index = new Map(tasks.map((task, at) => [task.id, at]));
  for (const [at, item] of items.entries()) {
    for (const note of item.nodes) {
      index.set(note.id, tasks.length + at);
    }
  }
  const inside = nest.parent.map(() => /** @type {number[]} */ ([]));
  for (const [node, home] of nest.of.entries()) {
    for (const each of ancestry(nest.parent, home)) {
      cell(inside, each).push(node);
    }
  }
  const endOf = (/** @type {string} */ id) => {
    const goal = group.get(id);
    return index.get(id) ?? (goal === undefined ? null : groupEnd(goal));
  };
  const spread = (/** @type {number} */ end) => (end >= 0 ? [end] : cell(inside, groupEnd(end)));
  /** @type {Arc[]} */
  const arcs = [];
  /** @type {Map<Arc, string>} */
  const tones = new Map();
  /** @type {Tie[]} */
  const ties = [];
  const seen = new Set();
  const connect = (/** @type {Arc} */ arc, /** @type {string} */ tone) => {
    if (arc.from !== arc.to && !seen.has(`${arc.from} ${arc.to}`)) {
      seen.add(`${arc.from} ${arc.to}`);
      arcs.push(arc);
      tones.set(arc, tone);
    }
  };
  const add = (/** @type {string} */ from, /** @type {string} */ to, /** @type {string} */ tone, weight = SOLID) => {
    const [tail, head] = [index.get(from), index.get(to)];
    if (tail !== undefined && head !== undefined) {
      connect({ from: tail, to: head, weight }, tone);
    }
  };
  const tie = (/** @type {Tie} */ wait, /** @type {number[]} */ tails, /** @type {number[]} */ heads) => {
    if (wait.from >= 0 && wait.to >= 0) {
      connect({ from: wait.from, to: wait.to, weight: SOLID }, wait.tone);
    } else if (!tails.some((tail) => heads.includes(tail))) {
      ties.push(wait);
      for (const tail of tails) {
        for (const head of heads) {
          connect({ from: tail, to: head, weight: WEAK, short: true, quiet: true }, wait.tone);
        }
      }
    }
  };
  for (const link of snapshot.links) {
    if (holding(link, nodes)) {
      const tone = CLOSED.includes(String(nodes.get(link.source)?.status)) ? 'settled' : 'waiting';
      const [from, to] = [endOf(link.source), endOf(link.target)];
      if (from !== null && to !== null) {
        tie({ from, to, tone }, spread(from), spread(to));
      }
    } else if (link.relation === 'derived_from' && nodes.get(link.source)?.kind === 'task') {
      add(link.target, link.source, DERIVED);
    }
  }
  for (const item of items) {
    add(item.parent, item.key, item.chain ? DERIVED : NOTE, item.chain ? SOLID : WEAK);
  }
  return { arcs, tones, ties };
}

/**
 * @param {Drawn[]} drawn
 * @param {Arc[]} wired
 * @param {number} budget
 * @param {Nest} nest
 * @returns {Laid}
 */
function laidOut(drawn, wired, budget, nest) {
  const boxes = drawn.map(boxOf);
  const key = JSON.stringify([
    boxes,
    wired.map((arc) => [arc.from, arc.to, arc.weight, arc.short === true]),
    budget,
    nest,
  ]);
  const kept = layouts.get(key);
  if (kept !== undefined) {
    return kept;
  }
  const laid = layout(boxes, wired, budget, nest);
  layouts.set(key, laid);
  if (layouts.size > MOST_KEPT) {
    layouts.delete(String(layouts.keys().next().value));
  }
  return laid;
}

/**
 * @param {Snapshot} snapshot
 * @param {number} across
 * @returns {Plan}
 */
function planned(snapshot, across) {
  const held = gathered(snapshot);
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
    laid: count === 0 ? null : laidOut(held.drawn, wired, Math.max(HALF, across) * COLUMN, held.nest),
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {number} across
 * @returns {Plan}
 */
function remembered(snapshot, across) {
  const kept = plans.get(snapshot) ?? new Map();
  plans.set(snapshot, kept);
  const found = kept.get(across) ?? planned(snapshot, across);
  kept.set(across, found);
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
  for (const group of deepest) {
    const frame = /** @type {Bounds} */ (cell(laid.frames, group));
    const members = spots.flatMap((spot, node) => {
      const wide = boxOf(spot).wide / HALF;
      const box = { left: spot.x - wide, right: spot.x + wide, top: spot.y - spot.tall, bottom: spot.y + spot.tall };
      return nest.of[node] === group ? [box] : [];
    });
    const nested = [...heads.keys()].filter((other) => nest.parent[other] === group).map((other) => cell(boxes, other));
    boxes[group] = around([
      { ...frame, top: frame.top + TOP, bottom: frame.bottom + TOP },
      ...[...members, ...nested].map(padded),
    ]);
  }
  return heads
    .map((head, group) => {
      const box = cell(boxes, group);
      const sizes = { width: box.right - box.left, height: box.bottom - box.top };
      const label = fitted(head.label, (sizes.width - INSET * HALF) / BOLD);
      return { ...head, label, x: box.left, y: box.top, ...sizes, depth: cell(depth, group) };
    })
    .sort((one, other) => one.depth - other.depth);
}

/**
 * @param {Snapshot} snapshot
 * @param {Record<string, Place>} places
 * @param {number} across
 * @returns {Chart}
 */
export function chart(snapshot, places, across) {
  const plan = remembered(snapshot, across);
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
  const routed = wired.flatMap((arc, at) => {
    const route = laid.routes[at];
    return route === null || route === undefined || arc.quiet === true
      ? []
      : [
          {
            from: cell(spots, arc.from),
            to: cell(spots, arc.to),
            tone: String(tones.get(arc)),
            via: route.map(([x, y]) => /** @type {[number, number]} */ ([x, y + TOP])),
          },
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
