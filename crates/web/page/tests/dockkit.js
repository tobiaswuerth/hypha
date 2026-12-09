import { like, opened, sample } from './fake.js';
import { needed, tap } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('happy-dom').Window} Window */

export const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', endedAt: 0, ending: '', result: '' };
export const RUNNING = like({
  drive: { ...sample.drive, command: 'agent {brief}' },
  runs: [{ name: 'a', command: 'agent', startedAt: sample.now - 60, stop: false, minutes: 5 }],
  jobs: [{ ...JOB, startedAt: sample.now - 60 }],
});

/** @type {Route} */
export const traced = (body) => ({
  body: { text: `line ${String(body['from'])}\n`, next: Number(body['from']) + 1, more: false },
});

/** @param {Record<string, Route>} routes */
export function running(routes = {}) {
  return opened({ '/api/look': () => ({ body: RUNNING }), '/api/trace': traced, ...routes });
}

/** @param {Window} window */
export async function open(window) {
  await tap(window, '#runs-body li:first-child', 'Trace');
  await tap(window, '#head-3', 'All');
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {Record<string, number>} metrics
 */
export function measured(window, selector, metrics) {
  const list = needed(window, selector);
  for (const [name, value] of Object.entries(metrics)) {
    Object.defineProperty(list, name, { value, writable: true, configurable: true });
  }
  return list;
}
