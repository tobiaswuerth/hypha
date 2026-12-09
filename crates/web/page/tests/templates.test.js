import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened, sample, TEMPLATES } from './fake.js';
import { choose, click, field, send, shown, text } from './dom.js';

const KEPT = { body: { text: 'kept' } };

/** @param {import('happy-dom').Window} window */
function options(window) {
  return [...window.document.querySelectorAll('#template option')].map((one) => one.getAttribute('value'));
}

/** @param {string} command */
function commanding(command) {
  return like({ drive: { ...sample.drive, command } });
}

/**
 * @param {string} command
 * @param {Record<string, import('./fake.js').Route>} routes
 */
async function setup(command, routes = {}) {
  const page = await opened({ '/api/look': () => ({ body: commanding(command) }), ...routes });
  await click(page.window, '#settings-open');
  return page;
}

test('Setup offers each template of the file and other', async () => {
  const page = await setup('');
  assert.deepEqual(options(page.window), ['alpha', 'beta', 'other']);
  assert.deepEqual(page.sent('/api/templates'), [{}]);
});

test('a command that matches no template selects other and shows the field', async () => {
  const page = await setup('mine {brief}');
  assert.equal(field(page.window, '#template').value, 'other');
  assert.equal(field(page.window, '#command').value, 'mine {brief}');
  assert.equal(shown(page.window, '#command-field'), true);
  assert.equal(shown(page.window, '#template-command'), false);
});

test('a command that matches a template selects it and shows the command under it', async () => {
  const page = await setup(TEMPLATES[1]?.command ?? '');
  assert.equal(field(page.window, '#template').value, 'beta');
  assert.equal(shown(page.window, '#command-field'), false);
  assert.equal(text(page.window, '#template-command'), 'beta -p {brief}');
});

test('choosing a template fills the command, and Save sends it', async () => {
  const page = await setup('mine {brief}', { '/api/do': () => KEPT });
  await choose(page.window, '#template', 'alpha');
  assert.equal(field(page.window, '#command').value, 'alpha run {brief} --model {model}');
  assert.equal(shown(page.window, '#command-field'), false);
  assert.equal(text(page.window, '#template-command'), 'alpha run {brief} --model {model}');
  await send(page.window, '#driving');
  const sent = page.sent('/api/do').map((one) => one['arguments']);
  assert.deepEqual(sent, [{ command: 'alpha run {brief} --model {model}', model: '', runs: 30, 'check-seconds': 120 }]);
});

test('choosing other shows the field with the command it holds, to edit by hand', async () => {
  const page = await setup(TEMPLATES[0]?.command ?? '', { '/api/do': () => KEPT });
  await choose(page.window, '#template', 'other');
  assert.equal(shown(page.window, '#command-field'), true);
  assert.equal(field(page.window, '#command').value, 'alpha run {brief} --model {model}');
  field(page.window, '#command').value = 'alpha run {brief} --model {model} --fast';
  await send(page.window, '#driving');
  const sent = page.sent('/api/do').map((one) => one['arguments']);
  assert.deepEqual(sent, [
    { command: 'alpha run {brief} --model {model} --fast', model: '', runs: 30, 'check-seconds': 120 },
  ]);
});

test('a refused file leaves the built-in templates in the list and says what to fix', async () => {
  const problem = 'templates.txt line 1: fix it';
  const page = await setup('mine {brief}', { '/api/templates': () => ({ body: { templates: TEMPLATES, problem } }) });
  assert.deepEqual(options(page.window), [...TEMPLATES.map((one) => one.name), 'other']);
  assert.equal(text(page.window, '#notice'), problem);
});

test('a failed call for the templates leaves other alone and says why', async () => {
  const refusal = { status: 500, body: { error: 'broken', code: 'storage' } };
  const page = await setup('mine {brief}', { '/api/templates': () => refusal });
  assert.deepEqual(options(page.window), ['other']);
  assert.equal(text(page.window, '#notice'), 'broken');
  assert.equal(field(page.window, '#command').value, 'mine {brief}');
});
