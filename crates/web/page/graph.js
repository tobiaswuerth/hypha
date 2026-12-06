import { holding, strangers } from './away.js';
import { around, cell } from './cells.js';
import { homes, subgoals, under } from './homes.js';
import { layout, MARGIN } from './layered.js';
import { CLOSED } from './model.js';
import { hung } from './notes.js';
import { acyclic } from './rank.js';
import { awayDrawn, begin, DERIVED, end, FLOW, groupDrawn, NOTE, noteDrawn, TARGET, taskDrawn } from './shapes.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {import('./shapes.js').Spot} Spot */
/** @typedef {import('./shapes.js').Drawn} Drawn */
/** @typedef {import('./notes.js').Item} Item */
/** @typedef {import('./cells.js').Arc} Arc */
/** @typedef {import('./layered.js').Laid} Laid */
/** @typedef {{ drawn: Drawn[], wired: Arc[], back: Arc[], tones: Map<Arc, string>, laid: Laid, hung: Item[] }} Plan */
/** @typedef {{ from: Spot, to: Spot, tone: string, via: [number, number][] }} Wire */
/** @typedef {{ spots: Spot[], wires: Wire[], width: number, height: number }} Chart */

export const COLUMN = 190;
export const EDGE = 90;
export const NOTE_STEP = 46;
export const NOTE_LINE = 30;
export const TARGET_DROP = 80;
export const MOST_NOTES = 4;
export const HEAD = 50;
export const FOOT = 70;
export const LABEL_BELOW = 60;
export const SOLID = 4;
export const WEAK = 1;
const HALF = 2;
const MOST_KEPT = 8;
/** @type {WeakMap<Snapshot, Map<string, Plan>>} */
const plans = new WeakMap();
/** @type {Map<string, Laid>} */
const layouts = new Map();
const WIDE = { start: 48, target: 60, task: 168, group: 168, away: 120 };

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @returns {GraphNode[]}
 */
export function tasksOf(snapshot, goal) {
  const home = homes(snapshot);
  return snapshot.nodes
    .filter((node) => node.kind === 'task' && home.get(node.id) === goal.id)
    .sort((one, other) => one.createdSeq - other.createdSeq);
}

/** @param {number} width */
export function room(width) {
  return Math.max(HALF, Math.floor((width - EDGE * HALF - COLUMN / HALF) / COLUMN) + 1);
}

/** @param {Drawn} drawn */
function boxOf(drawn) {
  const wide = WIDE[/** @type {keyof typeof WIDE} */ (drawn.shape)] ?? drawn.r * HALF;
  return { wide, up: drawn.tall, down: drawn.shape === TARGET ? LABEL_BELOW : drawn.tall };
}

/**
 * @param {Item[]} items
 * @param {Spot} target
 * @param {Record<string, Place>} places
 * @returns {Spot[]}
 */
function beneath(items, target, places) {
  return items.map((item, at) => {
    const line = Math.floor(at / MOST_NOTES);
    const count = Math.min(MOST_NOTES, items.length - line * MOST_NOTES);
    const drawn = noteDrawn(item);
    const [x, y] = places[drawn.key] ?? [
      Math.max(MARGIN + drawn.r, target.x + ((at % MOST_NOTES) - (count - 1) / HALF) * NOTE_STEP),
      target.y + TARGET_DROP + line * NOTE_LINE,
    ];
    return { ...drawn, x, y };
  });
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode[]} stations
 * @param {Item[]} mine
 * @param {ReturnType<typeof strangers>} away
 */
function linked(snapshot, stations, mine, away) {
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const index = new Map(stations.map((node, at) => [node.id, at + 1]));
  for (const [at, item] of mine.entries()) {
    for (const note of item.nodes) {
      index.set(note.id, stations.length + 1 + at);
    }
  }
  const awayAt = new Map(away.aways.map((node, at) => [node.id, stations.length + 1 + mine.length + at]));
  const waits = (/** @type {string} */ id) => index.get(id) ?? index.get(away.inside.get(id) ?? '') ?? awayAt.get(id);
  /** @type {Arc[]} */
  const arcs = [];
  /** @type {Map<Arc, string>} */
  const tones = new Map();
  const seen = new Set();
  const add = (/** @type {string} */ from, /** @type {string} */ to, /** @type {string} */ tone, weight = SOLID) =>
    connect([index.get(from), index.get(to)], tone, weight);
  const connect = (/** @type {(number | undefined)[]} */ [tail, head], /** @type {string} */ tone, weight = SOLID) => {
    if (tail === undefined || head === undefined || tail === head || seen.has(`${tail} ${head}`)) {
      return;
    }
    seen.add(`${tail} ${head}`);
    const arc = { from: tail, to: head, weight };
    arcs.push(arc);
    tones.set(arc, tone);
  };
  const ids = new Set(stations.map((node) => node.id));
  for (const link of snapshot.links) {
    if (holding(link, nodes)) {
      const tone = CLOSED.includes(nodes.get(link.source)?.status ?? '') ? 'settled' : 'waiting';
      connect([waits(link.source), waits(link.target)], tone);
    } else if (link.relation === 'derived_from' && ids.has(link.source)) {
      add(link.target, link.source, DERIVED);
    }
  }
  for (const item of mine) {
    add(item.parent, item.key, item.chain ? DERIVED : NOTE, item.chain ? SOLID : WEAK);
  }
  return { arcs, tones, count: stations.length + mine.length + away.aways.length + HALF };
}

/**
 * @param {{ body: Arc[], arcs: Arc[], count: number, tasks: GraphNode[], stations: number, loose: number, reached: boolean }} held
 * @returns {Arc[]}
 */
function bounds({ body, arcs, count, tasks, stations, loose, reached }) {
  const foot = count - 1;
  const fed = new Set(body.map((arc) => arc.to));
  const waiting = new Set(arcs.map((arc) => arc.to));
  const first = [...new Array(foot).keys()].filter((at) => at > 0 && !fed.has(at));
  const { out } = around(count, body);
  const finished = (/** @type {number} */ at) => at >= 1 && at <= tasks.length && tasks[at - 1]?.status === 'done';
  const followers = (/** @type {number} */ from) => {
    const queue = [from];
    const seen = new Set(queue);
    const found = /** @type {number[]} */ ([]);
    for (const at of queue) {
      for (const arc of cell(out, at)) {
        if (arc.to <= stations) {
          found.push(arc.to);
        } else if (!seen.has(arc.to)) {
          seen.add(arc.to);
          queue.push(arc.to);
        }
      }
    }
    return found;
  };
  const last = reached
    ? [...new Array(tasks.length).keys()]
        .map((at) => at + 1)
        .filter((at) => finished(at) && !followers(at).some(finished))
    : [];
  return [
    ...first.map((to) => ({ from: 0, to, weight: WEAK, short: true, quiet: waiting.has(to) || to >= loose })),
    ...last.map((from) => ({ from, to: foot, weight: WEAK })),
    ...(reached && stations === 0 ? [{ from: 0, to: foot, weight: WEAK }] : []),
  ];
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {{ tasks: GraphNode[], subs: GraphNode[], mine: Item[], aways: GraphNode[] }} held
 * @returns {Drawn[]}
 */
function drawing(snapshot, goal, { tasks, subs, mine, aways }) {
  return [
    begin(goal),
    ...tasks.map((task) => taskDrawn(snapshot, task)),
    ...subs.map((sub) => groupDrawn(snapshot, sub, under(snapshot, sub))),
    ...mine.map(noteDrawn),
    ...aways.map((task) => awayDrawn(snapshot, task)),
    end(goal),
  ];
}

/**
 * @param {Drawn[]} drawn
 * @param {Arc[]} wired
 * @param {number} budget
 * @param {number} foot
 * @returns {Laid}
 */
function laidOut(drawn, wired, budget, foot) {
  const boxes = drawn.map(boxOf);
  const key = JSON.stringify([
    boxes,
    wired.map((arc) => [arc.from, arc.to, arc.weight, arc.short === true]),
    budget,
    foot,
  ]);
  const kept = layouts.get(key);
  if (kept !== undefined) {
    return kept;
  }
  const laid = layout(boxes, wired, budget, foot);
  layouts.set(key, laid);
  if (layouts.size > MOST_KEPT) {
    layouts.delete(String(layouts.keys().next().value));
  }
  return laid;
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {number} across
 * @returns {Plan}
 */
function planned(snapshot, goal, across) {
  const tasks = tasksOf(snapshot, goal);
  const subs = subgoals(snapshot, goal);
  const items = hung(snapshot, tasks, goal);
  const mine = items.filter((item) => item.owner !== goal.id);
  const away = strangers(snapshot, [...tasks, ...subs]);
  const { arcs, tones, count } = linked(snapshot, [...tasks, ...subs], mine, away);
  const body = acyclic(count, arcs);
  const kept = new Set(body);
  const stations = tasks.length + subs.length;
  const entering = bounds({
    body,
    arcs,
    count,
    tasks,
    stations,
    loose: stations + mine.length + 1,
    reached: goal.status === 'met',
  });
  for (const arc of entering) {
    tones.set(arc, FLOW);
  }
  const wired = [...body, ...entering];
  const drawn = drawing(snapshot, goal, { tasks, subs, mine, aways: away.aways });
  const laid = laidOut(drawn, wired, Math.max(HALF, across) * COLUMN, count - 1);
  const back = arcs.filter((arc) => !kept.has(arc));
  return { drawn, wired, back, tones, laid, hung: items.filter((item) => item.owner === goal.id) };
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {number} across
 * @returns {Plan}
 */
function remembered(snapshot, goal, across) {
  const kept = plans.get(snapshot) ?? new Map();
  plans.set(snapshot, kept);
  const key = `${goal.id} ${across}`;
  const found = kept.get(key) ?? planned(snapshot, goal, across);
  kept.set(key, found);
  return found;
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {Record<string, Place>} places
 * @param {number} across
 * @returns {Chart}
 */
export function chart(snapshot, goal, places, across) {
  const { drawn, wired, back, tones, laid, hung: hanging } = remembered(snapshot, goal, across);
  const lift = HEAD - Number(laid.y[0]);
  const spots = drawn.map((each, at) => {
    const [x, y] = places[each.key] ?? [Number(laid.x[at]), Number(laid.y[at]) + lift];
    return { ...each, x, y };
  });
  const target = /** @type {Spot} */ (spots.at(-1));
  const below = beneath(hanging, target, places);
  const routed = wired.flatMap((arc, at) => {
    const route = laid.routes[at];
    return route === null || route === undefined || arc.quiet === true
      ? []
      : [
          {
            from: /** @type {Spot} */ (spots[arc.from]),
            to: /** @type {Spot} */ (spots[arc.to]),
            tone: String(tones.get(arc)),
            via: route.map(([x, y]) => /** @type {[number, number]} */ ([x, y + lift])),
          },
        ];
  });
  const waits = back.map((arc) => ({
    from: /** @type {Spot} */ (spots[arc.from]),
    to: /** @type {Spot} */ (spots[arc.to]),
    tone: String(tones.get(arc)),
    via: /** @type {[number, number][]} */ ([]),
  }));
  const all = [...spots, ...below];
  return {
    spots: all,
    wires: [
      ...routed,
      ...waits.filter((wire) => wire.tone !== DERIVED && wire.tone !== NOTE),
      ...below.map((to) => ({ from: target, to, tone: NOTE, via: [] })),
    ],
    width: Math.max(laid.width, ...below.map((each) => each.x + each.r + MARGIN)),
    height: Math.max(...all.map((each) => each.y)) + FOOT,
  };
}
