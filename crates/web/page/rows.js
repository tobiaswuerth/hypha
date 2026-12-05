import { events } from './digest.js';
import { el } from './draw.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Pane} Pane */
/** @typedef {import('./digest.js').Entry} Entry */
/** @typedef {import('./digest.js').Mark} Mark */

export const MOST_ROWS = 200;

/**
 * @param {View} view
 * @param {Entry} entry
 */
export function row(view, entry) {
  const { document } = view;
  const kind = `event ${entry.kind}${entry.error ? ' error' : ''}`;
  if (entry.body === '') {
    return el(document, 'div', { class: kind }, entry.head);
  }
  return el(
    document,
    'details',
    { class: kind },
    el(document, 'summary', {}, entry.head),
    el(document, 'pre', {}, entry.body),
  );
}

/**
 * @param {View} view
 * @param {Mark} one
 */
export function rowOfMark(view, one) {
  const { document } = view;
  const kind = `event mark ${one.kind}${one.status === '' ? '' : ` ${one.status}`}`;
  return el(
    document,
    'details',
    { class: kind },
    el(document, 'summary', {}, one.label),
    el(document, 'pre', {}, one.body),
  );
}

/**
 * @param {View} view
 * @param {Pane} pane
 * @param {string[]} lines
 */
export function rows(view, pane, lines) {
  return lines
    .flatMap((line) => events(line, pane.raw))
    .filter((entry) => pane.thinking || entry.kind !== 'thinking')
    .map((entry) => row(view, entry));
}

/**
 * @param {View} view
 * @param {Pane} pane
 */
export function shownRows(view, pane) {
  const found = pane.all ? rows(view, pane, pane.lines) : pane.marks.map((one) => rowOfMark(view, one));
  return found.slice(-MOST_ROWS);
}
