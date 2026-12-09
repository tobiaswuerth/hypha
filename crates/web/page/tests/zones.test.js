import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isSplit, toggled } from '../tiles.js';
import { border, pair, portion, resize, zoneOf } from '../zones.js';
import { group, split, THREE } from './tilekit.js';

/** @typedef {import('../types.js').Split} Split */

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

test('a resize beside a folded area moves the border between the nearest open areas and leaves the folded one its size', () => {
  const folded = toggled(THREE, 'g2');
  const rounded = (/** @type {import('../types.js').Layout} */ layout) =>
    isSplit(layout.root) ? layout.root.sizes.map((size) => Math.round(size * 100) / 100) : [];
  assert.deepEqual(rounded(resize(folded, { split: 's1', index: 0 }, 0.1, 0.05)), [0.3, 0.3, 0.4]);
  assert.deepEqual(rounded(resize(folded, { split: 's1', index: 1 }, -0.1, 0.05)), [0.1, 0.3, 0.6]);
  assert.deepEqual(border(/** @type {Split} */ (folded.root), 0), [0, 2]);
  assert.deepEqual(border(/** @type {Split} */ (folded.root), 1), [0, 2]);
  assert.deepEqual(border(/** @type {Split} */ (THREE.root), 1), [1, 2]);
  const ends = toggled(toggled(THREE, 'g1'), 'g3');
  assert.equal(border(/** @type {Split} */ (ends.root), 0), null);
  assert.equal(border(/** @type {Split} */ (ends.root), 1), null);
  assert.deepEqual(resize(ends, { split: 's1', index: 0 }, 0.1, 0.05), ends);
  assert.deepEqual(resize(ends, { split: 's1', index: 1 }, 0.1, 0.05), ends);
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

test('a split whose areas are all folded is no open area of the border beside it', () => {
  const folded = (/** @type {string} */ id) => group(id, ['map'], { folded: true });
  const rail = split('s2', 'column', [0.5, 0.5], [folded('g1'), folded('g2')]);
  const mixed = split('s3', 'column', [0.5, 0.5], [folded('g4'), group('g5', ['flow'])]);
  const row = split('s1', 'row', [0.25, 0.25, 0.25, 0.25], [rail, group('g3', ['goals']), mixed, folded('g6')]);
  assert.equal(border(row, 0), null);
  assert.deepEqual(border(row, 1), [1, 2]);
  assert.equal(border(row, 2), null);
  const layout = { version: 1, root: row };
  assert.deepEqual(resize(layout, { split: 's1', index: 0 }, 0.1, 0.05), layout);
  const shut = split('s4', 'row', [0.5, 0.5], [rail, folded('g7')]);
  assert.equal(border(shut, 0), null);
});
