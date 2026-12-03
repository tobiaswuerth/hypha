import { CLOSED, facts, goalOf, lane, tone } from './model.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Link} Link */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {{ r: number, drop: number }} Size */
/** @typedef {{ key: string, id: string, shape: string, tone: string, label: string, hint: string } & Size} Drawn */
/** @typedef {Drawn & { x: number, y: number }} Spot */
/** @typedef {{ from: Spot, to: Spot, tone: string }} Wire */
/** @typedef {{ spots: Spot[], wires: Wire[], width: number, height: number }} Chart */
/** @typedef {{ node: GraphNode, spot: Spot }} Placed */

export const START = 'start';
export const TARGET = 'target';
export const TASK = 'task';
export const NOTE = 'note';
export const FLOW = 'flow';
export const COLUMN = 230;
export const ROW = 120;
export const EDGE = 90;
export const NOTE_STEP = 46;
export const NOTE_DROP = 54;
export const MOST_LABEL_CHARS = 24;
export const HALF = 2;
/** @type {Size} */
export const ROUND = { r: 24, drop: 5 };
/** @type {Size} */
export const RING = { r: 30, drop: 50 };
/** @type {Size} */
export const DOT = { r: 13, drop: 5 };
/** @type {Size} */
export const BOX = { r: 0, drop: 13 };

/** @param {string} title */
export function brief(title) {
  return title.length > MOST_LABEL_CHARS ? `${title.slice(0, MOST_LABEL_CHARS - 1)}…` : title;
}

/** @param {string[]} lines */
function hinted(lines) {
  return lines.filter((line) => line !== '').join('\n');
}

/**
 * @param {string} one
 * @param {string} other
 */
function pair(one, other) {
  return `${one} ${other}`;
}

/**
 * @param {GraphNode[]} tasks
 * @param {Set<string>} blocking
 * @returns {Map<string, number>}
 */
export function columns(tasks, blocking) {
  const column = new Map(tasks.map((task) => [task.id, 1]));
  const at = (/** @type {GraphNode} */ task) => Number(column.get(task.id));
  for (let round = 1; round < tasks.length; round += 1) {
    for (const from of tasks) {
      for (const to of tasks.filter((task) => blocking.has(pair(from.id, task.id)))) {
        column.set(to.id, Math.min(tasks.length, Math.max(at(to), at(from) + 1)));
      }
    }
  }
  return column;
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @returns {GraphNode[]}
 */
export function tasksOf(snapshot, goal) {
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const parts = snapshot.links.filter((link) => link.relation === 'part_of');
  const parents = new Map(parts.map((link) => [link.source, link.target]));
  return snapshot.nodes
    .filter((node) => node.kind === 'task' && goalOf(node.id, parents, nodes) === goal.id)
    .sort((one, other) => one.createdSeq - other.createdSeq);
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {Record<string, Place>} places
 * @returns {Chart}
 */
export function chart(snapshot, goal, places) {
  const tasks = tasksOf(snapshot, goal);
  const blocks = snapshot.links.filter((link) => link.relation === 'blocks');
  const blocking = new Set(blocks.map((link) => pair(link.source, link.target)));
  const column = columns(tasks, blocking);
  const of = (/** @type {GraphNode} */ task) => Number(column.get(task.id));
  const beside = (/** @type {GraphNode} */ task) => tasks.filter((other) => of(other) === of(task));
  const last = Math.max(0, ...column.values()) + 1;
  const rows = Math.max(1, ...tasks.map((task) => beside(task).length));
  const middle = EDGE + ((rows - 1) * ROW) / HALF;
  const stuck = new Set(snapshot.blocked.map((one) => one.task));
  /**
   * @param {Drawn} drawn
   * @param {Place} usual
   * @returns {Spot}
   */
  const spot = (drawn, usual) => {
    const [x, y] = places[drawn.key] ?? usual;
    return { ...drawn, x, y };
  };
  const begin = spot(
    {
      key: `${START}:${goal.id}`,
      id: goal.id,
      ...ROUND,
      shape: START,
      tone: FLOW,
      label: 'Start',
      hint: hinted(['Where the project stands', goal.body === '' ? 'No starting point is written.' : goal.body]),
    },
    [EDGE, middle],
  );
  const end = spot(
    {
      key: goal.id,
      id: goal.id,
      ...RING,
      shape: TARGET,
      tone: tone(goal.status),
      label: brief(goal.title),
      hint: hinted([`${goal.id} · ${goal.status}`, goal.title, `met when: ${goal.criterion}`]),
    },
    [EDGE + last * COLUMN, middle],
  );
  /** @type {Placed[]} */
  const placed = tasks.map((task) => {
    const stack = beside(task);
    const row = stack.indexOf(task) - (stack.length - 1) / HALF;
    const said = facts(task, snapshot);
    const hint = hinted([`${task.id} · ${task.status}`, task.title, said, `done when: ${task.criterion}`]);
    const drawn = {
      ...BOX,
      key: task.id,
      id: task.id,
      shape: TASK,
      tone: lane(task, stuck),
      label: brief(task.title),
      hint,
    };
    return { node: task, spot: spot(drawn, [EDGE + of(task) * COLUMN, middle + row * ROW]) };
  });
  const notes = noted(snapshot, [...placed, { node: goal, spot: end }], places);
  const between = placed.flatMap((from) =>
    placed
      .filter((to) => blocking.has(pair(from.node.id, to.node.id)))
      .map((to) => ({ from: from.spot, to: to.spot, tone: CLOSED.includes(from.node.status) ? 'settled' : 'blocked' })),
  );
  const held = new Set(between.map((wire) => wire.to.key));
  const holds = new Set(between.map((wire) => wire.from.key));
  const first = placed.filter((each) => !held.has(each.spot.key));
  const final = placed.filter((each) => !holds.has(each.spot.key));
  const flow = [
    ...first.map((each) => ({ from: begin, to: each.spot, tone: FLOW })),
    ...final.map((each) => ({ from: each.spot, to: end, tone: FLOW })),
    ...(placed.length === 0 ? [{ from: begin, to: end, tone: FLOW }] : []),
  ];
  return {
    spots: [begin, ...placed.map((each) => each.spot), end, ...notes.map((wire) => wire.to)],
    wires: [...flow, ...between, ...notes],
    width: EDGE * HALF + last * COLUMN,
    height: EDGE * HALF + (rows - 1) * ROW + NOTE_DROP,
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {Placed[]} anchors
 * @param {Record<string, Place>} places
 * @returns {Wire[]}
 */
function noted(snapshot, anchors, places) {
  const tied = new Set(
    snapshot.links.flatMap((link) => [pair(link.source, link.target), pair(link.target, link.source)]),
  );
  const loose = snapshot.nodes.filter((node) => node.kind !== 'task' && node.kind !== 'goal');
  const anchor = (/** @type {GraphNode} */ node) => anchors.find((each) => tied.has(pair(node.id, each.node.id)));
  return anchors.flatMap((each) => {
    const around = loose.filter((node) => anchor(node) === each);
    return around.map((node, at) => {
      const [x, y] = places[node.id] ?? [
        each.spot.x + (at - (around.length - 1) / HALF) * NOTE_STEP,
        each.spot.y + NOTE_DROP,
      ];
      const hint = hinted([`${node.id} · ${node.kind} · ${node.status}`, node.title]);
      const label = node.kind.slice(0, 1).toUpperCase();
      return {
        from: each.spot,
        to: { ...DOT, key: node.id, id: node.id, shape: NOTE, tone: tone(node.status), x, y, label, hint },
        tone: NOTE,
      };
    });
  });
}
