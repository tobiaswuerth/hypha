import {
  areas,
  COLUMN,
  FIVE_EIGHTHS,
  fresh,
  group,
  groupOf,
  groups,
  layoutOf,
  panelOf,
  STRIP,
  shown,
  split,
  THREE_EIGHTHS,
  tidy,
  usual,
} from './tiles.js';

/** @typedef {import('./types.js').Area} Area */
/** @typedef {import('./types.js').Layout} Layout */

/**
 * @param {string} name
 * @returns {string[][]}
 */
function ringsOf(name) {
  const around = areas(usual().root).filter((area) => groups(area).some((one) => one.panels.includes(name)));
  return around.reverse().map((area) => groups(area).flatMap((one) => one.panels.filter((other) => other !== name)));
}

/**
 * @param {Area} root
 * @param {string} name
 * @param {'top' | 'bottom'} edge
 * @returns {Area}
 */
function edged(root, name, edge) {
  const piece = group(fresh(root, 'g'), [name]);
  const id = fresh(root, 's');
  return edge === 'top'
    ? split(id, COLUMN, [STRIP, 1 - STRIP], [piece, root])
    : split(id, COLUMN, [FIVE_EIGHTHS, THREE_EIGHTHS], [root, piece]);
}

/**
 * @param {Area} root
 * @param {string} name
 * @returns {Area}
 */
function placed(root, name) {
  const { edge } = panelOf(name);
  const all = groups(root);
  const rings = ringsOf(name);
  const kin = (edge === '' ? rings : rings.slice(0, 1)).flat();
  const near = kin.map((other) => all.find((one) => one.panels.includes(other))).find((one) => one !== undefined);
  if (near === undefined) {
    return edged(root, name, /** @type {'top' | 'bottom'} */ (edge));
  }
  near.panels.push(name);
  return root;
}

/**
 * @param {Layout} layout
 * @param {string} panel
 * @returns {Layout}
 */
function hide(layout, panel) {
  const next = structuredClone(layout);
  const source = groupOf(next, panel);
  if (source === null || groups(next.root).flatMap((one) => one.panels).length === 1) {
    return layout;
  }
  source.panels = source.panels.filter((name) => name !== panel);
  return layoutOf(/** @type {Area} */ (tidy(next.root)), [...(next.hidden ?? []), panel]);
}

/**
 * @param {Layout} layout
 * @param {string} panel
 * @returns {Layout}
 */
function unhidden(layout, panel) {
  const hidden = layout.hidden ?? [];
  if (!hidden.includes(panel)) {
    return layout;
  }
  const root = /** @type {Area} */ (tidy(placed(structuredClone(layout.root), panel)));
  return layoutOf(
    root,
    hidden.filter((name) => name !== panel),
  );
}

/**
 * @param {Layout} layout
 * @param {string} panel
 */
function reveal(layout, panel) {
  return shown(unhidden(layout, panel), panel, true);
}

export { hide, placed, reveal, unhidden };
