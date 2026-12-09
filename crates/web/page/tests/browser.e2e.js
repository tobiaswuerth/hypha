import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import process from 'node:process';
import { test } from 'node:test';
import {
  broken,
  dimmed,
  CHANNELS,
  fills,
  HALF,
  hypha,
  launch,
  middle,
  narrow,
  PATIENCE_MS,
  project,
  rail,
  scrolled,
  serve,
  geometry,
  spilled,
  stripped,
  until,
  watched,
} from './browsing.js';

/** @typedef {import('playwright-core').Page} Page */
/** @typedef {import('./browsing.js').Place} Place */

const EARLY = 60;
const EVERY_MS = 200;
const LIVES_MS = 100_000;
const WRITTEN = 'the stand-in agent is at work';
const STAND_IN = `for (let n = 0; n < ${EARLY}; n += 1) console.log('${WRITTEN} ' + n);\nconst timer = setInterval(() => console.log('${WRITTEN} still'), ${EVERY_MS});\nsetTimeout(() => clearInterval(timer), ${LIVES_MS});\n`;
const ASKED = /asked a\d+'s run to stop/u;
const WROTE = new RegExp(WRITTEN, 'u');
const MOVED = 40;
const STEPS = 4;
const CHECKPOINTED = /done: timed the parser/u;
const FOUND = /Inserts take most of the time/u;
const PROFILED = 'Profile the importer';
const GOAL = /Cut the import time below 2 s/u;
const RAN = /^#1 a\d+ · plan/u;
const SPAWNED = /^.+ \d+ · \d+ (s|min)$/u;
const SPOTS = 2;
const WHOLE_MS = 120_000;
const COCKPIT = { width: 1280, height: 800 };
const WIDE = { width: 2400, height: 900 };
const LEAST_PANE = 360;
const DRAGGED_PX = 60;
const WITHIN_PX = 6;
const STEP_PERCENT = 2;
const WHEEL_UP = 1_000_000;
const STILL_FRAMES = 10;
const MOST_FRAMES = 600;
const NEAR = 24;
/** @type {{ state: 'visible', timeout: number }} */
const VISIBLE = { state: 'visible', timeout: PATIENCE_MS };
/** @type {{ state: 'hidden', timeout: number }} */
const HIDDEN = { state: 'hidden', timeout: PATIENCE_MS };

/**
 * @param {Page} page
 * @param {string} address
 */
async function first(page, address) {
  await page.goto(address);
  await page.locator('#view').waitFor(VISIBLE);
  return {
    title: await page.title(),
    goal: (await page.locator('#goals-body p').first().textContent()) ?? '',
    spots: await page.locator('#map-body .spot').count(),
    frames: await page.locator('#map-body .frame').count(),
    agent: await page.locator('#agents-body .agent .name').first().textContent(),
    note: (await page.locator('#agents-body .note').first().textContent()) ?? '',
  };
}

/**
 * @param {Page} page
 * @param {Place} folder
 */
async function followed(page, folder) {
  hypha(folder, ['add', 'finding', 'Inserts take most of the time', '--refs', 'bench/import.txt'], 'b');
  await page.locator('#tab-activity').click();
  const fresh = page.locator('#activity-body li.fresh').first();
  await fresh.waitFor(VISIBLE);
  return (await fresh.textContent()) ?? '';
}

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

/** @param {Page} page */
async function traced(page) {
  await page.locator('#agents-body .card button', { hasText: 'Trace' }).click();
  await page.locator('#dock').waitFor(VISIBLE);
  const quiet = await page.locator('#panes .events .event').count();
  await page.locator('#panes .head button', { hasText: 'All' }).click();
  await page.locator('#panes .events .event', { hasText: WROTE }).first().waitFor(VISIBLE);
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

/** @param {Page} page */
function shell(page) {
  return page.evaluate(() => {
    const [detail, grip] = ['#detail', '#group-g6'].map((one) => document.querySelector(one)?.getBoundingClientRect());
    return {
      still: document.documentElement.scrollHeight <= window.innerHeight,
      clear: Number(detail?.bottom) <= Number(grip?.top),
    };
  });
}

/** @param {Page} page */
async function detailed(page) {
  await page.locator('#map-body .spot.task').first().click();
  await page.locator('#detail').waitFor(VISIBLE);
  const told = await page.evaluate(() => ({
    title: document.querySelector('#detail-head h3')?.textContent ?? '',
    chip: document.querySelector('#detail-head .chip')?.textContent ?? '',
    spilled: ['#detail', '#detail-head', '#detail-text', '#detail-text .body']
      .map((one) => document.querySelector(one))
      .filter((one) => one !== null && one.scrollWidth > one.clientWidth).length,
  }));
  await page.keyboard.press('Escape');
  await page.locator('#detail').waitFor(HIDDEN);
  return told;
}

/**
 * @param {Page} page
 * @param {string} other
 */
async function created(page, other) {
  await page.locator('#plus').click();
  await page.locator('#folder').fill(other);
  await page.locator('#create').click();
  await page.locator('#notice', { hasText: 'created the project in' }).waitFor(VISIBLE);
  await page.waitForFunction((name) => document.title === `hypha · ${name}`, basename(other), {
    timeout: PATIENCE_MS,
  });
  return page.locator('#projects .project').count();
}

/** @param {Page} page */
async function dragged(page) {
  const task = page.locator('#map-body .spot.task').first();
  const before = await task.getAttribute('transform');
  const box = await task.boundingBox();
  const [x, y] = [Number(box?.x) + Number(box?.width) / HALF, Number(box?.y) + Number(box?.height) / HALF];
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + MOVED, y + MOVED, { steps: STEPS });
  await page.mouse.up();
  const after = await page.locator('#map-body .spot.task').first().getAttribute('transform');
  const kept = await page.evaluate(() => Object.keys(localStorage).filter((key) => key.startsWith('hypha.places:')));
  return { moved: before !== after, kept: kept.length, open: await page.locator('#detail').isVisible() };
}

/**
 * @param {Page} page
 * @param {string} agent
 */
async function driven(page, agent) {
  await page.locator('#settings').waitFor(VISIBLE);
  const [unset, dim] = [await page.locator('#setup').isVisible(), await dimmed(page)];
  await page.locator('#command').fill(`"${process.execPath}" "${agent}" {file}`);
  await page.locator('#driving button[type="submit"]').click();
  await page.keyboard.press('Escape');
  await page.locator('#target').fill('Ship the importer');
  await page.locator('#check').fill('the release notes name it');
  await page.locator('#goaling button').click();
  await page.locator('#goals-body .tabs button').waitFor(VISIBLE);
  await page.locator('#start').click();
  await page.locator('#agents-body .card.hue-0').waitFor(VISIBLE);
  await page.locator('#agents-body progress').waitFor(VISIBLE);
  const setup = { unset, dim, set: await page.locator('#setup').isVisible() };
  const dock = await traced(page);
  await page.locator('#tab-activity').click();
  await page.locator('#activity-body .id').first().click();
  await page.locator('#detail').waitFor(VISIBLE);
  const laid = await shell(page);
  await page.keyboard.press('Escape');
  await page.locator('#detail').waitFor(HIDDEN);
  await page.locator('#pause').click();
  await page.locator('#start').waitFor(VISIBLE);
  await page.locator('#agents-body .halt').click();
  await page.locator('#notice', { hasText: ASKED }).waitFor(VISIBLE);
  await page.locator('#agents-body .card:not(.over)').waitFor(HIDDEN);
  await page.locator('#panes .pane.live').waitFor(HIDDEN);
  await page.locator('#tab-shifts').click();
  return { dock, laid, setup, row: (await page.locator('#runs-body li').first().textContent()) ?? '' };
}

/**
 * @param {Page} page
 * @param {Place} place
 */
async function arranged(page, place) {
  const before = await geometry(page);
  const [tab, map] = [await middle(page, '#tab-goals'), await middle(page, '#group-g4')];
  await page.mouse.move(tab.x, tab.y);
  await page.mouse.down();
  await page.mouse.move(map.left + MOVED, map.y, { steps: STEPS });
  await page.mouse.up();
  const docked = await geometry(page);
  const bar = await middle(page, '#bar-s2-1');
  await page.mouse.move(bar.x, bar.y);
  await page.mouse.down();
  await page.mouse.move(bar.x + DRAGGED_PX, bar.y, { steps: STEPS });
  await page.mouse.up();
  const narrowed = await geometry(page);
  const kept = join(place.folder, '.hypha', 'layout.json');
  const saved = await until(() => existsSync(kept) && readFileSync(kept, 'utf8').includes('"goals"'));
  await page.reload();
  await page.locator('#view').waitFor(VISIBLE);
  const reloaded = await geometry(page);
  const splitter = page.locator('#bar-s2-1');
  const value = Number(await splitter.getAttribute('aria-valuenow'));
  await splitter.focus();
  await page.keyboard.press('ArrowRight');
  const stepped = Number(await splitter.getAttribute('aria-valuenow')) - value;
  await page.locator('#settings-open').click();
  await page.locator('#settings-tab-layout').click();
  await page.locator('#layout-save').click();
  await page.keyboard.press('Escape');
  await page.locator('#notice', { hasText: 'default' }).waitFor(VISIBLE);
  const home = join(place.home, 'layout.json');
  return {
    docked: !before.tall && docked.tall && docked.left,
    narrowed: Math.abs(docked.wide - narrowed.wide - DRAGGED_PX) < WITHIN_PX,
    saved,
    reloaded: reloaded.tall && reloaded.left,
    stepped,
    default: await until(() => existsSync(home)),
  };
}

/** @param {Page} page */
async function toggled(page) {
  const [start, map] = [await page.locator('#start').boundingBox(), await page.locator('#map').boundingBox()];
  await page.locator('#panels').click();
  const agents = page.locator('#panel-list button', { hasText: 'Agents' });
  await agents.click();
  await page.locator('#workers').waitFor(HIDDEN);
  const told = (await page.locator('#panels').textContent()) ?? '';
  await agents.click();
  await page.locator('#workers').waitFor(VISIBLE);
  await page.keyboard.press('Escape');
  await page.locator('#panel-list').waitFor(HIDDEN);
  return { above: Number(start?.y) < Number(map?.y), told };
}

/** @param {Page} page */
async function filled(page) {
  await page.setViewportSize(WIDE);
  const wide = await fills(page);
  await page.reload();
  await page.locator('#view').waitFor(VISIBLE);
  const loaded = await fills(page);
  await page.setViewportSize(COCKPIT);
  return { wide, loaded, back: await fills(page) };
}

/** @param {Page} page */
async function stopped(page) {
  await page.locator('#settings-open').click();
  await page.locator('#settings-tab-server').click();
  await page.locator('#stop').click();
  await page.locator('#live', { hasText: 'stopped' }).waitFor(VISIBLE);
}

test('the view follows a project live in a real browser, creates another, drives an agent in it and stops', {
  timeout: WHOLE_MS,
}, async () => {
  const [home, folder, other] = [0, 1, 2].map(() => realpathSync(mkdtempSync(join(tmpdir(), 'hypha-e2e-'))));
  const place = { home: String(home), folder: String(folder) };
  const agent = join(place.home, 'agent.mjs');
  writeFileSync(agent, STAND_IN);
  project(place);
  const { child, address, ended } = await serve(place);
  const browser = await launch(CHANNELS, []);
  try {
    const page = await browser.newPage({ viewport: COCKPIT });
    const errors = watched(page);
    const seen = await first(page, address);
    assert.equal(seen.title, `hypha · ${basename(place.folder)}`);
    assert.match(seen.goal, GOAL);
    assert.equal(seen.spots, SPOTS);
    assert.equal(seen.frames, 1);
    assert.equal(seen.agent, 'a');
    assert.match(seen.note, CHECKPOINTED);
    assert.match(await followed(page, place), FOUND);
    assert.deepEqual(await broken(page), []);
    assert.deepEqual(await spilled(page), []);
    assert.deepEqual(await toggled(page), { above: true, told: 'Panels · 1 hidden' });
    assert.deepEqual(await detailed(page), { title: PROFILED, chip: 'running: a', spilled: 0 });
    assert.deepEqual(await dragged(page), { moved: true, kept: 1, open: false });
    assert.deepEqual(await rail(page), { small: true, still: true, told: { disabled: 'true', tabindex: '-1' } });
    assert.deepEqual(await arranged(page, place), {
      docked: true,
      narrowed: true,
      saved: true,
      reloaded: true,
      stepped: STEP_PERCENT,
      default: true,
    });
    assert.deepEqual(await filled(page), { wide: true, loaded: true, back: true });
    assert.deepEqual(await narrow(page), { row: true, clear: true });
    assert.deepEqual(await stripped(page), { narrow: true, down: true, back: true, focus: 'tab-activity' });
    assert.deepEqual(await scrolled(page), { overflows: true, bare: true, scrolls: true, same: true });
    assert.equal(await created(page, String(other)), 2);
    assert.equal((await geometry(page)).tall, true);
    const drove = await driven(page, agent);
    assert.match(drove.row, RAN);
    assert.deepEqual(drove.setup, { unset: true, dim: true, set: false });
    const { strip, ...dock } = drove.dock;
    assert.deepEqual(dock, { held: { down: false, end: false }, wide: true, quiet: 0 });
    assert.match(strip, SPAWNED);
    assert.deepEqual(drove.laid, { still: true, clear: true });
    await stopped(page);
    assert.equal(await ended, 0);
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
    child.kill();
    await ended;
    for (const made of [home, folder, other]) {
      rmSync(String(made), { recursive: true, force: true, maxRetries: 5 });
    }
  }
});
