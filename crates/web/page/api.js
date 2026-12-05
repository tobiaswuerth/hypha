/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {{ unchanged: true, seq: number }} Unchanged */
/** @typedef {import('./types.js').Flowing} Flowing */
/** @typedef {import('./types.js').Refusal} Refusal */

class Refused extends Error {
  /** @param {Refusal} refusal */
  constructor(refusal) {
    super(refusal.error);
    this.code = refusal.code ?? '';
  }

  /** @override */
  toString() {
    return this.message;
  }
}

/**
 * @param {View} view
 * @param {string} path
 * @param {object} body
 * @returns {Promise<unknown>}
 */
async function call(view, path, body) {
  /** @type {[string, string][]} */
  const headers = [
    ['Authorization', `Bearer ${view.token}`],
    ['Content-Type', 'application/json'],
  ];
  const response = await view.host.fetch(path, { method: 'POST', headers, body: JSON.stringify(body) });
  const answer = await response.json().catch(() => ({ error: `${response.status} ${response.statusText}` }));
  if (!response.ok) {
    throw new Refused(/** @type {Refusal} */ (answer));
  }
  return answer;
}

/**
 * @param {View} view
 * @param {string} folder
 * @param {Snapshot | null} held
 * @returns {Promise<Snapshot>}
 */
async function look(view, folder, held) {
  const known = held === null ? {} : { seq: held.seq, stamp: held.stamp };
  const answer = /** @type {Snapshot | Unchanged} */ (await call(view, '/api/look', { folder, ...known }));
  return 'unchanged' in answer ? /** @type {Snapshot} */ (held) : answer;
}

/**
 * @param {View} view
 * @param {string} folder
 */
async function flowing(view, folder) {
  return /** @type {Flowing} */ (await call(view, '/api/flow', { folder }));
}

export { call, flowing, look, Refused };
