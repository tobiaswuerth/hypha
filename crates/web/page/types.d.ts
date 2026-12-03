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
  area: string;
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
}

export interface Snapshot {
  project: string;
  store: string;
  now: number;
  seq: number;
  nodes: GraphNode[];
  links: Link[];
  agents: Agent[];
  checkpoints: Checkpoint[];
  changes: Change[];
  ready: string[];
  blocked: Blocked[];
  concerns: Concern[];
  planner: Planner | null;
  runs: Run[];
}

export interface Hello {
  folder: string;
  version: string;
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
  confirm: (message: string) => boolean;
  navigator: { clipboard: { writeText: (text: string) => Promise<void> } };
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
}

export interface Acts {
  show: (id: string) => Promise<void>;
  choose: (project: string) => Promise<void>;
  forget: (project: string) => Promise<void>;
  filter: (actor: string | null) => void;
  pick: (kind: string) => void;
  copy: (text: string) => Promise<void>;
  halt: (name: string) => Promise<void>;
}

export interface View {
  host: Host;
  document: Document;
  token: string;
  state: State;
  acts: Acts;
}
