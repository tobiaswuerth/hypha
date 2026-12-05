import { FRUITLESS, HOUR, MILLISECONDS, MINUTE, span } from './model.js';

/** @typedef {import('./types.js').Bound} Bound */
/** @typedef {import('./types.js').Playbook} Playbook */
/** @typedef {import('./types.js').RoleStats} RoleStats */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {{ key: string, text: string, title: string, editable: boolean, source: string }} Chip */
/** @typedef {{ result: string, count: number, share: number, tone: 'kept' | 'lost' | 'silent' }} Share */

const SECONDS = /_seconds$/u;
const SILENT = 'silent';

/** @param {string} key */
function nameOf(key) {
  return key.replace(SECONDS, '').replaceAll('_', ' ');
}

/** @param {Bound} limit */
function shown(limit) {
  const parts = {
    count: String(limit.value),
    seconds: span(limit.value),
    milliseconds: span(limit.value / MILLISECONDS),
    minutes: `${limit.value} min`,
  };
  return parts[limit.unit];
}

/**
 * @param {Bound} limit
 * @returns {Chip}
 */
function chipOf(limit) {
  const range = limit.editable ? ` (${limit.least} to ${limit.most})` : ' (fixed: the scheduler keeps it)';
  return {
    key: limit.key,
    text: `${nameOf(limit.key)} ${shown(limit)}`,
    title: `${limit.meaning}${range}`,
    editable: limit.editable,
    source: limit.source,
  };
}

/** @param {number} seconds */
function lasted(seconds) {
  const whole = Math.max(0, Math.round(seconds));
  if (whole < MINUTE) {
    return `${whole} s`;
  }
  const [big, rest, bigUnit, restUnit] =
    whole < HOUR
      ? [Math.floor(whole / MINUTE), whole % MINUTE, 'min', 's']
      : [Math.floor(whole / HOUR), Math.floor((whole % HOUR) / MINUTE), 'h', 'min'];
  return rest === 0 ? `${big} ${bigUnit}` : `${big} ${bigUnit} ${rest} ${restUnit}`;
}

/**
 * @param {RoleStats} stats
 * @returns {[string, string]}
 */
function statsLine(stats) {
  if (stats.runs === 0) {
    return ['no run yet', ''];
  }
  const runs = `${stats.runs} ${stats.runs === 1 ? 'run' : 'runs'}`;
  const first = stats.live > 0 ? `${runs} · ${stats.live} live` : runs;
  return [first, `mean ${lasted(stats.meanSeconds)} · median ${lasted(stats.medianSeconds)}`];
}

/**
 * @param {RoleStats} stats
 * @returns {Share[]}
 */
function endingShares(stats) {
  const total = stats.endings.reduce((sum, one) => sum + one.count, 0);
  return stats.endings.map((one) => {
    const tone = one.result === SILENT ? 'silent' : FRUITLESS.includes(one.result) ? 'lost' : 'kept';
    return { result: one.result, count: one.count, share: one.count / total, tone };
  });
}

/**
 * @param {Snapshot} seen
 * @param {string} role
 * @param {Record<string, number>} hues
 */
function liveOf(seen, role, hues) {
  return seen.runs
    .filter((run) => seen.jobs.some((job) => job.name === run.name && job.endedAt === 0 && job.role === role))
    .map((run) => ({ name: run.name, hue: hues[run.name] ?? 0 }));
}

/**
 * @param {Playbook} book
 * @returns {string}
 */
function playbookLine(book) {
  if (book.problem !== '') {
    return book.problem;
  }
  const limits = Object.keys(book.policy).length;
  const { agents, runs, checkSeconds, model } = book.drive;
  const parts = [
    limits > 0 ? `${limits} ${limits === 1 ? 'limit' : 'limits'}` : null,
    agents === null ? null : `agents ${agents}`,
    runs === null ? null : `runs ${runs}`,
    checkSeconds === null ? null : `check ${lasted(checkSeconds)}`,
    model === null || model === '' ? null : `model ${model}`,
    book.roles.length > 0 ? `roles: ${book.roles.join(', ')}` : null,
  ].filter((part) => part !== null);
  return parts.length > 0 ? parts.join(' · ') : 'holds nothing';
}

export { chipOf, endingShares, lasted, liveOf, nameOf, playbookLine, statsLine };
