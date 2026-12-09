import { call } from './api.js';
import { say } from './draw.js';
import { arrange } from './frame.js';
import { parse } from './stored.js';
import { usual } from './tiles.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Arrangement} Arrangement */
/** @typedef {import('./types.js').Told} Told */

const UNKNOWN = 'the stored layout names no panel this page knows: the built-in layout applies';

/**
 * @param {View} view
 * @param {Arrangement} answer
 */
function apply(view, answer) {
  const stored = answer.layout === null ? null : parse(answer.layout);
  view.state.layout = stored ?? usual();
  arrange(view);
  view.acts.remap();
  const unreadable = answer.layout !== null && stored === null;
  return [answer.message, unreadable ? UNKNOWN : ''].filter((one) => one !== '').join('\n');
}

/** @param {View} view */
async function load(view) {
  try {
    const answer = /** @type {Arrangement} */ (await call(view, '/api/arrangement', { folder: view.state.current }));
    const message = apply(view, answer);
    if (message !== '') {
      say(view, message, true);
    }
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/** @param {View} view */
async function keep(view) {
  const { state } = view;
  if (state.current === null) {
    return;
  }
  if (state.saving) {
    state.pending = true;
    return;
  }
  state.saving = true;
  try {
    await call(view, '/api/arrangement-keep', { folder: state.current, layout: state.layout });
  } catch (failure) {
    say(view, String(failure), true);
  }
  state.saving = false;
  if (state.pending) {
    state.pending = false;
    await keep(view);
  }
}

/** @param {View} view */
async function saveDefault(view) {
  try {
    const told = /** @type {Told} */ (await call(view, '/api/arrangement-default', { layout: view.state.layout }));
    say(view, told.text, false);
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/** @param {View} view */
async function resetLayout(view) {
  const { state } = view;
  if (state.current === null) {
    return;
  }
  try {
    const answer = /** @type {Arrangement} */ (await call(view, '/api/arrangement-reset', { folder: state.current }));
    const message = apply(view, answer);
    say(view, message === '' ? 'this project follows the default layout again' : message, message !== '');
  } catch (failure) {
    say(view, String(failure), true);
  }
}

/** @param {View} view */
async function resetBuiltIn(view) {
  view.state.layout = usual();
  arrange(view);
  view.acts.remap();
  await keep(view);
  say(view, 'this project has the built-in layout again', false);
}

export { keep, load, resetBuiltIn, resetLayout, saveDefault };
