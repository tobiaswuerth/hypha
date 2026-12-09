import { clip, firstText, MOST_BODY_CHARS, MOST_HEAD_CHARS } from './events.js';
import { BLOCKED_BY, basename } from './model.js';

/** @typedef {import('./events.js').Entry} Entry */
/** @typedef {import('./types.js').Mark} Mark */
/** @typedef {Record<string, unknown>} Arguments */

export const SHOWN_FILES = 3;
const HYPHA_TOOL = /(?:^|[^a-z])hypha[^a-z]+([a-z]+)$/iu;
const HYPHA_COMMAND = /^\s*(?:\S*[\\/])?hypha(?:\.exe)?\s+([a-z]+)\s*(.*)$/isu;
const WORDS = /(?:"[^"]*"|'[^']*'|[^\s"']+)+/gu;
const QUOTES = /"([^"]*)"|'([^']*)'/gu;
const EXIT = /^\s*(?:process\s+)?exit(?:ed)?(?: with)?(?: status| code)?[ :=]+(-?\d+)\s*$/imu;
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
  const words = [...rest.matchAll(WORDS)].map(([word]) => word.replace(QUOTES, '$1$2'));
  /** @type {Arguments} */
  const given = {};
  /** @type {string[]} */
  const loose = [];
  for (let at = 0; at < words.length; at += 1) {
    const word = String(words[at]);
    const next = words[at + 1];
    const flag = word.startsWith('--');
    const equals = word.indexOf('=');
    const valued = flag && equals < 0 && next !== undefined && !next.startsWith('--');
    if (flag && equals > 0) {
      given[word.slice(2, equals)] = word.slice(equals + 1);
    } else if (flag) {
      given[word.slice(2)] = valued ? next : true;
    } else {
      loose.push(word);
    }
    at += Number(valued);
  }
  return { kind: loose[0], title: loose[1], ...given };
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
