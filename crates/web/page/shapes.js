import { CLOSED, facts, lane, stateLabel, stateOf, tone } from './model.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Holder} Holder */
/** @typedef {{ r: number, drop: number, tall: number }} Size */
/** @typedef {{ key: string, id: string, shape: string, tone: string, label: string, caption: string, hint: string, hue: number, badge: '' | 'working' | 'blocked' } & Size} Drawn */
/** @typedef {Drawn & { x: number, y: number }} Spot */
/** @typedef {import('./notes.js').Item} Item */

export const START = 'start';
export const TARGET = 'target';
export const TASK = 'task';
export const NOTE = 'note';
export const GROUP = 'group';
export const AWAY = 'away';
export const FLOW = 'flow';
export const DERIVED = 'derived';
export const MOST_LABEL_CHARS = 24;
export const MOST_HINTED = 10;
/** @type {{ hue: number, badge: '' | 'working' | 'blocked' }} */
export const UNHELD = { hue: -1, badge: '' };
/** @type {Size} */
export const ROUND = { r: 24, drop: 5, tall: 24 };
/** @type {Size} */
export const RING = { r: 30, drop: 50, tall: 30 };
/** @type {Size} */
export const DOT = { r: 13, drop: 5, tall: 13 };
/** @type {Size} */
export const PILE = { r: 17, drop: 5, tall: 17 };
/** @type {Size} */
export const BOX = { r: 0, drop: 3, tall: 30 };
/** @type {Size} */
export const SMALL = { r: 0, drop: 0, tall: 20 };

export const MOST_LABEL_PX = 150;
const LABEL_PX = 12;
const CUT = '…';
const PLAIN_EM = 0.55;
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

/** @param {string} title */
export function brief(title) {
  const chars = [...title];
  if (chars.length <= MOST_LABEL_CHARS && widthOf(title) <= MOST_LABEL_PX) {
    return title;
  }
  let kept = chars.slice(0, MOST_LABEL_CHARS - 1);
  while (widthOf(`${kept.join('')}${CUT}`) > MOST_LABEL_PX) {
    kept = kept.slice(0, -1);
  }
  return `${kept.join('')}${CUT}`;
}

/** @param {string[]} lines */
export function hinted(lines) {
  return lines.filter((line) => line !== '').join('\n');
}

/** @param {GraphNode} goal */
export function begin(goal) {
  return {
    key: `${START}:${goal.id}`,
    id: goal.id,
    ...ROUND,
    shape: START,
    tone: FLOW,
    label: 'Start',
    caption: '',
    ...UNHELD,
    hint: hinted(['Where the project stands', goal.body === '' ? 'No starting point is written.' : goal.body]),
  };
}

/** @param {GraphNode} goal */
export function end(goal) {
  return {
    key: goal.id,
    id: goal.id,
    ...RING,
    shape: TARGET,
    tone: tone(goal.status),
    label: brief(goal.title),
    caption: '',
    ...UNHELD,
    hint: hinted([`${goal.id} · ${goal.status}`, goal.title, `met when: ${goal.criterion}`]),
  };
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
  };
}

/**
 * @param {GraphNode} goal
 * @param {boolean} live
 */
function groupTone(goal, live) {
  if (CLOSED.includes(goal.status)) {
    return 'done';
  }
  return live ? 'working' : 'ready';
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} goal
 * @param {GraphNode[]} tasks
 */
export function groupDrawn(snapshot, goal, tasks) {
  const names = tasks.map((task) => stateOf(snapshot, task).name);
  const counts = [...Map.groupBy(names, (name) => name)].map(([name, same]) => `${same.length} ${name}`);
  const live = names.includes('running');
  const caption =
    tasks.length === 0
      ? 'no tasks yet'
      : `${tasks.length} ${tasks.length === 1 ? 'task' : 'tasks'}: ${counts.join(', ')}`;
  return {
    ...BOX,
    key: `${GROUP}:${goal.id}`,
    id: goal.id,
    shape: GROUP,
    tone: groupTone(goal, live),
    label: brief(goal.title),
    caption,
    hint: hinted([
      `${goal.id} · ${goal.status}`,
      goal.title,
      caption,
      `met when: ${goal.criterion}`,
      'Click to open its map',
    ]),
    ...UNHELD,
  };
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} task
 */
export function awayDrawn(snapshot, task) {
  const state = stateOf(snapshot, task);
  return {
    ...SMALL,
    key: `${AWAY}:${task.id}`,
    id: task.id,
    shape: AWAY,
    tone: lane(state),
    label: '',
    caption: stateLabel(state, 1),
    hint: hinted([`${task.id} · ${task.status}`, task.title, stateLabel(state), 'Click to open its map']),
    ...UNHELD,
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
