import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CURRENT, PROJECTS, start } from '../app.js';
import { clock } from '../model.js';
import { all, BARN, fake, HERE, hello, like, looking, MISSING, opened, SHOP, sample, shown, text } from './fake.js';

const CHECKPOINTED = /^checkpoint under 1 min ago\ndone: timed the parser/u;

test('without its token the page says where to find it and calls nothing', async () => {
  const { host, window, calls, timers } = fake({ hash: '' });
  await start(host);
  assert.equal(text(window, '#notice'), 'Open the address that hypha web printed, with its #token at the end.');
  assert.ok(window.document.querySelector('#notice')?.classList.contains('failed'));
  assert.deepEqual([calls.length, timers.length], [0, 0]);
});

test('the page opens the project hypha web started in and draws every section of it', async () => {
  const { window, calls, timers, host } = await opened();
  assert.deepEqual(
    calls.map((one) => [one.path, one.body]),
    [
      ['/api/hello', {}],
      ['/api/look', { folder: HERE }],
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
  assert.deepEqual(JSON.parse(host.localStorage.getItem(PROJECTS) ?? ''), [SHOP]);
  assert.equal(host.localStorage.getItem(CURRENT), SHOP);
  assert.deepEqual(all(window, '#needs-body .tag'), ['QUESTION', 'EVIDENCE', 'VERIFY', 'UNTESTED']);
  assert.deepEqual(all(window, '#needs-body .command').slice(0, 1), [
    'hypha add decision "<answer>" --link answers:q-z88t',
  ]);
  assert.deepEqual(all(window, '#agents-body .agent .name'), ['a', 'b']);
  assert.match(text(window, '#agents-body .note'), CHECKPOINTED);
  assert.deepEqual(all(window, '#agents-body .agent:last-child .claim'), ['holds no task']);
  assert.deepEqual(all(window, '#goals-body h3'), [
    'Cut the import time below 2 s',
    'Document the importer',
    'Tasks without a goal',
  ]);
  assert.deepEqual(all(window, '#goals-body .goal:first-child h4'), ['Ready 0', 'Working 1', 'Blocked 1', 'Done 1']);
  assert.deepEqual(all(window, '#goals-body .card.blocked .small'), ['after t-wy7d · import']);
  assert.equal(text(window, '#goals-body .goal:nth-child(2) .empty'), 'No tasks yet.');
  assert.deepEqual(all(window, '#knowledge-body .tabs .on'), ['findings 2']);
  assert.equal(all(window, '#knowledge-body li').length, 2);
  assert.equal(all(window, '#activity-body li').length, 22);
  assert.equal(all(window, '#activity-body li.fresh').length, 0);
  assert.equal(timers.length, 1);
});

test('a remembered project stays current, and the folder hypha web started in joins the list', async () => {
  const page = fake({
    routes: { '/api/hello': hello, '/api/look': looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) }) },
    stored: { [PROJECTS]: JSON.stringify([BARN]), [CURRENT]: BARN },
  });
  await start(page.host);
  assert.deepEqual(all(page.window, '#projects .project button:first-child'), ['barn', 'shop']);
  assert.deepEqual(all(page.window, '#projects .current button:first-child'), ['barn']);
  assert.equal(page.window.document.title, 'hypha · barn');
  assert.ok(!shown(page.window, '#notice'));
});

test('a remembered project stays current even where hypha web started in no project', async () => {
  const page = fake({
    routes: { '/api/hello': hello, '/api/look': looking({ [BARN]: like({ project: BARN }) }) },
    stored: { [PROJECTS]: JSON.stringify([BARN]), [CURRENT]: BARN },
  });
  await start(page.host);
  assert.ok(!shown(page.window, '#notice'));
  assert.equal(page.window.document.title, 'hypha · barn');
});

test('where hypha web started in no project, the page says how to open or create one', async () => {
  const page = fake({ routes: { '/api/hello': hello, '/api/look': () => MISSING } });
  await start(page.host);
  assert.equal(
    text(page.window, '#notice'),
    `No project in ${HERE} or above it: type a folder above and click Open, or Create to start one.`,
  );
  assert.ok(!shown(page.window, '#view'));
  assert.equal(page.timers.length, 1);
});

test('the page says it is offline while hypha web cannot be reached, and keeps trying', async () => {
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

test('the remembered projects are a list of folders, whatever else was stored', async () => {
  const stored = ['{broken', '{"a": 1}', JSON.stringify([BARN, 7])];
  const tabs = await Promise.all(
    stored.map(async (projects) => {
      const page = fake({ hash: '', stored: { [PROJECTS]: projects } });
      await start(page.host);
      return all(page.window, '#projects .project button:first-child');
    }),
  );
  assert.deepEqual(tabs, [[], [], ['barn']]);
});

test('a page that lacks one of its elements fails and says how to recover', async () => {
  const page = fake({ html: '<body><p id="adding"></p></body>' });
  await assert.rejects(start(page.host), {
    message: 'the page has no element #create: reload it from the address hypha web printed',
  });
});
