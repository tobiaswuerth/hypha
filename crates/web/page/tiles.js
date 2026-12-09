/** @typedef {import('./types.js').Area} Area */
/** @typedef {import('./types.js').Split} Split */
/** @typedef {import('./types.js').Group} Group */
/** @typedef {import('./types.js').Layout} Layout */
/** @typedef {import('./types.js').Zone} Zone */
/** @typedef {{ area: Area, size: number }} Entry */
/** @typedef {{ name: string, title: string, edge: '' | 'bottom' }} Panel */

const VERSION = 1;
const ROOT = '';
const ROW = 'row';
const COLUMN = 'column';
const CENTER = 'center';
const HALF = 0.5;
const QUARTER = 0.25;
const OF_WINDOW = QUARTER;
const THREE_EIGHTHS = 0.375;
const FIVE_EIGHTHS = 0.625;
const TOLERANCE = 1e-9;

/** @type {Panel[]} */
const PANELS = [
  { name: 'needs', title: 'Needs you', edge: '' },
  { name: 'goals', title: 'Goals', edge: '' },
  { name: 'workers', title: 'Agents', edge: '' },
  { name: 'map', title: 'Map', edge: '' },
  { name: 'flow', title: 'Flow', edge: '' },
  { name: 'knowledge', title: 'Knowledge', edge: '' },
  { name: 'shifts', title: 'Runs', edge: '' },
  { name: 'activity', title: 'Activity', edge: '' },
  { name: 'detail', title: 'Node', edge: '' },
  { name: 'traces', title: 'Traces', edge: 'bottom' },
];
const NAMES = PANELS.map(({ name }) => name);

/** @param {string} name */
function panelOf(name) {
  return /** @type {Panel} */ (PANELS.find((panel) => panel.name === name));
}

/** @param {string} name */
function titleOf(name) {
  return panelOf(name).title;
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
  const side = group('g5', ['knowledge', 'shifts', 'activity', 'detail']);
  const middle = split('s2', ROW, [QUARTER, HALF, QUARTER], [rail, group('g4', ['map', 'flow']), side]);
  const traces = { ...group('g6', ['traces']), folded: true };
  return { version: VERSION, root: split('s1', COLUMN, [FIVE_EIGHTHS, THREE_EIGHTHS], [middle, traces]) };
}

/**
 * @param {Area} root
 * @param {string[]} hidden
 * @returns {Layout}
 */
function layoutOf(root, hidden) {
  const kept = NAMES.filter((name) => hidden.includes(name));
  return kept.length > 0 ? { version: VERSION, root, hidden: kept } : { version: VERSION, root };
}

/**
 * @param {Layout} layout
 * @param {string} panel
 */
function groupOf(layout, panel) {
  return groups(layout.root).find((one) => one.panels.includes(panel)) ?? null;
}

/** @param {Area} area */
function shut(area) {
  return groups(area).every((one) => one.folded);
}

/**
 * @param {Area} area
 * @param {string} absent
 */
function nameOf(area, absent) {
  const [first] = /** @type {[Group]} */ (groups(area));
  return titleOf(present(first, absent).active);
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
  return layoutOf(/** @type {Area} */ (tidy(next.root)), next.hidden ?? []);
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
 * @param {Group} one
 * @param {string} absent
 * @returns {{ panels: string[], active: string }}
 */
function present(one, absent) {
  const panels = one.panels.filter((name) => name !== absent);
  const [first = one.active] = panels;
  if (panels.length === 0) {
    return { panels: one.panels, active: one.active };
  }
  return { panels, active: panels.includes(one.active) ? one.active : first };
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

export {
  activate,
  areas,
  CENTER,
  COLUMN,
  FIVE_EIGHTHS,
  fresh,
  group,
  groupOf,
  groups,
  HALF,
  isSplit,
  layoutOf,
  move,
  NAMES,
  nameOf,
  normal,
  OF_WINDOW,
  PANELS,
  panelOf,
  present,
  ROOT,
  ROW,
  shown,
  shut,
  split,
  THREE_EIGHTHS,
  tidy,
  titleOf,
  toggled,
  usual,
  VERSION,
};
