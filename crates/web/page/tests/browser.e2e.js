import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import process from 'node:process';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';

/** @typedef {import('node:child_process').ChildProcess} ChildProcess */
/** @typedef {import('playwright-core').Browser} Browser */
/** @typedef {import('playwright-core').Page} Page */

const ROOT = new URL('../../../../', import.meta.url);
const BINARY = fileURLToPath(new URL(`target/debug/hypha${process.platform === 'win32' ? '.exe' : ''}`, ROOT));
const CHANNELS = ['chrome', 'msedge'];
const AGENT = 'HYPHA_AGENT';
const ADDRESS = /http:\/\/127\.0\.0\.1:\d+\/#[0-9a-f]+/u;
const CHECKPOINTED = /done: timed the parser/u;
const FOUND = /Inserts take most of the time/u;
const PROFILED = /Profile the importer/u;
const PATIENCE_MS = 15_000;
const WHOLE_MS = 120_000;
const FAILED = 400;
const SIDE_BY_SIDE = { width: 901, height: 720 };
const ONE_LINE = 1.5;
/** @type {{ state: 'visible', timeout: number }} */
const VISIBLE = { state: 'visible', timeout: PATIENCE_MS };
/** @type {{ state: 'hidden', timeout: number }} */
const HIDDEN = { state: 'hidden', timeout: PATIENCE_MS };
const PASSING = '{hypha} run {name} -- {command}';
const STANDING = '{hypha} web --port 0';

/**
 * @param {string} folder
 * @param {string[]} words
 * @param {string} agent
 */
function hypha(folder, words, agent = '') {
  const run = spawnSync(BINARY, words, { cwd: folder, env: { ...process.env, [AGENT]: agent }, encoding: 'utf8' });
  if (run.status !== 0) {
    throw new Error(`hypha ${words.join(' ')} failed: ${run.stderr}`);
  }
  return run.stdout;
}

/** @param {string} folder */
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
 * @param {string} folder
 * @returns {Promise<{ child: ChildProcess, address: string, ended: Promise<number | null> }>}
 */
function serve(folder) {
  const env = { ...process.env, HYPHA_TERMINAL: PASSING, HYPHA_COMMAND: STANDING };
  const child = spawn(BINARY, ['web', '--port', '0'], { cwd: folder, stdio: ['ignore', 'pipe', 'pipe'], env });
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
    child.on('exit', (code) => reject(new Error(`hypha web ended with ${code} before it said its address: ${said}`)));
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
    goal: await page.locator('#goals-body h3').first().textContent(),
    agent: await page.locator('#agents-body .agent .name').first().textContent(),
    note: (await page.locator('#agents-body .note').first().textContent()) ?? '',
  };
}

/**
 * @param {Page} page
 * @param {string} folder
 */
async function followed(page, folder) {
  hypha(folder, ['add', 'finding', 'Inserts take most of the time', '--refs', 'bench/import.txt'], 'b');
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
async function detailed(page) {
  await page.locator('#goals-body .card.working .id').first().click();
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
  await page.locator('#folder').fill(other);
  await page.locator('#create').click();
  await page.locator('#notice', { hasText: 'created the project in' }).waitFor(VISIBLE);
  await page.waitForFunction((name) => document.title === `hypha · ${name}`, basename(other), {
    timeout: PATIENCE_MS,
  });
  return page.locator('#projects .project').count();
}

/** @param {Page} page */
async function supervised(page) {
  await page.locator('#agent-name').fill('runner');
  await page.locator('#launching button').click();
  await page.locator('#notice', { hasText: 'started runner in a new terminal' }).waitFor(VISIBLE);
  await page.locator('#agents-body .run').waitFor(VISIBLE);
  await page.locator('#agents-body .halt').click();
  await page.locator('#notice', { hasText: "asked runner's run to stop" }).waitFor(VISIBLE);
  await page.locator('#agents-body .run').waitFor(HIDDEN);
}
/** @param {Page} page */
async function stopped(page) {
  await page.locator('#stop').click();
  await page.locator('#live', { hasText: 'stopped' }).waitFor(VISIBLE);
}

test('the web view follows a project live in a real browser, creates another, runs an agent and stops', {
  timeout: WHOLE_MS,
}, async () => {
  const folder = mkdtempSync(join(tmpdir(), 'hypha-e2e-'));
  const other = mkdtempSync(join(tmpdir(), 'hypha-e2e-'));
  project(folder);
  const { child, address, ended } = await serve(folder);
  const browser = await launch(CHANNELS, []);
  try {
    const page = await browser.newPage({ viewport: SIDE_BY_SIDE });
    const errors = watched(page);
    const seen = await first(page, address);
    assert.equal(seen.title, `hypha · ${basename(folder)}`);
    assert.equal(seen.goal, 'Cut the import time below 2 s');
    assert.equal(seen.agent, 'a');
    assert.match(seen.note, CHECKPOINTED);
    assert.match(await followed(page, folder), FOUND);
    assert.deepEqual(await broken(page), []);
    assert.deepEqual(await spilled(page), []);
    assert.match(await detailed(page), PROFILED);
    assert.equal(await created(page, other), 2);
    await supervised(page);
    await stopped(page);
    assert.equal(await ended, 0);
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
    child.kill();
    await ended;
    for (const made of [folder, other]) {
      rmSync(made, { recursive: true, force: true, maxRetries: 5 });
    }
  }
});
