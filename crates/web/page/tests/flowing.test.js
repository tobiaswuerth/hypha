import assert from 'node:assert/strict';
import { test } from 'node:test';
import { flowing } from '../api.js';

/** @typedef {import('../types.js').View} View */

test('flowing posts the folder to /api/flow with the token and answers what the server sends', async () => {
  /** @type {{ path: string, init: RequestInit }[]} */
  const sent = [];
  const answer = { nodes: [], edges: [] };
  const host = {
    /**
     * @param {string} path
     * @param {RequestInit} init
     */
    fetch: (path, init) => {
      sent.push({ path, init });
      return Promise.resolve({ ok: true, json: () => Promise.resolve({ flow: answer }) });
    },
  };
  const view = /** @type {View} */ (/** @type {unknown} */ ({ token: 'abc', host }));
  const got = await flowing(view, '/home/me/shop');
  assert.deepEqual(got, { flow: answer });
  assert.equal(sent.length, 1);
  assert.equal(sent[0]?.path, '/api/flow');
  assert.equal(sent[0]?.init.method, 'POST');
  assert.equal(sent[0]?.init.body, JSON.stringify({ folder: '/home/me/shop' }));
  assert.deepEqual(sent[0]?.init.headers, [
    ['Authorization', 'Bearer abc'],
    ['Content-Type', 'application/json'],
  ]);
});
