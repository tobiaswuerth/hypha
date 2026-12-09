import { CLOSED, facts, lane, stateLabel, stateOf, tone } from './model.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Holder} Holder */
/** @typedef {{ r: number, drop: number, tall: number }} Size */
/** @typedef {{ key: string, id: string, shape: string, tone: string, label: string, caption: string, hint: string, hue: number, badge: '' | 'working' | 'blocked', members: string[], tally: [string, number][] } & Size} Drawn */
/** @typedef {Drawn & { x: number, y: number }} Spot */
/** @typedef {{ key: string, id: string, tone: string, label: string, caption: string, hint: string }} Header */
/** @typedef {import('./notes.js').Item} Item */

export const TASK = 'task';
export const NOTE = 'note';
export const ARROW = 7;
export const GROUP = 'group';
export const EMPTY = 'empty';
export const FOLD = 'fold';
export const DERIVED = 'derived';
export const MOST_LABEL_CHARS = 24;
export const MOST_HINTED = 10;
/** @type {{ hue: number, badge: '' | 'working' | 'blocked' }} */
export const UNHELD = { hue: -1, badge: '' };
/** @type {{ members: string[], tally: [string, number][] }} */
export const LONE = { members: [], tally: [] };
/** @type {Size} */
export const DOT = { r: 13, drop: 5, tall: 13 };
/** @type {Size} */
export const PILE = { r: 17, drop: 5, tall: 17 };
/** @type {Size} */
export const BOX = { r: 0, drop: 3, tall: 30 };
/** @type {Size} */
export const LINE = { r: 0, drop: 4, tall: 12 };

export const MOST_LABEL_PX = 150;
const LABEL_PX = 12;
const CUT = '…';
const PLAIN_EM = 0.55;
const CAPTION_PX = 190;
const LANE_ORDER = ['working', 'stuck', 'waiting', 'review', 'ready', 'later', 'done', 'dropped'];
/** @type {[RegExp, number][]} */
const WIDTHS = [
  [/[⺀-￿\u{1F000}-\u{1FFFF}]/u, 1],
  [/[MW@%mw…]/u, 0.9],
  [/[A-Z]/u, 0.68],
  [/\d/u, 0.58],
  [/[ijlI!|.,:;'`ftr ]/u, 0.3],
];

/** @param {string} text */
export function widthOf(text) {
  const em = (/** @type {string} */ char) => WIDTHS.find(([pattern]) => pattern.test(char))?.[1] ?? PLAIN_EM;
  return [...text].reduce((sum, char) => sum + LABEL_PX * em(char), 0);
}

/**
 * @param {string[]} kept
 * @param {number} most
 */
function cut(kept, most) {
  let left = kept;
  while (left.length > 0 && widthOf(`${left.join('')}${CUT}`) > most) {
    left = left.slice(0, -1);
  }
  return `${left.join('')}${CUT}`;
}

/**
 * @param {string} title
 * @param {number} most
 */
export function fitted(title, most) {
  return widthOf(title) <= most ? title : cut([...title], most);
}

/** @param {string} title */
export function brief(title) {
  const chars = [...title];
  return chars.length <= MOST_LABEL_CHARS && widthOf(title) <= MOST_LABEL_PX
    ? title
    : cut(chars.slice(0, MOST_LABEL_CHARS - 1), MOST_LABEL_PX);
}

/** @param {string[]} lines */
export function hinted(lines) {
  return lines.filter((line) => line !== '').join('\n');
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} task
 */
export function taskDrawn(snapshot, task) {
  const state = stateOf(snapshot, task);
  const hint = hinted([
    `${task.id} · ${task.status}`,
    task.title,
    stateLabel(state),
    facts(task, snapshot),
    `done when: ${task.criterion}`,
  ]);
  return {
    ...BOX,
    key: task.id,
    id: task.id,
    shape: TASK,
    tone: lane(state),
    label: brief(task.title),
    caption: stateLabel(state, 1),
    hint,
    ...UNHELD,
    ...LONE,
  };
}

/**
 * @param {GraphNode} goal
 * @param {boolean} live
 */
function groupTone(goal, live) {
  if (CLOSED.includes(goal.status)) {
    return tone(goal.status);
  }
  return live ? 'working' : 'ready';
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {GraphNode[]} tasks
 * @returns {Header}
 */
export function goalDrawn(snapshot, goal, tasks) {
  const names = tasks.map((task) => stateOf(snapshot, task).name);
  const counts = [...Map.groupBy(names, (name) => name)].map(([name, same]) => `${same.length} ${name}`);
  const held =
    tasks.length === 0
      ? 'no tasks yet'
      : `${tasks.length} ${tasks.length === 1 ? 'task' : 'tasks'}: ${counts.join(', ')}`;
  return {
    key: `${GROUP}:${goal.id}`,
    id: goal.id,
    tone: groupTone(goal, names.includes('running')),
    label: goal.title,
    caption: `${goal.id} · ${goal.status}`,
    hint: hinted([
      `${goal.id} · ${goal.status}`,
      goal.title,
      held,
      `met when: ${goal.criterion}`,
      goal.body === '' ? 'No starting point is written.' : `start: ${goal.body}`,
    ]),
  };
}

/** @param {GraphNode} goal */
export function emptyDrawn(goal) {
  return {
    ...LINE,
    key: `${EMPTY}:${goal.id}`,
    id: goal.id,
    shape: EMPTY,
    tone: 'later',
    label: 'no tasks yet',
    caption: '',
    hint: hinted([`${goal.id} · ${goal.status}`, goal.title, 'no tasks yet: a planner adds them']),
    ...UNHELD,
    ...LONE,
  };
}

/** @param {Item} item */
export function noteDrawn(item) {
  const [first] = item.nodes;
  const note = /** @type {GraphNode} */ (first);
  const piled = item.nodes.length > 1;
  const plain = (/** @type {GraphNode} */ one) => `${one.id} · ${one.kind} · ${one.status}`;
  const lines = piled
    ? item.nodes.slice(0, MOST_HINTED).map((one) => `${plain(one)}: ${one.title}`)
    : [plain(note), note.title];
  const more = item.nodes.length - MOST_HINTED;
  const letter = note.kind.slice(0, 1).toUpperCase();
  const lively = item.nodes.find((one) => tone(one.status) === 'ready');
  return {
    ...(piled ? PILE : DOT),
    key: item.key,
    id: note.id,
    shape: NOTE,
    tone: tone((lively ?? note).status),
    label: piled ? `${letter}×${item.nodes.length}` : letter,
    caption: '',
    hint: hinted(more > 0 ? [...lines, `and ${more} more`] : lines),
    ...UNHELD,
    ...LONE,
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {GraphNode[]} tasks
 * @returns {Drawn}
 */
export function foldDrawn(snapshot, goal, tasks) {
  const head = goalDrawn(snapshot, goal, tasks);
  const states = tasks.map((task) => stateOf(snapshot, task));
  const lanes = Map.groupBy(states, (state) => lane(state));
  const names = [...Map.groupBy(states, (state) => state.name)].map(([name, same]) => `${same.length} ${name}`);
  return {
    ...BOX,
    key: `${FOLD}:${goal.id}`,
    id: goal.id,
    shape: FOLD,
    tone: head.tone,
    label: brief(goal.title),
    caption: fitted(names.join(' · '), CAPTION_PX),
    hint: hinted([head.hint, 'folded: click it or press Enter to unfold']),
    ...UNHELD,
    members: tasks.map((task) => task.id),
    tally: LANE_ORDER.flatMap((name) => {
      const count = lanes.get(name)?.length ?? 0;
      return count === 0 ? [] : [/** @type {[string, number]} */ ([name, count])];
    }),
  };
}

/**
 * @param {Spot[]} spots
 * @param {Map<string, Holder>} held
 * @returns {Spot[]}
 */
export function marked(spots, held) {
  return spots.map((spot) => {
    const holder = [spot.id, ...spot.members].map((id) => held.get(id)).find((one) => one !== undefined);
    const hint = holder === undefined ? '' : hinted([spot.hint, `held by ${holder.by}: ${holder.state}`]);
    return holder === undefined ? spot : { ...spot, hue: holder.hue, badge: holder.state, hint };
  });
}
