import assert from 'node:assert/strict';
import { test } from 'node:test';
import { like, opened, sample } from './fake.js';
import { text } from './dom.js';

/** @typedef {import('./fake.js').Reply} Reply */

const LIVE = `live · change ${sample.seq}`;

/** @returns {{ now: Reply }} */
function starting() {
  return { now: { body: sample } };
}

/** @param {{ now: Reply }} answers */
function looking(answers) {
  return () => answers.now;
}

test('the first look names nothing, and the next ones the seq and stamp of the last full answer', async () => {
  const answers = starting();
  const page = await opened({ '/api/look': looking(answers) });
  answers.now = { body: like({ seq: sample.seq + 1, stamp: 'next' }) };
  await page.timers[0]?.();
  await page.timers[1]?.();
  const [first, second, third] = page.sent('/api/look');
  assert.deepEqual(Object.keys(first ?? {}), ['folder']);
  assert.deepEqual(second, { folder: first?.['folder'], seq: sample.seq, stamp: sample.stamp });
  assert.deepEqual(third, { folder: first?.['folder'], seq: sample.seq + 1, stamp: 'next' });
});

test('an unchanged answer keeps what the page shows and says the view is live again', async () => {
  const answers = starting();
  const page = await opened({ '/api/look': looking(answers) });
  const shown = () => page.window.document.querySelector('#view')?.innerHTML;
  const before = shown();
  answers.now = { status: 502, broken: true };
  await page.timers[0]?.();
  assert.equal(text(page.window, '#live'), 'offline: 502 Bad Gateway');
  answers.now = { body: { unchanged: true, seq: sample.seq } };
  await page.timers[0]?.();
  assert.ok(text(page.window, '#live').startsWith(LIVE), text(page.window, '#live'));
  assert.equal(page.window.document.querySelector('#live')?.classList.contains('offline'), false);
  assert.equal(shown(), before);
});

test('a full answer after an unchanged one paints what changed', async () => {
  const answers = starting();
  const page = await opened({ '/api/look': looking(answers) });
  answers.now = { body: { unchanged: true, seq: sample.seq } };
  await page.timers[0]?.();
  answers.now = { body: like({ seq: sample.seq + 1, stamp: 'next', ready: [] }) };
  await page.timers[0]?.();
  assert.ok(text(page.window, '#live').startsWith(`live · change ${sample.seq + 1}`), text(page.window, '#live'));
});
