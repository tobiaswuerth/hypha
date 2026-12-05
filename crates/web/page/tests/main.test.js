import assert from 'node:assert/strict';
import { test } from 'node:test';
import { text } from './dom.js';
import { fake } from './fake.js';

test('the entry module starts the page on the window it is loaded in', async () => {
  const { host, window } = fake({ hash: '' });
  Object.defineProperty(globalThis, 'document', { value: host.document, configurable: true });
  Object.defineProperty(globalThis, 'location', { value: host.location, configurable: true });
  Object.defineProperty(globalThis, 'localStorage', { value: host.localStorage, configurable: true });
  await import('../main.js');
  assert.equal(text(window, '#notice'), 'Open the address that hypha serve printed, with its #token at the end.');
});
