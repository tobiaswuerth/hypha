import { icon, shape } from './draw.js';
import { INSET, TOGGLE } from './graph.js';
import { route } from './route.js';
import { EMPTY, FOLD, TASK } from './shapes.js';

/** @typedef {import('./shapes.js').Spot} Spot */
/** @typedef {import('./graph.js').Wire} Wire */
/** @typedef {import('./graph.js').Group} Group */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {{ grab: (event: globalThis.Event, key: string, at: Place) => void, fold: (id: string) => void, unfold: (id: string) => void }} Hands */

const BADGE = 18;
const TITLE_DROP = 17;
const CAPTION_DROP = 32;
const HALF = 2;
const BAR = { x: -75, y: 23, width: 150, height: 4 };
const BEHIND = 5;
const RING = { class: 'ring', x: '-90', y: '-36', width: '180', height: '72', rx: '14' };
const BOX = { x: '-84', y: '-30', width: '168', height: '60', rx: '9' };
const BADGE_AT = { x: '62', y: '-29' };
const PRESSES = ['Enter', ' '];

/**
 * @param {globalThis.Event} event
 * @param {() => void} act
 */
function pressed(event, act) {
  const key = /** @type {KeyboardEvent} */ (event);
  if (PRESSES.includes(key.key)) {
    key.preventDefault();
    act();
  }
}

/**
 * @param {Document} document
 * @param {Spot} spot
 */
function bar(document, spot) {
  const total = spot.tally.reduce((sum, [, count]) => sum + count, 0);
  let left = BAR.x;
  return spot.tally.map(([lane, count]) => {
    const width = (BAR.width * count) / total;
    const made = shape(document, 'rect', {
      class: `share ${lane}`,
      x: String(left),
      y: String(BAR.y),
      width: String(width),
      height: String(BAR.height),
    });
    left += width;
    return made;
  });
}

/**
 * @param {Document} document
 * @param {Spot} spot
 * @param {boolean} near
 */
function outlined(document, spot, near) {
  const ring = spot.hue < 0 ? [] : [shape(document, 'rect', RING)];
  const badge = spot.badge === '' ? [] : [icon(document, spot.badge, BADGE, BADGE_AT)];
  if (spot.shape === TASK) {
    const texts = [
      shape(document, 'text', { y: '-14', class: 'key' }, spot.id),
      shape(document, 'text', { y: '19', class: 'state' }, spot.caption),
    ];
    return [...ring, shape(document, 'rect', BOX), ...(near ? texts : []), ...badge];
  }
  if (spot.shape === FOLD) {
    const texts = [
      shape(document, 'text', { y: '-14', class: 'key' }, `${spot.id} · ${spot.members.length} tasks`),
      shape(document, 'text', { y: '17', class: 'state' }, spot.caption),
    ];
    const back = { ...BOX, class: 'behind', x: String(Number(BOX.x) + BEHIND), y: String(Number(BOX.y) + BEHIND) };
    return [
      ...ring,
      shape(document, 'rect', back),
      shape(document, 'rect', BOX),
      ...(near ? texts : []),
      ...bar(document, spot),
      ...badge,
    ];
  }
  return spot.shape === EMPTY ? [] : [shape(document, 'circle', { r: String(spot.r) })];
}

/** @param {Spot} spot */
export function placeOf(spot) {
  return `translate(${spot.x} ${spot.y})`;
}

/**
 * @param {Document} document
 * @param {Spot} spot
 * @param {boolean} near
 * @param {Hands} hands
 */
export function spotted(document, spot, near, hands) {
  const label = near ? [shape(document, 'text', { y: String(spot.drop) }, spot.label)] : [];
  const keys =
    spot.shape === FOLD
      ? {
          tabindex: '0',
          role: 'button',
          'aria-label': `Unfold ${spot.id}: ${spot.label}`,
          onkeydown: (/** @type {globalThis.Event} */ event) => pressed(event, () => hands.unfold(spot.id)),
        }
      : {};
  return shape(
    document,
    'g',
    {
      class: `spot ${spot.shape} ${spot.tone}${spot.hue < 0 ? '' : ` held hue-${spot.hue}`}`,
      transform: placeOf(spot),
      'data-key': spot.key,
      onmousedown: (event) => hands.grab(event, spot.key, [spot.x, spot.y]),
      ...keys,
    },
    shape(document, 'title', {}, spot.hint),
    outlined(document, spot, near),
    label,
  );
}

/** @param {Group} group */
function toggleAt(group) {
  return { x: group.x + group.width - INSET - TOGGLE, y: group.y + INSET / HALF };
}

/**
 * @param {Document} document
 * @param {Group} group
 * @param {Hands} hands
 */
function toggle(document, group, hands) {
  const at = toggleAt(group);
  const fold = () => hands.fold(group.id);
  return shape(
    document,
    'g',
    {
      class: 'toggle',
      transform: `translate(${at.x} ${at.y})`,
      tabindex: '0',
      role: 'button',
      'aria-label': `Fold ${group.id}: ${group.label}`,
      onmousedown: (event) => event.stopPropagation(),
      onclick: fold,
      onkeydown: (event) => pressed(event, fold),
    },
    shape(document, 'title', {}, 'Fold this goal into one node'),
    shape(document, 'rect', { width: String(TOGGLE), height: String(TOGGLE), rx: '3' }),
    shape(document, 'path', { d: `M4 ${TOGGLE / HALF}H${TOGGLE - 4}` }),
  );
}

/**
 * @param {Group} group
 * @returns {Record<string, Record<string, string>>}
 */
function sizes(group) {
  const at = toggleAt(group);
  return {
    '.border': { x: String(group.x), y: String(group.y), width: String(group.width), height: String(group.height) },
    'text.title': { x: String(group.x + INSET), y: String(group.y + TITLE_DROP) },
    'text.key': { x: String(group.x + INSET), y: String(group.y + CAPTION_DROP) },
    '.toggle': { transform: `translate(${at.x} ${at.y})` },
  };
}

/**
 * @param {Document} document
 * @param {Group} group
 * @param {{ chosen: string, near: boolean }} how
 * @param {Hands} hands
 */
export function framed(document, group, { chosen, near }, hands) {
  const size = sizes(group);
  const texts = [
    shape(document, 'text', { ...size['text.title'], class: 'title' }, group.label),
    shape(document, 'text', { ...size['text.key'], class: 'key' }, group.caption),
  ];
  return shape(
    document,
    'g',
    {
      class: `frame ${group.tone}${group.id === chosen ? ' chosen' : ''}`,
      'data-key': group.key,
      onmousedown: (event) => hands.grab(event, group.key, [group.x, group.y]),
    },
    shape(document, 'title', {}, group.hint),
    shape(document, 'rect', { ...size['.border'], class: 'border', rx: String(INSET) }),
    near ? [...texts, toggle(document, group, hands)] : [],
  );
}

/**
 * @param {Element} drawn
 * @param {Group} group
 */
export function refit(drawn, group) {
  for (const [selector, attributes] of Object.entries(sizes(group))) {
    const part = drawn.querySelector(selector);
    for (const [name, value] of Object.entries(attributes)) {
      if (part !== null && part.getAttribute(name) !== value) {
        part.setAttribute(name, value);
      }
    }
  }
  const title = drawn.querySelector('text.title');
  if (title !== null && title.textContent !== group.label) {
    title.textContent = group.label;
  }
}

/**
 * @param {Document} document
 * @param {Wire} wire
 */
export function wired(document, wire) {
  return shape(document, 'path', { class: `wire ${wire.tone}`, d: route(wire) });
}
