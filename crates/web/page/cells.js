/** @typedef {{ from: number, to: number, weight: number, short?: boolean }} Arc */
/** @typedef {[number, number]} Point */

export const meter = { layouts: 0, units: 0, homes: 0 };

/**
 * @template T
 * @param {readonly T[]} list
 * @param {number} at
 * @returns {T}
 */
export function cell(list, at) {
  return /** @type {T} */ (list[at]);
}

/**
 * @param {number} most
 * @param {number} count
 * @param {number} work
 */
export function shrunk(most, count, work) {
  return Math.max(1, Math.min(most, Math.floor(work / count)));
}

/**
 * @param {number} count
 * @param {Arc[]} arcs
 * @returns {{ into: Arc[][], out: Arc[][] }}
 */
export function around(count, arcs) {
  const into = Array.from({ length: count }, () => /** @type {Arc[]} */ ([]));
  const out = Array.from({ length: count }, () => /** @type {Arc[]} */ ([]));
  for (const arc of arcs) {
    cell(into, arc.to).push(arc);
    cell(out, arc.from).push(arc);
  }
  return { into, out };
}
