import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lay } from '../lanes.js';
import {
  all,
  BARN,
  click,
  field,
  HERE,
  like,
  looking,
  needed,
  SHOP,
  sample,
  send,
  settle,
  text,
  type,
} from './fake.js';
import { BOOKS, onFlow, STILL, watched } from './flowkit.js';

/** @typedef {import('./fake.js').Route} Route */

const FAILING = { status: 502, body: { error: 'the server cannot read the flow: restart hypha serve' } };

/** @param {string} name */
function book(name) {
  return {
    name,
    default: false,
    problem: '',
    policy: {},
    drive: { agents: null, runs: null, checkSeconds: null, model: null },
    roles: [],
  };
}

/** @param {import('happy-dom').Window} window */
function names(window) {
  return all(window, '.flow-box .flow-name');
}

test('a flow that cannot be fetched is said once and tried again only after a few seconds', async () => {
  const page = await onFlow({ '/api/flow': () => FAILING });
  assert.equal(text(page.window, '#notice'), FAILING.body.error);
  page.held.now = sample.now + 2;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 1);
  page.held.now = sample.now + 6;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 2);
  assert.deepEqual(names(page.window), []);
});

test('a flow that is still on its way is not asked for twice, and one that comes after another project opened is dropped', async () => {
  /** @type {(() => void)[]} */
  const waiting = [];
  /** @type {Route} */
  const slow = () =>
    new Promise((resolve) => {
      waiting.push(() => resolve({ body: STILL }));
    });
  const projects = [SHOP, BARN];
  const page = await watched(
    {
      '/api/flow': slow,
      '/api/hello': () => ({ body: { folder: HERE, version: '0.1.0', projects } }),
      '/api/look': looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) }),
    },
    {},
  );
  await click(page.window, '#tab-flow');
  page.held.now = sample.now + 60;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 1);
  await click(page.window, '#projects .project:last-child button:first-child');
  assert.equal(page.sent('/api/flow').length, 1);
  for (const release of waiting.splice(0)) {
    release();
  }
  await settle();
  assert.deepEqual(names(page.window), []);
  await click(page.window, '#tab-flow');
  assert.equal(page.sent('/api/flow').length, 2);
  for (const release of waiting.splice(0)) {
    release();
  }
  await settle();
  assert.equal(names(page.window).length, STILL.flow.nodes.length);
});

test('a chip and a role open by the keyboard on Enter and on Space, and by no other key', async () => {
  const page = await onFlow();
  /** @param {string} selector @param {string} pressed */
  const key = async (selector, pressed) => {
    needed(page.window, selector).dispatchEvent(
      new page.window.KeyboardEvent('keydown', { key: pressed, bubbles: true, cancelable: true }),
    );
    await settle();
  };
  const chip = '.flow-chip[data-key="reviews"]';
  await key(chip, 'a');
  assert.equal(needed(page.window, '#flow-editing').hasAttribute('hidden'), true);
  await key(chip, 'Enter');
  assert.equal(needed(page.window, '#flow-editing').hasAttribute('hidden'), false);
  assert.ok(needed(page.window, chip).classList.contains('open'));
  await click(page.window, '#flow-cancel');
  assert.ok(!needed(page.window, chip).classList.contains('open'));
  await key(chip, ' ');
  assert.equal(needed(page.window, '#flow-editing').hasAttribute('hidden'), false);
  await key('.flow-box[data-id="role:work"] .flow-head', 'Enter');
  assert.equal(needed(page.window, '#roling').hasAttribute('hidden'), false);
});

test('a role the statistics do not know yet is drawn as one that has not run', async () => {
  const page = await onFlow();
  page.held.flowing = { ...STILL, stats: { ...STILL.stats, roles: [] } };
  page.held.now = sample.now + 10;
  await page.tick();
  assert.deepEqual(
    all(page.window, '.flow-runs'),
    Array.from({ length: 6 }, () => 'no run yet'),
  );
});

test('a playbook that the project refuses leaves the flow as it is', async () => {
  const refusal = { status: 422, body: { error: 'no playbook named calm: export one first', code: 'missing' } };
  const page = await onFlow({ '/api/do': () => refusal });
  page.held.flowing = { ...STILL, playbooks: BOOKS };
  page.held.now = sample.now + 10;
  await page.tick();
  const before = page.sent('/api/flow').length;
  await click(page.window, '#flow-default');
  assert.equal(text(page.window, '#notice'), refusal.body.error);
  assert.equal(page.sent('/api/flow').length, before);
});

test('the playbook chosen stays chosen when the list is drawn again, and the first stands when none is the default', async () => {
  const page = await onFlow();
  const more = [...BOOKS, book('busy')].map((one) => ({ ...one, default: false }));
  page.held.flowing = { ...STILL, playbooks: more };
  page.held.now = sample.now + 10;
  await page.tick();
  assert.equal(field(page.window, '#flow-playbook').value, 'calm');
  field(page.window, '#flow-playbook').value = 'busy';
  page.held.flowing = { ...STILL, playbooks: [...more, book('zeal')] };
  page.held.now = sample.now + 20;
  await page.tick();
  assert.equal(field(page.window, '#flow-playbook').value, 'busy');
});

test('the name to export under may be typed before any flow has come', async () => {
  const page = await watched();
  type(page.window, { '#flow-name': 'calm' });
  page.window.document.getElementById('flow-name')?.dispatchEvent(new page.window.Event('input', { bubbles: true }));
  await settle();
  assert.equal(text(page.window, '#flow-export'), 'Export');
});

test('a node with more limits than a row holds lays them out in more rows, none over another', () => {
  const limit = (/** @type {string} */ key) => ({
    key,
    value: 1,
    unit: /** @type {const} */ ('count'),
    source: /** @type {const} */ ('policy'),
    editable: true,
    least: 0,
    most: 9,
    meaning: key,
  });
  const laid = lay({
    nodes: [
      {
        kind: 'state',
        id: 'state:a',
        label: 'a',
        detail: [],
        limits: ['first_one', 'second_one', 'third_one', 'fourth_one'].map(limit),
      },
    ],
    edges: [],
  });
  const rows = new Set(laid.boxes[0]?.seats.map((seat) => seat.y));
  assert.ok(rows.size >= 2);
});

test('a limit saved while the flow is on its way is shown by the next fetch, which follows at once', async () => {
  /** @type {(() => void)[]} */
  const waiting = [];
  let asked = 0;
  /** @type {Route} */
  const sometimes = () => {
    asked += 1;
    return asked === 2
      ? new Promise((resolve) => {
          waiting.push(() => resolve({ body: STILL }));
        })
      : { body: STILL };
  };
  const page = await onFlow({ '/api/flow': sometimes, '/api/do': () => ({ body: { text: 'kept' } }) });
  page.held.now = sample.now + 10;
  const ticking = page.tick();
  await settle();
  await click(page.window, '.flow-chip[data-key="reviews"]');
  await send(page.window, '#flow-editing');
  assert.equal(page.sent('/api/flow').length, 2);
  for (const release of waiting.splice(0)) {
    release();
  }
  await ticking;
  page.held.now = sample.now + 11;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 3);
});
