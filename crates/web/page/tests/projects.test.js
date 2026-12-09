import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CURRENT } from '../projects.js';
import { PLACES, SHOWS } from '../map.js';
import { clock } from '../model.js';
import { BARN, HERE, like, looking, opened, SHOP, sample } from './fake.js';
import { all, click, hide, settle, shown, text } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */

function both() {
  let listed = [SHOP, BARN];
  /** @type {Record<string, Route>} */
  const routes = {
    '/api/hello': () => ({ body: { folder: HERE, version: '0.1.0', projects: listed } }),
    '/api/look': looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) }),
    '/api/forget': (body) => {
      listed = listed.filter((each) => each !== body['folder']);
      return { body: { projects: listed } };
    },
  };
  return routes;
}

test('a project tab opens its project, and forgetting the open one opens the next', async () => {
  const page = await opened(both());
  await click(page.window, '#projects .project:last-child button:first-child');
  assert.equal(page.window.document.title, 'hypha · barn');
  assert.equal(page.host.localStorage.getItem(CURRENT), BARN);
  await click(page.window, '#projects .project:last-child button:last-child');
  assert.deepEqual(page.sent('/api/forget'), [{ folder: BARN }]);
  assert.deepEqual(all(page.window, '#projects .project button:first-child'), ['shop']);
  assert.equal(page.window.document.title, 'hypha · shop');
  assert.equal(page.host.localStorage.getItem(CURRENT), SHOP);
  await click(page.window, '#projects .project button:last-child');
  assert.deepEqual(all(page.window, '#projects .project'), []);
  assert.equal(page.host.localStorage.getItem(CURRENT), null);
  assert.ok(!shown(page.window, '#view'));
  const calls = page.calls.length;
  await page.timers[0]?.();
  assert.equal(page.calls.length, calls);
});

test('forgetting a project that is not open keeps the open one, and drops where its nodes were put and what its map folds', async () => {
  const stored = { [`${PLACES}${BARN}`]: '{"t-wy7d":[1,2]}', [`${SHOWS}${BARN}`]: '{"folded":["g-z88t"]}' };
  const page = await opened(both(), { stored });
  await click(page.window, '#projects .project:last-child button:last-child');
  assert.deepEqual(all(page.window, '#projects .project button:first-child'), ['shop']);
  assert.equal(page.window.document.title, 'hypha · shop');
  assert.ok(shown(page.window, '#view'));
  assert.equal(page.host.localStorage.getItem(`${PLACES}${BARN}`), null);
  assert.equal(page.host.localStorage.getItem(`${SHOWS}${BARN}`), null);
});

test('a project that cannot be forgotten stays, and the page says why', async () => {
  const page = await opened();
  await click(page.window, '#projects .project button:last-child');
  assert.equal(text(page.window, '#notice'), 'TypeError: Failed to fetch');
  assert.deepEqual(all(page.window, '#projects .project button:first-child'), ['shop']);
});

test('a look that arrives after another project was opened is dropped', async () => {
  const armed = new Set();
  const each = looking({ [SHOP]: sample, [BARN]: like({ project: BARN }) });
  /** @type {Route} */
  const look = (body) => {
    if (body['folder'] === SHOP && armed.delete('race')) {
      page.window.document
        .querySelector('#projects .project:last-child button:first-child')
        ?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
    }
    return each(body);
  };
  const page = await opened({ ...both(), '/api/look': look });
  armed.add('race');
  await page.timers[0]?.();
  await settle();
  assert.equal(page.window.document.title, 'hypha · barn');
  assert.deepEqual(all(page.window, '#projects .current button:first-child'), ['barn']);
});

test('polling redraws only when the project changed, and marks the new changes', async () => {
  let seen = sample;
  const page = await opened({ '/api/look': () => ({ body: seen }) });
  page.window.document.querySelector('#needs-body ul')?.setAttribute('data-kept', 'yes');
  page.window.document.querySelector('#activity-body ol')?.setAttribute('data-kept', 'yes');
  await page.timers[0]?.();
  assert.equal(page.timers.length, 2);
  assert.equal(page.window.document.querySelector('#needs-body ul')?.getAttribute('data-kept'), 'yes');
  assert.equal(page.window.document.querySelector('#activity-body ol')?.getAttribute('data-kept'), 'yes');
  const change = { seq: 23, at: sample.now + 5, actor: 'b', entity: 't-z88t', operation: 'claim', detail: '' };
  seen = like({ seq: 23, now: sample.now + 5, changes: [change, ...sample.changes] });
  await page.timers[1]?.();
  assert.equal(page.window.document.querySelector('#needs-body ul')?.getAttribute('data-kept'), 'yes');
  assert.equal(page.window.document.querySelector('#activity-body ol')?.getAttribute('data-kept'), null);
  assert.deepEqual(all(page.window, '#activity-body li.fresh .actor'), ['b']);
  assert.equal(text(page.window, '#live'), `live · change 23 · ${clock(sample.now + 5)}`);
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
  const page = await opened({ '/api/forget': () => ({ body: { projects: [] } }) });
  const agent = page.window.document.querySelector('#agents-body .name');
  await click(page.window, '#projects .project button:last-child');
  agent?.dispatchEvent(new page.window.MouseEvent('click', { bubbles: true }));
  await settle();
  assert.ok(!shown(page.window, '#view'));
  assert.equal(text(page.window, '#activity-body p.small'), '');
});
