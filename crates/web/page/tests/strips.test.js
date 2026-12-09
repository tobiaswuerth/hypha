import assert from 'node:assert/strict';
import { test } from 'node:test';
import { GROW } from '../frame.js';
import { parse } from '../stored.js';
import { areas, isSplit, NAMES, toggled, usual } from '../tiles.js';
import { frame, like, opened, sample } from './fake.js';
import { all, click, measure, needed, pointer, settle } from './dom.js';

/** @typedef {import('happy-dom').Window} Window */
/** @typedef {import('../types.js').Layout} Layout */

const DRIVEN = like({ drive: { ...sample.drive, command: 'agent {brief}' } });

/** @param {string[]} ids */
function stored(ids) {
  const layout = ids.reduce((each, id) => toggled(each, id), usual());
  return opened({
    '/api/look': () => ({ body: DRIVEN }),
    '/api/arrangement': () => ({ body: { layout, source: 'project', message: '' } }),
  });
}

/**
 * @param {Window} window
 * @param {string} id
 */
function drawn(window, id) {
  const group = needed(window, `#group-${id}`);
  return {
    strip: group.classList.contains('strip'),
    folded: group.classList.contains('folded'),
    orientation: needed(window, `#group-${id} [role="tablist"]`).getAttribute('aria-orientation'),
    fold: needed(window, `#group-${id} .group-fold`).getAttribute('title'),
    flex: group.style.flex,
  };
}

/**
 * @param {Window} window
 * @param {string} selector
 * @param {string} key
 */
async function keyed(window, selector, key) {
  const event = new window.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true });
  needed(window, selector).dispatchEvent(event);
  await settle();
  return event.defaultPrevented;
}

/** @param {{ sent: (path: string) => Record<string, unknown>[] }} page */
function sizes(page) {
  const [last] = page.sent('/api/arrangement-keep').slice(-1);
  const layout = parse(last?.['layout']);
  const split = layout === null ? undefined : areas(layout.root).find((area) => area.id === 's2');
  return split !== undefined && isSplit(split) ? split.sizes.map((size) => Math.round(size * 1000) / 1000) : [];
}

/**
 * @param {Window} window
 * @param {string} id
 */
function bar(window, id) {
  const made = needed(window, `#bar-${id}`);
  return {
    disabled: made.getAttribute('aria-disabled'),
    tabindex: made.getAttribute('tabindex'),
    label: made.getAttribute('aria-label'),
  };
}

test('given a folded area beside others in a row, it is a strip at its side with its tabs written down it', async () => {
  const page = await stored(['g5']);
  assert.deepEqual(drawn(page.window, 'g5'), {
    strip: true,
    folded: true,
    orientation: 'vertical',
    fold: 'Unfold this area',
    flex: '0 0 auto',
  });
  assert.deepEqual(all(page.window, '#group-g5 [role="tab"]'), ['Knowledge', 'Runs', 'Activity', 'Roles', 'Node']);
  assert.equal(needed(page.window, '#group-g4').style.flex, `${0.5 * GROW} 1 0px`);
});

test('given a folded area in a column, it keeps its heading across, and an open area in a row says it folds to a strip', async () => {
  const page = await stored(['g1']);
  assert.deepEqual(drawn(page.window, 'g1'), {
    strip: false,
    folded: true,
    orientation: 'horizontal',
    fold: 'Unfold this area',
    flex: '0 0 auto',
  });
  assert.deepEqual(drawn(page.window, 'g5'), {
    strip: false,
    folded: false,
    orientation: 'horizontal',
    fold: 'Fold this area to a strip at its side',
    flex: `${0.25 * GROW} 1 0px`,
  });
  assert.equal(drawn(page.window, 'g2').fold, 'Fold this area to its heading');
});

test('when its fold button is pressed, an area in a row becomes a strip, and pressing a tab of the strip unfolds it on that tab with its tabs across again', async () => {
  const page = await stored([]);
  await click(page.window, '#group-g5 .group-fold');
  assert.equal(drawn(page.window, 'g5').strip, true);
  await click(page.window, '#tab-activity');
  assert.deepEqual(drawn(page.window, 'g5'), {
    strip: false,
    folded: false,
    orientation: 'horizontal',
    fold: 'Fold this area to a strip at its side',
    flex: `${0.25 * GROW} 1 0px`,
  });
  assert.equal(needed(page.window, '#tab-activity').getAttribute('aria-selected'), 'true');
  assert.equal(needed(page.window, '#activity').hidden, false);
});

test('the tabs of a strip walk with the up and down keys and stay folded until one is pressed', async () => {
  const page = await stored(['g5']);
  const focused = () => page.window.document.activeElement?.id;
  const reachable = () => all(page.window, '#group-g5 [role="tab"][tabindex="0"]');
  assert.equal(await keyed(page.window, '#tab-knowledge', 'ArrowRight'), false);
  assert.equal(await keyed(page.window, '#tab-knowledge', 'ArrowLeft'), false);
  assert.equal(await keyed(page.window, '#tab-knowledge', 'ArrowDown'), true);
  assert.equal(focused(), 'tab-shifts');
  assert.deepEqual(reachable(), ['Runs']);
  assert.equal(await keyed(page.window, '#tab-shifts', 'ArrowUp'), true);
  assert.equal(await keyed(page.window, '#tab-knowledge', 'ArrowUp'), true);
  assert.equal(focused(), 'tab-detail');
  assert.equal(await keyed(page.window, '#tab-detail', 'Home'), true);
  assert.equal(focused(), 'tab-knowledge');
  assert.equal(await keyed(page.window, '#tab-knowledge', 'End'), true);
  assert.equal(focused(), 'tab-detail');
  assert.deepEqual(drawn(page.window, 'g5').folded, true);
  assert.equal(needed(page.window, '#tab-knowledge').getAttribute('aria-selected'), 'true');
  assert.deepEqual(page.sent('/api/arrangement-keep'), []);
  await click(page.window, '#tab-detail');
  assert.equal(drawn(page.window, 'g5').orientation, 'horizontal');
  assert.equal(await keyed(page.window, '#tab-detail', 'ArrowDown'), false);
  assert.equal(await keyed(page.window, '#tab-detail', 'ArrowRight'), true);
  assert.equal(needed(page.window, '#tab-knowledge').getAttribute('aria-selected'), 'true');
});

test('a splitter with a folded area on one side and no open area beyond it moves nothing, by key or by drag', async () => {
  const page = await stored(['g5']);
  assert.deepEqual(bar(page.window, 's2-1'), { disabled: 'true', tabindex: '-1', label: 'Resize Map and Knowledge' });
  assert.deepEqual(bar(page.window, 's1-1'), {
    disabled: 'true',
    tabindex: '-1',
    label: 'Resize Needs you and Traces',
  });
  assert.deepEqual(bar(page.window, 's2-0'), { disabled: 'false', tabindex: '0', label: 'Resize Needs you and Map' });
  assert.equal(await keyed(page.window, '#bar-s2-1', 'ArrowLeft'), false);
  measure(page.window, '#group-g4', { left: 250, top: 0, width: 700, height: 600 });
  await pointer(page.window, '#bar-s2-1', 'pointerdown', { x: 953 });
  await pointer(page.window, '#bar-s2-1', 'pointermove', { x: 600 });
  assert.deepEqual(page.frames, []);
  await pointer(page.window, '#bar-s2-1', 'pointerup', { x: 600 });
  assert.equal(drawn(page.window, 'g5').flex, '0 0 auto');
  assert.equal(page.window.document.body.classList.contains('sizing-row'), false);
  assert.deepEqual(page.sent('/api/arrangement-keep'), []);
});

test('a splitter beside a folded area moves the border between the nearest open areas around it, and the folded one keeps its size', async () => {
  const page = await stored(['g4']);
  assert.deepEqual(bar(page.window, 's2-0'), {
    disabled: 'false',
    tabindex: '0',
    label: 'Resize Needs you and Knowledge',
  });
  assert.deepEqual(bar(page.window, 's2-1'), {
    disabled: 'false',
    tabindex: '0',
    label: 'Resize Needs you and Knowledge',
  });
  measure(page.window, '#split-s3', { left: 0, top: 0, width: 500, height: 600 });
  measure(page.window, '#group-g5', { left: 540, top: 0, width: 500, height: 600 });
  await pointer(page.window, '#bar-s2-1', 'pointerdown', { x: 537 });
  await pointer(page.window, '#bar-s2-1', 'pointermove', { x: 437 });
  await frame(page);
  assert.equal(needed(page.window, '#split-s3').style.flexGrow, '200');
  assert.equal(needed(page.window, '#group-g5').style.flexGrow, '300');
  assert.equal(drawn(page.window, 'g4').flex, '0 0 auto');
  await pointer(page.window, '#bar-s2-1', 'pointerup', { x: 437 });
  assert.deepEqual(sizes(page), [0.2, 0.5, 0.3]);
  assert.equal(await keyed(page.window, '#bar-s2-0', 'ArrowRight'), true);
  assert.deepEqual(sizes(page), [0.22, 0.5, 0.28]);
  await pointer(page.window, '#bar-s2-0', 'pointerdown', { x: 300 });
  await pointer(page.window, '#bar-s2-0', 'pointermove', { x: 400 });
  await frame(page);
  assert.equal(Math.round(Number(needed(page.window, '#split-s3').style.flexGrow)), 270);
  assert.equal(Math.round(Number(needed(page.window, '#group-g5').style.flexGrow)), 230);
  assert.equal(drawn(page.window, 'g4').flex, '0 0 auto');
});

test('a strip whose row goes when the areas beside it are hidden stands in a column and gets its heading back', async () => {
  const page = await stored(['g5']);
  for (const name of ['map', 'flow', 'needs', 'goals', 'workers']) {
    await click(page.window, `#panel-list button[data-panel="${name}"]`);
  }
  assert.deepEqual(drawn(page.window, 'g5'), {
    strip: false,
    folded: true,
    orientation: 'horizontal',
    fold: 'Unfold this area',
    flex: '0 0 auto',
  });
});

test('given folded neighbours in one row, each is a strip and no splitter between them moves anything', async () => {
  const page = await stored(['g4', 'g5']);
  assert.equal(drawn(page.window, 'g4').strip, true);
  assert.equal(drawn(page.window, 'g5').strip, true);
  assert.equal(bar(page.window, 's2-0').disabled, 'true');
  assert.equal(bar(page.window, 's2-1').disabled, 'true');
  await click(page.window, '#tab-flow');
  assert.equal(drawn(page.window, 'g4').strip, false);
  assert.equal(bar(page.window, 's2-0').disabled, 'false');
  assert.equal(bar(page.window, 's2-1').disabled, 'true');
});

test('a layout stored with only one area, folded, keeps its heading, since no row holds it', async () => {
  /** @type {Layout} */
  const layout = { version: 1, root: { id: 'g1', panels: NAMES, active: 'map', folded: true } };
  const page = await opened({
    '/api/look': () => ({ body: DRIVEN }),
    '/api/arrangement': () => ({ body: { layout, source: 'project', message: '' } }),
  });
  assert.equal(drawn(page.window, 'g1').strip, false);
});

test('when a tab of a strip is pressed from the keyboard, the focus stays on that tab as the area unfolds', async () => {
  const page = await stored(['g5']);
  const focused = () => page.window.document.activeElement;
  needed(page.window, '#tab-activity').focus();
  await click(page.window, '#tab-activity');
  assert.equal(focused()?.id, 'tab-activity');
  assert.equal(focused()?.isConnected, true);
  assert.equal(drawn(page.window, 'g5').strip, false);
});

test('when the fold button of an area is pressed from the keyboard, the focus stays on its button', async () => {
  const page = await stored([]);
  const focused = () => page.window.document.activeElement;
  needed(page.window, '#group-g5 .group-fold').focus();
  await click(page.window, '#group-g5 .group-fold');
  assert.equal(drawn(page.window, 'g5').strip, true);
  assert.equal(focused()?.isConnected, true);
  assert.equal(focused()?.closest('.group')?.id, 'group-g5');
  assert.equal(focused()?.classList.contains('group-fold'), true);
  await click(page.window, '#group-g5 .group-fold');
  assert.equal(focused()?.classList.contains('group-fold'), true);
  assert.equal(focused()?.getAttribute('aria-expanded'), 'true');
});

test('when no element has the focus at all, a fold redraws the tabs and gives the focus to none', async () => {
  const page = await stored([]);
  Object.defineProperty(page.window.document, 'activeElement', { value: null, configurable: true });
  await click(page.window, '#group-g5 .group-fold');
  assert.equal(drawn(page.window, 'g5').strip, true);
});

test('a split whose areas are all folded counts as folded: its splitter moves nothing and it takes only the room it needs', async () => {
  const page = await stored(['g1', 'g2', 'g3', 'g5']);
  assert.equal(needed(page.window, '#split-s3').style.flex, '0 1 auto');
  assert.equal(needed(page.window, '#group-g4').style.flex, `${0.5 * GROW} 1 0px`);
  assert.deepEqual(bar(page.window, 's2-0'), { disabled: 'true', tabindex: '-1', label: 'Resize Needs you and Map' });
  assert.deepEqual(bar(page.window, 's2-1'), { disabled: 'true', tabindex: '-1', label: 'Resize Map and Knowledge' });
  assert.equal(await keyed(page.window, '#bar-s2-0', 'ArrowRight'), false);
  measure(page.window, '#split-s3', { left: 0, top: 0, width: 324, height: 600 });
  await pointer(page.window, '#bar-s2-0', 'pointerdown', { x: 327 });
  await pointer(page.window, '#bar-s2-0', 'pointermove', { x: 600 });
  assert.deepEqual(page.frames, []);
  await pointer(page.window, '#bar-s2-0', 'pointerup', { x: 600 });
  assert.deepEqual(page.sent('/api/arrangement-keep'), []);
  await click(page.window, '#tab-goals');
  assert.equal(needed(page.window, '#split-s3').style.flex, `${0.25 * GROW} 1 0px`);
  assert.equal(bar(page.window, 's2-0').disabled, 'false');
});

test('a row whose areas are all folded takes only the room its strips need in the column that holds it', async () => {
  const page = await stored(['g4', 'g5']);
  assert.equal(needed(page.window, '#split-s2').style.flex, `${(1 - 0.12) * 0.625 * GROW} 1 0px`);
  await click(page.window, '#group-g1 .group-fold');
  await click(page.window, '#group-g2 .group-fold');
  await click(page.window, '#group-g3 .group-fold');
  assert.equal(needed(page.window, '#split-s2').style.flex, '0 1 auto');
  assert.equal(needed(page.window, '#split-s1').style.flex, '1 1 0px');
});
