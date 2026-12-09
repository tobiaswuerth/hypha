import { spawn, spawnSync } from 'node:child_process';
import process from 'node:process';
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
const ADDRESS = /http:\/\/127\.0\.0\.1:\d+\/#[0-9a-f]+/u;
const HALF = 2;
const PATIENCE_MS = 15_000;
const FAILED = 400;
const ONE_LINE = 1.5;
const POLL_MS = 50;
const WITHIN_PX = 1;
const STRIP_PX = 40;
const NARROW_PX = 1024;
const ONE_ROW_PX = 64;
const SHOWN = ['--hide-scrollbars'];
const SHORT_PX = 300;
const HEADINGS_PX = 200;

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
    '--body',
    `Measure the 10k-row fixture: Ünïcödé, 日本語, ${'Donaudampfschifffahrtsgesellschaft'.repeat(4)}.`,
  ]);
  hypha(folder, ['next', '--claim'], 'a');
  hypha(folder, ['checkpoint', '--done', 'timed the parser'], 'a');
  hypha(folder, ['add', 'finding', 'The parser allocates a buffer per row'], 'a');
  hypha(folder, ['drive', '--command', 'agent {brief}']);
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
    return chromium.launch({ executablePath: path, ignoreDefaultArgs: SHOWN });
  }
  const [channel, ...rest] = channels;
  if (channel === undefined) {
    throw new Error(
      `no browser to test the page in: install Chrome or Edge, or set HYPHA_BROWSER\n${failures.join('\n')}`,
    );
  }
  try {
    return await chromium.launch({ channel, ignoreDefaultArgs: SHOWN });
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
    [...document.querySelectorAll('section, section .body, .group-tabs')]
      .filter((one) => one.scrollWidth > one.clientWidth)
      .map((one) => one.id || one.closest('.group')?.id || one.className),
  );
}

/** @param {Page} page */
function fills(page) {
  return page.evaluate((within) => {
    const [tiles, root] = ['#tiles', '#tiles > *'].map((one) => document.querySelector(one)?.getBoundingClientRect());
    const right = Math.abs(Number(tiles?.right) - Number(root?.right));
    const bottom = Math.abs(Number(tiles?.bottom) - Number(root?.bottom));
    return right <= within && bottom <= within;
  }, WITHIN_PX);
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

/** @param {Page} page */
async function stripped(page) {
  const width = async () => Number((await page.locator('#group-g5').boundingBox())?.width);
  const wide = await width();
  await page.locator('#group-g5 .group-fold').click();
  const thin = await width();
  const tab = await page.locator('#tab-activity').boundingBox();
  await page.locator('#tab-activity').focus();
  await page.keyboard.press('Enter');
  await page.locator('#activity').waitFor({ state: 'visible', timeout: PATIENCE_MS });
  const focus = await page.evaluate(() => document.activeElement?.id);
  return {
    narrow: thin <= STRIP_PX,
    down: Number(tab?.height) > Number(tab?.width),
    back: Math.abs((await width()) - wide) <= WITHIN_PX,
    focus,
  };
}

/** @param {Page} page */
async function scrolled(page) {
  await page.locator('#group-g5 .group-fold').click();
  const before = Number((await page.locator('#group-g5').boundingBox())?.width);
  await page.setViewportSize({ width: 1280, height: SHORT_PX });
  const list = await page.locator('#group-g5 .group-tabs').evaluate((tabs) => {
    tabs.scrollTop = 1;
    return {
      overflows: tabs.scrollHeight > tabs.clientHeight,
      bare: Math.abs(tabs.getBoundingClientRect().width - tabs.clientWidth) < 1,
      top: tabs.scrollTop,
    };
  });
  const after = Number((await page.locator('#group-g5').boundingBox())?.width);
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.locator('#tab-activity').click();
  return {
    overflows: list.overflows,
    bare: list.bare,
    scrolls: list.top > 0,
    same: Math.abs(after - before) <= WITHIN_PX,
  };
}

/** @param {Page} page */
async function rail(page) {
  for (const fold of await page.locator('#split-s3 .group-fold').all()) {
    await fold.click();
  }
  const tiles = await page.locator('#split-s3').boundingBox();
  const map = await page.locator('#group-g4').boundingBox();
  const bar = page.locator('#bar-s2-0');
  await bar.focus();
  await page.keyboard.press('ArrowRight');
  const kept = await page.locator('#group-g4').boundingBox();
  const told = { disabled: await bar.getAttribute('aria-disabled'), tabindex: await bar.getAttribute('tabindex') };
  for (const fold of await page.locator('#split-s3 .group-fold').all()) {
    await fold.click();
  }
  return {
    small: Number(tiles?.width) <= HEADINGS_PX,
    still: Math.abs(Number(kept?.width) - Number(map?.width)) <= WITHIN_PX,
    told,
  };
}

/** @param {Page} page */
function dimmed(page) {
  return page.evaluate(() => {
    const dialog = document.querySelector('#settings');
    const color = dialog === null ? '' : getComputedStyle(dialog, '::backdrop').backgroundColor;
    return color !== '' && color !== 'rgba(0, 0, 0, 0)' && color !== 'transparent';
  });
}

/** @param {Page} page */
async function narrow(page) {
  await page.setViewportSize({ width: NARROW_PX, height: 800 });
  await page.evaluate(() => {
    const crew = /** @type {HTMLElement} */ (document.querySelector('#crew'));
    const setup = /** @type {HTMLElement} */ (document.querySelector('#setup'));
    crew.textContent = '3 of 5 at work: more start when more work is due, '.repeat(3);
    setup.hidden = false;
  });
  await page.locator('#plus').click();
  const told = await page.evaluate((most) => {
    const [plus, settings, header, form] = ['#plus', '#settings-open', 'body > header', '#adding'].map((one) =>
      document.querySelector(one)?.getBoundingClientRect(),
    );
    return {
      row: Math.abs(Number(plus?.top) - Number(settings?.top)) < 4 && Number(header?.height) < most,
      clear: Number(form?.top) >= Number(header?.bottom) - 1,
    };
  }, ONE_ROW_PX);
  await page.locator('#plus').click();
  await page.evaluate(() => {
    /** @type {HTMLElement} */ (document.querySelector('#setup')).hidden = true;
  });
  await page.setViewportSize({ width: 1280, height: 800 });
  return told;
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

/** @param {Page} page */
async function folding(page) {
  const toggle = page.locator('#map-body .frame .toggle').first();
  await toggle.click();
  const fold = page.locator('#map-body .spot.fold');
  await fold.waitFor({ state: 'visible', timeout: PATIENCE_MS });
  const label = String(await fold.getAttribute('aria-label'));
  await fold.focus();
  await page.keyboard.press('Enter');
  await toggle.waitFor({ state: 'visible', timeout: PATIENCE_MS });
  return { folded: label.startsWith('Unfold '), unfolded: (await page.locator('#map-body .spot.fold').count()) === 0 };
}

export {
  broken,
  dimmed,
  CHANNELS,
  fills,
  folding,
  geometry,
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
  spilled,
  stripped,
  until,
  watched,
};
