import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { HEADER, PAD } from '../layered.js';
import { like, sample } from './fake.js';

const GOAL = 'g-z88t';

/** @param {string} id */
function found(id) {
  const one = sample.nodes.find((each) => each.id === id);
  if (one === undefined) {
    throw new Error(`no node ${id} in the sample`);
  }
  return one;
}

test('a plan whose waits leave a row of the layering empty is still laid out, with no more between its rows than a frame needs', () => {
  const ids = ['t-01', 't-11', 't-12', 't-16', 't-18', 't-19', 't-20', 't-22', 't-23'];
  const tasks = ids.map((id, at) => ({ ...found('t-tdsh'), id, createdSeq: 700 + at, status: 'open', claim: null }));
  const links = [
    ['t-12', 'part_of', GOAL],
    ['t-18', 'part_of', GOAL],
    ['t-23', 'part_of', GOAL],
    ['t-20', 'blocks', 't-22'],
    ['t-18', 'blocks', 't-20'],
    ['t-22', 'blocks', 't-23'],
    ['t-16', 'blocks', 't-18'],
    ['t-19', 'blocks', 't-23'],
    ['t-11', 'blocks', 't-23'],
    ['t-01', 'blocks', 't-12'],
    ['t-22', 'blocks', 't-01'],
  ].map(([source = '', relation = '', target = '']) => ({ source, relation, target, label: '' }));
  const snapshot = like({ nodes: [found(GOAL), ...tasks], links, blocked: [], states: {} });
  const made = chart(snapshot, {}, 5);
  assert.ok(made.spots.every((spot) => Number.isFinite(spot.x) && Number.isFinite(spot.y)));
  const rows = [...new Set(made.spots.map((spot) => spot.y))].sort((one, other) => one - other);
  const gaps = rows.slice(1).map((y, at) => y - Number(rows[at]));
  assert.ok(gaps.every((gap) => gap <= 104 + HEADER + PAD));
});
