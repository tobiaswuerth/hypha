import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LONG_CHARS } from '../detail.js';
import { like, opened, sample } from './fake.js';
import { all, click, needed, text } from './dom.js';

/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('happy-dom').Window} Window */

/** @type {import('./fake.js').Route} */
const show = (body) => ({ body: { text: `${String(body['id'])} task claimed v3 p2\nsources  none` } });

/**
 * @param {string} id
 * @param {Partial<GraphNode>} changes
 */
function changed(id, changes) {
  const seen = like({ nodes: sample.nodes.map((node) => (node.id === id ? { ...node, ...changes } : node)) });
  return opened({ '/api/show': show, '/api/look': () => ({ body: seen }) });
}

/**
 * @param {Window} window
 * @param {string} id
 */
async function open(window, id) {
  const found = [...window.document.querySelectorAll('#activity-body .id')].find((one) => one.textContent === id);
  found?.dispatchEvent(new window.MouseEvent('click', { bubbles: true }));
  await click(window, '#tab-detail');
}

test('a node opens with one header of its kind, id, state and title, then its facts, links, history and record', async () => {
  const page = await opened({ '/api/show': show });
  await open(page.window, 't-wy7d');
  assert.equal(text(page.window, '#detail-head .kind'), 'task');
  assert.equal(text(page.window, '#detail-title'), 't-wy7d');
  assert.equal(text(page.window, '#detail-head .chip'), 'running: a');
  assert.equal(needed(page.window, '#detail-head .chip').getAttribute('class'), 'chip working');
  assert.equal(text(page.window, '#detail-head h3'), 'Profile the importer');
  assert.deepEqual(all(page.window, '#detail-text .facts dt'), ['Done when', 'Area', 'Held by', 'Checkpoint', 'By']);
  assert.deepEqual(all(page.window, '#detail-text details.kin summary'), ['Part of 1', 'Blocks 1', 'Source of 1']);
  assert.equal(all(page.window, '#detail-text details.kin[open]').length, 3);
  assert.deepEqual(all(page.window, '#detail-text details.kin li .tag'), ['open', 'open', 'open']);
  assert.equal(text(page.window, '#detail-text details.history summary'), 'History 5');
  assert.ok(!needed(page.window, '#detail-text details.history').hasAttribute('open'));
  assert.equal(all(page.window, '#detail-text details.history li').length, 5);
  assert.ok(!needed(page.window, '#detail-text details.record').hasAttribute('open'));
  assert.equal(text(page.window, '#detail-text details.record pre'), 't-wy7d task claimed v3 p2\nsources  none');
  await click(page.window, '#detail-text details.kin li .id');
  assert.equal(text(page.window, '#detail-title'), 'g-z88t');
  assert.equal(text(page.window, '#detail-head .kind'), 'goal');
  assert.equal(text(page.window, '#detail-head .chip'), 'open');
  assert.deepEqual(all(page.window, '#detail-text details.kin summary'), ['Parts 3']);
});

test('a link without a status and with a label shows the label, and a node with no history or body shows neither', async () => {
  const seen = like({ links: [{ source: 'h-z88t', relation: 'relates', target: 'x-gone', label: 'see the log' }] });
  const page = await opened({ '/api/show': show, '/api/look': () => ({ body: seen }) });
  await open(page.window, 'h-z88t');
  assert.deepEqual(all(page.window, '#detail-text details.kin summary'), ['Relates to 1']);
  assert.equal(page.window.document.querySelector('#detail-text details.kin li .tag'), null);
  assert.deepEqual(all(page.window, '#detail-text details.kin li .muted'), ['', 'see the log']);
  const empty = like({ changes: [], links: [] });
  const bare = await opened({ '/api/show': show, '/api/look': () => ({ body: empty }) });
  await click(bare.window, '#needs-body .id');
  assert.equal(bare.window.document.querySelector('#detail-text details.history, #detail-text .body'), null);
});

test('a group of many links starts folded and opens on its summary', async () => {
  const parts = Array.from({ length: 12 }, (_, at) => ({
    source: `t-${String(at).padStart(4, '0')}`,
    relation: 'part_of',
    target: 'g-wy7d',
    label: '',
  }));
  const seen = like({ links: parts });
  const page = await opened({ '/api/show': show, '/api/look': () => ({ body: seen }) });
  await open(page.window, 'g-wy7d');
  assert.equal(text(page.window, '#detail-text details.kin summary'), 'Parts 12');
  assert.ok(!needed(page.window, '#detail-text details.kin').hasAttribute('open'));
  assert.equal(all(page.window, '#detail-text details.kin li').length, 12);
});

test('a node whose panel was hidden while it was open closes and leaves the panel hidden', async () => {
  const page = await opened({ '/api/show': show });
  await open(page.window, 't-wy7d');
  await click(page.window, '#panel-list [data-panel="detail"]');
  assert.equal(needed(page.window, '#detail').parentElement?.id, 'shelf');
  await click(page.window, '#close');
  assert.equal(text(page.window, '#detail-text'), '');
  assert.equal(needed(page.window, '#detail').parentElement?.id, 'shelf');
});

test('a long body starts folded, and Show all unfolds it and folds it again', async () => {
  const page = await changed('t-wy7d', {
    body: `Ünïcödé 日本語 ${'Donaudampfschifffahrt'.repeat(30)}`.padEnd(LONG_CHARS + 10, '·'),
  });
  await open(page.window, 't-wy7d');
  const body = needed(page.window, '#detail-text .body');
  assert.ok(body.classList.contains('clamped'));
  assert.equal(text(page.window, '#detail-text .more'), 'Show all');
  assert.equal(needed(page.window, '#detail-text .more').getAttribute('aria-expanded'), 'false');
  await click(page.window, '#detail-text .more');
  assert.ok(!body.classList.contains('clamped'));
  assert.equal(text(page.window, '#detail-text .more'), 'Show less');
  assert.equal(needed(page.window, '#detail-text .more').getAttribute('aria-expanded'), 'true');
  await click(page.window, '#detail-text .more');
  assert.ok(body.classList.contains('clamped'));
  assert.equal(text(page.window, '#detail-text .more'), 'Show all');
});

test('a short body shows whole, and its ids lead on', async () => {
  const page = await changed('t-wy7d', { body: 'Start from the numbers of f-z88t.' });
  await open(page.window, 't-wy7d');
  assert.equal(text(page.window, '#detail-text .body'), 'Start from the numbers of f-z88t.');
  assert.equal(page.window.document.querySelector('#detail-text .more'), null);
  await click(page.window, '#detail-text .body .id');
  assert.equal(text(page.window, '#detail-title'), 'f-z88t');
});

test('refs are links: an address opens in a new tab, an id opens its node, and a file reads as a path', async () => {
  const refs = [
    'https://example.com/report',
    'HTTPS://EXAMPLE.COM/x',
    'bench/import.txt#L10-20',
    'f-wy7d',
    'javascript:alert(1)',
    'FTP://example.com/x',
  ];
  const page = await changed('t-wy7d', { refs });
  await open(page.window, 't-wy7d');
  assert.equal(text(page.window, '#detail-text .facts dt:last-of-type'), 'Refs');
  const anchor = needed(page.window, '#detail-text .refs a.ref');
  assert.equal(anchor.getAttribute('href'), 'https://example.com/report');
  assert.equal(anchor.getAttribute('target'), '_blank');
  assert.equal(anchor.getAttribute('rel'), 'noopener noreferrer');
  assert.deepEqual(
    [...page.window.document.querySelectorAll('#detail-text .refs a')].map((one) => one.getAttribute('rel')),
    ['noopener noreferrer', 'noopener noreferrer'],
  );
  assert.deepEqual(all(page.window, '#detail-text .refs a'), refs.slice(0, 2));
  assert.deepEqual(all(page.window, '#detail-text .refs span.ref'), refs.slice(2));
  await click(page.window, '#detail-text .refs .id');
  assert.equal(text(page.window, '#detail-title'), 'f-wy7d');
});
