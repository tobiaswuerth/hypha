import { readFileSync } from 'node:fs';
import { setImmediate } from 'node:timers';
import { Window } from 'happy-dom';
import { start } from '../app.js';
import fixture from './fixture.json' with { type: 'json' };

/** @typedef {import('../types.js').Host} Host */
/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {{ status?: number, body?: unknown, broken?: boolean }} Reply */
/** @typedef {{ folder?: unknown, id?: unknown, name?: unknown }} Sent */
/** @typedef {(body: Sent) => Reply | Promise<Reply>} Route */
/** @typedef {{ path: string, body: Sent, headers: unknown }} Called */
/**
 * @typedef {object} Options
 * @property {string} [hash]
 * @property {Record<string, Route>} [routes]
 * @property {Record<string, string>} [stored]
 * @property {boolean} [confirmed]
 * @property {boolean} [copying]
 * @property {string} [html]
 */

const PAGE = readFileSync(new URL('../index.html', import.meta.url), 'utf8');
const OPEN = '<body>';
const CLOSE = '</body>';
const FAILING = 400;

/** @type {Snapshot} */
const sample = fixture;
const HERE = '/home/me/shop/src';
const SHOP = '/home/me/shop';
const BARN = '/home/me/barn';
const MISSING = { status: 422, body: { error: 'no project in /home/me/barn or above it', code: 'missing' } };

/** @type {Route} */
const hello = () => ({ body: { folder: HERE, version: '0.1.0' } });

/**
 * @param {Partial<Snapshot>} changes
 * @returns {Snapshot}
 */
function like(changes) {
  return { ...structuredClone(sample), ...changes };
}

/**
 * @param {Record<string, Snapshot>} projects
 * @returns {Route}
 */
function looking(projects) {
  return (body) => {
    const folder = String(body.folder);
    const project = Object.keys(projects).find((each) => folder.startsWith(each));
    const seen = project === undefined ? undefined : projects[project];
    return seen === undefined ? MISSING : { body: seen };
  };
}

/** @param {Options} options */
function fake(options = {}) {
  const window = new Window({ url: `http://127.0.0.1:4000/${options.hash ?? '#token'}` });
  const html = options.html ?? PAGE;
  const inside = html.slice(html.indexOf(OPEN) + OPEN.length, html.lastIndexOf(CLOSE));
  window.document.body.replaceChildren(window.document.createRange().createContextualFragment(inside));
  for (const [key, value] of Object.entries(options.stored ?? {})) {
    window.localStorage.setItem(key, value);
  }
  /** @type {Called[]} */
  const calls = [];
  /** @type {(() => void)[]} */
  const timers = [];
  /** @type {string[]} */
  const copied = [];
  const routes = options.routes ?? {};
  const host = {
    document: window.document,
    location: window.location,
    localStorage: window.localStorage,
    /**
     * @param {string} path
     * @param {RequestInit} init
     */
    fetch: (path, init) => {
      const body = JSON.parse(String(init.body));
      calls.push({ path, body, headers: init.headers });
      const route = routes[path];
      if (route === undefined) {
        return Promise.reject(new TypeError('Failed to fetch'));
      }
      return Promise.resolve(route(body)).then((reply) => {
        const status = reply.status ?? 200;
        const json = () => (reply.broken ? Promise.reject(new SyntaxError('no JSON')) : Promise.resolve(reply.body));
        return { ok: status < FAILING, status, statusText: 'Bad Gateway', json };
      });
    },
    /** @param {() => void} handler */
    setTimeout: (handler) => {
      timers.push(handler);
    },
    confirm: () => options.confirmed ?? true,
    navigator: {
      clipboard: {
        /** @param {string} words */
        writeText: (words) => {
          if (options.copying === false) {
            return Promise.reject(new Error('denied'));
          }
          copied.push(words);
          return Promise.resolve();
        },
      },
    },
  };
  return { host: /** @type {Host} */ (/** @type {unknown} */ (host)), window, calls, timers, copied };
}

/**
 * @param {Record<string, Route>} [routes]
 * @param {Options} [options]
 */
async function opened(routes = {}, options = {}) {
  const page = fake({
    ...options,
    routes: { '/api/hello': hello, '/api/look': looking({ [SHOP]: sample }), ...routes },
  });
  await start(page.host);
  return page;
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
  return one;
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
 * @param {string} folder
 */
function type(window, folder) {
  const input = /** @type {import('happy-dom').HTMLInputElement} */ (needed(window, '#folder'));
  input.value = folder;
}

/**
 * @param {Window} window
 * @param {string} folder
 */
async function submit(window, folder) {
  type(window, folder);
  needed(window, '#adding').dispatchEvent(new window.Event('submit', { cancelable: true }));
  await settle();
}

/**
 * @param {Window} window
 * @param {string} name
 */
async function launch(window, name) {
  const input = /** @type {import('happy-dom').HTMLInputElement} */ (needed(window, '#agent-name'));
  input.value = name;
  needed(window, '#launching').dispatchEvent(new window.Event('submit', { cancelable: true }));
  await settle();
}

/**
 * @param {Window} window
 * @param {string} folder
 */
async function create(window, folder) {
  type(window, folder);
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
  BARN,
  click,
  create,
  fake,
  HERE,
  hello,
  hide,
  launch,
  like,
  looking,
  MISSING,
  opened,
  press,
  SHOP,
  sample,
  settle,
  shown,
  submit,
  text,
};
