import { areas, CENTER, HALF, isSplit, OF_WINDOW } from './tiles.js';

/** @typedef {import('./types.js').Area} Area */
/** @typedef {import('./types.js').Split} Split */
/** @typedef {import('./types.js').Layout} Layout */
/** @typedef {import('./types.js').Zone} Zone */
/** @typedef {import('./types.js').Bounds} Bounds */

const EDGE = 0.25;

/**
 * @param {number} before
 * @param {number} after
 * @param {number} delta
 * @param {number} least
 * @returns {[number, number]}
 */
function pair(before, after, delta, least) {
  const total = before + after;
  const floor = Math.min(least, total * HALF);
  const first = Math.max(floor, Math.min(before + delta, total - floor));
  return [first, total - first];
}

/** @param {Area} area */
function open(area) {
  return isSplit(area) || !area.folded;
}

/**
 * @param {Split} split
 * @param {number} index
 * @returns {[number, number] | null}
 */
function border(split, index) {
  const { children } = split;
  const before = children.findLastIndex((child, at) => at <= index && open(child));
  const after = children.findIndex((child, at) => at > index && open(child));
  return before < 0 || after < 0 ? null : [before, after];
}

/**
 * @param {Layout} layout
 * @param {{ split: string, index: number }} at
 * @param {number} delta
 * @param {number} least
 */
function resize(layout, at, delta, least) {
  const next = structuredClone(layout);
  const found = areas(next.root).find((area) => area.id === at.split);
  const ends = found !== undefined && isSplit(found) ? border(found, at.index) : null;
  if (ends === null) {
    return layout;
  }
  const split = /** @type {Split} */ (found);
  const [first, second] = ends;
  const sizes = /** @type {[number, number]} */ ([split.sizes.at(first), split.sizes.at(second)]);
  const [before, after] = pair(...sizes, delta, least);
  split.sizes = split.sizes.with(first, before).with(second, after);
  return next;
}

/**
 * @param {Bounds} bounds
 * @param {Zone} zone
 * @param {boolean} ofWindow
 * @returns {Bounds}
 */
function portion(bounds, zone, ofWindow) {
  const { left, top, width, height } = bounds;
  const share = ofWindow ? OF_WINDOW : HALF;
  const parts = {
    center: bounds,
    left: { left, top, width: width * share, height },
    right: { left: left + width * (1 - share), top, width: width * share, height },
    top: { left, top, width, height: height * share },
    bottom: { left, top: top + height * (1 - share), width, height: height * share },
  };
  return parts[zone];
}

/**
 * @param {Bounds} bounds
 * @param {number} x
 * @param {number} y
 * @param {boolean} [onBar]
 * @returns {Zone}
 */
function zoneOf(bounds, x, y, onBar = false) {
  if (onBar || bounds.width <= 0 || bounds.height <= 0) {
    return CENTER;
  }
  const across = (x - bounds.left) / bounds.width;
  const down = (y - bounds.top) / bounds.height;
  const inside = Math.min(across, 1 - across, down, 1 - down) >= EDGE;
  if (inside) {
    return CENTER;
  }
  /** @type {[Zone, number][]} */
  const near = [
    ['left', across],
    ['right', 1 - across],
    ['top', down],
    ['bottom', 1 - down],
  ];
  return near.reduce((best, each) => (each[1] < best[1] ? each : best))[0];
}

export { border, pair, portion, resize, zoneOf };
