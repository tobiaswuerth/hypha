import assert from 'node:assert/strict';
import { test } from 'node:test';
import { GROW } from '../frame.js';
import { toggled, usual } from '../tiles.js';
import { like, opened, SHOP, sample } from './fake.js';
import { all, click, needed } from './dom.js';

const AREAS = ['g1', 'g2', 'g3', 'g4', 'g5', 'g6', 'g7', 'g8'];
const DRIVEN = like({ drive: { ...sample.drive, command: 'agent {brief}' } });

/** @param {import('happy-dom').Window} window */
function folded(window) {
  return AREAS.map((id) => needed(window, `#group-${id}`).classList.contains('folded'));
}

/** @param {import('happy-dom').Window} window */
function titles(window) {
  return AREAS.map((id) => all(window, `#group-${id} [role="tab"]`).join('+'));
}

test('the usual layout has eight areas, the Drive and the Scheduler on top and the folded traces below, and every panel is in one', async () => {
  const page = await opened({ '/api/look': () => ({ body: DRIVEN }) });
  assert.deepEqual(titles(page.window), [
    'Needs you',
    'Goals',
    'Agents',
    'Map+Flow',
    'Knowledge+Runs+Activity+Roles+Node',
    'Traces',
    'Drive',
    'Scheduler',
  ]);
  assert.deepEqual(folded(page.window), [false, false, false, false, false, true, false, false]);
  const placed = all(page.window, '.group-panels > .panel').length;
  assert.equal(placed, 13);
  assert.equal(needed(page.window, '#shelf').children.length, 0);
});

test('a fold is part of the layout kept for the project, and a reload finds the area folded', async () => {
  const look = { '/api/look': () => ({ body: DRIVEN }) };
  const page = await opened(look);
  await click(page.window, '#group-g2 .group-fold');
  assert.deepEqual(folded(page.window), [false, true, false, false, false, true, false, false]);
  const [saved] = page.sent('/api/arrangement-keep');
  assert.deepEqual(saved?.['folder'], SHOP);
  const layout = JSON.parse(JSON.stringify(saved?.['layout']));
  assert.deepEqual(layout, toggled(usual(), 'g2'));
  const again = await opened({
    ...look,
    '/api/arrangement': () => ({ body: { layout, source: 'project', message: '' } }),
  });
  assert.deepEqual(folded(again.window), [false, true, false, false, false, true, false, false]);
});

test('a folded area is as high as its heading, and the areas beside it keep their proportions', async () => {
  const page = await opened({ '/api/look': () => ({ body: DRIVEN }) });
  const flex = (/** @type {string} */ id) => needed(page.window, `#group-${id}`).style.flex;
  assert.equal(flex('g6'), '0 0 auto');
  assert.equal(flex('g1'), `${0.375 * GROW} 1 0px`);
  assert.equal(flex('g3'), `${0.25 * GROW} 1 0px`);
  assert.equal(needed(page.window, '#split-s2').style.flex, `${0.55 * GROW} 1 0px`);
  assert.equal(needed(page.window, '#split-s4').style.flex, `${0.12 * GROW} 1 0px`);
  await click(page.window, '#group-g1 .group-fold');
  assert.equal(flex('g1'), '0 0 auto');
  assert.equal(flex('g2'), `${0.375 * GROW} 1 0px`);
  await click(page.window, '#group-g1 .group-fold');
  assert.equal(flex('g1'), `${0.375 * GROW} 1 0px`);
});
