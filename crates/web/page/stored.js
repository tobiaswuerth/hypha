import { placed } from './hiding.js';
import { areas, COLUMN, fresh, isSplit, layoutOf, NAMES, normal, ROW, split, tidy, VERSION } from './tiles.js';

/** @typedef {import('./types.js').Area} Area */
/** @typedef {import('./types.js').Layout} Layout */

const PLAIN = /^[a-z0-9-]{1,16}$/u;

/** @param {Area} root */
function renumber(root) {
  /** @type {Map<string, Area>} */
  const first = new Map();
  for (const area of areas(root)) {
    if (PLAIN.test(area.id) && !first.has(area.id)) {
      first.set(area.id, area);
    }
  }
  for (const area of areas(root)) {
    if (first.get(area.id) !== area) {
      area.id = fresh(root, isSplit(area) ? 's' : 'g');
    }
  }
}

/**
 * @param {unknown} raw
 * @param {Set<string>} seen
 * @returns {Area | null}
 */
function build(raw, seen) {
  if (typeof raw !== 'object' || raw === null) {
    return null;
  }
  const one = /** @type {Record<string, unknown>} */ (raw);
  const id = String(one['id'] ?? '');
  if (Array.isArray(one['children'])) {
    const axis = one['split'];
    if (axis !== ROW && axis !== COLUMN) {
      return null;
    }
    const given = Array.isArray(one['sizes']) ? one['sizes'] : [];
    const fine = given.length === one['children'].length && given.every((size) => Number.isFinite(size) && size > 0);
    const parts = one['children'].map((child, at) => ({ area: build(child, seen), size: fine ? given[at] : 1 }));
    const kept = parts.filter((part) => part.area !== null);
    const children = /** @type {Area[]} */ (kept.map((part) => part.area));
    return split(id, axis, normal(kept.map((part) => part.size)), children);
  }
  if (!Array.isArray(one['panels'])) {
    return null;
  }
  const panels = [];
  for (const name of one['panels']) {
    if (NAMES.includes(name) && !seen.has(name)) {
      seen.add(name);
      panels.push(name);
    }
  }
  return { id, panels, active: String(one['active'] ?? ''), folded: one['folded'] === true };
}

/**
 * @param {unknown} raw
 * @param {Set<string>} seen
 */
function hiddenOf(raw, seen) {
  const listed = Array.isArray(raw) ? raw : [];
  return NAMES.filter((name) => listed.includes(name) && !seen.has(name));
}

/**
 * @param {unknown} raw
 * @returns {Layout | null}
 */
function parse(raw) {
  const stored = /** @type {Record<string, unknown> | null} */ (typeof raw === 'object' ? raw : null);
  if (stored === null || stored['version'] !== VERSION) {
    return null;
  }
  const seen = new Set();
  const built = build(stored['root'], seen);
  const tidied = built === null ? null : tidy(built);
  if (tidied === null) {
    return null;
  }
  const hidden = hiddenOf(stored['hidden'], seen);
  const root = NAMES.filter((name) => !(seen.has(name) || hidden.includes(name))).reduce(placed, tidied);
  const mended = /** @type {Area} */ (tidy(root));
  renumber(mended);
  return layoutOf(mended, hidden);
}

export { parse };
