export interface Claim {
  owner: string;
  leaseUntil: number;
  takenAt: number;
}

export interface GraphNode {
  id: string;
  kind: string;
  status: string;
  title: string;
  body: string;
  criterion: string;
  refs: string[];
  area: string;
  tags: string[];
  priority: number;
  author: string;
  recipient: string;
  createdAt: number;
  createdSeq: number;
  updatedAt: number;
  review: boolean;
  claim: Claim | null;
}

export interface Link {
  source: string;
  relation: string;
  target: string;
  label: string;
}

export interface Agent {
  name: string;
  lastAt: number;
}

export interface Checkpoint {
  task: string;
  agent: string;
  at: number;
  done: string;
  remaining: string;
  decisions: string;
  uncertain: string;
}

export interface Change {
  seq: number;
  at: number;
  actor: string;
  entity: string;
  operation: string;
  detail: string;
}

export interface Blocked {
  task: string;
  blockers: string[];
}

export interface TaskState {
  name: string;
  ids: string[];
  by: string;
  count: number;
}

export interface Concern {
  trouble: string;
  subject: string;
  command: string;
}

export interface Planner {
  owner: string;
  until: number;
}

export interface Run {
  name: string;
  command: string;
  startedAt: number;
  stop: boolean;
  minutes: number;
}

export interface Job {
  n: number;
  name: string;
  role: string;
  node: string;
  startedAt: number;
  endedAt: number;
  ending: string;
  result: string;
}

export interface Deciding {
  question: string;
  runs: number;
  most: number;
  yours: boolean;
}

export interface Drive {
  on: boolean;
  agents: number;
  runs: number;
  spent: number;
  command: string;
  model: string;
  said: string;
  saidAt: number;
}

export interface Limit {
  key: string;
  value: number;
  default: number;
  unit: string;
  meaning: string;
  least: number;
  most: number;
}

export interface Snapshot {
  project: string;
  store: string;
  now: number;
  seq: number;
  stamp: string;
  nodes: GraphNode[];
  links: Link[];
  agents: Agent[];
  checkpoints: Checkpoint[];
  changes: Change[];
  ready: string[];
  states: Record<string, TaskState>;
  blocked: Blocked[];
  concerns: Concern[];
  planner: Planner | null;
  runs: Run[];
  jobs: Job[];
  deciding: Deciding[];
  drive: Drive;
  policy: Limit[];
}

export interface Role {
  name: string;
  summary: string;
  when: string;
  model: string;
  arguments: string;
  actions: string;
  minutes: number;
  prompt: string;
  edited: boolean;
}

export interface Roles {
  roles: Role[];
}

export interface Template {
  name: string;
  command: string;
}

export interface Templates {
  templates: Template[];
}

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

export interface Spawned {
  pid: number;
  parent: number;
  name: string;
  seconds: number;
}

export interface Traced {
  text: string;
  next: number;
  more: boolean;
  processes: Spawned[];
}

export interface Listed {
  projects: string[];
}

export interface Hello extends Listed {
  folder: string;
  version: string;
}

export interface Opened extends Listed {
  project: string;
}

export interface Told {
  text: string;
}

export interface Refusal {
  error: string;
  code?: string;
}

export interface Answer {
  ok: boolean;
  status: number;
  statusText: string;
  json: () => Promise<unknown>;
}

export interface Host {
  document: Document;
  location: { hash: string };
  localStorage: Storage;
  fetch: (path: string, init: RequestInit) => Promise<Answer>;
  setTimeout: (handler: () => void, milliseconds: number) => unknown;
  requestAnimationFrame: (handler: () => void) => unknown;
  confirm: (message: string) => boolean;
  ResizeObserver: new (handler: () => void) => { observe: (target: Element) => void; disconnect: () => void };
  navigator: { clipboard: { writeText: (text: string) => Promise<void> } };
}

export type Place = [number, number];

export interface Frame {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Drag {
  id: string;
  x: number;
  y: number;
  at: Place;
  moved: boolean;
}

export interface Mark {
  kind: 'brief' | 'hypha' | 'command' | 'edit' | 'read' | 'search' | 'error' | 'thinking' | 'said';
  what: string;
  label: string;
  status: '' | 'passed' | 'failed';
  body: string;
  items: string[];
  ref: string;
}

export interface Pane {
  run: number;
  auto: boolean;
  next: number;
  raw: boolean;
  thinking: boolean;
  all: boolean;
  pending: string;
  lines: string[];
  marks: Mark[];
  unseen: number;
  follows: boolean;
  /** Where the list was scrolled at its last scroll event, to tell a scroll down from a scroll up. */
  top: number;
  reading: boolean;
  held: boolean;
  busy: boolean;
  over: boolean;
  done: boolean;
  failed: string;
  processes: Spawned[] | undefined;
}

export interface Group {
  id: string;
  panels: string[];
  active: string;
  folded: boolean;
}

export interface Split {
  id: string;
  split: 'row' | 'column';
  sizes: number[];
  children: Area[];
}

export type Area = Split | Group;

export interface Layout {
  version: number;
  root: Area;
  hidden?: string[];
}

export type Zone = 'center' | 'left' | 'right' | 'top' | 'bottom';

export interface Bounds {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface Arrangement {
  layout: unknown;
  source: string;
  message: string;
}

export interface Drop {
  group: string;
  zone: Zone;
}

export interface Moving {
  panel: string;
  from: Place;
  at: Place;
  over: Element | null;
  live: boolean;
  target: Drop | null;
  where: string;
  queued: boolean;
}

export interface Sizing {
  split: string;
  index: number;
  row: boolean;
  from: number;
  unit: number;
  least: number;
  sizes: [number, number];
  now: [number, number];
  before: HTMLElement;
  after: HTMLElement;
  at: number;
  queued: boolean;
}

export interface State {
  projects: string[];
  current: string | null;
  snapshot: Snapshot | null;
  signature: string;
  seen: number;
  actor: string | null;
  kind: string;
  stopped: boolean;
  goal: string;
  filled: boolean;
  folded: boolean;
  layout: Layout;
  node: boolean;
  before: string;
  tracing: boolean;
  arranged: string;
  saving: boolean;
  pending: boolean;
  dropped: boolean;
  moving: Moving | null;
  roles: Role[];
  templates: Template[];
  role: string;
  asking: string;
  panes: Pane[];
  following: boolean;
  hues: Record<string, number>;
  sizing: Sizing | null;
  places: Record<string, Place>;
  frame: Frame | null;
  drag: Drag | null;
  flowing: Flowing | null;
  flowAt: number;
  flowBusy: boolean;
  follows: boolean;
  editing: Editing | null;
  fault: string;
}

/** The limit the flow tab's editor holds open: `owner` is the id of the node or edge that carries it. */
export interface Editing {
  owner: string;
  bound: Bound;
}

export type Given = Record<string, string | number | boolean | string[]>;

export interface Acts {
  show: (id: string) => Promise<void>;
  choose: (project: string) => Promise<void>;
  forget: (project: string) => Promise<void>;
  filter: (actor: string | null) => void;
  pick: (kind: string) => void;
  copy: (text: string) => Promise<void>;
  halt: (name: string) => Promise<void>;
  refresh: () => Promise<void>;
  paint: () => void;
  aim: (goal: string) => void;
  ask: (question: string) => void;
  leave: (question: string, tags: string[]) => Promise<void>;
  edit: (role: Role) => void;
  trace: (run: number) => Promise<void>;
  remap: () => void;
  keep: () => Promise<void>;
  panel: (name: string) => void;
  flow: (force?: boolean) => Promise<void>;
  limit: (editing: Editing, value: number) => Promise<void>;
  restore: (editing: Editing) => Promise<void>;
  shelve: (verb: string, name: string, replace: boolean) => Promise<void>;
}

export interface View {
  host: Host;
  document: Document;
  token: string;
  state: State;
  acts: Acts;
}
