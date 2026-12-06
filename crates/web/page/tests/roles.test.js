import assert from 'node:assert/strict';
import { test } from 'node:test';
import { opened, ROLES, SHOP } from './fake.js';
import { all, click, field, send, shown, tap, text, type } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */

const FIELDS = ['#role-model', '#role-minutes', '#role-arguments', '#role-actions', '#role-prompt'];
const NO_ROLES = { status: 422, body: { error: 'no project in /home/me/shop: run hypha init', code: 'missing' } };

/** @type {Route} */
const kept = (body) => {
  const role = ROLES.find((each) => each.name === body['name']);
  return body['reset'] === true
    ? { body: { ...role, model: '', arguments: '', edited: false } }
    : { body: { ...role, ...body, edited: true } };
};

/** @param {import('happy-dom').Window} window */
function typed(window) {
  return FIELDS.map((selector) => field(window, selector).value);
}

test('each role says when it runs, which model it takes and whether the project changed it', async () => {
  const page = await opened();
  const rows = [...page.window.document.querySelectorAll('#roles-body li')];
  assert.deepEqual(
    rows.map((row) => [...row.children].map((part) => part.textContent)),
    [
      ['plan', 'nothing is ready', "the project's model", 'Edit'],
      ['work', 'a task is ready', 'small', 'edited', 'Edit'],
    ],
  );
  assert.deepEqual(
    rows.map((row) => row.getAttribute('title')),
    ['Adds the next steps', 'Does one ready task'],
  );
});

test('Edit opens a role with what it is told, and Save keeps what was typed', async () => {
  const page = await opened({ '/api/role': kept });
  await tap(page.window, '#roles-body li:first-child', 'Edit');
  assert.ok(shown(page.window, '#roling'));
  assert.equal(text(page.window, '#role-title'), 'Role plan: Adds the next steps');
  assert.deepEqual(typed(page.window), ['', '5', '', 'show, find, add, update', 'HOW TO WORK\n- Plan only\n']);
  type(page.window, {
    '#role-model': ' big ',
    '#role-minutes': '3',
    '#role-arguments': '--slow',
    '#role-prompt': 'HOW TO WORK\n- Think\n',
  });
  await send(page.window, '#roling');
  assert.deepEqual(page.sent('/api/role'), [
    {
      folder: SHOP,
      name: 'plan',
      model: 'big',
      minutes: '3',
      arguments: '--slow',
      actions: 'show, find, add, update',
      prompt: 'HOW TO WORK\n- Think\n',
    },
  ]);
  assert.equal(text(page.window, '#notice'), 'Kept the role plan: its next run uses it.');
  assert.ok(!shown(page.window, '#roling'));
  assert.deepEqual(all(page.window, '#roles-body li:first-child span'), ['nothing is ready', 'big', 'edited']);
  assert.deepEqual(all(page.window, '#roles-body li:last-child span'), ['a task is ready', 'small', 'edited']);
});

test('Reset drops what the project changed in a role', async () => {
  const page = await opened({ '/api/role': kept });
  await tap(page.window, '#roles-body li:last-child', 'Edit');
  assert.deepEqual(typed(page.window).slice(0, 3), ['small', '8', '--fast']);
  await click(page.window, '#role-reset');
  assert.deepEqual(page.sent('/api/role'), [{ folder: SHOP, name: 'work', reset: true }]);
  assert.deepEqual(all(page.window, '#roles-body li:last-child span'), ['a task is ready', "the project's model"]);
});

test('Cancel closes the role, and a role that is refused stays open', async () => {
  const page = await opened();
  await tap(page.window, '#roles-body li:first-child', 'Edit');
  await send(page.window, '#roling');
  assert.equal(text(page.window, '#notice'), 'TypeError: Failed to fetch');
  assert.ok(shown(page.window, '#roling'));
  await click(page.window, '#role-cancel');
  assert.ok(!shown(page.window, '#roling'));
});

test('roles that cannot be read are said, and the rest of the project still shows', async () => {
  const page = await opened({ '/api/roles': () => NO_ROLES });
  assert.equal(text(page.window, '#notice'), 'no project in /home/me/shop: run hypha init');
  assert.deepEqual(all(page.window, '#roles-body li'), []);
  assert.ok(shown(page.window, '#view'));
});

test('the file of a role that was taken out is named with the fix, beside the roles that stay', async () => {
  const said =
    'the file .hypha/roles/decide.md is ignored: Hypha has no decide role any more, and the plan role does its work: delete the file';
  const page = await opened({ '/api/roles': () => ({ body: { roles: ROLES, ignored: [said] } }) });
  const rows = [...page.window.document.querySelectorAll('#roles-body li')];
  assert.equal(rows.length, ROLES.length + 1);
  assert.deepEqual(
    [...(rows.at(-1)?.children ?? [])].map((part) => part.textContent),
    ['IGNORED', said],
  );
});
