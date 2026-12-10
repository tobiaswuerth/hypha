import type { Limit } from './answers.js';

export type FlowPart = 'state' | 'role' | 'action' | 'effect' | 'rest';

export type BoundSource = 'policy' | 'drive' | 'role' | 'fixed';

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

export interface FlowNode {
  kind: FlowPart;
  id: string;
  label: string;
  detail: string[];
  limits: Bound[];
}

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

export interface Playbook {
  name: string;
  default: boolean;
  problem: string;
  policy: Record<string, number>;
  drive: { agents: number | null; runs: number | null; checkSeconds: number | null; model: string | null };
  roles: string[];
}

export interface Flowing {
  flow: Flow;
  stats: Stats;
  policy: Limit[];
  drive: FlowDrive;
  playbooks: Playbook[];
}
