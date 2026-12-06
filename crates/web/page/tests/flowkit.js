import flowing from '../../tests/flowing.json' with { type: 'json' };
import { like, opened, sample } from './fake.js';
import { click } from './dom.js';

/** @typedef {import('../types.js').Flowing} Flowing */
/** @typedef {import('../types.js').Playbook} Playbook */
/** @typedef {import('../types.js').RoleStats} RoleStats */
/** @typedef {import('./fake.js').Route} Route */

const STILL = /** @type {Flowing} */ (flowing);
const WORKING = {
  role: 'work',
  runs: 12,
  live: 2,
  endings: [
    { result: 'concluded', count: 6 },
    { result: 'returned', count: 3 },
    { result: 'silent', count: 3 },
  ],
  meanSeconds: 200,
  medianSeconds: 90,
};
const RUNS = [
  { name: 'a1', command: 'agent', startedAt: sample.now - 50, stop: false, minutes: 5 },
  { name: 'a2', command: 'agent', startedAt: sample.now - 40, stop: false, minutes: 5 },
];
const JOBS = [
  { n: 1, name: 'a1', role: 'work', node: '', startedAt: sample.now - 50, endedAt: 0, ending: '', result: '' },
  { n: 2, name: 'a2', role: 'work', node: '', startedAt: sample.now - 40, endedAt: 0, ending: '', result: '' },
];
/** @type {Playbook[]} */
const BOOKS = [
  {
    name: 'calm',
    default: true,
    problem: '',
    policy: { reviews: 3 },
    drive: { agents: 2, runs: null, checkSeconds: null, model: null },
    roles: [],
  },
  {
    name: 'torn',
    default: false,
    problem: 'torn.toml line 3: expected a number: fix the line',
    policy: {},
    drive: { agents: null, runs: null, checkSeconds: null, model: null },
    roles: [],
  },
];

/**
 * @param {Flowing} base
 * @param {string} key
 * @param {number} value
 * @returns {Flowing}
 */
function limited(base, key, value) {
  const set = (/** @type {import('../types.js').Bound[]} */ limits) =>
    limits.map((one) => (one.key === key ? { ...one, value } : one));
  const { nodes, edges } = base.flow;
  return {
    ...base,
    flow: {
      nodes: nodes.map((one) => ({ ...one, limits: set(one.limits) })),
      edges: edges.map((one) => ({ ...one, limits: set(one.limits) })),
    },
  };
}

/**
 * @param {Flowing} base
 * @param {RoleStats} stats
 * @returns {Flowing}
 */
function played(base, stats) {
  const roles = base.stats.roles.map((one) => (one.role === stats.role ? stats : one));
  return { ...base, stats: { ...base.stats, roles } };
}

/**
 * @param {Record<string, Route>} [routes]
 * @param {import('./fake.js').Options} [options]
 */
async function watched(routes = {}, options = {}) {
  const held = { flowing: STILL, now: sample.now, look: like({}) };
  const page = await opened(
    {
      '/api/flow': () => ({ body: held.flowing }),
      '/api/look': () => ({ body: { ...held.look, now: held.now } }),
      ...routes,
    },
    options,
  );
  let looks = 0;
  const tick = async () => {
    await page.timers[looks]?.();
    looks += 1;
  };
  return { ...page, held, tick };
}

/**
 * @param {Record<string, Route>} [routes]
 * @param {import('./fake.js').Options} [options]
 */
async function onFlow(routes = {}, options = {}) {
  const page = await watched(routes, options);
  await click(page.window, '#tab-flow');
  return page;
}

/** @param {import('happy-dom').Window} window */
function counting(window) {
  const made = { elements: 0 };
  for (const name of ['createElement', 'createElementNS']) {
    const original = /** @type {(...args: string[]) => unknown} */ (
      /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (window.document))[name]
    ).bind(window.document);
    Object.defineProperty(window.document, name, {
      configurable: true,
      value: (/** @type {string[]} */ ...args) => {
        made.elements += 1;
        return original(...args);
      },
    });
  }
  return made;
}

export { BOOKS, counting, JOBS, limited, onFlow, played, RUNS, STILL, watched, WORKING };
