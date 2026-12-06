import { readFileSync } from 'node:fs';
import { setImmediate } from 'node:timers';
import { Window } from 'happy-dom';
import { start } from '../app.js';
import fixture from './fixture.json' with { type: 'json' };

/** @typedef {import('../types.js').Host} Host */
/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('../types.js').Role} Role */
/** @typedef {import('../types.js').Template} Template */
/** @typedef {{ status?: number, body?: unknown, broken?: boolean }} Reply */
/** @typedef {{ handler: () => void, targets: Set<unknown> }} Watcher */
/** @typedef {Record<string, unknown>} Sent */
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
 * @property {number} [height]
 */

const PAGE = readFileSync(new URL('../index.html', import.meta.url), 'utf8');
const OPEN = '<body>';
const CLOSE = '</body>';
const FAILING = 400;
const WINDOW_HEIGHT = 1000;

/** @type {Snapshot} */
const sample = fixture;
const HERE = '/home/me/shop/src';
const SHOP = '/home/me/shop';
const BARN = '/home/me/barn';
const MISSING = { status: 422, body: { error: 'no project in /home/me/barn or above it', code: 'missing' } };
/** @type {Template[]} */
const TEMPLATES = [
  { name: 'alpha', command: 'alpha run {brief} --model {model}' },
  { name: 'beta', command: 'beta -p {brief}' },
];
/** @type {Role[]} */
const ROLES = [
  {
    name: 'plan',
    summary: 'Adds the next steps',
    when: 'nothing is ready',
    model: '',
    arguments: '',
    actions: 'show, find, add, update',
    minutes: 5,
    prompt: 'HOW TO WORK\n- Plan only\n',
    edited: false,
  },
  {
    name: 'work',
    summary: 'Does one ready task',
    when: 'a task is ready',
    model: 'small',
    arguments: '--fast',
    actions: 'show, find, add, conclude',
    minutes: 8,
    prompt: 'HOW TO WORK\n- Do this one task\n',
    edited: true,
  },
];

/** @type {Route} */
const hello = () => ({ body: { folder: HERE, version: '0.1.0', projects: [SHOP] } });

/**
 * @param {string[]} projects
 * @returns {Route}
 */
function entering(projects) {
  return (body) => {
    const folder = String(body['folder']);
    const project = projects.find((each) => folder.startsWith(each));
    return project === undefined ? MISSING : { body: { project, projects } };
  };
}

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
    const folder = String(body['folder']);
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
  Object.defineProperty(window.document.documentElement, 'clientHeight', { value: options.height ?? WINDOW_HEIGHT });
  for (const [key, value] of Object.entries(options.stored ?? {})) {
    window.localStorage.setItem(key, value);
  }
  /** @type {Called[]} */
  const calls = [];
  /** @type {string[]} */
  const asked = [];
  /** @type {(() => void)[]} */
  const timers = [];
  /** @type {(() => void)[]} */
  const frames = [];
  /** @type {string[]} */
  const copied = [];
  /** @type {Watcher[]} */
  const watchers = [];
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
    /** @param {() => void} handler */
    requestAnimationFrame: (handler) => {
      frames.push(handler);
    },
    ResizeObserver: class {
      /** @param {() => void} handler */
      constructor(handler) {
        this.handler = handler;
        this.targets = new Set();
        watchers.push(this);
      }

      /** @param {Element} target */
      observe(target) {
        this.targets.add(target);
      }

      disconnect() {
        this.targets.clear();
      }
    },
    /** @param {string} question */
    confirm: (question) => {
      asked.push(question);
      return options.confirmed ?? true;
    },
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
  /** @param {string} path */
  const sent = (path) => calls.filter((one) => one.path === path).map((one) => one.body);
  return {
    host: /** @type {Host} */ (/** @type {unknown} */ (host)),
    window,
    calls,
    asked,
    sent,
    timers,
    frames,
    copied,
    watchers,
  };
}

/** @param {{ watchers: Watcher[] }} page */
async function resized(page) {
  for (const watcher of page.watchers) {
    watcher.handler();
  }
  await settle();
}

/**
 * @param {Record<string, Route>} [routes]
 * @param {Options} [options]
 */
async function opened(routes = {}, options = {}) {
  const page = fake({
    ...options,
    routes: {
      '/api/hello': hello,
      '/api/look': looking({ [SHOP]: sample }),
      '/api/roles': () => ({ body: { roles: structuredClone(ROLES) } }),
      '/api/open': entering([SHOP]),
      '/api/templates': () => ({ body: { templates: structuredClone(TEMPLATES) } }),
      '/api/arrangement': () => ({ body: { layout: null, source: 'none', message: '' } }),
      '/api/arrangement-keep': () => ({ body: { text: 'kept' } }),
      ...routes,
    },
  });
  await start(page.host);
  return page;
}

/** @param {{ frames: (() => void)[] }} page */
async function frame(page) {
  for (const handler of page.frames.splice(0)) {
    handler();
  }
  await settle();
}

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
  BARN,
  choose,
  click,
  create,
  entering,
  fake,
  field,
  frame,
  HERE,
  hello,
  hide,
  like,
  looking,
  measure,
  MISSING,
  mouse,
  needed,
  opened,
  pointer,
  press,
  resized,
  ROLES,
  SHOP,
  sample,
  send,
  settle,
  shown,
  submit,
  TEMPLATES,
  tap,
  text,
  type,
};
