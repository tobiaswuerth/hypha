import { activity, basename, clock, lane, needs, pieces, shelf, stateLabel, timing, tone } from './model.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./model.js').Piece} Piece */
/** @typedef {import('./model.js').Need} Need */
/** @typedef {import('./model.js').Event} Event */
/** @typedef {import('./model.js').Timing} Timing */
/** @typedef {import('./model.js').CardState} CardState */
/** @typedef {Node | string | null} Child */
/** @typedef {Record<string, string | ((event: globalThis.Event) => unknown)>} Props */

const LISTENS = 'on';
const SVG = 'http://www.w3.org/2000/svg';
const ICON_SIZE = 14;
/** @type {Record<CardState, [string, Record<string, string>][]>} */
const SHAPES = {
  working: [
    ['circle', { class: 'ring', r: '5' }],
    ['circle', { class: 'dot', r: '3' }],
  ],
  waiting: [['path', { d: 'M-3.5 -5.5H3.5L0 0L3.5 5.5H-3.5L0 0Z' }]],
  blocked: [
    ['rect', { class: 'body', x: '-4', y: '-1', width: '8', height: '6', rx: '1' }],
    ['path', { d: 'M-2.5 -1V-3a2.5 2.5 0 0 1 5 0V-1' }],
  ],
  done: [['path', { d: 'M-4 0L-1 3L4 -3' }]],
  failed: [['path', { d: 'M-3.5 -3.5L3.5 3.5M3.5 -3.5L-3.5 3.5' }]],
};
/** @type {Record<CardState, string>} */
const ICON_NAMES = {
  working: 'working',
  waiting: 'waiting',
  blocked: 'blocked',
  done: 'finished',
  failed: 'ended without a result',
};

/**
 * @param {Document} document
 * @param {string} id
 */
function element(document, id) {
  const found = /** @type {HTMLElement | null} */ (document.querySelector(`#${id}`));
  if (found === null) {
    throw new Error(`the page has no element #${id}: reload it from the address hypha serve printed`);
  }
  return found;
}

/**
 * @param {Document} document
 * @param {string} id
 */
function field(document, id) {
  return /** @type {HTMLInputElement} */ (element(document, id));
}

/**
 * @param {Document} document
 * @param {string} id
 */
function fold(document, id) {
  return /** @type {HTMLDetailsElement} */ (element(document, id));
}

/**
 * @template {Element} Made
 * @param {Made} made
 * @param {Props} props
 * @param {(Child | Child[])[]} children
 */
function dress(made, props, children) {
  for (const [key, value] of Object.entries(props)) {
    if (typeof value === 'function') {
      made.addEventListener(key.slice(LISTENS.length), value);
    } else {
      made.setAttribute(key, value);
    }
  }
  made.append(...children.flat().filter((child) => child !== null));
  return made;
}

/**
 * @param {Document} document
 * @param {string} tag
 * @param {Props} props
 * @param {...(Child | Child[])} children
 */
function shape(document, tag, props, ...children) {
  return dress(document.createElementNS(SVG, tag), props, children);
}

/**
 * @param {Document} document
 * @param {string} tag
 * @param {Props} props
 * @param {...(Child | Child[])} children
 */
function el(document, tag, props, ...children) {
  return dress(document.createElement(tag), props, children);
}

/**
 * @param {View} view
 * @param {string} text
 * @param {boolean} failed
 */
function say(view, text, failed) {
  const notice = element(view.document, 'notice');
  notice.hidden = text === '';
  notice.textContent = text;
  notice.classList.toggle('failed', failed);
}

/**
 * @param {View} view
 * @param {string} text
 * @param {boolean} offline
 */
function live(view, text, offline) {
  const shown = element(view.document, 'live');
  shown.textContent = text;
  shown.classList.toggle('offline', offline);
}

/**
 * @param {View} view
 * @param {string} name
 * @param {unknown} key
 * @param {() => Child[]} make
 */
function section(view, name, key, make) {
  if (!unchanged(element(view.document, `${name}-body`), JSON.stringify(key))) {
    fill(view, name, make());
  }
}

/**
 * @param {View} view
 * @param {string} part
 * @param {Child[]} children
 */
function fill(view, part, children) {
  element(view.document, `${part}-body`).replaceChildren(...children.filter((child) => child !== null));
}

/**
 * @param {View} view
 * @param {string} text
 */
function empty(view, text) {
  return el(view.document, 'p', { class: 'empty' }, text);
}

/**
 * @param {View} view
 * @param {string} label
 * @param {() => unknown} pressed
 */
function button(view, label, pressed) {
  return el(view.document, 'button', { type: 'button', onclick: pressed }, label);
}

/**
 * @param {View} view
 * @param {string} id
 */
function idButton(view, id) {
  const shown = () => view.acts.show(id);
  return el(view.document, 'button', { class: 'id', type: 'button', title: `Show ${id}`, onclick: shown }, id);
}

/**
 * @param {View} view
 * @param {number} run
 */
function traceButton(view, run) {
  const open = view.state.panes.some((pane) => pane.run === run);
  const title = open ? 'Close this trace' : 'Open what it writes and the processes it started';
  const props = { type: 'button', class: open ? 'on' : '', 'aria-pressed': String(open), title };
  return el(view.document, 'button', { ...props, onclick: () => view.acts.trace(run) }, 'Trace');
}

/**
 * @param {Element} node
 * @param {string} name
 * @param {string} value
 */
function put(node, name, value) {
  if (node.getAttribute(name) !== value) {
    node.setAttribute(name, value);
  }
}

/**
 * @param {View} view
 * @param {Element} shown
 * @param {Timing} told
 */
function fillClock(view, shown, told) {
  const { document } = view;
  const [bar, label] = [shown.querySelector('progress'), shown.querySelector('span')];
  if (label === null || (bar === null) !== (told.max === 0)) {
    const props = {
      class: told.late ? 'late' : '',
      max: String(told.max),
      value: String(told.value),
      title: told.text,
    };
    const made = told.max === 0 ? null : el(document, 'progress', props);
    shown.replaceChildren(
      ...[made, el(document, 'span', { class: 'small muted' }, told.text)].filter((one) => one !== null),
    );
    return;
  }
  if (bar !== null) {
    put(bar, 'class', told.late ? 'late' : '');
    put(bar, 'max', String(told.max));
    put(bar, 'value', String(told.value));
    put(bar, 'title', told.text);
  }
  if (label.textContent !== told.text) {
    label.textContent = told.text;
  }
}

/**
 * @typedef {object} Slot
 * @property {string} id
 * @property {string} key
 * @property {() => Element} make
 */
const kept = new WeakMap();

/**
 * @param {Element} node
 * @param {string} key
 * @returns {boolean}
 */
function unchanged(node, key) {
  const same = kept.get(node)?.key === key;
  kept.set(node, { ...kept.get(node), key });
  return same;
}

/**
 * @param {Element} parent
 * @param {Slot[]} entries
 */
function keyed(parent, entries) {
  const old = new Map([...parent.children].map((child) => [kept.get(child)?.id, child]));
  const nodes = entries.map((entry) => {
    const found = old.get(entry.id);
    const node = found !== undefined && kept.get(found)?.key === entry.key ? found : entry.make();
    kept.set(node, { id: entry.id, key: entry.key });
    return node;
  });
  if (nodes.length !== parent.children.length || nodes.some((node, at) => parent.children[at] !== node)) {
    parent.replaceChildren(...nodes);
  }
}
/**
 * @param {View} view
 * @param {Snapshot} seen
 * @param {number} run
 */
function clockOf(view, seen, run) {
  const shown = el(view.document, 'span', { class: 'clock', 'data-job': String(run) });
  fillClock(view, shown, timing(seen, run));
  return shown;
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function tune(view, seen) {
  for (const shown of view.document.querySelectorAll('.clock[data-job]')) {
    fillClock(view, shown, timing(seen, Number(shown.getAttribute('data-job'))));
  }
}

/**
 * @param {View} view
 * @param {Piece[]} parts
 */
function linked(view, parts) {
  return parts.map((part) => (typeof part === 'string' ? part : idButton(view, part.id)));
}

/**
 * @param {View} view
 * @param {string} id
 */
function stated(view, id) {
  const { snapshot } = view.state;
  const state = snapshot === null ? undefined : snapshot.states[id];
  if (state === undefined) {
    return [];
  }
  const label = el(view.document, 'span', { class: `state ${lane(state)}` }, linked(view, pieces(stateLabel(state))));
  return [label, '\n'];
}

/**
 * @param {Document} document
 * @param {CardState} state
 * @param {number} [size]
 * @param {Props} [place]
 */
function icon(document, state, size = ICON_SIZE, place = {}) {
  const make = (/** @type {string} */ tag, /** @type {Props} */ given, /** @type {Child[]} */ ...children) =>
    dress(document.createElementNS(SVG, tag), given, children);
  const parts = SHAPES[state].map(([tag, attributes]) => make(tag, attributes));
  const props = {
    class: `icon ${state}`,
    viewBox: '-7 -7 14 14',
    width: String(size),
    height: String(size),
    role: 'img',
    'aria-label': ICON_NAMES[state],
    ...place,
  };
  return make('svg', props, make('title', {}, ICON_NAMES[state]), ...parts);
}

/**
 * @param {View} view
 * @param {string} text
 */
function command(view, text) {
  const copied = () => view.acts.copy(text);
  return el(view.document, 'span', { class: 'command', title: 'Click to copy', onclick: copied }, text);
}

/** @param {View} view */
function drawProjects(view) {
  const { state, document } = view;
  const tabs = state.projects.map((project) =>
    el(
      document,
      'span',
      { class: project === state.current ? 'project current' : 'project' },
      el(
        document,
        'button',
        { type: 'button', title: project, onclick: () => view.acts.choose(project) },
        basename(project),
      ),
      el(
        document,
        'button',
        { type: 'button', title: `Forget ${project}`, onclick: () => view.acts.forget(project) },
        '×',
      ),
    ),
  );
  element(document, 'projects').replaceChildren(...tabs);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function draw(view, seen) {
  element(view.document, 'view').hidden = false;
  view.document.title = `hypha · ${basename(seen.project)}`;
  drawNeeds(view, seen);
  drawKnowledge(view, seen);
  drawActivity(view, seen);
  view.state.seen = Math.max(view.state.seen, seen.seq);
}

/**
 * @param {View} view
 * @param {Need} need
 */
function wanted(view, need) {
  const { document } = view;
  const hand =
    need.handover.length > 0
      ? [' ', button(view, 'Decide yourself', () => view.acts.leave(need.question, need.handover))]
      : [];
  const way =
    need.question === ''
      ? command(view, need.command)
      : [button(view, 'Answer', () => view.acts.ask(need.question)), ...hand];
  return el(
    document,
    'li',
    {},
    el(document, 'span', { class: 'tag trouble' }, need.label),
    el(document, 'span', {}, linked(view, need.subject), ' ', way),
  );
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawNeeds(view, seen) {
  const found = needs(seen);
  section(view, 'needs', found, () => {
    const rows = found.map((need) => wanted(view, need));
    return [rows.length > 0 ? el(view.document, 'ul', { class: 'rows' }, rows) : empty(view, 'Nothing needs you now.')];
  });
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawKnowledge(view, seen) {
  const shown = shelf(seen, view.state.kind);
  section(view, 'knowledge', shown, () => shelved(view, shown));
}

/**
 * @param {View} view
 * @param {ReturnType<typeof shelf>} shown
 */
function shelved(view, shown) {
  const { document } = view;
  const { tabs, rows, noun } = shown;
  const buttons = tabs.map((tab) =>
    el(
      document,
      'button',
      { type: 'button', class: tab.on ? 'on' : '', onclick: () => view.acts.pick(tab.kind) },
      tab.label,
    ),
  );
  const listed = rows.map((row) =>
    el(
      document,
      'li',
      {},
      idButton(view, row.node.id),
      el(document, 'span', { class: `tag ${tone(row.node.status)}` }, row.node.status),
      el(document, 'span', {}, row.node.title),
      row.flags.map((flag) => el(document, 'span', { class: flag === 'review' ? 'tag review' : 'tag trouble' }, flag)),
      el(document, 'span', { class: 'muted small' }, row.node.author),
    ),
  );
  const list = listed.length > 0 ? el(document, 'ul', { class: 'rows' }, listed) : empty(view, `No ${noun} yet.`);
  return [el(document, 'div', { class: 'tabs' }, buttons), list];
}

/**
 * @param {View} view
 * @param {Event} event
 */
function happened(view, event) {
  const { document, state } = view;
  const { change, title } = event;
  const fresh = state.seen > 0 && change.seq > state.seen;
  const actor = el(
    document,
    'span',
    { class: state.actor === change.actor ? 'actor on' : 'actor', onclick: () => view.acts.filter(change.actor) },
    change.actor,
  );
  const detail =
    change.detail === ''
      ? []
      : [' ', el(document, 'span', { class: 'muted small' }, linked(view, pieces(change.detail)))];
  const when = el(
    document,
    'div',
    { class: 'meta small' },
    el(document, 'span', { class: 'muted' }, clock(change.at)),
    ' ',
    actor,
    ` ${change.operation}`,
  );
  const what = el(document, 'div', {}, idButton(view, change.entity), ` ${title}`, detail);
  return el(document, 'li', { class: fresh ? 'event fresh' : 'event' }, when, what);
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 */
function drawActivity(view, seen) {
  const { document, state } = view;
  const events = activity(seen, state.actor);
  section(view, 'activity', [events, state.actor, state.seen], () => {
    const rows = events.map((event) => happened(view, event));
    const everyone = button(view, 'Show everyone', () => view.acts.filter(null));
    const only =
      state.actor === null ? null : el(document, 'p', { class: 'small' }, `Only what ${state.actor} did. `, everyone);
    return [only, rows.length > 0 ? el(document, 'ol', { class: 'rows' }, rows) : empty(view, 'Nothing happened yet.')];
  });
}

export {
  button,
  clockOf,
  draw,
  drawProjects,
  dress,
  el,
  element,
  empty,
  field,
  fill,
  fold,
  icon,
  idButton,
  keyed,
  linked,
  live,
  say,
  section,
  shape,
  stated,
  traceButton,
  tune,
  unchanged,
};
