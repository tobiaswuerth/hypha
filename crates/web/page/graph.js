import { CLOSED, facts, goalOf, lane, stateLabel, stateOf, tone } from './model.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Link} Link */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {{ r: number, drop: number }} Size */
/** @typedef {{ key: string, id: string, shape: string, tone: string, label: string, caption: string, hint: string, hue: number, badge: '' | 'working' | 'blocked' } & Size} Drawn */
/** @typedef {import('./model.js').Holder} Holder */
/** @typedef {Drawn & { x: number, y: number }} Spot */
/** @typedef {{ from: Spot, to: Spot, tone: string }} Wire */
/** @typedef {{ spots: Spot[], wires: Wire[], width: number, height: number }} Chart */
/** @typedef {{ node: GraphNode, spot: Spot }} Placed */
/** @typedef {{ from: string, to: string, via: string }} Lead */
/** @typedef {{ rows: GraphNode[][], offset: Map<string, number> }} Flow */

export const START = 'start';
export const TARGET = 'target';
export const TASK = 'task';
export const NOTE = 'note';
export const FLOW = 'flow';
export const DERIVED = 'derived';
export const COLUMN = 190;
export const ROW = 104;
export const EDGE = 90;
export const NOTE_STEP = 46;
export const NOTE_DROP = 54;
export const NOTE_LINE = 30;
export const TARGET_DROP = 80;
export const MOST_NOTES = 4;
/** @type {{ hue: number, badge: '' | 'working' | 'blocked' }} */
export const UNHELD = { hue: -1, badge: '' };
export const HEAD = 50;
export const FOOT = 70;
export const MOST_LABEL_CHARS = 24;
export const HALF = 2;
/** @type {Size} */
export const ROUND = { r: 24, drop: 5 };
/** @type {Size} */
export const RING = { r: 30, drop: 50 };
/** @type {Size} */
export const DOT = { r: 13, drop: 5 };
/** @type {Size} */
export const BOX = { r: 0, drop: 3 };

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

/** @param {number} width */
export function room(width) {
  return Math.max(HALF, Math.floor((width - EDGE * HALF - COLUMN / HALF) / COLUMN) + 1);
}

/**
 * @param {GraphNode[]} tasks
 * @param {Map<string, number>} column
 * @param {Set<string>} blocking
 * @param {number} across
 * @returns {Flow}
 */
export function flow(tasks, column, blocking, across) {
  /** @type {Map<string, number>} */
  const offset = new Map();
  /** @type {GraphNode[][]} */
  const rows = [];
  const mean = (/** @type {GraphNode} */ task) => {
    const xs = tasks
      .filter((from) => blocking.has(pair(from.id, task.id)) && offset.has(from.id))
      .map((from) => Number(offset.get(from.id)));
    return xs.length === 0 ? 0 : xs.reduce((sum, x) => sum + x, 0) / xs.length;
  };
  for (let layer = 1; layer <= Math.max(0, ...column.values()); layer += 1) {
    const sorted = tasks
      .filter((task) => column.get(task.id) === layer)
      .map((task) => ({ task, key: mean(task) }))
      .sort((one, other) => one.key - other.key || one.task.createdSeq - other.task.createdSeq)
      .map((each) => each.task);
    const count = Math.ceil(sorted.length / across);
    const per = Math.ceil(sorted.length / count);
    for (let at = 0; at < count; at += 1) {
      const row = sorted.slice(at * per, (at + 1) * per);
      const shift = count === 1 ? 0 : ((at % HALF === 0 ? -1 : 1) * COLUMN) / (HALF * HALF);
      for (const [index, task] of row.entries()) {
        offset.set(task.id, (index - (row.length - 1) / HALF) * COLUMN + shift);
      }
      rows.push(row);
    }
  }
  return { rows, offset };
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode[]} owners
 * @returns {Map<string, GraphNode[]>}
 */
function around(snapshot, owners) {
  const tied = new Set(
    snapshot.links.flatMap((link) => [pair(link.source, link.target), pair(link.target, link.source)]),
  );
  const loose = snapshot.nodes.filter((node) => node.kind !== 'task' && node.kind !== 'goal');
  const origin = originsOf(snapshot);
  const anchor = (/** @type {GraphNode} */ node) =>
    owners.find((each) => each.id === origin.get(node.id)) ?? owners.find((each) => tied.has(pair(node.id, each.id)));
  return new Map(owners.map((each) => [each.id, loose.filter((node) => anchor(node) === each)]));
}

/**
 * @param {Snapshot} snapshot
 * @returns {Map<string, string>}
 */
function originsOf(snapshot) {
  const derived = snapshot.links.filter((link) => link.relation === 'derived_from');
  return new Map(derived.map((link) => [link.source, link.target]));
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode[]} tasks
 * @param {Set<string>} notes
 * @returns {Lead[]}
 */
export function leads(snapshot, tasks, notes) {
  const ids = new Set(tasks.map((task) => task.id));
  const origin = originsOf(snapshot);
  return snapshot.links
    .filter((link) => link.relation === 'derived_from' && ids.has(link.source))
    .flatMap((link) => {
      const direct = ids.has(link.target);
      const from = String(direct ? link.target : origin.get(link.target));
      const heard = direct || notes.has(link.target);
      return heard && ids.has(from) && from !== link.source
        ? [{ from, to: link.source, via: direct ? '' : link.target }]
        : [];
    });
}

/**
 * @param {Map<string, GraphNode[]>} owned
 * @param {string} id
 * @returns {GraphNode[]}
 */
function owning(owned, id) {
  return /** @type {GraphNode[]} */ (owned.get(id));
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {Record<string, Place>} places
 * @param {number} across
 * @returns {Chart}
 */
export function chart(snapshot, goal, places, across) {
  const tasks = tasksOf(snapshot, goal);
  const blocks = snapshot.links.filter((link) => link.relation === 'blocks');
  const blocking = new Set(blocks.map((link) => pair(link.source, link.target)));
  const owned = around(snapshot, [...tasks, goal]);
  const notes = new Set([...owned.values()].flatMap((nodes) => nodes.map((node) => node.id)));
  const sources = leads(snapshot, tasks, notes);
  const leading = new Set([...blocking, ...sources.map((lead) => pair(lead.from, lead.to))]);
  const { rows, offset } = flow(tasks, columns(tasks, leading), leading, Math.max(HALF, across));
  const half = Math.max(0, ...[...offset.values()].map(Math.abs));
  const middle = EDGE + half;
  const extra = (/** @type {GraphNode[]} */ row) =>
    Math.max(0, ...row.map((task) => Math.ceil(owning(owned, task.id).length / MOST_NOTES) - 1)) * NOTE_LINE;
  const down = rows.reduce(
    (ys, row) => {
      ys.push(Number(ys.at(-1)) + ROW + extra(row));
      return ys;
    },
    [HEAD + ROW],
  );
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
      caption: '',
      ...UNHELD,
      hint: hinted(['Where the project stands', goal.body === '' ? 'No starting point is written.' : goal.body]),
    },
    [middle, HEAD],
  );
  const end = spot(
    {
      key: goal.id,
      id: goal.id,
      ...RING,
      shape: TARGET,
      tone: tone(goal.status),
      label: brief(goal.title),
      caption: '',
      ...UNHELD,
      hint: hinted([`${goal.id} · ${goal.status}`, goal.title, `met when: ${goal.criterion}`]),
    },
    [middle, Number(down.at(-1))],
  );
  /** @type {Placed[]} */
  const placed = rows.flatMap((row, at) =>
    row.map((task) => {
      const state = stateOf(snapshot, task);
      const said = facts(task, snapshot);
      const hint = hinted([
        `${task.id} · ${task.status}`,
        task.title,
        stateLabel(state),
        said,
        `done when: ${task.criterion}`,
      ]);
      const drawn = {
        ...BOX,
        key: task.id,
        id: task.id,
        shape: TASK,
        tone: lane(state),
        label: brief(task.title),
        caption: stateLabel(state, 1),
        hint,
        ...UNHELD,
      };
      return { node: task, spot: spot(drawn, [middle + Number(offset.get(task.id)), Number(down.at(at))]) };
    }),
  );
  const hung = noted(owned, [...placed, { node: goal, spot: end }], places);
  const between = placed.flatMap((from) =>
    placed
      .filter((to) => blocking.has(pair(from.node.id, to.node.id)))
      .map((to) => ({ from: from.spot, to: to.spot, tone: CLOSED.includes(from.node.status) ? 'settled' : 'waiting' })),
  );
  const standing = new Map(
    [...placed.map((each) => each.spot), ...hung.map((wire) => wire.to)].map((each) => [each.key, each]),
  );
  const stands = (/** @type {string} */ key) => /** @type {Spot} */ (standing.get(key));
  const derived = sources.map((lead) => ({
    from: stands(lead.via === '' ? lead.from : lead.via),
    to: stands(lead.to),
    tone: DERIVED,
  }));
  const held = new Set([...between.map((wire) => wire.to.key), ...sources.map((lead) => lead.to)]);
  const finished = (/** @type {Placed} */ each) => each.node.status === 'done';
  const followed = new Set(sources.filter((lead) => finished(placedBy(placed, lead.to))).map((lead) => lead.from));
  const first = placed.filter((each) => !held.has(each.spot.key));
  const reached = goal.status === 'met';
  const ends = reached ? placed.filter((each) => finished(each) && !followed.has(each.spot.key)) : [];
  const through = [
    ...first.map((each) => ({ from: begin, to: each.spot, tone: FLOW })),
    ...ends.map((each) => ({ from: each.spot, to: end, tone: FLOW })),
    ...(placed.length === 0 && reached ? [{ from: begin, to: end, tone: FLOW }] : []),
  ];
  const spots = [begin, ...placed.map((each) => each.spot), end, ...hung.map((wire) => wire.to)];
  return {
    spots,
    wires: [...through, ...between, ...derived, ...hung],
    width: EDGE * HALF + half * HALF,
    height: Math.max(...spots.map((each) => each.y)) + FOOT,
  };
}

/**
 * @param {Spot[]} spots
 * @param {Map<string, Holder>} held
 * @returns {Spot[]}
 */
export function marked(spots, held) {
  return spots.map((spot) => {
    const holder = spot.shape === TASK ? held.get(spot.id) : undefined;
    const hint = holder === undefined ? '' : hinted([spot.hint, `held by ${holder.by}: ${holder.state}`]);
    return holder === undefined ? spot : { ...spot, hue: holder.hue, badge: holder.state, hint };
  });
}

/**
 * @param {Placed[]} placed
 * @param {string} id
 * @returns {Placed}
 */
function placedBy(placed, id) {
  return /** @type {Placed} */ (placed.find((each) => each.node.id === id));
}

/**
 * @param {Map<string, GraphNode[]>} owned
 * @param {Placed[]} anchors
 * @param {Record<string, Place>} places
 * @returns {Wire[]}
 */
function noted(owned, anchors, places) {
  return anchors.flatMap((each) => {
    const hanging = owning(owned, each.node.id);
    const drop = each.spot.shape === TARGET ? TARGET_DROP : NOTE_DROP;
    return hanging.map((node, at) => {
      const line = Math.floor(at / MOST_NOTES);
      const count = Math.min(MOST_NOTES, hanging.length - line * MOST_NOTES);
      const [x, y] = places[node.id] ?? [
        each.spot.x + ((at % MOST_NOTES) - (count - 1) / HALF) * NOTE_STEP,
        each.spot.y + drop + line * NOTE_LINE,
      ];
      const hint = hinted([`${node.id} · ${node.kind} · ${node.status}`, node.title]);
      const label = node.kind.slice(0, 1).toUpperCase();
      return {
        from: each.spot,
        to: {
          ...DOT,
          key: node.id,
          id: node.id,
          shape: NOTE,
          tone: tone(node.status),
          x,
          y,
          label,
          caption: '',
          hint,
          ...UNHELD,
        },
        tone: NOTE,
      };
    });
  });
}
