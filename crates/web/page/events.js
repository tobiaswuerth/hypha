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
/** @typedef {Record<string, unknown>} Arguments */

export const MOST_HEAD_CHARS = 160;
export const MOST_BODY_CHARS = 4000;
export const INDENT = 2;
export const MOST_DEPTH = 32;
export const PRUNED = '…';
export const HEADED = ['command', 'description', 'file_path', 'path', 'url', 'query', 'pattern'];
export const TOLD = ['text', 'content', 'output', 'result', 'message', 'error'];
const RESULT = /result$/u;
const FAILURE = /error$/u;
const SPACES = /\s+/gu;
const HIGH_SURROGATE = /[\uD800-\uDBFF]$/u;

/**
 * @param {string} text
 * @param {number} most
 */
export function clip(text, most) {
  if (text.length <= most) {
    return text;
  }
  const cut = text.slice(0, most - 1);
  return `${HIGH_SURROGATE.test(cut) ? cut.slice(0, -1) : cut}…`;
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
 * @param {number} [depth]
 * @returns {string}
 */
function told(value, depth = 0) {
  if (typeof value === 'string') {
    return value;
  }
  if (depth >= MOST_DEPTH) {
    return '';
  }
  if (Array.isArray(value)) {
    return value
      .map((each) => told(each, depth + 1))
      .filter(Boolean)
      .join('\n');
  }
  if (record(value)) {
    return TOLD.map((key) => told(value[key], depth + 1)).find(Boolean) ?? '';
  }
  return '';
}

/**
 * @param {unknown} value
 * @returns {string}
 */
export function firstText(value) {
  const found = Array.isArray(value) ? value[0] : value;
  return typeof found === 'string' ? found.trim() : '';
}

/**
 * @param {unknown} value
 * @param {number} [depth]
 * @returns {unknown}
 */
function pruned(value, depth = 0) {
  if (typeof value !== 'object' || value === null) {
    return value;
  }
  if (depth >= MOST_DEPTH) {
    return PRUNED;
  }
  if (Array.isArray(value)) {
    return value.map((each) => pruned(each, depth + 1));
  }
  return Object.fromEntries(Object.entries(value).map(([key, each]) => [key, pruned(each, depth + 1)]));
}

/**
 * @param {string} name
 * @param {Arguments} given
 * @param {unknown} id
 * @returns {Entry}
 */
function called(name, given, id) {
  const input = /** @type {Arguments} */ (pruned(given));
  const found = HEADED.map((key) => input[key]).find((value) => typeof value === 'string' && value !== '');
  const said = typeof found === 'string' ? found : JSON.stringify(input);
  const head = clip(`${name}: ${said}`.replace(SPACES, ' '), MOST_HEAD_CHARS);
  const body = clip(JSON.stringify(input, null, INDENT), MOST_BODY_CHARS);
  return { kind: 'call', head, body, error: false, source: name, ref: firstText(id), input, user: false };
}

/**
 * @param {Record<string, unknown>} found
 * @param {boolean} user
 * @param {number} depth
 * @returns {Entry[]}
 */
function classified(found, user, depth) {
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
  return Object.values(found).flatMap((each) => walk(each, by, depth + 1));
}

/**
 * @param {unknown} value
 * @param {boolean} user
 * @param {number} [depth]
 * @returns {Entry[]}
 */
function walk(value, user, depth = 0) {
  if (depth >= MOST_DEPTH) {
    return [];
  }
  if (Array.isArray(value)) {
    return value.flatMap((each) => walk(each, user, depth + 1));
  }
  return record(value) ? classified(value, user, depth) : [];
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
