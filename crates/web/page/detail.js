import { ago, clock, held, ID, lane, lease, pieces, stateLabel, stateOf, tone, USUAL_PRIORITY } from './model.js';

/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {import('./types.js').Change} Change */
/** @typedef {import('./model.js').Piece} Piece */
/** @typedef {{ label: string, value: Piece[] }} Fact */
/** @typedef {{ id: string, kind: string, status: string, tone: string, title: string, label: string }} Kin */
/** @typedef {{ name: string, links: Kin[], open: boolean }} Kinship */
/**
 * @typedef {object} Dossier
 * @property {string} id
 * @property {string} kind
 * @property {string} title
 * @property {Piece[]} state
 * @property {string} tone
 * @property {Fact[]} facts
 * @property {string[]} refs
 * @property {string} body
 * @property {boolean} long
 * @property {Kinship[]} kinships
 * @property {Change[]} history
 */

export const LONG_CHARS = 480;
export const LONG_LINES = 8;
export const OPEN_MOST = 8;
/** @type {Record<string, string>} */
const CRITERIA = { task: 'Done when', goal: 'Reached when', hypothesis: 'Holds when' };
/** @type {Record<string, string>} */
const WAITS = { waits: 'Waits on', stuck: 'Stuck on', deadlocked: 'Deadlocked with' };
/** @type {[string, 'out' | 'in', string][]} */
const KINSHIPS = [
  ['part_of', 'out', 'Part of'],
  ['part_of', 'in', 'Parts'],
  ['blocks', 'in', 'Blocked by'],
  ['blocks', 'out', 'Blocks'],
  ['derived_from', 'out', 'Derived from'],
  ['derived_from', 'in', 'Source of'],
  ['answers', 'out', 'Answers'],
  ['answers', 'in', 'Answered by'],
  ['supports', 'out', 'Supports'],
  ['supports', 'in', 'Supported by'],
  ['opposes', 'out', 'Opposes'],
  ['opposes', 'in', 'Opposed by'],
  ['tests', 'out', 'Tests'],
  ['tests', 'in', 'Tested by'],
  ['supersedes', 'out', 'Supersedes'],
  ['supersedes', 'in', 'Superseded by'],
  ['relates', 'out', 'Relates to'],
  ['relates', 'in', 'Related from'],
];

/**
 * @param {string} label
 * @param {Piece[]} value
 * @returns {Fact[]}
 */
function fact(label, value) {
  return value.length > 0 ? [{ label, value }] : [];
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} node
 * @returns {Piece[]}
 */
function holding(snapshot, node) {
  if (!held(node)) {
    return [];
  }
  const { owner, leaseUntil } = node.claim;
  return [`${owner} until ${clock(leaseUntil)}, ${lease(leaseUntil - snapshot.now)}`];
}

/**
 * @param {Snapshot} snapshot
 * @param {string[]} ids
 * @returns {Piece[]}
 */
function named(snapshot, ids) {
  const titles = new Map(snapshot.nodes.map((node) => [node.id, node.title]));
  return ids.flatMap((id, at) => [...(at > 0 ? ['; '] : []), { id }, ...pieces(` ${titles.get(id) ?? ''}`.trimEnd())]);
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} node
 * @returns {Piece[]}
 */
function marks(snapshot, node) {
  const state = stateOf(snapshot, node);
  const findings = state.count === 1 ? 'finding' : 'findings';
  const concerns = snapshot.concerns
    .filter((concern) => (concern.subject.match(ID) ?? []).at(0) === node.id)
    .map((concern) => concern.trouble.toLowerCase());
  const said = [
    ...(node.review ? ['marked for a re-check'] : []),
    ...(node.kind === 'task' && state.name === 'review' ? [`${state.count} ${findings} in review`] : []),
    ...concerns,
  ];
  return said.length > 0 ? [said.join(' · ')] : [];
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} node
 * @returns {Piece[]}
 */
function checkpointed(snapshot, node) {
  const found = held(node) ? snapshot.checkpoints.find((one) => one.task === node.id) : undefined;
  if (found === undefined) {
    return [];
  }
  const said = found.done === '' ? `remaining: ${found.remaining}` : found.done;
  return pieces(`${said} · ${ago(snapshot.now - found.at)} ago`);
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode} node
 * @returns {Fact[]}
 */
function factsOf(snapshot, node) {
  const state = stateOf(snapshot, node);
  const waits = node.kind === 'task' ? WAITS[state.name] : undefined;
  const rank = node.priority < USUAL_PRIORITY ? 'high' : 'low';
  const priority = node.priority === USUAL_PRIORITY ? '' : `p${node.priority}, ${rank}`;
  return [
    ...fact(CRITERIA[node.kind] ?? 'Criterion', node.criterion === '' ? [] : pieces(node.criterion)),
    ...fact('Area', node.area === '' ? [] : [node.area]),
    ...fact('Held by', holding(snapshot, node)),
    ...fact('Checkpoint', checkpointed(snapshot, node)),
    ...fact(waits ?? '', waits === undefined ? [] : named(snapshot, state.ids)),
    ...fact('Review', marks(snapshot, node)),
    ...fact('Asked of', node.recipient === '' ? [] : [node.recipient]),
    ...fact('Priority', priority === '' ? [] : [priority]),
    ...fact('Tags', node.tags.length > 0 ? [node.tags.join(', ')] : []),
    ...fact('By', [`${node.author}, ${ago(snapshot.now - node.createdAt)} ago`]),
  ];
}

/**
 * @param {Map<string, GraphNode>} nodes
 * @param {string} id
 * @param {string} label
 * @returns {Kin}
 */
function kin(nodes, id, label) {
  const found = nodes.get(id);
  const status = found?.status ?? '';
  return { id, kind: found?.kind ?? '', status, tone: tone(status), title: found?.title ?? '', label };
}

/**
 * @param {Snapshot} snapshot
 * @param {string} id
 * @returns {Kinship[]}
 */
function kinshipsOf(snapshot, id) {
  const nodes = new Map(snapshot.nodes.map((node) => [node.id, node]));
  const known = new Set(KINSHIPS.map(([relation]) => relation));
  const strange = [...new Set(snapshot.links.map((link) => link.relation).filter((one) => !known.has(one)))];
  const table = [
    ...KINSHIPS,
    .../** @type {[string, 'out' | 'in', string][]} */ (
      strange.flatMap((relation) => [
        [relation, 'out', relation],
        [relation, 'in', `${relation} (to it)`],
      ])
    ),
  ];
  return table.flatMap(([relation, way, name]) => {
    const links = snapshot.links
      .filter((link) => link.relation === relation && (way === 'out' ? link.source : link.target) === id)
      .map((link) => kin(nodes, way === 'out' ? link.target : link.source, link.label));
    return links.length > 0 ? [{ name, links, open: links.length <= OPEN_MOST }] : [];
  });
}

/**
 * @param {Snapshot} snapshot
 * @param {string} id
 * @returns {Dossier | null}
 */
export function dossier(snapshot, id) {
  const node = snapshot.nodes.find((one) => one.id === id);
  if (node === undefined) {
    return null;
  }
  const task = node.kind === 'task';
  const state = stateOf(snapshot, node);
  return {
    id,
    kind: node.kind,
    title: node.title,
    state: task ? pieces(stateLabel(state)) : [node.status],
    tone: task ? lane(state) : tone(node.status),
    facts: factsOf(snapshot, node),
    refs: node.refs,
    body: node.body,
    long: node.body.length > LONG_CHARS || node.body.split('\n').length > LONG_LINES,
    kinships: kinshipsOf(snapshot, id),
    history: snapshot.changes.filter((change) => change.entity === id),
  };
}
