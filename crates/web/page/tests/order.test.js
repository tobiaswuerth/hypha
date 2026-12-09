import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

const PAGE = new URL('../', import.meta.url);
const IMPORTED = /from '\.\/(?<name>[a-z]+\.js)'/gu;
const ORDER = [
  'model.js',
  'runs.js',
  'detail.js',
  'cells.js',
  'rank.js',
  'nest.js',
  'order.js',
  'place.js',
  'dummies.js',
  'layered.js',
  'pack.js',
  'homes.js',
  'folds.js',
  'notes.js',
  'shapes.js',
  'gather.js',
  'graph.js',
  'route.js',
  'sight.js',
  'events.js',
  'digest.js',
  'figures.js',
  'boxes.js',
  'lanes.js',
  'tiles.js',
  'zones.js',
  'hiding.js',
  'stored.js',
  'draw.js',
  'lists.js',
  'glyphs.js',
  'sheet.js',
  'map.js',
  'panels.js',
  'flowchart.js',
  'flow.js',
  'frame.js',
  'drag.js',
  'rows.js',
  'pinning.js',
  'dock.js',
  'api.js',
  'traces.js',
  'arrange.js',
  'nodetab.js',
  'acts.js',
  'flowacts.js',
  'settings.js',
  'bar.js',
  'projects.js',
  'app.js',
  'main.js',
];

/** @param {string} name */
function imports(name) {
  const text = readFileSync(new URL(name, PAGE), 'utf8');
  return [...text.matchAll(IMPORTED)].map((match) => String(match.groups?.['name']));
}

test('a module of the page imports only modules that stand before it, so that none imports in a circle', () => {
  const faults = ORDER.flatMap((name, at) =>
    imports(name)
      .filter((imported) => !ORDER.slice(0, at).includes(imported))
      .map((imported) => `${name} imports ${imported}, which stands after it: call it through view.acts instead`),
  );
  assert.deepEqual(faults, []);
});

test('every module of the page has its place in the order', () => {
  const modules = readdirSync(PAGE).filter((name) => name.endsWith('.js'));
  assert.deepEqual(
    modules.filter((name) => !ORDER.includes(name)),
    [],
  );
  assert.deepEqual(
    ORDER.filter((name) => !modules.includes(name)),
    [],
  );
});
