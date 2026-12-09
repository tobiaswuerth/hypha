import assert from 'node:assert/strict';
import { test } from 'node:test';
import { start } from '../app.js';
import { clock } from '../model.js';
import { CURRENT } from '../projects.js';
import { BARN, fake, HERE, like, looking, opened, SHOP, sample } from './fake.js';
import { all, field, shown, text } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */

const CHECKPOINTED = /^checkpoint under 1 min ago\ndone: timed the parser/u;
const NO_PROJECT = "No project yet: type a project's folder above and click Open, or Create to start one in it.";

/**
 * @param {string} folder
 * @param {string[]} projects
 * @returns {Route}
 */
function greeting(folder, projects) {
  return () => ({ body: { folder, version: '0.1.0', projects } });
}

/**
 * @param {string} folder
 * @param {string[]} projects
 * @param {Record<string, string>} stored
 */
async function greeted(folder, projects, stored) {
  const routes = {
    '/api/hello': greeting(folder, projects),
    '/api/look': looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) }),
  };
  const page = await opened(routes, { stored });
  return page;
}

test('without its token the page says where to find it and calls nothing', async () => {
  const { host, window, calls, timers } = fake({ hash: '' });
  await start(host);
  assert.equal(text(window, '#notice'), 'Open the address that hypha serve printed, with its #token at the end.');
  assert.ok(window.document.querySelector('#notice')?.classList.contains('failed'));
  assert.deepEqual([calls.length, timers.length], [0, 0]);
});

test('the page opens the project hypha serve started in and draws every section of it', async () => {
  const { window, calls, timers, host } = await opened();
  assert.deepEqual(
    calls.map((one) => [one.path, one.body]),
    [
      ['/api/hello', {}],
      ['/api/roles', { folder: SHOP }],
      ['/api/templates', {}],
      ['/api/drive-default', {}],
      ['/api/arrangement', { folder: SHOP }],
      ['/api/look', { folder: SHOP }],
    ],
  );
  assert.deepEqual(calls[0]?.headers, [
    ['Authorization', 'Bearer token'],
    ['Content-Type', 'application/json'],
  ]);
  assert.equal(window.document.title, 'hypha · shop');
  assert.ok(shown(window, '#view'));
  assert.equal(text(window, '#live'), `live · change 22 · ${clock(sample.now)}`);
  assert.deepEqual(all(window, '#projects .project.current button'), ['shop', '×']);
  assert.equal(host.localStorage.getItem(CURRENT), SHOP);
  assert.deepEqual(all(window, '#needs-body .tag'), ['QUESTION', 'EVIDENCE', 'VERIFY', 'UNTESTED']);
  assert.deepEqual(all(window, '#needs-body .command').slice(0, 1), ['hypha update f-wy7d --refs <file#L10-20>']);
  assert.deepEqual(all(window, '#agents-body .agent .name'), ['a', 'b']);
  assert.match(text(window, '#agents-body .note'), CHECKPOINTED);
  assert.deepEqual(all(window, '#agents-body .agent:last-child .claim'), ['holds no task']);
  assert.equal(text(window, '#drive-state'), 'paused');
  assert.equal(text(window, '#drive-body'), '');
  assert.deepEqual(all(window, '#goals-body .tabs button'), ['g-z88t open · 1 running', 'g-wy7d open']);
  assert.equal(all(window, '#map-body svg.map .spot').length, 7);
  assert.equal(text(window, '#runs-body .empty').slice(0, 11), 'No run yet:');
  assert.deepEqual(all(window, '#roles-body li strong'), ['plan', 'work']);
  assert.deepEqual(all(window, '#knowledge-body .tabs .on'), ['findings 2']);
  assert.equal(all(window, '#knowledge-body li').length, 2);
  assert.equal(all(window, '#activity-body li').length, 22);
  assert.equal(all(window, '#activity-body li.fresh').length, 0);
  assert.equal(timers.length, 1);
});

test('the project opened last stays current while hypha serve still lists it', async () => {
  const page = await greeted(HERE, [SHOP, BARN], { [CURRENT]: BARN });
  assert.deepEqual(all(page.window, '#projects .project button:first-child'), ['shop', 'barn']);
  assert.deepEqual(all(page.window, '#projects .current button:first-child'), ['barn']);
  assert.equal(page.window.document.title, 'hypha · barn');
  assert.ok(!shown(page.window, '#notice'));
});

test('a project that is no longer listed gives way to the one hypha serve started in', async () => {
  const page = await greeted(`${BARN}/src`, [SHOP, BARN], { [CURRENT]: '/home/me/gone' });
  assert.equal(page.window.document.title, 'hypha · barn');
  assert.equal(page.host.localStorage.getItem(CURRENT), BARN);
});

test('where hypha serve started in no project, the first one listed opens', async () => {
  const page = await greeted('/home/me', [BARN, SHOP], {});
  assert.equal(page.window.document.title, 'hypha · barn');
});

test('a folder beside a project, with a name that starts like it, is in no project', async () => {
  const page = await greeted(`${BARN}-old/src`, [SHOP, BARN], {});
  assert.equal(page.window.document.title, 'hypha · shop');
});

test('with no project listed, the page says how to open or create one', async () => {
  const page = await greeted('/home/me', [], {});
  assert.equal(text(page.window, '#notice'), NO_PROJECT);
  assert.ok(!page.window.document.querySelector('#notice')?.classList.contains('failed'));
  assert.ok(!shown(page.window, '#view'));
  assert.deepEqual(all(page.window, '#projects .project'), []);
  assert.equal(page.timers.length, 1);
  assert.equal(field(page.window, '#folder').value, '');
});

test('the page says it is offline while hypha serve cannot be reached, and keeps trying', async () => {
  const page = fake({});
  await start(page.host);
  assert.equal(text(page.window, '#live'), 'offline: TypeError: Failed to fetch');
  assert.ok(page.window.document.querySelector('#live')?.classList.contains('offline'));
  assert.equal(page.timers.length, 1);
});

test('an answer that is no JSON is told by its status', async () => {
  const broken = fake({ routes: { '/api/hello': () => ({ status: 502, broken: true }) } });
  await start(broken.host);
  assert.equal(text(broken.window, '#live'), 'offline: 502 Bad Gateway');
});

test('a page that lacks one of its elements fails and says how to recover', async () => {
  const page = fake({ html: '<body><p id="adding"></p></body>' });
  await assert.rejects(start(page.host), {
    message: 'the page has no element #create: reload it from the address hypha serve printed',
  });
});
