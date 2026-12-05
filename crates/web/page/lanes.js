import { HALF, placed, REST_DROP, round, seatOf } from './boxes.js';

/** @typedef {import('./types.js').Flow} Flow */
/** @typedef {import('./types.js').FlowEdge} FlowEdge */
/** @typedef {import('./types.js').Bound} Bound */
/** @typedef {import('./types.js').Transition} Transition */
/** @typedef {[number, number]} Point */
/** @typedef {{ id: string, from: string, to: string, kind: string, order: number, label: string, title: string, d: string, points: Point[], mid: Point, tag: Point, seats: Seat[] }} Wire */
/** @typedef {{ id: string, from: string, to: string, count: number, gap: number, width: number, d: string, points: Point[], mid: Point }} Arc */
/** @typedef {{ boxes: Box[], wires: Wire[], view: [number, number, number, number] }} Laid */
/** @typedef {import('./boxes.js').Box} Box */
/** @typedef {import('./boxes.js').Seat} Seat */

const LANE_STEP = 9;
const LANE_BASE = 18;
const RETURN_ARM = 70;
const LOOP_ARM = 46;
const LOOP_STEP = 9;
const LABEL_CHARS = 30;
const MARGIN = 28;
const CHAIN_NEXT = 1;
const TAG_AT = 0.14;
const ARC_BASE = 36;
const ARC_SLOPE = 0.32;
const ARC_BACK = 16;
const SELF_REACH = 44;
const SELF_RISE = 15;
const WIDE_MOST = 7;
const WIDE_BASE = 1.2;
const SEAT_DROP = 8;
const SEAT_STEP = 20;
const SEAT_BESIDE = 6;
const SEAT_NEAR = 0.18;
const SEAT_ABOVE = 0.9;
const TOKENS = new Set(['otherwise', 'may call']);
const ARC_MOST = 170;

/**
 * @param {Point[]} points
 * @param {number} at
 * @returns {Point}
 */
function pointAt(points, at) {
  /**
   * @param {Point} before
   * @param {Point} next
   * @returns {Point}
   */
  const between = (before, next) => [before[0] + (next[0] - before[0]) * at, before[1] + (next[1] - before[1]) * at];
  /**
   * @param {Point[]} level
   * @returns {Point}
   */
  const reduced = (level) =>
    level.length === 1
      ? /** @type {Point} */ (level[0])
      : reduced(level.slice(1).map((next, index) => between(/** @type {Point} */ (level[index]), next)));
  return reduced(points);
}

/** @param {Point[]} points */
function pathOf(points) {
  const [start, ...rest] = points.map(([x, y]) => `${round(x)} ${round(y)}`);
  return `M${start} C${rest.join(' ')}`;
}

/** @param {Box} box */
const rightOf = (box) => /** @type {Point} */ ([box.x + box.width, box.y + box.height * HALF]);
/** @param {Box} box */
const leftOf = (box) => /** @type {Point} */ ([box.x, box.y + box.height * HALF]);
/** @param {Box} box */
const topOf = (box) => /** @type {Point} */ ([box.x + box.width * HALF, box.y]);
/** @param {Box} box */
const bottomOf = (box) => /** @type {Point} */ ([box.x + box.width * HALF, box.y + box.height]);

/**
 * @param {Point} from
 * @param {Point} to
 * @returns {Point[]}
 */
function acrossTo(from, to) {
  const half = (to[0] - from[0]) * HALF;
  return [from, [from[0] + half, from[1]], [to[0] - half, to[1]], to];
}

/**
 * @param {Point} from
 * @param {Point} to
 * @returns {Point[]}
 */
function downTo(from, to) {
  const half = (to[1] - from[1]) * HALF;
  return [from, [from[0], from[1] + half], [to[0], to[1] - half], to];
}

/**
 * @param {FlowEdge} edge
 * @param {Box} from
 * @param {Box} to
 * @returns {'rest' | 'return' | 'calls' | 'writes' | 'order' | 'otherwise' | 'gate'}
 */
function kindOf(edge, from, to) {
  if (to.kind === 'rest') {
    return 'rest';
  }
  if (from.kind === 'effect') {
    return 'return';
  }
  if (from.kind === 'role') {
    return to.kind === 'action' ? 'calls' : 'writes';
  }
  if (to.kind === 'role') {
    return 'order';
  }
  return to.kind === 'state' && edge.label.startsWith('otherwise') ? 'otherwise' : 'gate';
}

/**
 * @param {string} label
 * @returns {string}
 */
function shortened(label) {
  if (TOKENS.has(label)) {
    return '';
  }
  return label.length <= LABEL_CHARS ? label : `${label.slice(0, LABEL_CHARS - 1)}…`;
}

/**
 * @param {Box} from
 * @param {Box} to
 * @param {number} gap
 * @returns {Point[]}
 */
function beside(from, to, gap) {
  const [start, end] = [leftOf(from), leftOf(to)];
  const arm = start[0] - LOOP_ARM - LOOP_STEP * gap;
  return [start, [arm, start[1]], [arm, end[1]], end];
}

/**
 * @param {Box} state
 * @param {Box} rest
 * @param {number} at
 * @returns {Point[]}
 */
function under(state, rest, at) {
  const [start, end] = [leftOf(state), topOf(rest)];
  const arm = start[0] - LOOP_ARM - LOOP_STEP * at;
  return [start, [arm, start[1]], [end[0], end[1] - REST_DROP * HALF], end];
}

/**
 * @param {Box} effect
 * @param {Box} state
 * @param {{ lane: number, start: number, end: number }} place
 * @param {number} top
 * @returns {Point[]}
 */
function backTo(effect, state, place, top) {
  const lane = top - LANE_BASE - place.lane * LANE_STEP;
  const x = effect.x + effect.width * place.start;
  const y = state.y + state.height * place.end;
  return [
    [x, effect.y],
    [x, lane],
    [state.x - RETURN_ARM, y],
    [state.x, y],
  ];
}

/**
 * @param {Box[]} boxes
 * @param {FlowEdge[]} edges
 */
function backPlaces(boxes, edges) {
  const kinds = new Map(boxes.map((one) => [one.id, one.kind]));
  const backs = edges.filter((edge) => kinds.get(edge.from) === 'effect' && kinds.get(edge.to) === 'state');
  const places = new Map();
  for (const [lane, edge] of backs.entries()) {
    const sameEffect = backs.filter((one) => one.from === edge.from);
    const sameState = backs.filter((one) => one.to === edge.to);
    places.set(edge, {
      lane,
      start: (sameEffect.indexOf(edge) + 1) / (sameEffect.length + 1),
      end: (sameState.indexOf(edge) + 1) / (sameState.length + 1),
    });
  }
  return places;
}

/**
 * @param {Point[]} points
 * @param {string} owner
 * @param {Bound[]} limits
 * @param {[number, string]} place
 * @returns {Seat[]}
 */
function seatsOn(points, owner, limits, place) {
  const [at, side] = place;
  const [x, y] = pointAt(points, at);
  return limits.map((bound, row) => {
    const seat = seatOf(bound, owner, 0, y + SEAT_DROP + row * SEAT_STEP);
    const left = { left: x - seat.width - SEAT_BESIDE, right: x + SEAT_BESIDE, centre: x - seat.width * HALF };
    seat.x = Math.round(left[/** @type {keyof typeof left} */ (side)]);
    return seat;
  });
}

/**
 * @param {string} kind
 * @param {Box} to
 * @returns {[number, string]}
 */
function seating(kind, to) {
  const seatings = {
    return: /** @type {[number, string]} */ ([1, 'left']),
    rest: /** @type {[number, string]} */ ([SEAT_ABOVE, 'right']),
    gate: /** @type {[number, string]} */ (to.kind === 'state' ? [HALF, 'left'] : [SEAT_NEAR, 'right']),
  };
  return seatings[/** @type {keyof typeof seatings} */ (kind)] ?? [HALF, 'centre'];
}

/**
 * @param {Box[]} boxes
 * @param {Wire[]} wires
 * @returns {[number, number, number, number]}
 */
function viewOf(boxes, wires) {
  /** @type {Point[]} */
  const corners = [
    ...boxes.flatMap(
      (one) =>
        /** @type {Point[]} */ ([
          [one.x, one.y],
          [one.x + one.width, one.y + one.height],
        ]),
    ),
    ...wires.flatMap((one) => one.points),
    ...wires.flatMap((one) =>
      one.seats.flatMap(
        (seat) =>
          /** @type {Point[]} */ ([
            [seat.x, seat.y],
            [seat.x + seat.width, seat.y + seat.height],
          ]),
      ),
    ),
  ];
  const xs = corners.map(([x]) => x);
  const ys = corners.map(([, y]) => y);
  const [left, top] = [Math.min(...xs) - MARGIN, Math.min(...ys) - MARGIN];
  return [round(left), round(top), round(Math.max(...xs) + MARGIN - left), round(Math.max(...ys) + MARGIN - top)];
}

/**
 * @param {Flow} flow
 * @returns {Laid}
 */
function lay(flow) {
  if (flow.nodes.length === 0) {
    return { boxes: [], wires: [], view: [0, 0, MARGIN * 2, MARGIN * 2] };
  }
  const { boxes, byId } = placed(flow);
  const top = Math.min(...boxes.map((one) => one.y));
  const places = backPlaces(boxes, flow.edges);
  const states = boxes.filter((one) => one.kind === 'state');
  const rests = boxes.filter((one) => one.kind === 'rest');
  const wires = flow.edges.map((edge) => {
    const [from, to] = [/** @type {Box} */ (byId.get(edge.from)), /** @type {Box} */ (byId.get(edge.to))];
    const kind = kindOf(edge, from, to);
    const gap = Math.abs(states.indexOf(from) - states.indexOf(to));
    const chained = () => (gap === CHAIN_NEXT ? downTo(bottomOf(from), topOf(to)) : beside(from, to, gap));
    const points = {
      return: () => backTo(from, to, places.get(edge), top),
      rest: () => (from.kind === 'state' ? under(from, to, rests.indexOf(to)) : downTo(bottomOf(from), topOf(to))),
      otherwise: chained,
      gate: () => (to.kind === 'state' ? chained() : acrossTo(rightOf(from), leftOf(to))),
      order: () => acrossTo(rightOf(from), leftOf(to)),
      writes: () => acrossTo(rightOf(from), leftOf(to)),
      calls: () => acrossTo(rightOf(from), leftOf(to)),
    }[kind]();
    const id = `${edge.from}>${edge.to}`;
    return {
      id,
      from: edge.from,
      to: edge.to,
      kind,
      order: edge.order,
      label: shortened(edge.label),
      title: edge.label,
      d: pathOf(points),
      points,
      mid: pointAt(points, HALF),
      tag: pointAt(points, TAG_AT),
      seats: seatsOn(points, id, edge.limits, seating(kind, to)),
    };
  });
  return { boxes, wires, view: viewOf(boxes, wires) };
}

/**
 * @param {Laid} laid
 * @param {Transition[]} seen
 * @returns {Arc[]}
 */
function follows(laid, seen) {
  const roles = new Map(laid.boxes.filter((one) => one.kind === 'role').map((one) => [one.id, one]));
  const known = seen.filter((one) => roles.has(`role:${one.from}`) && roles.has(`role:${one.to}`));
  const heaviest = Math.max(...known.map((one) => one.count));
  return known.map((one) => {
    const [from, to] = [
      /** @type {Box} */ (roles.get(`role:${one.from}`)),
      /** @type {Box} */ (roles.get(`role:${one.to}`)),
    ];
    const edge = from.x + from.width;
    const [ya, yb] = [from.y + from.height * HALF, to.y + to.height * HALF];
    const up = yb < ya;
    const reach = Math.min(ARC_BASE + ARC_SLOPE * Math.abs(yb - ya) + (up ? ARC_BACK : 0), ARC_MOST);
    /** @type {Point[]} */
    const points =
      from === to
        ? [
            [edge, ya - SELF_RISE],
            [edge + SELF_REACH, ya - SELF_RISE * 2],
            [edge + SELF_REACH, ya + SELF_RISE * 2],
            [edge, ya + SELF_RISE],
          ]
        : [
            [edge, ya + (up ? -SELF_RISE : SELF_RISE)],
            [edge + reach, ya],
            [edge + reach, yb],
            [edge, yb + (up ? SELF_RISE : -SELF_RISE)],
          ];
    return {
      id: `${one.from}>${one.to}`,
      from: one.from,
      to: one.to,
      count: one.count,
      gap: one.meanGapSeconds,
      width: round(WIDE_BASE + ((WIDE_MOST - WIDE_BASE) * one.count) / heaviest),
      d: pathOf(points),
      points,
      mid: pointAt(points, HALF),
    };
  });
}

export { follows, lay, pointAt };
