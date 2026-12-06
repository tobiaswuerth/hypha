import type { Bound, Flowing, Host, Role, Snapshot, Spawned, Template } from '../types.js';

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
  ignored: string[];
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
