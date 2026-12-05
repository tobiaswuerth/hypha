import { cell } from './cells.js';
import { LABEL_BELOW } from './graph.js';
import { NOTE, TARGET } from './shapes.js';

/** @typedef {import('./graph.js').Wire} Wire */

export const ARROW = 7;
const HALF = 2;

/**
 * @param {[number, number]} from
 * @param {[number, number]} to
 */
function bend([x1, y1], [x2, y2]) {
  const middle = (y1 + y2) / HALF;
  return ` C${x1} ${middle} ${x2} ${middle} ${x2} ${y2}`;
}

/**
 * @param {Wire} wire
 * @returns {string}
 */
export function route(wire) {
  const { from, to } = wire;
  const drop = from.shape === TARGET ? LABEL_BELOW : from.tall;
  const gap = wire.tone === NOTE ? 0 : ARROW;
  /** @type {[number, number][]} */
  const points = [[from.x, from.y + drop], ...wire.via, [to.x, to.y - to.tall - gap]];
  const [x, y] = cell(points, 0);
  return points.slice(1).reduce((text, point, at) => `${text}${bend(cell(points, at), point)}`, `M${x} ${y}`);
}
