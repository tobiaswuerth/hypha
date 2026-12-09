import { PATIENCE_MS } from './browsing.js';

/** @typedef {import('playwright-core').Page} Page */

const LEAST_PANE = 360;
const WHEEL_UP = 1_000_000;
const STILL_FRAMES = 10;
const MOST_FRAMES = 600;
const NEAR = 24;
/** @type {{ state: 'visible', timeout: number }} */
const VISIBLE = { state: 'visible', timeout: PATIENCE_MS };
/** @type {{ state: 'hidden', timeout: number }} */
const HIDDEN = { state: 'hidden', timeout: PATIENCE_MS };

/** @param {Page} page */
function atEnd(page) {
  return page.waitForFunction(
    (near) => {
      const list = document.querySelector('#panes .events');
      return (
        list !== null &&
        list.scrollHeight > list.clientHeight &&
        list.scrollHeight - list.scrollTop - list.clientHeight <= near
      );
    },
    NEAR,
    { timeout: PATIENCE_MS },
  );
}

/**
 * @param {Element} list
 * @param {number} up
 */
function wheeled(list, up) {
  list.dispatchEvent(new WheelEvent('wheel', { deltaY: -up, bubbles: true }));
  list.scrollTop = Math.max(0, list.scrollTop - up);
}

/**
 * @param {Element} list
 * @param {{ still: number, most: number }} frames
 * @returns {Promise<{ top: number, height: number, client: number }>}
 */
function settled(list, { still, most }) {
  return new Promise((resolve) => {
    const seen = { top: list.scrollTop, same: 0, frames: 0 };
    const look = () => {
      seen.same = list.scrollTop === seen.top ? seen.same + 1 : 0;
      seen.top = list.scrollTop;
      seen.frames += 1;
      if (seen.same >= still || seen.frames >= most) {
        resolve({ top: seen.top, height: list.scrollHeight, client: list.clientHeight });
      } else {
        requestAnimationFrame(look);
      }
    };
    requestAnimationFrame(look);
  });
}

/**
 * @param {Page} page
 * @param {RegExp} wrote
 */
async function traced(page, wrote) {
  await page.locator('#agents-body .card button', { hasText: 'Trace' }).click();
  await page.locator('#dock').waitFor(VISIBLE);
  const quiet = await page.locator('#panes .events .event').count();
  await page.locator('#panes .head button', { hasText: 'All' }).click();
  await page.locator('#panes .events .event', { hasText: wrote }).first().waitFor(VISIBLE);
  await atEnd(page);
  const events = page.locator('#panes .events').first();
  const frames = { still: STILL_FRAMES, most: MOST_FRAMES };
  const before = await events.evaluate(settled, frames);
  await events.evaluate(wheeled, WHEEL_UP);
  await page.locator('#panes .news').waitFor(VISIBLE);
  await page.waitForFunction(
    (grown) => Number(document.querySelector('#panes .events')?.scrollHeight) > grown,
    before.height + NEAR,
    { timeout: PATIENCE_MS },
  );
  const after = await events.evaluate(settled, frames);
  const held = { down: after.top > before.top, end: after.height - after.top - after.client <= NEAR };
  await page.locator('#panes .news').click();
  await page.locator('#panes .news').waitFor(HIDDEN);
  await atEnd(page);
  const pane = await page.locator('#panes .pane').first().boundingBox();
  const chip = page.locator('#panes .strip .chip').first();
  await chip.waitFor(VISIBLE);
  const strip = (await chip.textContent()) ?? '';
  return { held, wide: Number(pane?.width) >= LEAST_PANE, quiet, strip };
}

export { traced };
