import assert from 'node:assert/strict';
import { test } from 'node:test';
import { BARN, entering, like, looking, MISSING, opened, SHOP, sample } from './fake.js';
import { all, click, create, field, press, settle, shown, submit, text } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('./fake.js').Reply} Reply */

const STOPPED = 'stopped: run hypha serve to start the view and the scheduler again';
const RUNNING = like({ runs: [{ name: 'a', command: 'agent', startedAt: sample.now, stop: false, minutes: 5 }] });

test('a folder typed in opens its project, and an empty one is asked for', async () => {
  const page = await opened();
  await submit(page.window, '   ');
  assert.equal(text(page.window, '#notice'), 'Type a folder first, like C:\\work\\shop or /home/me/shop.');
  await submit(page.window, `  ${SHOP}/docs  `);
  assert.deepEqual(page.sent('/api/open'), [{ folder: `${SHOP}/docs` }]);
  assert.ok(!shown(page.window, '#notice'));
  assert.equal(field(page.window, '#folder').value, '');
  assert.equal(page.calls.at(-1)?.body['folder'], SHOP);
});

test('a folder without a project is offered to be created, and other refusals are said as they are', async () => {
  /** @type {Route} */
  const open = (body) =>
    body['folder'] === BARN
      ? MISSING
      : { status: 401, body: { error: 'open the address hypha serve printed, with its #token' } };
  const page = await opened({ '/api/open': open });
  await submit(page.window, BARN);
  assert.equal(
    text(page.window, '#notice'),
    `no project in ${BARN} or above it\nClick Create to start a project in ${BARN}.`,
  );
  assert.equal(field(page.window, '#folder').value, BARN);
  await submit(page.window, '/home/me/void');
  assert.equal(text(page.window, '#notice'), 'open the address hypha serve printed, with its #token');
});

const PLAYBOOK =
  'the default playbook fast was not applied: no playbook fast: fix it, then run hypha playbook --apply fast';

test('create starts a project in the folder typed in, opens it and says what was created', async () => {
  /** @type {Route} */
  const init = (body) =>
    body['folder'] === BARN
      ? {
          body: {
            text: `created the project in ${BARN}\nSTORE  ok\n${PLAYBOOK}\ntook your default scheduler setup: x\nPUT AGENTS TO WORK  then Start`,
          },
        }
      : { status: 422, body: { error: `${SHOP} already holds a project`, code: 'exists' } };
  const page = await opened({
    '/api/look': looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) }),
    '/api/open': entering([SHOP, BARN]),
    '/api/do': init,
  });
  await create(page.window, '');
  assert.equal(text(page.window, '#notice'), 'Type the folder to create the project in first.');
  await create(page.window, SHOP);
  assert.equal(text(page.window, '#notice'), `${SHOP} already holds a project`);
  await create(page.window, BARN);
  assert.deepEqual(page.sent('/api/do').at(-1), { folder: BARN, verb: 'init', arguments: {} });
  assert.equal(
    text(page.window, '#notice'),
    `created the project in ${BARN}\n${PLAYBOOK}\ntook your default scheduler setup: x`,
  );
  assert.equal(page.window.document.querySelector('#notice')?.getAttribute('title'), 'Press to close');
  assert.deepEqual(all(page.window, '#projects .current button:first-child'), ['barn']);
});

test('stop asks first, then stops the view and its polling', async () => {
  const declined = await opened({}, { confirmed: false });
  await click(declined.window, '#stop');
  assert.deepEqual(declined.sent('/api/quit'), []);
  assert.deepEqual(declined.asked, [
    'Stop hypha serve? This view closes and no further agent starts, and an agent still at work may be ended with it: pause first, and stop once the agents are done, to let them finish.',
  ]);
  const failing = await opened();
  await click(failing.window, '#stop');
  assert.equal(text(failing.window, '#notice'), 'TypeError: Failed to fetch');
  const page = await opened({ '/api/quit': () => ({ body: { text: STOPPED } }) });
  await click(page.window, '#stop');
  assert.equal(text(page.window, '#live'), 'stopped');
  assert.equal(text(page.window, '#notice'), STOPPED);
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
    '/api/quit': () => ({ body: { text: STOPPED } }),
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
  const show = (body) => ({ body: { text: `${String(body['id'])} task claimed\nlinks out  part_of g-z88t` } });
  const page = await opened({ '/api/show': show });
  await click(page.window, '#settings-close');
  await click(page.window, '#agents-body .claim .id');
  assert.ok(shown(page.window, '#detail'));
  assert.equal(text(page.window, '#detail-title'), 't-wy7d');
  assert.deepEqual(page.sent('/api/show'), [{ folder: SHOP, id: 't-wy7d' }]);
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
  assert.deepEqual(page.copied, ['hypha update f-wy7d --refs <file#L10-20>']);
  assert.equal(text(page.window, '#live'), 'copied the command');
  const denied = await opened({}, { copying: false });
  await click(denied.window, '#needs-body .command');
  assert.equal(text(denied.window, '#live'), 'could not copy: select the command and copy it by hand');
});

test('stopping an agent asks first, ends its command through the view, and says when it cannot', async () => {
  const look = () => ({ body: RUNNING });
  const declined = await opened({ '/api/look': look }, { confirmed: false });
  await click(declined.window, '#agents-body .halt');
  assert.deepEqual(declined.sent('/api/do'), []);
  const failing = await opened({ '/api/look': look });
  await click(failing.window, '#agents-body .halt');
  assert.equal(text(failing.window, '#notice'), 'TypeError: Failed to fetch');
  const asked = "asked a's run to stop: its command ends within seconds";
  const page = await opened({ '/api/look': look, '/api/do': () => ({ body: { text: asked } }) });
  const looks = page.sent('/api/look').length;
  await click(page.window, '#agents-body .halt');
  assert.deepEqual(page.sent('/api/do'), [{ folder: SHOP, verb: 'stop', arguments: { name: 'a' } }]);
  assert.equal(text(page.window, '#notice'), asked);
  assert.equal(page.sent('/api/look').length, looks + 1);
});
