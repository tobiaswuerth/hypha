export const TELLING = ['text', 'thinking', 'content', 'result', 'command', 'description', 'message', 'error', 'name'];
export const GIVEN = ['input', 'arguments'];
export const MOST_TOLD_CHARS = 600;

/**
 * @param {unknown} value
 * @param {string} key
 * @param {boolean} given
 * @returns {string[]}
 */
function told(value, key, given) {
  if (typeof value === 'string') {
    const clipped = value.length > MOST_TOLD_CHARS ? `${value.slice(0, MOST_TOLD_CHARS)}…` : value;
    return given || TELLING.includes(key) ? [clipped] : [];
  }
  if (Array.isArray(value)) {
    return value.flatMap((each) => told(each, key, given));
  }
  if (value !== null && typeof value === 'object') {
    return Object.entries(value).flatMap(([name, each]) => told(each, name, given || GIVEN.includes(name)));
  }
  return [];
}

/** @param {string} line */
function summed(line) {
  /** @type {unknown} */
  let parsed = null;
  try {
    parsed = JSON.parse(line);
  } catch {
    return line;
  }
  if (parsed === null || typeof parsed !== 'object') {
    return line;
  }
  const { type } = /** @type {{ type?: unknown }} */ (parsed);
  const words = [...new Set(told({ ...parsed, type: null }, '', false))].join(' ').trim();
  const label = typeof type === 'string' ? `${type}: ` : '';
  return words === '' ? '' : `${label}${words}`;
}

/**
 * @param {string} text
 * @param {boolean} raw
 */
export function digest(text, raw) {
  if (raw) {
    return text;
  }
  return text
    .split('\n')
    .map(summed)
    .filter((line) => line !== '')
    .map((line) => `${line}\n`)
    .join('');
}
