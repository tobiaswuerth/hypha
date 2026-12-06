import { under } from './homes.js';
import { CLOSED } from './model.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Link} Link */

/**
 * @param {Link} link
 * @param {Map<string, GraphNode>} nodes
 */
export function holding(link, nodes) {
  return link.relation === 'blocks' || (link.relation === 'part_of' && nodes.get(link.target)?.kind === 'task');
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode[]} stations
 * @returns {{ aways: GraphNode[], inside: Map<string, string> }}
 */
export function strangers(snapshot, stations) {
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const ids = new Set(stations.map((node) => node.id));
  const inside = new Map(
    stations
      .filter((node) => node.kind === 'goal')
      .flatMap((sub) => under(snapshot, sub).map((task) => /** @type {[string, string]} */ ([task.id, sub.id]))),
  );
  const known = (/** @type {string} */ id) => ids.has(id) || inside.has(id);
  /** @type {Map<string, GraphNode>} */
  const aways = new Map();
  for (const link of snapshot.links.filter((each) => holding(each, nodes))) {
    for (const [near, far] of [
      [link.source, link.target],
      [link.target, link.source],
    ]) {
      const stranger = nodes.get(String(far));
      if (
        known(String(near)) &&
        !known(String(far)) &&
        stranger?.kind === 'task' &&
        !CLOSED.includes(stranger.status)
      ) {
        aways.set(stranger.id, stranger);
      }
    }
  }
  return { aways: [...aways.values()], inside };
}
