import { groups, isSplit, NAMES } from '../tiles.js';

/** @typedef {import('../types.js').Area} Area */
/** @typedef {import('../types.js').Layout} Layout */
/** @typedef {import('../types.js').Split} Split */
/** @typedef {import('../types.js').Group} Group */

const SUM = 1e-6;

/**
 * @param {string} id
 * @param {string[]} panels
 * @param {Partial<Group>} [more]
 * @returns {Group}
 */
function group(id, panels, more = {}) {
  return { id, panels, active: panels[0] ?? '', folded: false, ...more };
}

/**
 * @param {string} id
 * @param {'row' | 'column'} axis
 * @param {number[]} sizes
 * @param {Area[]} children
 * @returns {Split}
 */
function split(id, axis, sizes, children) {
  return { id, split: axis, sizes, children };
}

/**
 * @param {Area} area
 * @param {string[]} faults
 * @param {'row' | 'column' | null} above
 */
function check(area, faults, above) {
  if (!isSplit(area)) {
    if (area.panels.length === 0) {
      faults.push(`${area.id} holds no panel`);
    }
    if (!area.panels.includes(area.active)) {
      faults.push(`${area.id} has an active panel it does not hold`);
    }
    if (typeof area.folded !== 'boolean') {
      faults.push(`${area.id} is neither folded nor not`);
    }
    return;
  }
  if (area.children.length < 2) {
    faults.push(`${area.id} holds fewer than two areas`);
  }
  if (area.split === above) {
    faults.push(`${area.id} lies in a split of its own axis`);
  }
  if (area.sizes.length !== area.children.length || area.sizes.some((size) => !(size > 0))) {
    faults.push(`${area.id} has sizes that are no positive number for each area`);
  }
  if (Math.abs(area.sizes.reduce((sum, size) => sum + size, 0) - 1) > SUM) {
    faults.push(`${area.id} has sizes that do not sum to 1`);
  }
  for (const child of area.children) {
    check(child, faults, area.split);
  }
}

/**
 * @param {Area} area
 * @returns {string[]}
 */
function idsOf(area) {
  return [area.id, ...(isSplit(area) ? area.children.flatMap(idsOf) : [])];
}

/**
 * @param {Layout} layout
 * @param {string[]} [names]
 * @returns {string[]}
 */
function faultsOf(layout, names = NAMES) {
  /** @type {string[]} */
  const faults = [];
  check(layout.root, faults, null);
  const held = [...groups(layout.root).flatMap((one) => one.panels), ...(layout.hidden ?? [])];
  if ([...held].sort((a, b) => a.localeCompare(b)).join() !== [...names].sort((a, b) => a.localeCompare(b)).join()) {
    faults.push(`the panels held and hidden are ${held.join()}`);
  }
  if (layout.hidden?.length === 0) {
    faults.push('it lists no hidden panel under hidden');
  }
  const ids = idsOf(layout.root);
  if (new Set(ids).size !== ids.length) {
    faults.push('two areas share an id');
  }
  return faults;
}

/**
 * @param {Area} area
 * @returns {unknown}
 */
function outline(area) {
  return isSplit(area) ? [area.split, ...area.children.map(outline)] : area.panels.join('+');
}

/** @param {Layout} layout */
function shape(layout) {
  return outline(layout.root);
}

/** @param {number} seed */
function random(seed) {
  let state = seed;
  return () => {
    state = (state + 0x6d_2b_79_f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 2 ** 32;
  };
}

const TWO_NAMES = ['map', 'goals', 'needs'];
const TWO = {
  version: 1,
  root: split('s1', 'row', [0.5, 0.5], [group('g1', ['map']), group('g2', ['goals', 'needs'])]),
};
const THREE = {
  version: 1,
  root: split('s1', 'row', [0.2, 0.3, 0.5], [group('g1', ['map']), group('g2', ['goals']), group('g3', ['needs'])]),
};

export { faultsOf, group, idsOf, random, shape, split, THREE, TWO, TWO_NAMES };
