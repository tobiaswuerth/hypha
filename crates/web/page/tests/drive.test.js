import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clock } from '../model.js';
import { like, opened, SHOP, sample } from './fake.js';
import { click, field, send, shown, text, type } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const DRIVEN = { agents: 3, command: 'agent {brief}', model: 'small', on: true, runs: 30, spent: 4 };
const ON = like({ drive: { ...DRIVEN, said: 'started a4', saidAt: sample.now } });
const KEPT = { body: { text: 'the scheduler is paused: 2 agents at once, 10 runs per start' } };
const FIELDS = ['#command', '#model', '#agents', '#runs'];

/** @param {import('happy-dom').Window} window */
function typed(window) {
  return FIELDS.map((selector) => field(window, selector).value);
}

/**
 * @param {Snapshot} first
 * @param {Record<string, Route>} routes
 */
async function driven(first, routes = {}) {
  const seen = { now: first };
  const page = await opened({ '/api/look': () => ({ body: seen.now }), ...routes });
  return { ...page, seen };
}

test('the Drive panel says whether the scheduler is on and how far it is, and the Scheduler what it said last', async () => {
  const page = await driven(ON);
  assert.equal(text(page.window, '#drive-state'), 'on');
  assert.equal(text(page.window, '#spent'), '4 of 30');
  assert.equal(text(page.window, '#drive-body'), `${clock(sample.now)} started a4`);
  assert.deepEqual([shown(page.window, '#start'), shown(page.window, '#pause')], [false, true]);
  assert.deepEqual(typed(page.window), ['agent {brief}', 'small', '3', '30']);
  const paused = await driven(sample);
  assert.equal(text(paused.window, '#drive-state'), 'paused');
  assert.equal(text(paused.window, '#drive-body'), '');
  assert.deepEqual([shown(paused.window, '#start'), shown(paused.window, '#pause')], [true, false]);
});

test('what is typed into the settings survives the next look', async () => {
  const page = await driven(ON);
  type(page.window, { '#command': 'other {file}' });
  page.seen.now = like({ drive: { ...ON.drive, spent: 5 } });
  await page.timers[0]?.();
  assert.equal(text(page.window, '#spent'), '5 of 30');
  assert.deepEqual(typed(page.window), ['other {file}', 'small', '3', '30']);
});

test('Save keeps the settings, and the next look shows what the project now holds', async () => {
  const page = await driven(sample, { '/api/do': () => KEPT });
  type(page.window, { '#command': ' agent {brief} ', '#model': 'big', '#agents': '2', '#runs': '10' });
  await send(page.window, '#driving');
  const wanted = { command: 'agent {brief}', model: 'big', agents: 2, runs: 10 };
  assert.deepEqual(page.sent('/api/do'), [{ folder: SHOP, verb: 'drive', arguments: wanted }]);
  assert.equal(text(page.window, '#notice'), 'the scheduler is paused: 2 agents at once, 10 runs per start');
  page.seen.now = like({ drive: { ...sample.drive, ...wanted, agents: 2 } });
  await page.timers[0]?.();
  assert.deepEqual(typed(page.window), ['agent {brief}', 'big', '2', '10']);
});

test('an empty command is left as the project has it', async () => {
  const page = await driven(sample, { '/api/do': () => KEPT });
  await send(page.window, '#driving');
  assert.deepEqual(page.sent('/api/do'), [
    { folder: SHOP, verb: 'drive', arguments: { model: '', agents: 1, runs: 30 } },
  ]);
});

test('Start sends the settings with it, Pause only pauses, and the steps change the agents at once', async () => {
  const page = await driven(ON, { '/api/do': () => KEPT });
  await click(page.window, '#start');
  await click(page.window, '#pause');
  await click(page.window, '#more');
  await click(page.window, '#fewer');
  await click(page.window, '#fewer');
  await click(page.window, '#fewer');
  await click(page.window, '#fewer');
  const settings = { command: 'agent {brief}', model: 'small', runs: 30 };
  assert.deepEqual(
    page.sent('/api/do').map((sent) => sent['arguments']),
    [
      { ...settings, agents: 3, start: true },
      { pause: true },
      { ...settings, agents: 4 },
      { ...settings, agents: 3 },
      { ...settings, agents: 2 },
      { ...settings, agents: 1 },
      { ...settings, agents: 1 },
    ],
  );
  assert.equal(field(page.window, '#agents').value, '1');
});

test('no label wraps a button, so that a click on its words presses nothing', async () => {
  const page = await driven(sample);
  assert.equal(page.window.document.querySelectorAll('label button').length, 0);
});

test('settings that are refused stay as typed, and the page says why', async () => {
  const refused = { status: 422, body: { error: 'the command names no {brief} or {file}: add one', code: 'invalid' } };
  const page = await driven(sample, { '/api/do': () => refused });
  type(page.window, { '#command': 'agent' });
  await send(page.window, '#driving');
  assert.equal(text(page.window, '#notice'), 'the command names no {brief} or {file}: add one');
  page.seen.now = like({ seq: 23 });
  await page.timers[0]?.();
  assert.deepEqual(typed(page.window), ['agent', '', '1', '30']);
});
