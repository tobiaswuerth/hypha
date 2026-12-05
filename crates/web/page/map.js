import { element, empty, icon, shape, unchanged } from './draw.js';
import { chart, room } from './graph.js';
import { aimsOf, homes } from './homes.js';
import { holders } from './model.js';
import { route } from './route.js';
import { AWAY, GROUP, marked, TASK } from './shapes.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').Frame} Frame */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {import('./shapes.js').Spot} Spot */
/** @typedef {import('./graph.js').Wire} Wire */

const PLACES = 'hypha.places:';
const ZOOM_IN = 0.85;
const ZOOM_OUT = 1.18;
const HALF = 2;
const PAIR = 2;
const LEAST_WIDTH = 1100;
const LEAST_HEIGHT = 440;
const BADGE = 18;
const RING = { class: 'ring', x: '-90', y: '-36', width: '180', height: '72', rx: '14' };
const BADGE_AT = { x: '62', y: '-29' };
const NO_GOAL =
  'No goal yet: add one under Goals, saying what to reach, how to tell that it is reached and where the project stands, then press Start.';

/**
 * @param {Storage} storage
 * @param {string} project
 * @returns {Record<string, Place>}
 */
function placed(storage, project) {
  try {
    const kept = JSON.parse(storage.getItem(`${PLACES}${project}`) ?? '{}');
    const whole = Object.entries(kept).filter(
      ([, at]) => Array.isArray(at) && at.length === PAIR && at.every(Number.isFinite),
    );
    return Object.fromEntries(whole);
  } catch {
    return {};
  }
}

/** @param {View} view */
function keep(view) {
  view.host.localStorage.setItem(`${PLACES}${view.state.current}`, JSON.stringify(view.state.places));
}

/**
 * @param {View} view
 * @param {string} project
 */
function unplace(view, project) {
  view.host.localStorage.removeItem(`${PLACES}${project}`);
}

/** @param {View} view */
function tidy(view) {
  Object.assign(view.state, { places: {}, frame: null, drag: null });
  unplace(view, String(view.state.current));
}

/**
 * @param {View} view
 * @param {Frame} frame
 */
function scale(view, frame) {
  const body = element(view.document, 'map-body');
  return Math.max(frame.width / Math.max(body.clientWidth, 1), frame.height / Math.max(body.clientHeight, 1));
}

/**
 * @param {View} view
 * @param {globalThis.Event} event
 * @param {string} id
 * @param {Place} at
 */
function grab(view, event, id, at) {
  const pointer = /** @type {MouseEvent} */ (event);
  pointer.stopPropagation();
  pointer.preventDefault();
  view.state.drag = { id, x: pointer.clientX, y: pointer.clientY, at, moved: false };
}

/**
 * @param {View} view
 * @param {globalThis.Event} event
 * @param {Frame} frame
 */
function move(view, event, frame) {
  const { state } = view;
  const { drag } = state;
  if (drag === null) {
    return false;
  }
  const pointer = /** @type {MouseEvent} */ (event);
  const by = scale(view, frame);
  const [dx, dy] = [(pointer.clientX - drag.x) * by, (pointer.clientY - drag.y) * by];
  Object.assign(drag, { x: pointer.clientX, y: pointer.clientY, moved: true });
  if (drag.id === '') {
    state.frame = { ...frame, x: frame.x - dx, y: frame.y - dy };
  } else {
    drag.at = [drag.at[0] + dx, drag.at[1] + dy];
    state.places[drag.id] = drag.at;
  }
  return true;
}

/** @param {View} view */
async function drop(view) {
  const { drag } = view.state;
  view.state.drag = null;
  if (drag === null || drag.id === '') {
    return;
  }
  const id = drag.id.slice(drag.id.indexOf(':') + 1);
  if (drag.moved) {
    keep(view);
  } else if (drag.id.startsWith(`${GROUP}:`)) {
    view.acts.aim(id);
  } else if (drag.id.startsWith(`${AWAY}:`)) {
    view.acts.aim(String(homes(/** @type {Snapshot} */ (view.state.snapshot)).get(id)));
    focusOn(view, id);
  } else if (view.state.snapshot?.nodes.some((node) => node.id === id)) {
    await view.acts.show(id);
  }
}

/**
 * @param {View} view
 * @param {globalThis.Event} event
 * @param {Frame} frame
 */
function zoom(view, event, frame) {
  const wheel = /** @type {WheelEvent} */ (event);
  wheel.preventDefault();
  const factor = wheel.deltaY > 0 ? ZOOM_OUT : ZOOM_IN;
  const [width, height] = [frame.width * factor, frame.height * factor];
  view.state.frame = {
    x: frame.x + (frame.width - width) / HALF,
    y: frame.y + (frame.height - height) / HALF,
    width,
    height,
  };
}

/**
 * @param {View} view
 * @param {Spot} spot
 */
function outlined(view, spot) {
  const { document } = view;
  if (spot.shape === AWAY) {
    return [
      shape(document, 'rect', { x: '-60', y: '-20', width: '120', height: '40', rx: '7' }),
      shape(document, 'text', { y: '-4', class: 'key' }, spot.id),
      shape(document, 'text', { y: '12', class: 'state' }, spot.caption),
    ];
  }
  if (spot.shape === TASK || spot.shape === GROUP) {
    return [
      ...(spot.hue < 0 ? [] : [shape(document, 'rect', RING)]),
      shape(document, 'rect', { x: '-84', y: '-30', width: '168', height: '60', rx: '9' }),
      shape(document, 'text', { y: '-14', class: 'key' }, spot.id),
      shape(document, 'text', { y: '19', class: 'state' }, spot.caption),
      ...(spot.badge === '' ? [] : [icon(document, spot.badge, BADGE, BADGE_AT)]),
    ];
  }
  return [shape(document, 'circle', { r: String(spot.r) })];
}

/**
 * @param {View} view
 * @param {Spot} spot
 */
function spotted(view, spot) {
  const { document } = view;
  const drawn = [...outlined(view, spot), shape(document, 'text', { y: String(spot.drop) }, spot.label)];
  return shape(
    document,
    'g',
    {
      class: `spot ${spot.shape} ${spot.tone}${spot.hue < 0 ? '' : ` held hue-${spot.hue}`}`,
      transform: `translate(${spot.x} ${spot.y})`,
      'data-key': spot.key,
      onmousedown: (event) => grab(view, event, spot.key, [spot.x, spot.y]),
    },
    shape(document, 'title', {}, spot.hint),
    drawn,
  );
}

/**
 * @param {View} view
 * @param {Wire} wire
 */
function wired(view, wire) {
  return shape(view.document, 'path', { class: `wire ${wire.tone}`, d: route(wire) });
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 * @param {import('./types.js').GraphNode} chosen
 */
function framing(view, seen, chosen) {
  const body = element(view.document, 'map-body');
  const [least, tall] = [body.clientWidth || LEAST_WIDTH, body.clientHeight || LEAST_HEIGHT];
  const made = chart(seen, chosen, view.state.places, room(least));
  const [width, height] = [Math.max(made.width, least), Math.max(made.height, tall)];
  return { made, usual: { x: (made.width - width) / HALF, y: (made.height - height) / HALF, width, height } };
}

/**
 * @param {View} view
 * @param {string} id
 */
function focusOn(view, id) {
  const { state } = view;
  const seen = /** @type {Snapshot} */ (state.snapshot);
  const chosen = /** @type {import('./types.js').GraphNode} */ (aimsOf(seen, state.goal).chosen);
  const { made, usual } = framing(view, seen, chosen);
  const spot = /** @type {Spot} */ (made.spots.find((each) => each.id === id && each.shape === TASK));
  state.frame = { ...usual, x: spot.x - usual.width / HALF, y: spot.y - usual.height / HALF };
  drawMap(view, seen);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawMap(view, seen) {
  const { document, state } = view;
  const { chosen } = aimsOf(seen, state.goal);
  const body = element(document, 'map-body');
  if (chosen === null) {
    if (!unchanged(body, '')) {
      body.replaceChildren(empty(view, NO_GOAL));
    }
    return;
  }
  const { made, usual } = framing(view, seen, chosen);
  const spots = marked(made.spots, holders(seen, state.hues, state.panes));
  const frame = state.frame ?? usual;
  if (unchanged(body, JSON.stringify([made, spots, frame]))) {
    return;
  }
  const again = () => drawMap(view, seen);
  const arrow = shape(
    document,
    'marker',
    { id: 'arrow', viewBox: '0 0 10 10', refX: '5', refY: '5', markerWidth: '9', markerHeight: '9', orient: 'auto' },
    shape(document, 'path', { d: 'M1 1 L9 5 L1 9 z' }),
  );
  const drawn = shape(
    document,
    'svg',
    {
      class: 'map',
      viewBox: `${frame.x} ${frame.y} ${frame.width} ${frame.height}`,
      onmousedown: (event) => grab(view, event, '', [0, 0]),
      onmousemove: (event) => move(view, event, frame) && again(),
      onmouseup: () => drop(view),
      onmouseleave: () => drop(view),
      onwheel: (event) => {
        zoom(view, event, frame);
        again();
      },
    },
    shape(document, 'defs', {}, arrow),
    made.wires.map((wire) => wired(view, wire)),
    spots.map((spot) => spotted(view, spot)),
  );
  body.replaceChildren(drawn);
}

export { drawMap, focusOn, PLACES, placed, tidy, unplace };
