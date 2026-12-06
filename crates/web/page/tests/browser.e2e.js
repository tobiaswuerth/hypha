import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import process from 'node:process';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';

/** @typedef {import('node:child_process').ChildProcess} ChildProcess */
/** @typedef {import('playwright-core').Browser} Browser */
/** @typedef {import('playwright-core').Page} Page */
/** @typedef {{ home: string, folder: string }} Place */

const ROOT = new URL('../../../../', import.meta.url);
const BINARY = fileURLToPath(new URL(`target/debug/hypha${process.platform === 'win32' ? '.exe' : ''}`, ROOT));
const CHANNELS = ['chrome', 'msedge'];
const AGENT = 'HYPHA_AGENT';
const EARLY = 60;
const EVERY_MS = 200;
const LIVES_MS = 100_000;
const WRITTEN = 'the stand-in agent is at work';
const STAND_IN = `for (let n = 0; n < ${EARLY}; n += 1) console.log('${WRITTEN} ' + n);\nconst timer = setInterval(() => console.log('${WRITTEN} still'), ${EVERY_MS});\nsetTimeout(() => clearInterval(timer), ${LIVES_MS});\n`;
const ASKED = /asked a\d+'s run to stop/u;
const WROTE = new RegExp(WRITTEN, 'u');
const MOVED = 40;
const STEPS = 4;
const ADDRESS = /http:\/\/127\.0\.0\.1:\d+\/#[0-9a-f]+/u;
const CHECKPOINTED = /done: timed the parser/u;
const FOUND = /Inserts take most of the time/u;
const PROFILED = /Profile the importer/u;
const GOAL = /Cut the import time below 2 s/u;
const RAN = /^#1 a\d+ · plan/u;
const SPAWNED = /^.+ \d+ · \d+ (s|min)$/u;
const SPOTS = 4;
const HALF = 2;
const PATIENCE_MS = 15_000;
const WHOLE_MS = 120_000;
const FAILED = 400;
const COCKPIT = { width: 1280, height: 800 };
const ONE_LINE = 1.5;
const LEAST_PANE = 360;
const DRAGGED_PX = 60;
const WITHIN_PX = 6;
const STEP_PERCENT = 2;
const POLL_MS = 50;
const WHEEL_UP = 1_000_000;
const NEAR = 24;
/** @type {{ state: 'visible', timeout: number }} */
const VISIBLE = { state: 'visible', timeout: PATIENCE_MS };
/** @type {{ state: 'hidden', timeout: number }} */
const HIDDEN = { state: 'hidden', timeout: PATIENCE_MS };

/**
 * @param {string} home
 * @param {string} agent
 */
function among(home, agent) {
  return { ...process.env, HYPHA_HOME: home, HYPHA_ROLE: '', [AGENT]: agent };
}

/**
 * @param {Place} place
 * @param {string[]} words
 * @param {string} agent
 */
function hypha(place, words, agent = '') {
  const run = spawnSync(BINARY, words, { cwd: place.folder, env: among(place.home, agent), encoding: 'utf8' });
  if (run.status !== 0) {
    throw new Error(`hypha ${words.join(' ')} failed: ${run.stderr}`);
  }
  return run.stdout;
}

/** @param {Place} folder */
function project(folder) {
  hypha(folder, ['init']);
  const cut = ['add', 'goal', 'Cut the import time below 2 s', '--criterion', 'a 10k-row import takes under 2 s'];
  const [, goal = ''] = hypha(folder, cut).split(' ');
  hypha(folder, [
    'add',
    'task',
    'Profile the importer',
    '--parent',
    goal,
    '--criterion',
    'a profile names the slowest step',
  ]);
  hypha(folder, ['next', '--claim'], 'a');
  hypha(folder, ['checkpoint', '--done', 'timed the parser'], 'a');
  hypha(folder, ['add', 'finding', 'The parser allocates a buffer per row'], 'a');
}

/**
 * @param {Place} place
 * @returns {Promise<{ child: ChildProcess, address: string, ended: Promise<number | null> }>}
 */
function serve(place) {
  const env = among(place.home, '');
  const words = ['serve', '--port', '0', '--every', '1'];
  const child = spawn(BINARY, words, { cwd: place.folder, stdio: ['ignore', 'pipe', 'pipe'], env });
  /** @type {Promise<number | null>} */
  const ended = new Promise((resolve) => {
    child.on('exit', resolve);
  });
  return new Promise((resolve, reject) => {
    let said = '';
    child.stdout?.setEncoding('utf8');
    child.stdout?.on('data', (/** @type {string} */ chunk) => {
      said += chunk;
      const [address] = said.match(ADDRESS) ?? [];
      if (address !== undefined) {
        resolve({ child, address, ended });
      }
    });
    child.on('exit', (code) => reject(new Error(`hypha serve ended with ${code} before it said its address: ${said}`)));
  });
}

/**
 * @param {string[]} channels
 * @param {string[]} failures
 * @returns {Promise<Browser>}
 */
async function launch(channels, failures) {
  const { HYPHA_BROWSER: path = '' } = process.env;
  if (path !== '') {
    return chromium.launch({ executablePath: path });
  }
  const [channel, ...rest] = channels;
  if (channel === undefined) {
    throw new Error(
      `no browser to test the page in: install Chrome or Edge, or set HYPHA_BROWSER\n${failures.join('\n')}`,
    );
  }
  try {
    return await chromium.launch({ channel });
  } catch (failure) {
    return launch(rest, [...failures, `${channel}: ${String(failure).split('\n')[0]}`]);
  }
}

/** @param {Page} page */
function watched(page) {
  /** @type {string[]} */
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  page.on('console', (said) => {
    if (said.type() === 'error') {
      errors.push(said.text());
    }
  });
  page.on('response', (response) => {
    if (response.status() >= FAILED) {
      errors.push(`${response.status()} ${response.url()}`);
    }
  });
  page.on('dialog', (dialog) => dialog.accept());
  return errors;
}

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
function broken(page) {
  return page.evaluate(
    (most) =>
      [...document.querySelectorAll('.id, .command, .event .meta')]
        .filter((one) => one.clientHeight > most * Number.parseFloat(getComputedStyle(one).lineHeight))
        .map((one) => one.textContent),
    ONE_LINE,
  );
}

/** @param {Page} page */
function spilled(page) {
  return page.evaluate(() =>
    [...document.querySelectorAll('section, section .body')]
      .filter((one) => one.scrollWidth > one.clientWidth)
      .map((one) => one.id),
  );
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

/** @param {Page} page */
async function traced(page) {
  await page.locator('#agents-body .card button', { hasText: 'Trace' }).click();
  await page.locator('#dock').waitFor(VISIBLE);
  const quiet = await page.locator('#panes .events .event').count();
  await page.locator('#panes .head button', { hasText: 'All' }).click();
  await page.locator('#panes .events .event', { hasText: WROTE }).first().waitFor(VISIBLE);
  await atEnd(page);
  const events = page.locator('#panes .events').first();
  await events.hover();
  await page.mouse.wheel(0, -WHEEL_UP);
  await page.locator('#panes .news').waitFor(VISIBLE);
  const kept = await events.evaluate((list) => list.scrollTop);
  await page.locator('#panes .news').click();
  await page.locator('#panes .news').waitFor(HIDDEN);
  await atEnd(page);
  const pane = await page.locator('#panes .pane').first().boundingBox();
  const chip = page.locator('#panes .strip .chip').first();
  await chip.waitFor(VISIBLE);
  const strip = (await chip.textContent()) ?? '';
  return { kept, wide: Number(pane?.width) >= LEAST_PANE, quiet, strip };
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
  const shown = (await page.locator('#detail-text').textContent()) ?? '';
  await page.keyboard.press('Escape');
  await page.locator('#detail').waitFor(HIDDEN);
  return shown;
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
  await page.locator('#tab-drive').click();
  await page.locator('#command').fill(`"${process.execPath}" "${agent}" {file}`);
  await page.locator('#target').fill('Ship the importer');
  await page.locator('#check').fill('the release notes name it');
  await page.locator('#goaling button').click();
  await page.locator('#goals-body .tabs button').waitFor(VISIBLE);
  await page.locator('#start').click();
  await page.locator('#agents-body .card.hue-0').waitFor(VISIBLE);
  await page.locator('#agents-body progress').waitFor(VISIBLE);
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
  return { dock, laid, row: (await page.locator('#runs-body li').first().textContent()) ?? '' };
}

/** @param {Page} page */
function geometry(page) {
  return page.evaluate(() => {
    const [goals, map] = ['#goals', '#map'].map((one) => document.querySelector(one)?.getBoundingClientRect());
    return {
      left: Number(goals?.right) <= Number(map?.left) + 1,
      tall: Math.abs(Number(goals?.height) - Number(map?.height)) < 4,
      wide: Number(map?.width),
    };
  });
}

/**
 * @param {Page} page
 * @param {string} selector
 */
async function middle(page, selector) {
  const box = await page.locator(selector).boundingBox();
  return {
    x: Number(box?.x) + Number(box?.width) / HALF,
    y: Number(box?.y) + Number(box?.height) / HALF,
    left: Number(box?.x),
  };
}

/** @param {() => boolean} check */
async function until(check) {
  const end = Date.now() + PATIENCE_MS;
  while (!check() && Date.now() < end) {
    await new Promise((resolve) => {
      setTimeout(resolve, POLL_MS);
    });
  }
  return check();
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
  await page.locator('#layout-save').click();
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
async function stopped(page) {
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
    assert.equal(seen.agent, 'a');
    assert.match(seen.note, CHECKPOINTED);
    assert.match(await followed(page, place), FOUND);
    assert.deepEqual(await broken(page), []);
    assert.deepEqual(await spilled(page), []);
    assert.match(await detailed(page), PROFILED);
    assert.deepEqual(await dragged(page), { moved: true, kept: 1, open: false });
    assert.deepEqual(await arranged(page, place), {
      docked: true,
      narrowed: true,
      saved: true,
      reloaded: true,
      stepped: STEP_PERCENT,
      default: true,
    });
    assert.equal(await created(page, String(other)), 2);
    assert.equal((await geometry(page)).tall, true);
    const drove = await driven(page, agent);
    assert.match(drove.row, RAN);
    const { strip, ...dock } = drove.dock;
    assert.deepEqual(dock, { kept: 0, wide: true, quiet: 0 });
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
