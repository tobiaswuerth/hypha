import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chart } from '../graph.js';
import { route } from '../route.js';
import { like, sample } from './fake.js';

/** @param {string} id */
function found(id) {
  const one = sample.nodes.find((each) => each.id === id);
  if (one === undefined) {
    throw new Error(`no node ${id} in the sample`);
  }
  return one;
}

/**
 * @param {number} count
 * @param {string} status
 */
function findings(count, status) {
  const notes = Array.from({ length: count }, (_, at) => ({
    ...found('f-z88t'),
    id: `f-${String(at).padStart(4, '0')}`,
    status,
    title: `Finding ${at}`,
    createdSeq: 300 + at,
  }));
  const links = notes.map((one) => ({ source: one.id, relation: 'derived_from', target: 't-wy7d', label: '' }));
  return like({
    nodes: [...sample.nodes.filter((one) => one.kind !== 'finding'), ...notes],
    links: [...sample.links, ...links],
  });
}

test('twelve closed findings of one task are one stack that counts them, names ten and shades as closed', () => {
  const made = chart(findings(12, 'retracted'), found('g-z88t'), {}, 5);
  const stack = made.spots.find((spot) => spot.label === 'F×12');
  assert.equal(stack?.tone, 'retracted');
  assert.equal(stack?.key, 'f-0000');
  assert.equal(stack?.hint.split('\n').length, 11);
  assert.ok(stack?.hint.endsWith('and 2 more'));
  assert.ok(stack?.hint.startsWith('f-0000 · finding · retracted: Finding 0'));
});

test('a stack with one note still open is shaded as open', () => {
  const snapshot = findings(3, 'retracted');
  const [first] = snapshot.nodes.filter((one) => one.id === 'f-0001');
  if (first !== undefined) {
    first.status = 'stated';
  }
  const stack = chart(snapshot, found('g-z88t'), {}, 5).spots.find((spot) => spot.label === 'F×3');
  assert.equal(stack?.tone, 'ready');
});

test('a wire leaves the foot of its start, bends through its points and ends above the head, short of it by the arrow', () => {
  const [one, two] = chart(findings(1, 'stated'), found('g-z88t'), {}, 5).spots.filter((spot) => spot.shape === 'task');
  if (one === undefined || two === undefined) {
    throw new Error('two tasks expected');
  }
  const at = { ...one, x: 100, y: 100 };
  const to = { ...two, x: 160, y: 300 };
  assert.equal(route({ from: at, to, tone: 'waiting', via: [] }), 'M100 130 C100 196.5 160 196.5 160 263');
  assert.equal(
    route({ from: at, to, tone: 'derived', via: [[130, 200]] }),
    'M100 130 C100 165 130 165 130 200 C130 231.5 160 231.5 160 263',
  );
  assert.equal(route({ from: at, to, tone: 'note', via: [] }), 'M100 130 C100 200 160 200 160 270');
});

test('a wire from the target leaves below its label', () => {
  const [target] = chart(findings(1, 'stated'), found('g-z88t'), {}, 5).spots.filter((spot) => spot.shape === 'target');
  const [note] = chart(findings(1, 'stated'), found('g-z88t'), {}, 5).spots.filter((spot) => spot.shape === 'note');
  if (target === undefined || note === undefined) {
    throw new Error('a target and a note expected');
  }
  const d = route({ from: { ...target, x: 0, y: 0 }, to: { ...note, x: 0, y: 100 }, tone: 'note', via: [] });
  assert.equal(d, 'M0 60 C0 73.5 0 73.5 0 87');
});
