import { BLOCKED_BY, basename } from './model.js';

/**
 * @typedef {object} Entry
 * @property {'call' | 'result' | 'text' | 'thinking' | 'plain'} kind
 * @property {string} head
 * @property {string} body
 * @property {boolean} error
 * @property {string} source
 * @property {string} ref
 * @property {Record<string, unknown>} input
 * @property {boolean} user
 */
/** @typedef {import('./types.js').Mark} Mark */
/** @typedef {Record<string, unknown>} Arguments */

export const MOST_HEAD_CHARS = 160;
export const MOST_BODY_CHARS = 4000;
export const INDENT = 2;
export const HEADED = ['command', 'description', 'file_path', 'path', 'url', 'query', 'pattern'];
export const TOLD = ['text', 'content', 'output', 'result', 'message', 'error'];
export const SHOWN_FILES = 3;
const RESULT = /result$/u;
const FAILURE = /error$/u;
const SPACES = /\s+/gu;
const HYPHA_TOOL = /(?:^|[^a-z])hypha[^a-z]+([a-z]+)$/iu;
const HYPHA_COMMAND = /^\s*(?:\S*[\\/])?hypha(?:\.exe)?\s+([a-z]+)\s*(.*)$/isu;
const WORDS = /"([^"]*)"|'([^']*)'|(\S+)/gu;
const EXIT = /exit(?:ed)?(?: with)?(?: status| code)?[ :=]+(-?\d+)/iu;
const PLACES = ['file_path', 'path', 'filename', 'file'];
const QUERIES = ['pattern', 'query', 'path'];
/** @type {[Mark['kind'], RegExp, string[]][]} */
const FOLDS = [
  ['edit', /edit|write|patch|replace|create/iu, PLACES],
  ['read', /read|view|open|cat/iu, PLACES],
  ['search', /grep|glob|search|find|list|ls/iu, QUERIES],
];
const DISTINCT = new Set(['edit', 'read']);

/**
 * @param {string} text
 * @param {number} most
 */
function clip(text, most) {
  return text.length > most ? `${text.slice(0, most - 1)}…` : text;
}

/**
 * @param {Entry['kind']} kind
 * @param {string} text
 * @param {boolean} error
 * @param {Partial<Entry>} [more]
 * @returns {Entry}
 */
function entry(kind, text, error, more = {}) {
  const whole = text.trim();
  const head = clip(whole.split('\n', 1).join('').trim(), MOST_HEAD_CHARS);
  const body = whole === head ? '' : clip(whole, MOST_BODY_CHARS);
  return { kind, head, body, error, source: '', ref: '', input: {}, user: false, ...more };
}

/**
 * @param {unknown} value
 * @returns {value is Record<string, unknown>}
 */
function record(value) {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

/**
 * @param {unknown} value
 * @returns {string}
 */
function told(value) {
  if (typeof value === 'string') {
    return value;
  }
  if (Array.isArray(value)) {
    return value.map(told).filter(Boolean).join('\n');
  }
  if (record(value)) {
    return TOLD.map((key) => told(value[key])).find(Boolean) ?? '';
  }
  return '';
}

/**
 * @param {unknown} value
 * @returns {string}
 */
function firstText(value) {
  const found = Array.isArray(value) ? value[0] : value;
  return typeof found === 'string' ? found.trim() : '';
}

/**
 * @param {string} name
 * @param {Arguments} input
 * @param {unknown} id
 * @returns {Entry}
 */
function called(name, input, id) {
  const found = HEADED.map((key) => input[key]).find((value) => typeof value === 'string' && value !== '');
  const said = typeof found === 'string' ? found : JSON.stringify(input);
  const head = clip(`${name}: ${said}`.replace(SPACES, ' '), MOST_HEAD_CHARS);
  const body = clip(JSON.stringify(input, null, INDENT), MOST_BODY_CHARS);
  return { kind: 'call', head, body, error: false, source: name, ref: firstText(id), input, user: false };
}

/**
 * @param {Record<string, unknown>} found
 * @param {boolean} user
 * @returns {Entry[]}
 */
function classified(found, user) {
  const { name, input, arguments: given, type, text: said, thinking, content } = found;
  const kind = typeof type === 'string' ? type : '';
  const by = user || found['role'] === 'user' || kind === 'user';
  if (typeof name === 'string' && (record(input) || record(given))) {
    return [called(name, record(input) ? input : /** @type {Arguments} */ (given), found['id'])];
  }
  if (RESULT.test(kind) || FAILURE.test(kind) || 'tool_use_id' in found || 'is_error' in found) {
    const error = found['is_error'] === true || FAILURE.test(kind);
    return [entry('result', told(found), error, { source: kind, ref: firstText(found['tool_use_id']) })];
  }
  if (typeof said === 'string') {
    return [entry('text', said, false, { user: by })];
  }
  if (by && typeof content === 'string') {
    return [entry('text', content, false, { user: true })];
  }
  if (typeof thinking === 'string') {
    return [entry('thinking', thinking, false)];
  }
  return Object.values(found).flatMap((each) => walk(each, by));
}

/**
 * @param {unknown} value
 * @param {boolean} user
 * @returns {Entry[]}
 */
function walk(value, user) {
  if (Array.isArray(value)) {
    return value.flatMap((each) => walk(each, user));
  }
  return record(value) ? classified(value, user) : [];
}

/**
 * @param {Entry} event
 * @returns {string}
 */
function shown(event) {
  return event.body || event.head;
}

/**
 * @param {Entry[]} found
 * @returns {Entry[]}
 */
function once(found) {
  /** @type {Entry[]} */
  const kept = [];
  for (const one of found) {
    const said = shown(one);
    const quoted = JSON.stringify(said);
    const copied = kept.some((seen) => shown(seen) === said || (seen.kind === 'call' && seen.body.includes(quoted)));
    if (!copied) {
      kept.push(one);
    }
  }
  return kept;
}

/**
 * @param {string} line
 * @returns {unknown}
 */
function parsed(line) {
  try {
    return JSON.parse(line);
  } catch {
    return null;
  }
}

/**
 * @param {string} line
 * @param {boolean} raw
 * @returns {Entry[]}
 */
export function events(line, raw) {
  if (line.trim() === '') {
    return [];
  }
  const found = raw ? null : parsed(line);
  return typeof found === 'object' && found !== null ? once(walk(found, false)) : [entry('plain', line, false)];
}

/**
 * @param {string} pending
 * @param {string} text
 * @returns {{ lines: string[], pending: string }}
 */
export function split(pending, text) {
  const all = pending + text;
  const cut = all.lastIndexOf('\n') + 1;
  return { lines: all.slice(0, cut).split('\n').slice(0, -1), pending: all.slice(cut) };
}

/**
 * @param {string} first
 * @param {string} rest
 * @param {string} [between]
 */
function joined(first, rest, between = ': ') {
  return rest === '' ? first : `${first}${between}${rest}`;
}

/**
 * @param {Arguments} given
 * @returns {string}
 */
function concluded(given) {
  const blocked = firstText(given['blocked']);
  if (blocked !== '') {
    return `${BLOCKED_BY} ${blocked}`;
  }
  if (given['release'] === true) {
    return 'handed the task back';
  }
  return given['drop'] === true ? 'dropped the task' : joined('concluded', firstText(given['finding']));
}

/** @type {Map<string, (given: Arguments) => string>} */
const SAYINGS = new Map([
  [
    'next',
    (given) =>
      given['claim'] === true || firstText(given['task']) !== ''
        ? joined('claimed a task', firstText(given['task']), ' ')
        : '',
  ],
  ['add', (given) => `added ${joined(firstText(given['kind']), firstText(given['title'])) || 'a node'}`],
  ['checkpoint', (given) => joined('checkpoint', firstText(given['done']))],
  ['conclude', concluded],
]);

/**
 * @param {string} rest
 * @returns {Arguments}
 */
function shell(rest) {
  const words = [...rest.matchAll(WORDS)].map((word) => String(word[1] ?? word[2] ?? word[3]));
  /** @type {Arguments} */
  const given = {};
  /** @type {string[]} */
  const loose = [];
  for (let at = 0; at < words.length; at += 1) {
    const word = String(words[at]);
    const next = words[at + 1];
    const valued = word.startsWith('--') && next !== undefined && !next.startsWith('--');
    if (word.startsWith('--')) {
      given[word.slice(2)] = valued ? next : true;
    } else {
      loose.push(word);
    }
    at += Number(valued);
  }
  return { ...given, kind: loose[0], title: loose[1] };
}

/**
 * @param {Entry} one
 * @param {string} command
 * @returns {{ verb: string, given: Arguments } | null}
 */
function toHypha(one, command) {
  const [, verb] = HYPHA_TOOL.exec(one.source) ?? [];
  if (verb !== undefined) {
    return { verb, given: one.input };
  }
  const [, said, rest] = HYPHA_COMMAND.exec(command) ?? [];
  return said === undefined ? null : { verb: said, given: shell(String(rest)) };
}

/**
 * @param {Mark['kind']} kind
 * @param {string[]} items
 * @returns {string}
 */
function folded(kind, items) {
  const [first = ''] = items;
  if (kind === 'search') {
    return items.length === 1 ? `searched for ${first}` : `searched ${items.length} times`;
  }
  const names = items.map(basename);
  const verb = kind === 'edit' ? 'edited' : 'read';
  if (names.length === 1) {
    return `${verb} ${names.join('')}`;
  }
  const more = names.length > SHOWN_FILES ? ', …' : '';
  const listed = kind === 'edit' ? `: ${names.slice(0, SHOWN_FILES).join(', ')}${more}` : '';
  return `${verb} ${names.length} files${listed}`;
}

/**
 * @param {Omit<Mark, 'label' | 'status'>} parts
 * @returns {Mark}
 */
function mark(parts) {
  const { kind, what, body, items, ref } = parts;
  const label = items.length > 0 ? folded(kind, items) : what;
  return { kind, what, label, status: '', body: items.length > 0 ? items.join('\n') : body, items, ref };
}

/**
 * @param {Entry} one
 * @returns {Mark | null}
 */
function milestone(one) {
  const command = typeof one.input['command'] === 'string' ? one.input['command'].trim() : '';
  const hypha = toHypha(one, command);
  if (hypha !== null) {
    const said = SAYINGS.get(hypha.verb)?.(hypha.given) ?? '';
    return said === '' ? null : mark({ kind: 'hypha', what: said, body: one.body, items: [], ref: one.ref });
  }
  if (command !== '') {
    const first = clip(command.split('\n', 1).join(''), MOST_HEAD_CHARS);
    return mark({ kind: 'command', what: `ran ${first}`, body: `$ ${command}`, items: [], ref: one.ref });
  }
  const fold = FOLDS.find(([, named]) => named.test(one.source));
  const item = fold?.[2].map((key) => firstText(one.input[key])).find(Boolean);
  return fold === undefined || item === undefined
    ? null
    : mark({ kind: fold[0], what: '', body: '', items: [item], ref: one.ref });
}

/**
 * @param {Mark} last
 * @param {Mark} added
 * @returns {Mark}
 */
function merged(last, added) {
  const [item = ''] = added.items;
  const items = DISTINCT.has(last.kind) && last.items.includes(item) ? last.items : [...last.items, item];
  return mark({ kind: last.kind, what: '', body: '', items, ref: last.ref });
}

/**
 * @param {Mark} one
 * @param {Entry} result
 * @returns {Mark}
 */
function settled(one, result) {
  const said = result.body || result.head;
  const code = EXIT.exec(said)?.[1];
  const exit = code !== undefined && Number(code) !== 0 ? ` with exit code ${code}` : '';
  const failed = result.error || exit !== '';
  return {
    ...one,
    status: failed ? 'failed' : 'passed',
    label: `${one.what}: ${failed ? `failed${exit}` : 'passed'}`,
    body: clip(`${one.body}\n\n${said}`, MOST_BODY_CHARS),
  };
}

/**
 * @param {Mark[]} all
 * @param {Entry} result
 * @returns {number}
 */
function owner(all, result) {
  if (result.ref !== '') {
    return all.findLastIndex((one) => one.ref === result.ref);
  }
  return result.source === 'error' ? -1 : all.findLastIndex((one) => one.kind === 'command' && one.status === '');
}

/**
 * @param {Mark[]} before
 * @param {Entry[]} found
 * @returns {{ marks: Mark[], from: number }}
 */
export function marks(before, found) {
  const next = [...before];
  let from = next.length;
  /**
   * @param {number} at
   * @param {Mark} one
   */
  const put = (at, one) => {
    next[at] = one;
    from = Math.min(from, at);
  };
  for (const one of found) {
    const last = next.at(-1);
    const added = one.kind === 'call' ? milestone(one) : null;
    const target = next[owner(next, one)];
    if (added !== null && last?.kind === added.kind && added.items.length > 0) {
      put(next.length - 1, merged(last, added));
    } else if (added !== null) {
      put(next.length, added);
    } else if (one.kind === 'result' && target?.kind === 'command') {
      put(owner(next, one), settled(target, one));
    } else if (one.kind === 'result' && one.error) {
      put(
        next.length,
        mark({ kind: 'error', what: `error: ${one.head || 'failed'}`, body: one.body || one.head, items: [], ref: '' }),
      );
    } else if ((one.kind === 'thinking' || one.kind === 'text') && !one.user && one.head !== '') {
      const kind = one.kind === 'thinking' ? 'thinking' : 'said';
      const thought = mark({ kind, what: one.head, body: one.body || one.head, items: [], ref: '' });
      put(last?.kind === 'thinking' && kind === 'thinking' ? next.length - 1 : next.length, thought);
    } else if (one.kind === 'text' && one.user && !next.some((each) => each.kind === 'brief')) {
      put(
        next.length,
        mark({ kind: 'brief', what: `brief: ${one.head}`, body: one.body || one.head, items: [], ref: '' }),
      );
    }
  }
  return { marks: next, from };
}
