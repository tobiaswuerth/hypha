import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clock } from '../model.js';
import { like, opened, SHOP, sample } from './fake.js';
import { choose, click, field, needed, send, settle, shown, text, type } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('../types.js').Snapshot} Snapshot */

const DRIVEN = { agents: 3, command: 'agent {brief}', model: 'small', on: true, runs: 30, spent: 4, checkSeconds: 120 };
const ON = like({ drive: { ...DRIVEN, said: 'started a4', saidAt: sample.now } });
const KEPT = { body: { text: 'the scheduler is paused: 2 agents at once, 10 runs per start' } };
const FIELDS = ['#command', '#model', '#runs', '#check-seconds'];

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

/** @param {{ sent: (path: string) => Record<string, unknown>[] }} page */
function argued(page) {
  return page.sent('/api/do').map((sent) => sent['arguments']);
}

test('the bar says whether the scheduler is on, how many work of how many wanted and the runs spent, and what it said last on a press', async () => {
  const page = await driven(ON);
  assert.equal(text(page.window, '#drive-state'), 'on');
  assert.equal(needed(page.window, '#drive-state').getAttribute('title'), `${clock(sample.now)} started a4`);
  assert.equal(text(page.window, '#spent'), '4 of 30 runs spent');
  assert.equal(text(page.window, '#crew'), '0 of 3 at work: more start when more work is due');
  assert.equal(field(page.window, '#agents').value, '3');
  assert.deepEqual([shown(page.window, '#start'), shown(page.window, '#pause')], [false, true]);
  assert.equal(shown(page.window, '#drive-said'), false);
  await click(page.window, '#drive-state');
  assert.equal(text(page.window, '#drive-said'), `${clock(sample.now)} started a4`);
  assert.equal(needed(page.window, '#drive-state').getAttribute('aria-expanded'), 'true');
  await click(page.window, '#drive-state');
  assert.equal(shown(page.window, '#drive-said'), false);
  const paused = await driven(sample);
  assert.equal(text(paused.window, '#drive-state'), 'paused');
  assert.equal(needed(paused.window, '#drive-state').getAttribute('title'), 'The scheduler has said nothing yet');
  assert.deepEqual([shown(paused.window, '#start'), shown(paused.window, '#pause')], [true, false]);
  assert.equal(shown(paused.window, '#cockpit'), true);
});

test('Start and Pause send only themselves, and a step or a typed number of agents is saved at once and shown at once', async () => {
  const page = await driven(ON, { '/api/do': () => KEPT });
  await click(page.window, '#start');
  assert.equal(text(page.window, '#notice'), 'Started: agents start as work is due.');
  await click(page.window, '#pause');
  assert.equal(text(page.window, '#notice'), 'Paused: no further agent starts, and those at work finish their job.');
  await click(page.window, '#notice');
  await click(page.window, '#more');
  assert.equal(shown(page.window, '#notice'), false);
  assert.equal(field(page.window, '#agents').value, '4');
  await click(page.window, '#fewer');
  await choose(page.window, '#agents', '7');
  for (let times = 0; times < 8; times += 1) {
    await click(page.window, '#fewer');
  }
  assert.deepEqual(argued(page), [
    { start: true },
    { pause: true },
    { agents: 4 },
    { agents: 3 },
    { agents: 7 },
    { agents: 6 },
    { agents: 5 },
    { agents: 4 },
    { agents: 3 },
    { agents: 2 },
    { agents: 1 },
  ]);
  assert.equal(field(page.window, '#agents').value, '1');
  field(page.window, '#agents').value = '16';
  await click(page.window, '#more');
  assert.equal(argued(page).length, 11);
  field(page.window, '#agents').value = '15';
  await click(page.window, '#more');
  await choose(page.window, '#agents', '16');
  assert.deepEqual(argued(page).slice(11), [{ agents: 16 }, { agents: 16 }]);
});

test('a change of agents the project refuses says why in the bar', async () => {
  const refused = { status: 422, body: { error: 'no project in /home/me/shop: run hypha init', code: 'missing' } };
  const page = await driven(ON, { '/api/do': () => refused });
  await click(page.window, '#more');
  assert.equal(text(page.window, '#notice'), 'no project in /home/me/shop: run hypha init');
  await click(page.window, '#notice');
  await click(page.window, '#pause');
  assert.equal(text(page.window, '#notice'), 'no project in /home/me/shop: run hypha init');
});

test('a typed number out of range is not sent, says why and shows what the project holds', async () => {
  const page = await driven(ON, { '/api/do': () => KEPT });
  await choose(page.window, '#agents', '40');
  await choose(page.window, '#agents', 'x');
  await choose(page.window, '#agents', '2.5');
  await choose(page.window, '#agents', '0');
  assert.deepEqual(page.sent('/api/do'), []);
  assert.equal(text(page.window, '#notice'), 'Agents at once is a whole number from 1 to 16.');
  assert.equal(field(page.window, '#agents').value, '3');
});

test('a look that set out before a change of agents is dropped, so the bar never shows the old number again', async () => {
  /** @type {{ release: () => void, phase: string }} */
  const held = { release: () => undefined, phase: 'first' };
  const fresh = like({ drive: { ...ON.drive, agents: 4 }, seq: 91 });
  const stale = like({ drive: { ...ON.drive, agents: 3 }, seq: 90 });
  /** @type {Route} */
  const look = () => {
    if (held.phase === 'hold') {
      return new Promise((resolve) => {
        held.release = () => resolve({ body: stale });
      });
    }
    return { body: held.phase === 'first' ? ON : fresh };
  };
  const page = await opened({ '/api/look': look, '/api/do': () => KEPT });
  held.phase = 'hold';
  const ticking = page.timers[0]?.();
  await settle();
  held.phase = 'after';
  await click(page.window, '#more');
  assert.equal(field(page.window, '#agents').value, '4');
  held.release();
  await ticking;
  assert.equal(field(page.window, '#agents').value, '4');
  assert.deepEqual(argued(page), [{ agents: 4 }]);
});

test('the agents field follows the project again once it loses the focus without a change', async () => {
  const page = await driven(ON);
  const agents = field(page.window, '#agents');
  agents.focus();
  agents.dispatchEvent(new page.window.FocusEvent('focus'));
  page.seen.now = like({ drive: { ...ON.drive, agents: 5 }, seq: 33 });
  await page.timers[0]?.();
  assert.equal(agents.value, '3');
  agents.blur();
  agents.dispatchEvent(new page.window.FocusEvent('blur'));
  assert.equal(agents.value, '5');
  assert.deepEqual(page.sent('/api/do'), []);
  agents.dispatchEvent(new page.window.FocusEvent('focus'));
  agents.value = '9';
  agents.dispatchEvent(new page.window.FocusEvent('blur'));
  assert.equal(agents.value, '9');
});

test('the agents field keeps what is typed while it has the focus, and a look sets it otherwise', async () => {
  const page = await driven(ON);
  const agents = field(page.window, '#agents');
  agents.focus();
  agents.value = '9';
  page.seen.now = like({ drive: { ...ON.drive, spent: 5 }, seq: 31 });
  await page.timers[0]?.();
  assert.equal(agents.value, '9');
  agents.blur();
  page.seen.now = like({ drive: { ...ON.drive, spent: 6 }, seq: 32 });
  await page.timers[0]?.();
  assert.equal(agents.value, '3');
});

test('Save in the settings keeps the command, the model, the runs and the check time, and an empty command is left as it is', async () => {
  const page = await driven(ON, { '/api/do': () => KEPT });
  await click(page.window, '#settings-open');
  assert.deepEqual(typed(page.window), ['agent {brief}', 'small', '30', '120']);
  type(page.window, { '#command': ' other {file} ', '#model': 'big', '#runs': '10', '#check-seconds': '60' });
  await send(page.window, '#driving');
  type(page.window, { '#command': ' ' });
  await send(page.window, '#driving');
  assert.deepEqual(page.sent('/api/do'), [
    {
      folder: SHOP,
      verb: 'drive',
      arguments: { command: 'other {file}', model: 'big', runs: 10, 'check-seconds': 60 },
    },
    { folder: SHOP, verb: 'drive', arguments: { model: 'big', runs: 10, 'check-seconds': 60 } },
  ]);
  assert.equal(text(page.window, '#driving-told'), 'Kept the scheduler settings.');
  assert.equal(shown(page.window, '#notice'), false);
});

test('what is typed into the settings survives the next look, and a reopening shows what the project holds', async () => {
  const page = await driven(ON);
  await click(page.window, '#settings-open');
  type(page.window, { '#command': 'other {file}' });
  page.seen.now = like({ drive: { ...ON.drive, spent: 5 }, seq: 40 });
  await page.timers[0]?.();
  assert.equal(text(page.window, '#spent'), '5 of 30 runs spent');
  assert.deepEqual(typed(page.window), ['other {file}', 'small', '30', '120']);
  await click(page.window, '#settings-close');
  await click(page.window, '#settings-open');
  assert.deepEqual(typed(page.window), ['agent {brief}', 'small', '30', '120']);
});

test('settings that are refused stay as typed, and the page says why', async () => {
  const refused = { status: 422, body: { error: 'the command names no {brief} or {file}: add one', code: 'invalid' } };
  const page = await driven(sample, { '/api/do': () => refused });
  type(page.window, { '#command': 'agent' });
  await send(page.window, '#driving');
  assert.equal(text(page.window, '#driving-told'), 'the command names no {brief} or {file}: add one');
  assert.equal(shown(page.window, '#notice'), false);
  page.seen.now = like({ seq: 23 });
  await page.timers[0]?.();
  assert.deepEqual(typed(page.window), ['agent', '', '30', '120']);
});

test('no label wraps a button, so that a click on its words presses nothing', async () => {
  const page = await driven(sample);
  assert.equal(page.window.document.querySelectorAll('label button').length, 0);
});
