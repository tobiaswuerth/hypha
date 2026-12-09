import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, SHOP, sample } from './fake.js';
import { all, click, field, needed, send, settle, shown, text, type } from './dom.js';
import { BOOKS, counting, JOBS, limited, onFlow, played, RUNS, STILL, watched, WORKING } from './flowkit.js';

/** @typedef {import('./fake.js').Route} Route */

const NODES = STILL.flow.nodes.length;
const CHIP = '.flow-chip[data-key="reviews"]';

test('the flow tab sits beside the map, and the map shows first', async () => {
  const page = await watched();
  assert.equal(page.window.document.getElementById('tab-flow')?.textContent, 'Flow');
  assert.equal(needed(page.window, '#tab-flow').parentElement, needed(page.window, '#tab-map').parentElement);
  assert.ok(needed(page.window, '#flow').hasAttribute('hidden'));
  assert.ok(!needed(page.window, '#map').hasAttribute('hidden'));
});

test('nothing is fetched while the flow tab is hidden, however often the page looks', async () => {
  const page = await watched();
  for (const step of [1, 2, 3]) {
    page.held.now = sample.now + step * 60;
    await page.tick();
  }
  assert.deepEqual(page.sent('/api/flow'), []);
});

test('opening the tab fetches the flow of the project once and draws a box for each node', async () => {
  const page = await onFlow();
  assert.deepEqual(page.sent('/api/flow'), [{ folder: SHOP }]);
  assert.equal(page.window.document.querySelectorAll('#flow-body svg.flow-chart g.flow-box').length, NODES);
  assert.equal(text(page.window, '.flow-box[data-id="role:plan"] .flow-name'), 'plan');
  assert.equal(page.window.document.querySelectorAll('.flow-wire').length, STILL.flow.edges.length);
  const numbered = all(page.window, '.flow-tag');
  assert.equal(numbered.length, 7);
  assert.deepEqual(numbered.slice(0, 3), ['1', '2', '3']);
});

test('the flow is fetched again only after a few seconds of the project, and only while the tab shows', async () => {
  const page = await onFlow();
  page.held.now = sample.now + 2;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 1);
  page.held.now = sample.now + 6;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 2);
  await click(page.window, '#tab-map');
  page.held.now = sample.now + 600;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 2);
  await click(page.window, '#tab-flow');
  assert.equal(page.sent('/api/flow').length, 3);
});

test('a fetch that answers what the page already draws creates no element at all', async () => {
  const page = await onFlow();
  const chart = needed(page.window, 'svg.flow-chart');
  const first = needed(page.window, '.flow-box[data-id="state:held"]');
  const made = counting(page.window);
  page.held.now = sample.now + 10;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 2);
  assert.equal(made.elements, 0);
  assert.equal(needed(page.window, 'svg.flow-chart'), chart);
  assert.equal(needed(page.window, '.flow-box[data-id="state:held"]'), first);
});

test('the figures of a role change in place: its box stays and only its own figures are drawn again', async () => {
  const page = await onFlow();
  const box = needed(page.window, '.flow-box[data-id="role:work"]');
  const other = needed(page.window, '.flow-live[data-role="plan"]');
  assert.equal(text(page.window, '.flow-live[data-role="work"] .flow-runs'), 'no run yet');
  page.held.flowing = played(STILL, WORKING);
  page.held.look = like({ runs: RUNS, jobs: JOBS });
  page.held.now = sample.now + 10;
  await page.tick();
  assert.equal(needed(page.window, '.flow-box[data-id="role:work"]'), box);
  assert.equal(needed(page.window, '.flow-live[data-role="plan"]'), other);
  assert.equal(text(page.window, '.flow-live[data-role="work"] .flow-runs'), '12 runs · 2 live');
  assert.equal(text(page.window, '.flow-live[data-role="work"] .flow-times'), 'mean 3 min 20 s · median 1 min 30 s');
  const bar = [...page.window.document.querySelectorAll('.flow-live[data-role="work"] .flow-ending')];
  assert.deepEqual(
    bar.map((one) => [one.getAttribute('class'), one.getAttribute('data-result')]),
    [
      ['flow-ending kept', 'concluded'],
      ['flow-ending lost', 'returned'],
      ['flow-ending silent', 'silent'],
    ],
  );
  const dots = [...page.window.document.querySelectorAll('.flow-live[data-role="work"] .flow-dot')];
  assert.deepEqual(
    dots.map((one) => [one.getAttribute('data-run'), one.getAttribute('class')]),
    [
      ['a1', 'flow-dot hue-0'],
      ['a2', 'flow-dot hue-1'],
    ],
  );
});

test('the live runs of a role follow each look of the project without a fetch of the flow', async () => {
  const page = await onFlow();
  page.held.look = like({ runs: RUNS, jobs: JOBS });
  page.held.now = sample.now + 1;
  await page.tick();
  assert.equal(page.sent('/api/flow').length, 1);
  assert.equal(page.window.document.querySelectorAll('.flow-dot').length, 2);
});

test('an editable chip opens an editor with its range and its meaning, a fixed chip is greyed and opens none', async () => {
  const page = await onFlow();
  assert.ok(!shown(page.window, '#flow-editing'));
  await click(page.window, CHIP);
  assert.ok(shown(page.window, '#flow-editing'));
  const input = field(page.window, '#flow-value');
  assert.deepEqual([input.value, input.min, input.max], ['2', '0', '10']);
  assert.equal(
    text(page.window, '#flow-help'),
    'review runs a finding gets before it stays unverified (0 to 10; default 2)',
  );
  assert.equal(text(page.window, '#flow-title'), 'reviews · policy · state:unreviewed');
  await click(page.window, '#flow-cancel');
  assert.ok(!shown(page.window, '#flow-editing'));
  const fixed = needed(page.window, '.flow-chip[data-key="beat"]');
  assert.ok(fixed.classList.contains('fixed'));
  await click(page.window, '.flow-chip[data-key="beat"]');
  assert.ok(!shown(page.window, '#flow-editing'));
});

test('saving a policy limit sets it through the policy verb and draws the flow again with the new value', async () => {
  const page = await onFlow({ '/api/do': () => ({ body: { text: 'reviews 3' } }) });
  await click(page.window, CHIP);
  type(page.window, { '#flow-value': '3' });
  page.held.flowing = limited(STILL, 'reviews', 3);
  await send(page.window, '#flow-editing');
  assert.deepEqual(page.sent('/api/do'), [{ folder: SHOP, verb: 'policy', arguments: { set: ['reviews=3'] } }]);
  assert.ok(!shown(page.window, '#flow-editing'));
  assert.equal(page.sent('/api/flow').length, 2);
  assert.ok(all(page.window, '.flow-chip[data-key="reviews"] text').every((one) => one === 'reviews 3'));
});

test('a refused limit stays open with the reason, and the chart keeps what the project holds', async () => {
  const refusal = { status: 422, body: { error: 'reviews=5 is not allowed: a test refuses it', code: 'argument' } };
  const page = await onFlow({ '/api/do': () => refusal });
  await click(page.window, CHIP);
  type(page.window, { '#flow-value': '5' });
  await send(page.window, '#flow-editing');
  assert.ok(shown(page.window, '#flow-editing'));
  assert.equal(text(page.window, '#flow-fault'), refusal.body.error);
  assert.equal(text(page.window, '#notice'), refusal.body.error);
  assert.equal(field(page.window, '#flow-value').value, '5');
  assert.ok(all(page.window, `${CHIP} text`).every((one) => one === 'reviews 2'));
});

test('a limit that is not a whole number in its range is not sent', async () => {
  const page = await onFlow({ '/api/do': () => ({ body: { text: 'x' } }) });
  await click(page.window, CHIP);
  type(page.window, { '#flow-value': '2.5' });
  await send(page.window, '#flow-editing');
  type(page.window, { '#flow-value': '' });
  await send(page.window, '#flow-editing');
  assert.deepEqual(page.sent('/api/do'), []);
  assert.equal(text(page.window, '#flow-fault'), 'write a whole number from 0 to 10');
});

test('Reset returns a policy limit to its default, and a limit of the drive has no Reset', async () => {
  const page = await onFlow({ '/api/do': () => ({ body: { text: 'ok' } }) });
  await click(page.window, CHIP);
  assert.ok(shown(page.window, '#flow-reset'));
  await click(page.window, '#flow-reset');
  assert.deepEqual(page.sent('/api/do'), [{ folder: SHOP, verb: 'policy', arguments: { reset: ['reviews'] } }]);
  await click(page.window, '.flow-chip[data-key="agents"]');
  assert.ok(!shown(page.window, '#flow-reset'));
});

test('the limits of the drive go through the drive verb, the check time under its own name', async () => {
  const page = await onFlow({ '/api/do': () => ({ body: { text: 'ok' } }) });
  await click(page.window, '.flow-chip[data-key="agents"]');
  type(page.window, { '#flow-value': '4' });
  await send(page.window, '#flow-editing');
  await click(page.window, '.flow-chip[data-key="check_seconds"]');
  type(page.window, { '#flow-value': '90' });
  await send(page.window, '#flow-editing');
  await click(page.window, '.flow-chip[data-key="runs"]');
  type(page.window, { '#flow-value': '12' });
  await send(page.window, '#flow-editing');
  assert.deepEqual(
    page.sent('/api/do').map((sent) => [sent['verb'], sent['arguments']]),
    [
      ['drive', { agents: 4 }],
      ['drive', { 'check-seconds': 90 }],
      ['drive', { runs: 12 }],
    ],
  );
});

test('the minutes of a role go through the role route and reach the roles panel', async () => {
  /** @type {Route} */
  const kept = (body) => ({
    body: {
      name: body['name'],
      summary: 'Adds the next steps',
      when: '',
      model: '',
      arguments: '',
      actions: '',
      minutes: Number(body['minutes']),
      prompt: '',
      edited: true,
    },
  });
  const page = await onFlow({ '/api/role': kept });
  await click(page.window, '.flow-box[data-id="role:plan"] .flow-chip[data-key="minutes"]');
  assert.equal(field(page.window, '#flow-value').value, '5');
  type(page.window, { '#flow-value': '9' });
  await send(page.window, '#flow-editing');
  assert.deepEqual(page.sent('/api/role'), [{ folder: SHOP, name: 'plan', minutes: '9' }]);
  assert.ok(!shown(page.window, '#flow-editing'));
  assert.equal(page.sent('/api/flow').length, 2);
});

test('a role file that refuses its minutes shows the reason in the editor', async () => {
  const refusal = { status: 422, body: { error: 'minutes must be from 1 to 240', code: 'argument' } };
  const page = await onFlow({ '/api/role': () => refusal });
  await click(page.window, '.flow-box[data-id="role:plan"] .flow-chip[data-key="minutes"]');
  await send(page.window, '#flow-editing');
  assert.equal(text(page.window, '#flow-fault'), refusal.body.error);
});

test('a click on a role opens the existing role editor, and on any other box opens nothing', async () => {
  const page = await onFlow();
  await click(page.window, '#settings-close');
  await click(page.window, '.flow-box[data-id="role:plan"] .flow-head');
  assert.ok(shown(page.window, '#settings-roles'));
  assert.ok(/** @type {HTMLDialogElement} */ (/** @type {unknown} */ (needed(page.window, '#settings'))).open);
  assert.ok(shown(page.window, '#roling'));
  await click(page.window, '#settings-close');
  assert.equal(text(page.window, '#role-title'), 'Role plan: Adds the next steps');
  await click(page.window, '#tab-flow');
  await click(page.window, '.flow-box[data-id="state:held"] .flow-head');
  assert.equal(text(page.window, '#role-title'), 'Role plan: Adds the next steps');
});

test('a role the project has no file for opens nothing', async () => {
  const page = await onFlow();
  await click(page.window, '.flow-box[data-id="role:tidy"] .flow-head');
  assert.ok(!shown(page.window, '#roling'));
});

test('the follows overlay is off at first and draws an arc with its count and mean gap when switched on', async () => {
  const seen = [
    { from: 'work', to: 'review', count: 9, meanGapSeconds: 30 },
    { from: 'review', to: 'work', count: 1, meanGapSeconds: 90 },
  ];
  const page = await onFlow();
  page.held.flowing = { ...STILL, stats: { ...STILL.stats, transitions: seen } };
  page.held.now = sample.now + 10;
  await page.tick();
  assert.equal(page.window.document.querySelectorAll('.flow-arc').length, 0);
  assert.equal(needed(page.window, '#flow-follows').getAttribute('aria-pressed'), 'false');
  await click(page.window, '#flow-follows');
  assert.equal(needed(page.window, '#flow-follows').getAttribute('aria-pressed'), 'true');
  assert.deepEqual(all(page.window, '.flow-arc-label'), ['9 · 30 s', '1 · 1 min 30 s']);
  assert.equal(page.window.document.querySelectorAll('.flow-arc').length, 2);
  await click(page.window, '#flow-follows');
  assert.equal(page.window.document.querySelectorAll('.flow-arc').length, 0);
});

test('the playbooks are listed with the default marked and each told by what it holds', async () => {
  const page = await onFlow();
  page.held.flowing = { ...STILL, playbooks: BOOKS };
  page.held.now = sample.now + 10;
  await page.tick();
  assert.deepEqual(all(page.window, '#flow-playbook option'), ['calm (default)', 'torn']);
  assert.equal(text(page.window, '#flow-playbook-line'), '1 limit · agents 2');
  await click(page.window, '#flow-playbook');
  field(page.window, '#flow-playbook').value = 'torn';
  page.window.document
    .getElementById('flow-playbook')
    ?.dispatchEvent(new page.window.Event('change', { bubbles: true }));
  await settle();
  assert.equal(text(page.window, '#flow-playbook-line'), BOOKS[1]?.problem);
  assert.equal(field(page.window, '#flow-apply').disabled, true);
});

test('no playbook yet says so and leaves Apply and Set as default without a target', async () => {
  const page = await onFlow();
  assert.equal(text(page.window, '#flow-playbook-line'), 'no playbook saved yet: name this setup and press Export');
  assert.equal(field(page.window, '#flow-apply').disabled, true);
  assert.equal(field(page.window, '#flow-default').disabled, true);
});

test('Export saves this setup under the typed name, and Replace stands where that name exists', async () => {
  const page = await onFlow({ '/api/do': () => ({ body: { text: 'saved' } }) });
  page.held.flowing = { ...STILL, playbooks: BOOKS };
  page.held.now = sample.now + 10;
  await page.tick();
  assert.equal(text(page.window, '#flow-export'), 'Export');
  await click(page.window, '#flow-export');
  assert.deepEqual(page.sent('/api/do'), []);
  assert.equal(text(page.window, '#notice'), 'Type a name for the playbook first, like calm.');
  type(page.window, { '#flow-name': 'busy' });
  await click(page.window, '#flow-export');
  type(page.window, { '#flow-name': 'calm' });
  page.window.document.getElementById('flow-name')?.dispatchEvent(new page.window.Event('input', { bubbles: true }));
  await settle();
  assert.equal(text(page.window, '#flow-export'), 'Replace');
  await click(page.window, '#flow-export');
  assert.deepEqual(
    page.sent('/api/do').map((sent) => sent['arguments']),
    [{ export: 'busy' }, { export: 'calm', replace: true }],
  );
});

test('Replace and Apply ask first, and when the reader declines nothing is sent', async () => {
  const page = await onFlow({ '/api/do': () => ({ body: { text: 'saved' } }) }, { confirmed: false });
  page.held.flowing = { ...STILL, playbooks: BOOKS };
  page.held.now = sample.now + 10;
  await page.tick();
  type(page.window, { '#flow-name': 'calm' });
  page.window.document.getElementById('flow-name')?.dispatchEvent(new page.window.Event('input', { bubbles: true }));
  await settle();
  await click(page.window, '#flow-export');
  await click(page.window, '#flow-apply');
  assert.deepEqual(page.sent('/api/do'), []);
});

test('Apply and Set as default act on the chosen playbook, and Apply confirms first', async () => {
  const page = await onFlow({
    '/api/do': () => ({ body: { text: 'done' } }),
    '/api/roles': () => ({ body: { roles: [], ignored: [] } }),
  });
  page.held.flowing = { ...STILL, playbooks: BOOKS };
  page.held.now = sample.now + 10;
  await page.tick();
  const before = page.sent('/api/roles').length;
  await click(page.window, '#flow-apply');
  await click(page.window, '#flow-default');
  assert.deepEqual(
    page.sent('/api/do').map((sent) => sent['arguments']),
    [{ apply: 'calm' }, { default: 'calm' }],
  );
  assert.equal(page.sent('/api/roles').length, before + 1);
});
