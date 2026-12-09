import { like, sample } from './fake.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('../graph.js').Chart} Chart */

const NOW = sample.now;
export const JOB = {
  n: 3,
  name: 'a',
  role: 'work',
  node: 't-s1',
  startedAt: NOW - 300,
  endedAt: 0,
  ending: '',
  result: '',
};
export const RUN = { name: 'a', command: 'agent', startedAt: NOW - 300, stop: false, minutes: 5 };

/** @param {string} id */
function found(id) {
  const one = sample.nodes.find((each) => each.id === id);
  if (one === undefined) {
    throw new Error(`no node ${id} in the sample`);
  }
  return one;
}

/**
 * @param {string} template
 * @param {string} id
 * @param {number} seq
 * @returns {GraphNode}
 */
function made(template, id, seq) {
  return { ...found(template), id, title: `Title of ${id}`, createdSeq: 600 + seq, claim: null };
}

/** @param {Record<string, unknown>} more */
export function nested(more = {}) {
  const links = [
    ['g-sub1', 'part_of', 'g-z88t'],
    ['g-sub1', 'blocks', 't-z88t'],
    ['g-sub1', 'derived_from', 't-z88t'],
    ['t-s1', 'part_of', 'g-sub1'],
    ['t-s2', 'part_of', 'g-sub1'],
    ['t-orph', 'derived_from', 't-wy7d'],
  ].map(([source = '', relation = '', target = '']) => ({ source, relation, target, label: '' }));
  return like({
    nodes: [
      ...sample.nodes,
      made('g-z88t', 'g-sub1', 1),
      made('t-tdsh', 't-s1', 2),
      made('t-tdsh', 't-s2', 3),
      made('t-tdsh', 't-orph', 4),
    ],
    links: [...sample.links, ...links],
    states: { ...sample.states, 't-s1': { name: 'running', ids: [], by: 'a', count: 0 } },
    ...more,
  });
}

/**
 * @param {Chart} drawn
 * @param {string} key
 */
export function frameOf(drawn, key) {
  const group = drawn.groups.find((each) => each.key === key);
  if (group === undefined) {
    throw new Error(`no frame ${key}`);
  }
  return group;
}

/**
 * @param {Chart} drawn
 * @param {string} key
 */
export function spotOf(drawn, key) {
  const spot = drawn.spots.find((each) => each.key === key);
  if (spot === undefined) {
    throw new Error(`no spot ${key}`);
  }
  return spot;
}

/**
 * @param {{ x: number, y: number, width: number, height: number }} outer
 * @param {{ x: number, y: number, width: number, height: number }} inner
 */
export function holds(outer, inner) {
  return (
    inner.x >= outer.x &&
    inner.y >= outer.y &&
    inner.x + inner.width <= outer.x + outer.width &&
    inner.y + inner.height <= outer.y + outer.height
  );
}

/** @param {import('../shapes.js').Spot} spot */
export function boxOf(spot) {
  const wide = spot.shape === 'task' ? 84 : spot.r;
  return { x: spot.x - wide, y: spot.y - spot.tall, width: 2 * wide, height: 2 * spot.tall };
}

export const SHOW = {
  '/api/show': (/** @type {Record<string, unknown>} */ body) => ({ body: { text: `${String(body['id'])} shown` } }),
};
