import type { Defaulted, Role, Snapshot, Spawned, Template } from './answers.js';
import type { Bound, Flowing } from './flowing.js';
import type { Layout, Moving, Place, Sizing } from './layout.js';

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

export interface Frame {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** What the map folds, hides and how it arranges the goals, kept per project. */
export interface Shown {
  folded: string[];
  notes: boolean;
  packed: boolean;
}

export interface Drag {
  id: string;
  x: number;
  y: number;
  at: Place;
  moved: boolean;
  /** How far the pointer went since the press, in pixels: under 5 a press is a click. */
  travel: number;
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
  /** The projects whose first look the page answered, so that the settings open once at most for each. */
  greeted: string[];
  /** Counts the changes sent: a look that set out before the last of them is dropped. */
  epoch: number;
  layout: Layout;
  /** The id of the node the Node tab shows, or '' while none is chosen. */
  chosen: string;
  /** The id of the node whose record is on its way, or '' while none is asked for. */
  asked: string;
  before: string;
  /** The element the settings return the focus to when they close. */
  opener: HTMLElement | null;
  mine: Defaulted | null;
  /** Why your default cannot be read, or '' while it can. */
  mineProblem: string;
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
  shown: Shown;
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
  settings: (section: string) => void;
  unchoose: () => void;
  trace: (run: number) => Promise<void>;
  remap: () => void;
  keep: () => Promise<void>;
  flow: (force?: boolean) => Promise<void>;
  limit: (editing: Editing, value: number) => Promise<void>;
  restore: (editing: Editing) => Promise<void>;
  fold: (goal: string) => void;
  unfold: (goal: string) => void;
  shelve: (verb: string, name: string, replace: boolean) => Promise<void>;
}

export interface View {
  host: Host;
  document: Document;
  token: string;
  state: State;
  acts: Acts;
}
