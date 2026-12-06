/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').GraphNode} GraphNode */
/** @typedef {{ key: string, parent: string, nodes: GraphNode[], chain: boolean, owner: string }} Item */

export const STACK_FROM = 2;

/**
 * @param {string} one
 * @param {string} other
 */
function pair(one, other) {
  return `${one} ${other}`;
}

/**
 * @param {Snapshot} snapshot
 * @returns {Map<string, string>}
 */
function originsOf(snapshot) {
  const derived = snapshot.links.filter((link) => link.relation === 'derived_from');
  return new Map(derived.map((link) => [link.source, link.target]));
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode[]} owners
 * @returns {Map<string, string>}
 */
function anchors(snapshot, owners) {
  const ids = new Set(owners.map((owner) => owner.id));
  const origin = originsOf(snapshot);
  const tied = new Set(
    snapshot.links.flatMap((link) => [pair(link.source, link.target), pair(link.target, link.source)]),
  );
  const loose = snapshot.nodes.filter((node) => node.kind !== 'task' && node.kind !== 'goal');
  const looseIds = new Set(loose.map((node) => node.id));
  const anchor = (/** @type {GraphNode} */ note) => {
    const seen = new Set();
    let at = origin.get(note.id);
    while (at !== undefined && !seen.has(at) && !ids.has(at) && looseIds.has(at)) {
      seen.add(at);
      at = origin.get(at);
    }
    return at !== undefined && ids.has(at) ? at : owners.find((each) => tied.has(pair(note.id, each.id)))?.id;
  };
  const found = loose.map((note) => /** @type {[string, string | undefined]} */ ([note.id, anchor(note)]));
  return new Map(found.filter((each) => each[1] !== undefined).map(([id, owner]) => [id, String(owner)]));
}

/** @param {GraphNode[]} members */
function seq(members) {
  return Math.min(...members.map((node) => node.createdSeq));
}

/**
 * @param {Snapshot} snapshot
 * @param {GraphNode[]} tasks
 * @param {GraphNode[]} goals
 * @returns {Item[]}
 */
export function hung(snapshot, tasks, goals) {
  const owned = anchors(snapshot, [...tasks, ...goals]);
  const aims = new Set(goals.map((goal) => goal.id));
  const origin = originsOf(snapshot);
  const notes = snapshot.nodes
    .filter((node) => owned.has(node.id))
    .sort((one, other) => one.createdSeq - other.createdSeq);
  const taskIds = new Set(tasks.map((task) => task.id));
  const ownerOf = (/** @type {GraphNode} */ note) => String(owned.get(note.id));
  const parentOf = (/** @type {GraphNode} */ note) => {
    const direct = String(origin.get(note.id));
    const heard = taskIds.has(direct) || owned.has(direct);
    return aims.has(ownerOf(note)) || !heard ? ownerOf(note) : direct;
  };
  const used = new Set([
    ...snapshot.links
      .filter((link) => link.relation === 'derived_from' && taskIds.has(link.source))
      .map((link) => link.target),
    ...notes.filter((note) => !aims.has(ownerOf(note))).map(parentOf),
  ]);
  const chained = (/** @type {GraphNode} */ note) => !aims.has(ownerOf(note)) && used.has(note.id);
  /** @type {Item[]} */
  const items = notes
    .filter(chained)
    .map((note) => ({ key: note.id, parent: parentOf(note), nodes: [note], chain: true, owner: ownerOf(note) }));
  const groups = Map.groupBy(
    notes.filter((note) => !chained(note)),
    (note) => `${parentOf(note)} ${note.kind}`,
  );
  for (const members of groups.values()) {
    const first = /** @type {GraphNode} */ (members[0]);
    const base = { parent: parentOf(first), chain: false, owner: ownerOf(first) };
    const shown = members.length >= STACK_FROM ? [members] : members.map((note) => [note]);
    items.push(...shown.map((nodes) => ({ ...base, key: String(nodes[0]?.id), nodes })));
  }
  return items.sort((one, other) => seq(one.nodes) - seq(other.nodes));
}
