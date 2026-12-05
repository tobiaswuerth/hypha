/** @typedef {import('./model.js').Snapshot} Snapshot */
/** @typedef {import('./model.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Checkpoint} Checkpoint */
/** @typedef {import('./model.js').Held} Held */
/** @typedef {import('./model.js').Need} Need */
/** @typedef {import('./model.js').Worker} Worker */

import { DAY, EVERYONE, HUMAN, ago, held, lease, pieces } from './model.js';

/**
 * @param {Snapshot} snapshot
 * @returns {Need[]}
 */
export function needs(snapshot) {
  const driven = snapshot.drive.on;
  const asked = snapshot.nodes
    .filter((node) => node.kind === 'question' && node.status === 'open' && toHuman(node, driven))
    .map((node) => ({
      label: 'QUESTION',
      subject: pieces(`${node.id} "${node.title}" asked by ${node.author}`),
      command: `hypha add decision "<answer>" --link answers:${node.id}`,
      question: node.id,
    }));
  const concerns = snapshot.concerns
    .filter((concern) => concern.asking)
    .map((concern) => ({
      label: concern.trouble,
      subject: pieces(concern.subject),
      command: concern.command,
      question: '',
    }));
  return [...asked, ...concerns];
}

/**
 * @param {GraphNode} node
 * @param {boolean} driven
 */
function toHuman(node, driven) {
  return node.recipient === HUMAN || (driven && node.recipient === EVERYONE);
}

/**
 * @param {Checkpoint | undefined} checkpoint
 * @param {number} at
 */
export function noted(checkpoint, at) {
  if (checkpoint === undefined) {
    return 'no checkpoint yet';
  }
  const said = [
    ['done', checkpoint.done],
    ['remaining', checkpoint.remaining],
    ['decided', checkpoint.decisions],
    ['unsure', checkpoint.uncertain],
  ]
    .filter(([, text]) => text !== '')
    .map(([label, text]) => `${label}: ${text}`);
  return [`checkpoint ${ago(at - checkpoint.at)} ago`, ...said].join('\n');
}

/**
 * @param {Snapshot} snapshot
 * @returns {Worker[]}
 */
export function workers(snapshot) {
  const { now } = snapshot;
  const claimed = snapshot.nodes.filter(held);
  const notes = new Map(snapshot.checkpoints.map((checkpoint) => [checkpoint.task, checkpoint]));
  const last = new Map(snapshot.agents.map((agent) => [agent.name, agent.lastAt]));
  for (const task of claimed) {
    if (!last.has(task.claim.owner)) {
      last.set(task.claim.owner, task.claim.takenAt);
    }
  }
  const running = new Set(snapshot.runs.map((run) => run.name));
  const past = new Set(snapshot.jobs.filter((job) => job.endedAt > 0).map((job) => job.name));
  for (const run of snapshot.runs) {
    if (!last.has(run.name)) {
      last.set(run.name, run.startedAt);
    }
  }
  return [...last]
    .sort(([, one], [, other]) => other - one)
    .map(([name, when]) => {
      const work = claimed
        .filter((task) => task.claim.owner === name)
        .map((task) => ({
          task,
          lease: lease(task.claim.leaseUntil - now),
          lapsed: task.claim.leaseUntil <= now,
          note: noted(notes.get(task.id), now),
        }));
      const quiet = now - when > DAY && work.length === 0 && !running.has(name);
      return { name, seen: `last call ${ago(now - when)} ago`, quiet, work };
    })
    .filter(
      (worker) =>
        worker.work.length > 0 || running.has(worker.name) || !(worker.name === HUMAN || past.has(worker.name)),
    );
}

/** @param {Snapshot} snapshot */
export function planning(snapshot) {
  const { planner, now } = snapshot;
  if (planner === null || planner.until <= now) {
    return '';
  }
  return `${planner.owner} plans what comes next, ${ago(planner.until - now)} left`;
}
