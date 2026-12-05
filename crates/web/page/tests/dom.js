import { setImmediate } from 'node:timers';

/** @typedef {import('happy-dom').Window} Window */

/**
 * @param {Window} window
 * @param {string} selector
 * @param {{ left: number, top: number, width: number, height: number }} box
 */
function measure(window, selector, box) {
  Object.defineProperty(needed(window, selector), 'getBoundingClientRect', { value: () => box, configurable: true });
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} kind
 * @param {{ x?: number, y?: number, button?: number }} [at]
 */
async function pointer(window, selector, kind, at = {}) {
  const event = new window.MouseEvent(kind, {
    clientX: at.x ?? 0,
    clientY: at.y ?? 0,
    button: at.button ?? 0,
    bubbles: true,
    cancelable: true,
  });
  needed(window, selector).dispatchEvent(event);
  await settle();
}

function settle() {
  return new Promise((resolve) => {
    setImmediate(resolve);
  });
}

/**
 * @param {Window} window
 * @param {string} selector
 */
function text(window, selector) {
  return window.document.querySelector(selector)?.textContent ?? '';
}

/**
 * @param {Window} window
 * @param {string} selector
 */
function all(window, selector) {
  return [...window.document.querySelectorAll(selector)].map((match) => match.textContent ?? '');
}

/**
 * @param {Window} window
 * @param {string} selector
 */
function needed(window, selector) {
  const one = window.document.querySelector(selector);
  if (one === null) {
    throw new Error(`nothing at ${selector}`);
  }
  return /** @type {import('happy-dom').HTMLElement} */ (one);
}

/**
 * @param {Window} window
 * @param {string} selector
 */
function field(window, selector) {
  return /** @type {import('happy-dom').HTMLInputElement} */ (needed(window, selector));
}

/**
 * @param {Window} window
 * @param {Record<string, string>} values
 */
function type(window, values) {
  for (const [selector, value] of Object.entries(values)) {
    field(window, selector).value = value;
  }
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} value
 */
async function choose(window, selector, value) {
  field(window, selector).value = value;
  needed(window, selector).dispatchEvent(new window.Event('change', { bubbles: true }));
  await settle();
}

/**
 * @param {Window} window
 * @param {string} selector
 */
async function click(window, selector) {
  needed(window, selector).dispatchEvent(new window.MouseEvent('click', { bubbles: true }));
  await settle();
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} label
 */
async function tap(window, selector, label) {
  const found = [...window.document.querySelectorAll(`${selector} button`)].find((one) => one.textContent === label);
  if (found === undefined) {
    throw new Error(`no button ${label} in ${selector}`);
  }
  found.dispatchEvent(new window.MouseEvent('click', { bubbles: true }));
  await settle();
}

/**
 * @param {Window} window
 * @param {string} selector
 */
async function send(window, selector) {
  needed(window, selector).dispatchEvent(new window.Event('submit', { cancelable: true }));
  await settle();
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} kind
 * @param {{ clientX?: number, clientY?: number, deltaY?: number }} at
 */
async function mouse(window, selector, kind, at = {}) {
  const made =
    kind === 'wheel'
      ? new window.WheelEvent(kind, { ...at, bubbles: true, cancelable: true })
      : new window.MouseEvent(kind, { ...at, bubbles: true, cancelable: true });
  needed(window, selector).dispatchEvent(made);
  await settle();
}

/**
 * @param {Window} window
 * @param {string} folder
 */
async function submit(window, folder) {
  type(window, { '#folder': folder });
  await send(window, '#adding');
}

/**
 * @param {Window} window
 * @param {string} folder
 */
async function create(window, folder) {
  type(window, { '#folder': folder });
  await click(window, '#create');
}

/**
 * @param {Window} window
 * @param {string} key
 */
async function press(window, key) {
  window.document.dispatchEvent(new window.KeyboardEvent('keydown', { key }));
  await settle();
}

/**
 * @param {Window} window
 * @param {boolean} hidden
 */
async function hide(window, hidden) {
  Object.defineProperty(window.document, 'hidden', { value: hidden, configurable: true });
  window.document.dispatchEvent(new window.Event('visibilitychange'));
  await settle();
}

/**
 * @param {Window} window
 * @param {string} selector
 */
function shown(window, selector) {
  return !needed(window, selector).hasAttribute('hidden');
}

export {
  all,
  choose,
  click,
  create,
  field,
  hide,
  measure,
  mouse,
  needed,
  pointer,
  press,
  send,
  settle,
  shown,
  submit,
  tap,
  text,
  type,
};
