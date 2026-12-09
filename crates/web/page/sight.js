/** @typedef {import('./types.js').Frame} Frame */
/** @typedef {import('./graph.js').Wire} Wire */
/** @typedef {import('./graph.js').Group} Group */
/** @typedef {import('./shapes.js').Spot} Spot */

export const READABLE = 2.5;
export const AROUND_VIEW = 1;
const REACH_X = 100;
const REACH_Y = 40;
const HALF = 2;

/**
 * @param {Frame} frame
 * @param {{ width: number, height: number }} body
 */
export function scaleOf(frame, body) {
  return Math.max(frame.width / Math.max(body.width, 1), frame.height / Math.max(body.height, 1));
}

/** @param {number} scale */
export function readable(scale) {
  return scale <= READABLE;
}

/**
 * @param {Frame} frame
 * @returns {Frame}
 */
export function grown(frame) {
  const [dx, dy] = [frame.width * AROUND_VIEW, frame.height * AROUND_VIEW];
  return { x: frame.x - dx, y: frame.y - dy, width: frame.width + dx * HALF, height: frame.height + dy * HALF };
}

/**
 * @param {Frame} inner
 * @param {Frame} outer
 */
export function within(inner, outer) {
  return (
    inner.x >= outer.x &&
    inner.y >= outer.y &&
    inner.x + inner.width <= outer.x + outer.width &&
    inner.y + inner.height <= outer.y + outer.height
  );
}

/**
 * @param {{ left: number, top: number, right: number, bottom: number }} box
 * @param {Frame} window
 */
function meets(box, window) {
  return (
    box.left <= window.x + window.width &&
    box.right >= window.x &&
    box.top <= window.y + window.height &&
    box.bottom >= window.y
  );
}

/**
 * @param {Spot} spot
 * @param {Frame} window
 */
export function spotIn(spot, window) {
  return meets(
    { left: spot.x - REACH_X, top: spot.y - REACH_Y, right: spot.x + REACH_X, bottom: spot.y + REACH_Y },
    window,
  );
}

/**
 * @param {Wire} wire
 * @param {Frame} window
 */
export function wireIn(wire, window) {
  const points = [wire.from, wire.to, ...wire.via.map(([x, y]) => ({ x, y }))];
  const xs = points.map((point) => point.x);
  const ys = points.map((point) => point.y);
  return meets(
    {
      left: Math.min(...xs),
      top: Math.min(...ys) - REACH_Y,
      right: Math.max(...xs),
      bottom: Math.max(...ys) + REACH_Y,
    },
    window,
  );
}

/**
 * @param {Group} group
 * @param {Frame} window
 */
export function groupIn(group, window) {
  return meets({ left: group.x, top: group.y, right: group.x + group.width, bottom: group.y + group.height }, window);
}
