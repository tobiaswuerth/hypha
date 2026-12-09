import { element, empty, shape, unchanged } from './draw.js';
import { chosenGoal, focusable } from './folds.js';
import { framed, placeOf, refit, spotted, wired } from './glyphs.js';
import { chart, room } from './graph.js';
import { route } from './route.js';
import { aims, holders } from './runs.js';
import { FOLD, GROUP, marked, NOTE } from './shapes.js';
import { groupIn, grown, readable, scaleOf, spotIn, wireIn, within } from './sight.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').Frame} Frame */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {import('./shapes.js').Spot} Spot */
/** @typedef {import('./graph.js').Chart} Chart */
/** @typedef {{ made: Chart, usual: Frame, spots: Spot[], chosen: string }} Sketch */
/** @typedef {{ key: string, window: Frame, near: boolean, usual: Frame, svg: Element, spots: Map<string, Element>, wires: Map<number, Element>, frames: Map<string, Element> }} Drawing */

const PLACES = 'hypha.places:';
const ZOOM_IN = 0.85;
const ZOOM_OUT = 1.18;
const HALF = 2;
const CLICK_PX = 5;
const LEAST_WIDTH = 1100;
const LEAST_HEIGHT = 440;
const NO_GOAL =
  'No goal yet: add one under Goals, saying what to reach, how to tell that it is reached and where the project stands, then press Start.';
const ALL_CLOSED =
  'Every goal is met or dropped: add the next one under Goals, saying what to reach, how to tell that it is reached and where the project stands.';
const FOCUS = 'Fold every goal beside the chosen one and show the chosen one';
const UNFOCUSED = 'The chosen goal is not on the map: choose an open goal under Goals to focus on it';
/** @type {WeakMap<Element, Drawing>} */
const drawings = new WeakMap();

/** @param {View} view */
function keep(view) {
  view.host.localStorage.setItem(`${PLACES}${view.state.current}`, JSON.stringify(view.state.places));
}

/** @param {View} view */
function bodySize(view) {
  const body = element(view.document, 'map-body');
  return { width: body.clientWidth || LEAST_WIDTH, height: body.clientHeight || LEAST_HEIGHT };
}

/** @param {Frame} frame */
function boxText(frame) {
  return `${frame.x} ${frame.y} ${frame.width} ${frame.height}`;
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 * @returns {Sketch}
 */
function sketch(view, seen) {
  const { state } = view;
  const size = bodySize(view);
  const made = chart(seen, state.places, room(size.width), { ...state.shown, aspect: size.height / size.width });
  const [width, height] = [Math.max(made.width, size.width), Math.max(made.height, size.height)];
  return {
    made,
    usual: { x: (made.width - width) / HALF, y: (made.height - height) / HALF, width, height },
    spots: marked(made.spots, holders(seen, state.hues, state.panes)),
    chosen: aims(seen, state.goal).chosen?.id ?? '',
  };
}

/**
 * @param {Sketch} drawn
 * @param {boolean} near
 * @param {Frame} window
 */
function keyOf({ made, spots, chosen }, near, window) {
  return JSON.stringify([made, spots, chosen, near, window]);
}

/** @param {View} view */
function drawing(view) {
  const body = element(view.document, 'map-body');
  const found = drawings.get(body);
  return found !== undefined && body.firstElementChild === found.svg ? found : null;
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
  view.state.drag = { id, x: pointer.clientX, y: pointer.clientY, at, moved: false, travel: 0 };
}

/**
 * @param {View} view
 * @param {Drawing} drawn
 */
function frameOf(view, drawn) {
  return view.state.frame ?? drawn.usual;
}

/**
 * @param {View} view
 * @param {globalThis.Event} event
 * @param {Drawing} drawn
 */
function move(view, event, drawn) {
  const { state } = view;
  const { drag } = state;
  if (drag === null) {
    return;
  }
  const pointer = /** @type {MouseEvent} */ (event);
  const frame = frameOf(view, drawn);
  const body = element(view.document, 'map-body');
  const unit = scaleOf(frame, { width: body.clientWidth, height: body.clientHeight });
  const [dx, dy] = [(pointer.clientX - drag.x) * unit, (pointer.clientY - drag.y) * unit];
  const travel = drag.travel + Math.hypot(pointer.clientX - drag.x, pointer.clientY - drag.y);
  Object.assign(drag, { x: pointer.clientX, y: pointer.clientY, moved: true, travel });
  if (drag.id === '' || drag.id.startsWith(`${GROUP}:`)) {
    state.frame = { ...frame, x: frame.x - dx, y: frame.y - dy };
    reframe(view);
  } else {
    drag.at = [drag.at[0] + dx, drag.at[1] + dy];
    state.places[drag.id] = drag.at;
    nudge(view, drawn);
  }
}

/** @param {View} view */
async function drop(view) {
  const { drag } = view.state;
  view.state.drag = null;
  if (drag === null) {
    return;
  }
  if (drag.id === '') {
    if (drag.travel < CLICK_PX) {
      view.acts.unchoose();
    }
    return;
  }
  const id = drag.id.slice(drag.id.indexOf(':') + 1);
  if (drag.id.startsWith(`${GROUP}:`)) {
    if (!drag.moved) {
      view.acts.aim(id);
      await view.acts.show(id);
    }
  } else if (drag.moved) {
    keep(view);
    settle(view);
  } else if (drag.id.startsWith(`${FOLD}:`)) {
    view.acts.unfold(id);
  } else if (view.state.chosen === id || view.state.asked === id) {
    view.acts.unchoose();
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
  reframe(view);
}

/** @param {View} view */
function reframe(view) {
  const drawn = /** @type {Drawing} */ (drawing(view));
  const frame = frameOf(view, drawn);
  if (within(frame, drawn.window) && readable(scaleOf(frame, bodySize(view))) === drawn.near) {
    drawn.svg.setAttribute('viewBox', boxText(frame));
  } else {
    drawMap(view, /** @type {Snapshot} */ (view.state.snapshot));
  }
}

/**
 * @param {Element} part
 * @param {string} name
 * @param {string} value
 */
function put(part, name, value) {
  if (part.getAttribute(name) !== value) {
    part.setAttribute(name, value);
  }
}

/**
 * @param {View} view
 * @param {Drawing} drawn
 */
function nudge(view, drawn) {
  const { made, spots } = sketch(view, /** @type {Snapshot} */ (view.state.snapshot));
  for (const spot of spots) {
    const part = drawn.spots.get(spot.key);
    if (part !== undefined) {
      put(part, 'transform', placeOf(spot));
    }
  }
  for (const [at, wire] of made.wires.entries()) {
    const part = drawn.wires.get(at);
    if (part !== undefined) {
      put(part, 'd', route(wire));
    }
  }
  for (const group of made.groups) {
    const part = drawn.frames.get(group.key);
    if (part !== undefined) {
      refit(part, group);
    }
  }
}

/** @param {View} view */
function settle(view) {
  const drawn = /** @type {Drawing} */ (drawing(view));
  drawn.key = keyOf(sketch(view, /** @type {Snapshot} */ (view.state.snapshot)), drawn.near, drawn.window);
}

/**
 * @param {View} view
 * @param {boolean} off
 */
function tools(view, off) {
  for (const button of view.document.querySelectorAll('#map-tools button')) {
    /** @type {HTMLButtonElement} */ (button).disabled = off;
  }
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function marks(view, seen) {
  const { document, state } = view;
  tools(view, false);
  put(element(document, 'map-notes'), 'aria-pressed', String(state.shown.notes));
  put(element(document, 'map-packed'), 'aria-pressed', String(state.shown.packed));
  const focus = /** @type {HTMLButtonElement} */ (element(document, 'map-focus'));
  const can = focusable(seen, chosenGoal(seen, state.goal));
  focus.disabled = !can;
  put(focus, 'title', can ? FOCUS : UNFOCUSED);
}

/** @param {View} view */
function clearMap(view) {
  const body = element(view.document, 'map-body');
  unchanged(body, '');
  body.replaceChildren();
  tools(view, true);
}

/**
 * @param {View} view
 * @param {Sketch} drawn
 * @param {{ near: boolean, window: Frame, key: string, frame: Frame }} how
 */
function build(view, { made, usual, spots, chosen }, { near, window, key, frame }) {
  const { document } = view;
  const body = element(document, 'map-body');
  const hands = {
    grab: (/** @type {globalThis.Event} */ event, /** @type {string} */ id, /** @type {Place} */ at) =>
      grab(view, event, id, at),
    fold: (/** @type {string} */ id) => view.acts.fold(id),
    unfold: (/** @type {string} */ id) => view.acts.unfold(id),
  };
  /** @type {Drawing} */
  const drawn = { key, window, near, usual, svg: body, spots: new Map(), wires: new Map(), frames: new Map() };
  const frames = made.groups
    .filter((group) => groupIn(group, window))
    .map((group) => {
      const part = framed(document, group, { chosen, near }, hands);
      drawn.frames.set(group.key, part);
      return part;
    });
  const wires = [];
  for (const [at, wire] of made.wires.entries()) {
    if ((near || wire.tone !== NOTE) && wireIn(wire, window)) {
      const part = wired(document, wire);
      drawn.wires.set(at, part);
      wires.push(part);
    }
  }
  const nodes = spots
    .filter((spot) => spotIn(spot, window))
    .map((spot) => {
      const part = spotted(document, spot, near, hands);
      drawn.spots.set(spot.key, part);
      return part;
    });
  const arrow = shape(
    document,
    'marker',
    { id: 'arrow', viewBox: '0 0 10 10', refX: '5', refY: '5', markerWidth: '9', markerHeight: '9', orient: 'auto' },
    shape(document, 'path', { d: 'M1 1 L9 5 L1 9 z' }),
  );
  drawn.svg = shape(
    document,
    'svg',
    {
      class: near ? 'map' : 'map plain',
      viewBox: boxText(frame),
      onmousedown: (event) => grab(view, event, '', [0, 0]),
      onmousemove: (event) => move(view, event, drawn),
      onmouseup: () => drop(view),
      onmouseleave: () => drop(view),
      onwheel: (event) => zoom(view, event, frameOf(view, drawn)),
    },
    shape(document, 'defs', {}, arrow),
    frames,
    wires,
    nodes,
  );
  drawings.set(body, drawn);
  body.replaceChildren(drawn.svg);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawMap(view, seen) {
  const { document, state } = view;
  const body = element(document, 'map-body');
  marks(view, seen);
  const drawn = sketch(view, seen);
  if (drawn.made.spots.length === 0) {
    const told = seen.nodes.some((node) => node.kind === 'goal') ? ALL_CLOSED : NO_GOAL;
    if (!unchanged(body, told)) {
      body.replaceChildren(empty(view, told));
    }
    return;
  }
  unchanged(body, '');
  const frame = state.frame ?? drawn.usual;
  const near = readable(scaleOf(frame, bodySize(view)));
  const before = drawing(view);
  const window = before !== null && before.near === near && within(frame, before.window) ? before.window : grown(frame);
  const key = keyOf(drawn, near, window);
  if (before !== null && before.key === key) {
    before.usual = drawn.usual;
    put(before.svg, 'viewBox', boxText(frame));
    return;
  }
  build(view, drawn, { near, window, key, frame });
}

export { bodySize, clearMap, drawMap, PLACES, put, sketch };
