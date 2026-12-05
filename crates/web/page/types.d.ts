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
  requestAnimationFrame: (handler: () => void) => unknown;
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
}

export interface View {
  host: Host;
  document: Document;
  token: string;
  state: State;
  acts: Acts;
}
