import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  activate,
  groupOf,
  groups,
  isSplit,
  move,
  NAMES,
  pair,
  PANELS,
  parse,
  portion,
  resize,
  reveal,
  ROOT,
  titleOf,
  toggled,
  usual,
  zoneOf,
} from '../tiles.js';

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
  const held = groups(layout.root).flatMap((one) => one.panels);
  if ([...held].sort((a, b) => a.localeCompare(b)).join() !== [...names].sort((a, b) => a.localeCompare(b)).join()) {
    faults.push(`the panels held are ${held.join()}`);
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
    state = (state + 0x6d2b79f5) | 0;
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

test('the usual layout holds every panel once and survives a round trip through JSON and parse', () => {
  const layout = usual();
  assert.deepEqual(faultsOf(layout), []);
  assert.deepEqual(parse(JSON.parse(JSON.stringify(layout))), layout);
  assert.deepEqual(
    PANELS.map((one) => one.name),
    NAMES,
  );
  assert.equal(titleOf('shifts'), 'Runs');
  assert.notEqual(usual(), usual());
});

test('a stored layout that is no tree of splits and groups reads as nothing', () => {
  const nothing = [
    null,
    'text',
    [1],
    {},
    { version: 2, root: usual().root },
    { version: 1 },
    { version: 1, root: 3 },
    { version: 1, root: { id: 'g', panels: ['nowhere'], active: 'nowhere', folded: false } },
    { version: 1, root: { id: 'g', panels: 'map' } },
    {
      version: 1,
      root: { id: 's', split: 'diagonal', sizes: [1, 1], children: [group('a', ['map']), group('b', ['goals'])] },
    },
    { version: 1, root: { id: 's', split: 'row', sizes: [1, 1], children: 'none' } },
  ];
  for (const raw of nothing) {
    assert.equal(parse(raw), null, JSON.stringify(raw));
  }
});

test('a stored layout is repaired: unknown and repeated panels go, missing ones return to their kin, the rest is mended', () => {
  const raw = {
    version: 1,
    root: {
      id: 'top',
      split: 'row',
      sizes: [3, 'x', -1, 1],
      children: [
        { id: 'a', panels: ['map', 'nowhere', 7, 'goals'], active: 'ghost', folded: 'yes' },
        { id: 'a', panels: ['goals', 'needs'], active: 'needs', folded: true },
        { id: 'empty', panels: ['gone'], active: 'gone', folded: false },
        { id: 'b', panels: ['knowledge'], active: 'knowledge', folded: false },
      ],
    },
  };
  const mended = parse(raw);
  assert.ok(mended);
  assert.deepEqual(faultsOf(mended), []);
  const left = groups(mended.root);
  assert.deepEqual(left.at(0)?.panels, ['map', 'goals', 'workers', 'flow', 'traces']);
  assert.equal(left.at(0)?.active, 'map');
  assert.equal(left.at(0)?.folded, false);
  assert.equal(left.at(1)?.folded, true);
  assert.equal(groupOf(mended, 'workers')?.panels.includes('goals'), true);
  assert.equal(groupOf(mended, 'shifts')?.panels.includes('knowledge'), true);
  assert.equal(groupOf(mended, 'traces')?.id, left.at(0)?.id);
  assert.deepEqual(parse(JSON.parse(JSON.stringify(mended))), mended);
});

test('a panel whose kin are all gone returns to the first group, and a lone group is a layout', () => {
  const lone = parse({ version: 1, root: group('g1', ['map']) });
  assert.ok(lone);
  assert.deepEqual(faultsOf(lone), []);
  assert.equal(groups(lone.root).length, 1);
  assert.equal(groupOf(lone, 'traces')?.id, 'g1');
});

test('a split with one area left is that area, and one in a split of its own axis is merged into it', () => {
  const odd = parse({
    version: 1,
    root: split(
      's1',
      'row',
      [1, 1],
      [
        group('g1', [
          'map',
          'goals',
          'needs',
          'workers',
          'knowledge',
          'shifts',
          'activity',
          'drive',
          'roles',
          'detail',
          'traces',
        ]),
        { id: 's2', split: 'column', sizes: [1], children: [group('g2', ['nowhere'])] },
      ],
    ),
  });
  assert.ok(odd);
  assert.equal(isSplit(odd.root), false);
  const nested = parse({
    version: 1,
    root: split(
      's1',
      'row',
      [1, 1],
      [
        group('g1', NAMES.slice(0, 4)),
        split('s2', 'row', [1, 3], [group('g2', NAMES.slice(4, 8)), group('g3', NAMES.slice(8))]),
      ],
    ),
  });
  assert.ok(nested);
  assert.deepEqual(faultsOf(nested), []);
  assert.deepEqual(isSplit(nested.root) ? nested.root.sizes : [], [0.5, 0.125, 0.375]);
});

test('areas that share an id, or have none, get ids of their own', () => {
  const same = parse({
    version: 1,
    root: split(
      'x',
      'row',
      [1, 1],
      [
        /** @type {Area} */ (/** @type {unknown} */ ({ panels: NAMES.slice(0, 5), active: 'map' })),
        { id: 'x', panels: NAMES.slice(5), active: 'traces', folded: false },
      ],
    ),
  });
  assert.ok(same);
  assert.deepEqual(faultsOf(same), []);
});

test('a panel dropped on the middle of a group becomes a tab of it and its active one', () => {
  const next = move(TWO, 'map', 'g2', 'center');
  assert.equal(shape(next), 'goals+needs+map');
  assert.equal(groupOf(next, 'map')?.active, 'map');
  assert.equal(groupOf(next, 'map')?.folded, false);
  const folded = move(
    {
      version: 1,
      root: split('s', 'row', [0.5, 0.5], [group('g1', ['map']), group('g2', ['goals'], { folded: true })]),
    },
    'map',
    'g2',
    'center',
  );
  assert.equal(groupOf(folded, 'map')?.folded, false);
});

test('a panel dropped on an edge of a group docks beside it and takes half of its place', () => {
  const left = move(TWO, 'goals', 'g1', 'left');
  assert.deepEqual(shape(left), ['row', 'goals', 'map', 'needs']);
  assert.deepEqual(isSplit(left.root) ? left.root.sizes : [], [0.25, 0.25, 0.5]);
  const under = move(TWO, 'needs', 'g1', 'bottom');
  assert.deepEqual(shape(under), ['row', ['column', 'map', 'needs'], 'goals']);
  assert.deepEqual(isSplit(under.root) ? under.root.sizes : [], [0.5, 0.5]);
  const inner = isSplit(under.root) ? under.root.children[0] : null;
  assert.deepEqual(inner && isSplit(inner) ? inner.sizes : [], [0.5, 0.5]);
  const right = move(TWO, 'map', 'g2', 'right');
  assert.deepEqual(shape(right), ['row', 'goals+needs', 'map']);
  const above = move(TWO, 'map', 'g2', 'top');
  assert.deepEqual(shape(above), ['column', 'map', 'goals+needs']);
  for (const next of [left, under, right, above]) {
    assert.deepEqual(faultsOf(next, TWO_NAMES), []);
  }
});

test('a panel pulled out of a group with others docks beside what is left of it', () => {
  const next = move(TWO, 'needs', 'g2', 'bottom');
  assert.deepEqual(shape(next), ['row', 'map', ['column', 'goals', 'needs']]);
  assert.deepEqual(faultsOf(next, TWO_NAMES), []);
});

test('a group left empty goes, and its place goes to the areas beside it in their proportion', () => {
  const next = move(THREE, 'goals', 'g3', 'center');
  assert.deepEqual(shape(next), ['row', 'map', 'needs+goals']);
  assert.deepEqual(
    (isSplit(next.root) ? next.root.sizes : []).map((size) => Math.round(size * 1000) / 1000),
    [0.286, 0.714],
  );
  const lone = move(TWO, 'map', 'g2', 'center');
  assert.equal(isSplit(lone.root), false);
});

test('a drop that changes nothing leaves the layout as it is', () => {
  assert.deepEqual(move(TWO, 'map', 'g1', 'left'), TWO);
  assert.deepEqual(move(TWO, 'map', 'g1', 'center'), TWO);
  assert.deepEqual(move(TWO, 'goals', 'g2', 'center'), TWO);
  assert.deepEqual(move(TWO, 'nowhere', 'g1', 'left'), TWO);
  assert.deepEqual(move(TWO, 'map', 'g9', 'left'), TWO);
  assert.deepEqual(move(TWO, 'map', ROOT, 'center'), TWO);
});

test('a panel dropped on an edge of the window docks across the whole of it', () => {
  const top = move(TWO, 'needs', ROOT, 'top');
  assert.deepEqual(shape(top), ['column', 'needs', ['row', 'map', 'goals']]);
  assert.deepEqual(isSplit(top.root) ? top.root.sizes : [], [0.25, 0.75]);
  const right = move(TWO, 'needs', ROOT, 'right');
  assert.deepEqual(shape(right), ['row', 'map', 'goals', 'needs']);
  assert.deepEqual(
    (isSplit(right.root) ? right.root.sizes : []).map((size) => Math.round(size * 1000) / 1000),
    [0.375, 0.375, 0.25],
  );
  assert.deepEqual(faultsOf(right, TWO_NAMES), []);
  const first = move(TWO, 'goals', ROOT, 'left');
  assert.deepEqual(shape(first), ['row', 'goals', 'map', 'needs']);
});

test('a new area takes the lowest id no area has', () => {
  const next = move(TWO, 'goals', 'g1', 'top');
  const ids = idsOf(next.root);
  assert.equal(new Set(ids).size, ids.length);
  assert.ok(ids.includes('g3'));
  assert.ok(ids.includes('s2'));
});

test('activating a panel makes it the active one of its group, and revealing it also unfolds the group', () => {
  const folded = { version: 1, root: group('g1', ['map', 'goals'], { folded: true }) };
  assert.equal(groupOf(activate(folded, 'goals'), 'goals')?.folded, true);
  assert.equal(groupOf(activate(folded, 'goals'), 'goals')?.active, 'goals');
  assert.equal(groupOf(reveal(folded, 'goals'), 'goals')?.folded, false);
  assert.deepEqual(activate(folded, 'nowhere'), folded);
  assert.deepEqual(reveal(folded, 'nowhere'), folded);
  assert.equal(groupOf(folded, 'goals')?.active, 'map');
});

test('folding toggles one group and leaves the others', () => {
  const next = toggled(TWO, 'g2');
  assert.deepEqual(
    groups(next.root).map((one) => one.folded),
    [false, true],
  );
  assert.deepEqual(toggled(next, 'g2'), TWO);
  assert.deepEqual(toggled(TWO, 's1'), TWO);
  assert.deepEqual(toggled(TWO, 'nowhere'), TWO);
});

test('a resize moves the border between two areas and no other, and keeps each at its least', () => {
  const more = resize(THREE, { split: 's1', index: 0 }, 0.1, 0.05);
  assert.deepEqual(
    isSplit(more.root) ? more.root.sizes.map((size) => Math.round(size * 100) / 100) : [],
    [0.3, 0.2, 0.5],
  );
  const least = resize(THREE, { split: 's1', index: 1 }, 1, 0.1);
  assert.deepEqual(
    isSplit(least.root) ? least.root.sizes.map((size) => Math.round(size * 100) / 100) : [],
    [0.2, 0.7, 0.1],
  );
  const back = resize(THREE, { split: 's1', index: 0 }, -1, 0.05);
  assert.deepEqual(
    isSplit(back.root) ? back.root.sizes.map((size) => Math.round(size * 100) / 100) : [],
    [0.05, 0.45, 0.5],
  );
  assert.deepEqual(resize(THREE, { split: 's1', index: 2 }, 0.1, 0.05), THREE);
  assert.deepEqual(resize(THREE, { split: 's1', index: -1 }, 0.1, 0.05), THREE);
  assert.deepEqual(resize(THREE, { split: 'nowhere', index: 0 }, 0.1, 0.05), THREE);
  assert.deepEqual(resize(THREE, { split: 'g1', index: 0 }, 0.1, 0.05), THREE);
});

test('a pair of sizes keeps its sum, and an area is never least smaller than half of the pair', () => {
  const rounded = (/** @type {number[]} */ sizes) => sizes.map((size) => Math.round(size * 1000) / 1000);
  assert.deepEqual(rounded(pair(0.3, 0.7, 0.1, 0.05)), [0.4, 0.6]);
  assert.deepEqual(rounded(pair(0.3, 0.7, 5, 0.05)), [0.95, 0.05]);
  assert.deepEqual(rounded(pair(0.3, 0.7, -5, 0.05)), [0.05, 0.95]);
  assert.deepEqual(rounded(pair(0.2, 0.2, 1, 0.5)), [0.2, 0.2]);
});

test('the part of a rectangle a drop covers is half of a group, a quarter of the window, or the whole of the middle', () => {
  const rect = { left: 100, top: 50, width: 400, height: 200 };
  assert.deepEqual(portion(rect, 'center', false), rect);
  assert.deepEqual(portion(rect, 'left', false), { left: 100, top: 50, width: 200, height: 200 });
  assert.deepEqual(portion(rect, 'right', false), { left: 300, top: 50, width: 200, height: 200 });
  assert.deepEqual(portion(rect, 'top', false), { left: 100, top: 50, width: 400, height: 100 });
  assert.deepEqual(portion(rect, 'bottom', true), { left: 100, top: 200, width: 400, height: 50 });
  assert.deepEqual(portion(rect, 'left', true), { left: 100, top: 50, width: 100, height: 200 });
});

test('the zone of a point is the middle, or the edge it is nearest to', () => {
  const rect = { left: 100, top: 50, width: 400, height: 200 };
  assert.equal(zoneOf(rect, 300, 150), 'center');
  assert.equal(zoneOf(rect, 110, 150), 'left');
  assert.equal(zoneOf(rect, 490, 150), 'right');
  assert.equal(zoneOf(rect, 300, 55), 'top');
  assert.equal(zoneOf(rect, 300, 245), 'bottom');
  assert.equal(zoneOf(rect, 105, 56), 'left');
  assert.equal(zoneOf(rect, 300, 55, true), 'center');
  assert.equal(zoneOf({ left: 0, top: 0, width: 0, height: 0 }, 5, 5), 'center');
});

test('a split without sizes shares its place equally, and a group without an active panel or a fold gets them', () => {
  const bare = parse({
    version: 1,
    root: {
      id: 's',
      split: 'row',
      children: [
        { id: 'a', panels: NAMES.slice(0, 4) },
        { id: 'b', panels: NAMES.slice(4) },
      ],
    },
  });
  assert.ok(bare && isSplit(bare.root));
  assert.deepEqual(bare.root.sizes, [0.5, 0.5]);
  assert.deepEqual(
    groups(bare.root).map((one) => [one.active, one.folded]),
    [
      ['needs', false],
      ['flow', false],
    ],
  );
});

test('a panel dropped on an edge of the only area docks beside it', () => {
  const lone = { version: 1, root: group('g1', ['map', 'goals']) };
  const next = move(lone, 'goals', 'g1', 'right');
  assert.deepEqual(shape(next), ['row', 'map', 'goals']);
  assert.deepEqual(isSplit(next.root) ? next.root.sizes : [], [0.5, 0.5]);
  assert.deepEqual(faultsOf(next, ['map', 'goals']), []);
});

test('with a fixed seed, any run of moves, folds, activations and resizes leaves a layout that holds', () => {
  const next = random(20260612);
  const zones = ['center', 'left', 'right', 'top', 'bottom'];
  const seeded = [usual(), TWO_ALL(), parse({ version: 1, root: group('g1', NAMES) })];
  for (const [at, start] of seeded.entries()) {
    assert.ok(start);
    let layout = start;
    for (let step = 0; step < 400; step += 1) {
      const pick = (/** @type {readonly string[]} */ from) => from[Math.floor(next() * from.length)] ?? '';
      const all = groups(layout.root);
      const kind = Math.floor(next() * 5);
      const targets = [ROOT, ...all.map((one) => one.id)];
      if (kind <= 1) {
        layout = move(layout, pick(NAMES), pick(targets), /** @type {import('../types.js').Zone} */ (pick(zones)));
      } else if (kind === 2) {
        layout = toggled(layout, pick(targets));
      } else if (kind === 3) {
        layout = (next() < 0.5 ? activate : reveal)(layout, pick(NAMES));
      } else {
        layout = resize(layout, { split: pick(targets), index: Math.floor(next() * 3) }, next() - 0.5, 0.05);
      }
      assert.deepEqual(faultsOf(layout), [], `seed ${at}, step ${step}`);
      assert.deepEqual(parse(JSON.parse(JSON.stringify(layout))), layout, `seed ${at}, step ${step}`);
    }
  }
});

function TWO_ALL() {
  return parse({
    version: 1,
    root: split('s1', 'row', [0.5, 0.5], [group('g1', NAMES.slice(0, 6)), group('g2', NAMES.slice(6))]),
  });
}
