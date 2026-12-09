import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clip, events, MOST_BODY_CHARS, MOST_DEPTH, MOST_HEAD_CHARS, PRUNED, split } from '../events.js';

const NONE = { source: '', ref: '', input: {}, user: false };

/** @param {unknown} value */
const line = (value) => JSON.stringify(value);

/**
 * @param {number} levels
 * @param {unknown} inner
 */
const nest = (levels, inner) => Array.from({ length: levels }).reduce((value) => [value], inner);

/** @param {string} text */
const heads = (text) => events(text, false).map((one) => `${one.kind}${one.error ? '!' : ''} ${one.head}`);

test('a line that is not JSON is one plain event, and so is JSON that is no object or list', () => {
  assert.deepEqual(events('plain words', false), [
    { kind: 'plain', head: 'plain words', body: '', error: false, ...NONE },
  ]);
  assert.deepEqual(heads('42'), ['plain 42']);
  assert.deepEqual(heads('null'), ['plain null']);
  assert.deepEqual(heads('{broken'), ['plain {broken']);
  assert.deepEqual(events('   ', false), []);
  assert.deepEqual(events('', true), []);
});

test('a tool call is one line of its name and the first thing it was given, and its input whole is its body', () => {
  const call = { type: 'call', name: 'shell', input: { timeout: 5, command: 'cargo test\n  --all', description: 'x' } };
  const [one, ...rest] = events(line(call), false);
  assert.deepEqual(rest, []);
  assert.deepEqual(one, {
    kind: 'call',
    head: 'shell: cargo test --all',
    body: JSON.stringify(call.input, null, 2),
    error: false,
    source: 'shell',
    ref: '',
    input: call.input,
    user: false,
  });
  assert.deepEqual(heads(line({ name: 'read', arguments: { file_path: 'src/a.rs', path: 'src' } })), [
    'call read: src/a.rs',
  ]);
  assert.deepEqual(heads(line({ name: 'find', input: { pattern: '', other: 3 } })), [
    'call find: {"pattern":"","other":3}',
  ]);
  assert.deepEqual(heads(line({ name: 'noop', input: {} })), ['call noop: {}']);
  assert.deepEqual(heads(line({ name: 'not a call', input: 'text' })), []);
});

test('a head is one line of at most the width it is cut at, and what was cut is in the body', () => {
  const long = 'x'.repeat(MOST_HEAD_CHARS + 40);
  const [one = { head: '', body: '' }] = events(line({ name: 'shell', input: { command: long } }), false);
  assert.equal(one.head.length, MOST_HEAD_CHARS);
  assert.ok(one.head.endsWith('…'));
  assert.ok(one.body.includes(long));
  const [plain = { head: '', body: '' }] = events(long, true);
  assert.equal(plain.head.length, MOST_HEAD_CHARS);
  assert.equal(plain.body, long);
  const [huge = { body: '' }] = events(line({ type: 'tool_result', content: 'y'.repeat(MOST_BODY_CHARS * 2) }), false);
  assert.equal(huge.body.length, MOST_BODY_CHARS);
});

test('a result gives its first line, its whole text as the body, and marks an error', () => {
  const result = {
    type: 'user',
    message: { content: [{ type: 'tool_result', tool_use_id: 'x', content: 'ok\nmore' }] },
  };
  assert.deepEqual(events(line(result), false), [
    { kind: 'result', head: 'ok', body: 'ok\nmore', error: false, ...NONE, source: 'tool_result', ref: 'x' },
  ]);
  const parts = { type: 'tool_result', content: [{ type: 'text', text: 'one' }, { type: 'text', text: 'two' }, 3] };
  assert.deepEqual(heads(line(parts)), ['result one']);
  assert.deepEqual(
    events(line(parts), false).map((one) => one.body),
    ['one\ntwo'],
  );
  assert.deepEqual(heads(line({ tool_use_id: 'x', is_error: true, content: 'boom' })), ['result! boom']);
  assert.deepEqual(heads(line({ is_error: false, output: 'fine' })), ['result fine']);
  assert.deepEqual(heads(line({ type: 'result', result: 'all done', usage: { text: 'no' } })), ['result all done']);
  assert.deepEqual(heads(line({ type: 'error', message: 'it broke' })), ['result! it broke']);
  assert.deepEqual(heads(line({ type: 'tool_result', content: null })), ['result ']);
  assert.deepEqual(heads(line({ type: 'tool_result', error: { message: 'deep' } })), ['result deep']);
});

test('texts and thoughts are events, found inside lists and objects, in the order they stand', () => {
  const said = {
    type: 'assistant',
    message: {
      content: [
        { type: 'thinking', thinking: 'hm' },
        { type: 'text', text: 'Reading the parser\nthen the lexer' },
        { type: 'tool_use', id: 'x', name: 'read', input: { path: 'a' } },
      ],
    },
    usage: { tokens: 12 },
  };
  assert.deepEqual(heads(line(said)), ['thinking hm', 'text Reading the parser', 'call read: a']);
  assert.deepEqual(
    events(line(said), false).map((one) => one.body.slice(0, 6)),
    ['', 'Readin', '{\n  "p'],
  );
  assert.deepEqual(heads(line([{ text: 'in a list' }, [{ text: 'nested' }], 'loose', null])), [
    'text in a list',
    'text nested',
  ]);
  assert.deepEqual(heads(line({ type: 'usage', tokens: 12, id: 'x-1' })), []);
});

test('what a line repeats of itself is one event, whichever field repeats it', () => {
  const told = [{ type: 'text', text: 'g-1 goal open\nmore' }];
  const answered = {
    type: 'user',
    message: { content: [{ type: 'tool_result', tool_use_id: 'x', content: told }] },
    copy: told,
  };
  assert.deepEqual(heads(line(answered)), ['result g-1 goal open']);
  const short = { message: { content: [{ type: 'tool_result', tool_use_id: 'x', content: 'ok' }] }, copy: 'ok' };
  assert.deepEqual(heads(line({ ...short, copy: [{ text: 'ok' }] })), ['result ok']);
  const asked = { name: 'find', input: { text: 'house', limit: 5 } };
  const called = { type: 'assistant', message: { content: [asked] }, inputs: { x: { text: 'house' } } };
  assert.deepEqual(heads(line(called)), ['call find: {"text":"house","limit":5}']);
  const thought = { type: 'assistant', message: { content: [{ thinking: 'I will say: done' }, { text: 'done' }] } };
  assert.deepEqual(heads(line(thought)), ['thinking I will say: done', 'text done']);
  assert.deepEqual(heads(line([{ text: 'again' }, { text: 'again' }, { text: 'other' }])), [
    'text again',
    'text other',
  ]);
});

test('as written gives each line as it is, however it parses', () => {
  const written = line({ type: 'text', text: 'kept as written' });
  assert.deepEqual(events(written, true), [{ kind: 'plain', head: written, body: '', error: false, ...NONE }]);
  assert.deepEqual(events('{broken', true), [{ kind: 'plain', head: '{broken', body: '', error: false, ...NONE }]);
});

test('a read splits into whole lines, and what has no end yet waits for the next read', () => {
  assert.deepEqual(split('', 'one\ntwo\nthr'), { lines: ['one', 'two'], pending: 'thr' });
  assert.deepEqual(split('thr', 'ee\nfour'), { lines: ['three'], pending: 'four' });
  assert.deepEqual(split('four', '\n'), { lines: ['four'], pending: '' });
  assert.deepEqual(split('', ''), { lines: [], pending: '' });
});

test('a line nested deeper than any agent writes is read only to the most depth, and never breaks the dock', () => {
  const deep = `${'['.repeat(20000)}${']'.repeat(20000)}`;
  assert.deepEqual(events(deep, false), []);
  const near = JSON.stringify(nest(MOST_DEPTH - 1, { type: 'text', text: 'found' }));
  assert.deepEqual(
    events(near, false).map((each) => each.head),
    ['found'],
  );
  const far = JSON.stringify(nest(MOST_DEPTH, { type: 'text', text: 'lost' }));
  assert.deepEqual(events(far, false), []);
  const told = `{"type":"tool_result","content":${'['.repeat(20000)}"buried"${']'.repeat(20000)}}`;
  assert.deepEqual(
    events(told, false).map((each) => [each.kind, each.head]),
    [['result', '']],
  );
  const objects = `${'{"a":'.repeat(20000)}{"type":"text","text":"lost"}${'}'.repeat(20000)}`;
  assert.deepEqual(events(objects, false), []);
  /** @param {number} levels */
  const result = (levels) => JSON.stringify({ type: 'tool_result', content: nest(levels, 'said') });
  assert.deepEqual(
    [MOST_DEPTH - 1, MOST_DEPTH].map((levels) => events(result(levels), false).map((each) => each.head)),
    [['said'], ['']],
  );
});

test('a cut never splits a character that takes two units', () => {
  const cut = clip(`${'a'.repeat(158)}\u{1f600}\u{1f600}`, MOST_HEAD_CHARS);
  assert.ok(cut.isWellFormed(), JSON.stringify(cut));
  assert.equal(cut, `${'a'.repeat(158)}…`);
  assert.equal(clip(`${'a'.repeat(157)}\u{1f600}\u{1f600}`, MOST_HEAD_CHARS), `${'a'.repeat(157)}\u{1f600}…`);
});

test('a tool call whose input is nested deeper than any agent writes never throws, and shows its input to the most depth', () => {
  const deep = `${'['.repeat(20000)}${']'.repeat(20000)}`;
  const objects = `${'{"a":'.repeat(20000)}1${'}'.repeat(20000)}`;
  const nested = `{"type":"tool_use","name":"Bash","input":{"command":${deep},"x":${objects},"y":null}}`;
  const [one, ...rest] = events(nested, false);
  assert.deepEqual(rest, []);
  assert.equal(one?.kind, 'call');
  assert.ok(one?.head.startsWith('Bash: {"command":[[['), one?.head);
  assert.ok(one?.body.includes(JSON.stringify(PRUNED)), one?.body);
  /** @param {number} levels */
  const shell = (levels) =>
    JSON.stringify({ type: 'tool_use', name: 'Bash', input: { command: nest(levels, 'kept') } });
  assert.deepEqual(
    [MOST_DEPTH - 1, MOST_DEPTH].map((levels) => events(shell(levels), false)[0]?.body.includes('"kept"')),
    [true, false],
  );
  const envelope = `{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":${deep}}}]}}`;
  assert.deepEqual(
    events(envelope, false).map((each) => each.kind),
    ['call'],
  );
});
