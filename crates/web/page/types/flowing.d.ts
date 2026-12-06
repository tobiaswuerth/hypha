import type { Limit } from './answers.js';

export type FlowPart = 'state' | 'role' | 'action' | 'effect' | 'rest';

export type BoundSource = 'policy' | 'drive' | 'role' | 'fixed';

/**
 * A limit or interval that bounds a node or an edge. `policy` ones are changed with the verb `policy`, `drive` ones
 * (`agents`, `runs`, `check_seconds`) with the verb `drive`, a `role` one (`minutes`) with `/api/role`, and a `fixed`
 * one cannot be edited (`editable` is false, and `least` and `most` equal `value`).
 */
export interface Bound {
  key: string;
  value: number;
  unit: 'count' | 'seconds' | 'milliseconds' | 'minutes';
  source: BoundSource;
  editable: boolean;
  least: number;
  most: number;
  meaning: string;
}

/**
 * `id` is `<kind>:<name>`: `state:held`, `role:work`, `action:add`, `effect:finding`, `rest:paused`. A role node is
 * one of the project's roles; an action node is a verb that some role may call.
 */
export interface FlowNode {
  kind: FlowPart;
  id: string;
  label: string;
  detail: string[];
  limits: Bound[];
}

/**
 * `order` numbers the attempts of one job's assignment in the order the scheduler tries them (1 first, 10 last): a
 * state's edge to a role is the attempt, an `otherwise` edge between states carries the number of the last attempt
 * of the state it leaves. Edges outside the assignment (the scheduler's gates, what a role writes, what a write
 * feeds) have order 0.
 */
export interface FlowEdge {
  from: string;
  to: string;
  label: string;
  order: number;
  limits: Bound[];
}

export interface Flow {
  nodes: FlowNode[];
  edges: FlowEdge[];
}

export interface Ending {
  result: string;
  count: number;
}

export interface RoleStats {
  role: string;
  runs: number;
  live: number;
  endings: Ending[];
  meanSeconds: number;
  medianSeconds: number;
}

/** Directly follows: of two jobs next to each other by start, the role of the first to the role of the second. */
export interface Transition {
  from: string;
  to: string;
  count: number;
  meanGapSeconds: number;
}

export interface Stats {
  jobs: number;
  roles: RoleStats[];
  transitions: Transition[];
}

export interface FlowDrive {
  on: boolean;
  agents: number;
  runs: number;
  spent: number;
  checkSeconds: number;
  model: string;
}

/**
 * A saved setup. `policy` holds the keys the playbook lists, `drive` the settings it lists (null where it lists
 * none), `roles` the roles whose files it holds. A broken file has a `problem` (with its line and the fix) and
 * nothing else. Apply one with the verb `playbook` and `apply`, save the project's with `export`, make one the
 * default with `default`.
 */
export interface Playbook {
  name: string;
  default: boolean;
  problem: string;
  policy: Record<string, number>;
  drive: { agents: number | null; runs: number | null; checkSeconds: number | null; model: string | null };
  roles: string[];
}

/** What `/api/flow` answers; the page fetches it only while the flow tab is open. */
export interface Flowing {
  flow: Flow;
  stats: Stats;
  policy: Limit[];
  drive: FlowDrive;
  playbooks: Playbook[];
}
