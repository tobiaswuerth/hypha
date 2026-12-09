import { like } from './fake.js';

/** @typedef {import('../types.js').Snapshot} Snapshot */
/** @typedef {import('../types.js').GraphNode} GraphNode */
/** @typedef {import('../types.js').Link} Link */
/** @typedef {{ goals: number, tasks: number, seed: number, running: number }} Size */

const MODULUS = 2 ** 31;
const MULTIPLIER = 1_103_515_245;
const INCREMENT = 12_345;
const BASE = 36;
const DIGITS = 4;
const FIRST_NESTED = 6;
const NESTED = 0.6;
const BLOCKED = 0.55;
const FOLLOWS = 0.3;
const TWO_FINDINGS = 0.3;
const DONE = 0.7;
const MET = 0.1;
const SEQ = 1000;

/** @type {Size} */
export const OWNERS = { goals: 40, tasks: 1500, seed: 7, running: 3 };

/** @param {number} seed */
function random(seed) {
  let state = seed;
  return () => {
    state = (state * MULTIPLIER + INCREMENT) % MODULUS;
    return state / MODULUS;
  };
}

/**
 * @param {string} letter
 * @param {number} at
 */
function id(letter, at) {
  return `${letter}-${at.toString(BASE).padStart(DIGITS, '0')}`;
}

/**
 * @param {string} kind
 * @param {string} key
 * @param {string} status
 * @param {number} seq
 * @returns {GraphNode}
 */
function node(kind, key, status, seq) {
  return {
    id: key,
    kind,
    status,
    title: `${kind} ${key} of a large plan`,
    body: '',
    criterion: kind === 'goal' || kind === 'task' ? 'it holds' : '',
    refs: [],
    area: '',
    tags: [],
    priority: 2,
    author: 'human',
    recipient: '',
    createdAt: SEQ + seq,
    createdSeq: SEQ + seq,
    updatedAt: SEQ + seq,
    review: false,
    claim: null,
  };
}

/**
 * @param {string} source
 * @param {string} relation
 * @param {string} target
 * @returns {Link}
 */
function link(source, relation, target) {
  return { source, relation, target, label: '' };
}

/**
 * @param {Size} size
 * @returns {Snapshot}
 */
export function sprawl(size = OWNERS) {
  const next = random(size.seed);
  /** @type {GraphNode[]} */
  const nodes = [];
  /** @type {Link[]} */
  const links = [];
  /** @type {Record<string, import('../types.js').TaskState>} */
  const states = {};
  const goals = Array.from({ length: size.goals }, (_, at) => id('g', at));
  for (const [at, goal] of goals.entries()) {
    nodes.push(node('goal', goal, next() < MET ? 'met' : 'open', nodes.length));
    if (at >= FIRST_NESTED && next() < NESTED) {
      links.push(link(goal, 'part_of', String(goals[Math.floor(next() * at)])));
    }
  }
  /** @type {Map<string, string[]>} */
  const byGoal = new Map();
  /** @type {string[]} */
  const findings = [];
  for (let at = 0; at < size.tasks; at += 1) {
    const task = id('t', at);
    const goal = String(goals[Math.floor(next() * goals.length)]);
    const done = next() < DONE;
    nodes.push(node('task', task, done ? 'done' : 'open', nodes.length));
    links.push(link(task, 'part_of', goal));
    const before = byGoal.get(goal) ?? [];
    if (before.length > 0 && next() < BLOCKED) {
      links.push(link(String(before[Math.floor(next() * before.length)]), 'blocks', task));
    }
    if (findings.length > 0 && next() < FOLLOWS) {
      links.push(link(task, 'derived_from', String(findings[Math.floor(next() * findings.length)])));
    }
    before.push(task);
    byGoal.set(goal, before);
    const live = at < size.running;
    states[task] = { name: live ? 'running' : done ? 'done' : 'ready', ids: [], by: live ? 'a' : '', count: 0 };
    for (let left = done ? 1 + Number(next() < TWO_FINDINGS) : 0; left > 0; left -= 1) {
      const finding = id('f', findings.length);
      findings.push(finding);
      nodes.push(node('finding', finding, 'stated', nodes.length));
      links.push(link(finding, 'derived_from', task));
    }
  }
  return like({ nodes, links, states, ready: [], blocked: [], runs: [], jobs: [], changes: [] });
}
