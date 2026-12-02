import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CURRENT, PROJECTS } from '../app.js';
import { all, BARN, click, hide, like, looking, opened, SHOP, sample, settle, shown, text } from './fake.js';

/** @typedef {import('./fake.js').Route} Route */

const STORED = { [PROJECTS]: JSON.stringify([SHOP, BARN]), [CURRENT]: SHOP };
const BOTH = { '/api/look': looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) }) };

test('a project tab opens its project, and forgetting the open one opens the next', async () => {
  const page = await opened(BOTH, { stored: STORED });
  await click(page.window, '#projects .project:last-child button:first-child');
  assert.equal(page.window.document.title, 'hypha · barn');
  assert.equal(page.host.localStorage.getItem(CURRENT), BARN);
  await click(page.window, '#projects .project:first-child button:last-child');
  assert.deepEqual(all(page.window, '#projects .project button:first-child'), ['barn']);
  assert.equal(page.window.document.title, 'hypha · barn');
  await click(page.window, '#projects .project button:last-child');
  assert.deepEqual(all(page.window, '#projects .project'), []);
  assert.equal(page.host.localStorage.getItem(CURRENT), null);
  assert.ok(!shown(page.window, '#view'));
  const calls = page.calls.length;
  await page.timers[0]?.();
  assert.equal(page.calls.length, calls);
});

test('forgetting a project that is not open keeps the open one', async () => {
  const page = await opened(BOTH, { stored: STORED });
  await click(page.window, '#projects .project:last-child button:last-child');
  assert.deepEqual(all(page.window, '#projects .project button:first-child'), ['shop']);
  assert.equal(page.window.document.title, 'hypha · shop');
  assert.ok(shown(page.window, '#view'));
});

test('a look that arrives after another project was opened is dropped', async () => {
  const armed = new Set();
  const both = looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) });
  /** @type {Route} */
  const look = (body) => {
    if (body.folder === SHOP && armed.delete('race')) {
      page.window.document
        .querySelector('#projects .project:last-child button:first-child')
        ?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
    }
    return both(body);
  };
  const page = await opened({ '/api/look': look }, { stored: STORED });
  armed.add('race');
  await page.timers[0]?.();
  await settle();
  assert.equal(page.window.document.title, 'hypha · barn');
  assert.equal(text(page.window, '#goals-body h3'), 'Cut the import time below 2 s');
});

test('polling redraws only when the project changed, and marks the new changes', async () => {
  let seen = sample;
  const page = await opened({ '/api/look': () => ({ body: seen }) });
  page.window.document.querySelector('#goals-body .goal')?.setAttribute('data-kept', 'yes');
  await page.timers[0]?.();
  assert.equal(page.timers.length, 2);
  assert.equal(page.window.document.querySelector('#goals-body .goal')?.getAttribute('data-kept'), 'yes');
  const change = { seq: 23, at: sample.now + 5, actor: 'b', entity: 't-z88t', operation: 'claim', detail: '' };
  seen = like({ seq: 23, now: sample.now + 5, changes: [change, ...sample.changes] });
  await page.timers[1]?.();
  assert.equal(page.window.document.querySelector('#goals-body .goal')?.getAttribute('data-kept'), null);
  assert.deepEqual(all(page.window, '#activity-body li.fresh .actor'), ['b']);
  assert.equal(text(page.window, '#live'), `live · change 23 · ${text(page.window, '#activity-body li .muted')}`);
});

test('polling pauses while the page is hidden, and looks again when it shows', async () => {
  const page = await opened();
  const calls = page.calls.length;
  await hide(page.window, true);
  assert.equal(page.calls.length, calls + 1);
  await page.timers[0]?.();
  assert.equal(page.calls.length, calls + 1);
  assert.equal(page.timers.length, 2);
  await hide(page.window, false);
  assert.equal(page.calls.length, calls + 2);
});

test('a look that fails while polling says the view is offline', async () => {
  const failing = new Set();
  const page = await opened({
    '/api/look': () => (failing.has('look') ? { status: 502, broken: true } : { body: sample }),
  });
  failing.add('look');
  await page.timers[0]?.();
  assert.equal(text(page.window, '#live'), 'offline: 502 Bad Gateway');
  assert.ok(shown(page.window, '#view'));
});

test('a stale button of a forgotten project draws nothing', async () => {
  const page = await opened();
  const agent = page.window.document.querySelector('#agents-body .name');
  await click(page.window, '#projects .project button:last-child');
  agent?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  await settle();
  assert.ok(!shown(page.window, '#view'));
  assert.equal(text(page.window, '#activity-body p.small'), '');
});
