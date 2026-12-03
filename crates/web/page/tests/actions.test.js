import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  all,
  BARN,
  click,
  create,
  hello,
  launch,
  like,
  looking,
  MISSING,
  opened,
  press,
  SHOP,
  sample,
  settle,
  shown,
  submit,
  text,
} from './fake.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('./fake.js').Reply} Reply */

test('a folder typed in opens its project, and an empty one is asked for', async () => {
  const page = await opened();
  await submit(page.window, '   ');
  assert.equal(text(page.window, '#notice'), 'Type a folder first, like C:\\work\\shop or /home/me/shop.');
  await submit(page.window, `  ${SHOP}/docs  `);
  assert.equal(page.calls.at(-2)?.body.folder, `${SHOP}/docs`);
  assert.ok(!shown(page.window, '#notice'));
});

test('a folder without a project is offered to be created, and other refusals are said as they are', async () => {
  /** @type {Route} */
  const look = (body) => {
    if (body.folder === BARN) {
      return MISSING;
    }
    if (body.folder === '/home/me/void') {
      return { status: 401, body: { error: 'open the address hypha web printed, with its #token' } };
    }
    return { body: sample };
  };
  const page = await opened({ '/api/look': look });
  await submit(page.window, BARN);
  assert.equal(
    text(page.window, '#notice'),
    `no project in ${BARN} or above it\nClick Create to start a project in ${BARN}.`,
  );
  await submit(page.window, '/home/me/void');
  assert.equal(text(page.window, '#notice'), 'open the address hypha web printed, with its #token');
});

test('create starts a project in the folder typed in, shows how to set up the agents, and opens it', async () => {
  /** @type {Route} */
  const init = (body) =>
    body.folder === BARN
      ? { body: { text: `created the project in ${BARN}` } }
      : { status: 422, body: { error: `${SHOP} already holds a project`, code: 'exists' } };
  const page = await opened({
    '/api/look': looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) }),
    '/api/init': init,
  });
  await create(page.window, '');
  assert.equal(text(page.window, '#notice'), 'Type the folder to create the project in first.');
  await create(page.window, SHOP);
  assert.equal(text(page.window, '#notice'), `${SHOP} already holds a project`);
  await create(page.window, BARN);
  assert.equal(text(page.window, '#notice'), `created the project in ${BARN}`);
  assert.deepEqual(all(page.window, '#projects .current button:first-child'), ['barn']);
});

test('stop asks first, then stops the view and its polling', async () => {
  const declined = await opened({}, { confirmed: false });
  await click(declined.window, '#stop');
  assert.ok(!declined.calls.some((one) => one.path === '/api/quit'));
  const failing = await opened();
  await click(failing.window, '#stop');
  assert.equal(text(failing.window, '#notice'), 'TypeError: Failed to fetch');
  const page = await opened({
    '/api/quit': () => ({ body: { text: 'stopped: run hypha web to start the view again' } }),
  });
  await click(page.window, '#stop');
  assert.equal(text(page.window, '#live'), 'stopped');
  assert.equal(text(page.window, '#notice'), 'stopped: run hypha web to start the view again');
  const before = page.calls.length;
  await page.timers[0]?.();
  assert.equal(page.calls.length, before);
  assert.equal(page.timers.length, 1);
});

/**
 * @param {boolean} answered
 * @returns {Promise<string>}
 */
async function stoppedWhileLooking(answered) {
  /** @type {{ resolve: (reply: Reply) => void, reject: (failure: Error) => void }[]} */
  const held = [];
  /** @type {Route} */
  let answering = looking({ [SHOP]: sample });
  const page = await opened({
    '/api/look': (body) => answering(body),
    '/api/quit': () => ({ body: { text: 'stopped: run hypha web to start the view again' } }),
  });
  answering = () =>
    new Promise((resolve, reject) => {
      held.push({ resolve, reject });
    });
  const ticking = page.timers[0]?.();
  await settle();
  await click(page.window, '#stop');
  const [look] = held;
  if (answered) {
    look?.resolve({ body: sample });
  } else {
    look?.reject(new TypeError('Failed to fetch'));
  }
  await ticking;
  return text(page.window, '#live');
}

test('a look still on its way when the view stops leaves the view stopped', async () => {
  assert.equal(await stoppedWhileLooking(true), 'stopped');
  assert.equal(await stoppedWhileLooking(false), 'stopped');
});

test('an id shows its node in the side panel, whose ids lead on, and the panel closes', async () => {
  /** @type {Route} */
  const show = (body) => ({ body: { text: `${String(body.id)} task claimed\nlinks out  part_of g-z88t` } });
  const page = await opened({ '/api/show': show, '/api/hello': hello });
  await click(page.window, '#goals-body .card.working .id');
  assert.ok(shown(page.window, '#detail'));
  assert.equal(text(page.window, '#detail-title'), 't-wy7d');
  assert.equal(page.calls.at(-1)?.body.folder, SHOP);
  await click(page.window, '#detail-text .id:last-of-type');
  assert.equal(text(page.window, '#detail-title'), 'g-z88t');
  await press(page.window, 'Enter');
  assert.ok(shown(page.window, '#detail'));
  await press(page.window, 'Escape');
  assert.ok(!shown(page.window, '#detail'));
  await click(page.window, '#needs-body .id');
  assert.equal(text(page.window, '#detail-title'), 'q-z88t');
  await click(page.window, '#close');
  assert.ok(!shown(page.window, '#detail'));
});

test('a node that cannot be shown says why, and the notice closes when clicked', async () => {
  const page = await opened({ '/api/show': () => ({ status: 502, broken: true }) });
  await click(page.window, '#needs-body .id');
  assert.equal(text(page.window, '#notice'), '502 Bad Gateway');
  await click(page.window, '#notice');
  assert.ok(!shown(page.window, '#notice'));
});

test('a command copies to the clipboard, and says when it cannot', async () => {
  const page = await opened();
  await click(page.window, '#needs-body .command');
  assert.deepEqual(page.copied, ['hypha add decision "<answer>" --link answers:q-z88t']);
  assert.equal(text(page.window, '#live'), 'copied the command');
  const denied = await opened({}, { copying: false });
  await click(denied.window, '#needs-body .command');
  assert.equal(text(denied.window, '#live'), 'could not copy: select the command and copy it by hand');
});

test('a new agent needs a name, starts through the view, and says when it cannot', async () => {
  /** @type {Route} */
  const started = (body) => ({
    body: { text: `started ${String(body.name)} in a new terminal: it runs agent until hypha stop a ends it` },
  });
  const page = await opened({ '/api/run': started });
  await launch(page.window, '   ');
  assert.equal(text(page.window, '#notice'), 'Type a name for the new agent first, like a or review-bot.');
  await launch(page.window, ' a ');
  assert.equal(text(page.window, '#notice'), 'started a in a new terminal: it runs agent until hypha stop a ends it');
  assert.deepEqual(page.calls.find((one) => one.path === '/api/run')?.body, { folder: SHOP, name: 'a' });
  assert.equal(/** @type {HTMLInputElement | null} */ (page.window.document.querySelector('#agent-name'))?.value, '');
  const failing = await opened();
  await launch(failing.window, 'a');
  assert.equal(text(failing.window, '#notice'), 'TypeError: Failed to fetch');
});

test('stopping an agent asks first, and says when it cannot', async () => {
  const running = like({ runs: [{ name: 'a', command: 'agent', startedAt: sample.now, stop: false }] });
  const declined = await opened({ '/api/look': () => ({ body: running }) }, { confirmed: false });
  await click(declined.window, '#agents-body .halt');
  assert.ok(!declined.calls.some((one) => one.path === '/api/stop'));
  const failing = await opened({ '/api/look': () => ({ body: running }) });
  await click(failing.window, '#agents-body .halt');
  assert.equal(text(failing.window, '#notice'), 'TypeError: Failed to fetch');
});
