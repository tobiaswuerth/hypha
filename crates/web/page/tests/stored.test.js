import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parse } from '../stored.js';
import { groupOf, groups, isSplit, NAMES, PANELS, titleOf, usual } from '../tiles.js';
import { faultsOf, group, split } from './tilekit.js';

/** @typedef {import('../types.js').Area} Area */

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
