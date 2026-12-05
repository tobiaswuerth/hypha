import { element, shape, unchanged } from './draw.js';
import { endingShares, lasted, liveOf, statsLine } from './figures.js';
import { HEAD, PAD } from './boxes.js';
import { follows, lay } from './lanes.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Flowing} Flowing */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').Editing} Editing */
/** @typedef {import('./types.js').RoleStats} RoleStats */
/** @typedef {import('./lanes.js').Box} Box */
/** @typedef {import('./lanes.js').Seat} Seat */
/** @typedef {import('./lanes.js').Wire} Wire */
/** @typedef {import('./lanes.js').Laid} Laid */
/** @typedef {{ edit: (editing: Editing) => void, open: (role: string) => void }} Handlers */

const ARROW = 'flow-arrow';
const ROLE = 'role:';
const NAME_AT = 17;
const RUNS_AT = 11;
const TIMES_AT = 24;
const BAR_AT = 31;
const BAR_HEIGHT = 7;
const DOT_RADIUS = 4;
const DOT_STEP = 11;
const TAG_RADIUS = 8;
const LABEL_RISE = 5;
const TEXT_AT = 13;
const HALF = 0.5;
const ACTIVATING = new Set(['Enter', ' ']);
/** @type {WeakMap<Element, Laid>} */
const laid = new WeakMap();

/**
 * @param {() => void} act
 * @returns {(event: globalThis.Event) => void}
 */
function pressing(act) {
  return (event) => {
    if (ACTIVATING.has(/** @type {KeyboardEvent} */ (event).key)) {
      event.preventDefault();
      act();
    }
  };
}

/**
 * @param {Document} document
 * @param {Seat} seat
 * @param {Handlers} handlers
 */
function chipOf(document, seat, handlers) {
  const { bound } = seat;
  const act = () => handlers.edit({ owner: seat.owner, bound });
  const opening = bound.editable ? { role: 'button', tabindex: '0', onclick: act, onkeydown: pressing(act) } : {};
  const props = {
    class: `flow-chip ${bound.editable ? 'editable' : 'fixed'} ${bound.source}`,
    'data-key': bound.key,
    'data-owner': seat.owner,
    ...opening,
  };
  return shape(
    document,
    'g',
    props,
    shape(document, 'title', {}, seat.title),
    shape(document, 'rect', {
      x: String(seat.x),
      y: String(seat.y),
      width: String(seat.width),
      height: String(seat.height),
      rx: '9',
    }),
    shape(
      document,
      'text',
      { x: String(seat.x + seat.width * HALF), y: String(seat.y + TEXT_AT), 'text-anchor': 'middle' },
      seat.text,
    ),
  );
}

/**
 * @param {Document} document
 * @param {Box} one
 * @param {Handlers} handlers
 */
function boxOf(document, one, handlers) {
  const opens = one.id.startsWith(ROLE);
  const act = () => handlers.open(one.id.slice(ROLE.length));
  const head = {
    class: 'flow-head',
    ...(opens ? { role: 'button', tabindex: '0', onclick: act, onkeydown: pressing(act) } : {}),
  };
  const [x, y, width] = [String(one.x), String(one.y), String(one.width)];
  const height = String(one.height);
  return shape(
    document,
    'g',
    { class: `flow-box ${one.kind}`, 'data-id': one.id },
    shape(document, 'title', {}, one.detail.join('\n')),
    shape(document, 'rect', { class: 'flow-card', x, y, width, height, rx: '8' }),
    shape(
      document,
      'g',
      head,
      shape(document, 'rect', { class: 'flow-hit', x, y, width, height: String(HEAD) }),
      shape(
        document,
        'text',
        { class: 'flow-name', x: String(one.x + PAD + 2), y: String(one.y + NAME_AT) },
        one.label,
      ),
    ),
    one.stats === null ? null : shape(document, 'g', { class: 'flow-live', 'data-role': one.id.slice(ROLE.length) }),
    one.seats.map((seat) => chipOf(document, seat, handlers)),
  );
}

/**
 * @param {Document} document
 * @param {Wire} wire
 */
function wireOf(document, wire) {
  const [x, y] = wire.mid;
  return shape(
    document,
    'g',
    { class: `flow-edge ${wire.kind}` },
    shape(
      document,
      'path',
      { class: `flow-wire ${wire.kind}`, d: wire.d, 'marker-end': `url(#${ARROW})` },
      shape(document, 'title', {}, wire.title),
    ),
    shape(document, 'path', { class: 'flow-trace', d: wire.d }, shape(document, 'title', {}, wire.title)),
    wire.label === ''
      ? null
      : shape(
          document,
          'text',
          { class: 'flow-label', x: String(x), y: String(y - LABEL_RISE), 'text-anchor': 'middle' },
          wire.label,
        ),
  );
}

/**
 * @param {Document} document
 * @param {Wire} wire
 */
function numberOf(document, wire) {
  const [x, y] = wire.tag;
  return wire.kind === 'order'
    ? shape(
        document,
        'g',
        { class: 'flow-numbered' },
        shape(document, 'circle', { cx: String(x), cy: String(y), r: String(TAG_RADIUS) }),
        shape(
          document,
          'text',
          { class: 'flow-tag', x: String(x), y: String(y + LABEL_RISE * HALF), 'text-anchor': 'middle' },
          String(wire.order),
        ),
      )
    : null;
}

/**
 * @param {Document} document
 * @param {Laid} made
 * @param {Handlers} handlers
 */
function structure(document, made, handlers) {
  const arrow = shape(
    document,
    'marker',
    {
      id: ARROW,
      viewBox: '0 0 10 10',
      refX: '9',
      refY: '5',
      markerWidth: '8',
      markerHeight: '8',
      markerUnits: 'userSpaceOnUse',
      orient: 'auto',
    },
    shape(document, 'path', { d: 'M1 1 L9 5 L1 9 z' }),
  );
  return shape(
    document,
    'svg',
    { class: 'flow-chart', viewBox: made.view.join(' '), role: 'group', 'aria-label': 'State flow of the scheduler' },
    shape(document, 'defs', {}, arrow),
    shape(
      document,
      'g',
      { class: 'flow-wires' },
      made.wires.map((wire) => wireOf(document, wire)),
    ),
    shape(
      document,
      'g',
      { class: 'flow-boxes' },
      made.boxes.map((one) => boxOf(document, one, handlers)),
    ),
    shape(
      document,
      'g',
      { class: 'flow-numbers' },
      made.wires.map((wire) => numberOf(document, wire)),
    ),
    shape(
      document,
      'g',
      { class: 'flow-wire-chips' },
      made.wires.flatMap((wire) => wire.seats.map((seat) => chipOf(document, seat, handlers))),
    ),
    shape(document, 'g', { class: 'flow-follows' }),
  );
}

/**
 * @param {Document} document
 * @param {Box} one
 * @param {RoleStats} stats
 * @param {{ name: string, hue: number }[]} dots
 */
function figuresOf(document, one, stats, dots) {
  const { x, y, width } = /** @type {NonNullable<Box['stats']>} */ (one.stats);
  const [first, second] = statsLine({ ...stats, live: dots.length });
  let across = x;
  const bar = endingShares(stats).map((share) => {
    const wide = share.share * width;
    const part = shape(
      document,
      'rect',
      {
        class: `flow-ending ${share.tone}`,
        'data-result': share.result,
        x: String(across),
        y: String(y + BAR_AT),
        width: String(wide),
        height: String(BAR_HEIGHT),
      },
      shape(document, 'title', {}, `${share.result} ${share.count}`),
    );
    across += wide;
    return part;
  });
  return [
    shape(document, 'text', { class: 'flow-runs', x: String(x), y: String(y + RUNS_AT) }, first),
    shape(document, 'text', { class: 'flow-times', x: String(x), y: String(y + TIMES_AT) }, second),
    bar,
    dots.map((dot, at) =>
      shape(
        document,
        'circle',
        {
          class: `flow-dot hue-${dot.hue}`,
          'data-run': dot.name,
          cx: String(x + width - DOT_RADIUS - at * DOT_STEP),
          cy: String(y + DOT_RADIUS),
          r: String(DOT_RADIUS),
        },
        shape(document, 'title', {}, dot.name),
      ),
    ),
  ];
}

/**
 * @param {View} view
 * @param {Element} svg
 * @param {Flowing} flowing
 */
function drawLive(view, svg, flowing) {
  const { document, state } = view;
  const { snapshot } = state;
  const made = /** @type {Laid} */ (laid.get(svg));
  for (const one of made.boxes.filter((each) => each.stats !== null)) {
    const role = one.id.slice(ROLE.length);
    const group = /** @type {Element} */ (svg.querySelector(`.flow-live[data-role="${role}"]`));
    const stats = flowing.stats.roles.find((each) => each.role === role) ?? {
      role,
      runs: 0,
      live: 0,
      endings: [],
      meanSeconds: 0,
      medianSeconds: 0,
    };
    const dots = liveOf(/** @type {Snapshot} */ (snapshot), role, state.hues);
    if (!unchanged(group, JSON.stringify([stats, dots]))) {
      group.replaceChildren(...figuresOf(document, one, stats, dots).flat());
    }
  }
}

/**
 * @param {View} view
 * @param {Element} svg
 * @param {Flowing} flowing
 */
function drawArcs(view, svg, flowing) {
  const { document, state } = view;
  const group = /** @type {Element} */ (svg.querySelector('.flow-follows'));
  const seen = state.follows ? flowing.stats.transitions : [];
  if (unchanged(group, JSON.stringify(seen))) {
    return;
  }
  const arcs = follows(/** @type {Laid} */ (laid.get(svg)), seen);
  group.replaceChildren(
    ...arcs.flatMap((arc) => [
      shape(
        document,
        'path',
        { class: 'flow-arc', d: arc.d, 'stroke-width': String(arc.width), 'marker-end': `url(#${ARROW})` },
        shape(document, 'title', {}, `${arc.from} then ${arc.to}`),
      ),
      shape(
        document,
        'text',
        { class: 'flow-arc-label', x: String(arc.mid[0]), y: String(arc.mid[1]), 'text-anchor': 'start' },
        `${arc.count} · ${lasted(arc.gap)}`,
      ),
    ]),
  );
}

/**
 * @param {View} view
 * @param {Flowing} flowing
 * @param {Handlers} handlers
 */
function drawChart(view, flowing, handlers) {
  const { document } = view;
  const body = element(document, 'flow-body');
  if (!unchanged(body, JSON.stringify(flowing.flow))) {
    const made = lay(flowing.flow);
    const svg = structure(document, made, handlers);
    laid.set(svg, made);
    body.replaceChildren(svg);
  }
  const svg = /** @type {Element} */ (body.firstElementChild);
  drawLive(view, svg, flowing);
  drawArcs(view, svg, flowing);
}

/** @param {View} view */
function markOpen(view) {
  const { editing } = view.state;
  for (const chip of view.document.querySelectorAll('.flow-chip')) {
    const open =
      editing !== null &&
      chip.getAttribute('data-owner') === editing.owner &&
      chip.getAttribute('data-key') === editing.bound.key;
    chip.classList.toggle('open', open);
  }
}

export { drawChart, markOpen };
