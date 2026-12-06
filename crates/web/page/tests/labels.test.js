import assert from 'node:assert/strict';
import { test } from 'node:test';
import { brief, MOST_LABEL_CHARS, MOST_LABEL_PX, widthOf } from '../shapes.js';
import { needed, text } from './dom.js';
import { like, opened, sample } from './fake.js';

const LONG = `${'W'.repeat(40)}${'0123456789'.repeat(5)}${'日本語'.repeat(7)}`;

test('a label is cut to the width of its box with an ellipsis, also when its characters are wide', () => {
  assert.equal(brief('Batch the inserts'), 'Batch the inserts');
  assert.equal(brief('Cut the import time below 2 s'), 'Cut the import time bel…');
  for (const title of ['W'.repeat(20), 'W'.repeat(110), '0'.repeat(110), '日本語'.repeat(40), 'a'.repeat(110), LONG]) {
    const cut = brief(title);
    assert.ok(cut.endsWith('…'), cut);
    assert.ok(widthOf(cut) <= MOST_LABEL_PX, cut);
    assert.ok([...cut].length <= MOST_LABEL_CHARS, cut);
    assert.ok(title.startsWith(cut.slice(0, -1)), cut);
  }
  assert.ok(widthOf('WWW') > widthOf('000'));
  assert.ok(widthOf('000') > widthOf('iii'));
  assert.ok(widthOf('日') > widthOf('W'));
});

test('a task with a title too wide for its box shows it cut on the map and whole in its hover text', async () => {
  const seen = like({ nodes: sample.nodes.map((node) => (node.id === 't-wy7d' ? { ...node, title: LONG } : node)) });
  const page = await opened({ '/api/look': () => ({ body: seen }) });
  const spot = '#map-body .spot[data-key="t-wy7d"]';
  assert.equal(text(page.window, `${spot} > text:last-of-type`), brief(LONG));
  assert.ok(text(page.window, `${spot} > title`).includes(LONG));
  assert.ok(needed(page.window, spot));
});
