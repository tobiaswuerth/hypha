import assert from 'node:assert/strict';
import { test } from 'node:test';
import { marks } from '../digest.js';
import { events, MOST_BODY_CHARS } from '../events.js';

/** @param {unknown} value */
const line = (value) => JSON.stringify(value);

/**
 * @param {string} name
 * @param {Record<string, unknown>} input
 * @param {string} [id]
 */
const call = (name, input, id = '') => line({ type: 'tool_use', id, name, input });

/**
 * @param {string} content
 * @param {string} [id]
 * @param {boolean} [bad]
 */
const result = (content, id = '', bad = false) =>
  line({ type: 'tool_result', tool_use_id: id, is_error: bad, content });

/**
 * @param {string[]} lines
 * @param {import('../digest.js').Mark[]} [before]
 */
function feed(lines, before = []) {
  return marks(
    before,
    lines.flatMap((text) => events(text, false)),
  );
}

/** @param {string[]} lines */
function labels(lines) {
  return feed(lines).marks.map((one) => `${one.kind} ${one.label}`);
}

test('a call to hypha is a milestone that says what it did, whether it came by a tool or by the command line', () => {
  assert.deepEqual(
    labels([
      call('mcp__hypha__next', { claim: true }),
      call('mcp__hypha__next', {}),
      call('mcp__hypha__next', { task: 't-1a2b' }),
      call('mcp__hypha__add', { kind: 'finding', title: 'The parser is slow' }),
      call('mcp__hypha__add', {}),
      call('mcp__hypha__checkpoint', { done: 'timed the parser' }),
      call('mcp__hypha__checkpoint', {}),
      call('mcp__hypha__conclude', { finding: ['It is the lexer', 'and the buffer'] }),
      call('mcp__hypha__conclude', { finding: 'One only' }),
      call('mcp__hypha__conclude', {}),
      call('mcp__hypha__conclude', { release: true }),
      call('mcp__hypha__conclude', { release: true, blocked: 'the schema is settled' }),
      call('mcp__hypha__conclude', { drop: true }),
      call('mcp__hypha__find', { text: 'parser' }),
    ]),
    [
      'hypha claimed a task',
      'hypha claimed a task t-1a2b',
      'hypha added finding: The parser is slow',
      'hypha added a node',
      'hypha checkpoint: timed the parser',
      'hypha checkpoint',
      'hypha concluded: It is the lexer',
      'hypha concluded: One only',
      'hypha concluded',
      'hypha handed the task back',
      'hypha blocked by the schema is settled',
      'hypha dropped the task',
    ],
  );
  assert.deepEqual(
    labels([
      call('shell', { command: 'hypha next --claim' }),
      call('shell', { command: 'C:\\bin\\hypha.exe add task "Profile the importer" --parent g-1' }),
      call('shell', { command: "hypha conclude --finding 'It is the lexer' --release --blocked" }),
      call('shell', { command: 'hypha show t-1' }),
      call('shell', { command: 'hypha add --kind finding --title "Slow lexer"' }),
      call('shell', { command: "hypha add --kind=finding --title=\"Slow parser\" --body='it''s'" }),
      call('shell', { command: 'hypha add finding "The lexer""s cache" --tags=io' }),
      call('shell', { command: "hypha add --area=io finding 'Cold cache'" }),
    ]),
    [
      'hypha claimed a task',
      'hypha added task: Profile the importer',
      'hypha handed the task back',
      'hypha added finding: Slow lexer',
      'hypha added finding: Slow parser',
      'hypha added finding: The lexers cache',
      'hypha added finding: Cold cache',
    ],
  );
});

test('a command is a line with its result: passed, or failed with its exit code', () => {
  const [one, two, three, four, five] = feed([
    call('shell', { command: 'cargo test --all' }, 'x1'),
    result('ok', 'x1'),
    call('shell', { command: 'cargo clippy' }, 'x2'),
    result('exit code 101\nerror: lint', 'x2', true),
    call('shell', { command: 'false' }, 'x3'),
    result('', 'x3', true),
    call('shell', { command: 'echo hi' }),
    result('Process exited with code 2'),
    call('shell', { command: 'grep x f' }),
    result('a.c: retry exit 7 times\nb.c: stop at exit 3\nexit 2 retries left'),
  ]).marks;
  assert.deepEqual(
    [one, two, three, four, five].map((each) => [each?.kind, each?.label, each?.status]),
    [
      ['command', 'ran cargo test --all: passed', 'passed'],
      ['command', 'ran cargo clippy: failed with exit code 101', 'failed'],
      ['command', 'ran false: failed', 'failed'],
      ['command', 'ran echo hi: failed with exit code 2', 'failed'],
      ['command', 'ran grep x f: passed', 'passed'],
    ],
  );
  assert.equal(one?.body, '$ cargo test --all\n\nok');
  const open = feed([call('shell', { command: 'cargo build' }, 'y')]).marks;
  assert.deepEqual(
    open.map((each) => [each.label, each.status]),
    [['ran cargo build', '']],
  );
});

test('a result finds its command by the id it carries, also when another command came between', () => {
  const found = feed([
    call('shell', { command: 'one' }, 'a'),
    call('shell', { command: 'two' }, 'b'),
    result('fine', 'a'),
    result('boom', 'b', true),
  ]);
  assert.deepEqual(
    found.marks.map((each) => each.label),
    ['ran one: passed', 'ran two: failed'],
  );
  assert.equal(found.from, 0);
});

test('a result with no id belongs to the command that is still open, and an error line to none', () => {
  const found = feed([
    call('shell', { command: 'one' }),
    result('done'),
    call('shell', { command: 'two' }),
    line({ type: 'error', message: 'the harness broke' }),
  ]);
  assert.deepEqual(
    found.marks.map((each) => `${each.kind} ${each.label}`),
    ['command ran one: passed', 'command ran two', 'error error: the harness broke'],
  );
});

test('an error that belongs to no command is a line of its own, and a result that is fine is no line', () => {
  assert.deepEqual(
    labels([
      call('read', { file_path: 'src/a.rs' }, 'r'),
      result('no such file', 'r', true),
      call('read', { file_path: 'src/b.rs' }, 'r2'),
      result('text of b', 'r2'),
      result('stray text'),
      call('mcp__hypha__add', { kind: 'finding', title: 'x' }, 'h'),
      result('refused: add a refs', 'h', true),
      call('Read', { file_path: 'src/c.rs' }, 'r3'),
      result('', 'r3', true),
    ]),
    [
      'read read a.rs',
      'error error: no such file',
      'read read b.rs',
      'hypha added finding: x',
      'error error: refused: add a refs',
      'read read c.rs',
      'error error: failed',
    ],
  );
});

test('consecutive reads, edits and searches fold into one line each, whatever hidden lines stand between', () => {
  assert.deepEqual(
    labels([
      call('Read', { file_path: 'a/one.rs' }),
      call('Think', { about: 'x' }),
      call('Read', { file_path: 'a/two.rs' }),
      call('Read', { file_path: 'a/one.rs' }),
      call('Grep', { pattern: 'fn main' }),
      call('Glob', { pattern: '**/*.rs' }),
      call('Edit', { file_path: 'src/a.rs' }),
      call('Write', { path: 'src\\b.rs' }),
      call('MultiEdit', { file_path: 'src/c.rs' }),
      call('Edit', { file_path: 'src/d.rs' }),
      call('Edit', { file_path: 'src/a.rs' }),
      call('Read', { file_path: 'src/z.rs' }),
    ]),
    ['read read 2 files', 'search searched 2 times', 'edit edited 4 files: a.rs, b.rs, c.rs, …', 'read read z.rs'],
  );
  assert.deepEqual(labels([call('Grep', { query: 'needle' })]), ['search searched for needle']);
  assert.deepEqual(labels([call('Edit', { file_path: 'x/a.rs' }), call('Edit', { file_path: 'x/b.rs' })]), [
    'edit edited 2 files: a.rs, b.rs',
  ]);
  assert.deepEqual(labels([call('Edit', { file_path: 'x/a.rs' }), call('Edit', { file_path: 'x/a.rs' })]), [
    'edit edited a.rs',
  ]);
});

test('a command or a call to hypha ends a fold, and what is not a milestone makes no line', () => {
  assert.deepEqual(
    labels([
      call('Read', { file_path: 'a.rs' }),
      call('shell', { command: 'ls' }),
      call('Read', { file_path: 'b.rs' }),
      call('Read', {}),
      call('Grep', {}),
      call('Think', { about: 'x' }),
      line({ type: 'usage', tokens: 12 }),
      'plain words',
    ]),
    ['read read a.rs', 'command ran ls', 'read read b.rs'],
  );
});

test('the first thing the harness says in the voice of the user is the brief, once, in one line', () => {
  const said = line({ type: 'user', message: { role: 'user', content: 'Work on t-1a2b: profile it\nsecond line' } });
  const found = feed([said, line({ type: 'user', message: { content: 'again' } }), line({ type: 'text', text: 'Hi' })]);
  assert.deepEqual(
    found.marks.map((each) => `${each.kind} ${each.label}`),
    ['brief brief: Work on t-1a2b: profile it', 'said Hi'],
  );
  assert.equal(found.marks[0]?.body, 'Work on t-1a2b: profile it\nsecond line');
  const parted = line({ role: 'user', content: [{ type: 'text', text: 'Plan the next step' }] });
  assert.deepEqual(labels([parted]), ['brief brief: Plan the next step']);
});

test('a thought and a text of the agent are milestones, and a burst of thoughts is its newest thought', () => {
  const found = feed([
    line({ type: 'thinking', thinking: 'first I read the parser' }),
    line({ type: 'thinking', thinking: 'then the lexer\nand its tests' }),
    line({ type: 'text', text: 'Reading the parser\nthen the lexer' }),
    line({ type: 'thinking', thinking: 'after the text' }),
    line({ type: 'thinking', thinking: '   ' }),
    call('Read', { file_path: 'a.rs' }),
    line({ type: 'thinking', thinking: 'about the file' }),
  ]);
  assert.deepEqual(
    found.marks.map((each) => `${each.kind} ${each.label}`),
    [
      'thinking then the lexer',
      'said Reading the parser',
      'thinking after the text',
      'read read a.rs',
      'thinking about the file',
    ],
  );
  assert.equal(found.marks[0]?.body, 'then the lexer\nand its tests');
  assert.equal(found.marks[1]?.body, 'Reading the parser\nthen the lexer');
  assert.equal(found.marks[2]?.body, 'after the text');
  const more = feed([line({ type: 'thinking', thinking: 'and then' })], found.marks);
  assert.equal(more.from, found.marks.length - 1);
  assert.equal(more.marks.length, found.marks.length);
  assert.equal(more.marks[0], found.marks[0]);
});

test('a read adds only the lines that changed: the new ones, and the one a result or a fold changed', () => {
  const first = feed([call('shell', { command: 'one' }, 'a'), call('Read', { file_path: 'a.rs' })]);
  assert.equal(first.from, 0);
  const second = feed([call('Read', { file_path: 'b.rs' })], first.marks);
  assert.equal(second.from, 1);
  assert.equal(second.marks.length, 2);
  assert.equal(second.marks[0], first.marks[0]);
  const third = feed([result('ok', 'a')], second.marks);
  assert.equal(third.from, 0);
  assert.equal(third.marks[1], second.marks[1]);
  const fourth = feed(['plain words'], third.marks);
  assert.equal(fourth.from, 2);
  assert.deepEqual(fourth.marks, third.marks);
  assert.equal(first.marks[0]?.status, '');
});

test('a fold lists its items in its body, and a long body is cut', () => {
  const found = feed([call('Read', { file_path: 'a.rs' }), call('Read', { file_path: 'dir/b.rs' })]).marks;
  assert.equal(found[0]?.body, 'a.rs\ndir/b.rs');
  const huge = feed([call('shell', { command: 'x' }, 'h'), result('y'.repeat(MOST_BODY_CHARS * 2), 'h')]).marks;
  assert.equal(huge[0]?.body.length, MOST_BODY_CHARS);
});
