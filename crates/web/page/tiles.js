/** @typedef {import('./types.js').Area} Area */
/** @typedef {import('./types.js').Split} Split */
/** @typedef {import('./types.js').Group} Group */
/** @typedef {import('./types.js').Layout} Layout */
/** @typedef {import('./types.js').Zone} Zone */
/** @typedef {import('./types.js').Bounds} Bounds */
/** @typedef {{ area: Area, size: number }} Entry */

const VERSION = 1;
const ROOT = '';
const ROW = 'row';
const COLUMN = 'column';
const CENTER = 'center';
const EDGE = 0.25;
const HALF = 0.5;
const QUARTER = 0.25;
const OF_WINDOW = QUARTER;
const THREE_EIGHTHS = 0.375;
const FIVE_EIGHTHS = 0.625;
const TOLERANCE = 1e-9;
const PLAIN = /^[a-z0-9-]{1,16}$/u;

const PANELS = [
  { name: 'needs', title: 'Needs you' },
  { name: 'goals', title: 'Goals' },
  { name: 'workers', title: 'Agents' },
  { name: 'map', title: 'Map' },
  { name: 'flow', title: 'Flow' },
  { name: 'knowledge', title: 'Knowledge' },
  { name: 'shifts', title: 'Runs' },
  { name: 'activity', title: 'Activity' },
  { name: 'drive', title: 'Scheduler' },
  { name: 'roles', title: 'Roles' },
  { name: 'detail', title: 'Node' },
  { name: 'traces', title: 'Traces' },
];
const NAMES = PANELS.map(({ name }) => name);

/** @param {string} name */
function titleOf(name) {
  return /** @type {{ title: string }} */ (PANELS.find((panel) => panel.name === name)).title;
}

/**
 * @param {string} id
 * @param {string[]} panels
 * @returns {Group}
 */
function group(id, panels) {
  return { id, panels, active: /** @type {string} */ (panels[0]), folded: false };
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
 * @returns {area is Split}
 */
function isSplit(area) {
  return 'children' in area;
}

/**
 * @param {Area} area
 * @returns {Group[]}
 */
function groups(area) {
  return isSplit(area) ? area.children.flatMap(groups) : [area];
}

/**
 * @param {Area} area
 * @returns {Area[]}
 */
function areas(area) {
  return [area, ...(isSplit(area) ? area.children.flatMap(areas) : [])];
}

/** @returns {Layout} */
function usual() {
  const rail = split(
    's3',
    COLUMN,
    [THREE_EIGHTHS, THREE_EIGHTHS, QUARTER],
    [group('g1', ['needs']), group('g2', ['goals']), group('g3', ['workers'])],
  );
  const side = group('g5', ['knowledge', 'shifts', 'activity', 'drive', 'roles', 'detail']);
  const top = split('s2', ROW, [QUARTER, HALF, QUARTER], [rail, group('g4', ['map', 'flow']), side]);
  const traces = { ...group('g6', ['traces']), folded: true };
  return { version: VERSION, root: split('s1', COLUMN, [FIVE_EIGHTHS, THREE_EIGHTHS], [top, traces]) };
}

/**
 * @param {Layout} layout
 * @param {string} panel
 */
function groupOf(layout, panel) {
  return groups(layout.root).find((one) => one.panels.includes(panel)) ?? null;
}

/** @param {number[]} sizes */
function normal(sizes) {
  const sum = sizes.reduce((total, size) => total + size, 0);
  return Math.abs(sum - 1) < TOLERANCE ? sizes : sizes.map((size) => size / sum);
}

/**
 * @param {Area} area
 * @returns {Area | null}
 */
function tidy(area) {
  if (!isSplit(area)) {
    const [first] = area.panels;
    const active = area.panels.includes(area.active) ? area.active : first;
    return active === undefined ? null : { ...area, active };
  }
  /** @type {Entry[]} */
  const kept = [];
  for (const [at, child] of area.children.entries()) {
    const one = tidy(child);
    const size = /** @type {number} */ (area.sizes[at]);
    if (one !== null && isSplit(one) && one.split === area.split) {
      kept.push(
        ...one.children.map((inner, index) => ({ area: inner, size: size * /** @type {number} */ (one.sizes[index]) })),
      );
    } else if (one !== null) {
      kept.push({ area: one, size });
    }
  }
  const [only] = kept;
  if (kept.length <= 1) {
    return only?.area ?? null;
  }
  const sizes = normal(kept.map((entry) => entry.size));
  return { ...area, sizes, children: kept.map((entry) => entry.area) };
}

/**
 * @param {Area} root
 * @param {string} prefix
 */
function fresh(root, prefix) {
  const used = new Set(areas(root).map((area) => area.id));
  let number = 1;
  while (used.has(`${prefix}${number}`)) {
    number += 1;
  }
  return `${prefix}${number}`;
}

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
 * @param {Area} root
 * @param {string} name
 */
function home(root, name) {
  const kin = /** @type {Group} */ (groups(usual().root).find((one) => one.panels.includes(name))).panels;
  const all = groups(root);
  return all.find((one) => one.panels.some((other) => other !== name && kin.includes(other))) ?? all[0];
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
  const root = built === null ? null : tidy(built);
  if (root === null) {
    return null;
  }
  for (const name of NAMES.filter((each) => !seen.has(each))) {
    home(root, name)?.panels.push(name);
  }
  const mended = /** @type {Area} */ (tidy(root));
  renumber(mended);
  return { version: VERSION, root: mended };
}

/**
 * @param {Split} parent
 * @param {Area} child
 */
function sibling(parent, child) {
  return parent.children.indexOf(child);
}

/**
 * @param {Area} root
 * @param {Area} child
 * @returns {Split | null}
 */
function parentOf(root, child) {
  const found = areas(root).find((area) => isSplit(area) && area.children.includes(child));
  return /** @type {Split | undefined} */ (found) ?? null;
}

/**
 * @param {Layout} next
 * @param {Group | null} goal
 * @param {Group} piece
 * @param {Zone} zone
 */
function dock(next, goal, piece, zone) {
  const axis = zone === 'left' || zone === 'right' ? ROW : COLUMN;
  const first = zone === 'left' || zone === 'top';
  const id = fresh(next.root, 's');
  if (goal === null) {
    const sizes = first ? [OF_WINDOW, 1 - OF_WINDOW] : [1 - OF_WINDOW, OF_WINDOW];
    next.root = split(id, axis, sizes, first ? [piece, next.root] : [next.root, piece]);
    return;
  }
  const parent = parentOf(next.root, goal);
  if (parent !== null && parent.split === axis) {
    const at = sibling(parent, goal);
    const share = /** @type {number} */ (parent.sizes[at]) * HALF;
    parent.sizes.splice(at, 1, share, share);
    parent.children.splice(first ? at : at + 1, 0, piece);
    return;
  }
  const wrapped = split(id, axis, [HALF, HALF], first ? [piece, goal] : [goal, piece]);
  if (parent === null) {
    next.root = wrapped;
  } else {
    parent.children.splice(sibling(parent, goal), 1, wrapped);
  }
}

/**
 * @param {Layout} layout
 * @param {string} panel
 * @param {string} target
 * @param {Zone} zone
 * @returns {Layout}
 */
function move(layout, panel, target, zone) {
  const next = structuredClone(layout);
  const source = groupOf(next, panel);
  const goal = groups(next.root).find((one) => one.id === target) ?? null;
  if (source === null || (target !== ROOT && goal === null)) {
    return layout;
  }
  const idle = zone === CENTER ? goal === null || goal === source : goal === source && source.panels.length === 1;
  if (idle) {
    return layout;
  }
  source.panels = source.panels.filter((name) => name !== panel);
  if (goal !== null && zone === CENTER) {
    Object.assign(goal, { panels: [...goal.panels, panel], active: panel, folded: false });
  } else {
    dock(next, goal, group(fresh(next.root, 'g'), [panel]), zone);
  }
  return { version: VERSION, root: /** @type {Area} */ (tidy(next.root)) };
}

/**
 * @param {Layout} layout
 * @param {string} panel
 * @param {boolean} unfold
 */
function shown(layout, panel, unfold) {
  const next = structuredClone(layout);
  const one = groupOf(next, panel);
  if (one === null) {
    return layout;
  }
  one.active = panel;
  one.folded = one.folded && !unfold;
  return next;
}

/**
 * @param {Layout} layout
 * @param {string} panel
 */
function activate(layout, panel) {
  return shown(layout, panel, false);
}

/**
 * @param {Layout} layout
 * @param {string} panel
 */
function reveal(layout, panel) {
  return shown(layout, panel, true);
}

/**
 * @param {Layout} layout
 * @param {string} id
 */
function toggled(layout, id) {
  const next = structuredClone(layout);
  const one = groups(next.root).find((each) => each.id === id);
  if (one === undefined) {
    return layout;
  }
  one.folded = !one.folded;
  return next;
}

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

/**
 * @param {Layout} layout
 * @param {{ split: string, index: number }} at
 * @param {number} delta
 * @param {number} least
 */
function resize(layout, at, delta, least) {
  const next = structuredClone(layout);
  const found = areas(next.root).find((area) => area.id === at.split);
  const sizes = found !== undefined && isSplit(found) ? found.sizes : [];
  const [before, after] = [sizes[at.index], sizes[at.index + 1]];
  if (before === undefined || after === undefined) {
    return layout;
  }
  sizes.splice(at.index, 2, ...pair(before, after, delta, least));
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

export {
  areas,
  activate,
  CENTER,
  groupOf,
  groups,
  isSplit,
  move,
  NAMES,
  PANELS,
  pair,
  parse,
  portion,
  resize,
  reveal,
  ROOT,
  titleOf,
  toggled,
  usual,
  zoneOf,
};
