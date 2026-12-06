import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parse } from '../stored.js';
import { hide, reveal } from '../hiding.js';
import { activate, groupOf, groups, isSplit, move, NAMES, ROOT, toggled, usual } from '../tiles.js';
import { resize } from '../zones.js';
import { faultsOf, group, idsOf, random, shape, split, THREE, TWO, TWO_NAMES } from './tilekit.js';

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

test('a panel dropped on an edge of the only area docks beside it', () => {
  const lone = { version: 1, root: group('g1', ['map', 'goals']) };
  const next = move(lone, 'goals', 'g1', 'right');
  assert.deepEqual(shape(next), ['row', 'map', 'goals']);
  assert.deepEqual(isSplit(next.root) ? next.root.sizes : [], [0.5, 0.5]);
  assert.deepEqual(faultsOf(next, ['map', 'goals']), []);
});

test('a hidden panel leaves its area and is listed as hidden, and the last panel shown cannot be hidden', () => {
  const next = hide(TWO, 'goals');
  assert.deepEqual(shape(next), ['row', 'map', 'needs']);
  assert.deepEqual(next.hidden, ['goals']);
  assert.deepEqual(faultsOf(next, TWO_NAMES), []);
  const fewer = hide(next, 'needs');
  assert.equal(shape(fewer), 'map');
  assert.deepEqual(fewer.hidden, ['needs', 'goals']);
  assert.deepEqual(hide(fewer, 'map'), fewer);
  assert.deepEqual(hide(TWO, 'nowhere'), TWO);
  assert.deepEqual(move(next, 'needs', 'g1', 'center').hidden, ['goals']);
  assert.deepEqual(reveal(next, 'map'), next);
});

test('revealing a hidden panel brings it back beside its kin, unfolded and active', () => {
  const back = reveal(hide(usual(), 'shifts'), 'shifts');
  assert.equal(back.hidden, undefined);
  assert.equal(groupOf(back, 'shifts')?.id, 'g5');
  assert.equal(groupOf(back, 'shifts')?.active, 'shifts');
  assert.deepEqual(faultsOf(back), []);
});

test('a panel shown again joins the nearest group of its neighbours, and the traces come back across the bottom', () => {
  const agents = reveal(hide(usual(), 'workers'), 'workers');
  assert.equal(groupOf(agents, 'workers')?.panels.join(), 'needs,workers');
  const traces = reveal(hide(usual(), 'traces'), 'traces');
  assert.equal(/** @type {unknown[]} */ (shape(traces)).at(-1), 'traces');
  assert.equal(groupOf(traces, 'traces')?.folded, false);
  assert.deepEqual(faultsOf(traces), []);
});

test('the Drive panel comes back as a strip across the top once none of its kin is left, and the Scheduler joins it', () => {
  const both = hide(hide(usual(), 'controls'), 'drive');
  assert.deepEqual(both.hidden, ['drive', 'controls']);
  const drive = reveal(both, 'controls');
  assert.deepEqual(drive.hidden, ['drive']);
  assert.ok(isSplit(drive.root));
  assert.equal(/** @type {unknown[]} */ (shape(drive)).at(1), 'controls');
  assert.deepEqual(
    drive.root.sizes.map((size) => Math.round(size * 1000) / 1000),
    [0.12, 0.55, 0.33],
  );
  const scheduler = reveal(drive, 'drive');
  assert.deepEqual(faultsOf(scheduler), []);
  assert.equal(groupOf(scheduler, 'drive')?.panels.join(), 'controls,drive');
});

test('with a fixed seed, any run of moves, folds, activations, hidings and resizes leaves a layout that holds', () => {
  const next = random(20_260_612);
  const zones = ['center', 'left', 'right', 'top', 'bottom'];
  const seeded = [usual(), TwoAll(), parse({ version: 1, root: group('g1', NAMES) })];
  for (const [at, start] of seeded.entries()) {
    assert.ok(start);
    let layout = start;
    for (let step = 0; step < 400; step += 1) {
      const pick = (/** @type {readonly string[]} */ from) => from[Math.floor(next() * from.length)] ?? '';
      const all = groups(layout.root);
      const kind = Math.floor(next() * 6);
      const targets = [ROOT, ...all.map((one) => one.id)];
      if (kind <= 1) {
        layout = move(layout, pick(NAMES), pick(targets), /** @type {import('../types.js').Zone} */ (pick(zones)));
      } else if (kind === 2) {
        layout = toggled(layout, pick(targets));
      } else if (kind === 3) {
        layout = (next() < 0.5 ? activate : reveal)(layout, pick(NAMES));
      } else if (kind === 4) {
        layout = hide(layout, pick(NAMES));
      } else {
        layout = resize(layout, { split: pick(targets), index: Math.floor(next() * 3) }, next() - 0.5, 0.05);
      }
      assert.deepEqual(faultsOf(layout), [], `seed ${at}, step ${step}`);
      assert.deepEqual(parse(JSON.parse(JSON.stringify(layout))), layout, `seed ${at}, step ${step}`);
    }
  }
});

function TwoAll() {
  return parse({
    version: 1,
    root: split('s1', 'row', [0.5, 0.5], [group('g1', NAMES.slice(0, 6)), group('g2', NAMES.slice(6))]),
  });
}
