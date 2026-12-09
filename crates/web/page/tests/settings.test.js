import assert from 'node:assert/strict';
import { test } from 'node:test';
import { usual } from '../tiles.js';
import { like, opened, SHOP, sample } from './fake.js';
import { click, field, needed, send, settle, shown, text, type } from './dom.js';

/** @typedef {import('happy-dom').Window} Window */
/** @typedef {import('./fake.js').Route} Route */

const COMMANDED = like({ drive: { ...sample.drive, command: 'agent {brief}', model: 'small' } });
const MINE = {
  command: 'mine {file}',
  model: null,
  agents: 2,
  runs: null,
  checkSeconds: null,
  text: 'command mine {file}, 2 agents at once',
};
const SECTIONS = ['scheduler', 'roles', 'layout', 'server'];

/** @param {Record<string, Route>} [routes] */
function commanded(routes = {}) {
  return opened({ '/api/look': () => ({ body: COMMANDED }), ...routes });
}

/** @param {Window} window */
function dialog(window) {
  return /** @type {HTMLDialogElement} */ (/** @type {unknown} */ (needed(window, '#settings')));
}

/** @param {Window} window */
function showing(window) {
  return SECTIONS.filter((name) => shown(window, `#settings-${name}`));
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} key
 */
async function keyed(window, selector, key) {
  const event = new window.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true });
  needed(window, selector).dispatchEvent(event);
  await settle();
  return event.defaultPrevented;
}

test('Settings opens as a dialog on the scheduler, and Escape or the close button closes it and gives the focus back', async () => {
  const page = await commanded();
  assert.equal(dialog(page.window).open, false);
  needed(page.window, '#settings-open').focus();
  await click(page.window, '#settings-open');
  assert.equal(dialog(page.window).open, true);
  assert.deepEqual(showing(page.window), ['scheduler']);
  assert.equal(needed(page.window, '#settings-tab-scheduler').getAttribute('aria-selected'), 'true');
  assert.equal(page.window.document.activeElement?.id, 'template');
  assert.equal(await keyed(page.window, '#command', 'Escape'), true);
  assert.equal(dialog(page.window).open, false);
  assert.equal(page.window.document.activeElement?.id, 'settings-open');
  await click(page.window, '#settings-open');
  await click(page.window, '#settings-close');
  assert.equal(dialog(page.window).open, false);
  assert.equal(page.window.document.activeElement?.id, 'settings-open');
});

test('Escape closes the settings and leaves an open node open', async () => {
  const page = await commanded({ '/api/show': () => ({ body: { text: 'g-1a2b goal' } }) });
  await click(page.window, '#needs-body .id');
  await click(page.window, '#settings-open');
  await keyed(page.window, '#settings-close', 'Escape');
  assert.equal(dialog(page.window).open, false);
  assert.equal(shown(page.window, '#detail'), true);
});

test('opening the settings while they are open only shows the section asked for, and the focus still goes back to where it came from', async () => {
  const page = await opened();
  await click(page.window, '#settings-tab-layout');
  await click(page.window, '#setup-show');
  assert.deepEqual(showing(page.window), ['scheduler']);
  await click(page.window, '#settings-close');
  assert.equal(page.window.document.activeElement?.id, 'settings-open');
});

test('without a project the settings open with an empty scheduler', async () => {
  const none = { body: { folder: '/home/me', version: '0.1.0', projects: [] } };
  const page = await opened({ '/api/hello': () => none });
  await click(page.window, '#settings-open');
  assert.equal(dialog(page.window).open, true);
  assert.equal(field(page.window, '#command').value, '');
  assert.equal(shown(page.window, '#cockpit'), false);
});

test('the tabs of the settings show one section each, and the up and down keys walk them', async () => {
  const page = await commanded();
  await click(page.window, '#settings-open');
  await click(page.window, '#settings-tab-layout');
  assert.deepEqual(showing(page.window), ['layout']);
  assert.equal(needed(page.window, '#settings-tab-layout').getAttribute('tabindex'), '0');
  assert.equal(needed(page.window, '#settings-tab-scheduler').getAttribute('tabindex'), '-1');
  assert.equal(await keyed(page.window, '#settings-tab-layout', 'ArrowDown'), true);
  assert.deepEqual(showing(page.window), ['server']);
  assert.equal(page.window.document.activeElement?.id, 'settings-tab-server');
  await keyed(page.window, '#settings-tab-server', 'ArrowDown');
  assert.deepEqual(showing(page.window), ['scheduler']);
  await keyed(page.window, '#settings-tab-scheduler', 'ArrowUp');
  assert.deepEqual(showing(page.window), ['server']);
  await keyed(page.window, '#settings-tab-server', 'Home');
  assert.deepEqual(showing(page.window), ['scheduler']);
  await keyed(page.window, '#settings-tab-scheduler', 'End');
  assert.deepEqual(showing(page.window), ['server']);
  assert.equal(await keyed(page.window, '#settings-tab-server', 'ArrowRight'), false);
  assert.equal(await keyed(page.window, '#stop', 'ArrowDown'), false);
});

test('a first look at a project without a command opens the settings on the scheduler, once, and the bar offers them', async () => {
  const seen = { now: sample };
  const page = await opened({ '/api/look': () => ({ body: seen.now }) });
  assert.equal(dialog(page.window).open, true);
  assert.deepEqual(showing(page.window), ['scheduler']);
  assert.equal(shown(page.window, '#setup'), true);
  await click(page.window, '#settings-close');
  seen.now = like({ seq: 77, drive: { ...sample.drive, spent: 1 } });
  await page.timers[0]?.();
  assert.equal(dialog(page.window).open, false);
  await click(page.window, '#setup-show');
  assert.equal(dialog(page.window).open, true);
  await click(page.window, '#settings-close');
  assert.equal(page.window.document.activeElement?.id, 'setup-show');
  const set = await commanded();
  assert.equal(dialog(set.window).open, false);
  assert.equal(shown(set.window, '#setup'), false);
});

test('without a default of yours the settings say how to keep one, and Use my default is off', async () => {
  const page = await commanded();
  await click(page.window, '#settings-open');
  assert.equal(
    text(page.window, '#mine-text'),
    'No default of yours yet: Save as my default keeps this setup for new projects and for those opened without a command.',
  );
  assert.equal(needed(page.window, '#mine-use').hasAttribute('disabled'), true);
  assert.deepEqual(page.sent('/api/drive-default'), [{}]);
});

test('Save as my default keeps what the form shows, and the settings then say what your default holds', async () => {
  const defaults = { now: /** @type {unknown} */ (null) };
  const page = await commanded({
    '/api/drive-default': () => ({ body: { default: defaults.now } }),
    '/api/do': () => {
      defaults.now = MINE;
      return { body: { text: 'kept as your default scheduler setup' } };
    },
  });
  await click(page.window, '#settings-open');
  type(page.window, { '#command': 'mine {file}' });
  await click(page.window, '#mine-save');
  assert.deepEqual(page.sent('/api/do').at(-1)?.['arguments'], {
    command: 'mine {file}',
    model: 'small',
    runs: 30,
    'check-seconds': 120,
    'save-default': true,
  });
  assert.equal(text(page.window, '#mine-text'), 'Your default: command mine {file}, 2 agents at once.');
  assert.equal(needed(page.window, '#mine-use').hasAttribute('disabled'), false);
  assert.equal(text(page.window, '#notice'), 'kept as your default scheduler setup');
});

test('Use my default asks first, writes your default over the project, and shows what the project then holds', async () => {
  const seen = { now: COMMANDED };
  const routes = {
    '/api/look': () => ({ body: seen.now }),
    '/api/drive-default': () => ({ body: { default: MINE } }),
    '/api/do': () => {
      seen.now = like({ drive: { ...COMMANDED.drive, command: 'mine {file}', agents: 2 }, seq: 50 });
      return { body: { text: 'took your default scheduler setup' } };
    },
  };
  const declined = await opened(routes, { confirmed: false });
  await click(declined.window, '#settings-open');
  await click(declined.window, '#mine-use');
  assert.deepEqual(declined.asked, [
    "Write your default over this project's scheduler setup? Command mine {file}, 2 agents at once.",
  ]);
  assert.deepEqual(declined.sent('/api/do'), []);
  const page = await opened(routes);
  await click(page.window, '#settings-open');
  await click(page.window, '#mine-use');
  assert.deepEqual(page.sent('/api/do'), [{ folder: SHOP, verb: 'drive', arguments: { 'use-default': true } }]);
  assert.equal(field(page.window, '#command').value, 'mine {file}');
  assert.equal(field(page.window, '#agents').value, '2');
});

test('a default that can no longer be read after a save turns Use my default off again', async () => {
  const answers = [
    { body: { default: MINE } },
    { status: 422, body: { error: 'drive.txt line 1: broken', code: 'argument' } },
  ];
  const page = await commanded({
    '/api/drive-default': () => answers.shift() ?? { body: { default: null } },
    '/api/do': () => ({ body: { text: 'kept' } }),
  });
  await click(page.window, '#settings-open');
  assert.equal(needed(page.window, '#mine-use').hasAttribute('disabled'), false);
  await click(page.window, '#mine-save');
  assert.equal(needed(page.window, '#mine-use').hasAttribute('disabled'), true);
  assert.equal(text(page.window, '#notice'), 'drive.txt line 1: broken');
});

test('a default that cannot be read is said, and the settings still open', async () => {
  const broken = { status: 422, body: { error: 'drive.txt line 1: agents = many is not allowed', code: 'argument' } };
  const page = await commanded({ '/api/drive-default': () => broken });
  assert.equal(text(page.window, '#notice'), 'drive.txt line 1: agents = many is not allowed');
  await click(page.window, '#settings-open');
  assert.equal(needed(page.window, '#mine-use').hasAttribute('disabled'), true);
});

test('a project opened from the bar says when it took your default', async () => {
  const page = await commanded({
    '/api/open': () => ({ body: { project: SHOP, projects: [SHOP], took: 'took your default scheduler setup: x' } }),
  });
  field(page.window, '#folder').value = SHOP;
  await send(page.window, '#adding');
  assert.equal(text(page.window, '#notice'), 'took your default scheduler setup: x');
});

test('Reset to the built-in gives this project the layout Hypha comes with and keeps it', async () => {
  const page = await commanded();
  await click(page.window, '#group-g4 .group-fold');
  await click(page.window, '#settings-open');
  await click(page.window, '#layout-builtin');
  const [last] = page.sent('/api/arrangement-keep').slice(-1);
  assert.deepEqual(JSON.parse(JSON.stringify(last?.['layout'])), usual());
  assert.equal(needed(page.window, '#group-g4').classList.contains('folded'), false);
  assert.equal(text(page.window, '#notice'), 'this project has the built-in layout again');
});
