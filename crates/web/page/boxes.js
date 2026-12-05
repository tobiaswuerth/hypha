import { chipOf } from './figures.js';

/** @typedef {import('./types.js').Flow} Flow */
/** @typedef {import('./types.js').FlowNode} FlowNode */
/** @typedef {import('./types.js').FlowEdge} FlowEdge */
/** @typedef {import('./types.js').Bound} Bound */
/** @typedef {[number, number]} Point */
/** @typedef {{ owner: string, bound: Bound, text: string, title: string, x: number, y: number, width: number, height: number }} Seat */
/** @typedef {{ id: string, kind: string, label: string, detail: string[], x: number, y: number, width: number, height: number, seats: Seat[], stats: { x: number, y: number, width: number, height: number } | null }} Box */

const LEFTS = { state: 90, role: 540, effect: 990, action: 1260 };
const WIDTHS = { state: 250, role: 220, effect: 200, action: 76, rest: 190 };
/** @type {('state' | 'role' | 'effect' | 'action')[]} */
const COLUMNS = ['state', 'role', 'effect', 'action'];
const FEEDS = { role: 'state', effect: 'role', action: 'role' };
const TOP = 40;
const GAP = 28;
const HEAD = 26;
const PAD = 8;
const CHIP_HEIGHT = 18;
const CHIP_GAP = 4;
const CHIP_CHAR = 6.4;
const CHIP_PAD = 14;
const STATS_HEIGHT = 44;
const ACTION_HEIGHT = 26;
const REST_STEP = 230;
const REST_DROP = 110;
const HALF = 0.5;

/**
 * @param {number} value
 * @returns {number}
 */
function round(value) {
  return Math.round(value * 10) / 10;
}

/**
 * @param {Bound} bound
 * @param {string} owner
 * @param {number} x
 * @param {number} y
 * @returns {Seat}
 */
function seatOf(bound, owner, x, y) {
  const chip = chipOf(bound);
  return {
    owner,
    bound,
    text: chip.text,
    title: chip.title,
    x,
    y,
    width: Math.round(chip.text.length * CHIP_CHAR + CHIP_PAD),
    height: CHIP_HEIGHT,
  };
}

/**
 * @param {FlowNode} node
 * @returns {Box}
 */
function sized(node) {
  const width = WIDTHS[node.kind];
  const inner = width - PAD * 2;
  /** @type {Seat[]} */
  const seats = [];
  let [across, down] = [0, HEAD];
  for (const bound of node.limits) {
    const seat = seatOf(bound, node.id, across, down);
    if (across > 0 && across + seat.width > inner) {
      [across, down] = [0, down + CHIP_HEIGHT + CHIP_GAP];
      seat.x = across;
      seat.y = down;
    }
    seats.push(seat);
    across += seat.width + CHIP_GAP;
  }
  const rows = node.limits.length > 0 ? down + CHIP_HEIGHT + CHIP_GAP : HEAD;
  const isRole = node.kind === 'role';
  const height = node.kind === 'action' ? ACTION_HEIGHT : rows + PAD + (isRole ? STATS_HEIGHT : 0);
  const stats = isRole ? { x: PAD, y: rows, width: inner, height: STATS_HEIGHT } : null;
  return {
    id: node.id,
    kind: node.kind,
    label: node.label,
    detail: node.detail,
    x: 0,
    y: 0,
    width,
    height,
    seats,
    stats,
  };
}

/**
 * @param {Box} box
 * @param {number} x
 * @param {number} y
 */
function settle(box, x, y) {
  Object.assign(box, { x, y });
  for (const seat of box.seats) {
    seat.x += x + PAD;
    seat.y += y;
  }
  if (box.stats !== null) {
    box.stats = { ...box.stats, x: box.stats.x + x, y: box.stats.y + y };
  }
}

/**
 * @param {Box[]} column
 * @param {Map<string, number>} wanted
 * @param {number} left
 */
function stack(column, wanted, left) {
  const ordered = column
    .map((box, at) => ({ box, at, centre: /** @type {number} */ (wanted.get(box.id)) }))
    .sort((one, other) => one.centre - other.centre || one.at - other.at);
  let floor = TOP;
  for (const { box, centre } of ordered) {
    const top = Math.max(floor, centre - box.height * HALF);
    settle(box, left, top);
    floor = top + box.height + GAP;
  }
}

/**
 * @param {Box} box
 * @param {Map<string, Box>} boxes
 * @param {FlowEdge[]} edges
 * @returns {number}
 */
function barycentre(box, boxes, edges) {
  const feeder = FEEDS[/** @type {keyof typeof FEEDS} */ (box.kind)];
  const near = edges
    .filter((edge) => edge.from === box.id || edge.to === box.id)
    .map((edge) => (edge.from === box.id ? edge.to : edge.from))
    .map((id) => /** @type {Box} */ (boxes.get(id)))
    .filter((one) => one.kind === feeder && one.y > 0);
  const total = near.reduce((sum, one) => sum + one.y + one.height * HALF, 0);
  return near.length === 0 ? 0 : total / near.length;
}

/**
 * @param {Flow} flow
 * @returns {{ boxes: Box[], byId: Map<string, Box> }}
 */
function placed(flow) {
  const boxes = flow.nodes.map(sized);
  const byId = new Map(boxes.map((one) => [one.id, one]));
  for (const kind of COLUMNS) {
    const column = boxes.filter((one) => one.kind === kind);
    const wanted = new Map(column.map((one) => [one.id, barycentre(one, byId, flow.edges)]));
    stack(column, wanted, LEFTS[kind]);
  }
  const bottom = Math.max(...boxes.filter((one) => one.kind !== 'rest').map((one) => one.y + one.height));
  for (const [at, one] of boxes.filter((each) => each.kind === 'rest').entries()) {
    settle(one, LEFTS.state + at * REST_STEP, bottom + REST_DROP);
  }
  return { boxes, byId };
}

export { HALF, HEAD, PAD, placed, REST_DROP, round, seatOf };
