import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MOST_ROWS } from '../dock.js';
import { like, opened, sample } from './fake.js';
import { all, click, needed, tap, text } from './dom.js';

/** @typedef {import('./fake.js').Route} Route */
/** @typedef {import('happy-dom').Window} Window */

const JOB = { n: 3, name: 'a', role: 'work', node: 't-wy7d', endedAt: 0, ending: '', result: '' };
const RUNNING = like({
  runs: [{ name: 'a', command: 'agent', startedAt: sample.now - 300, stop: false, minutes: 5 }],
  jobs: [{ ...JOB, startedAt: sample.now - 300 }],
});

/** @param {unknown} value */
const line = (value) => `${JSON.stringify(value)}\n`;

/**
 * @param {string} name
 * @param {Record<string, unknown>} input
 * @param {string} [id]
 */
const call = (name, input, id = '') => line({ type: 'tool_use', id, name, input });

/**
 * @param {string} content
 * @param {string} id
 * @param {boolean} [bad]
 */
const result = (content, id, bad = false) => line({ type: 'tool_result', tool_use_id: id, is_error: bad, content });

const WORK = [
  call('mcp__hypha__next', { claim: true }, 'c1'),
  result('claimed t-wy7d', 'c1'),
  call('Read', { file_path: 'src/a.rs' }),
  call('Read', { file_path: 'src/b.rs' }),
  call('shell', { command: 'cargo test' }, 'c2'),
  result('exit code 101\nfailed', 'c2', true),
  call('Edit', { file_path: 'src/a.rs' }),
  call('Edit', { file_path: 'src/b.rs' }),
  call('mcp__hypha__conclude', { finding: 'Done' }),
].join('');

/**
 * @param {string[]} parts
 * @returns {Route}
 */
function reading(parts) {
  let at = 0;
  return () => {
    const part = parts[at] ?? '';
    at += 1;
    return { body: { text: part, next: at, more: false } };
  };
}

/**
 * @param {string[]} parts
 * @param {Record<string, Route>} [routes]
 */
function tracing(parts, routes = {}) {
  return opened({ '/api/look': () => ({ body: RUNNING }), '/api/trace': reading(parts), ...routes });
}

/** @param {Window} window */
function summary(window) {
  return all(window, '#events-3 .event > summary');
}

test('a pane opens as a summary: what the run did in milestones, with each command and its result', async () => {
  const page = await tracing([WORK]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.deepEqual(summary(page.window), [
    'claimed a task',
    'read 2 files',
    'ran cargo test: failed with exit code 101',
    'edited 2 files: a.rs, b.rs',
    'concluded: Done',
  ]);
  const classes = [...page.window.document.querySelectorAll('#events-3 .event')].map((one) => one.className);
  assert.deepEqual(classes, [
    'event mark hypha',
    'event mark read',
    'event mark command failed',
    'event mark edit',
    'event mark hypha',
  ]);
  assert.equal(needed(page.window, '#events-3 .command pre').textContent, '$ cargo test\n\nexit code 101\nfailed');
  assert.equal(needed(page.window, '#events-3 .read pre').textContent, 'src/a.rs\nsrc/b.rs');
  assert.ok(!needed(page.window, '#events-3 .command').hasAttribute('open'));
});

test('All shows every line as today, with the toggles of its lines, and the summary comes back from the lines held', async () => {
  const page = await tracing([WORK]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  const buttons = () => all(page.window, '#head-3 button:not(.id)');
  assert.deepEqual(buttons(), ['All', 'thinking', '×']);
  await tap(page.window, '#head-3', 'All');
  assert.deepEqual(buttons(), ['All', 'thinking', 'as written', '×']);
  assert.equal(page.window.document.querySelectorAll('#events-3 .event').length, 9);
  assert.equal(page.window.document.querySelectorAll('#events-3 .mark').length, 0);
  await tap(page.window, '#head-3', 'All');
  assert.deepEqual(buttons(), ['All', 'thinking', '×']);
  assert.equal(summary(page.window).length, 5);
  assert.equal(page.sent('/api/trace').length, 1);
});

test('what comes later is added: the rows before stay as they are, and a fold or a result changes only its own row', async () => {
  const page = await tracing([
    call('Read', { file_path: 'a.rs' }) + call('shell', { command: 'make' }, 'm'),
    call('mcp__hypha__checkpoint', { done: 'built it' }) + result('ok', 'm'),
    call('Read', { file_path: 'b.rs' }),
  ]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  const before = [...page.window.document.querySelectorAll('#events-3 .event')];
  assert.deepEqual(summary(page.window), ['read a.rs', 'ran make']);
  await page.timers[0]?.();
  const after = [...page.window.document.querySelectorAll('#events-3 .event')];
  assert.deepEqual(summary(page.window), ['read a.rs', 'ran make: passed', 'checkpoint: built it']);
  assert.equal(after[0], before[0]);
  assert.notEqual(after[1], before[1]);
  await page.timers[1]?.();
  assert.deepEqual(summary(page.window), ['read a.rs', 'ran make: passed', 'checkpoint: built it', 'read b.rs']);
});

test('a reader who scrolled up is told how many milestones came, and a fold that grows adds none', async () => {
  const page = await tracing([
    call('Read', { file_path: 'a.rs' }),
    call('Read', { file_path: 'b.rs' }),
    call('shell', { command: 'ls' }),
  ]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  const list = needed(page.window, '#events-3');
  for (const [name, value] of Object.entries({ scrollHeight: 1000, clientHeight: 200, scrollTop: 100 })) {
    Object.defineProperty(list, name, { value, writable: true, configurable: true });
  }
  list.dispatchEvent(new page.window.Event('wheel'));
  list.dispatchEvent(new page.window.Event('scroll'));
  await page.timers[0]?.();
  assert.equal(text(page.window, '#news-3'), '↓ follow');
  await page.timers[1]?.();
  assert.equal(text(page.window, '#news-3'), '↓ 1 new');
  assert.equal(list.scrollTop, 100);
  await click(page.window, '#news-3');
  assert.equal(list.scrollTop, 1000);
});

test('a pane keeps only the newest milestones it can hold, and a result still finds its command among them', async () => {
  const commands = Array.from({ length: MOST_ROWS + 5 }, (_, at) => call('shell', { command: `run ${at}` }, `id${at}`));
  const page = await tracing([commands.join(''), result('fine', `id${MOST_ROWS + 4}`)]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  const rows = summary(page.window);
  assert.equal(rows.length, MOST_ROWS);
  assert.equal(rows.at(0), 'ran run 5');
  assert.equal(rows.at(-1), `ran run ${MOST_ROWS + 4}`);
  await page.timers[0]?.();
  assert.equal(summary(page.window).at(-1), `ran run ${MOST_ROWS + 4}: passed`);
  assert.equal(summary(page.window).length, MOST_ROWS);
});

test('a pane that shows every line keeps only the newest lines it can hold as more come', async () => {
  const page = await tracing(['first\n', `${'row\n'.repeat(MOST_ROWS + 5)}last\n`]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  await tap(page.window, '#head-3', 'All');
  assert.deepEqual(all(page.window, '#events-3 .event'), ['first']);
  await page.timers[0]?.();
  const rows = all(page.window, '#events-3 .event');
  assert.equal(rows.length, MOST_ROWS);
  assert.equal(rows.at(-1), 'last');
});

test('a result for the oldest row and a new row come together: the oldest row leaves and the pane keeps its size', async () => {
  const commands = Array.from({ length: MOST_ROWS }, (_, at) => call('shell', { command: `run ${at}` }, `id${at}`));
  const page = await tracing([commands.join(''), result('late', 'id0') + call('shell', { command: 'last' })]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.equal(summary(page.window).at(0), 'ran run 0');
  await page.timers[0]?.();
  const rows = summary(page.window);
  assert.equal(rows.length, MOST_ROWS);
  assert.equal(rows.at(0), 'ran run 1');
  assert.equal(rows.at(-1), 'ran last');
});

/** @param {string} words */
const thought = (words) => line({ type: 'thinking', thinking: words });

test('a pane shows each new thought and text of the agent as a row, and a burst of thoughts as its newest', async () => {
  const page = await tracing([
    thought('one') +
      thought('two\nmore') +
      line({ type: 'text', text: 'Saying it' }) +
      call('shell', { command: 'ls' }),
  ]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.deepEqual(summary(page.window), ['two', 'Saying it', 'ran ls']);
  const classes = [...page.window.document.querySelectorAll('#events-3 .event')].map((one) => one.className);
  assert.deepEqual(classes, ['event mark thinking', 'event mark said', 'event mark command']);
  assert.equal(needed(page.window, '#events-3 .thinking pre').textContent, 'two\nmore');
});

test('thinking is on in a new pane in both modes, and one pane can switch it off without drawing its rows again', async () => {
  const page = await tracing([thought('weighing it') + call('shell', { command: 'ls' })]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  const buttons = () => [...page.window.document.querySelectorAll('#head-3 button[aria-pressed]')];
  assert.deepEqual(
    buttons().map((one) => [one.textContent, one.getAttribute('aria-pressed')]),
    [
      ['All', 'false'],
      ['thinking', 'true'],
    ],
  );
  const rows = [...page.window.document.querySelectorAll('#events-3 .event')];
  assert.equal(needed(page.window, '#events-3').className, 'events');
  await tap(page.window, '#head-3', 'thinking');
  assert.equal(needed(page.window, '#events-3').className, 'events quiet');
  assert.deepEqual([...page.window.document.querySelectorAll('#events-3 .event')], rows);
  assert.equal(page.sent('/api/trace').length, 1);
  await tap(page.window, '#head-3', 'All');
  assert.equal(needed(page.window, '#events-3').className, 'events quiet');
  await tap(page.window, '#head-3', 'thinking');
  assert.equal(needed(page.window, '#events-3').className, 'events');
  assert.deepEqual(all(page.window, '#events-3 .event.thinking'), ['weighing it']);
});

test('the card says what the agent thinks while that is the newest word of its trace', async () => {
  const page = await tracing([thought('weighing the lexer'), call('shell', { command: 'make' })]);
  await tap(page.window, '#runs-body li:first-child', 'Trace');
  assert.deepEqual(all(page.window, '#agents-body .card .doing'), ['weighing the lexer']);
  await page.timers[0]?.();
  assert.deepEqual(all(page.window, '#agents-body .card .doing'), ['ran make']);
});
