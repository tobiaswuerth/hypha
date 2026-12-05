import { dress, element, empty, icon, unchanged } from './draw.js';
import { chart, marked, room, TASK } from './graph.js';
import { aims, holders } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').Frame} Frame */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {import('./graph.js').Spot} Spot */
/** @typedef {import('./graph.js').Wire} Wire */
/** @typedef {import('./draw.js').Props} Props */
/** @typedef {import('./draw.js').Child} Child */

const SVG = 'http://www.w3.org/2000/svg';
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
 * @param {Document} document
 * @param {string} tag
 * @param {Props} props
 * @param {...(Child | Child[])} children
 */
function shape(document, tag, props, ...children) {
  return dress(document.createElementNS(SVG, tag), props, children);
}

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
  if (drag.moved) {
    keep(view);
  } else {
    await view.acts.show(drag.id.slice(drag.id.indexOf(':') + 1));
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
function spotted(view, spot) {
  const { document } = view;
  const outline =
    spot.shape === TASK
      ? [
          ...(spot.hue < 0 ? [] : [shape(document, 'rect', RING)]),
          shape(document, 'rect', { x: '-84', y: '-30', width: '168', height: '60', rx: '9' }),
          shape(document, 'text', { y: '-14', class: 'key' }, spot.id),
          shape(document, 'text', { y: '19', class: 'state' }, spot.caption),
          ...(spot.badge === '' ? [] : [icon(document, spot.badge, BADGE, BADGE_AT)]),
        ]
      : [shape(document, 'circle', { r: String(spot.r) })];
  const drawn = [...outline, shape(document, 'text', { y: String(spot.drop) }, spot.label)];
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
  const { from, to } = wire;
  const middle = `${(from.x + to.x) / HALF} ${(from.y + to.y) / HALF}`;
  return shape(view.document, 'path', {
    class: `wire ${wire.tone}`,
    d: `M${from.x} ${from.y} L${middle} L${to.x} ${to.y}`,
  });
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawMap(view, seen) {
  const { document, state } = view;
  const { chosen } = aims(seen, state.goal);
  const body = element(document, 'map-body');
  if (chosen === null) {
    if (!unchanged(body, '')) {
      body.replaceChildren(empty(view, NO_GOAL));
    }
    return;
  }
  const [least, tall] = [body.clientWidth || LEAST_WIDTH, body.clientHeight || LEAST_HEIGHT];
  const made = chart(seen, chosen, state.places, room(least));
  const spots = marked(made.spots, holders(seen, state.hues, state.panes));
  const [width, height] = [Math.max(made.width, least), Math.max(made.height, tall)];
  const usual = { x: (made.width - width) / HALF, y: (made.height - height) / HALF, width, height };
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

export { drawMap, PLACES, placed, tidy, unplace };
