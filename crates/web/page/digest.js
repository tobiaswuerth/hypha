/** @typedef {{ kind: 'call' | 'result' | 'text' | 'thinking' | 'plain', head: string, body: string, error: boolean }} Entry */

export const MOST_HEAD_CHARS = 160;
export const MOST_BODY_CHARS = 4000;
export const INDENT = 2;
export const HEADED = ['command', 'description', 'file_path', 'path', 'url', 'query', 'pattern'];
export const TOLD = ['text', 'content', 'output', 'result', 'message', 'error'];
const RESULT = /result$/u;
const FAILURE = /error$/u;
const SPACES = /\s+/gu;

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
 * @returns {Entry}
 */
function entry(kind, text, error) {
  const whole = text.trim();
  const head = clip(whole.split('\n', 1).join('').trim(), MOST_HEAD_CHARS);
  return { kind, head, body: whole === head ? '' : clip(whole, MOST_BODY_CHARS), error };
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
 * @param {string} name
 * @param {Record<string, unknown>} input
 * @returns {Entry}
 */
function called(name, input) {
  const found = HEADED.map((key) => input[key]).find((value) => typeof value === 'string' && value !== '');
  const said = typeof found === 'string' ? found : JSON.stringify(input);
  const head = clip(`${name}: ${said}`.replace(SPACES, ' '), MOST_HEAD_CHARS);
  return { kind: 'call', head, body: clip(JSON.stringify(input, null, INDENT), MOST_BODY_CHARS), error: false };
}

/**
 * @param {Record<string, unknown>} found
 * @returns {Entry[]}
 */
function classified(found) {
  const { name, input, arguments: given, type, text, thinking } = found;
  const kind = typeof type === 'string' ? type : '';
  if (typeof name === 'string' && (record(input) || record(given))) {
    return [called(name, record(input) ? input : /** @type {Record<string, unknown>} */ (given))];
  }
  if (RESULT.test(kind) || FAILURE.test(kind) || 'tool_use_id' in found || 'is_error' in found) {
    return [entry('result', told(found), found['is_error'] === true || FAILURE.test(kind))];
  }
  if (typeof text === 'string') {
    return [entry('text', text, false)];
  }
  if (typeof thinking === 'string') {
    return [entry('thinking', thinking, false)];
  }
  return Object.values(found).flatMap(walk);
}

/**
 * @param {unknown} value
 * @returns {Entry[]}
 */
function walk(value) {
  if (Array.isArray(value)) {
    return value.flatMap(walk);
  }
  return record(value) ? classified(value) : [];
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
    const text = shown(one);
    const quoted = JSON.stringify(text);
    const copied = kept.some((seen) => shown(seen) === text || (seen.kind === 'call' && seen.body.includes(quoted)));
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
  return typeof found === 'object' && found !== null ? once(walk(found)) : [entry('plain', line, false)];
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
